//! A founder's sum. One and the same is made by whoever founds a works, by a works that
//! thinks of growing, by one that thinks of a better way or of making for itself what it
//! buys, and by whoever looks at an old works for sale.
//!
//! What a measure will fetch once everything that is rising stands, less what a run costs;
//! times as many measures as there is room for; against the whole bill, the ground, the
//! first stock and the founder's own patience.
//!
//! # What goes into it at the price of today, and otherwise
//!
//! Iron wants coal and ore. Where a little of either is sold, dear because so little of it is dug, a founder who
//! takes that price as given never builds a furnace, and nobody digs more because there is no furnace. So he weighs three things:
//!
//! 1. **He makes it himself.** Of the one or two things that cost him most he asks what they would cost him from a pit or a shop
//!    of his own, just as large as he needs it ([`otherwise`]). Where it does not pay to buy them, and he has the coin for both, he begins
//!    both. Where it does he begins with the one, and thinks of the other when that stands.
//! 2. **He counts on others.** Now and then somebody sees far ([`SEES_FAR`]): it is dear only because so little of it
//!    is made, and whoever sees a furnace rise will dig. He builds the furnace alone. Whether anybody digs he learns later.
//! 3. **He is simply wrong** ([`Eye::hopes`]), and opens a pit that ought not to pay. It loses his coin, and the next one finds coal
//!    cheap.

use crate::Works;
use crate::demand::*;
use crate::found::joins;
use crate::given::*;
use crate::memory::*;
use crate::overview::lodes_of;
use crate::sums::*;
use crate::water::river;
use crate::{machine, mine, taking};
use base::*;
use board::{CostParts, Look, Power};
use judging::Temper;
use cost::Hope;
use facts::BuildKind;
use land::{Plot, PlotWant, Waterside};
use market::Habit;
use serde::{Deserialize, Serialize};

/// Somebody who thinks of building something, and what they have.
#[derive(Clone)]
pub struct Eye<'a> {
    pub all: &'a Works,
    pub look: &'a Look<'a>,
    pub mind: Habit,
    /// Coin they could put up, in pounds. Where others are asked for it this is the
    /// most that would come in, and how much of it does depends on what the plan earns, and on what
    /// those ask for a year (`asks`).
    pub coin: f64,
    pub asks: Option<f64>,
    pub luck: Chance,
    /// The works that asks, which is not its own rival.
    pub but: Option<WorksId>,
    /// Ideas that are known where they are and that they have not given a thought (`taking`).
    pub unheard: Vec<IdeaId>,
    /// What they hope of one kind of thing and another: by their temper, and by what came of the works of whom they hear ([`hoped`]). Of what is not
    /// here they believe the sums.
    pub hoped: Vec<(Key, f64)>,
    /// How many of the things that go into it they think of making for themselves where they are to be bought.
    pub itself: usize,
    /// They reckon with what things would cost if somebody made them in earnest.
    pub far: bool,
    /// They think of a small shop of their own, for which one hires rooms ([`crate::premises`]).
    pub alone: bool,
}

impl Eye<'_> {
    /// Coin there would be for a plan that earns so much a year on what is laid out.
    pub(crate) fn could_pay(&self, back: f64) -> f64 { self.asks.map_or(self.coin, |asks| self.coin * joins(asks, back)) }
    /// The part of what a plan needs with which it is begun: all of one's own, and of what
    /// others are asked for the part with which a list is full enough.
    fn begins_with(&self) -> f64 { if self.asks.is_some() { self.look.given(&PROMISED) } else { 1.0 } }
    /// How well those will do it whom he can hire. They come from the trade as the town knows it and have never stood in this works, so on its first day they do less than others in an hour (`hear`, where a plant opens), and
    /// he has to pay them from then on. As long as every founder reckoned with the hands of an old works, a new one laid out four tenths more in wages than its sum had said. Whoever does the same thing already has hands who know it.
    pub fn hands_know(&self, town: TownId, recipe: RecipeId) -> Option<f64> {
        let own = self.but.map_or(0.0, |w| { let w = &self.all.works[w]; w.lines.iter().filter(|l| l.recipe == recipe).map(|l| w.skill_of(l)).fold(0.0, f64::max) });
        Some(own.max(town_skill(self.look, town, recipe) * self.look.given(&NEW_HANDS)))
    }
    /// What they think that a thing of this kind will fetch, beside what the sums say.
    pub fn hopes(&self, good: GoodId) -> f64 {
        let kind = key_of(&self.look.facts.goods[good].family);
        self.hoped.iter().find(|h| h.0 == kind).map_or(1.0, |h| h.1)
    }
}

/// What somebody hopes of each kind of thing there is, asked once for all that he thinks of on a day. `firm`, if he has one, remembers what became of
/// its own works.
pub fn hoped(all: &Works, look: &Look, temper: &Temper, town: TownId, lives: board::LivesOn, firm: Option<FirmId>) -> Vec<(Key, f64)> {
    let mut kinds: Vec<Key> = Vec::new();
    for g in look.facts.goods.iter().map(|g| key_of(&g.1.family)) { if !kinds.contains(&g) { kinds.push(g); } }
    kinds.into_iter().map(|kind| (kind, all.hopes_of(look, temper, town, lives, firm, kind))).collect()
}

/// A place they think of.
#[derive(Clone, Debug)]
pub struct Place {
    pub town: TownId,
    /// The towns within reach of it, itself first.
    pub towns: Vec<TownId>,
    pub at: Spot,
    pub lode: Option<Working>,
    /// Pounds to bring a tonne from there to the market.
    pub cart: f64,
    pub river_kw: f64,
}

impl Place {
    pub fn town(look: &Look, town: TownId) -> Option<Place> {
        let line = look.board.towns.get(town).filter(|t| t.gone.is_none())?;
        let river_kw = river(look, line.middle, hands_come_from(look, town)).map_or(0.0, |r| r.1 as f64);
        Some(Place { town, towns: reach(look, town), at: line.middle, lode: None, cart: 0.0, river_kw })
    }
    /// Among the houses of a village, a cart's way from its town.
    pub fn village(look: &Look, village: VillageId) -> Option<Place> {
        let v = look.board.villages.get(village).filter(|v| v.stands())?;
        let river_kw = river(look, v.at, look.given(&PLOT_WITHIN)).map_or(0.0, |r| r.1 as f64);
        Some(Place { at: v.at, cart: crate::road::tonne(look, v.at, v.town?, facts::Travels::Loose), river_kw, ..Place::town(look, v.town?)? })
    }
    pub fn over(all: &Works, look: &Look, town: TownId, bed: BedId, at: Spot) -> Option<Place> {
        let lode = mine::next_ore(look, bed, at, all.dug.near(look, bed, at))?;
        Some(Place { at, lode: Some(lode), cart: crate::road::tonne(look, at, town, facts::Travels::Loose), river_kw: 0.0, ..Place::town(look, town)? })
    }
}

/// Metres from a town to which hands go to work: a walk, or further where they have wheels.
pub fn hands_come_from(look: &Look, town: TownId) -> f64 {
    look.given(&PLOT_WITHIN) * look.board.towns.get(town).map_or(1.0, |t| t.reach.max(1.0) as f64)
}

