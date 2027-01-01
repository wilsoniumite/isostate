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

mod digging;
mod harvests;
mod living;
mod loads;
mod making;

use base::*;
use board::{FolkYear, Households, LivesOn, Look, Opening, Takes, TownYear, WorkPlace, WorkYear, YearAsks};
use cost::{FIRST_WAGE, fleeting};
use digging::{Pit, beds_of, pits_of};
use facts::Task;
use harvests::Harvests;
use living::{FIELD, Living, all_livings, lives_on};
use making::{Place, Way, ways_of, ways_of_the_country, wears};
use rayon::prelude::*;
use works::plan::{FIRST_BUDGET, FIRST_FULL, Outcrop, Workings, good_line, known, of, ore_in_reach, put, quick, tonnes};

/// Steps down the chain in each of them. The next round goes on where this one stopped.
const STEPS: usize = 4;
/// Measures a year that nobody can write down ([`Amount`]). What is no longer wanted is less by seven tenths in each step and would never be gone: a town that wanted a spinning wheel
/// forty rounds ago wanted a number too small to divide by, and what one wheel costs there was nought, or none at all.
const CRUMB: f64 = 1.0 / ONE as f64;
/// How much of a gap between hands and work is made good in one round.
const TOWARDS: f64 = 0.4;
/// A year stands still when less than this part of all that is wanted in it, by worth, has moved in a round.
const RESTS: f64 = 0.01;

