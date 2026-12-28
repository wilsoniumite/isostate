//! A usual year of the old country: the one plan for its first day ([`board::TownYear`]).
//!
//! A country that has lived in the same ways for centuries is in balance with itself. What its
//! people buy with what they earn is just what they make, and what they make takes just the hours
//! they have. So the plan is a ring, and is gone round until it closes:
//!
//! 1. people of every trade have an income, and buy with it (`people` says what);
//! 2. that has to be made, by the way that costs least here, at a bench, in a plant or in a pit,
//!    and so has everything that goes into it, down to the field and the ore;
//! 3. all of it takes hours of this trade and that; so many people live by each trade as have
//!    those hours, and are paid for them;
//! 4. whoever owns the ground and the plants has what is over, and buys too.
//!
//! Of every pound that is paid in the end somebody has the pay and somebody the rent. So as long as everybody spends what
//! he has there is work for all hands, and everybody can be thought to be paid for all of his hours.
//! Where the plan leaves hands idle somebody keeps what he has, or asks for something that is not there. And where a town has more hands than its land asks for, more is made there for
//! others: so spinning and smithing come to stand where the fields are few, and not by lot.
//!
//! Nothing of it is a target. It is what these rules, prices and facts say an old country is, and
//! if they are wrong it is wrong with them.

use crate::given::*;
use crate::memory::{fleeting, of, put, quick};
use crate::mine;
use crate::open::Outcrop;
use crate::sums::{known, plant_of};
use base::*;
use board::{FolkYear, HandHours, Households, LivesOn, Look, Opening, SpentHours, Takes, TownYear, WorkPlace, WorkYear, YearAsks};
use facts::load::suits;
use facts::{BuildKind, Task, Travels};
use rayon::prelude::*;

/// Steps down the chain in each of them. The next round goes on where this one stopped.
const STEPS: usize = 4;
/// How much of a gap between hands and work is made good in one round.
const TOWARDS: f64 = 0.4;

/// One way of making a good in one town, by the run.
#[derive(Clone, Debug)]
struct Way {
    recipe: RecipeId,
    place: Place,
    takes: Vec<(GoodId, f64)>,
    hours: Vec<(TradeId, f64)>,
    /// Pounds for a measure of the main thing, everything counted.
    each: f64,
    /// Which part of all that is made here is made in this way. Where it `hangs` on something that only falls off beside
    /// something else that is as far as there is enough of that ([`OldYear::fed`]), and the shares of the others are among themselves.
    share: f64,
    hangs: bool,
    /// Turbines behind a wall: which valley, and measures a year that it gives. No more than that is made so, and as much of it
    /// as is wanted, for it was only built where it costs less than any other way.
    dam: Option<(crate::water::Fall, f64)>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Place { Home, Plant(BuildId), Yard(BuildId) }

/// Somewhere a good is dug, and how.
struct Pit {
    at: Outcrop,
    recipe: RecipeId,
    build: BuildId,
    takes: Vec<(GoodId, f64)>,
    hours: Vec<(TradeId, f64)>,
    /// Pounds for a measure at the pit, and measures a year that the ore near it could give for as
    /// long as anybody reckons ahead.
    each: f64,
    could: f64,
}

/// People who live in one way.
#[derive(Clone, Debug)]
struct Living {
    lives: LivesOn,
    trade: Option<TradeId>,
    school: f64,
    share: f64,
    hours: HandHours,
    /// What a pound more is worth to them, pounds that an hour of rest is, and what they have for hire and for the bench by that.
    worth: f64,
    rest: f64,
    /// How much likelier than in the best conditions they die.
    dangers: [f64; 3],
    offers: HandHours,
    spent: SpentHours,
    income: [f64; 3],
    /// Hours a year of servants that a head of them keeps.
    keeps: Option<(TradeId, f64)>,
}

impl Living {
    /// Does he live from what belongs to him?
    fn owns(&self) -> bool { self.trade.is_none() && self.lives != LivesOn::Savings }
}

/// The plan as far as it has got. Prices are looked for at the same time as the plan is made
/// (`world`), so it is taken up again whenever they have moved.
pub struct OldYear {
    shows: Vec<Outcrop>,
    // Measures a year by town and good.
    need: Vec<Vec<f64>>,
    make: Vec<Vec<f64>>,
    beside: Vec<Vec<f64>>,
    /// What each pit gives, in the order of the outcrops of that good.
    digs: Vec<Vec<f64>>,
    /// Tonnes that are dug in a year at each spot of a bed.
    dug_at: std::collections::BTreeMap<(BedId, Spot), f64>,
    folk: Vec<Vec<Living>>,
    /// How much of what is made for others each town makes, beside what it uses itself.
    drawn: Vec<f64>,
    /// Of the people of each town, the part that lives in its villages.
    country: Vec<f64>,
    /// Pounds a year that all owners of the country have.
    owners: f64,
    /// The part of the rents of the land that there is coin for in the end.
    pays_rent: f64,
    /// By recipe: how far a way that takes something which only falls off beside something else is gone, by how much of that there
    /// is. 1 for all others ([`Plan::ration`]).
    fed: Vec<f64>,
    /// By good: of what there is of it, the part that somebody takes. 1 where nobody has reckoned yet.
    taken: Vec<f64>,
    /// By good: does it burn, and is there no way here of making or digging any? Then there is what falls off beside other things, and
    /// it is as dear as that is scarce ([`OldYear::wanted_over`]).
    left_to_burn: Vec<bool>,
    /// Goods that somebody here knows a way to make for their own sake.
    can_make: Vec<bool>,
    /// Of everything that can only fall off and is parted among those who would have it: how many times its price they could give before they made
    /// their thing in another way.
    rationed: Vec<(GoodId, f64)>,
    /// Measures a year of each good that all pits together could give for as long as anybody reckons ahead, whether or not anybody digs so much.
    could_dig: Vec<f64>,
    /// By town and good: pounds for a measure of current and gas, by the ways in which works make them there ([`Plan::made_at`]).
    made_at: Vec<Vec<f64>>,
    /// By good: pounds for which it is made on purpose by the cheapest way in the cheapest town. Nought for what nobody makes.
    to_make: Vec<f64>,
    /// By good: measures of corn that the farms of the country grow in a year beyond what is asked of them ([`OldYear::sow_more`]).
    barns: Vec<f64>,
    pub harvests: Harvests,
}

/// What is reaped once a year and goes bad, and what of it is lost by whoever works it up in a campaign of some months
/// (`campaign_months` of a recipe).
///
/// A sugar house has beets from October on, and by January half of them are rotten. The plan had them as fresh in the last week as
/// in the first. How large the plant is does not hang on this: what it does in a year stands in the facts, campaign and all.
#[derive(Clone, Debug)]
pub struct Harvests {
    /// By good: how much is left of what was reaped, month by month, the best month first. None for what comes off no field.
    left: Vec<Option<[f64; 12]>>,
    /// By good: how many measures have to be reaped for one that a mill or a brewery works up all year round out of the barns. What does not
    /// keep for a year is used as long as it lasts, and then something else. What goes bad in the lofts of the homes they have laid in
    /// already (`people/usual.rs`, `bought`).
    for_one: Vec<f64>,
}

impl Harvests {
    fn of(look: &Look, opening: &Opening) -> Harvests {
        let facts = look.facts;
        let warmth = opening.towns.first().and_then(|t| look.land.tract_at(t.at)).and_then(|t| look.land.tracts.get(t)).map_or([10.0; 12], |t| t.warmth_c);
        let (cold, warm) = (warmth.iter().copied().fold(f32::MAX, f32::min) as f64, warmth.iter().copied().fold(f32::MIN, f32::max) as f64);
        let grows = |c: &facts::Crop| {
            let ([a, b], [x, y]) = (c.limits.coldest_month_c, c.limits.warmest_month_c);
            (a..=b).contains(&cold) && (x..=y).contains(&warm)
        };
        let left = |g: GoodId| {
            let of_it: Vec<&facts::Crop> = facts.crops.rows().iter().filter(|c| c.gives.first().is_some_and(|x| x.0 == g) && known(look, TownId(0), &c.knows)).collect();
            // By what grows round the first town, or where nothing of it does there, elsewhere in the country.
            let near = of_it.iter().any(|c| grows(c));
            let reaped: Vec<i32> = of_it.iter().filter(|c| !near || grows(c)).map(|c| c.reaped.0 as i32).collect();
            if reaped.is_empty() { return None; }
            let stays = (1.0 - facts.goods[g].spoils_a_day).max(1e-3);
            let mut left: [f64; 12] = std::array::from_fn(|m| maths::pow(stays, reaped.iter().map(|r| (m as i32 + 1 - r).rem_euclid(12)).min().unwrap_or(0) as f64 * 30.4));
            left.sort_by(|a, b| b.total_cmp(a));
            Some(left)
        };
        let mut all = Harvests { left: facts.goods.ids().map(left).collect(), for_one: Vec::new() };
        let lasts = |g: GoodId| { let a_day = facts.goods[g].spoils_a_day; if a_day > 0.0 { (maths::ln(2.0) / a_day / 30.4).clamp(1.0, 12.0) } else { 0.0 } };
        all.for_one = facts.goods.ids().map(|g| all.laid_in(g, lasts(g))).collect();
        all
    }

    /// How many measures of a good are laid in for each that is worked up in a campaign of so many months. One for whoever has none.
    fn laid_in(&self, good: GoodId, months: f64) -> f64 {
        let n = months.round().clamp(0.0, 12.0) as usize;
        if n == 0 { return 1.0; }
        self.left[good.index()].map_or(1.0, |left| n as f64 / left[..n].iter().sum::<f64>().max(1e-9))
    }

    /// Writes it into the facts by which the first prices are found.
    pub fn write_into(&self, facts: &mut facts::Catalogue) {
        for r in facts.recipes.rows_mut() { for t in &mut r.takes { t.1 *= self.laid_in(t.0, r.campaign_months); } }
    }
}

struct Plan<'a> {
    look: &'a Look<'a>,
    asks: &'a YearAsks<'a>,
    people: Vec<f64>,
    at: Vec<Spot>,
    /// By town, then by good: those that cost about as little as the cheapest.
    ways: Vec<Vec<Vec<Way>>>,
    /// By town, then by good: the part of it that comes by those ways. 1 but on new land, where the works are left out.
    here: Vec<Vec<f64>>,
    /// By good.
    pits: Vec<Vec<Pit>>,
    /// By good: does it come only beside something else that is made here, so that nobody can have more of it by
    /// making more?
    falls_off: Vec<bool>,
    /// Hours that a measure takes which grows by itself and is only felled.
    felled: Vec<f64>,
    /// By good: is it sent from town to town?
    sent: Vec<bool>,
    /// What a plant of size 1 wears away in a year, by town and build.
    kept: Vec<Vec<Option<Takes>>>,
    wages: Vec<f64>,
    common: Option<TradeId>,
    field: Option<TradeId>,
    new_land: bool,
    /// By good: does it come off a field, a tree or a beast?
    off_the_land: Vec<bool>,

    /// What is found out.
    y: &'a mut OldYear,
}

