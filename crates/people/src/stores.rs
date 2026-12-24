//! What a family keeps: corn, wood and soap in the house, stuff beside the bench, coin in the drawer.
//!
//! It asks as everybody does ([`judging::keeps`]): how often does it run short, for how long, at what price; what
//! does a week without it cost; and what does it cost to have it lying? How often and how long it has lived
//! through itself, or has been told by its parents. It keeps that in mind for a life.
//!
//! **What a dear week costs** follows from what people want (the formula at the head of `wants.toml`). If bread
//! costs twice as much, somebody who has coin for it pays twice as much and is no worse off beyond that. But
//! whoever spends all he has on bread has half as much of it, and by the curve of that want what he lacks is worth
//! far more to him than its price. With bread for so large a `part` of his purse, a week's use of it is worth
//!
//! ```text
//! dear ^ (1 + (sates - 1) x part)
//! ```
//!
//! times what it usually costs him: twice for a landlord, and eight or nine times for a labourer.
//!
//! **What counts as short** is what the market alone would have given, not what lies in the larder: whoever had
//! corn while others starved has seen the hunger all the same. Whoever has a field of his own that feeds
//! him has not run short of bread because the town did. And whoever had no work ran short of coin: that is a
//! memory of its own, for bread at the usual price is no reason to have corn.
//!
//! **A family has one purse for all of it.** About once a month, when it sits down over that, it finds out what a
//! pound more could save it if it has not enough for all it would keep ([`judging::divides`]). By that it
//! keeps less of everything, and least of what helps least. On the market day of each good the price of the day
//! says whether it is the time to buy.

use crate::given::*;
use crate::group::Group;
use crate::kit::Kit;
use crate::purse;
use crate::town::{Ctx, Town};
use base::*;
use board::{Block, Fact, Look, Value};
use judging::{Costs, Lacks, Need, Of, divides, keeps_at};

const WEEKS: f64 = calendar::DAYS_IN_YEAR as f64 / 7.0;

/// How a family thinks of something that it keeps.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Stands { pub lacks: Lacks, pub hurt: f64, pub costs: Costs }

impl Stands {
    /// Weeks' use that it would have at a price so many times the usual.
    pub fn weeks(&self, price: f64) -> f64 { keeps_at(&self.lacks, self.hurt, self.costs, price) }
}

/// What people have heard of running short before they have lived through it. Of a hunger their parents have told them.
fn heard(givens: &Givens, kit: &Kit, of: Of) -> Lacks {
    match of {
        Of::Want(w) if Some(w.index()) == kit.food => Lacks { times: 1.0 / givens.get(&HUNGER_EVERY).max(0.1), weeks: givens.get(&HUNGER_WEEKS), dear: givens.get(&HUNGER_DEAR) },
        _ => Lacks::of_anything(givens),
    }
}

pub(crate) fn lacks(ctx: &Ctx, g: &Group, of: Of) -> Lacks { g.lived.reckons(ctx.look.givens, of, &heard(ctx.look.givens, ctx.kit, of)) }

/// What a week's use of a want is worth to somebody for whom it takes so large a `part` of the purse, when it costs so many
/// times the usual.
fn hurts(kit: &Kit, w: usize, part: f64, dear: f64) -> f64 { maths::pow(dear.max(1.0), (1.0 + (kit.wants[w].sates - 1.0) * part.clamp(0.0, 1.0)).max(0.0)) }

/// Weeks' use of a good for a want that lie in a house on the first day, where people have only heard of shortages, and
/// have what they would keep.
pub(crate) fn at_first(look: &Look, kit: &Kit, town: TownId, good: GoodId, w: usize, part: f64, price: f64) -> f64 {
    let lacks = heard(look.givens, kit, Of::Want(WantId::new(w)));
    keeps_at(&lacks, hurts(kit, w, part, lacks.dear), Costs { waits: look.given(&cost::WAITING), wastes: cost::wastes(look, town, good, price) }, 1.0)
}

/// Is there anything for this want that is used up and can lie in the house?
fn is_kept(ctx: &Ctx, w: usize) -> bool { Some(w) != ctx.kit.room && ctx.kit.wants[w].goods.iter().any(|h| { let k = &ctx.kit.goods[*h as usize]; k.lasts <= 0.0 && !k.fresh }) }

