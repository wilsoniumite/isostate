//! Ground of one's own (design page 14, "Ground of one's own"; pages 9 and 10).
//!
//! A family that holds fields has one more use for its hours, beside hire, the bench and the
//! house, and food that it never bought. `fields` says what there is to do on its ground and
//! what an hour of it bears (`Board::holdings`); how many hours it gives is decided here, once a
//! week. It goes out as long as an hour bears more than rest. Those same hours stand on the
//! hiring day at what they bear at home ([`crate::working`]), so a good wage at harvest draws
//! people from their own field, and a poor one does not.
//!
//! What the ground bears lies in the larder one morning. It is eaten first, and only what it
//! lacks is bought ([`Own::food`]). What is more than the family needs until there is new corn
//! is for sale, to whoever gives what it is worth to keep it ([`crate::stores::if_kept`]). Whoever has no coin for the rent
//! sells some of it for what it brings.
//!
//! Whoever has hands to spare and too little ground asks for some of what nobody uses
//! ([`board::Call::Claim`]).

use crate::given::*;
use crate::group::{Group, SALES, Worked};
use crate::lying::Lying;
use crate::town::{Ctx, Town};
use crate::working::{common_hour, rest};
use crate::{TAG_USE, enjoy};
use base::*;
use board::{Call, HoldLine, LivesOn, Tray};
use books::{BookAct, Why};
use judging::Store;
use market::Ask;
use serde::{Deserialize, Serialize};

/// What a group means to do with ground of its own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Own {
    /// Pounds that an hour bears, and hours a working day that it would give for that, the best
    /// paid first.
    pub work: [(f32, f32); board::HOLD_WORK],
    /// What the best hour bears for which it has no hands left. Nought where there is none.
    pub misses: f32,
    /// The part of all it eats that lies in its larder or its ricks until there is new corn.
    pub food: f32,
    /// Million kilocalories that it has beyond that and could sell; and beyond what it eats until the harvest, of which it
    /// keeps some lest that fails ([`crate::stores`]).
    pub over: f32,
    pub beyond: f32,
    /// Pounds that one hour more of its work would bring, wherever that is.
    pub hour: f32,
}

impl Own {
    pub fn keeps_part(&mut self, by: f32) {
        let Own { work, over, beyond, misses: _, food: _, hour: _ } = self;
        for w in work { w.1 *= by; }
        (*over, *beyond) = (*over * by, *beyond * by);
    }
    /// They go on with what each of them does, the best paid first, as it was with each. What is left undone and how full the larder is they see
    /// together when they next go round.
    pub fn joins(&mut self, theirs: &Own) {
        let Own { work, over, beyond, misses: _, food: _, hour: _ } = self;
        for ((pays, hours), t) in work.iter_mut().zip(theirs.work) {
            let all = *hours + t.1;
            if all > 0.0 { (*pays, *hours) = ((*pays * *hours + t.0 * t.1) / all, all); }
        }
        (*over, *beyond) = (*over + theirs.over, *beyond + theirs.beyond);
    }
}

impl Group {
    /// Hours of a working day that go to its own ground, when those for the roof are given: those between children and meals first,
    /// as far as they go, and then hours that somebody might have hired.
    pub fn on_ground(&self) -> [f64; 2] {
        let wish: f64 = self.sums.own.work.iter().map(|w| w.1 as f64).sum();
        let [own, other] = self.free();
        let at_home = wish.min(self.between_meals() as f64);
        [at_home, (wish - at_home).min(((own + other) as f64 - self.sums.roofs.raises as f64).max(0.0))]
    }
    /// Those of the second kind, by what they bear.
    pub fn from_the_field(&self) -> impl Iterator<Item = (f64, f64)> + '_ {
        let [mut at_home, mut left] = self.on_ground();
        self.sums.own.work.iter().map(move |&(pays, hours)| {
            let indoors = at_home.min(hours as f64);
            at_home -= indoors;
            let out = (hours as f64 - indoors).min(left);
            left -= out;
            (pays as f64, out)
        })
    }
    /// Hours of a working day that nobody has a use for, neither for hire nor at home.
    pub fn idle(&self) -> f64 {
        let [own, other] = self.free();
        let bench = self.at_benches() / books::WORKING_DAYS as f64;
        let [at_home, out] = self.on_ground();
        let bench = (bench - (self.between_meals() as f64 - at_home)).max(0.0);
        ((own + other) as f64 - out - bench - self.sums.roofs.raises as f64).max(0.0)
    }
}