impl OldYear {
    pub fn begin(look: &Look, opening: &Opening, folk: &dyn Households) -> OldYear {
        let facts = look.facts;
        let towns = opening.towns.len();
        let people: f64 = opening.towns.iter().map(|t| (t.people + t.country_people) as f64).sum();
        let living = |(t, first): (usize, &board::FirstTown)| {
            let country = first.country_people as f64 / ((first.people + first.country_people) as f64).max(1.0);
            let [landlords, masters] = folk.owners(look, country);
            let [at_rest, _] = folk.at_rest(look, TownId::new(t));
            let mut list = vec![(LivesOn::Property, None, 7.0, landlords), (LivesOn::Business, None, 5.0, masters), (LivesOn::Savings, None, 1.0, at_rest)];
            let rest = 1.0 - landlords - masters - at_rest;
            list.extend(facts.trades.iter().map(|(k, trade)| {
                let (lives, school) = folk.lives(k);
                // Everybody on the land to begin with.
                (lives, Some(k), school, if trade.name == FIELD { rest } else { 0.0 })
            }));
            let id = TownId::new(t);
            list.into_iter().map(|(lives, trade, school, share)| Living { lives, trade, school, share, hours: folk.hours(look, id, lives, trade, school), worth: 0.0, rest: 0.0, dangers: [1.0; 3], offers: HandHours::default(), spent: SpentHours::default(), income: [0.0; 3], keeps: None }).collect()
        };
        let none = || vec![vec![0.0; facts.goods.len()]; towns];
        OldYear {
            shows: crate::open::ore_in_reach(look, opening),
            need: none(),
            make: none(),
            beside: none(),
            digs: Vec::new(),
            dug_at: Default::default(),
            folk: opening.towns.iter().enumerate().map(living).collect(),
            drawn: vec![1.0; towns],
            country: opening.towns.iter().map(|t| t.country_people as f64 / ((t.people + t.country_people) as f64).max(1.0)).collect(),
            // A guess, and soon forgotten: a sixth of what everybody earns.
            owners: people * look.given(&FIRST_BUDGET) * look.given(&FIRST_WAGE) / 6.0,
            pays_rent: 1.0,
            fed: vec![1.0; facts.recipes.len()],
            taken: vec![1.0; facts.goods.len()],
            left_to_burn: vec![false; facts.goods.len()],
            can_make: vec![false; facts.goods.len()],
            rationed: Vec::new(),
            could_dig: vec![0.0; facts.goods.len()],
            made_at: none(),
            to_make: vec![0.0; facts.goods.len()],
            barns: vec![0.0; facts.goods.len()],
            harvests: Harvests::of(look, opening),
        }
    }

    /// Goes round the ring so many times more, at the prices that stand on the board now.
    pub fn go_on(&mut self, look: &Look, opening: &Opening, asks: &YearAsks, rounds: usize) {
        // How many hands there are to a head goes by the ages, and those are being looked for with the rest; all that somebody can do goes by the
        // custom, which has moved as well ([`OldYear::customs`]). So both are asked again, and how many are at rest at such ages.
        self.folk.par_iter_mut().enumerate().for_each(|(t, folk)| {
            let id = TownId::new(t);
            let [at_rest, _] = asks.folk.at_rest(look, id);
            for w in folk {
                w.hours = asks.folk.hours(look, id, w.lives, w.trade, w.school);
                if w.lives == LivesOn::Savings { w.share = at_rest; }
            }
        });
        let mut plan = Plan::draw(look, opening, asks, self);
        for _ in 0..rounds { plan.go_round(); }
        // Who makes a thing of what falls off can turn to another way ([`Plan::ration`]). Whoever only wants a fire goes by its price.
        let burns = |g: usize| look.facts.goods[GoodId::new(g)].burns.is_some();
        let left_to_burn = plan.falls_off.iter().enumerate().map(|(g, falls)| *falls && burns(g)).collect();
        let can_make = (0..look.facts.goods.len()).map(|g| plan.ways.iter().any(|t| !t[g].is_empty())).collect();
        let could_dig = plan.pits.iter().enumerate().map(|(g, pits)| {
            let tonne = mine::tonnes(look, GoodId::new(g));
            beds_of(look, pits, tonne).into_iter().map(|(bed, gives)| pits.iter().filter(|p| p.at.bed == bed).map(|p| p.could).sum::<f64>().min(gives)).sum()
        }).collect();
        // At what price they would as soon make their thing in another way, beside the one it has.
        let rationed = (0..plan.falls_off.len()).filter(|g| plan.falls_off[*g] && !burns(*g)).filter_map(|g| {
            let good = GoodId::new(g);
            let (mut sum, mut towns, mut fed) = (0.0, 0.0, 0.0f64);
            for (t, ways) in plan.ways.iter().enumerate() {
                let price = plan.price(t, good);
                if price <= 0.0 { continue; }
                let worth = |list: &Vec<Way>| {
                    let other = list.iter().filter(|w| !w.hangs).map(|w| w.each).fold(f64::INFINITY, f64::min);
                    let by = list.iter().filter(|w| w.hangs && made_of(look.facts, w.recipe) == Some(good) && other.is_finite());
                    by.filter_map(|w| { let n = of(&w.takes, good); (n > 0.0).then(|| (1.0 + (other - w.each) * look.facts.recipes[w.recipe].makes[0].1 / (n * price), plan.y.fed[w.recipe.index()])) }).max_by(|a, b| a.0.total_cmp(&b.0))
                };
                if let Some((times, gets)) = ways.iter().filter_map(worth).max_by(|a, b| a.0.total_cmp(&b.0)) { (sum, towns, fed) = (sum + times.clamp(0.1, 10.0), towns + 1.0, fed.max(gets)); }
            }
            (towns > 0.0 && fed < 0.95).then(|| (good, sum / towns))
        }).collect();
        let made_at = plan.made_at();
        let to_make = (0..plan.falls_off.len()).map(|g| plan.ways.iter().flat_map(|t| &t[g]).filter(|w| !w.hangs).map(|w| w.each).fold(f64::INFINITY, f64::min)).map(|x| if x.is_finite() { x } else { 0.0 }).collect();
        // How deep they have got is asked again in the next round.
        let dug: Vec<((BedId, Spot), f64)> = plan.pits.iter().enumerate().flat_map(|(g, pits)| {
            let tonne = mine::tonnes(look, GoodId::new(g));
            pits.iter().enumerate().map(move |(k, p)| (g, k, (p.at.bed, p.at.at), tonne))
        }).map(|(g, k, spot, tonne)| (spot, plan.y.digs.get(g).and_then(|d| d.get(k)).copied().unwrap_or(0.0) * tonne)).collect();
        (self.left_to_burn, self.can_make, self.could_dig, self.rationed, self.made_at, self.to_make) = (left_to_burn, can_make, could_dig, rationed, made_at, to_make);
        if opening.beginning.start != board::Start::NewLand {
            for (spot, tonnes) in dug { let was = self.dug_at.entry(spot).or_insert(0.0); *was += (tonnes - *was) * TOWARDS; }
        }
        let there = self.there(asks);
        for (g, taken) in self.taken.iter_mut().enumerate() {
            let now = if there[g] > 0.0 { (self.need.iter().map(|t| t[g]).sum::<f64>() / there[g]).min(1.0) } else { 1.0 };
            *taken += (now - *taken) * TOWARDS;
        }
    }

    pub fn owners_have(&self) -> f64 { self.owners }

    /// Pounds for a measure of what comes by wire or pipe alone, in each town, as works make it there in this plan. Nought for all else.
    pub fn made_at(&self) -> &[Vec<f64>] { &self.made_at }

    /// Pounds for which somebody here would make a measure of each good on purpose, at the last prices of all that goes into it. Nought for what nobody makes.
    pub fn to_make(&self) -> &[f64] { &self.to_make }

    /// How much likelier the small, the grown and the old of this country die than in the best conditions, on the mean of its people.
    pub fn dangers(&self, opening: &Opening) -> [f64; 3] {
        let (mut sum, mut all) = ([0.0; 3], 0.0);
        for (folk, first) in self.folk.iter().zip(&opening.towns) {
            for w in folk {
                let n = w.share * (first.people + first.country_people) as f64;
                for (s, d) in sum.iter_mut().zip(w.dangers) { *s += n * d; }
                all += n;
            }
        }
        sum.map(|s| if all > 0.0 { s / all } else { 1.0 })
    }

    /// What an hour of common work, paid so many pounds, is worth to those who live by their work: the middle one of them by ratio, for what
    /// people make of it goes by ratio too. None before anybody has bought anything.
    pub fn an_hour_is_worth(&self, pounds: f64, opening: &Opening) -> Option<f64> {
        let (mut sum, mut all) = (0.0, 0.0);
        for (folk, first) in self.folk.iter().zip(&opening.towns) {
            for w in folk.iter().filter(|w| w.trade.is_some() && w.worth > 0.0) {
                let n = w.share * (first.people + first.country_people) as f64;
                (sum, all) = (sum + n * maths::ln(w.worth * pounds), all + n);
            }
        }
        (all > 0.0).then(|| maths::exp(sum / all))
    }

    /// The year of work to which the custom of each town has come by now, by what its people are paid in this plan and what rest is worth
    /// to them.
    pub fn customs(&self, look: &Look, asks: &YearAsks) -> Vec<board::YearOfWork> {
        self.folk.par_iter().enumerate().map(|(t, folk)| {
            let id = TownId::new(t);
            let hands: Vec<(f64, f64, f64)> = folk.iter().filter(|w| w.share > 0.0 && w.rest > 0.0).filter_map(|w| Some((w.share, cost::wage(look, id, w.trade?), w.rest))).collect();
            asks.folk.year_by_now(look, id, &hands)
        }).collect()
    }

    /// What is asked of the land in a year, by town and good: all that is used and is not made, dug
    /// or left over from anything.
    pub fn asks_of_the_land(&self) -> Vec<Vec<f64>> {
        let each = 1.0 / self.need.len().max(1) as f64;
        self.bought_of_the_land().into_iter().map(|town| town.into_iter().zip(&self.barns).map(|(n, more)| n + more * each).collect()).collect()
    }
    fn bought_of_the_land(&self) -> Vec<Vec<f64>> {
        self.need.iter().zip(&self.make).zip(&self.beside).map(|((need, make), beside)| need.iter().zip(make).zip(beside).map(|((n, m), b)| (n - m - b).max(0.0)).collect()).collect()
    }

    /// The farms are to grow so many million kilocalories of corn more in a year, or less, beyond what is asked of them, and never less than that: of each kind that
    /// keeps and that a house can bake or boil by itself in the measure in which it is wanted.
    ///
    /// A country has as many people as its land feeds at [`cost::EATS`] for each, beer, horses and loss counted (`towns::fed`). But its farms grew what
    /// mills, presses and tables asked for in a year in which every one of them runs. In 1900 the towns were to live on sugar, oil and preserves, and on planet 3 the fields bore 1.18
    /// million kilocalories a head, a third of a million of them corn. When the mills stood still everybody asked for corn, and at the end of the year it cost six times what it had.
    pub fn sow_more(&mut self, look: &Look, more: f64) {
        let facts = look.facts;
        let food = cost::eaten_at_home(facts);
        let keeps = |g: GoodId| maths::pow(1.0 - facts.goods[g].spoils_a_day.clamp(0.0, 1.0), 300.0) > 0.6;
        let corn: Vec<bool> = facts.goods.ids().map(|g| food[g.index()] > 0.0 && keeps(g) && facts.crops.rows().iter().any(|c| c.gives.first().is_some_and(|x| x.0 == g))).collect();
        let bought = self.bought_of_the_land();
        let asked = |g: usize| if corn[g] { bought.iter().map(|t| t[g]).sum::<f64>() } else { 0.0 };
        let sum: f64 = (0..corn.len()).map(|g| asked(g) * food[g]).sum();
        let all = (self.barns.iter().zip(&food).map(|(n, f)| n * f).sum::<f64>() + more).max(0.0);
        self.barns = (0..corn.len()).map(|g| if sum > 0.0 { all * asked(g) / sum } else { 0.0 }).collect();
    }

