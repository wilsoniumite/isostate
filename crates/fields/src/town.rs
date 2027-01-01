//! The farms of one town: one purse, one barn and one lot of hands between them.
//!
//! What comes off the tracts goes through here every day. Corn lies in ricks until it is
//! threshed, which gives work to the winter. Beasts eat what the grass does not give them.
//! Teams and machines go out to whatever is most pressing and burn what they burn.
//! Everything that enters or leaves the barn is entered in the books on the same day.
//!
//! What never leaves a tract is not entered: grass that is grazed, stubble, and the dung
//! that falls or is spread where the beasts stand.

use crate::Fields;
use crate::account::Way;
use crate::given::*;
use crate::grow::{Side, TownDay};
use crate::held::{self, Small};
use crate::lay::*;
use crate::plot::DEAD_WEIGHT;
use crate::tools::*;
use crate::yards::Yard;
use base::*;
use board::{Look, Tray};
use books::{BookAct, Why};
use cost::roll::Roll;
use facts::Travels;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

/// Marks on what this part puts on its tray, to know the answers by.
pub const TAG_OPEN: u32 = 1;
pub const TAG_DAILY: u32 = 2;
pub const TAG_PAY: u32 = 3;
pub const TAG_DEAL: u32 = 4;
pub const TAG_FLOOD: u32 = 5;
/// Ground acts carry the tract, from here on.
pub const TAG_TRACT: u32 = 1 << 24;