/// What the market of a town gave this week for a want to whoever had his usual coin for it, as a part of what he
/// needed, and how many times the usual it cost: all that people buy for it by now, beside what the
/// same things cost on the mean of some years. Of what they need the least of, in its cheapest form. None
/// where nobody has ever sold anything for it that keeps.
pub(crate) fn market(ctx: &Ctx, town: &Town, w: usize) -> Option<[f32; 2]> {
    if !is_kept(ctx, w) { return None; }
    let plain = ctx.kit.wants[w].least > 0.0;
    let (mut now, mut usual, mut sold) = (0.0, 0.0, false);
    for h in ctx.kit.wants[w].goods.iter().map(|h| *h as usize) {
        let (k, o) = (&ctx.kit.goods[h], &town.shelf.offers[h]);
        if k.lasts > 0.0 || town.shelf.main(ctx.kit, h).is_none_or(|m| m.0 != w) { continue; }
        let Some(slow) = ctx.look.board.wares[(town.id, k.ware)].slow.map(Price::to_f64).filter(|p| *p > 0.0) else { continue };
        sold = true;
        if o.sure <= 0.0 || o.price <= 0.0 { continue; }
        let much = o.sure * if plain { crate::shelf::cube(o.pull) } else { o.pull } * o.unit;
        now += much;
        usual += much * slow / o.price;
    }
    if !sold { return None; }
    if usual <= 0.0 { return Some([0.0, 1.0]); }
    let dear = (now / usual).max(1.0);
    Some([(town.shelf.aisles[w].units.min(1.0) / dear) as f32, dear as f32])
}

/// One more week has gone by: what did the market give for each want and for each bench, and was there coin?
pub(crate) fn lived(ctx: &Ctx, town: &Town, g: &mut Group) {
    let (givens, day, years) = (ctx.look.givens, ctx.day, ctx.given(&A_LIFE));
    for (w, gave) in town.gave.iter().enumerate() {
        let Some([market, dear]) = gave.map(|x| x.map(|x| x as f64)) else { continue };
        // His own corn costs him today what it did in the autumn.
        let own = if Some(w) == ctx.kit.food { (g.own.food as f64).clamp(0.0, 1.0) } else { 0.0 };
        g.lived.lives(givens, day, years, Of::Want(WantId::new(w)), own + (1.0 - own) * market, dear);
    }
    let mut stuff: Vec<GoodId> = g.benches.iter().flat_map(|b| b.needs.iter().map(|n| n.0)).collect();
    stuff.sort_unstable();
    stuff.dedup();
    for &good in &stuff {
        let line = &ctx.look.board.wares[(town.id, ctx.look.facts.ware(facts::Ware::Good(good)))];
        let Some(usual) = line.slow.or(line.price).map(Price::to_f64) else { continue };
        let (had, dear) = cost::runs_short(line, usual);
        g.lived.lives(givens, day, years, Of::Good(good), had, dear);
    }
    // Coin for a week of the least there is to live on, out of the drawer and out of what comes in.
    let needs = (town.bare_goods(ctx) * purse::mouths(g) + g.rent as f64) / WEEKS;
    if needs > 0.0 {
        let had = (g.last_coin.to_f64().max(0.0) + g.net() / WEEKS) / needs;
        g.lived.lives(givens, day, years, Of::Coin, had, 1.0 / had.clamp(0.1, 1.0));
    }
    g.lived.forgets(|of| if let Of::Good(good) = of { stuff.binary_search(&good).is_ok() } else { true });
}