/// A step before the main one, or beside it, begun with it because nobody sells what it makes.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Before {
    pub good: GoodId,
    pub recipe: RecipeId,
    pub build: BuildId,
    pub size: f64,
    pub bill: f64,
    pub hands: f64,
    /// What it digs, if it is a mine: that is a works of its own, of the same firm.
    pub lode: Option<Working>,
    /// Pounds that such a mine needs for its first weeks. They are part of the first stock of the works
    /// it is dug for, which would have bought the ore with them.
    pub stock: f64,
    /// Where it stands. A mine may be in another town than what is made of its ore: it sells there,
    /// and merchants bring the ore over.
    pub town: TownId,
    pub at: Spot,
    /// Made for whoever buys the main product, and not for its making.
    pub along: bool,
}

impl Before {
    /// Months until it stands, with the shaft if it is a mine.
    fn months(&self, look: &Look, patience: f64) -> Option<f64> {
        let shaft = cost::shaft(look, self.town, self.build, self.size, self.lode.map_or(0.0, |l| l.depth_m as f64))?;
        Some(cost::build_by(look, self.town, self.build, self.size, patience)?.months + shaft.months)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Prospect {
    pub town: TownId,
    pub at: Spot,
    pub good: GoodId,
    pub recipe: RecipeId,
    pub build: BuildId,
    pub size: f64,
    pub lode: Option<Working>,
    /// An old works that is bought instead of building one.
    pub buys: Option<WorksId>,
    /// Only its walls are, and something else is put into them ([`crate::refit`]).
    pub refits: bool,
    pub before: Vec<Before>,
    /// For the sake of what most people would have it, and how many homes that is: lamps for
    /// current, a telephone for the line. And what is to be made along with it, because nobody
    /// would have the one without the other.
    pub sake: Option<(GoodId, f64)>,
    pub with: Option<GoodId>,
    pub plot: Option<Plot>,
    pub power: Power,
    /// What it would turn its wheels with, and how many of them.
    turns: Vec<(GoodId, f64)>,
    /// Measures a year, and hands.
    pub makes: f64,
    pub hands: f64,
    pub price_now: f64,
    pub price_left: f64,
    /// Pounds a run costs for a measure, carting counted, and all of it with the plant.
    pub each: f64,
    pub parts: CostParts,
    pub cartage: f64,
    /// The plant, its ground, the first stock.
    pub bill: f64,
    pub ground: f64,
    /// Rooms that it hires in place of walls of its own, whose rent comes off what it earns.
    pub rooms: f64,
    pub stock: f64,
    /// Of the stock, coin to live on until those have come round who have never had such a thing;
    /// and months until then, on the mean.
    pub lean: f64,
    pub waits: f64,
    pub upkeep: f64,
    pub months: f64,
    /// Pounds a year; what that is worth to this founder beyond the outlay; the yearly
    /// return on it.
    pub earns: f64,
    pub years: f64,
    pub worth: f64,
    pub back: f64,
    pub patience: f64,
    /// How many times its bill people expect such a thing to come to, by the last ones they saw.
    pub wary: f64,
    /// New machines that are known here and that it goes without, because the founder does not
    /// think of them.
    pub without: Vec<IdeaId>,
    /// What he hopes it will fetch beside what the sums say, and pounds of its worth that are nothing but such hope.
    pub hopes: f64,
    pub only_hope: f64,
    /// Something that he counts on others to make in earnest, for it or of it.
    pub counts_on: Option<GoodId>,
    /// Things that are sold here and that he makes for himself all the same.
    pub makes_itself: u8,
    /// Whoever had the thought, once somebody has decided on it.
    pub by: Party,
}

impl Prospect {
    /// How far it goes beyond the prices of today.
    pub fn daring(&self) -> Daring { Daring { hopes: self.hopes, plain: self.worth - self.only_hope, counts_on: self.counts_on, makes_itself: self.makes_itself } }
    /// The works that comes of it, and whose thought it was.
    pub(crate) fn origin(&self, on: Day) -> Origin {
        let left = self.lines().last().copied().unwrap_or(0.0);
        Origin { on, by: self.by, outlay: self.outlay(), costs: self.price_left - left, daring: self.daring(), ruined: None, thanked: false }
    }
    pub fn outlay(&self) -> f64 { self.bill + self.ground + self.stock }
    /// Is it a shop that somebody has for himself, and sits in?
    pub fn is_small(&self, look: &Look) -> bool { self.buys.is_none() && self.hands < look.given(&SEEN_FROM) }
    /// Why it is thought of, for whoever is asked to join and for the news. For something that is
    /// already sold there, the words given: what it would fetch and what it would cost.
    pub fn why(&self, plain: &'static str) -> Said {
        let said = |word: &'static str| {
            let said = Said::new(word).with(Arg::Good(self.good)).with(Arg::Town(self.town));
            said.with(Arg::Price(Price::from_f64(self.price_left))).with(Arg::Price(Price::from_f64(self.each)))
        };
        match self.sake {
            None if self.counts_on.is_some() => said("works.why.far").with(Arg::Good(self.counts_on.unwrap_or(self.good))),
            None if self.daring().against_the_sums() => said("works.why.against"),
            None => said(plain),
            Some((thing, homes)) if thing == self.good && homes >= 1.0 => said("works.why.wished").with(Arg::Number(homes, Unit::Count)),
            Some((thing, homes)) if homes >= 1.0 => said("works.why.whole").with(Arg::Number(homes, Unit::Count)).with(Arg::Good(thing)),
            Some((thing, _)) => said("works.why.whole_works").with(Arg::Good(thing)),
        }
    }
    /// What the founder has to put up: a share of what stands, and the first stock whole.
    /// Where the last mines or mills came to more than their bills, whoever joins wants that to be in
    /// hand as well, since no lender gives it.
    pub fn own(&self, look: &Look) -> f64 { (self.bill + self.ground) * (1.0 - look.given(&LENT)) + self.bill * (self.wary - 1.0) + self.stock }

    /// What of its worth is nothing but hope, for a plan whose plant stands already in part.
    pub(crate) fn sees_its_hopes(&mut self, buyers: &Buyers) {
        self.hopes = buyers.hopes();
        self.beside_the_sums(&buyers.clone().hoped(1.0 / self.hopes));
    }

    /// The same for any plan that is through, beside those who really buy such a thing today: what the same measures would fetch from
    /// them, for as long as anybody reckons. For less than a run costs nobody would make it.
    pub(crate) fn beside_the_sums(&mut self, today: &Buyers) {
        let sober = today.left(ByYear::of(self.makes).a_month()).max(self.each.min(self.price_left));
        self.only_hope = (self.price_left - sober) * self.makes * maths::annuity(self.patience.max(0.01), self.years) * maths::discount(self.patience.max(0.0), self.months / 12.0);
    }

    pub(crate) fn weigh_again(&mut self) {
        let hope = Hope { a_year: ByYear::of(self.earns), grows: 0.0, years: self.years, wait: self.months / 12.0, scrap: 0.0, patience: self.patience };
        let outlay = self.outlay() + self.bill * (self.wary - 1.0);
        self.worth = hope.worth() - outlay;
        self.back = hope.earns_on(outlay.max(1e-9));
    }

    /// The sum as it stands on the card.
    pub fn lines(&self) -> Vec<f64> {
        let p = &self.parts;
        let paid = [p.goods, p.fuel, p.wages, p.ground, p.wear, p.waiting].map(|x| x as f64);
        let carriage = p.carriage as f64 + self.cartage;
        let left = self.price_left - paid.iter().sum::<f64>() - carriage;
        std::iter::once(self.price_left).chain(paid.iter().map(|x| -x)).chain([-carriage, left]).collect()
    }
}

/// Why nothing comes of a thought.
#[derive(Clone, Debug, PartialEq)]
pub enum Not {
    /// Something for a run, or for the plant, cannot be had at any price.
    Lacks,
    /// The river is too weak for the smallest plant.
    River,
    /// It costs more than anybody would give.
    Dear,
    /// Too few would buy it at a price that carries a plant.
    Few,
    /// It pays, and nobody here has so much coin: so many pounds would be needed, and so many are
    /// there.
    Coin(f64, f64),
    /// What has to be made for it, or along with it, cannot be made here.
    Step,
    /// Nobody makes the machines for such a plant, or knows how.
    Makers,
    /// Those of the trade let nobody else in.
    Closed,
    /// So few hands would work there that somebody has to sit among them whose own it is, and a firm cannot, nor a family that lives in another town.
    Small,
}

impl Not {
    /// How far a thought was from a works: whoever lacks the coin alone had everything else.
    pub fn falls_short(&self) -> u8 {
        match self {
            Not::Coin(..) => 1,
            Not::Closed | Not::Small => 1,
            Not::Few => 2,
            Not::Makers => 3,
            Not::Step => 4,
            Not::Dear => 5,
            Not::River => 6,
            Not::Lacks => 7,
        }
    }
}

/// Weighs one way of making one good in one place, at a few sizes, and gives the best that
/// this founder can pay for. None when none of them pays.
pub fn weigh(eye: &Eye, place: &Place, buyers: &Buyers, recipe: RecipeId, build: BuildId) -> Option<Prospect> { weighed(eye, place, buyers, recipe, build).ok() }

/// The same, with the reason where nothing comes of it.
pub fn weighed(eye: &Eye, place: &Place, buyers: &Buyers, recipe: RecipeId, build: BuildId) -> Result<Prospect, Not> {
    let look = eye.look;
    let r = &look.facts.recipes[recipe];
    let b = &look.facts.builds[build];
    // A dam makes its own fall: how much power there is depends on the valley that is found for it.
    let dammed;
    let place = if crate::water::is_dam(look, recipe, build) && place.lode.is_none() {
        let a_mwh = buyers.best() - run_of(look, place.town, recipe, 1.0, r.runs_a_year, None, None, eye.mind.patience, f64::INFINITY, true).ok_or(Not::Lacks)?.each;
        dammed = Place { river_kw: crate::water::valley(look, place.town, place.at, a_mwh, f64::INFINITY).ok_or(Not::River)?.kw, ..place.clone() };
        &dammed
    } else {
        place
    };
    let out = r.makes[0].1;
    let sky = cost::by_sky(look, place.at, recipe);
    if sky <= 0.0 { return Err(Not::Lacks); }
    let one = r.runs_a_year * out * sky;
    let use_ = look.given(&USE);
    let cartage = place.cart * load_each(look, place.town, place.at, recipe);
    let (lo, mut hi) = (b.sizes[0].max(1e-6), b.sizes[1].max(b.sizes[0]).max(1e-6));
    if b.kind == BuildKind::Water && look.facts.goods[r.main()].is_current() {
        // No more current than the river has fall for.
        let kw_of_one = one * 1000.0 / (rate::YEAR * 24.0);
        hi = hi.min(place.river_kw / kw_of_one.max(1e-9));
        if hi < lo { return Err(Not::River); }
    }
    let now = buyers.best();
    if now <= 0.0 { return Err(Not::Few); }
    let usual = 1.0f64.clamp(lo, hi);
    let bought = run_but(look, &eye.unheard, place.town, recipe, usual, r.runs_a_year * sky * usual * use_, eye.hands_know(place.town, recipe), None, eye.mind.patience, place.river_kw, false, &[], &[]).ok_or(Not::Lacks)?;
    let saved = |made: &[Making]| made.iter().map(|m| (m.had - m.full) * m.each).sum::<f64>();

    // Everything bought first. Where that pays he begins so, and thinks of steps of his own when the works stands (`year::plans`): two
    // plants half built bring nothing, and most that is begun is never finished. Where it does not pay he thinks of making the
    // dearest thing for himself, and then the next one as well. Whoever counts on others counts on all of them.
    let mut why = if bought.each + cartage >= now { Not::Dear } else { Not::Few };
    let mut otherwise: Vec<Making> = Vec::new();
    for many in 0..=if eye.far { 0 } else { eye.itself } {
        if many == 1 || eye.far { otherwise = self::otherwise(eye, place, recipe, &bought, usual * one * use_); }
        if !eye.far && otherwise.len() < many { break; }
        let made = if eye.far { &otherwise[..] } else { &otherwise[..many] };
        let rough = bought.each + cartage - saved(made);
        if rough >= now { continue; }
        let room = buyers.room((rough + now) / 2.0).max(buyers.room(rough) * 0.7).a_year();
        if !room.is_some() { continue; }
        let fit = room.0 / (one * use_);
        let mut best: Option<Prospect> = None;
        let mut tried: Vec<f64> = Vec::with_capacity(6);
        let mut by_purse: Option<f64> = None;
        for step in 0..6 {
            // What the market could fill, some way below it, the least there is, and what the
            // purse can pay. That last is tried twice: half a plant costs more than half of a whole
            // one, so the first guess from a large one is often still too large.
            let size = match step {
                0 => fit,
                1 => fit * 0.6,
                2 => fit * 0.35,
                3 => lo,
                _ => match by_purse.take() { Some(size) => size, None => continue },
            }
            .clamp(lo, hi);
            if step < 4 && tried.iter().any(|t| (t - size).abs() < size * 0.1) { continue; }
            tried.push(size);
            let Some(p) = at_size(eye, place, buyers, recipe, build, size, cartage, made) else { continue };
            let (own, coin) = (p.own(look), eye.could_pay(p.back));
            if own > coin {
                let could = size * coin / own.max(1e-9) * 0.95;
                // The guess from the size nearest to it is the best, and that is the latest.
                if could >= lo { by_purse = Some(could); }
                if p.worth > 0.0 { why = Not::Coin(own, coin); }
                continue;
            }
            if p.worth > 0.0 && best.as_ref().is_none_or(|b| p.worth > b.worth) { best = Some(p); }
        }
        match best.map(|p| whole_plan(eye, place, buyers, p, made, cartage)) {
            Some(Ok(plan)) => return Ok(plan),
            Some(Err(not)) => why = not,
            None => {}
        }
        // What would pay and wants more coin than there is wants still more with another plant beside it.
        if matches!(why, Not::Coin(..)) { break; }
    }
    Err(why)
}

/// The rest of the sum for a size that pays: what nobody sells and has to be made along with it, who has to build the
/// machines first, how long buyers take to come round, and what of it all is nothing but hope.
fn whole_plan(eye: &Eye, place: &Place, buyers: &Buyers, mut p: Prospect, made: &[Making], cartage: f64) -> Result<Prospect, Not> {
    let look = eye.look;
    let (recipe, build) = (p.recipe, p.build);
    let r = &look.facts.recipes[recipe];
    let out = r.makes[0].1;
    p.hopes = buyers.hopes();
    if p.hopes != 1.0 || eye.far {
        // The same plant to somebody who believes the prices of today.
        let sober = at_size(eye, place, &buyers.clone().hoped(1.0 / p.hopes), recipe, build, p.size, cartage, if eye.far { &[] } else { made });
        p.only_hope = p.worth - sober.map_or(-p.outlay(), |s| s.worth);
    }
    (p.sake, p.with) = (buyers.for_the_sake, buyers.with.map(|w| w.0));
    steps_beside(eye, place, &mut p, buyers.with, made).ok_or(Not::Step)?;
    // Those who have never had such a thing come round to it one after another.
    p.months += makers_first(look, place, &p).ok_or(Not::Makers)? + buyers.waits;
    // His own ore comes first, and the plant is only begun when the mine stands. What is built beside it on the same ground is built meanwhile.
    let takes = |dug: bool| p.before.iter().filter(|b| b.lode.is_some() == dug).filter_map(|b| b.months(look, eye.mind.patience)).fold(0.0, f64::max);
    p.months = p.months.max(takes(false)) + takes(true);
    p.waits = buyers.waits;
    p.lean = lean_years(look, place, &p, buyers.waits / 12.0);
    p.stock += p.lean;
    p.weigh_again();
    if p.worth <= 0.0 { return Err(Not::Few); }
    if p.own(look) * eye.begins_with() > eye.could_pay(p.back) { return Err(Not::Coin(p.own(look), eye.could_pay(p.back))); }
    p.price_now = buyers.best_today();
    // For the card, the whole cost taken apart, the plant and the waiting in it.
    let whole = run_but(look, &eye.unheard, place.town, recipe, p.size, p.makes / out, eye.hands_know(place.town, recipe), None, eye.mind.patience, place.river_kw, false, &[], &[]).ok_or(Not::Lacks)?;
    p.parts = whole.parts;
    p.parts.goods += (dearer(look, place, &whole, p.makes / out, made) / out) as f32;
    for m in made {
        // Soap for the felts of a paper mill is wear, as it was when it was bought.
        let part = if r.takes.iter().any(|t| t.0 == m.good) {
            &mut p.parts.goods
        } else if whole.fuel == Some(m.good) || look.facts.goods[m.good].burns.is_some() || look.facts.goods[m.good].is_current() {
            &mut p.parts.fuel
        } else {
            &mut p.parts.wear
        };
        *part -= ((m.had - m.full) * m.each) as f32;
    }
    Ok(p)
}

/// Something that goes into what he means to make and that is sold here, seen by somebody who does not take its
/// price as given.
#[derive(Clone, Debug)]
pub(crate) struct Making {
    pub good: GoodId,
    /// How many measures go into one of the product, and what one costs that is bought.
    each: f64,
    had: f64,
    /// What one would cost otherwise, with the plant it is made in and the way from there.
    full: f64,
    /// How he would make it. None: he counts on somebody else.
    way: Option<Way>,
}

/// The things that go into a run and that are dear here only because so little of them is made. For whoever makes
/// things for himself those of the one or two that cost him most, each with the way of making it that comes cheapest to him when he makes as
/// much as he needs for `a_year` of the product. For whoever sees far all of them.
fn otherwise(eye: &Eye, place: &Place, recipe: RecipeId, run: &cost::RunCost, a_year: f64) -> Vec<Making> {
    let look = eye.look;
    if (eye.itself == 0 && !eye.far) || place.town.index() >= look.board.costs.rows() { return Vec::new(); }
    let out = look.facts.recipes[recipe].makes[0].1;
    let mut dear: Vec<(GoodId, f64, f64)> = run.takes.iter().filter_map(|(good, much)| Some((*good, much / out, cost::to_have(look, place.town, *good)?))).collect();
    dear.sort_by(|a, b| (b.1 * b.2).total_cmp(&(a.1 * a.2)).then(a.0.cmp(&b.0)));
    if !eye.far { dear.truncate(eye.itself); }
    let costs = look.board.costs.row(place.town);
    // Nobody goes to that trouble for a farthing, and what nobody sells here he has to make anyway ([`steps_beside`]).
    let cheaper = |good: GoodId, had: f64| costs[good.index()].earnest.map(Price::to_f64).filter(|e| *e < had * look.given(&CHEAPER_BOUGHT) && to_be_had(look, &place.towns, good));
    dear.into_iter()
        .filter_map(|(good, each, had)| {
            let earnest = cheaper(good, had)?;
            if eye.far {
                let made = look.facts.find.made_by[good].iter().any(|r| look.facts.recipes[*r].main() == good && plant_for(look, place.town, *r).is_some());
                return made.then_some(Making { good, each, had, full: earnest, way: None });
            }
            let (full, way) = ways_to(eye, place, good).into_iter().filter_map(|w| Some((w.plant(eye, place, good, each * a_year)?.0, w))).min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.recipe.cmp(&b.1.recipe)))?;
            // What he makes for himself he could sell as well, and so it costs him what others would still give for as much of it: coking coal of his own is no cheaper under his kiln than what the smelter pays for it. As long as it stood in the sum at
            // what it takes to dig, he put up a works above his mine where the mine alone would have paid.
            let full = full.max(within_reach(look, place, good, had).fetches(ByYear::of(each * a_year).a_month()));
            (full < had).then_some(Making { good, each, had, full, way: Some(way) })
        })
        .collect()
}