/// The plan as far as it has got. Prices are looked for at the same time as the plan is made
/// (`begin`), so it is taken up again whenever they have moved.
pub struct OldYear {
    shows: Vec<Outcrop>,
    /// What had been dug before anybody dug who does so in this year.
    old: Workings,
    // Measures a year by town and good.
    need: Vec<Vec<f64>>,
    make: Vec<Vec<f64>>,
    beside: Vec<Vec<f64>>,
    /// Of what is wanted, what the halls sell ([`board::Sold`]). Only what they cannot give is made by anybody else.
    halls: Vec<Vec<f64>>,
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
    /// By good: does it fetch less than making it costs, since so much of it falls off, grows or is dug? Then nobody makes any, and whoever gets none of it goes without.
    not_worth_making: Vec<bool>,
    /// Of everything that can only fall off and is parted among those who would have it: how many times its price they could give before they made
    /// their thing in another way.
    rationed: Vec<(GoodId, f64)>,
    /// Measures a year of each good that all pits together could give for as long as anybody reckons ahead, whether or not anybody digs so much.
    could_dig: Vec<f64>,
    /// By town and good: pounds for which a measure is to be had there, as this plan makes it ([`Plan::costs`]).
    costs: Vec<Vec<f64>>,
    /// By good: what goes into a measure of it by those ways, on the mean of the country.
    goes_in: Vec<Vec<(GoodId, f64)>>,
    pub harvests: Harvests,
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
    /// Pounds for a tonne and a kilometre of road.
    cart: f64,
    /// What a plant of size 1 wears away in a year, by town and build.
    kept: Vec<Vec<Option<Takes<f64>>>>,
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
        let none = || vec![vec![0.0; facts.goods.len()]; towns];
        OldYear {
            shows: ore_in_reach(look, opening),
            old: Workings::of_old(opening),
            need: none(),
            make: none(),
            beside: none(),
            halls: none(),
            digs: Vec::new(),
            dug_at: Default::default(),
            folk: opening.towns.iter().enumerate().map(|(t, first)| all_livings(look, folk, TownId::new(t), first)).collect(),
            drawn: vec![1.0; towns],
            country: opening.towns.iter().map(|t| t.country_people as f64 / ((t.people + t.country_people) as f64).max(1.0)).collect(),
            // A guess, and soon forgotten: a sixth of what everybody earns.
            owners: people * look.given(&FIRST_BUDGET) * look.given(&FIRST_WAGE) / 6.0,
            pays_rent: 1.0,
            fed: vec![1.0; facts.recipes.len()],
            taken: vec![1.0; facts.goods.len()],
            left_to_burn: vec![false; facts.goods.len()],
            can_make: vec![false; facts.goods.len()],
            not_worth_making: vec![false; facts.goods.len()],
            rationed: Vec::new(),
            could_dig: vec![0.0; facts.goods.len()],
            costs: none(),
            goes_in: vec![Vec::new(); facts.goods.len()],
            harvests: Harvests::of(look, opening),
        }
    }

    /// Goes round the ring so many times more, at the prices that stand on the board now.
    pub fn go_on(&mut self, look: &Look, opening: &Opening, asks: &YearAsks, rounds: usize) {
        // How many hands there are to a head goes by the ages, and those are being looked for with the rest; all that somebody can do goes by the
        // custom, which has moved as well ([`OldYear::customs`]). So both are asked again, and how many are at rest at such ages.
        self.folk.par_iter_mut().enumerate().for_each(|(t, folk)| {
            let id = TownId::new(t);
            let at_rest = asks.folk.at_rest(look, id)[0] * (1.0 - folk.iter().filter(|w| w.owns()).map(|w| w.share).sum::<f64>());
            for w in folk {
                w.hours = asks.folk.hours(look, id, w.lives, w.trade, w.school);
                if w.lives == LivesOn::Savings { w.share = at_rest; }
            }
        });
        let mut plan = Plan::draw(look, opening, asks, self);
        // At the same prices a year soon comes to rest. Whoever goes round once more after that hears what he knows already.
        for _ in 0..rounds {
            let was = plan.y.need.clone();
            plan.go_round();
            if plan.moved(&was) < RESTS { break; }
        }
        // Who makes a thing of what falls off can turn to another way ([`Plan::ration`]). Whoever only wants a fire goes by its price.
        let burns = |g: usize| look.facts.goods[GoodId::new(g)].burns.is_some();
        let left_to_burn = plan.falls_off.iter().enumerate().map(|(g, falls)| *falls && burns(g)).collect();
        let can_make = (0..look.facts.goods.len()).map(|g| plan.ways.iter().any(|t| !t[g].is_empty())).collect();
        let could_dig = plan.pits.iter().enumerate().map(|(g, pits)| {
            let tonne = tonnes(look, GoodId::new(g));
            beds_of(look, pits, tonne).into_iter().map(|(bed, gives)| pits.iter().filter(|p| p.at.bed == bed).map(|p| p.could).sum::<f64>().min(gives)).sum()
        }).collect();
        let rationed = plan.rationed();
        let (costs, goes_in) = plan.costs();
        // How deep they have got is asked again in the next round.
        let dug: Vec<((BedId, Spot), f64)> = plan.pits.iter().enumerate().flat_map(|(g, pits)| {
            let tonne = tonnes(look, GoodId::new(g));
            pits.iter().enumerate().map(move |(k, p)| (g, k, (p.at.bed, p.at.at), tonne))
        }).map(|(g, k, spot, tonne)| (spot, plan.y.digs.get(g).and_then(|d| d.get(k)).copied().unwrap_or(0.0) * tonne)).collect();
        (self.left_to_burn, self.can_make, self.could_dig, self.rationed, self.costs, self.goes_in) = (left_to_burn, can_make, could_dig, rationed, costs, goes_in);
        if opening.beginning.start != board::Start::NewLand {
            for (spot, tonnes) in dug { let was = self.dug_at.entry(spot).or_insert(0.0); *was += (tonnes - *was) * TOWARDS; }
        }
        let there = self.there(asks);
        for (g, taken) in self.taken.iter_mut().enumerate() {
            let now = if there[g] > 0.0 { (self.need.iter().map(|t| t[g]).sum::<f64>() / there[g]).min(1.0) } else { 1.0 };
            *taken += (now - *taken) * TOWARDS;
        }
    }

    /// Pounds for which a measure of each good is to be had in each town as it is made in this plan, or would be if anybody wanted some: at the last prices of all that goes into it.
    /// Nought for what nobody here knows how to make.
    pub fn costs(&self) -> &[Vec<f64>] { &self.costs }

    /// By how many pounds a measure of everything is dearer or cheaper when some of it is by so many already (`by`), and with it whatever is made of that. Those of `fixed` stay as they were said.
    pub fn dearer_with(&self, by: &mut [f64], fixed: &[bool]) {
        // Longer than any chain of real making, and what comes round again in a ring is less each time: nobody goes a way that takes as much of a thing as it makes ([`making::leave_out_rings`]).
        const STEPS: usize = 16;
        let first = by.to_vec();
        for _ in 0..STEPS {
            for g in (0..by.len()).filter(|g| !fixed[*g] && !self.goes_in[*g].is_empty()) { by[g] = first[g] + self.goes_in[g].iter().map(|(x, n)| n * by[x.index()]).sum::<f64>(); }
        }
    }

    /// Measures a year of each good that are wanted in the whole country.
    pub fn wanted(&self) -> Vec<f64> { (0..self.can_make.len()).map(|g| self.need.iter().map(|t| t[g]).sum()).collect() }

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

    /// What is asked of the land in a year, by town and good: all that is used and is not made, dug,
    /// sold by a hall or left over from anything.
    pub fn asks_of_the_land(&self) -> Vec<Vec<f64>> {
        self.need.iter().zip(&self.make).zip(&self.beside).zip(&self.halls).map(|(((need, make), beside), halls)| need.iter().zip(make).zip(beside).zip(halls).map(|(((n, m), b), h)| (n - m - b - h).max(0.0)).collect()).collect()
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
        let grows: f64 = asks.land.iter().map(|l| l.grows_m3.0).sum();
        let wood: Vec<(GoodId, f64)> = asks.land.first().map_or(Vec::new(), |l| l.wood_m3.clone());
        // Beside what the coppices give, which belong to the farms.
        let felled: f64 = wood.iter().map(|(g, m3)| (need(g.index()) - there[g.index()]).max(0.0) * m3).sum();
        let of_woods = wood.iter().map(|(g, _)| (*g, felled / grows.max(1e-9)));
        // And what can only fall off beside something else, and is shared out among those who make a thing of it ([`Plan::ration`]), is worth as much
        // as brings them to go another way. At a fifth of what its oil and its cake came to, cotton seed of
        // which there was not a pound to be had was the best business in the country of 1950.
        let shared = self.rationed.iter().filter(|(g, _)| !self.left_to_burn[g.index()]).copied();
        (0..there.len()).filter(|g| caught.iter().any(|c| c.0.index() == *g) || self.left_to_burn[*g] || dug(*g) && !self.can_make[*g] || ground.contains(&GoodId::new(*g)) && !self.can_make[*g]).filter(|g| need(*g) > 0.0 || there[*g] > 0.0).map(|g| (GoodId::new(g), need(g) / there[g].max(1e-9))).chain(of_woods).chain(shared).collect()
    }

    /// Nobody makes on purpose what fetches less than that costs. For petrol that a tenth too few refineries gave at a fifth of a pound the plan of 1990 once boiled a million
    /// measures of spirits at fifty, out of four times the corn that there was, and in the next round none.
    pub fn leave_unmade(&mut self, goods: Vec<bool>) { self.not_worth_making = goods; }

    /// Is any of it made on purpose in this plan?
    pub fn makes(&self, g: usize) -> bool { self.make.iter().any(|t| t[g] > 0.0) }

    /// Of each good that somebody could make and that falls off beside something else as well, comes off the land or is dug: how many times what comes so, or could be dug, is wanted in
    /// the whole country. What is felled, or cannot be made on purpose, is [`OldYear::wanted_over`]'s.
    pub fn falls_beside(&self, asks: &YearAsks) -> Vec<(GoodId, f64)> {
        let goods = self.need.first().map_or(0, Vec::len);
        let all = |rows: &[Vec<f64>], g: usize| rows.iter().map(|t| t[g]).sum::<f64>();
        (0..goods).filter(|g| self.can_make[*g] && !self.left_to_burn[*g]).filter_map(|g| {
            let beside = all(&self.beside, g) + self.could_dig[g] + asks.land.iter().map(|l| of(&l.gives, GoodId::new(g)).0).sum::<f64>();
            (beside > 0.0).then(|| (GoodId::new(g), all(&self.need, g) / beside))
        }).collect()
    }

    /// Measures a year of each good that come about in the whole country, by whatever way.
    fn there(&self, asks: &YearAsks) -> Vec<f64> {
        let goods = self.need.first().map_or(0, Vec::len);
        let mut out = vec![0.0; goods];
        for row in self.make.iter().chain(&self.beside).chain(&self.halls) { out.iter_mut().zip(row).for_each(|(a, x)| *a += x); }
        for (g, digs) in self.digs.iter().enumerate() { out[g] += digs.iter().sum::<f64>(); }
        for (g, n) in asks.land.iter().flat_map(|l| &l.gives) { out[g.index()] += n.0; }
        out
    }

    /// Goods that nobody here can have, by any way: not grown, not felled, not dug, not made of
    /// what there is, and not left over from anything. `bears` says of every good whether the land
    /// here can.
    pub fn not_to_be_had(&self, look: &Look, opening: &Opening, asks: &YearAsks, bears: &[bool]) -> Vec<GoodId> {
        let facts = look.facts;
        let grown = |g: GoodId| bears[g.index()] || asks.land.iter().any(|l| l.felled.iter().any(|f| f.0 == g));
        let dug = |g: GoodId| !pits_of(look, g, &self.shows, &self.old, &self.dug_at).is_empty();
        // Left over from something else: rags of worn cloth, tar of a charcoal heap. But not from what is dug where nothing lies: every
        // country without a drop of oil once had gas and diesel to burn, for a well leaves gas over, and in 1900 most of its fires and
        // lamps went by them in the plan. On the first market day there was none.
        let lies = self.ores(look);
        let usual = |r: &facts::Recipe| !r.forbidden && known(look, TownId(0), &r.knows) && r.digs.is_none_or(|ore| lies[ore.index()]);
        let left = |g: GoodId| facts.recipes.rows().iter().any(|r| usual(r) && r.makes.iter().skip(1).any(|m| m.0 == g) && r.takes.iter().all(|t| priced(look, t.0)));
        facts.goods.ids().filter(|g| priced(look, *g) && !grown(*g) && !left(*g) && !dug(*g) && (0..opening.towns.len()).all(|t| ways_of(look, asks, TownId::new(t), *g, &[], &self.harvests).is_empty())).collect()
    }

    pub fn write(&mut self, look: &Look, opening: &Opening, asks: &YearAsks) -> Vec<TownYear> { Plan::draw(look, opening, asks, self).write() }
}