/// Six days in seven.
pub const WORKING: f32 = 6.0 / 7.0;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct TownFarm {
    pub key: Key,
    pub alive: bool,
    /// The day on which they first looked round at a market.
    pub began: Option<Day>,
    /// What the farms of the old country begin with, until their purse is open.
    pub first: Option<First>,
    /// And for a new town: shares of the coin and corn of the towns its farmers came from.
    pub follows: Vec<(u32, f32)>,
    pub purse: Option<PurseId>,
    pub store: Option<StoreId>,

    // Seen once a week. Pounds an hour; in the weeks of harvest; pounds a measure.
    pub wage: f32,
    pub harvest_wage: f32,
    pub prices: Vec<f32>,
    /// What a measure of each is worth to them if they keep it, how many weeks' use of it lies in the town and how long that has to
    /// last ([`judging::Ahead`]).
    pub keeps: Vec<f32>,
    pub lies: Vec<judging::Lies>,
    /// How many times what the fields and herds of the town are to bear of each good in a year goes in a year. By this it is reckoned
    /// for how many weeks a harvest will last.
    pub crowd: Vec<f32>,
    /// What a measure of it would fetch beside its price, if all of that came to market. Where it is too much that is the same: all together
    /// get no more than the town spends on it now. Where it is too little nobody pays more than he has offered.
    pub fetches: Vec<f32>,
    /// How much of each goes in a year, used here or carried away beyond what is brought, as a mean of the last year or so.
    pub goes: Vec<f32>,
    /// And how much more of it the carts bring in a year than they take away; below nought where they take more.
    pub carts: Vec<f32>,
    /// And how much of `goes` was asked for in vain: wanted at the price of its day, and not at every price.
    pub in_vain: Vec<f32>,
    /// The day of the week on which each good meets here, and the day of the year on which
    /// the next lot of it comes in, if it comes once a year.
    pub meets: Vec<u8>,
    pub comes: Vec<u16>,
    /// What is kept back for the farms' own beasts and teams, and pounds a measure for which
    /// they would let it go after all.
    pub hold: Vec<f32>,
    pub held_at: Vec<f32>,
    /// What the farmers have run short of that their beasts eat ([`crate::feed`]).
    pub lived: judging::Lived,
    /// By crop: tonnes of seed that its fields still want, and the part of them that there is seed
    /// for. By good, pounds a tonne for which they would let the seed go. And tonnes of it that they
    /// have lent to families since anybody can remember.
    pub sows: Vec<f32>,
    pub seeded: Vec<f32>,
    pub seed_at: Vec<f32>,
    /// By crop: hectares on which it stands today, the families' among them.
    pub stands: Vec<f32>,
    /// By good: pounds a measure below which they do not bring it to market.
    pub least: Vec<f32>,
    pub lent: f32,
    /// By herd that lives on corn: the part of it that is worth its feed at today's prices.
    pub pays: Vec<f32>,
    /// By herd that lives on grass and corn: the part of its corn that is worth what it costs ([`crate::feed::without_corn`]).
    pub feeds: Vec<f32>,
    /// By herd: which part of the beasts that are parted with goes to market on its feet. The others are killed in the yard.
    pub on_foot: Vec<f32>,
    /// By herd: the part of the young that is brought up and not killed in its first weeks.
    pub rears: Vec<f32>,
    /// By herd: what a grown one is worth in the herd, and which part of the young is sold though there is grass for more.
    pub breed: Vec<crate::breed::Breed>,
    /// Steers that are being broken to the yoke.
    pub yokes: Vec<crate::breed::Yoke>,
    /// What the herds live on while no grass grows.
    pub winters: crate::winter::Winters,
    /// The part of each thing that would spoil which the farms make up themselves, by its place in
    /// `Lay::churns`, and what a measure of it leaves them so.
    pub churned: Vec<f32>,
    pub made_worth: Vec<f32>,
    /// For each job the newest that some have taken to, what the others go on with, and on which part
    /// of the land the first is used ([`TownFarm::using`]).
    pub tools: [Tool; JOBS],
    pub olds: [Tool; JOBS],
    pub parts: [f32; JOBS],
    /// The beasts before all of these, as they reckoned when they chose them; used up when the week's wants are written down.
    #[serde(skip)]
    pub beasts: Vec<crate::teams::Team>,
    /// How far they are with each new kind of machine.
    pub newer: Vec<Took>,
    /// Hours of hands' work in a year, by job, on ground level enough for teams.
    pub yearly: [f32; JOBS],
    /// How many there are of each of the farms' machines.
    pub fleet: Vec<f32>,
    /// How many of each they mean to have: as many as the busiest month asks for.
    pub needs: Vec<f32>,
    pub turns: Option<(GoodId, f32, f32)>,
    /// Pounds to bring a tonne in, over all its tracts, and a carter's hours; and the hectares they
    /// farm.
    pub road: f32,
    pub road_h: f32,
    /// Kilometres of it, for what goes on its own feet.
    pub road_km: f32,
    /// Tonnes that go to town in a day, gliding over a month.
    pub carted: f32,
    pub farmed_ha: f32,
    /// Pounds a hectare that land leaves after everything, over all its tracts, if everything goes
    /// as the farmers mean it to.
    pub rent: f32,
    /// Pounds that came in for goods since the last month was counted, less those paid for
    /// goods; and pounds that the farms have really left in a year, rent not yet taken off.
    pub took: f32,
    pub left: f32,

    // Learnt once a month: what is known here and what ideas and laws have changed.
    pub crops: Vec<bool>,
    /// By good: does anybody here know how to make it out of something else ([`Lay::made_by`])?
    pub made_too: Vec<bool>,
    pub herds: Vec<bool>,
    pub yields: Vec<f32>,
    pub gives: Vec<f32>,
    /// By herd: how many of the beasts of 1750 one that is sold now counts for. Milk and meat were
    /// bettered apart, by different people and in different beasts.
    pub meat: Vec<f32>,
    pub rest: f32,
    pub back: f32,
    pub grows: f32,
    pub common_open: bool,
    /// Hectares of common that were shared out the last time the law had it fenced.
    pub shared_out: f32,

    // From day to day
    pub need: [f32; JOBS],
    pub level: [f32; JOBS],
    /// Hours of the threshing among them that cannot wait: the corn of these days, if what lies in the ricks is to
    /// last until there is new.
    pub bread: f32,
    /// Share of each job that is done, and what teams and machines did of it.
    pub got: [f32; JOBS],
    pub teams: [crate::afield::Teams; JOBS],
    /// Of the work that teams and machines are meant to do, the part for which there were beasts
    /// and feed lately. The rest falls to hands, and whoever hires has to know it beforehand.
    pub drawn: [f32; JOBS],
    /// Hours a working day that are hired, and the share of them there was no work for.
    pub hands: f32,
    pub idle: f32,
    /// How much of what its fields and beasts asked for the farm that hires has done, over some
    /// months. What it cannot keep goes to families ([`held::drifts`]).
    pub kept: f32,
    /// Tonnes that stand ripe, and tonnes reaped and not threshed, by crop; goods at the farm
    /// gates waiting for a cart.
    pub ripe: Vec<f32>,
    pub ricks: Vec<f32>,
    pub gate: Vec<f32>,
    /// What has left the barn in about a year, by good, in measures: all of it, and what never
    /// had to go to town because somebody out here had it, the beasts or the village.
    pub went: Vec<[f32; 2]>,
    /// Share of the town's people who live in its villages. It stands for the above while
    /// nobody has bought anything yet.
    pub villagers: f32,
    pub heads: Vec<f32>,
    /// Beasts parted with and not yet sold or put to another flock; those that farmers would put on
    /// their grass and have not got.
    pub pens: Vec<f32>,
    pub short: Vec<f32>,
    pub restock: Vec<f32>,
    /// Dry tonnes of what would have spoiled that lie in the troughs.
    pub slops: f32,
    /// Share of the hay and of the corn that the beasts wanted and got, and dry tonnes of
    /// corn that they want in a day. Of the corn first those that live on grass, and then pigs and hens.
    pub fed: [f32; 3],
    pub corn_a_day: f32,
    /// Dry tonnes of each kind of it that are to be had, in the order of [`Lay::corn`] ([`crate::feed::to_be_had`]).
    pub fodder: Vec<f32>,
    /// Cubic metres felled, tonnes of firewood cut in the woods and of game shot in a day.
    pub felling: f32,
    /// Pounds that an hour of this week's felling brings, the way to town paid.
    pub fell_pays: f32,
    pub cords: f32,
    /// And the hours a day that those cords take, which are more for a grown tree than for a small one.
    pub cord_hours: f32,
    pub game: f32,
    /// Pounds that this week's felling leaves in the state's forests, and hectares that the state has
    /// taken into keeping round here since it was last told of.
    pub stumpage: f32,
    pub kept_ha: f32,
    /// Hectares that they keep.
    pub forest_ha: f32,
    /// Hours of clearing, hedging and spreading that wait for hands, and the wage at which
    /// they were found worth doing.
    pub backlog: f32,
    pub cleared_at: f32,
    /// Hours that ground still wants which is being broken, by who breaks it ([`crate::breaks::Whose`]); those that were left for it today, of the farm's
    /// hands and of the families'; and those that each of the two could still promise to new ground within a year.
    pub breaks: [f32; 3],
    pub broke: [f32; 2],
    pub could: [f32; 2],

    // Plans of the week
    pub hire: Vec<Hire>,
    pub wants: Vec<Want>,
    pub yards: Vec<Yard>,
    /// Barns and byres, by the farm of forty hectares, and those being built.
    pub barns: f32,
    pub barns_rising: bool,
    /// Pounds that go out in a week, gliding, and pounds the farms would borrow.
    pub outlay: f32,
    pub borrow: f32,
    /// What they can pledge for it: pounds that a lender would see in the barn, and the tract
    /// that earns most.
    pub barn_worth: f32,
    pub best_ground: Option<TractId>,
    /// Share of the farmed land that belongs to landlords.
    pub let_share: f32,
    /// What a hectare leaves its owner in a year, as the last years tell it; how many years of that a
    /// field sells for; and what is up for sale now.
    pub land_rent: f32,
    pub land_years: f32,
    pub sale: Option<crate::estates::Sale>,
    /// Hectares won from the wild since the owners last shared out.
    pub won: f32,
    /// This year's harvest and a usual one, in pounds, and when it was last told of.
    pub harvest: [f32; 2],
    pub told: Day,
    /// When it was last told of that there was no seed.
    pub told_seed: Day,
    /// When its villages last thought about where to sell.
    pub asked_where: Option<Day>,
    /// What is in the hands of all who work on its land.
    pub spades: crate::spades::Spades,
    /// The families of the town who work ground of their own, beside the farm that hires.
    pub small: Small,
    /// Those of its hands who have a part of their wage in corn. Who else is in its pay it asks the books each time ([`crate::week::held`]).
    pub in_corn: Roll,
    /// How the farms stand in trade, and what they have to find within the month for what they had on trust.
    pub trust: board::TrustLine,
    pub bound: f32,
    /// What the teams and machines have used of the barn this morning. The beasts are fed out of what is left.
    #[serde(skip)]
    pub drew: Load,
    /// What has come and gone outside the books since the world was last begun or read ([`crate::account`]).
    #[serde(skip)]
    pub account: crate::account::Account,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct First {
    pub coin: f32,
    pub stores: Vec<(GoodId, f32)>,
}

/// Hours of one trade that are wanted.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Hire {
    pub trade: TradeId,
    /// Hours a day held now.
    pub held: f32,
    /// Up to this wage, so many hours a day more: from the most pressing work down.
    pub steps: [(f32, f32); 4],
    /// Hours a day there is work for all the year round.
    pub steady: f32,
}