/// What a measure costs with the share of its price that whoever holds the ground above a pit has of all that is sold from it ([`crate::month`]).
fn with_the_landlords(look: &Look, lode: Option<&Working>, each: f64) -> f64 {
    lode.and_then(|l| look.land.beds.get(l.bed)).map_or(each, |bed| each / (1.0 - cost::royalty(look, bed.bed.ore)))
}

/// However much the rest of a run brings, its main product costs whoever makes it so much of the best that anybody pays: it has to be picked up and carried off.
const PICKED_UP: f64 = 0.01;

#[allow(clippy::too_many_arguments)]
pub(crate) fn at_size(eye: &Eye, place: &Place, buyers: &Buyers, recipe: RecipeId, build: BuildId, size: f64, cartage: f64, made: &[Making]) -> Option<Prospect> {
    let look = eye.look;
    let r = &look.facts.recipes[recipe];
    let b = &look.facts.builds[build];
    let out = r.makes[0].1;
    let could = r.runs_a_year * cost::by_sky(look, place.at, recipe) * out * size * look.given(&USE);
    let run = run_but(look, &eye.unheard, place.town, recipe, size, could / out, eye.hands_know(place.town, recipe), None, eye.mind.patience, place.river_kw, true, &[], &[])?;
    let mut each = run.each + cartage;
    // What he makes himself costs him a run in that plant and the way from there, and the plant stands in the bill. What
    // he counts on others for costs him what they will ask.
    let mut own: Vec<Before> = Vec::with_capacity(made.len());
    for m in made {
        let costs = match &m.way {
            Some(way) => {
                let (_, step) = way.plant(eye, place, m.good, m.each * could)?;
                let run = way.run(eye, place, m.good, step.size, m.each * could, true)?;
                own.push(Before { stock: if step.lode.is_some() { run.each * m.each * could / rate::WEEKS_IN_YEAR * look.given(&FIRST_STOCK) } else { 0.0 }, ..step });
                (run.each + way.way).max(within_reach(look, place, m.good, m.had).fetches(ByYear::of(m.each * could).a_month()))
            }
            None => m.full,
        };
        each -= (m.had - costs) * m.each;
    }
    each = (each + unsold(look, place, r, could) / out + dearer(look, place, &run, could / out, made) / out).max(buyers.best() * PICKED_UP);
    each = with_the_landlords(look, place.lode.as_ref(), each);
    // It makes as much as it can, or as much as still pays a run.
    let mut makes = could;
    let mut left = buyers.left(ByYear::of(makes).a_month());
    if left < each * 1.02 {
        makes = buyers.room(each * 1.02).a_year().0.clamp(0.0, could);
        left = each * 1.02;
    }
    if makes <= 0.0 { return None; }
    let mut bill = cost::build_by(look, place.town, build, size, eye.mind.patience)?;
    // The first ore lies so deep, and all the way down to it is paid for before it brings anything.
    let shaft = cost::shaft(look, place.town, build, size, place.lode.map_or(0.0, |l| l.depth_m as f64))?;
    (bill.coin, bill.months) = (bill.coin + shaft.coin, bill.months + shaft.months);
    let m2 = (b.floor_m2 + b.yard_m2) * size;
    // Bought once. In town that is what its rent is worth to somebody as patient.
    let rent = look.board.towns[place.town].ground[1].to_f64().0;
    let ground = if place.lode.is_some() { 0.0 } else { m2 * rent / eye.mind.patience.max(0.01) };
    let year = day_hours(look, place.town) * DAYS * rate::WEEKS_IN_YEAR;
    let hands = run.hands.iter().map(|h| h.1).sum::<f64>() * makes / out / year + own.iter().map(|b| b.hands).sum::<f64>();
    let near = place.lode.map_or(f64::INFINITY, |l| ore_near(look, &l));
    let years = look.given(&HORIZON).min(near / (makes * mine::tonnes(look, r.main())).max(1e-9));
    let hired = if eye.alone && hands < look.given(&SEEN_FROM) && place.lode.is_none() && own.is_empty() { crate::premises::to_hire(look, place.town, build, size) } else { None };
    let (rooms, rent_a_year) = hired.unwrap_or((0.0, 0.0));
    let walls = if rooms > 0.0 { crate::refit::shell_costs(look, place.town, build, size, eye.mind.patience) } else { 0.0 };
    let ground = if rooms > 0.0 { 0.0 } else { ground };
    let mut p = Prospect {
        town: place.town,
        at: place.at,
        good: r.main(),
        recipe,
        build,
        size,
        lode: place.lode.map(|l| Working { open: mine::from_above(look, build), ..l }),
        buys: None,
        refits: false,
        sake: None,
        with: None,
        plot: None,
        power: run.power.unwrap_or_default(),
        turns: run.engines.iter().map(|e| (e.good, machine::many(look, place.town, e.hours * makes / out))).collect(),
        makes,
        hands,
        price_now: 0.0,
        price_left: left,
        each,
        parts: run.parts,
        cartage,
        bill: (bill.coin - walls).max(bill.coin * 0.05) + own.iter().map(|b| b.bill).sum::<f64>(),
        ground,
        rooms,
        // With the machines that help its hands: they are bought when the walls stand.
        stock: each * makes / rate::WEEKS_IN_YEAR * look.given(&FIRST_STOCK) + machine::outlay(look, place.town, recipe, &run, makes / out, &eye.unheard),
        lean: 0.0,
        waits: 0.0,
        upkeep: bill.upkeep.0,
        months: bill.months,
        earns: (left - each) * makes - bill.upkeep.0 - rent_a_year,
        years,
        worth: 0.0,
        back: 0.0,
        patience: eye.mind.patience,
        wary: cost::comes_to(look, place.town, build, place.lode.map_or(0.0, |l| l.depth_m as f64), bill.coin),
        without: eye.unheard.clone(),
        hopes: 1.0,
        only_hope: 0.0,
        counts_on: made.iter().filter(|m| m.way.is_none()).max_by(|a, b| ((a.had - a.full) * a.each).total_cmp(&((b.had - b.full) * b.each)).then(b.good.cmp(&a.good))).map(|m| m.good),
        makes_itself: own.len() as u8,
        by: Party::Nobody,
        before: own,
    };
    p.weigh_again();
    Some(p)
}