fn priced(look: &Look, good: GoodId) -> bool { good_line(look, TownId(0), good).price.is_some() }

fn a_year(row: Vec<f64>) -> Vec<ByYear<f64>> { row.into_iter().map(ByYear::of).collect() }
fn list(row: &[f64]) -> Vec<(GoodId, ByYear<f64>)> { row.iter().enumerate().filter(|g| *g.1 > 0.0).map(|(g, n)| (GoodId::new(g), ByYear::of(*n))).collect() }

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
        let pits: Vec<Vec<Pit>> = facts.goods.ids().map(|g| if new_land { Vec::new() } else { pits_of(look, g, &y.shows, &y.old, &y.dug_at) }).collect();
        let mut felled = vec![0.0; facts.goods.len()];
        for (good, hours) in asks.land.iter().flat_map(|l| &l.felled) { felled[good.index()] = *hours; }
        let mut falls_off = vec![false; facts.goods.len()];
        for r in facts.recipes.rows().iter().filter(|r| !r.forbidden) { for (g, _) in r.makes.iter().skip(1) { falls_off[g.index()] = true; } }
        let mut off_the_land = vec![false; facts.goods.len()];
        for (g, _) in facts.crops.rows().iter().flat_map(|c| &c.gives).chain(facts.herds.rows().iter().flat_map(|h| h.gives.iter().chain(&h.killed))) { (falls_off[g.index()], off_the_land[g.index()]) = (false, true); }
        for (g, falls) in falls_off.iter_mut().enumerate() { *falls &= felled[g] <= 0.0 && Vec::is_empty(&pits[g]) && ways.iter().all(|t| !t[g].iter().any(stands)); }
        let here = ways_of_the_country(look, &mut ways, &falls_off, new_land, stands);
        let kept = (0..towns).into_par_iter().map(|t| facts.builds.ids().map(|b| wears(look, TownId::new(t), b)).collect()).collect();
        let at: Vec<Spot> = opening.towns.iter().map(|t| t.at).collect();
        Plan {
            look,
            asks,
            sent: loads::sent(look, asks, &at),
            cart: loads::tonne_km(look, asks),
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

    fn price(&self, t: usize, g: GoodId) -> f64 { good_line(self.look, TownId::new(t), g).price.map_or(0.0, Price::to_f64) }

    fn towns(&self) -> usize { self.people.len() }

    /// The part of all that is wanted, by its price, that was wanted otherwise a round ago.
    fn moved(&self, was: &[Vec<f64>]) -> f64 {
        let (mut off, mut all) = (0.0, 0.0);
        for (t, (now, was)) in self.y.need.iter().zip(was).enumerate() {
            for (g, (now, was)) in now.iter().zip(was).enumerate().filter(|x| *x.1.0 + *x.1.1 > 0.0) {
                let price = self.price(t, GoodId::new(g));
                (off, all) = (off + (now - was).abs() * price, all + now * price);
            }
        }
        if all > 0.0 { off / all } else { 1.0 }
    }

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
        let kept: f64 = self.asks.upkeep.iter().enumerate().map(|(t, k)| k.goods.iter().map(|(g, n)| n.0 * self.price(t, *g)).sum::<f64>() + k.hours.iter().map(|(k, h)| h.0 * self.wages[k.index()]).sum::<f64>()).sum();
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
        let rents: f64 = self.asks.land.iter().map(|l| l.rent.0).sum();
        self.y.pays_rent = if rents > 0.0 { (left / rents).min(1.0) } else { 1.0 };
        let owned: f64 = self.asks.land.iter().map(|l| l.owned.0).sum::<f64>() * self.y.pays_rent;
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
                let half = |was: f64, now: f64| { let next = was + (now - was) * 0.7; if next < CRUMB { 0.0 } else { next } };
                self.y.need[t][g] = half(self.y.need[t][g], need[t][g]);
                self.y.beside[t][g] = half(self.y.beside[t][g], beside[t][g]);
            }
            self.y.halls[t].fill(0.0);
            for s in &self.asks.sold[t] { let g = s.good.index(); self.y.halls[t][g] = (self.y.halls[t][g] + s.much.0).min(self.y.need[t][g]); }
        }
    }

    /// What comes off the land of a town, what falls off beside other things made there, and what its hall sells.
    fn comes(&self, t: usize, g: usize) -> f64 { of(&self.asks.land[t].gives, GoodId::new(g)).0 + self.y.beside[t][g] + self.y.halls[t][g] }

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
            if self.y.not_worth_making[g] { return (out, digs); }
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
        if self.y.not_worth_making[g] { return (out, digs); }
        // Who uses much of it makes much of it, and more where hands are to be had. Where it costs more than having it brought from another town less is made, as of two ways of making it,
        // and where it costs far more it is bought. What goes sour within the week is made where it is eaten.
        let near = quick(&self.look.facts.goods[good]);
        let still = all - digs.iter().sum::<f64>();
        let mut weights: Vec<f64> = (0..towns)
            .map(|t| if !self.ways[t][g].is_empty() { if near { lacks[t].max(0.0) } else { self.y.need[t][g] * self.y.drawn[t] } } else { 0.0 })
            .collect();
        if !near && self.travels(g) {
            let costs: Vec<f64> = (0..towns).map(|t| if weights[t] > 0.0 { self.costs_in(t, g, still * weights[t] / weights.iter().sum::<f64>()) } else { f64::INFINITY }).collect();
            let (sharply, hardly) = (self.look.given(&works::plan::SHARPLY), self.look.given(&works::plan::HARDLY));
            let a_km = self.cart * self.look.given(&works::plan::WINDS) * self.look.facts.goods[good].weight_t / 1000.0;
            for t in (0..towns).filter(|t| costs[*t].is_finite()) {
                let brought = (0..towns).map(|s| costs[s] + a_km * self.at[s].far(self.at[t])).fold(f64::INFINITY, f64::min);
                let part = maths::pow(brought / costs[t], sharply);
                weights[t] *= if part < hardly { 0.0 } else { part };
            }
        }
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
            for (t, h) in self.asks.land[t].takes.hours.iter().chain(&self.asks.upkeep[t].hours) { row[0][t.index()] += h.0; }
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

    /// The plan as everybody reads it.
    fn write(&self) -> Vec<TownYear> {
        let facts = self.look.facts;
        let hours = self.hours();
        let flows = self.flows();
        let hauls = self.hauls();
        let comes = self.comes_true();
        let brought: Vec<(GoodId, f64)> = self.made_here().into_iter().enumerate().filter(|(g, part)| *part < 1.0 && self.brings(*g)).map(|(g, part)| (GoodId::new(g), 1.0 - part)).collect();
        // What nobody has nobody has in his house either.
        let there = |g: GoodId| comes[g.index()];
        (0..self.towns())
            .map(|t| {
                let id = TownId::new(t);
                let folk: Vec<FolkYear> = self.y.folk[t]
                    .iter()
                    .filter(|w| w.share > 0.0)
                    .flat_map(|w| if self.field.is_some() && w.trade == self.field { self.farmers_and_hands(t, w) } else { vec![w.clone()] })
                    .map(|w| {
                        let (basket, keeps) = lives_on(self.look, self.asks, id, &w);
                        let uses = basket.uses.into_iter().map(|(g, n)| (g, n * there(g))).filter(|x| x.1.is_some()).collect();
                        let stands = basket.stands.into_iter().map(|(g, n)| (g, n * there(g))).filter(|x| x.1 > 0.0).collect();
                        FolkYear { rooms: basket.rooms, servants: ByYear::of(keeps.map_or(0.0, |k| k.1)), lives: w.lives, trade: w.trade, share: w.share, school: w.school, hours: w.spent, income: w.income.map(ByYear::of), uses, stands, joined: basket.joined }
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
                        work.push(WorkYear { recipe: way.recipe, place, runs: ByYear::of(runs), takes: way.takes.clone(), hours: way.hours.clone() });
                    }
                }
                let mut makes = self.y.make[t].clone();
                for (g, digs) in self.y.digs.iter().enumerate() {
                    for (pit, much) in self.pits[g].iter().zip(digs).filter(|p| *p.1 > 0.0 && p.0.at.town == t) {
                        let r = &facts.recipes[pit.recipe];
                        let runs = much / r.makes[0].1;
                        makes[g] += much;
                        let size = runs / r.runs_a_year.max(1e-9) * self.look.given(&FIRST_FULL);
                        work.push(WorkYear { recipe: pit.recipe, place: WorkPlace::Pit { build: pit.build, size, bed: pit.at.bed, at: pit.at.at }, runs: ByYear::of(runs), takes: pit.takes.clone(), hours: pit.hours.clone() });
                    }
                }
                for (g, much) in makes.iter_mut().enumerate() { *much += self.comes(t, g); }
                let [wanted, at_home] = hours[t].clone();
                let mut had = vec![0.0; facts.trades.len()];
                for w in &self.y.folk[t] {
                    if let Some(k) = w.trade { had[k.index()] += w.share * w.offers.own * self.people[t]; }
                }
                let (mut larder, mut kept) = (self.asks.folk.larder(self.look, id), Vec::new());
                for f in &folk { for (g, [trip, against]) in self.asks.folk.laid_in(self.look, id, &f.uses) { put(&mut larder, g, (trip + against) * f.share); put(&mut kept, g, against * f.share); } }
                TownYear {
                    custom: self.look.board.living.get(id).map_or_else(Default::default, |l| l.year),
                    new_land: self.new_land,
                    brought: brought.clone(),
                    folk,
                    work,
                    wanted: a_year(wanted),
                    had: a_year(had),
                    at_home: a_year(at_home),
                    land: self.look.facts.goods.ids().map(|g| (g, (self.y.need[t][g.index()] - self.y.make[t][g.index()] - self.y.beside[t][g.index()] - self.y.halls[t][g.index()]).max(0.0))).filter(|g| g.1 > 0.0 && self.pits[g.0.index()].is_empty() && self.felled[g.0.index()] <= 0.0).map(|(g, n)| (g, ByYear::of(n))).collect(),
                    uses: list(&self.y.need[t]),
                    makes: list(&makes),
                    larder,
                    kept,
                    lies: self.asks.land[t].lies,
                    rent: self.asks.land[t].rent * self.y.pays_rent,
                    pays_rent: self.y.pays_rent,
                    mended: self.asks.mended[t].clone(),
                    comes: flows.iter().filter(|f| f.2 == t).map(|f| (f.0, TownId::new(f.1), ByYear::of(f.3))).collect(),
                    hauls: ByYear::of(hauls[t]),
                }
            })
            .collect()
    }
}