    /// Of what only falls off beside something else, or lies in few places: how many times what there
    /// is of it is wanted in the whole country. The gas that comes up with a little oil had cost next to nothing in the plan of 1950: half of the
    /// country's fires, engines and refineries were laid out for 62,000 tonnes a year of it, and there was not one. `ground` are the goods of the land of which there is what the
    /// ground bears for them, and `caught` those of which the water has only so many.
    pub fn wanted_over(&self, asks: &YearAsks, ground: &[GoodId], caught: &[(GoodId, f64)]) -> Vec<(GoodId, f64)> {
        let mut there = self.there(asks);
        let need = |g: usize| self.need.iter().map(|t| t[g]).sum::<f64>();
        let dug = |g: usize| self.digs.get(g).is_some_and(|d| !d.is_empty());
        // Nobody digs what nobody buys either. As long as it was asked how much was dug there was never more than was wanted, and what had once been
        // dear for being scarce stayed so: the plan of 1950 wanted three tonnes of coal a head in its first round, the price rose until nobody burned any, and with a
        // tenth of the pits at work it stood at three times what the digging cost.
        for (g, could) in self.could_dig.iter().enumerate() { there[g] += (could - self.digs.get(g).map_or(0.0, |d| d.iter().sum())).max(0.0); }
        // Nobody lands what nobody buys, so of fish it is asked what the water would give.
        for (g, n) in caught { there[g.index()] = *n; }
        // Of the woods it is asked together how much of what grows is felled for beams and for the fire.
        let grows: f64 = asks.land.iter().map(|l| l.grows_m3).sum();
        let wood: Vec<(GoodId, f64)> = asks.land.first().map_or(Vec::new(), |l| l.wood_m3.clone());
        let felled: f64 = wood.iter().map(|(g, m3)| need(g.index()) * m3).sum();
        let of_woods = wood.iter().map(|(g, _)| (*g, felled / grows.max(1e-9)));
        // And what can only fall off beside something else, and is shared out among those who make a thing of it ([`Plan::ration`]), is worth as much
        // as brings them to go another way. At a fifth of what its oil and its cake came to, cotton seed of
        // which there was not a pound to be had was the best business in the country of 1950.
        let shared = self.rationed.iter().filter(|(g, _)| !self.left_to_burn[g.index()]).copied();
        (0..there.len()).filter(|g| caught.iter().any(|c| c.0.index() == *g) || self.left_to_burn[*g] || dug(*g) && !self.make.iter().any(|t| t[*g] > 0.0) || ground.contains(&GoodId::new(*g)) && !self.can_make[*g]).filter(|g| need(*g) > 0.0 || there[*g] > 0.0).map(|g| (GoodId::new(g), need(g) / there[g].max(1e-9))).chain(of_woods).chain(shared).collect()
    }

    /// Of each good that somebody could make and that falls off beside something else as well, or comes off the land: how many times what comes so is wanted in
    /// the whole country. What is dug or felled, or cannot be made on purpose, is [`OldYear::wanted_over`]'s.
    pub fn falls_beside(&self, asks: &YearAsks) -> Vec<(GoodId, f64)> {
        let goods = self.need.first().map_or(0, Vec::len);
        let all = |rows: &[Vec<f64>], g: usize| rows.iter().map(|t| t[g]).sum::<f64>();
        let dug = |g: usize| self.digs.get(g).is_some_and(|d| !d.is_empty());
        (0..goods).filter(|g| self.can_make[*g] && !self.left_to_burn[*g] && !dug(*g)).filter_map(|g| {
            let beside = all(&self.beside, g) + asks.land.iter().map(|l| of(&l.gives, GoodId::new(g))).sum::<f64>();
            (beside > 0.0).then(|| (GoodId::new(g), all(&self.need, g) / beside))
        }).collect()
    }

    /// Measures a year of each good that come about in the whole country, by whatever way.
    fn there(&self, asks: &YearAsks) -> Vec<f64> {
        let goods = self.need.first().map_or(0, Vec::len);
        let mut out = vec![0.0; goods];
        for row in self.make.iter().chain(&self.beside) { out.iter_mut().zip(row).for_each(|(a, x)| *a += x); }
        for (g, digs) in self.digs.iter().enumerate() { out[g] += digs.iter().sum::<f64>(); }
        for (g, n) in asks.land.iter().flat_map(|l| &l.gives) { out[g.index()] += n; }
        out
    }

    /// Goods that nobody here can have, by any way: not grown, not felled, not dug, not made of
    /// what there is, and not left over from anything. `bears` says of every good whether the land
    /// here can.
    pub fn not_to_be_had(&self, look: &Look, opening: &Opening, asks: &YearAsks, bears: &[bool]) -> Vec<GoodId> {
        let facts = look.facts;
        let grown = |g: GoodId| bears[g.index()] || asks.land.iter().any(|l| l.felled.iter().any(|f| f.0 == g));
        let dug = |g: GoodId| !pits_of(look, g, &self.shows, &self.dug_at).is_empty();
        // Left over from something else: rags of worn cloth, tar of a charcoal heap. But not from what is dug where nothing lies: every
        // country without a drop of oil once had gas and diesel to burn, for a well leaves gas over, and in 1900 most of its fires and
        // lamps went by them in the plan. On the first market day there was none.
        let lies = self.ores(look);
        let usual = |r: &facts::Recipe| !r.forbidden && known(look, TownId(0), &r.knows) && r.digs.is_none_or(|ore| lies[ore.index()]);
        let left = |g: GoodId| facts.recipes.rows().iter().any(|r| usual(r) && r.makes.iter().skip(1).any(|m| m.0 == g) && r.takes.iter().all(|t| priced(look, t.0)));
        facts.goods.ids().filter(|g| priced(look, *g) && !grown(*g) && !left(*g) && !dug(*g) && (0..opening.towns.len()).all(|t| ways_of(look, asks, TownId::new(t), *g, &[], &self.harvests).is_empty())).collect()
    }

    /// For every way of making something at a bench at home: the hours of a run as one pair of hands does it,
    /// counted at what they are paid for hire.
    pub fn at_home(&self, look: &Look, folk: &dyn Households) -> Vec<(RecipeId, TradeId, f64)> {
        let wage = |k: TradeId| cost::wage(look, TownId(0), k);
        let common = look.facts.trades.iter().find(|(_, t)| t.usual_for.contains(&Task::Hauling)).map_or(look.given(&FIRST_WAGE), |(id, _)| wage(id));
        let one = |(id, r): (RecipeId, &facts::Recipe)| {
            let hours: Vec<(TradeId, f64)> = r.hours.iter().map(|h| (h.trade, h.hours)).collect();
            let (k, h) = folk.by_one(&hours).into_iter().next()?;
            folk.at_a_bench(id).then(|| (id, k, h * folk.at_home(look, k, wage(k), common) / wage(k).max(1e-12)))
        };
        look.facts.recipes.iter().filter_map(one).collect()
    }

    /// Which ores lie anywhere in the old country where somebody can get at them.
    pub fn ores(&self, look: &Look) -> Vec<bool> {
        let mut out = vec![false; look.facts.ores.len()];
        for s in &self.shows { out[look.land.beds[s.bed].bed.ore.index()] = true; }
        out
    }

    /// What a measure of everything that is dug costs in each town: at the pit from which it comes
    /// there for least, and the cart. So a town far from the coal burns wood, and nobody begins with
    /// a price for it that holds at the pit's mouth only.
    pub fn dug_for(&self, look: &Look, opening: &Opening, carts: &Takes) -> Vec<Vec<(GoodId, f64)>> {
        let facts = look.facts;
        let cart: f64 = carts.goods.iter().map(|(g, n)| n * cost::to_have(look, TownId(0), *g).unwrap_or(0.0)).sum::<f64>() + carts.hours.iter().map(|(k, h)| h * cost::wage(look, TownId(0), *k)).sum::<f64>();
        let pits: Vec<(GoodId, f64, Vec<(Spot, f64)>)> = facts
            .goods
            .ids()
            .map(|g| (g, facts.goods[g].weight_t, pits_of(look, g, &self.shows, &self.dug_at).into_iter().map(|p| (p.at.at, p.each)).collect::<Vec<_>>()))
            .filter(|p| !p.2.is_empty())
            .collect();
        let one = |t: &board::FirstTown| pits.iter().map(|(g, weighs, list)| (*g, list.iter().map(|(at, each)| each + at.far(t.at) / 1000.0 * look.given(&WINDS) * weighs * cart).fold(f64::INFINITY, f64::min))).collect();
        opening.towns.iter().map(one).collect()
    }

    pub fn write(&mut self, look: &Look, opening: &Opening, asks: &YearAsks) -> Vec<TownYear> { Plan::draw(look, opening, asks, self).write() }
}

/// Whoever works on the land.
const FIELD: &str = "farmhand";

fn priced(look: &Look, good: GoodId) -> bool { crate::sums::good_line(look, TownId(0), good).price.is_some() }

fn list(row: &[f64]) -> Vec<(GoodId, f64)> { row.iter().enumerate().filter(|g| *g.1 > 0.0).map(|(g, n)| (GoodId::new(g), *n)).collect() }