/// Once a month, with the purse: what a week without each thing would cost, how much coin it would have in the drawer,
/// and what a pound more would save it in a year.
pub(crate) fn reckon(ctx: &Ctx, town: &Town, g: &mut Group) {
    let mut bills = purse::bill(ctx, town, g);
    // What comes off his own field he would have to buy if that failed.
    let own = (g.own.food as f64).clamp(0.0, 1.0);
    let unit = ctx.kit.food.map_or(0.0, |f| town.shelf.aisles[f].least);
    if let Some(f) = ctx.kit.food { bills[f] += own * g.wants[f].plan as f64 * unit; }
    let all = bills.iter().sum::<f64>().max(1e-9);
    let hurts = |w: usize, dear: f64| hurts(ctx.kit, w, bills[w] / all, dear);
    let patience = g.temper.patience().max(0.0);
    let mut needs: Vec<Need> = Vec::with_capacity(8);
    // A week without coin is a week with so much less of everything, and bread is what is missed most.
    let coin = lacks(ctx, g, Of::Coin);
    needs.push(Need { hurt: ctx.kit.food.map_or(coin.dear, |f| hurts(f, coin.dear)), lacks: Lacks { dear: 1.0, ..coin }, wastes: 0.0, a_week: all / WEEKS });
    for w in 0..ctx.kit.wants.len() {
        if !is_kept(ctx, w) { continue; }
        let lacks = lacks(ctx, g, Of::Want(WantId::new(w)));
        let hurt = hurts(w, lacks.dear);
        g.wants[w].hurt = hurt as f32;
        if bills[w] <= 0.0 { continue; }
        // By what is mostly bought for it of all that keeps.
        let (mut pulls, mut wastes) = (0.0, 0.0);
        for h in ctx.kit.wants[w].goods.iter().map(|h| *h as usize) {
            let (k, o) = (&ctx.kit.goods[h], &town.shelf.offers[h]);
            if k.lasts > 0.0 || k.fresh || o.sure <= 0.0 || town.shelf.main(ctx.kit, h).is_none_or(|m| m.0 != w) { continue; }
            pulls += o.pull;
            wastes += o.pull * cost::wastes(&ctx.look, town.id, k.good, o.price);
        }
        if pulls <= 0.0 { continue; }
        needs.push(Need { lacks, hurt, wastes: wastes / pulls, a_week: bills[w] / WEEKS });
    }
    let mut has = g.last_coin.to_f64().max(0.0) + g.turns as f64 + g.own.beyond as f64 * unit;
    if let Some(store) = g.store {
        for &(good, n) in &ctx.look.books.store(store).goods {
            let price = crate::shelf::price_of(ctx, town.id, good).unwrap_or(0.0);
            let k = ctx.kit.place(good).map(|h| &ctx.kit.goods[h]);
            if k.is_some_and(|k| k.lasts > 0.0) { continue; }
            // The corn of his own field is on its way to the table, and what is beyond that has been counted.
            let eaten = k.is_some_and(|k| k.serves.iter().any(|s| Some(s.0) == ctx.kit.food));
            has += n.to_f64() * price * if !eaten { 1.0 } else if own > 0.0 { 0.0 } else { 1.0 };
        }
    }
    for b in &g.benches { b.asks_for(ctx, town, g, |good, a_week, hurt, wastes| needs.push(Need { lacks: lacks(ctx, g, Of::Good(good)), hurt, wastes, a_week })); }
    let (tight, drawer) = divides(ctx.look.givens, &needs, patience, has);
    (g.tight, g.drawer) = (tight as f32, drawer as f32);
}

/// How it thinks of something for the house, by the want for which it is bought here.
pub(crate) fn in_the_house(ctx: &Ctx, town: &Town, g: &Group, w: usize, h: usize, usual: f64) -> Stands {
    Stands {
        lacks: lacks(ctx, g, Of::Want(WantId::new(w))),
        hurt: g.wants[w].hurt as f64,
        costs: Costs { waits: g.temper.patience().max(0.0) + g.tight as f64, wastes: cost::wastes(&ctx.look, town.id, ctx.kit.goods[h].good, usual) },
    }
}

/// And of stuff for a bench, a week without which would cost it so much.
pub(crate) fn at_the_bench(ctx: &Ctx, town: TownId, g: &Group, good: GoodId, hurt: f64, usual: f64) -> Stands {
    Stands { lacks: lacks(ctx, g, Of::Good(good)), hurt, costs: Costs { waits: g.temper.patience().max(0.0) + g.tight as f64, wastes: cost::wastes(&ctx.look, town, good, usual) } }
}

/// Weeks for which a family with corn of its own would have some left when the new corn comes, lest that fails. In a dear
/// year it sells more of it, and in a cheap one it need not have more: it will be cheap again after the harvest.
pub(crate) fn beyond_the_harvest(ctx: &Ctx, town: &Town, g: &Group) -> f64 {
    let Some(food) = ctx.kit.food else { return 0.0 };
    // The commonest of what it eats there and can keep.
    let corn = ctx.kit.wants[food].goods.iter().map(|h| *h as usize).filter(|h| { let k = &ctx.kit.goods[*h]; k.grown && k.lasts <= 0.0 && !k.fresh }).max_by(|a, b| town.shelf.offers[*a].fills.total_cmp(&town.shelf.offers[*b].fills).then(b.cmp(a)));
    let Some(corn) = corn else { return 0.0 };
    let dear = town.gave.get(food).copied().flatten().map_or(1.0, |x| x[1] as f64);
    in_the_house(ctx, town, g, food, corn, town.shelf.offers[corn].price).weeks(dear.max(1.0))
}