/// Of what comes beside the main product of a run, the pounds for which nobody would buy it, if the plant ran so much a year. The run takes all of it off its bill at the price of today, and that is right as long as it is little: as much
/// again as is sold within reach now, and what is wanted there in vain. In a country of 1923 that burnt 7,000 tonnes of petrol somebody drew up a refinery for three million, whose twelve million tonnes of diesel, lamp oil and asphalt were to
/// pay for everything: a tonne of petrol came to forty pounds less than nothing, and the works had a bill of minus twenty million.
fn unsold(look: &Look, place: &Place, r: &facts::Recipe, a_year: f64) -> f64 {
    let runs = ByYear::of(a_year / r.makes[0].1.max(1e-12)).a_month();
    let beside = |(good, much): &(GoodId, f64)| {
        let price = cost::fetches(look, place.town, *good);
        let comes = runs * *much;
        if price <= 0.0 || !comes.is_some() { return 0.0; }
        much * (price - within_reach(look, place, *good, price).fetches(comes)).max(0.0)
    };
    r.makes[1..].iter().map(beside).sum()
}

/// A good as it is bought in all the towns within reach together, for whoever comes with some or wants some.
fn within_reach(look: &Look, place: &Place, good: GoodId, price: f64) -> cost::more::Market {
    let ware = look.facts.ware(facts::Ware::Good(good));
    let lines = place.towns.iter().filter(|t| t.index() < look.board.wares.rows()).map(|t| &look.board.wares[(*t, ware)]);
    // What one town sends to the next is sold in both, and used in one.
    let (sold, used) = lines.fold((ByMonth::NONE, ByMonth::NONE), |s, l| (s.0 + l.sold.to_f64(), s.1 + (l.sold - l.went).to_f64().at_least_none()));
    cost::more::Market::new(look, price, used, sold.min(used), Vec::new())
}