/// Something the farms would buy: as much as brings the barn up to `amount`, and what the
/// first of it is worth.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Want {
    pub good: GoodId,
    pub amount: f32,
    pub worth: f32,
    pub day: u8,
    /// To put it into the ground, or to breed from it.
    pub sows: bool,
}

impl TownFarm {
    pub fn new(key: Key, lay: &Lay) -> Self {
        Self {
            key,
            alive: true,
            prices: vec![0.0; lay.goods.len()],
            keeps: vec![0.0; lay.goods.len()],
            lies: vec![judging::Lies::default(); lay.goods.len()],
            crowd: vec![1.0; lay.goods.len()],
            fetches: vec![1.0; lay.goods.len()],
            goes: vec![-1.0; lay.goods.len()],
            carts: vec![0.0; lay.goods.len()],
            in_vain: vec![0.0; lay.goods.len()],
            hold: vec![0.0; lay.goods.len()],
            held_at: vec![0.0; lay.goods.len()],
            told_seed: Day(i32::MIN / 2),
            sows: vec![0.0; lay.crops.len()],
            seeded: vec![1.0; lay.crops.len()],
            seed_at: vec![0.0; lay.goods.len()],
            stands: vec![0.0; lay.crops.len()],
            pays: vec![1.0; lay.herds.len()],
            feeds: vec![1.0; lay.herds.len()],
            comes: vec![u16::MAX; lay.goods.len()],
            gate: vec![0.0; lay.goods.len()],
            went: vec![[0.0; 2]; lay.goods.len()],
            villagers: 1.0,
            on_foot: vec![1.0; lay.herds.len()],
            rears: lay.herds.iter().map(|h| h.reared).collect(),
            breed: vec![crate::breed::Breed::default(); lay.herds.len()],
            churned: vec![0.0; lay.churns.len()],
            made_worth: vec![0.0; lay.churns.len()],
            fleet: vec![0.0; lay.tool_goods.len()],
            needs: vec![0.0; lay.tool_goods.len()],
            crops: vec![false; lay.crops.len()],
            made_too: vec![false; lay.goods.len()],
            herds: vec![false; lay.herds.len()],
            yields: vec![1.0; lay.crops.len()],
            gives: vec![1.0; lay.herds.len()],
            meat: vec![1.0; lay.herds.len()],
            heads: vec![0.0; lay.herds.len()],
            pens: vec![0.0; lay.herds.len()],
            short: vec![0.0; lay.herds.len()],
            restock: vec![0.0; lay.herds.len()],
            ripe: vec![0.0; lay.crops.len()],
            ricks: vec![0.0; lay.crops.len()],
            rest: 1.0,
            back: 1.0,
            grows: 1.0,
            common_open: true,
            shared_out: 0.0,
            got: [1.0; JOBS],
            parts: [1.0; JOBS],
            drawn: [1.0; JOBS],
            kept: 1.0,
            fed: [1.0; 3],
            small: Small::new(lay),
            trust: Default::default(),
            lived: Default::default(),
            bound: 0.0,
            ..Self::default()
        }
    }
    /// The farms of a town that begins with some of the farmers of this one. They know and believe what they did, and the same people do the same work with
    /// the same teams, as well as they did it yesterday.
    ///
    /// Every field stands here with what becomes of it, so that nobody can add one and forget it.
    pub fn begins_with_its_own(&self, key: Key, lay: &Lay) -> TownFarm {
        let TownFarm {
            // What they have heard and believe of prices, and what they have made up their minds about by it.
            wage, harvest_wage, prices, keeps, lies, crowd, fetches, comes, pays, feeds, on_foot, rears, churned, breed, land_rent, land_years,
            // What they know how to do, and how well their crops and beasts bear.
            crops, herds, made_too, yields, gives, meat, rest, back, grows, tools, olds, parts, newer,
            // How well the work was done, and how much of what they bring in stays in the villages.
            drawn, got, fed, kept, went, villagers,

            // Which farms they are, and since when.
            key: _, alive: _, began: _,
            // The barn, the coin and what lies about: it comes along with the land, by hectares, when purse and barn are open (`follows`, and
            // `ground::hand_over` for each tract).
            purse: _, store: _, follows: _, first: _, ricks: _, gate: _, pens: _, slops: _, backlog: _, cleared_at: _, harvest: _, barns: _, let_share: _, farmed_ha: _, spades: _, small: _, in_corn: _,
            // Counted anew on the land and in the barn that they have there: every day,
            need: _, level: _, bread: _, teams: _, hands: _, idle: _, ripe: _, heads: _, short: _, restock: _, corn_a_day: _, broke: _, breaks: _, carted: _, drew: _, account: _,
            // or every week, and the first time within a week.
            goes: _, carts: _, in_vain: _, meets: _, hold: _, held_at: _, sows: _, seeded: _, seed_at: _, stands: _, least: _, made_worth: _, yearly: _, fleet: _, needs: _, turns: _, road: _, road_h: _, road_km: _, rent: _,
            fodder: _, winters: _, felling: _, fell_pays: _, cords: _, cord_hours: _, game: _, stumpage: _, could: _, hire: _, wants: _, outlay: _, borrow: _, barn_worth: _, best_ground: _,
            // What has happened to these farms since it was last told of, asked or shared out.
            took: _, left: _, lent: _, won: _, shared_out: _, common_open: _, sale: _, kept_ha: _, forest_ha: _, told: _, told_seed: _, asked_where: _, barns_rising: _,
            // They owe nothing yet, and nobody has trusted them so far.
            trust: _, bound: _,
            // What has run short of the fodder in their barns they remember like those who stay.
            lived,
            // The steers that are being broken to the yoke come with the ground (`ground::hand_over`). Landings, ponds and ice houses stand where they stand, and are the old town's.
            // And which beasts they mean to buy they think about anew within the week.
            yokes: _, beasts: _, yards: _,
        } = self;
        TownFarm {
            wage: *wage,
            harvest_wage: *harvest_wage,
            prices: prices.clone(),
            keeps: keeps.clone(),
            lies: lies.clone(),
            crowd: crowd.clone(),
            fetches: fetches.clone(),
            comes: comes.clone(),
            pays: pays.clone(),
            feeds: feeds.clone(),
            on_foot: on_foot.clone(),
            rears: rears.clone(),
            churned: churned.clone(),
            breed: breed.clone(),
            land_rent: *land_rent,
            land_years: *land_years,
            crops: crops.clone(),
            herds: herds.clone(),
            made_too: made_too.clone(),
            yields: yields.clone(),
            gives: gives.clone(),
            meat: meat.clone(),
            rest: *rest,
            back: *back,
            grows: *grows,
            tools: *tools,
            olds: *olds,
            parts: *parts,
            newer: newer.clone(),
            drawn: *drawn,
            got: *got,
            fed: *fed,
            kept: *kept,
            // As large a part of its corn as there will stay in the villages here.
            went: went.iter().map(|l| if l[0] > 0.0 { l.map(|x| x / l[0] * 1.0e-3) } else { [0.0; 2] }).collect(),
            villagers: *villagers,
            lived: lived.told(1.0),
            ..TownFarm::new(key, lay)
        }
    }
    /// Of what the farms bring in of a good, the share that is eaten, burnt or worked up in the
    /// country itself and not carted to town and back.
    pub fn stays(&self, good: usize) -> f64 {
        let Some([all, here]) = self.went.get(good) else { return 0.0 };
        if *all > 0.0 { (here / all).clamp(0.0, 1.0) as f64 } else { self.villagers as f64 }
    }
    /// So much has left the barn, and so much of it for somebody out here.
    pub fn leaves(&mut self, good: usize, all: f32, here: f32) {
        if let Some(l) = self.went.get_mut(good) { (l[0], l[1]) = (l[0] + all, l[1] + here); }
    }
    pub fn price(&self, good: u16) -> f64 { self.prices.get(good as usize).copied().unwrap_or(0.0) as f64 }
    /// Pounds that a measure is worth to whoever has it: what it brings this week, or what it is worth to keep it.
    pub fn worth(&self, good: u16) -> f64 { self.price(good).max(self.keeps.get(good as usize).copied().unwrap_or(0.0) as f64) }
    /// How much of a good lies in the ricks, and how much stands ripe on the fields.
    pub fn to_come(&self, lay: &Lay, good: u16) -> [f64; 2] {
        let mut sum = [0.0f64; 2];
        for (c, crop) in lay.crops.iter().enumerate() {
            let Some((_, n)) = crop.gives.iter().find(|g| g.0 == good) else { continue };
            sum[0] += (self.ricks[c] * n) as f64;
            sum[1] += (self.ripe[c] * n) as f64;
        }
        sum
    }
}