/// What it takes to be the usual price of something here, by its own way of reckoning.
pub(crate) fn usual(ctx: &Ctx, town: TownId, g: &Group, good: GoodId) -> Option<f64> {
    let line = &ctx.look.board.wares[(town, ctx.look.facts.ware(facts::Ware::Good(good)))];
    g.temper.habit.expects(&line.seen(), None).map(Price::to_f64).filter(|p| *p > 0.0)
}

/// What it keeps of everything, for `iso-run stores`: `keeps.KIND.NAME.` and then pounds that a week's use of it costs
/// (`week`), weeks that lie there (`has`) and that it would have at the prices of today (`would`), and what stands
/// behind that ([`judging::Kept::told`]).
pub(crate) fn thinks(ctx: &Ctx, town: &Town, g: &Group) -> Vec<(String, f64)> {
    let mut out = vec![("keeps.tight".to_string(), g.tight as f64)];
    let costs = Costs { waits: g.temper.patience().max(0.0) + g.tight as f64, wastes: 0.0 };
    let mut tell = |kind: &str, name: &str, a_week: f64, has: f64, price: f64, how: Stands| out.extend(how.lacks.told(&format!("keeps.{kind}.{name}"), a_week, has, how.weeks(price), how.hurt, how.costs));
    let a_week = purse::bill(ctx, town, g).iter().sum::<f64>().max(1e-9) / WEEKS;
    let Some(store) = g.store else { return out };
    let books = ctx.look.books;
    for (h, k) in ctx.kit.goods.iter().enumerate().filter(|(_, k)| k.lasts <= 0.0 && !k.fresh) {
        let Some((w, gives)) = town.shelf.main(ctx.kit, h) else { continue };
        let (o, a) = (&town.shelf.offers[h], &town.shelf.aisles[w]);
        let there = books.has(store, k.good).to_f64();
        let there = (there - g.benched(k.good, there)).max(0.0);
        let plan = g.wants[w].plan as f64 * o.asked * o.sure / a.units.max(1e-9) / gives.max(1e-12) / WEEKS;
        let Some(usual) = usual(ctx, town.id, g, k.good).filter(|_| plan > 0.0 && o.price > 0.0) else { continue };
        tell("house", &ctx.look.facts.goods[k.good].name, plan * usual, there / plan, o.price / usual, in_the_house(ctx, town, g, w, h, usual));
    }
    for b in &g.benches {
        b.asks_for(ctx, town, g, |good, a_week, hurt, _| {
            let Some(usual) = usual(ctx, town.id, g, good) else { return };
            let price = crate::shelf::price_of(ctx, town.id, good).unwrap_or(usual);
            tell("bench", &ctx.look.facts.goods[good].name, a_week, books.has(store, good).to_f64() * usual / a_week.max(1e-12), price / usual, at_the_bench(ctx, town.id, g, good, hurt, usual));
        });
    }
    let coin = lacks(ctx, g, Of::Coin);
    out.extend(coin.told("keeps.purse.coin", a_week, g.last_coin.to_f64().max(0.0) / a_week, g.drawer as f64 / a_week, coin.dear, costs));
    out
}