/// The pounds by which a run gets dearer because its owner comes for so much of what goes into it: the twin of what his own load does to the price of what he makes. Of the works that opened in the country of 1836 the middle one paid a quarter
/// more for a run than its founder had reckoned. What he makes for himself he does not buy, and nobody pays more for long than what it costs to make.
fn dearer(look: &Look, place: &Place, run: &cost::RunCost, runs: f64, made: &[Making]) -> f64 {
    /// A smaller part of a run than this is not worth the reckoning.
    const COUNTS: f64 = 0.03;
    if place.town.index() >= look.board.costs.rows() { return 0.0; }
    let whole = run.whole + run.beside;
    let one = |(good, much): &(GoodId, f64)| {
        if made.iter().any(|m| m.good == *good) { return 0.0; }
        let Some(price) = cost::to_have(look, place.town, *good).filter(|p| p * much > whole * COUNTS) else { return 0.0 };
        let costs = look.board.costs[(place.town, *good)].cost.map_or(f64::INFINITY, Price::to_f64);
        let then = price * within_reach(look, place, *good, price).dearer(ByYear::of(runs * much).a_month());
        much * (then.min(costs.max(price)) - price)
    };
    run.takes.iter().map(one).sum()
}


/// Tonnes of ore that one mine here could reach.
pub fn ore_near(look: &Look, lode: &Working) -> f64 {
    let Some(l) = look.land.beds.get(lode.bed) else { return 0.0 };
    let reach = look.given(&MINE_REACH);
    let near = (maths::PI * reach * reach / l.edge.area_m2().max(1.0)).min(1.0);
    l.left.iter().map(|a| a.to_f64()).sum::<f64>() * near
}