/// Goods to be entered in the books together.
#[derive(Clone, Debug, Default)]
pub struct Load(pub Vec<(GoodId, f32)>);
impl Load {
    pub fn add(&mut self, good: GoodId, n: f32) {
        if n <= 0.0 { return; }
        match self.0.iter_mut().find(|l| l.0 == good) {
            Some(l) => l.1 += n,
            None => self.0.push((good, n)),
        }
    }
    pub fn of(&self, good: GoodId) -> f32 { self.0.iter().find(|l| l.0 == good).map_or(0.0, |l| l.1) }
    pub fn whole(&self) -> Vec<(GoodId, Amount)> {
        self.0.iter().map(|(g, n)| (*g, Amount::from_f64(*n as f64))).filter(|(_, n)| n.is_some()).collect()
    }
}

/// What a farm has used up is taken out of its barn, each thing by itself: hay for a cow and meal for a pig do not need one another, and a run in the books does
/// only as much of all as there is of the scarcest. Written as one, a day on which the hay was gone fed every beast of the town for nothing: on planet 7 half
/// of the corn that they ate in 1752 was never taken out of any barn.
pub(crate) fn use_up(what: &Load, town: TownId, store: StoreId, out: &mut Tray) {
    for good in what.whole() { out.book(Party::Farms(town), TAG_DAILY, BookAct::Run { store, takes: vec![good], gives: Vec::new(), why: Why::UsedUp, rest: books::Rest::Usual }); }
}