/// Once a week: what to do on the ground, what is in the larder, and whether to ask for more.
pub(crate) fn week(ctx: &Ctx, town: &Town, g: &mut Group, tray: &mut Tray) {
    let hold = ctx.look.board.holds(g.id).copied();
    let mut work = hold.map_or([(0.0, 0.0); board::HOLD_WORK], |h| h.work);
    work.sort_by(|a, b| b.0.total_cmp(&a.0));
    let free = g.free();
    // The best paid first, and each as far as an hour of it is worth more than the rest that is left
    // when it is done: whoever has little else to do weeds for what no hired man would.
    let all = g.sums.able.kitchen + g.sums.able.own + g.sums.able.other;
    let whole = if g.habits.ln_worth == 0.0 || g.habits.poor || g.means.body < 1.0 { 0.0 } else { town.times.rest * maths::exp(-g.habits.ln_worth) };
    let mut busy = (all - g.between_meals() - free[0] - free[1] + g.sums.roofs.raises).max(0.0) as f64;
    for w in &mut work {
        // As busy as this at the most.
        let most = if whole > 0.0 { maths::pow((w.0 as f64 / whole).max(0.0), 1.0 / ctx.given(&REST_BENDS)) * all as f64 } else { f64::INFINITY };
        let much = (w.1 as f64).min((most - busy).max(0.0));
        *w = if much > 0.0 && w.0 > 0.0 { (w.0, much as f32) } else { (0.0, 0.0) };
        busy += w.1 as f64;
    }
    // Whoever has no roof puts one up before he goes to the field.
    let mut left = (g.between_meals() + free[0] + free[1] - g.sums.roofs.raises).max(0.0);
    g.sums.own.misses = 0.0;
    for w in &work {
        if w.1 > left + 0.05 && w.1 > 0.0 {
            g.sums.own.misses = w.0;
            break;
        }
        left -= w.1;
    }
    g.sums.own.work = work;
    // Corn that was a wage feeds them as well as corn they grew.
    let corn = g.holds.jobs.iter().any(|j| ctx.look.board.in_corn(j.deal) > 0.0);
    (g.sums.own.food, g.sums.own.beyond, g.sums.own.over) = if hold.is_some() || corn { in_store(ctx, town, g, hold.as_ref()) } else { (0.0, 0.0, 0.0) };

    // What an hour brings that is not taken up yet: hire if a place is to be had, or the bench;
    // and next to nothing where many of them are idle.
    let place = [ctx.kit.common, g.kind.trade, g.habits.other, g.habits.hers].into_iter().flatten().map(|t| &town.trades[t.index()]).map(|t| t.hour * t.place.min(1.0)).fold(0.0, f64::max);
    let place = if place > 0.0 { place } else { common_hour(ctx, town) };
    let idle = g.idle();
    let able = (g.sums.able.own + g.sums.able.other) as f64;
    let slack = |hours: f64| if able > 0.0 { maths::ease(0.02, 0.3, hours / able) } else { 0.0 };
    // An hour at the bench is no idle one, and yet it is to be had for no more than it brings there: whoever spins gives up
    // an hour at the wheel for a row of turnips, and not a day's wage. Counted by the wage, the fields of small people went out of
    // corn as soon as their benches had enough to do.
    let whole = rest(town.times.rest, g).min(place);
    let bench = maths::lerp(place, (g.habits.bench_hour as f64).clamp(whole, place), slack(idle + crate::working::at_bench(g).0));
    g.sums.own.hour = maths::lerp(bench, whole, slack(idle)) as f32;

    // Free land. A family with idle hands looks round for some now and then, unless it is too
    // weak to begin. And so does one that sits at a bench which brings it less than the same hours would on a field of its own.
    let spins = if town.land.place > 0.0 && (g.habits.bench_hour as f64) < town.land.hour { crate::working::at_bench(g).0 } else { 0.0 };
    let free_for_it = idle + spins;
    let looks = spins > idle || g.habits.idle_weeks > ctx.given(&LOOKS_FOR_GROUND) as f32;
    // And unless it has nothing to live on until the first corn is ripe out there.
    let least = (town.bare_goods(ctx) * crate::purse::mouths(g) * ctx.given(&FED_UNTIL)).max(1e-9);
    let fed = (g.sums.own.food as f64 + g.sums.last_coin.to_f64().max(0.0) / least).min(1.0);
    if g.kind.lives == LivesOn::Land && g.means.body > 0.7 && slack(free_for_it) > 0.5 && fed > 0.2 && looks
        && crate::roofs::in_time(ctx, town, g)
        // Whoever has not half of what a home lives from goes as soon as he can, and does not wait for a day on which he thinks of it.
        && (hold.map_or(0.0, |h| h.all_ha() as f64) < 0.5 * ctx.given(&FARM_HA) * g.homes() || ctx.luck(g.key, "ground to clear").happens(7.0 / ctx.given(&LOOKS_ROUND_DAYS)))
    {
        tray.call(Call::Claim { by: g.id, town: town.id, hours: ByYear::of(free_for_it * cost::WORK_DAYS * fed).kept() });
    }
}