/// What nobody sells here and no merchant could fetch, or not as much of it as he wants, the founder has to make too, down
/// to the ground if need be (design page 10: the first small works does most steps itself,
/// since there is nobody to buy from). None when even that is not possible.
///
/// An ore may lie under another town. Then the founder opens the pit there, if everything that the
/// pit needs is to be had in that town, and pays for the way.
///
/// `with` is what nobody would have the product without: lamps for a station, the line for the
/// telephone. It is a step like the others, but goes out of the gate to whoever buys the rest.
///
/// Whatever he makes for himself by his own choice (`made`) stands in the plan already, and what that needs is
/// looked into like the rest.
fn steps_beside(eye: &Eye, place: &Place, p: &mut Prospect, with: Option<(GoodId, f64)>, made: &[Making]) -> Option<()> {
    let look = eye.look;
    let out = look.facts.recipes[p.recipe].makes[0].1;
    let mut open: Vec<Step> = vec![Step { town: place.town, recipe: p.recipe, size: p.size, runs: p.makes / out, deep: 0 }];
    let own = |b: &Before| made.iter().find(|m| m.good == b.good).map_or(0.0, |m| m.each * p.makes) / look.facts.recipes[b.recipe].makes[0].1;
    open.extend(p.before.iter().map(|b| Step { town: b.town, recipe: b.recipe, size: b.size, runs: own(b), deep: 1 }));
    let own = p.before.len();
    if let Some((good, each)) = with {
        open.push(own_step(eye, place, p, good, each * p.makes, 0)?);
        p.before[own..].iter_mut().for_each(|b| b.along = true);
    }
    while let Some(Step { town, recipe, size, runs, deep }) = open.pop() {
        let here = town == place.town;
        let run = run_but(look, &eye.unheard, town, recipe, size, runs, eye.hands_know(town, recipe), None, eye.mind.patience, if here { place.river_kw } else { 0.0 }, true, &[], &[])?;
        let near;
        let towns = if here { &place.towns } else { near = reach(look, town); &near };
        for (good, amount) in &run.takes {
            if *amount * runs * (ONE as f64) < 1.0 || !needed(look, recipe, *good) || is_feed(look, recipe, *good) || p.before.iter().any(|b| b.good == *good) { continue; }
            let sold = to_be_had(look, towns, *good);
            // Whoever wants more of it than all that is sold round about cannot count on having it at that price. He makes it too, if
            // there is a way for a works to make it. Or he counts on others, and then he does that here as well.
            let counts_on = || made.iter().any(|m| m.good == *good && m.way.is_none());
            if sold && (is_enough(look, towns, *good, ByYear::of(amount * runs)) || counts_on() || !here || ways_to(eye, place, *good).is_empty()) { continue; }
            // Kitchens make it, or could: it will come when somebody asks for it.
            if look.facts.find.made_by[*good].iter().any(|r| look.facts.recipes[*r].at_home && look.facts.recipes[*r].digs.is_none() && known(look, town, &look.facts.recipes[*r].knows)) { continue; }
            // Nobody thinks a chain through from its end, and nobody builds in a third place for the
            // sake of a pit in the second.
            if deep >= 3 || !here { return None; }
            open.push(own_step(eye, place, p, *good, amount * runs, deep + 1)?);
        }
    }
    if !p.before.is_empty() { p.weigh_again(); }
    Some(())
}

/// A plant of a plan whose own needs have still to be looked into.
struct Step { town: TownId, recipe: RecipeId, size: f64, runs: f64, deep: u8 }

/// Puts a plant for so much of a good in a year on the bill, and gives what it runs, to be looked
/// into in its turn.
fn own_step(eye: &Eye, place: &Place, p: &mut Prospect, good: GoodId, a_year: f64, deep: u8) -> Option<Step> {
    let look = eye.look;
    let step = step_for(eye, place, good, a_year)?;
    let had = cost::to_have(look, place.town, good)?;
    let runs = a_year / look.facts.recipes[step.recipe].makes[0].1;
    p.bill += step.bill;
    p.hands += step.hands;
    // Everything was reckoned at what the good costs with its plant. Here the plant is
    // paid for in the bill, so what it would have to bring back comes home.
    let here = step.town == place.town;
    let one = run_but(look, &eye.unheard, step.town, step.recipe, step.size, runs, eye.hands_know(step.town, step.recipe), None, eye.mind.patience, if here { place.river_kw } else { 0.0 }, true, &[], &[])?;
    let way = cost::carriage(look, step.town, place.town, good)?;
    // What is sold here, though not enough of it, may have been cheaper than he can make it.
    p.earns += (had - one.each - way) * a_year;
    let step = Before { stock: if step.lode.is_some() { one.each * a_year / rate::WEEKS_IN_YEAR * look.given(&FIRST_STOCK) } else { 0.0 }, ..step };
    let next = Step { town: step.town, recipe: step.recipe, size: step.size, runs, deep };
    p.before.push(step);
    Some(next)
}

/// What it takes to live through the first years of something that nobody has ever had. Whoever
/// minds the boards and the boilers is there from the first day for everybody who will come, and
/// on the mean of those years only half of them have. The founder puts that up himself, since no
/// lender gives anything on it; and a works that had not got it would close with its first
/// subscribers on the line.
fn lean_years(look: &Look, place: &Place, p: &Prospect, years: f64) -> f64 {
    if years <= 0.0 { return 0.0; }
    let plants = std::iter::once((place.town, p.build, p.size)).chain(p.before.iter().map(|b| (b.town, b.build, b.size)));
    plants.map(|(town, build, size)| crew_a_year(look, town, build, size)).sum::<f64>() * years
}

/// Pounds a year for whoever minds a plant, whatever it makes.
pub fn crew_a_year(look: &Look, town: TownId, build: BuildId, size: f64) -> f64 {
    look.facts.builds[build].crew.iter().map(|h| h.hours * facts::Grows::Skin.at(size) * cost::wage(look, town, h.trade)).sum()
}

/// Months that go by before the plant itself can be built, or can begin, because it wants something
/// that nobody sells: a loom, an engine, the servers of a data hall. Somebody has to see the order first, and to build a works
/// for it. None where nobody in reach knows how such a thing is made.
fn makers_first(look: &Look, place: &Place, p: &Prospect) -> Option<f64> {
    let facts = look.facts;
    let mut longest = 0.0f64;
    let out = facts.recipes[p.recipe].makes[0].1;
    let itself = (place.town, p.recipe, p.build, p.size, p.makes / out);
    let steps = p.before.iter().map(|b| (b.town, b.recipe, b.build, b.size, b.size * facts.recipes[b.recipe].runs_a_year * look.given(&USE)));
    for (town, recipe, build, size, runs) in std::iter::once(itself).chain(steps) {
        let bill = cost::build_by(look, town, build, size, p.patience)?;
        // With the machines that the work itself is done with, which are bought when the walls stand.
        let mut outfit: Vec<(GoodId, f64)> = machine::kept(look, recipe).map(|(good, wear, years)| (good, wear * years * runs)).collect();
        if (town, recipe, build) == (place.town, p.recipe, p.build) { outfit.extend(&p.turns); }
        for (good, much) in bill.goods.iter().chain(&outfit) {
            if to_be_had(look, &place.towns, *good) { continue; }
            if cost::to_have(look, town, *good)? * much < bill.coin * look.given(&WORTH_ASKING) { continue; }
            let ways: Vec<RecipeId> = facts.find.made_by[*good].iter().copied().filter(|r| facts.recipes[*r].main() == *good).collect();
            // Kitchens and yards make it as soon as somebody asks.
            if ways.iter().any(|r| facts.recipes[*r].at_home && known(look, place.town, &facts.recipes[*r].knows)) { continue; }
            let months = place.towns.iter().flat_map(|t| ways.iter().filter_map(move |r| plant_for(look, *t, *r))).map(|b| facts.builds[b].months).fold(f64::INFINITY, f64::min);
            if !months.is_finite() { return None; }
            longest = longest.max(months + look.given(&ORDER_SEEN));
        }
    }
    Some(longest)
}