/// What a card says of all this, each in a sentence: corn for eleven weeks, since the hunger of 1757. The few things that it
/// lays out most for, and its coin.
pub(crate) fn card(ctx: &Ctx, town: &Town, g: &Group) -> Vec<Block> {
    let weeks_of = |x: f64| Arg::Number(x.round(), Unit::Weeks);
    let mut told: Vec<(f64, Said, f64)> = Vec::new();
    let bills = purse::bill(ctx, town, g);
    let books = ctx.look.books;
    for w in (0..ctx.kit.wants.len()).filter(|w| is_kept(ctx, *w)) {
        // By what is mostly bought for it of all that keeps, or grows on their own field.
        let own = Some(w) == ctx.kit.food && g.own.food > 0.5;
        let best = ctx.kit.wants[w].goods.iter().map(|h| *h as usize).filter(|h| { let k = &ctx.kit.goods[*h]; k.lasts <= 0.0 && !k.fresh && (!own || k.grown) && town.shelf.main(ctx.kit, *h).is_some_and(|m| m.0 == w) }).max_by(|a, b| town.shelf.offers[*a].pull.total_cmp(&town.shelf.offers[*b].pull).then(b.cmp(a)));
        let Some(h) = best else { continue };
        let good = ctx.kit.goods[h].good;
        let Some(usual) = usual(ctx, town.id, g, good) else { continue };
        let weeks = in_the_house(ctx, town, g, w, h, usual).weeks(1.0);
        if weeks < 1.0 { continue; }
        let since = g.lived.short_of(Of::Want(WantId::new(w))).and_then(|s| s.since());
        let said = match since {
            Some(day) => Said::new(if Some(w) == ctx.kit.food { "people.keeps.hunger" } else { "people.keeps.since" }).with(Arg::Good(good)).with(weeks_of(weeks)).with(Arg::Year(day.year())),
            None => Said::new("people.keeps.heard").with(Arg::Good(good)).with(weeks_of(weeks)),
        };
        // What is in the house now for the want, whatever it is, by what the group uses for it.
        let units: f64 = ctx.kit.wants[w].goods.iter().map(|h| *h as usize).filter_map(|h| {
            let k = &ctx.kit.goods[h];
            let (_, gives) = town.shelf.main(ctx.kit, h).filter(|m| m.0 == w && k.lasts <= 0.0 && !k.fresh)?;
            let n = books.has(g.store?, k.good).to_f64();
            Some((n - g.benched(k.good, n)).max(0.0) * gives)
        }).sum();
        let there = units / (g.wants[w].plan as f64 / WEEKS).max(1e-9);
        told.push((if own { f64::INFINITY } else { bills[w] }, said, there));
    }
    for b in g.benches.iter().filter(|b| !b.steps.is_empty()) {
        // The one thing for each bench without which it loses most.
        let mut best: Option<(f64, GoodId, f64, f64)> = None;
        b.asks_for(ctx, town, g, |good, a_week, hurt, _| if best.is_none_or(|b| hurt > b.2) { best = Some((a_week, good, hurt, a_week)); });
        let Some((_, good, hurt, a_week)) = best else { continue };
        let Some(usual) = usual(ctx, town.id, g, good) else { continue };
        let weeks = at_the_bench(ctx, town.id, g, good, hurt, usual).weeks(1.0);
        if weeks < 1.0 || told.iter().any(|t| t.1.args.first() == Some(&Arg::Good(good))) { continue; }
        let said = match g.lived.short_of(Of::Good(good)).and_then(|s| s.since()) {
            Some(day) => Said::new("people.keeps.since").with(Arg::Good(good)).with(weeks_of(weeks)).with(Arg::Year(day.year())),
            None => Said::new("people.keeps.heard").with(Arg::Good(good)).with(weeks_of(weeks)),
        };
        told.push((a_week * WEEKS, said, g.store.map_or(0.0, |s| books.has(s, good).to_f64() * usual / a_week.max(1e-12))));
    }
    told.sort_by(|a, b| b.0.total_cmp(&a.0));
    told.truncate(TOLD);
    let a_week = bills.iter().sum::<f64>() / WEEKS;
    if a_week > 0.0 && g.drawer as f64 >= a_week {
        let weeks = g.drawer as f64 / a_week;
        let said = match g.lived.short_of(Of::Coin).and_then(|s| s.since()) {
            Some(day) => Said::new("people.keeps.coin_since").with(weeks_of(weeks)).with(Arg::Year(day.year())),
            None => Said::new("people.keeps.coin").with(weeks_of(weeks)),
        };
        told.push((0.0, said, g.last_coin.to_f64().max(0.0) / a_week));
    }
    if told.is_empty() { return Vec::new(); }
    let fact = |(_, said, there): (f64, Said, f64)| Block::Fact(Fact { term: Word::new("people.card.keeps"), value: Value::Said(said), parts: vec![(Word::new("people.keeps.there"), there)], measure: None });
    std::iter::once(Block::Heading(Word::new("people.card.stores"))).chain(told.into_iter().map(fact)).collect()
}
/// So many of the things that it keeps a card names, beside its coin.
const TOLD: usize = 4;