/// How long what is in the house and in the ricks will last: the part of all that it eats until
/// new corn is threshed, million kilocalories beyond that, and what of those it does not keep lest the harvest fails.
fn in_store(ctx: &Ctx, town: &Town, g: &Group, h: Option<&HoldLine>) -> (f32, f32, f32) {
    let (Some(store), Some(food)) = (g.store, ctx.kit.food) else { return (0.0, 0.0, 0.0) };
    let mut there = 0.0;
    let worked = g.worked();
    for &(good, amount) in &ctx.look.books.store(store).goods {
        let Some((h, k)) = ctx.kit.place(good).map(|h| (h, &ctx.kit.goods[h])).filter(|(_, k)| k.lasts <= 0.0 && !k.fresh) else { continue };
        let Some((_, much)) = k.serves.iter().find(|s| s.0 == food) else { continue };
        let benched = g.benched_of(&worked, good, amount.to_f64());
        there += in_time(ctx, town, g, h, (amount.to_f64() - benched).max(0.0)) * much;
    }
    let a_day = (g.sums.wants[food].plan as f64).max(fill(ctx, g)) / rate::YEAR * town.shelf.aisles.get(food).map_or(1.0, |a| a.season);
    let wait = ctx.given(&NEW_CORN_DAYS);
    let reaps = h.map(|h| h.reaps).filter(|r| *r != u16::MAX);
    let since = reaps.map_or(200.0, |r| (ctx.day.of_year() - r as i32).rem_euclid(calendar::DAYS_IN_YEAR) as f64);
    let days = if since < wait { wait - since } else { rate::YEAR - since + wait };
    // Without fields of their own there is another sack next week.
    let days = if h.is_none_or(|h| h.ha <= 0.0) { 28.0 } else { days };
    let due = h.map_or(0.0, |h| h.due as f64);
    // In the first weeks after the harvest it lies in the ricks and not in the bin.
    let lasts = ((there + due) / (a_day * days)).min(there / (a_day * 14.0));
    let beyond = (there + due - a_day * days).max(0.0);
    let over = (beyond - a_day * 7.0 * crate::stores::beyond_the_harvest(ctx, town, g)).min(there - a_day * 28.0);
    (lasts.clamp(0.0, 1.0) as f32, beyond as f32, over.max(0.0) as f32)
}

/// What does not keep until the next harvest: fruit, greens, eggs.
fn goes_bad(k: &crate::kit::HomeGood) -> bool { maths::exp(-k.spoils * rate::YEAR) < 0.5 }

/// Measures of a thing that those of a group eat in a day while it lies in the larder: all that they mean to have of what it is bought for, and no more than fills a part of them, for nobody
/// lives on apples alone ([`OF_ONE_THING`]).
pub(crate) fn eats_a_day(ctx: &Ctx, town: &Town, g: &Group, h: usize) -> f64 {
    let k = &ctx.kit.goods[h];
    let of = |want: usize, gives: f64, share: f64| g.sums.wants[want].plan as f64 / rate::YEAR * share / gives.max(1e-12);
    let fills = k.serves.iter().find(|s| Some(s.0) == ctx.kit.food).map_or(f64::INFINITY, |s| of(s.0, s.1, ctx.given(&OF_ONE_THING)));
    let likes = town.shelf.main(ctx.kit, h).filter(|m| Some(m.0) != ctx.kit.food).map_or(f64::INFINITY, |(w, gives)| of(w, gives, 1.0));
    let eats = fills.min(likes);
    if eats.is_finite() { eats } else { 0.0 }
}

/// Of so much in the larder what will be eaten before it goes bad. Corn is all eaten.
///
/// A tonne of apples in October was counted as bread for the spring once. So whoever had one sold none of them and dried few, and in January most of them were gone.
fn in_time(ctx: &Ctx, town: &Town, g: &Group, h: usize, much: f64) -> f64 {
    let k = &ctx.kit.goods[h];
    if much <= 0.0 || !goes_bad(k) { return much; }
    let eats = eats_a_day(ctx, town, g, h);
    if eats <= 0.0 { 0.0 } else { eats / k.spoils * maths::ln(1.0 + much * k.spoils / eats) }
}