/// One way of making a good for oneself, and where.
#[derive(Clone, Debug)]
pub(crate) struct Way {
    pub recipe: RecipeId,
    build: BuildId,
    lode: Option<Working>,
    town: TownId,
    at: Spot,
    /// Pounds to bring a measure over from there.
    way: f64,
}

impl Way {
    fn run(&self, eye: &Eye, place: &Place, good: GoodId, size: f64, a_year: f64, only_run: bool) -> Option<cost::RunCost> {
        let r = &eye.look.facts.recipes[self.recipe];
        debug_assert_eq!(r.main(), good);
        let river_kw = if self.town == place.town { place.river_kw } else { 0.0 };
        run_but(eye.look, &eye.unheard, self.town, self.recipe, size, a_year / r.makes[0].1, eye.hands_know(self.town, self.recipe), None, eye.mind.patience, river_kw, only_run, &[], &[])
    }
    /// A plant of this kind for so much of the good in a year, and what a measure of it comes to with the plant and the way.
    fn plant(&self, eye: &Eye, place: &Place, good: GoodId, a_year: f64) -> Option<(f64, Before)> {
        let look = eye.look;
        let (r, b) = (&look.facts.recipes[self.recipe], &look.facts.builds[self.build]);
        let size = (a_year / (r.makes[0].1 * r.runs_a_year * look.given(&USE))).clamp(b.sizes[0].max(1e-6), b.sizes[1].max(b.sizes[0]).max(1e-6));
        let run = self.run(eye, place, good, size, a_year, false)?;
        let bill = cost::build_by(look, self.town, self.build, size, eye.mind.patience)?;
        let shaft = cost::shaft(look, self.town, self.build, size, self.lode.map_or(0.0, |l| l.depth_m as f64))?;
        let hands = run.hands.iter().map(|h| h.1).sum::<f64>() * a_year / r.makes[0].1 / (day_hours(look, self.town) * DAYS * rate::WEEKS_IN_YEAR);
        Some((run.each + self.way, Before { good, recipe: self.recipe, build: self.build, size, bill: bill.coin + shaft.coin, hands, lode: self.lode, stock: 0.0, town: self.town, at: self.at, along: false }))
    }
}

/// The cheapest way to make so much of a good in a year for oneself: here, or out of the ground of
/// a town within reach.
fn step_for(eye: &Eye, place: &Place, good: GoodId, a_year: f64) -> Option<Before> {
    let all = ways_to(eye, place, good).into_iter().filter_map(|w| w.plant(eye, place, good, a_year));
    all.min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.recipe.cmp(&b.1.recipe))).map(|x| x.1)
}

/// The ways he thinks of.
fn ways_to(eye: &Eye, place: &Place, good: GoodId) -> Vec<Way> {
    let look = eye.look;
    let mut ways: Vec<(RecipeId, BuildId)> = look.facts.find.made_by[good]
        .iter()
        .filter(|r| look.facts.recipes[**r].digs.is_none() && look.facts.recipes[**r].main() == good)
        .filter_map(|r| plant_for(look, place.town, *r).map(|b| (*r, b)))
        .collect::<Vec<_>>();
    taking::in_mind(look, place.town, &mut ways, &eye.unheard);
    let mut ways: Vec<Way> = ways.into_iter().take(6).map(|(recipe, build)| Way { recipe, build, lode: None, town: place.town, at: place.at, way: 0.0 }).collect();
    // The ore under this town first, and then that to which the way is shortest. A bed that runs
    // under both is looked for here as well as there.
    let (own, others) = (lodes_of(eye.all, look, good, &place.towns[..1]), lodes_of(eye.all, look, good, &place.towns));
    let own_first = own.iter().take(3).chain(others.iter().filter(|l| l.1 != place.town));
    let mut lodes: Vec<(f64, BedId, TownId, Spot)> = own_first.filter_map(|(bed, town, at)| Some((cost::carriage(look, *town, place.town, good)?, *bed, *town, *at))).collect();
    lodes.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (way, bed, town, at) in lodes.into_iter().take(5) {
        if let Some(lode) = mine::next_ore(look, bed, at, eye.all.dug.near(look, bed, at)) {
            for (r, b) in mine::ways_to_dig(look, town, &lode) {
                ways.push(Way { recipe: r, build: b, lode: Some(Working { open: mine::from_above(look, b), ..lode }), town, at, way });
            }
        }
    }
    ways
}

/// An old works that stands cold and is for sale, taken up again.
pub fn weigh_old(eye: &Eye, place: &Place, buyers: &Buyers, id: WorksId) -> Option<Prospect> {
    let look = eye.look;
    let w = &eye.all.works[id];
    // Its debts come along, and are part of the price. Where they are more than is asked they are the price.
    let costs = w.asks()?.to_f64().max(crate::market_day::stands_on(look, id, w));
    let n = (0..w.lines.len()).filter(|n| w.lines[*n].main(look.facts) == w.good).min_by(|a, b| w.lines[*a].sum.each.total_cmp(&w.lines[*b].sum.each))?;
    let line = &w.lines[n];
    plant_for(look, w.town, line.recipe)?;
    // Nobody buys pits for ore that they do not reach. What it takes to get at that is for
    // whoever has the mine to find out (`year`).
    let r = &look.facts.recipes[line.recipe];
    if r.digs.is_some() && !w.lode.is_some_and(|l| facts::load::suits(r, l.depth_m as f64, l.grade as f64) && l.depth_m as f64 <= cost::winds_to(look, w.town, line.build)) { return None; }
    let out = line.out(look.facts);
    let could = line.full(look.facts) * out * look.given(&USE);
    let (sum, _) = reckon(line, w, look)?;
    let each = with_the_landlords(look, w.lode.as_ref(), sum.each);
    let mending: f64 = (0..line.worn.len())
        .filter(|part| line.worn[*part] > 0.6)
        .map(|part| crate::mend::bill_of(look, w.town, line, part, 1.0, eye.mind.patience).map(|b| b.coin))
        .sum::<Option<f64>>()?;
    let mut makes = could;
    let mut left = buyers.left(ByYear::of(makes).a_month());
    if left < each * look.given(&LIGHT_AGAIN) {
        makes = buyers.room(each * look.given(&LIGHT_AGAIN)).a_year().0.clamp(0.0, could);
        left = each * look.given(&LIGHT_AGAIN);
    }
    if makes < could * 0.2 { return None; }
    let bill = cost::build_by(look, w.town, line.build, line.size, eye.mind.patience)?;
    let year = day_hours(look, w.town) * DAYS * rate::WEEKS_IN_YEAR;
    let mut p = Prospect {
        town: w.town,
        at: w.at,
        good: w.good,
        recipe: line.recipe,
        build: line.build,
        size: line.size,
        lode: w.lode,
        buys: Some(id),
        refits: false,
        before: Vec::new(),
        sake: None,
        with: None,
        plot: None,
        power: sum.power,
        turns: Vec::new(),
        makes,
        hands: sum.hands.iter().map(|h| h.1).sum::<f64>() * makes / out / year,
        price_now: buyers.best_today(),
        price_left: left,
        each,
        parts: sum.parts,
        cartage: 0.0,
        // With the engine, the servers or the coach that it lacks.
        bill: costs + mending + machine::still_to_buy(look, w.town, line, &sum.helps)?,
        ground: 0.0,
        rooms: 0.0,
        stock: each * makes / rate::WEEKS_IN_YEAR * look.given(&FIRST_STOCK),
        lean: 0.0,
        waits: 0.0,
        upkeep: bill.upkeep.0,
        months: 1.0,
        earns: (left - each) * makes - bill.upkeep.0,
        years: look.given(&HORIZON),
        worth: 0.0,
        back: 0.0,
        patience: eye.mind.patience,
        wary: 1.0,
        without: eye.unheard.clone(),
        hopes: 1.0,
        only_hope: 0.0,
        counts_on: None,
        makes_itself: 0,
        by: Party::Nobody,
    };
    p.weigh_again();
    p.sees_its_hopes(buyers);
    // What is bought cannot be borrowed on before it runs: all of it has to be there.
    (p.worth > 0.0 && p.outlay() <= eye.could_pay(p.back) && place.town == w.town).then_some(p)
}