/// Puts the hands and the machines of each town to its work, the most pressing first, and
/// finds out what share of each job is done today. The great farm and the families each have
/// their own work and their own hands. The teams and machines are the great farm's and go to
/// both, to each as far as it needs them; what they cost for the families is owed for.
pub(crate) fn hands(f: &mut Fields, look: &Look, tray: &mut Tray) {
    let Fields { towns, lay, .. } = f;
    let lay = &*lay;
    let trays: Vec<Tray> = towns
        .par_iter_mut()
        .enumerate()
        .map(|(t, tf)| {
            let mut out = Tray::new();
            // Until the purse is open neighbours lend each other a hand.
            let Some(store) = tf.store.filter(|_| tf.alive) else {
                tf.got = [1.0; JOBS];
                tf.small.got = [1.0; JOBS];
                tf.broke = [0.0; 2];
                return out;
            };
            // Before the families' ground is shared out neighbours do all of it between them.
            let together = !tf.small.shared;
            let (mut wants, mut first) = ([0.0f32; 2], [0.0f32; 2]);
            for job in 0..JOBS {
                let need = tf.small.need[job];
                if need <= 0.0 { continue; }
                let hands = need * crate::week::by_hand(lay, tf, job, tf.small.level[job] / need);
                wants[(job == BEASTS) as usize] += hands;
                // The bread of these days is threshed first as well.
                let part = if job == THRESHING { (tf.small.bread / need).min(1.0) } else { (job != WEEDING && IN_SEASON.contains(&job)) as u8 as f32 };
                first[(job == BEASTS) as usize] += hands * part;
            }
            let [theirs, on_new] = held::hands(look, &mut tf.small, wants, first);
            tf.small.hands = theirs;
            let on_new = if together { 0.0 } else { on_new * WORKING };
            let mut left = [tf.hands * WORKING, if together { f32::INFINITY } else { theirs * WORKING - on_new }].map(|h| h * tf.spades.does(look));
            let mut by_hand = [0.0f32; 2];
            let whole = left[0];
            // Nobody ploughs in April for next year's bread while this year's lies in the ricks and his children cry
            // for it. So much of the threshing comes before everything else, and only the rest of it waits for a wet day.
            let flail = |need: f32, level: f32, bread: f32| if need > 0.0 { bread.min(need) * crate::week::by_hand(lay, tf, THRESHING, level / need) } else { 0.0 };
            let bread = [flail(tf.need[THRESHING], tf.level[THRESHING], tf.bread).min(left[0]), flail(tf.small.need[THRESHING], tf.small.level[THRESHING], tf.small.bread).min(left[1])];
            for (left, bread) in left.iter_mut().zip(bread) { *left -= bread; }
            let (mut asked, mut in_the_woods) = ([0.0f32; 2], 0.0);
            // A team and a machine work as long as whoever minds them.
            let day_hours = (cost::day_hours(look, TownId(t as u32)) * cost::by_daylight(look)) as f32;
            let mut machines: Vec<f32> = tf.fleet.iter().map(|n| n * day_hours).collect();
            let mut used = Load::default();
            // What is to be sown the teams do not get either.
            let seeds: Vec<f32> = (0..lay.goods.len() as u16).map(|k| crate::seed::in_barn(lay, tf, k)).collect();
            let seed = |g: GoodId| lay.good(g).map_or(0.0, |k| seeds[k as usize]);
            for job in order(tf.fell_pays, tf.small.hour.max(tf.wage)) {
                if job == THRESHING { for (left, bread) in left.iter_mut().zip(bread) { *left += bread; } }
                let both = [tf.need[job], tf.small.need[job]];
                let need = both[0] + both[1];
                if need <= 1e-4 {
                    (tf.got[job], tf.small.got[job]) = (1.0, 1.0);
                    continue;
                }
                let theirs = both[1] / need;
                // The team they mean to have, and beside it whatever other beasts stand in the yard:
                // nobody digs because he would rather have horses than the oxen that are there. What is new they go behind only on the land of those who have
                // taken to it: once every town with a horse in its yard had half of its weeding done by a hoe of which nobody there had heard.
                let mean: Vec<(Tool, &HelperLay, f32)> = tf.using(job).filter_map(|(tool, part)| Some((tool, lay.helpers.get(tool.helper as usize)?, part))).collect();
                let here = TownId(t as u32);
                let others = lay.tools_for[job].iter().filter(|k| !mean.iter().any(|m| m.0.helper == **k)).map(|k| &lay.helpers[*k as usize]);
                let others = others.filter(|h| h.burns.iter().any(|(g, _)| cost::works_years(look, *g).is_some() && look.books.has(store, *g).is_some()));
                let others: Vec<(&HelperLay, f32, f32, bool)> = others.map(|h| (h, does_here(look, here, h) as f32, tf.land_of(look, lay, here, h), false)).filter(|o| o.2 > 0.0).collect();
                let level = (tf.level[job] + tf.small.level[job]).min(need);
                let (mut done, mut minds, mut most) = (0.0, 0.0, 0.0);
                tf.teams[job] = crate::afield::Teams::default();
                let mut runs: Vec<(&HelperLay, f32)> = Vec::new();
                // Each of the two that are meant has its own part of the land. Whatever else stands in
                // the yards does what those leave.
                let parts = mean.iter().map(|m| (m.1, m.0.does, m.2, true)).chain(others);
                for (h, does, part, own) in parts {
                    let whole = level * part * h.share / does;
                    let mut hours = (whole - if own { 0.0 } else { done / does }).max(0.0).min(machines[h.good as usize]);
                    let turns = tf.turns.filter(|_| h.kwh > 0.0).map(|(g, n, _)| (g, n * h.kwh));
                    for (g, n) in h.burns.iter().copied().chain(turns) {
                        if hours <= 0.0 { break; }
                        // Without a shoe it goes all the same.
                        if look.facts.is_kit(g) { continue; }
                        let has = look.books.has(store, g).to_f64() as f32;
                        if cost::works_years(look, g).is_some() {
                            // With half the beasts half of it gets done.
                            let stands = stands(look, h, does, tf.yearly[job] * part).find(|s| s.0 == g).map_or(0.0, |s| s.1);
                            hours = hours.min(whole * (has / stands.max(1e-9)).min(1.0));
                        } else {
                            // An idle team eats too, but what is not in the barn it cannot eat.
                            let there: f32 = feed(lay, g).into_iter().map(|(g, times)| (look.books.has(store, g).to_f64() as f32 - used.of(g) - seed(g)).max(0.0) / times).sum();
                            hours = hours.min(there / n.max(1e-9));
                        }
                    }
                    if hours <= 0.0 { continue; }
                    machines[h.good as usize] -= hours;
                    done += hours * does;
                    minds += hours * h.mind;
                    if hours * does > most {
                        most = hours * does;
                        tf.teams[job].helper = lay.helpers.iter().position(|k| std::ptr::eq(k, h)).map_or(crate::plot::NONE, |k| k as u16);
                    }
                    tf.teams[job].part = (done / level.max(1e-6)).min(1.0);
                    runs.push((h, hours));
                    if !own && done >= level * h.share * 0.999 { break; }
                }
                let could: f32 = mean.iter().map(|m| level * m.1.share * m.2).sum();
                if could > 1e-3 {
                    let now = (done / could).min(1.0);
                    tf.drawn[job] += (now - tf.drawn[job]) * 0.1;
                }
                let hand = (need - done + minds).max(0.0);
                let mut got = [1.0f32; 2];
                for (side, part) in [1.0 - theirs, theirs].into_iter().enumerate() {
                    let hand = hand * part;
                    if hand > left[side] { got[side] = left[side] / hand; }
                    left[side] = (left[side] - hand).max(0.0);
                }
                asked[(job == BEASTS) as usize] += hand * theirs;
                if job == FELLING { in_the_woods = hand * theirs; }
                (tf.got[job], tf.small.got[job]) = (got[0], got[1]);
                for (side, part) in [1.0 - theirs, theirs].into_iter().enumerate() {
                    let row = &mut tf.account.work[job][side];
                    for (sum, x) in row.iter_mut().zip([both[side], done * part * got[side], hand * part * got[side], both[side] * (1.0 - got[side])]) { *sum += f64::from(x); }
                    let month = &mut tf.account.months[look.day.month().0 as usize % 12][side];
                    month[0] += f64::from(hand * part * got[side]);
                    by_hand[side] += hand * part * got[side];
                    if IN_SEASON.contains(&job) { month[1] += f64::from(hand * part * (1.0 - got[side])); }
                }
                // So much of the work with teams was done, for the one and for the other.
                let [ours, own] = [got[0] * (1.0 - theirs), got[1] * theirs];
                // They owe for it what a team and its plough really cost, and more than the great farm,
                // because each has it for a few days only. By the same they reckon what ground is
                // worth to them ([`held::would_hold`]).
                let each: f64 = mean.iter().map(|(tool, h, part)| *part as f64 * without_hands(h, tool, tf.wage as f64)).sum();
                tf.small.owes += done * own * each as f32 * (1.0 + look.given(&SMALL_DEARER) as f32);
                let got = ours + own;
                for (h, hours) in runs {
                    // What nobody had the hands for is left to the next.
                    machines[h.good as usize] += hours * (1.0 - got);
                    let hours = hours * got;
                    let turns = tf.turns.filter(|_| h.kwh > 0.0).map(|(g, n, _)| (g, n * h.kwh));
                    for (g, n) in h.burns.iter().copied().chain(turns) {
                        let mut wants = n * hours;
                        for (g, times) in cheapest_feed(lay, tf, g) {
                            let takes = (wants * times).min((look.books.has(store, g).to_f64() as f32 - used.of(g) - seed(g)).max(0.0));
                            if takes > 0.0 { used.add(g, takes); }
                            wants -= takes / times;
                            if wants <= 0.0 { break; }
                        }
                    }
                    used.add(lay.tool_goods[h.good as usize], hours * (1.0 + h.upkeep) / h.life);
                }
            }
            // New ground has what is left of the day.
            for (n, left) in left.iter_mut().enumerate() {
                if n == 1 { *left += on_new; }
                let wants = if n == 0 { tf.breaks[0] } else { tf.breaks[1] + tf.breaks[2] };
                tf.broke[n] = (wants / crate::breaks::SEASON).min(*left);
                *left -= tf.broke[n];
                by_hand[n] += tf.broke[n];
            }
            for (n, had) in [tf.hands * WORKING, if together { 0.0 } else { tf.small.hands * WORKING }].into_iter().enumerate() {
                let row = &mut tf.account.gave[n];
                (row[0], row[1]) = (row[0] + f64::from(had), row[1] + f64::from(tf.broke[n]));
            }
            held::keeps(look, &mut tf.small, asked, in_the_woods);
            let (wants, done) = IN_SEASON.iter().fold((0.0, 0.0), |a, j| (a.0 + tf.need[*j], a.1 + tf.need[*j] * tf.got[*j]));
            if wants > 1.0 { tf.kept += (done / wants - tf.kept) / look.given(&CARE_DAYS) as f32; }
            tf.idle = if whole > 0.0 { left[0] / whole } else { 0.0 };
            tf.small.owes += tf.spades.wears(look, lay, store, by_hand, &mut used);
            for (g, n) in &used.0 { if let Some(k) = lay.good(*g) { tf.leaves(k as usize, *n, *n); } }
            tf.account.took(lay, Way::Teams, &Load::default(), &used);
            use_up(&used, TownId(t as u32), store, &mut out);
            tf.drew = used;
            out
        })
        .collect();
    for t in trays { tray.join(t); }
}