/// Days' use of a thing that they keep to eat, and not for what it would be worth otherwise ([`cost::days_to_keep`]). Of eggs there are more next week, of apples next autumn, and a tub of
/// sour cabbage fills by itself never.
pub(crate) fn days_to_eat(ctx: &Ctx, town: &Town, good: GoodId, worth: f64, instead: f64) -> f64 {
    let until = ctx.look.board.off_land(town.id, good).map_or(f64::INFINITY, |x| if x.every > 0.0 { x.until as f64 * 7.0 } else { 7.0 });
    cost::days_to_keep(ctx.look.facts.goods[good].spoils_a_day, worth, instead, until)
}

/// Million kilocalories a year with which a family is well fed. Whoever has it in the barn eats so
/// much before a sack of it is sold, however little coin there is in the house.
pub(crate) fn fill(ctx: &Ctx, g: &Group) -> f64 {
    ctx.kit.food.map_or(0.0, |food| ctx.kit.wants[food].least * crate::purse::mouths(g) * ctx.given(&EATS_ITS_FILL))
}

/// Milk is drunk on the day it comes from the cow.
pub(crate) fn fresh(ctx: &Ctx, lying: &Lying, n: usize, g: &mut Group, tray: &mut Tray) {
    let (Some(store), Some(food)) = (g.store, ctx.kit.food) else { return };
    if ctx.kit.milk.iter().all(|h| lying.has(n, ctx.kit.goods[*h].good) <= 0.0) || ctx.look.board.holds(g.id).is_none() { return; }
    let who = g.party();
    for &h in &ctx.kit.milk {
        let k = &ctx.kit.goods[h];
        let Some((_, much)) = k.serves.iter().find(|s| s.0 == food) else { continue };
        let there = lying.has(n, k.good);
        if there <= 0.0 { continue; }
        // As much of a day's food as people like to have of one thing.
        let takes = (there * 0.98).min(g.sums.wants[food].plan as f64 / rate::YEAR * ctx.given(&OF_ONE_THING) / much);
        let much = Amount::from_f64(takes);
        if much.is_none() { continue; }
        enjoy(ctx.kit, g, h, much.to_f64(), 1.0);
        eaten(ctx, g, std::iter::once((k.good, much.to_f64())), 0.0);
        tray.book(who, TAG_USE, BookAct::Run { store, takes: vec![(k.good, much)], gives: Vec::new(), why: Why::Eaten, rest: books::Rest::Usual });
    }
}

/// What a family eats of its own is worth to it what it would have paid for it, and counts among
/// what it lives on. By the price of some years, so that a dear month makes nobody rich. `counted` pounds of it stand among what it lives on already.
pub(crate) fn eaten(ctx: &Ctx, g: &mut Group, what: impl Iterator<Item = (GoodId, f64)>, counted: f64) {
    let worth = |(good, much): (GoodId, f64)| {
        let line = &ctx.look.board.wares[(g.kind.town, ctx.look.facts.ware(facts::Ware::Good(good)))];
        much * line.slow.or(line.price).map_or(0.0, Price::to_f64)
    };
    let all: f64 = what.map(worth).sum();
    g.sums.week.came[SALES] += Coin::from_f64((all - counted).max(0.0));
}