/// Goes out and looks for the ground: the plot on which walls, neighbours and the carting
/// of a lifetime come to least. False when there is none, or when it eats up the gain.
pub fn stake(eye: &Eye, p: &mut Prospect, near: Spot, mine_: Option<Party>) -> bool {
    let look = eye.look;
    let facts = look.facts;
    let b = &facts.builds[p.build];
    if p.buys.is_none() && crate::water::is_dam(look, p.recipe, p.build) {
        // For as much as he has thought of, and no less.
        let r = &facts.recipes[p.recipe];
        let kw = p.size * r.runs_a_year * r.makes[0].1 * 1000.0 / (rate::YEAR * 24.0);
        let Some(d) = crate::water::valley(look, p.town, near, p.price_left, kw).filter(|d| d.kw >= kw * 0.8) else { return false };
        let work = land::GroundWork { clears: look.land.clears(&d.lake.dam), level_m: d.lake.level_m, ..Default::default() };
        let Some(tract) = look.land.tract_at(d.lake.gate) else { return false };
        // A usual wall is in its bill; here is what this valley takes beyond that, and the land it drowns.
        p.ground = d.drowned + cost::ground(look, p.town, &d.lake.beyond_the_bill(look, p.size)).coin;
        p.at = d.lake.gate;
        p.plot = Some(Plot { edge: d.lake.dam, gate: d.lake.gate, tract, work, to_boats_m: None, to_river_m: Some(0.0) });
        p.weigh_again();
        return p.worth > 0.0 && p.own(look) * eye.begins_with() <= eye.could_pay(p.back) * 1.05;
    }
    let inside: Vec<&Before> = p.before.iter().filter(|x| x.lode.is_none()).collect();
    let floor: f64 = b.floor_m2 * p.size + inside.iter().map(|x| facts.builds[x.build].floor_m2 * x.size).sum::<f64>();
    let yard: f64 = b.yard_m2 * p.size + inside.iter().map(|x| facts.builds[x.build].yard_m2 * x.size).sum::<f64>();
    // Whoever counts on a river stands by one that has for his wheels what he reckoned with, and not by the next brook.
    let turns = (p.power == Power::Water).then(|| {
        let r = &facts.recipes[p.recipe];
        let takes = p.size * r.runs_a_year * r.power_kwh / cost::year_hours(look, p.town).0;
        river(look, near, hands_come_from(look, p.town)).map_or(0.0, |r| r.1).min(takes as f32)
    });
    let on_water = match turns {
        Some(kw) => Some(Waterside::Rivers(crate::water::rivers_with(look, kw))),
        None => (b.kind == BuildKind::Water).then_some(Waterside::Any),
    };
    let want = |within_m: f64| PlotWant {
        floor_m2: floor,
        yard_m2: yard,
        steepest: b.steepest,
        weighs_t_m2: b.weighs_t_m2,
        on_water: on_water.clone(),
        over: p.lode.map(|l| l.bed),
        within_m,
        mine: mine_,
    };
    // Every tonne that comes in or goes out has to be carted from the gate to the market
    // or from it, year after year.
    let load = load_each(look, p.town, near, p.recipe);
    let years = maths::annuity(p.patience.max(0.01), p.years.max(1.0));
    // A pit goes where the ore comes up, and only if there is no room there a little way off.
    let within = if p.lode.is_some() { [4.0 * maths::sqrt(floor + yard), 2.0 * look.given(&MINE_REACH)] } else { [hands_come_from(look, p.town).max(4.0 * maths::sqrt(floor + yard)); 2] };
    let mut plots = look.land.plots(near, &want(within[0]), facts, eye.luck.why("which plot"));
    if plots.is_empty() && within[1] > within[0] { plots = look.land.plots(near, &want(within[1]), facts, eye.luck.why("which plot")); }
    let best = plots
        .into_iter()
        .filter(|plot| turns.is_none_or(|kw| river(look, plot.gate, look.given(&LEAT)).is_some_and(|r| r.1 >= kw)))
        .filter_map(|plot| {
            let found = match p.lode { Some(l) => Some(mine::under(look, p.town, p.build, p.size, p.recipe, l.bed, plot.gate, &eye.all.dug)?), None => None };
            let ground = cost::ground(look, p.town, &plot.work).coin + cost::clearing(look, p.town, &plot.work, false)?;
            let cart = crate::road::tonne(look, plot.gate, p.town, crate::road::by_cart(look, p.good));
            Some((ground + found.map_or(0.0, |f| f.1) + cart * load * p.makes * years, ground, cart, plot, found))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0).then(a.3.gate.cmp(&b.3.gate)));
    let Some((_, ground, cart, plot, found)) = best else { return false };
    if let Some((lode, sinks)) = found {
        // The bill has the shaft of the spot that was thought of.
        let thought = p.lode.and_then(|l| cost::shaft(look, p.town, p.build, p.size, l.depth_m as f64)).map_or(0.0, |b| b.coin);
        p.bill += sinks - thought;
        p.lode = Some(lode);
    }
    let cartage = cart * load;
    p.earns -= (cartage - p.cartage) * p.makes;
    p.each += cartage - p.cartage;
    p.cartage = cartage;
    p.ground = ground;
    p.at = plot.gate;
    p.plot = Some(plot);
    p.weigh_again();
    p.worth > 0.0 && p.own(look) * eye.begins_with() <= eye.could_pay(p.back) * 1.05
}

/// A works that grows takes the ground beside it: the same outline, wider.
pub fn wider(look: &Look, p: &mut Prospect, site: SiteId) -> bool {
    let Some(s) = look.land.sites.get(site).filter(|s| s.gone.is_none()) else { return false };
    let b = &look.facts.builds[p.build];
    let has = s.edge.area_m2().max(1.0);
    let more = (b.floor_m2 + b.yard_m2) * p.size;
    let edge = mine::swollen(&s.edge, maths::sqrt((has + more) / has));
    if edge.0.iter().any(|c| look.land.tract_at(*c).is_none()) { return false; }
    let mut work = look.land.ground_work(&edge, b.weighs_t_m2, look.facts);
    // Its own ground is neither bought nor cleared again.
    work.clears.retain(|c| !matches!(c, land::Clears::Site(x) if *x == site));
    let Some(clear) = cost::clearing(look, p.town, &work, false) else { return false };
    p.ground = cost::ground(look, p.town, &work).coin + clear;
    let gate = s.gate;
    p.at = gate;
    p.plot = Some(Plot { gate, tract: s.tract, work, to_boats_m: look.land.boats_from(gate).map(|b| b.1), to_river_m: look.land.river_from(gate).map(|r| r.1), edge });
    p.weigh_again();
    p.worth > 0.0
}