/// What came off the land today goes into ricks, pens and barns; what the beasts want comes
/// out of them. And tomorrow's work is counted up.
pub(crate) fn barns(f: &mut Fields, look: &Look, days: Vec<TownDay>, tray: &mut Tray) {
    let Fields { towns, lay, .. } = f;
    let lay = &*lay;
    // Of a town that is no more nobody goes out. For good its people had gone on shooting as much game and felling as much wood every day as on its last one, though neither was taken out
    // of any wood, and it was carried into lofts where nobody lived.
    let trays: Vec<Tray> = towns.par_iter_mut().zip(days).enumerate().map(|(t, (tf, d))| if tf.alive { barn(look, lay, TownId(t as u32), tf, d) } else { Tray::new() }).collect();
    for t in trays { tray.join(t); }
}

/// Days until a good comes in anew, and some weeks more until it is dry and threshed.
pub(crate) fn until_new(comes: &[u16], good: u16, today: Day) -> f32 {
    let day = comes.get(good as usize).copied().filter(|d| *d != u16::MAX);
    day.map_or(0, |d| (d as i32 - today.of_year()).rem_euclid(calendar::DAYS_IN_YEAR)) as f32 + 30.0
}

fn barn(look: &Look, lay: &Lay, town: TownId, tf: &mut TownFarm, d: TownDay) -> Tray {
    let mut out = Tray::new();
    let [d, small]: [Side; 2] = d.sides;
    if tf.account.turned.len() < d.turned.len() { tf.account.turned.resize(d.turned.len(), [0.0; 6]); }
    for (a, b) in tf.account.turned.iter_mut().zip(&d.turned) { a.iter_mut().zip(b).for_each(|(a, b)| *a += f64::from(*b)); }
    for (n, side) in [&d, &small].into_iter().enumerate() { tf.account.day(lay, n, side); }
    for k in 0..2 { tf.harvest[k] += small.harvest[k]; }
    held::barn(look, lay, town, tf, &small, &mut out);
    let who = Party::Farms(town);
    let year = calendar::DAYS_IN_YEAR as f32;
    tf.need = d.need;
    tf.level = d.level;
    tf.ripe.clone_from(&d.ripe);
    tf.corn_a_day = d.corn;
    for k in 0..2 { tf.harvest[k] += d.harvest[k]; }
    let mut comes = vec![0.0f32; lay.goods.len()];

    // Ricks are threshed through the winter, so most in the weeks after the harvest.
    tf.bread = 0.0;
    let thresh_days = look.given(&THRESH_DAYS) as f32 / 2.0;
    for (c, crop) in lay.crops.iter().enumerate() {
        tf.ricks[c] += d.reaped[c];
        for (k, n) in &crop.gives { tf.account.add(Way::Reaped, *k as usize, d.reaped[c] * n); }
        if tf.ricks[c] <= 0.0 { continue; }
        let hours_t = crop.hours[THRESHING] / crop.yields.max(1e-6);
        let done = if hours_t > 0.0 {
            let pace = tf.ricks[c] / thresh_days + 0.01f32.min(tf.ricks[c]);
            let pace = pace.min(tf.ricks[c]);
            work(tf, THRESHING, pace * hours_t, 1.0);
            tf.bread += tf.ricks[c] / until_new(&tf.comes, crop.gives[0].0, look.day) * hours_t;
            pace * tf.got[THRESHING]
        } else {
            tf.ricks[c]
        };
        if tf.store.is_none() { continue; }
        tf.ricks[c] -= done;
        for (k, n) in &crop.gives { comes[*k as usize] += done * n; }
    }

    let Some(store) = tf.store.filter(|_| tf.alive) else { return out };

    let mut eaten = Load::default();
    crate::seed::rations(look, lay, tf, store, &d, &mut eaten);
    tf.account.took(lay, Way::SownStore, &Load::default(), &eaten);
    for (k, _) in &lay.corn { tf.small.no_use(lay, *k, eaten.of(lay.goods[*k as usize])); }
    let threshed = comes.clone();
    let mut before = eaten.clone();
    // Feeding. The cheapest first, by what a dry tonne would fetch. Not of the seed.
    let serve = |tf: &TownFarm, list: &[(u16, f32)], wanted: f32, eaten: &mut Load| -> f32 {
        if wanted <= 1e-6 { return 1.0; }
        let mut order: Vec<(f32, usize)> = list.iter().enumerate().map(|(n, (k, dry))| (tf.worth(*k) as f32 / dry, n)).collect();
        order.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        let mut lacks = wanted;
        for (_, n) in order {
            let (k, dry) = list[n];
            let good = lay.goods[k as usize];
            let there = look.books.has(store, good).to_f64() as f32 - tf.drew.of(good) - eaten.of(good) - crate::seed::in_barn(lay, tf, k);
            let takes = (lacks / dry).min(there).max(0.0);
            eaten.add(good, takes);
            lacks -= takes * dry;
            if lacks <= 0.0 { break; }
        }
        1.0 - (lacks / wanted).clamp(0.0, 1.0)
    };
    crate::winter::walk(tf, &d);
    // What went bad since yesterday is for the pigs, and what is left of yesterday's milk.
    let mut bucket: Vec<(usize, f32)> = Vec::new();
    let slops = crate::feed::gone_bad(look, lay, tf, store, d.corn * 7.0 - tf.slops, true, |k, good, n, lies| if lies { eaten.add(good, n) } else { bucket.push((k, n)) });
    for (k, n) in bucket { tf.account.add(Way::Bucket, k, n); }
    tf.account.took(lay, Way::Slops, &before, &eaten);
    before = eaten.clone();
    let there = tf.slops + slops;
    let of_it = there.min(d.corn);
    tf.slops = there - of_it;
    let fed = if d.corn > 0.0 { of_it / d.corn } else { 0.0 };
    let hay = serve(tf, &lay.rough, d.hay, &mut eaten);
    let corn = fed + (1.0 - fed) * serve(tf, &lay.corn, d.corn * (1.0 - fed), &mut eaten);
    // What the horses and cows of the families lack that are worth it comes out of the same barn, or from the market through it, into their bins. They owe for it, as for
    // the days of the teams, and pay at the threshing.
    let had = eaten.clone();
    serve(tf, &lay.corn, tf.small.lacks, &mut eaten);
    let costs: f64 = eaten.0.iter().filter_map(|(g, n)| Some((n - had.of(*g)) as f64 * tf.worth(lay.good(*g)?))).sum();
    for (at, (k, _)) in lay.corn.iter().enumerate() {
        let good = lay.goods[*k as usize];
        let n = eaten.of(good) - had.of(good);
        tf.small.bin[at][0] += n;
        tf.small.no_use(lay, *k, n);
    }
    tf.small.owes += costs as f32;
    tf.account.took(lay, Way::Fed, &before, &eaten);
    // What the barn gave today is what they have in them tomorrow.
    tf.fed = [hay, corn, corn];

    // The herds
    let mut all = 0.0;
    for (h, herd) in lay.herds.iter().enumerate() {
        let heads = d.heads[h];
        tf.heads[h] = heads;
        all += heads;
        if heads > 0.0 {
            work(tf, BEASTS, heads * herd.hours / year, if herd.milked { 1.0 } else { 0.0 });
            let fed = hay * herd.grass + corn * tf.feeds[h] * (1.0 - herd.grass);
            let gives = heads * tf.gives[h] / year * maths::lerp(crate::feed::GIVES_THIN, 1.0, fed as f64) as f32 * (0.3 + 0.7 * tf.got[BEASTS]);
            for (k, n) in &herd.gives { comes[*k as usize] += gives * n; }
            if d.calves[h] > 0.0 {
                let tonnes: f32 = herd.calf.iter().map(|(k, n)| n * look.facts.goods[lay.goods[*k as usize]].weight_t as f32).sum();
                work(tf, BEASTS, d.calves[h] * tonnes * DEAD_WEIGHT as f32 * look.given(&KILL_HOURS) as f32, 0.0);
                for (k, n) in &herd.calf { comes[*k as usize] += d.calves[h] * n * tf.meat[h]; }
            }
        }
        tf.pens[h] = (tf.pens[h] + d.off[h] - d.placed[h]).max(0.0);
        let good = lay.goods[herd.good as usize];
        tf.short[h] = d.short[h];
        // A heifer off the hill makes a cow: what one kind of herd parts with can go to another.
        for o in (0..lay.herds.len()).filter(|o| *o != h && lay.herds[*o].good == herd.good) {
            let takes = (d.short[h] - tf.pens[h]).min(tf.pens[o] - d.short[o]).max(0.0);
            tf.pens[o] -= takes;
            tf.pens[h] += takes;
        }
        // Whoever has grass for more makes up new flocks from what his neighbours part with, and buys where that is not enough: as long as one
        // is worth more to breed from than it costs.
        let lacks = d.short[h] - tf.pens[h];
        let looks = lacks > 0.0 && tf.breed[h].buys();
        if looks {
            // Not those that draw his plough: they stand in the same yard, and every horse that was bought for a team went out onto
            // the grass the next morning, to be a mare, while the team was sent for again at any price.
            let there = look.books.has(store, good).to_f64() as f32 - eaten.of(good) - tf.hold[herd.good as usize];
            // One that is better bred stands in the barn for more than one of 1750, and is one in the pen.
            let takes = (there / tf.meat[h]).min(lacks).max(0.0);
            eaten.add(good, takes * tf.meat[h]);
            tf.pens[h] += takes;
        }
        tf.restock[h] = if d.short[h] > 0.0 { tf.pens[h].min(d.short[h]) / d.short[h] * 0.1 } else { 0.0 };
        let sold = (tf.pens[h] - d.short[h]).max(0.0) * 0.2;
        tf.pens[h] -= sold;
        // Some of the steers go under the yoke for a winter instead ([`crate::breed::yokes`]), each to be one ox.
        let mut sold = sold + d.sale[h];
        for y in tf.yokes.iter_mut().filter(|y| y.from == herd.good) {
            let led = y.wants.min(sold);
            sold -= led;
            y.wants -= led;
            y.learns += led;
        }
        let sold = sold * tf.meat[h];
        let [walks, killed] = crate::breed::past_it(lay, tf, h, d.aged[h], looks);
        let sold = sold + walks;
        comes[herd.good as usize] += sold * tf.on_foot[h];
        let killed = sold * (1.0 - tf.on_foot[h]) + killed;
        if killed > 0.0 {
            work(tf, BEASTS, killed * herd.weight * look.given(&KILL_HOURS) as f32, 0.0);
            for (k, n) in &herd.killed { comes[*k as usize] += killed * n; }
        }
    }
    for n in 0..tf.yokes.len() {
        let y = &mut tf.yokes[n];
        let done = y.learns / look.given(&YOKE_DAYS) as f32;
        y.learns -= done;
        comes[y.into as usize] += done;
        work(tf, BEASTS, done * look.given(&YOKE_HOURS) as f32, 0.0);
    }
    // And beasts that stand in the yard for sale and bring less there than under the knife are killed after all. Nobody lets
    // eight hundred cattle stand there for a year because nobody gives anything for them alive.
    for (h, herd) in lay.herds.iter().enumerate() {
        let good = lay.goods[herd.good as usize];
        if tf.wants.iter().any(|w| w.good == good) { continue; }
        let spare = (look.books.has(store, good).to_f64() as f32 - eaten.of(good) - tf.hold[herd.good as usize]).max(0.0);
        let killed = spare / look.given(&KILLED_OFF_DAYS) as f32 * (1.0 - tf.on_foot[h]) * tf.got[BEASTS];
        if killed <= 0.0 { continue; }
        eaten.add(good, killed);
        work(tf, BEASTS, killed * herd.weight * look.given(&KILL_HOURS) as f32, 0.0);
        for (k, n) in &herd.killed { comes[*k as usize] += killed * n; }
    }
    if all <= 0.0 { tf.fed = [1.0; 3]; }
    if let Some(k) = lay.ids.manure.filter(|k| tf.price(*k) > tf.road as f64) { comes[k as usize] += d.dung; }

    // Out of the woods
    if tf.felling + tf.cords > 0.0 {
        work(tf, FELLING, tf.felling * look.given(&FELL_HOURS) as f32 + tf.cord_hours, 0.8);
        let done = tf.felling * tf.got[FELLING];
        if let Some(k) = lay.ids.firewood { comes[k as usize] += tf.cords * tf.got[FELLING]; }
        if let Some(k) = lay.ids.timber { comes[k as usize] += done; }
        if let Some(k) = lay.ids.firewood { comes[k as usize] += done * look.given(&BRANCHES_T) as f32; }
        if let Some(k) = lay.ids.bark { comes[k as usize] += done * look.given(&BARK_T) as f32; }
    }
    // Hunters are their own masters where families have hands to spare (`held`).
    if tf.game > 0.0 && !tf.small.shared {
        work(tf, OTHER, tf.game * look.given(&GAME_HOURS) as f32, 0.0);
        let done = tf.game * tf.got[OTHER];
        if let Some(k) = lay.ids.meat { comes[k as usize] += done; }
        if let Some(k) = lay.ids.hides { comes[k as usize] += done * look.given(&GAME_HIDES) as f32; }
    }
    if tf.backlog > 0.0 {
        let pace = tf.backlog / 40.0;
        let done = pace * tf.got[OTHER];
        work(tf, OTHER, pace, 0.5);
        tf.backlog = (tf.backlog - done).max(0.0);
    }

    for (k, (n, t)) in comes.iter().zip(&threshed).enumerate() { tf.account.add(Way::Herds, k, n - t); }
    before = eaten.clone();
    let fresh = comes.clone();
    // Milk does not wait for a cart that comes on Friday.
    let hours = crate::dairy::churn(look, lay, tf, store, &mut comes, &mut eaten);
    if hours > 0.0 { work(tf, BEASTS, hours, 0.0); }
    tf.account.took(lay, Way::Churned, &before, &eaten);
    for (k, (n, t)) in comes.iter().zip(&fresh).enumerate() { tf.account.add(Way::MadeUp, k, n - t); }

    // A year is forgotten bit by bit.
    for l in &mut tf.went { *l = l.map(|x| x * (1.0 - 1.0 / year)); }
    for (g, n) in &eaten.0 { if let Some(k) = lay.good(*g) { tf.leaves(k as usize, *n, *n); } }

    // To market, by the farms' own hands and teams. It takes the hours that the way takes, and
    // not more of them because an hour is paid worse this month. What the
    // country itself eats and burns is not carted to town and back: it lies in the barns of
    // the villages, and only the rest has to wait for a cart.
    let mut brought = Load::default();
    let mut tonnes = 0.0;
    let mut droves = 0.0;
    let (drove_t, thins) = (look.given(&DROVE_T) as f32, look.given(&WALK_THINS) as f32);
    let day_hours = cost::day_hours(look, town) as f32;
    for (k, n) in comes.iter().enumerate() {
        tf.gate[k] += n;
        if tf.gate[k] <= 0.0 { continue; }
        let g = &look.facts.goods[lay.goods[k]];
        let stays = tf.stays(k) as f32;
        let (weight, moved) = match g.travels {
            // A drove is some days on the road, with a man and a dog behind it, and is thinner for
            // every day of it. Until it is there it is counted with what waits at the gates.
            Travels::OnFoot => {
                let days = (tf.road_km / lay.walks[k].max(1.0)).max(1.0);
                droves += tf.gate[k] * g.weight_t as f32 / drove_t * day_hours;
                tf.gate[k] *= 1.0 - thins;
                (0.0, 1.0 / days)
            }
            _ => (g.weight_t as f32 * (1.0 - stays), stays + (1.0 - stays) * tf.got[CARTING]),
        };
        tonnes += tf.gate[k] * weight;
        let goes = tf.gate[k] * moved;
        tf.gate[k] -= goes;
        brought.add(lay.goods[k], goes);
    }
    work(tf, CARTING, tonnes * tf.road_h, 0.9);
    if droves > 0.0 { work(tf, OTHER, droves, 0.0); }
    tf.carted += (tonnes * tf.got[CARTING] - tf.carted) / rate::MONTH as f32;

    use_up(&eaten, town, store, &mut out);
    let gives = brought.whole();
    if !gives.is_empty() { out.book(who, TAG_DAILY, BookAct::Run { store, takes: Vec::new(), gives, why: Why::Grown, rest: books::Rest::Usual }); }
    crate::yards::run(look, lay, town, tf, store, &mut out);
    if let Some(trade) = lay.ids.farmhand { work(tf, OTHER, crate::yards::wants(tf, trade), 0.0); }
    out
}

fn work(tf: &mut TownFarm, job: usize, hours: f32, level: f32) {
    tf.need[job] += hours;
    tf.level[job] += hours * level;
}