/// On the market day of each good: what the ground has borne beyond their own needs.
pub(crate) fn sell(ctx: &Ctx, town: &Town, groups: &[Group], lying: &Lying, tray: &mut Tray) {
    let food = ctx.kit.food;
    // What is grown, or made of that so that it keeps, and meets today: three or four things, where sixty lie in a house. In the order in which they lie there.
    let today: Vec<GoodId> = ctx.look.facts.goods.ids().filter(|g| [&ctx.kit.grown, &ctx.kit.put_up].iter().any(|is| is.get(g.index()).copied().unwrap_or(false)) && town.shelf.meets_today(ctx, ctx.look.facts.ware(facts::Ware::Good(*g)))).collect();
    if today.is_empty() { return; }
    for (n, g) in groups.iter().enumerate() {
        let (Some(purse), Some(store)) = (g.purse, g.store) else { continue };
        if today.iter().all(|good| lying.has(n, *good) <= 0.0) || g.sums.own.over <= 0.0 && ctx.look.board.holds(g.id).is_none() { continue; }
        // Whoever has less in his purse than a quarter's rent has to sell for that.
        let lacks = (g.sums.rent as f64 / 4.0 - g.sums.last_coin.to_f64()).max(0.0);
        let over = food.map_or(0.0, |f| g.sums.own.over as f64 * town.shelf.aisles[f].least);
        let pressed = if lacks <= 0.0 { 0.0 } else if over > 0.0 { (lacks / over).min(1.0) } else { 1.0 };
        // Each kind of corn in the measure in which it lies there. That takes a look at the whole larder, and is asked only when there is some of it.
        let mut part = None;
        for &good in &today {
            let ware = ctx.look.facts.ware(facts::Ware::Good(good));
            let there = lying.has(n, good);
            if there <= 0.0 { continue; }
            let there = lying.at_home(n, g, good, there);
            let h = ctx.kit.place(good);
            // Wool and flax, for which the house has no other use, go to their own wheel first, as far as it lacks any.
            let there = if h.is_some() { there } else { (there - g.sums.benches.iter().filter(|b| b.works_up(good)).map(|b| b.lacks_of(ctx.kit, good)).sum::<f64>()).max(0.0) };
            let k = h.map(|h| &ctx.kit.goods[h]);
            let of_food = k.and_then(|k| k.serves.iter().find(|s| Some(s.0) == food)).map_or(0.0, |s| s.1);
            let sells = if of_food > 0.0 && k.is_some_and(|k| k.fresh) {
                there
            } else if of_food > 0.0 {
                there * *part.get_or_insert_with(|| if g.sums.own.over > 0.0 { (g.sums.own.over as f64 / in_all(ctx, g, lying.worked(n), store).max(1e-9)).min(1.0) } else { 0.0 })
            } else {
                // Hay for a horse stays; wool and hides are for sale.
                let keeps = k.map_or(0.0, |k| k.slot.map_or(0.0, |s| g.sums.slots[s as usize].need as f64 / 12.0) + if k.serves.is_empty() { 0.0 } else { there });
                (there - keeps).max(0.0) / 3.0
            };
            // Nobody threshes and carts it for less than the work.
            let floor = ctx.look.board.least(town.id, good);
            let price = crate::shelf::price_of(ctx, town.id, good);
            // What will not keep until he comes to eat it is for sale however long his corn lasts.
            let sells = match h.filter(|h| of_food > 0.0 && !ctx.kit.goods[*h].fresh && goes_bad(&ctx.kit.goods[*h])) {
                Some(h) => sells.max(there - eats_a_day(ctx, town, g, h) * days_to_eat(ctx, town, good, price.unwrap_or(0.0), floor)),
                None => sells,
            };
            let sells = Amount::from_f64(sells);
            let Some(price) = price.filter(|_| sells.is_some()) else { continue };
            // What keeps he sells for no less than it is worth to keep it, corn, wool and dyes alike, and all of it is there for whoever gives that.
            if k.is_none_or(|k| !k.fresh) {
                let (kept, lies) = crate::stores::if_kept(ctx, town, g, good, price);
                let asks = Store { spare: sells, all: sells.to_f64(), a_week: market::pace(sells, lies.until * 7.0, 7.0), over: lies.over(), kept, going: price, least: floor, pressed };
                for (amount, least) in asks.asks(ctx.look.givens) {
                    if amount.is_some() { tray.ask(town.id, ware, Ask { who: g.party(), purse, store: Some(store), amount, least: Price::from_f64(least).max(Price(1)), each: None, what: None }); }
                }
                continue;
            }
            // Milk and greens go today or never.
            let mut left = sells;
            for (n, (share, least)) in STAIR.iter().enumerate() {
                let amount = if n + 1 == STAIR.len() { left } else { sells.share(*share).min(left) };
                left -= amount;
                if amount.is_some() { tray.ask(town.id, ware, Ask { who: g.party(), purse, store: Some(store), amount, least: Price::from_f64((price * least).max(floor)).max(Price(1)), each: None, what: None }); }
            }
        }
    }
}

/// How smallholders differ: parts of what they bring, and what each asks at least beside the last
/// price.
const STAIR: [(f64, f64); 4] = [(0.4, 0.6), (0.3, 0.8), (0.2, 0.95), (0.1, 1.15)];

/// Million kilocalories in the larder, of what keeps.
fn in_all(ctx: &Ctx, g: &Group, worked: &Worked, store: StoreId) -> f64 {
    let goods = &ctx.look.books.store(store).goods;
    goods.iter().filter_map(|&(good, n)| {
        let k = &ctx.kit.goods[ctx.kit.place(good)?];
        if k.fresh || k.lasts > 0.0 { return None; }
        let (_, much) = k.serves.iter().find(|s| Some(s.0) == ctx.kit.food)?;
        Some((n.to_f64() - g.benched_of(worked, good, n.to_f64())).max(0.0) * much)
    }).sum()
}