impl<'a> Plan<'a> {
    fn draw(look: &'a Look<'a>, opening: &Opening, asks: &'a YearAsks<'a>, y: &'a mut OldYear) -> Plan<'a> {
        let facts = look.facts;
        let towns = opening.towns.len();
        // Whoever has only just landed has no works yet and no pit. What it takes one for he has brought, enough for a year ([`Plan::brings`]).
        // How things are made he knows from home, and there he has seen what is worth an hour: so the ways are weighed with the works among
        // them, and of what these make at home nobody here makes more at a bench than is made at one there. Weighed without them, copying by
        // hand was the only way to a book, and on Averil 1,380 of 4,000 settlers sat and copied. Food he makes here whatever it takes.
        let new_land = opening.beginning.start == board::Start::NewLand;
        let stands = |w: &Way| !new_land || !matches!(w.place, Place::Plant(_));
        let from_home = |g: GoodId| new_land && facts.goods[g].family != "food" && !fleeting(&facts.goods[g]);
        let mut ways: Vec<Vec<Vec<Way>>> = (0..towns).into_par_iter().map(|t| facts.goods.ids().map(|g| { let mut all = ways_of(look, asks, TownId::new(t), g, &y.taken, &y.harvests); if !from_home(g) { all.retain(stands); } all }).collect()).collect();
        let pits: Vec<Vec<Pit>> = facts.goods.ids().map(|g| if new_land { Vec::new() } else { pits_of(look, g, &y.shows, &y.dug_at) }).collect();
        let mut felled = vec![0.0; facts.goods.len()];
        for (good, hours) in asks.land.iter().flat_map(|l| &l.felled) { felled[good.index()] = *hours; }
        let mut falls_off = vec![false; facts.goods.len()];
        for r in facts.recipes.rows().iter().filter(|r| !r.forbidden) { for (g, _) in r.makes.iter().skip(1) { falls_off[g.index()] = true; } }
        let mut off_the_land = vec![false; facts.goods.len()];
        for (g, _) in facts.crops.rows().iter().flat_map(|c| &c.gives).chain(facts.herds.rows().iter().flat_map(|h| h.gives.iter().chain(&h.killed))) { (falls_off[g.index()], off_the_land[g.index()]) = (false, true); }
        for (g, falls) in falls_off.iter_mut().enumerate() { *falls &= felled[g] <= 0.0 && Vec::is_empty(&pits[g]) && ways.iter().all(|t| !t[g].iter().any(stands)); }
        // What costs far more than the cheapest is no way of the country. But where the cheapest hangs on what falls off beside
        // something else, the others are held against one another alone, for most of the good will have to come by them.
        let (hardly, sharply) = (look.given(&HARDLY), look.given(&SHARPLY));
        let here: Vec<Vec<f64>> = ways.par_iter_mut().enumerate().map(|(t, town)| {
            let common = |list: &mut Vec<Way>| {
                let Some(least) = list.first().map(|w| w.each) else { return };
                for w in list.iter_mut() { w.share = maths::pow(least / w.each, sharply); }
                new_and_plain(look, TownId::new(t), list);
                let all: f64 = list.iter().map(|w| w.share).sum();
                for w in list.iter_mut() { w.share /= all.max(1e-12); }
            };
            let mut dams: Vec<(usize, Way)> = Vec::new();
            for (g, list) in town.iter_mut().enumerate() {
                dams.extend(list.extract_if(.., |w| w.dam.is_some()).map(|w| (g, w)));
                for w in list.iter_mut() { w.hangs = made_of(facts, w.recipe).is_some_and(|g| falls_off[g.index()]); }
                let mut firm: Vec<Way> = if list.iter().any(|w| w.hangs) { list.iter().filter(|w| !w.hangs).cloned().collect() } else { Vec::new() };
                common(list);
                common(&mut firm);
                let most = |list: &[Way]| list.iter().map(|w| w.share).fold(0.0, f64::max);
                let (of_all, of_firm) = (most(list) * hardly, most(&firm) * hardly);
                let small: Vec<Way> = if firm.is_empty() { list.clone() } else { firm.clone() };
                if !firm.is_empty() { list.retain(|w| w.hangs); }
                list.retain(|w| w.share >= of_all);
                list.extend(firm.into_iter().filter(|w| w.share >= of_firm));
                // Where few live the great plants would stand idle. For them the best of the ways stays that does with much less, however
                // dear it is: four thousand people had a power station for a hundred thousand.
                let least = list.iter().map(|w| least_of(facts, w)).fold(f64::INFINITY, f64::min);
                if least.is_finite() && least > 0.0 && let Some(w) = small.into_iter().filter(|w| least_of(facts, w) < least * 0.5).min_by(|a, b| a.each.total_cmp(&b.each).then(a.recipe.cmp(&b.recipe))) { list.push(w); }
                list.sort_by(|a, b| a.each.total_cmp(&b.each).then(a.recipe.cmp(&b.recipe)));
            }
            let here = town.iter_mut().map(|list| {
                let all: f64 = list.iter().map(|w| w.share).sum();
                list.retain(stands);
                if all > 0.0 { list.iter().map(|w| w.share).sum::<f64>() / all } else { 1.0 }
            }).collect();
            leave_out_rings(facts, town);
            if !new_land { for (g, w) in dams { town[g].push(w); } }
            here
        }).collect();
        one_dam_to_a_valley(&mut ways);
        let kept = (0..towns).into_par_iter().map(|t| facts.builds.ids().map(|b| wears(look, TownId::new(t), b)).collect()).collect();
        let at: Vec<Spot> = opening.towns.iter().map(|t| t.at).collect();
        // To the next town, on the middle.
        let mut next: Vec<f64> = (0..towns).map(|a| (0..towns).filter(|b| *b != a).map(|b| at[a].far(at[b])).fold(f64::INFINITY, f64::min)).collect();
        next.sort_by(f64::total_cmp);
        let next_km = next.get(towns / 2).copied().unwrap_or(f64::INFINITY) / 1000.0 * look.given(&WINDS);
        let cart = tonne_km(look, asks);
        let sent = facts
            .goods
            .iter()
            .map(|(id, good)| {
                let price = crate::sums::good_line(look, TownId(0), id).price.map_or(0.0, Price::to_f64);
                !matches!(good.travels, Travels::Never | Travels::Pipe | Travels::Wire) && !fleeting(good) && good.weight_t * next_km * cart <= look.given(&SENT_FOR) * price
            })
            .collect();
        Plan {
            look,
            asks,
            sent,
            people: opening.towns.iter().map(|t| (t.people + t.country_people) as f64).collect(),
            at,
            ways,
            here,
            pits,
            falls_off,
            felled,
            kept,
            wages: facts.trades.ids().map(|k| cost::wage(look, TownId(0), k)).collect(),
            common: facts.trades.iter().find(|(_, t)| t.usual_for.contains(&Task::Hauling)).map(|(id, _)| id),
            field: facts.trade(FIELD),
            new_land,
            off_the_land,
            y,
        }
    }

    /// Nobody presses seed that is not there. Whatever only falls off beside something else is shared among the ways that take it, and what
    /// they cannot make of it is made in another way.
    ///
    /// By its price such a thing says nothing of how little of it there is: the seed that a gin leaves over is worth some part of the cotton. So
    /// the country of 1900 pressed four fifths of its oil out of cotton seed, of which it had a tenth, and a quarter of all that people
    /// meant to eat was in that oil. Its current came of diesel that nobody had boiled out of anything.
    fn ration(&mut self) {
        let there = self.y.there(self.asks);
        let need = |g: usize| self.y.need.iter().map(|t| t[g]).sum::<f64>();
        let part: Vec<f64> = (0..there.len()).map(|g| if self.falls_off[g] { (there[g] / need(g).max(1e-9)).clamp(0.05, 4.0) } else { f64::INFINITY }).collect();
        for (n, fed) in self.y.fed.iter_mut().enumerate() {
            let Some(least) = made_of(self.look.facts, RecipeId::new(n)).map(|g| part[g.index()]).filter(|p| p.is_finite()) else { continue };
            *fed = (*fed * maths::sqrt(least)).clamp(1e-9, 1.0);
        }
    }

    fn price(&self, t: usize, g: GoodId) -> f64 { crate::sums::good_line(self.look, TownId::new(t), g).price.map_or(0.0, Price::to_f64) }

    fn towns(&self) -> usize { self.people.len() }

    /// Once round: what is bought, what is made, who makes it, what they have for it.
    fn go_round(&mut self) {
        let (wanted, sold) = self.bought();
        for _ in 0..STEPS {
            self.step_down(&wanted);
            self.ration();
        }
        let hours = self.hours();
        // Of every pound that is paid for something in the end, so much went to those who worked
        // for it. The rest is rent, and what is asked for waiting.
        let paid = |rows: [&Vec<f64>; 2]| rows.iter().map(|r| r.iter().zip(&self.wages).map(|(h, w)| h * w).sum::<f64>()).sum::<f64>();
        let kept: f64 = self.asks.upkeep.iter().enumerate().map(|(t, k)| k.goods.iter().map(|(g, n)| n * self.price(t, *g)).sum::<f64>() + k.hours.iter().map(|(k, h)| h * self.wages[k.index()]).sum::<f64>()).sum();
        // An hour at a bench at home is paid what it is worth between meals, and what is made there is sold at that price.
        // Counted at the wage of a day it would leave nothing over for those who own the ground.
        let common = self.common.map_or(self.look.given(&FIRST_WAGE), |c| self.wages[c.index()]);
        let nothing = vec![0.0; self.wages.len()];
        let at_home = |row: &Vec<f64>| row.iter().enumerate().map(|(k, h)| h * self.asks.folk.at_home(self.look, TradeId::new(k), self.wages[k], common)).sum::<f64>();
        let wages: f64 = hours.iter().map(|[hired, bench]| paid([hired, &nothing]) + at_home(bench)).sum();
        let sums = self.share_out(&hours);
        let earn: f64 = self.y.folk.iter().zip(&self.people).map(|(f, n)| f.iter().map(|w| w.share * (w.income[0] + w.income[1])).sum::<f64>() * n).sum();
        let over = (sold + kept) / wages.max(1e-9) - 1.0;
        // Halls and houses are kept up out of it, and families who work ground of their own have its rent.
        // Those who find no work this year pay no rent for it.
        let at_work = (wages / earn.max(1e-9)).min(1.0);
        let left = (earn * at_work * over.clamp(0.05, 1.5) - kept).max(0.0);
        // But no more of it than is there: a farmer reckons what his ground leaves by the best that he could grow, and in a wide
        // country of poor soils that came to four times what everybody had over, so the landlords ate less than their
        // farmhands.
        let rents: f64 = self.asks.land.iter().map(|l| l.rent).sum();
        self.y.pays_rent = if rents > 0.0 { (left / rents).min(1.0) } else { 1.0 };
        let owned: f64 = self.asks.land.iter().map(|l| l.owned).sum::<f64>() * self.y.pays_rent;
        let owners = (left - owned).max(0.02 * earn);
        self.y.owners += (owners - self.y.owners) * TOWARDS;
        // Hands that are left over in the whole country, beside all there are.
        let all: f64 = self.people.iter().sum();
        let full: f64 = self.people.iter().zip(&sums).map(|(n, s)| n * s).sum::<f64>() / all.max(1.0);
        for (drawn, sum) in self.y.drawn.iter_mut().zip(&sums) { *drawn = (*drawn * maths::pow(full / sum.max(0.05), TOWARDS)).clamp(1e-4, 1e4); }
    }

    /// Of what is asked for of each good in the whole country, the part that there is. Those who have only just landed have brought what
    /// keeps, for the first year, as far as they cannot have it here.
    fn comes_true(&self) -> Vec<f64> {
        let there = self.made_here();
        there.into_iter().enumerate().map(|(g, part)| if self.brings(g) { 1.0 } else { part }).collect()
    }
    /// Would whoever goes to new land take some of it along?
    fn brings(&self, g: usize) -> bool { self.new_land && !self.off_the_land[g] && !fleeting(&self.look.facts.goods[GoodId::new(g)]) }
    fn made_here(&self) -> Vec<f64> { self.y.there(self.asks).into_iter().enumerate().map(|(g, n)| (n / self.y.need.iter().map(|t| t[g]).sum::<f64>().max(1e-9)).min(1.0)).collect() }

    /// What everybody buys for themselves, by town and good; with what the farms use up, and what
    /// halls, houses and roads do. And pounds that households pay for all they buy, rent and all.
    ///
    /// What is asked for in vain costs nobody anything. And an owner lives in a house of his own: if
    /// he paid himself for it, owners would grow rich by living in larger ones.
    fn bought(&mut self) -> (Vec<Vec<f64>>, f64) {
        let (look, asks, people, owners) = (self.look, self.asks, &self.people, self.y.owners);
        // Nor what they have brought: that was paid for elsewhere.
        let comes = self.made_here();
        let first = self.y.need.iter().all(|t| t.iter().all(|n| *n <= 0.0));
        let heads: f64 = self.y.folk.iter().zip(people).map(|(f, n)| f.iter().map(|w| if w.owns() { w.share * n * rich(look, w.lives) } else { 0.0 }).sum::<f64>()).sum();
        let each = owners / heads.max(1e-9);
        let rows: Vec<(Vec<f64>, f64)> = self.y.folk
            .par_iter_mut()
            .enumerate()
            .map(|(t, folk)| {
                let id = TownId::new(t);
                let mut row = vec![0.0; look.facts.goods.len()];
                let mut sold = 0.0;
                for w in folk.iter_mut().filter(|w| w.share > 0.0) {
                    if w.owns() { w.income[2] = each * rich(look, w.lives); }
                    let (basket, keeps) = lives_on(look, asks, id, w);
                    w.keeps = keeps;
                    (w.worth, w.rest, w.dangers) = (basket.worth, basket.rest, basket.dangers);
                    if let Some((k, hours)) = keeps { sold += hours * cost::wage(look, id, k) * w.share * people[t]; }
                    let mut paid = if w.owns() { 0.0 } else { basket.rent };
                    for (g, n) in basket.uses {
                        row[g.index()] += n * w.share * people[t];
                        paid += n * crate::sums::good_line(look, id, g).price.map_or(0.0, Price::to_f64) * if first { 1.0 } else { comes[g.index()] };
                    }
                    sold += paid * w.share * people[t];
                }
                for (g, n) in asks.land[t].takes.goods.iter().chain(&asks.upkeep[t].goods) { row[g.index()] += n; }
                (row, sold)
            })
            .collect();
        let sold = rows.iter().map(|r| r.1).sum();
        (rows.into_iter().map(|r| r.0).collect(), sold)
    }

    /// One step down the chain: what has to be made for what was needed so far, and what that
    /// needs in its turn.
    fn step_down(&mut self, wanted: &[Vec<f64>]) {
        let facts = self.look.facts;
        let (towns, goods) = (self.towns(), facts.goods.len());
        // What is made of each good, where.
        let made: Vec<(Vec<f64>, Vec<f64>)> = (0..goods).into_par_iter().map(|g| self.made_of(GoodId::new(g))).collect();
        self.y.digs = Vec::with_capacity(goods);
        for (g, (by_town, by_pit)) in made.into_iter().enumerate() {
            for t in 0..towns { self.y.make[t][g] = by_town[t]; }
            self.y.digs.push(by_pit);
        }
        let mut need = wanted.to_vec();
        let mut beside = vec![vec![0.0; goods]; towns];
        for t in 0..towns {
            for g in 0..goods {
                let much = self.y.make[t][g];
                if much <= 0.0 || self.felled[g] > 0.0 { continue; }
                for (way, much) in self.parts(t, g, much) {
                    let r = &facts.recipes[way.recipe];
                    let runs = much / r.makes[0].1;
                    // Whoever works it up in a campaign has what goes bad among what he takes already.
                    for (x, n) in &way.takes { need[t][x.index()] += n * runs * if r.campaign_months > 0.0 { 1.0 } else { self.y.harvests.for_one[x.index()] }; }
                    for (x, n) in &r.makes[1..] { beside[t][x.index()] += n * runs; }
                    if let Place::Plant(b) = way.place && let Some(wear) = &self.kept[t][b.index()] {
                        let size = runs / r.runs_a_year.max(1e-9) * self.look.given(&FIRST_FULL);
                        for (x, n) in &wear.goods { need[t][x.index()] += n * size; }
                    }
                }
            }
        }
        for (g, digs) in self.y.digs.iter().enumerate() {
            for (pit, much) in self.pits[g].iter().zip(digs).filter(|p| *p.1 > 0.0) {
                let (t, r) = (pit.at.town, &facts.recipes[pit.recipe]);
                let runs = much / r.makes[0].1;
                for (x, n) in &pit.takes { need[t][x.index()] += n * runs; }
                for (x, n) in &r.makes[1..] { beside[t][x.index()] += n * runs; }
                if let Some(wear) = &self.kept[t][pit.build.index()] {
                    let size = runs / r.runs_a_year.max(1e-9) * self.look.given(&FIRST_FULL);
                    for (x, n) in &wear.goods { need[t][x.index()] += n * size; }
                }
            }
        }
        // What carts, horses and hay the loads between the towns take.
        for (t, km) in self.hauls().into_iter().enumerate() {
            for (x, n) in &self.asks.carts.goods { need[t][x.index()] += n * km; }
        }
        // Half of the way, or two goods that go into each other would chase each other.
        for t in 0..towns {
            for g in 0..goods {
                self.y.need[t][g] += (need[t][g] - self.y.need[t][g]) * 0.7;
                self.y.beside[t][g] += (beside[t][g] - self.y.beside[t][g]) * 0.7;
            }
        }
    }

    /// What comes off the land of a town, and what falls off beside other things made there.
    fn comes(&self, t: usize, g: usize) -> f64 { of(&self.asks.land[t].gives, GoodId::new(g)) + self.y.beside[t][g] }

    /// Is it worth while to send it to the next town? Of what is cheap for its weight the cart eats
    /// up the price, and every town has its own.
    fn travels(&self, g: usize) -> bool { self.sent[g] }

    /// Measures of a good that can be made in a town in a year: without end in plants and at benches, but
    /// not of what a yard of its farms takes from nature.
    fn could(&self, t: usize, g: usize) -> f64 {
        if self.ways[t][g].iter().any(|w| w.dam.is_none() && !matches!(w.place, Place::Yard(_))) { return f64::INFINITY; }
        let gives = |y: &(RecipeId, f64)| { let r = &self.look.facts.recipes[y.0]; if r.main().index() == g { y.1 * r.makes[0].1 } else { 0.0 } };
        self.asks.land[t].yards.iter().map(gives).fold(0.0, f64::max)
    }

    /// How much of a good has to be made in each town, and at each of its pits.
    fn made_of(&self, good: GoodId) -> (Vec<f64>, Vec<f64>) {
        let g = good.index();
        let towns = self.towns();
        let lacks: Vec<f64> = (0..towns).map(|t| (self.y.need[t][g] - self.comes(t, g)) * self.here[t][g]).collect();
        let mut out = vec![0.0; towns];
        let mut digs = vec![0.0; self.pits[g].len()];
        if self.felled[g] > 0.0 {
            // Every town has a wood somewhere near.
            for t in 0..towns { out[t] = lacks[t].max(0.0); }
            return (out, digs);
        }
        if !self.travels(g) && digs.is_empty() {
            for t in 0..towns { if !self.ways[t][g].is_empty() { out[t] = lacks[t].max(0.0).min(self.could(t, g)); } }
            return (out, digs);
        }
        let all = lacks.iter().sum::<f64>();
        if all <= 0.0 { return (out, digs); }
        if !digs.is_empty() {
            self.dig(good, &lacks, &mut digs);
            let dug: f64 = digs.iter().sum();
            if dug >= all * 0.999 { return (out, digs); }
        }
        // Who uses much of it makes much of it, and more where hands are to be had. What goes sour
        // within the week is made where it is eaten.
        let near = quick(&self.look.facts.goods[good]);
        let still = all - digs.iter().sum::<f64>();
        let mut weights: Vec<f64> = (0..towns)
            .map(|t| if !self.ways[t][g].is_empty() { if near { lacks[t].max(0.0) } else { self.y.need[t][g] * self.y.drawn[t] } } else { 0.0 })
            .collect();
        let least = |t: usize| self.ways[t][g].iter().filter(|w| w.dam.is_none()).map(|w| self.least(w)).fold(f64::INFINITY, f64::min);
        // Where too little of it would be made to keep the smallest plant busy half of the time it
        // comes from a larger town.
        loop {
            let sum: f64 = weights.iter().sum();
            if sum <= 0.0 { return (out, digs); }
            let small = (0..towns).filter(|t| weights[*t] > 0.0 && still * weights[*t] / sum < least(*t)).min_by(|a, b| weights[*a].total_cmp(&weights[*b]).then(b.cmp(a)));
            match small {
                Some(t) if weights.iter().filter(|w| **w > 0.0).count() > 1 => weights[t] = 0.0,
                _ => {
                    for t in 0..towns { if weights[t] > 0.0 { out[t] = (still * weights[t] / sum).min(self.could(t, g)); } }
                    return (out, digs);
                }
            }
        }
    }

    /// Measures a year under which the smallest plant for a way would stand idle more than half of
    /// the time.
    fn least(&self, way: &Way) -> f64 { least_of(self.look.facts, way) }

    /// What is made of a good in a town, parted among the ways of making it. One that would hardly
    /// keep its plant busy leaves its part to the others: first that which has least of it, and of two alike the dearer.
    fn parts(&self, t: usize, g: usize, much: f64) -> Vec<(&Way, f64)> {
        let (dams, mut list): (Vec<&Way>, Vec<&Way>) = self.ways[t][g].iter().partition(|w| w.dam.is_some());
        // The river first: it is there day and night.
        let mut out: Vec<(&Way, f64)> = Vec::new();
        let mut much = much;
        for w in dams {
            let gives = w.dam.as_ref().map_or(0.0, |d| d.1).min(much);
            if gives < self.least(w) { continue; }
            much -= gives;
            out.push((w, gives));
        }
        if list.is_empty() || much <= 0.0 { return out; }
        loop {
            let sum = |hangs: bool| list.iter().filter(|w| w.hangs == hangs).map(|w| if hangs { w.share * self.y.fed[w.recipe.index()] } else { w.share }).sum::<f64>();
            let (hang, firm) = (sum(true), sum(false));
            let of_hang = if firm > 0.0 { hang.min(1.0) } else { 1.0 };
            let part = |w: &Way| if w.hangs { w.share * self.y.fed[w.recipe.index()] / hang.max(f64::MIN_POSITIVE) * of_hang } else { w.share / firm.max(f64::MIN_POSITIVE) * (1.0 - of_hang) };
            // The one goes first that has least of it, the dearer of two.
            match (0..list.len()).filter(|n| much * part(list[*n]) < self.least(list[*n])).min_by(|a, b| part(list[*a]).total_cmp(&part(list[*b])).then(b.cmp(a))) {
                Some(n) if list.len() > 1 => { list.remove(n); }
                _ => { out.extend(list.iter().map(|w| (*w, much * part(w)))); return out; }
            }
        }
    }

    /// From which pits each town has what it lacks: those from which it comes for least, dug and
    /// carted. No pit gives more a year than it could for as long as anybody reckons ahead.
    fn dig(&self, good: GoodId, lacks: &[f64], digs: &mut [f64]) {
        let pits = &self.pits[good.index()];
        let tonne = mine::tonnes(self.look, good);
        let cart = tonne_km(self.look, self.asks) * self.look.given(&WINDS) * tonne / 1000.0;
        let mut left: Vec<f64> = pits.iter().map(|p| p.could).collect();
        let mut beds = beds_of(self.look, pits, tonne);
        // By what is made elsewhere for the same want, a dear pit is not dug at all.
        for (t, lack) in lacks.iter().enumerate().filter(|l| *l.1 > 0.0) {
            let comes = |k: usize| pits[k].each + pits[k].at.at.far(self.at[t]) * cart;
            let mut order: Vec<usize> = (0..pits.len()).collect();
            order.sort_by(|a, b| comes(*a).total_cmp(&comes(*b)).then(a.cmp(b)));
            let mut open = *lack;
            for k in order {
                if open <= 0.0 { break; }
                let Some(bed) = beds.iter_mut().find(|b| b.0 == pits[k].at.bed) else { continue };
                let takes = open.min(left[k]).min(bed.1);
                digs[k] += takes;
                left[k] -= takes;
                bed.1 -= takes;
                open -= takes;
            }
        }
    }

    /// What goes from one town to another in a year: good, from, to, measures.
    fn flows(&self) -> Vec<(GoodId, usize, usize, f64)> {
        let towns = self.towns();
        let one = |g: usize| -> Vec<(GoodId, usize, usize, f64)> {
            if !self.travels(g) || self.felled[g] > 0.0 { return Vec::new(); }
            let mut spare: Vec<f64> = (0..towns).map(|t| self.comes(t, g) + self.y.make[t][g] - self.y.need[t][g]).collect();
            for (pit, much) in self.pits[g].iter().zip(self.y.digs.get(g).into_iter().flatten()) { spare[pit.at.town] += much; }
            // The nearest pairs first: nobody passes by a full shelf.
            let mut pairs: Vec<(f64, usize, usize)> = (0..towns)
                .filter(|a| spare[*a] > 0.0)
                .flat_map(|a| (0..towns).filter(|b| spare[*b] < 0.0).map(move |b| (a, b)))
                .map(|(a, b)| (self.at[a].far(self.at[b]), a, b))
                .collect();
            pairs.sort_by(|a, b| a.0.total_cmp(&b.0).then((a.1, a.2).cmp(&(b.1, b.2))));
            let mut out = Vec::new();
            for (_, a, b) in pairs {
                let much = spare[a].min(-spare[b]);
                if much <= 0.0 { continue; }
                spare[a] -= much;
                spare[b] += much;
                out.push((GoodId::new(g), a, b, much));
            }
            out
        };
        (0..self.look.facts.goods.len()).into_par_iter().flat_map_iter(one).collect()
    }

    /// What a measure of current, gas and whatever else comes by wire or pipe alone costs in each town in which works make it, on the mean of what comes by each of the ways in which
    /// they do. Current out of a dam costs next to nothing, and there is only so much of it, so the price is made by those who burn coal. Nought for everything else.
    fn made_at(&self) -> Vec<Vec<f64>> {
        let goods = &self.look.facts.goods;
        let one = |t: usize, g: usize| {
            let much = self.y.make[t][g];
            if much <= 0.0 || !matches!(goods[GoodId::new(g)].travels, Travels::Wire | Travels::Pipe) { return 0.0; }
            let parts = self.parts(t, g, much);
            let works = parts.iter().filter(|p| p.0.dam.is_none() && matches!(p.0.place, Place::Plant(_)));
            let (sum, all) = works.fold((0.0, 0.0), |s, (w, n)| (s.0 + w.each * n, s.1 + n));
            if all > 0.0 { sum / all } else { 0.0 }
        };
        (0..self.towns()).into_par_iter().map(|t| (0..goods.len()).map(|g| one(t, g)).collect()).collect()
    }

    /// Tonnes and kilometres on the roads out of each town in a year.
    fn hauls(&self) -> Vec<f64> {
        let mut out = vec![0.0; self.towns()];
        for (good, from, to, much) in self.flows() {
            let tonnes = much * self.look.facts.goods[good].weight_t;
            out[from] += tonnes * self.at[from].far(self.at[to]) / 1000.0 * self.look.given(&WINDS);
        }
        out
    }

    /// Hours a year of each trade that are wanted for hire in each town, and those of work at home.
    fn hours(&self) -> Vec<[Vec<f64>; 2]> {
        let facts = self.look.facts;
        let mut out: Vec<[Vec<f64>; 2]> = (0..self.towns()).map(|_| [vec![0.0; facts.trades.len()], vec![0.0; facts.trades.len()]]).collect();
        let add = |row: &mut Vec<f64>, hours: &[(TradeId, f64)], times: f64| for (t, h) in hours { row[t.index()] += h * times; };
        for (t, row) in out.iter_mut().enumerate() {
            for g in 0..facts.goods.len() {
                let much = self.y.make[t][g];
                if much <= 0.0 { continue; }
                if self.felled[g] > 0.0 {
                    if let Some(f) = self.field { row[0][f.index()] += much * self.felled[g]; }
                    continue;
                }
                for (way, much) in self.parts(t, g, much) {
                    let runs = much / facts.recipes[way.recipe].makes[0].1;
                    add(&mut row[if way.place == Place::Home { 1 } else { 0 }], &way.hours, runs);
                    if let Place::Plant(b) = way.place && let Some(wear) = &self.kept[t][b.index()] {
                        add(&mut row[0], &wear.hours, runs / facts.recipes[way.recipe].runs_a_year.max(1e-9) * self.look.given(&FIRST_FULL));
                    }
                }
            }
            add(&mut row[0], &self.asks.land[t].takes.hours, 1.0);
            add(&mut row[0], &self.asks.upkeep[t].hours, 1.0);
            for w in &self.y.folk[t] { if let Some(k) = w.keeps { add(&mut row[0], &[k], w.share * self.people[t]); } }
        }
        for (g, digs) in self.y.digs.iter().enumerate() {
            for (pit, much) in self.pits[g].iter().zip(digs).filter(|p| *p.1 > 0.0) {
                let r = &facts.recipes[pit.recipe];
                let runs = much / r.makes[0].1;
                add(&mut out[pit.at.town][0], &pit.hours, runs);
                if let Some(wear) = &self.kept[pit.at.town][pit.build.index()] { add(&mut out[pit.at.town][0], &wear.hours, runs / r.runs_a_year.max(1e-9) * self.look.given(&FIRST_FULL)); }
            }
        }
        for (t, km) in self.hauls().into_iter().enumerate() { add(&mut out[t][0], &self.asks.carts.hours, km); }
        out
    }

    /// Puts so many people into each trade as have the hours it is wanted for, and says what they
    /// earn by it. Tells for each town how many that would be beside all there are: over 1 where
    /// hands are short.
    fn share_out(&mut self, hours: &[[Vec<f64>; 2]]) -> Vec<f64> {
        let (asks, look) = (self.asks, self.look);
        let common = self.common.map_or(look.given(&FIRST_WAGE), |c| self.wages[c.index()]);
        let trades = look.facts.trades.len();
        let mut sums = Vec::with_capacity(self.towns());
        for t in 0..self.towns() {
            let n = self.people[t].max(1.0);
            let folk = &mut self.y.folk[t];
            let [hire, bench] = &hours[t];
            // Hours between meals, of all households: at the wheel, the loom, the wash tub. Those of
            // other trades take longer over it, and have so much less for an hour.
            let could: f64 = (0..trades).filter_map(|k| Some(bench[k] * asks.folk.slowness(TradeId::new(k))?)).sum();
            let at_home = |k: usize| asks.folk.at_home(look, TradeId::new(k), self.wages[k], common);
            let paid: f64 = (0..trades).filter(|k| asks.folk.slowness(TradeId::new(*k)).is_some()).map(|k| bench[k] * at_home(k)).sum();
            let home = if could > 0.0 { paid / could } else { common };
            // Nobody lifts a hand for less than his rest is worth to him, and whoever lives from what he owns
            // does nothing for such pay.
            for w in folk.iter_mut() {
                w.offers = w.trade.map_or(HandHours { house: w.hours.house, ..HandHours::default() }, |k| asks.folk.offers(look, w.hours, [self.wages[k.index()], common, home], w.rest));
            }
            let kitchens: f64 = folk.iter().map(|w| w.share * w.offers.kitchen).sum::<f64>() * n;
            let taken = if could > 0.0 { (kitchens / could).min(1.0) } else { 0.0 };
            // Where everybody has ground of his own to live from nobody lives by the wheel or the wash tub: those who farm have the evenings
            // for it, and the months in which nothing grows.
            let farm = |w: &Living| w.trade.is_some() && w.trade == self.field;
            let slack = if asks.folk.farmers(look) >= 1.0 { folk.iter().filter(|w| farm(w)).map(|w| w.share * w.offers.own).sum::<f64>() * n - self.field.map_or(0.0, |f| hire[f.index()]) } else { 0.0 };
            let on_farms = if could > 0.0 { (slack / could).clamp(0.0, 1.0 - taken) } else { 0.0 };
            let evenings = on_farms * could / (folk.iter().filter(|w| farm(w)).map(|w| w.share).sum::<f64>() * n).max(1e-9);
            let taken = taken + on_farms;
            let busy = (could / kitchens.max(1e-9)).min(1.0);
            let own_bench: Vec<f64> = (0..trades).map(|k| bench[k] * if asks.folk.slowness(TradeId::new(k)).is_some() { 1.0 - taken } else { 1.0 }).collect();
            // Work that anybody can take up is done by sons and by those who find no place in their
            // trade, before anybody lives by it.
            let quick: f64 = (0..trades).filter(|k| asks.folk.quick(TradeId::new(*k))).map(|k| hire[k] + own_bench[k]).sum();
            let others: f64 = folk.iter().map(|w| w.share * w.offers.other).sum::<f64>() * n;
            let by_others = if quick > 0.0 { (others / quick).min(0.9) } else { 0.0 };
            let called = if others > 0.0 { (quick * by_others / others).min(1.0) } else { 0.0 };
            let mut sum = 0.0;
            for w in folk.iter_mut() {
                let Some(k) = w.trade else {
                    sum += w.share;
                    continue;
                };
                let wants = (hire[k.index()] + own_bench[k.index()]) * if asks.folk.quick(k) { 1.0 - by_others } else { 1.0 };
                let share = if w.offers.own > 0.0 { wants / w.offers.own / n } else { 0.0 };
                w.share = share;
                sum += share;
            }
            // In a town with more work than hands everybody has a part of what they would do. Hands
            // that are left over have no trade that would feed them: they are the villagers with too
            // little land and the day labourers of the town, who wait for the harvest.
            let owners: f64 = folk.iter().filter(|w| w.trade.is_none()).map(|w| w.share).sum();
            let times = ((1.0 - owners) / (sum - owners).max(1e-9)).min(1.0);
            for w in folk.iter_mut().filter(|w| w.trade.is_some()) { w.share *= times; }
            let over = (1.0 - sum).max(0.0);
            // Where everybody can have ground, nobody waits in the town for a day's work.
            let country = if asks.folk.farmers(look) >= 1.0 { 1.0 } else { self.y.country[t] };
            for (trade, part) in [(self.field, country), (self.common, 1.0 - country)] {
                if let Some(w) = folk.iter_mut().find(|w| w.trade.is_some() && w.trade == trade) { w.share += over * part; }
            }
            let (home_pays, mut earned) = (home, 0.0);
            for w in folk.iter_mut() {
                let h = w.offers;
                let [other, kitchen] = [h.other * called, h.kitchen * busy];
                let mut out = SpentHours { house: h.house, bench: kitchen, hire: other, ..SpentHours::default() };
                let mut income = [other * common, kitchen * home, w.income[2]];
                if let Some(k) = w.trade {
                    let there = (w.share * h.own * n).max(1e-9);
                    let wants = [hire[k.index()], own_bench[k.index()]].map(|x| x * if asks.folk.quick(k) { 1.0 - by_others } else { 1.0 });
                    let less = (there / wants.iter().sum::<f64>().max(1e-9)).min(1.0);
                    let [away, home] = wants.map(|x| x * less / there * h.own);
                    if self.field == Some(k) { out.land += away } else { out.hire += away }
                    out.bench += home;
                    // Those evenings.
                    let spins = if self.field == Some(k) { evenings.min((h.own - away - home).max(0.0)) } else { 0.0 };
                    out.bench += spins;
                    // What their own ground leaves is theirs.
                    let left = if self.field == Some(k) { asks.land[t].owned * self.y.pays_rent / (w.share * n).max(1e-9) } else { 0.0 };
                    let bench = if away + home > 0.0 { home / (away + home) } else { 0.0 };
                    income = [income[0] + (h.own * (1.0 - bench) - spins).max(0.0) * self.wages[k.index()], income[1] + h.own * bench * at_home(k.index()) + spins * home_pays, left];
                }
                w.income = income;
                earned += w.share * income.iter().sum::<f64>();
                out.left = (w.hours.own + w.hours.other + w.hours.kitchen - out.bench - out.hire - out.land).max(0.0);
                w.spent = out;
            }
            // Those at rest live on what the others give up, by the law or for their parents.
            let [_, lives_on] = asks.folk.at_rest(look, TownId::new(t));
            let at_rest: f64 = folk.iter().filter(|w| w.lives == LivesOn::Savings).map(|w| w.share).sum();
            let gives = (at_rest * lives_on / earned.max(1e-9)).min(0.5);
            for w in folk.iter_mut() {
                if w.lives == LivesOn::Savings { w.income = [0.0, 0.0, gives * earned / at_rest.max(1e-9)]; } else if w.trade.is_some() { w.income = w.income.map(|x| x * (1.0 - gives)); }
            }
            sums.push(sum);
        }
        sums
    }

    /// Those who live from the land are of two kinds, which the ring need not tell apart: families with
    /// ground enough to live from, who do the work on what families hold, and those who hire
    /// themselves out for the rest. What the first live from is no wage.
    fn farmers_and_hands(&self, t: usize, w: &Living) -> Vec<Living> {
        let (part, own) = (self.asks.folk.farmers(self.look).clamp(0.0, 1.0), self.asks.land[t].own.clamp(0.0, 1.0));
        let (mut farmers, mut hands) = (w.clone(), w.clone());
        (farmers.trade, farmers.share, hands.share) = (None, w.share * part, w.share * (1.0 - part));
        // Nobody can do more than he has hours for: what is over the others do.
        let all = w.spent.land + w.spent.left;
        let theirs = (w.spent.land * own / part.max(1e-9)).clamp(((w.spent.land - all * (1.0 - part)) / part.max(1e-9)).clamp(0.0, all.max(0.0)), all.max(0.0));
        let others = (w.spent.land - theirs * part) / (1.0 - part).max(1e-9);
        (farmers.spent.land, farmers.spent.left) = (theirs, all - theirs);
        (hands.spent.land, hands.spent.left) = (others, all - others);
        // The rent of ground of their own is the farmers', and the hire of others is not.
        farmers.income = [0.0, w.income[0] + w.income[1] + w.income[2] / part.max(1e-9), 0.0];
        hands.income[2] = 0.0;
        [farmers, hands].into_iter().filter(|w| w.share > 0.0).collect()
    }

    /// The plan as everybody reads it.
    fn write(&self) -> Vec<TownYear> {
        let facts = self.look.facts;
        let hours = self.hours();
        let flows = self.flows();
        let hauls = self.hauls();
        let comes = self.comes_true();
        let brought: Vec<(GoodId, f64)> = self.made_here().into_iter().enumerate().filter(|(g, part)| *part < 1.0 && self.brings(*g)).map(|(g, part)| (GoodId::new(g), 1.0 - part)).collect();
        // What nobody has nobody has in his house either.
        let there = |list: Vec<(GoodId, f64)>| list.into_iter().map(|(g, n)| (g, n * comes[g.index()])).filter(|x| x.1 > 0.0).collect::<Vec<_>>();
        (0..self.towns())
            .map(|t| {
                let id = TownId::new(t);
                let folk: Vec<FolkYear> = self.y.folk[t]
                    .iter()
                    .filter(|w| w.share > 0.0)
                    .flat_map(|w| if self.field.is_some() && w.trade == self.field { self.farmers_and_hands(t, w) } else { vec![w.clone()] })
                    .map(|w| {
                        let (basket, keeps) = lives_on(self.look, self.asks, id, &w);
                        FolkYear { rooms: basket.rooms, servants: keeps.map_or(0.0, |k| k.1), lives: w.lives, trade: w.trade, share: w.share, school: w.school, hours: w.spent, income: w.income, uses: there(basket.uses), stands: there(basket.stands), joined: basket.joined }
                    })
                    .collect();
                let mut work = Vec::new();
                for g in 0..facts.goods.len() {
                    let much = self.y.make[t][g];
                    if much <= 0.0 || self.felled[g] > 0.0 { continue; }
                    for (way, much) in self.parts(t, g, much) {
                        let r = &facts.recipes[way.recipe];
                        let runs = much / r.makes[0].1;
                        let size = runs / r.runs_a_year.max(1e-9) * self.look.given(&FIRST_FULL);
                        let place = match way.place {
                            Place::Home => WorkPlace::Home,
                            Place::Plant(build) => match &way.dam {
                                Some((f, _)) => WorkPlace::Dam { build, size: f.size, reach: f.reach, along_m: f.along_m as f32, high_m: f.high_m as f32 },
                                None => WorkPlace::Plant { build, size },
                            },
                            Place::Yard(build) => WorkPlace::Yard { build, size },
                        };
                        work.push(WorkYear { recipe: way.recipe, place, runs, takes: way.takes.clone(), hours: way.hours.clone() });
                    }
                }
                let mut makes = self.y.make[t].clone();
                for (g, digs) in self.y.digs.iter().enumerate() {
                    for (pit, much) in self.pits[g].iter().zip(digs).filter(|p| *p.1 > 0.0 && p.0.at.town == t) {
                        let r = &facts.recipes[pit.recipe];
                        let runs = much / r.makes[0].1;
                        makes[g] += much;
                        let size = runs / r.runs_a_year.max(1e-9) * self.look.given(&FIRST_FULL);
                        work.push(WorkYear { recipe: pit.recipe, place: WorkPlace::Pit { build: pit.build, size, bed: pit.at.bed, at: pit.at.at }, runs, takes: pit.takes.clone(), hours: pit.hours.clone() });
                    }
                }
                for (g, much) in makes.iter_mut().enumerate() { *much += self.comes(t, g); }
                let [wanted, at_home] = hours[t].clone();
                let mut had = vec![0.0; facts.trades.len()];
                for w in &self.y.folk[t] {
                    if let Some(k) = w.trade { had[k.index()] += w.share * w.offers.own * self.people[t]; }
                }
                let mut larder = self.asks.folk.larder(self.look, id);
                for f in &folk { for (g, n) in self.asks.folk.laid_in(self.look, id, &f.uses) { put(&mut larder, g, n * f.share); } }
                TownYear {
                    custom: self.look.board.living.get(id).map_or_else(Default::default, |l| l.year),
                    new_land: self.new_land,
                    brought: brought.clone(),
                    folk,
                    work,
                    wanted,
                    had,
                    at_home,
                    land: self.look.facts.goods.ids().map(|g| (g, (self.y.need[t][g.index()] - self.y.make[t][g.index()] - self.y.beside[t][g.index()]).max(0.0) + self.y.barns[g.index()] / self.towns() as f64)).filter(|g| g.1 > 0.0 && self.pits[g.0.index()].is_empty() && self.felled[g.0.index()] <= 0.0).collect(),
                    uses: list(&self.y.need[t]),
                    makes: list(&makes),
                    larder,
                    lies: self.asks.land[t].lies,
                    rent: self.asks.land[t].rent * self.y.pays_rent,
                    pays_rent: self.y.pays_rent,
                    mended: self.asks.mended[t].clone(),
                    comes: flows.iter().filter(|f| f.2 == t).map(|f| (f.0, TownId::new(f.1), f.3)).collect(),
                    hauls: hauls[t],
                }
            })
            .collect()
    }
}

/// What a head of people who live in one way buys in a year, and the servants they keep.
fn lives_on(look: &Look, asks: &YearAsks, town: TownId, w: &Living) -> (board::Basket, Option<(TradeId, f64)>) {
    let pounds: f64 = w.income.iter().sum();
    let of = |pounds: f64| asks.folk.basket(look, town, w.lives, w.trade, w.school, pounds);
    let first = of(pounds);
    let Some((k, hours)) = asks.folk.servants(look, town, w.lives, pounds, first.rooms).filter(|k| k.1 > 0.0) else { return (first, None) };
    (of(pounds - hours * cost::wage(look, town, k)), Some((k, hours)))
}

/// How much more an owner's household lives on than another owner's: landlords beside masters.
fn rich(look: &Look, lives: LivesOn) -> f64 { if lives == LivesOn::Property { 1.0 } else { look.given(&MASTERS_LIVE) } }

/// What a thing is made of: of all that goes into a run, what weighs most.
fn made_of(facts: &facts::Catalogue, recipe: RecipeId) -> Option<GoodId> {
    let weighs = |t: &(GoodId, f64)| facts.goods[t.0].weight_t * t.1;
    facts.recipes[recipe].takes.iter().max_by(|a, b| weighs(a).total_cmp(&weighs(b)).then(b.0.cmp(&a.0))).map(|t| t.0)
}

/// Measures a year under which the smallest plant for a way would stand idle more than half of the time.
fn least_of(facts: &facts::Catalogue, way: &Way) -> f64 {
    let Place::Plant(b) = way.place else { return 0.0 };
    let r = &facts.recipes[way.recipe];
    facts.builds[b].sizes[0] * r.runs_a_year * r.makes[0].1 * 0.5
}

/// Pounds for a tonne and a kilometre from town to town.
fn tonne_km(look: &Look, asks: &YearAsks) -> f64 {
    let goods: f64 = asks.carts.goods.iter().map(|(g, n)| n * cost::to_have(look, TownId(0), *g).unwrap_or(0.0)).sum();
    goods + asks.carts.hours.iter().map(|(k, h)| h * cost::wage(look, TownId(0), *k)).sum::<f64>()
}

/// The ways of making a good in a town, each with what it costs, everything counted, the cheapest first: at
/// somebody's bench, in a plant, or in a yard of the farms. None for what is only dug or grown.
///
/// What falls off beside it brings something in as far as somebody takes it (`taken`, by good). In the country of 1900 oil out of cotton
/// seed cost nothing once, since the cake that is left was sold, eleven times as much of it as the beasts could eat.
fn ways_of(look: &Look, asks: &YearAsks, town: TownId, good: GoodId, taken: &[f64], harvests: &Harvests) -> Vec<Way> {
    let facts = look.facts;
    let common = facts.trades.iter().find(|(_, t)| t.usual_for.contains(&Task::Hauling)).map_or(look.given(&FIRST_WAGE), |(id, _)| cost::wage(look, town, id));
    let mut out: Vec<Way> = Vec::new();
    let mut dams: Vec<(RecipeId, BuildId)> = Vec::new();
    for id in &facts.find.made_by[good] {
        let r = &facts.recipes[*id];
        // Beasts are killed in the yards of the farms, which send meat, hides and tallow.
        let killed = |g: GoodId| facts.goods[g].travels == Travels::OnFoot || facts.herds.rows().iter().any(|h| h.good == g && !h.killed.is_empty());
        if r.takes.iter().any(|t| killed(t.0)) { continue; }
        // Cane is cut in one month and sour in the next week. Whoever presses it works for some weeks of the year, and the plan
        // of a whole one cannot live by him: it had half a hundredweight of sugar a head in 1900, a fifth of all food, and lived
        // not a stalk of it came to a mill.
        if r.takes.iter().any(|t| facts.goods[t.0].spoils_a_day > books::FRESH[0] && facts.crops.rows().iter().any(|c| c.gives.first().is_some_and(|g| g.0 == t.0))) { continue; }
        if r.forbidden || r.digs.is_some() || r.makes.is_empty() || r.main() != good || r.makes[0].1 <= 0.0 || !known(look, town, &r.knows) { continue; }
        let place = if asks.folk.at_a_bench(*id) {
            Place::Home
        } else if let Some(b) = plant_of(look, *id).filter(|b| known(look, town, &facts.builds[*b].knows)) {
            // What a river gives hangs on its valley, and is held against the others below.
            if crate::water::is_dam(look, *id, b) { dams.push((*id, b)); continue; }
            Place::Plant(b)
        } else if let Some(b) = r.plant.filter(|b| r.runs_a_year > 0.0 && asks.land[town.index()].yards.iter().any(|y| y.0 == *id) && known(look, town, &facts.builds[*b].knows)) {
            Place::Yard(b)
        } else {
            continue;
        };
        let size = match place { Place::Home => 1.0, Place::Plant(b) | Place::Yard(b) => 1.0f64.clamp(facts.builds[b].sizes[0], facts.builds[b].sizes[1].max(facts.builds[b].sizes[0])) };
        let ask = cost::RunAsk { recipe: *id, town, runs_a_year: 0.0, size, skill: None, but: &[], patience: look.given(&WAITING), river_kw: 0.0, ground: None, only_run: false };
        let Some(mut run) = cost::run(look, &ask) else { continue };
        if let Some(one) = run.fuel {
            let fires = crate::sums::fires(look, town, *id, size);
            if let Some((_, much, pounds, _)) = fires.iter().find(|f| f.0 == one).copied() {
                if let Some(t) = run.takes.iter_mut().find(|t| t.0 == one) { t.1 = (t.1 - much).max(0.0); }
                for (g, n, coin, part) in fires {
                    match run.takes.iter_mut().find(|t| t.0 == g) { Some(t) => t.1 += n * part, None => run.takes.push((g, n * part)) }
                    run.whole += (coin - pounds) * part;
                    run.each += (coin - pounds) * part / r.makes[0].1;
                }
                run.takes.retain(|t| t.1 > 0.0);
            }
        }
        // What is laid in at the harvest, and goes bad before it is worked up.
        let mut rots = 0.0;
        for (g, n) in &mut run.takes {
            let more = *n * (harvests.laid_in(*g, r.campaign_months) - 1.0);
            if more > 0.0 { (*n, rots) = (*n + more, rots + more * cost::to_have(look, town, *g).unwrap_or(0.0)); }
        }
        let in_vain: f64 = rots + r.makes[1..].iter().map(|(g, n)| n * cost::fetches(look, town, *g) * (1.0 - taken.get(g.index()).copied().unwrap_or(1.0))).sum::<f64>();
        let mut each = if in_vain > 0.0 { ((run.whole + in_vain) / r.makes[0].1).max(run.each) } else { run.each };
        if place == Place::Home {
            // Whoever makes it does all of it himself, in hours between meals that cost little, or in those of
            // somebody who has learnt it and would be paid for them elsewhere.
            let paid: f64 = run.hands.iter().map(|(t, h)| h * cost::wage(look, town, *t)).sum();
            run.hands = asks.folk.by_one(&run.hands);
            let worth: f64 = run.hands.iter().map(|(t, h)| h * asks.folk.at_home(look, *t, cost::wage(look, town, *t), common)).sum();
            each += (worth - paid) / r.makes[0].1;
        }
        if each.is_finite() && each > 0.0 { out.push(Way { recipe: *id, place, takes: run.takes, hours: run.hands, each, share: 0.0, hangs: false, dam: None }); }
    }
    out.sort_by(|a, b| a.each.total_cmp(&b.each).then(a.recipe.cmp(&b.recipe)));
    // Ways that differ only in what they do without are one: where stainless steel is to be had nobody
    // plans a second row of works without it.
    let mut seen: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    out.retain(|w| seen.insert(facts::load::kind_name(&facts.recipes[w.recipe].name)));
    let Some(least) = out.first().map(|w| w.each) else { return out };
    for w in &mut out { w.share = maths::pow(least / w.each, look.given(&SHARPLY)); }
    for (id, build) in dams {
        let Some(fall) = crate::water::fall_for(look, town, id, build, least) else { continue };
        let r = &facts.recipes[id];
        let gives = fall.size * r.runs_a_year * r.makes[0].1 * look.given(&USE);
        out.push(Way { recipe: id, place: Place::Plant(build), takes: fall.run.takes.clone(), hours: fall.run.hands.clone(), each: fall.each, share: 0.0, hangs: false, dam: Some((fall, gives)) });
    }
    out
}

/// Two towns may have found the same valley. It is the one's for whom it gives the most for its cost.
fn one_dam_to_a_valley(ways: &mut [Vec<Vec<Way>>]) {
    /// Nearer than this two walls stand in one another's water.
    const APART_M: f64 = 3000.0;
    let mut all: Vec<(f64, usize, usize, Spot, ReachId)> = Vec::new();
    for (t, town) in ways.iter().enumerate() {
        for (g, list) in town.iter().enumerate() { all.extend(list.iter().filter_map(|w| w.dam.as_ref().map(|(f, _)| (w.each, t, g, f.gate, f.reach)))); }
    }
    all.sort_by(|a, b| a.0.total_cmp(&b.0).then((a.1, a.2).cmp(&(b.1, b.2))));
    let mut kept: Vec<(Spot, ReachId)> = Vec::new();
    for (_, t, g, gate, reach) in all {
        if kept.iter().any(|(at, r)| *r == reach || at.far(gate) < APART_M) { ways[t][g].retain(|w| w.dam.is_none()); } else { kept.push((gate, reach)); }
    }
}

/// Leaves out every way that takes as much of a thing as it makes, once all that goes into it is
/// followed down: zinc ore sorted out of lead ore that was sorted out of zinc ore. Priced by the
/// tonne each half of such a ring looks cheap, and a plan that went by it would grow without end.
fn leave_out_rings(facts: &facts::Catalogue, ways: &mut [Vec<Way>]) {
    let goods = ways.len();
    // Each thing once, however many of the ways take it.
    let takes = |ways: &[Way]| -> Vec<(usize, f64)> {
        let all: f64 = ways.iter().map(|w| w.share).sum();
        let mut out = std::collections::BTreeMap::<usize, f64>::new();
        for w in ways { for (x, n) in &w.takes { *out.entry(x.index()).or_default() += n * w.share / all / facts.recipes[w.recipe].makes[0].1; } }
        out.into_iter().collect()
    };
    // Which goods lead back to themselves at all: those that are left when whatever takes none of the
    // others, and whatever none of the others takes, has been put aside.
    let mut edges: Vec<Vec<(usize, f64)>> = ways.iter().map(|w| takes(w)).collect();
    let mut in_ring: Vec<bool> = edges.iter().map(|e| !e.is_empty()).collect();
    loop {
        let mut taken = vec![false; goods];
        for g in (0..goods).filter(|g| in_ring[*g]) { for (x, _) in &edges[g] { taken[*x] = true; } }
        let less: Vec<usize> = (0..goods).filter(|g| in_ring[*g] && (!taken[*g] || edges[*g].iter().all(|(x, _)| !in_ring[*x]))).collect();
        if less.is_empty() { break; }
        for g in less { in_ring[g] = false; }
    }
    // Longer than any ring of real making.
    const STEPS: usize = 12;
    for g in 0..goods {
        if !in_ring[g] { continue; }
        let comes_back = |way: &Way| -> f64 {
            let mut now: Vec<(usize, f64)> = way.takes.iter().map(|(x, n)| (x.index(), n / facts.recipes[way.recipe].makes[0].1)).collect();
            let mut back = 0.0;
            for _ in 0..STEPS {
                let mut next = std::collections::BTreeMap::<usize, f64>::new();
                for (x, n) in now {
                    if x == g { back += n; continue; }
                    if !in_ring[x] || n < 1e-9 { continue; }
                    for (y, m) in &edges[x] { *next.entry(*y).or_default() += n * m; }
                }
                now = next.into_iter().collect();
                if back >= 1.0 || now.is_empty() { break; }
            }
            back
        };
        let keeps: Vec<bool> = ways[g].iter().map(|w| comes_back(w) < 1.0).collect();
        if keeps.iter().all(|k| *k) { continue; }
        let mut keeps = keeps.into_iter();
        ways[g].retain(|_| keeps.next().unwrap_or(true));
        edges[g] = takes(&ways[g]);
    }
}

/// What is new has not reached everybody, and each has come as far as he has and no further. Of all makers so many have the
/// cheapest way of all; of those who have not, so many the next, and only whom none of it has reached does as was always done
/// (`taking`). Each takes what costs him least of the ways he has, or one that costs about as little.
///
/// Whoever had not got the newest was once put back to the oldest. By that a third of the cotton of 1900 was spun
/// at the wheel, since a third of the mills had mules and no rings yet, and a quarter of a country lived by it.
fn new_and_plain(look: &Look, town: TownId, ways: &mut [Way]) {
    let ideas = |w: &Way| crate::taking::ideas_of(look, w.recipe, match w.place { Place::Home => None, Place::Plant(b) | Place::Yard(b) => Some(b) });
    let new: Vec<Vec<IdeaId>> = ways.iter().map(ideas).collect();
    // The cheapest stands first.
    let plain = ways.iter().zip(&new).find(|w| w.1.is_empty()).map(|w| w.0.each);
    if plain.is_none() || new.iter().all(|i| i.is_empty()) { return; }
    let gone: Vec<f64> = ways.iter().zip(&new).map(|(w, ideas)| if ideas.is_empty() { 1.0 } else { crate::taking::gone_over(look, town, ideas, plain, w.each).clamp(0.0, 1.0) }).collect();
    let sharply = look.given(&SHARPLY);
    let (mut shares, mut have) = (vec![0.0f64; ways.len()], 0.0f64);
    for n in 0..ways.len() {
        let part = gone[n] - have;
        if part <= 0.0 { continue; }
        have = gone[n];
        let likes = |m: usize| maths::pow(ways[n].each / ways[m].each, sharply) * (gone[m] / gone[n]).min(1.0);
        let all: f64 = (n..ways.len()).map(likes).sum();
        for m in n..ways.len() { shares[m] += part * likes(m) / all; }
    }
    for (w, share) in ways.iter_mut().zip(shares) { w.share = share; }
}

/// Every outcrop of a good in the old country with the way that wins it for least.
fn pits_of(look: &Look, good: GoodId, shows: &[Outcrop], dug_at: &std::collections::BTreeMap<(BedId, Spot), f64>) -> Vec<Pit> {
    let facts = look.facts;
    let tonne = mine::tonnes(look, good);
    let one = |s: &Outcrop| {
        let town = TownId::new(s.town);
        let ore = look.land.beds[s.bed].bed.ore;
        let lode = dug_at.get(&(s.bed, s.at)).and_then(|t| mine::after_years(look, s.bed, s.at, *t)).unwrap_or(s.lode);
        let s = &Outcrop { lode, ..*s };
        let ways = facts.find.made_by[good].iter().filter(|r| facts.recipes[**r].digs == Some(ore) && suits(&facts.recipes[**r], s.lode.depth_m as f64, s.lode.grade as f64));
        let mut ways: Vec<(f64, RecipeId, BuildId, cost::RunCost)> = ways
            .filter_map(|r| {
                let recipe = &facts.recipes[*r];
                if !known(look, town, &recipe.knows) { return None; }
                // Nor from deeper than the ropes of the year reach.
                let build = plant_of(look, *r).filter(|b| known(look, town, &facts.builds[*b].knows) && s.lode.depth_m as f64 <= cost::winds_to(look, town, *b))?;
                let size = 1.0f64.clamp(facts.builds[build].sizes[0], facts.builds[build].sizes[1].max(facts.builds[build].sizes[0]));
                let ask = cost::RunAsk { recipe: *r, town, runs_a_year: 0.0, size, skill: None, but: &[], patience: look.given(&WAITING), river_kw: 0.0, ground: None, only_run: false };
                let run = cost::run(look, &ask)?;
                run.each.is_finite().then_some((run.each, *r, build, run))
            })
            .collect();
        ways.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        // Every pit is dug in one way, the old or the new.
        let ideas = |w: &(f64, RecipeId, BuildId, cost::RunCost)| crate::taking::ideas_of(look, w.1, Some(w.2));
        let plain = ways.iter().find(|w| ideas(w).is_empty()).map(|w| w.0);
        let luck = look.chance.who(look.land.beds[s.bed].bed.key).why("the old way or the new on the first day").unit();
        let (each, recipe, build, run) = ways.into_iter().find(|w| luck < crate::taking::gone_over(look, town, &ideas(w), plain, w.0) || ideas(w).is_empty())?;
        let could = crate::prospect::ore_near(look, &s.lode) / look.given(&HORIZON) / tonne;
        Some(Pit { at: *s, recipe, build, takes: run.takes, hours: run.hands, each, could })
    };
    shows.iter().filter(|s| facts.ores[look.land.beds[s.bed].bed.ore].good == good).filter_map(one).collect()
}

/// The beds that some pits draw on, and measures a year that each could give for as long as anybody reckons ahead: the spots of one bed draw on the same ore.
fn beds_of(look: &Look, pits: &[Pit], tonne: f64) -> Vec<(BedId, f64)> {
    let mut beds: Vec<(BedId, f64)> = Vec::new();
    for p in pits {
        if beds.iter().all(|b| b.0 != p.at.bed) { beds.push((p.at.bed, look.land.beds[p.at.bed].bed.tonnes.iter().sum::<f64>() / look.given(&HORIZON) / tonne)); }
    }
    beds
}

/// What a plant of size 1 wears away in a year, each part made anew by what is cheapest to own.
/// Whoever minds it is counted with its runs. None for what is no plant.
fn wears(look: &Look, town: TownId, build: BuildId) -> Option<Takes> {
    let b = &look.facts.builds[build];
    if !matches!(b.kind, BuildKind::Plant | BuildKind::Mine | BuildKind::Shop | BuildKind::Office | BuildKind::Water | BuildKind::Farm) { return None; }
    let price = |g: GoodId| cost::to_have(look, town, g).unwrap_or(f64::INFINITY);
    let mut out = Takes::default();
    for part in b.parts.iter().filter(|p| p.years > 0.0) {
        let a_year = |w: &facts::PartWay| {
            let goods: f64 = w.goods.iter().map(|(g, a)| a * price(*g)).sum();
            (goods + w.hours.iter().map(|h| h.hours * cost::wage(look, town, h.trade)).sum::<f64>()) / cost::lasts(look.facts, part, w)
        };
        let Some(way) = part.ways.iter().filter(|w| known(look, town, &w.knows)).min_by(|x, y| a_year(x).total_cmp(&a_year(y))) else { continue };
        let years = cost::lasts(look.facts, part, way);
        for (g, a) in &way.goods { put(&mut out.goods, *g, a / years); }
        for h in &way.hours { put(&mut out.hours, h.trade, h.hours / years); }
    }
    Some(out)
}
