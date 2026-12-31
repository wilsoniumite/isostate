//! What becomes of the people of a group: about once in two months they are counted. Some have died
//! ([`crate::dying`]), some have married and children were born ([`crate::couples`]), the children
//! have learnt something ([`crate::learning`]), and some of them leave home.
//!
//! **Leaving home, marrying and moving are one look round on one day.** Whoever is about to leave
//! asks what a home of their own would stand on here and in the towns they know of. Some go to live
//! by their own work, as servants and lodgers at first; some leave to marry; and either may go to
//! another town. Most people move once in their lives, on this day.

use crate::given::*;
use crate::group::{Cell, Group, Kind, MEN, WAGES, WOMEN, decade, whole};
use crate::passing::{Pass, PassWhy};
use crate::purse::heads;
use crate::town::{Ages, Ctx, Out, Town, Turn};
use crate::{couples, dying, learning, moving, working};
use base::*;
use board::LivesOn;

/// Counts a group's people again: who died, who was born, who has learnt what, who left.
/// Each group on days of its own, about once in two months.
pub(crate) fn count(ctx: &Ctx, town: &mut Town, g: &mut Group, out: &mut Out) {
    let years = (ctx.day - g.days.counted).max(1) as f64 / calendar::DAYS_IN_YEAR as f64;
    g.days.counted = ctx.day;
    let before = g.grown_ups();
    let all = g.heads();
    dying::deaths(ctx, town, g, years);
    crate::watch::passes("Dies", g.kind, g.kind, all.saturating_sub(g.heads()));
    wears(ctx, g, years);
    let all = g.heads();
    couples::births(ctx, town, g, years);
    crate::watch::passes("Born", g.kind, g.kind, g.heads().saturating_sub(all));
    couples::wed(ctx, town, g, years);
    learning::grow(ctx, town, g, years, out);
    leave_home(ctx, town, g, years, out);
    g.tidy();
    let now = g.grown_ups();
    if before > 0 {
        g.means.died += ((before - now.min(before)) as f32 / before as f32).min(1.0);
    }
    working::hands(ctx, town, g);
    heads(ctx, town, g);
    // However few they are, students are nobody's household but their own.
    let few = if g.kind.lives == LivesOn::Study {
        1.0
    } else if matches!(g.kind.lives, LivesOn::Property | LivesOn::Business) { ctx.given(&FEW_OWNERS) } else { ctx.given(&FEW) };
    if (now as f64) < few {
        out.folds.push(g.id);
    } else if g.kind.lives != LivesOn::Study && ((g.heads() as f64) < ctx.given(&OWN_PURSE) || g.should_be_called() != g.kind.born) {
        out.near.push(g.id);
    }
}

/// What time leaves in a body. Tobacco goes to the lungs of those who smoke it, and is felt there a generation later. Kilograms a
/// year for each grown person, first over some years, and then again over as many.
fn wears(ctx: &Ctx, g: &mut Group, years: f64) {
    let now = std::mem::take(&mut g.sums.smokes) as f64 / years.max(1e-3) / (g.grown_ups() as f64).max(1.0);
    let steps = ctx.given(&TOBACCO_YEARS) / 2.0 / years.max(1e-3);
    // And those who came from the country meet by and by what goes about in the town.
    g.means.fresh *= (1.0 - (years / ctx.given(&SEASONING_YEARS)).min(1.0)) as f32;
    let first = g.means.smoked[0] as f64;
    Group::glide(&mut g.means.smoked[1], first, steps);
    Group::glide(&mut g.means.smoked[0], now, steps);
}

/// Those who leave home on one day, of one year of birth and one trade.
///
/// Whoever can live by his own work goes when it covers a room and a living, and stays longer where
/// rooms are dear. Whoever marries goes to set up a home. They join whoever lives by the same work
/// and is of their age, here or in the town that promises them more.
fn leave_home(ctx: &Ctx, town: &mut Town, g: &mut Group, years: f64, out: &mut Out) {
    let alone = (town.bare_goods(ctx) * ctx.given(&PLAIN_LIVING) + town.shelf.rent.a_year().0).max(1e-9);
    let luck = ctx.luck(g.key, "leave home");
    let grown = g.grown_ups();
    let heads = g.heads().max(1);
    let mut kids = std::mem::take(&mut g.kids);
    let farm = if g.kind.lives == LivesOn::Land && g.kind.trade.is_none() { crate::farms::heirs(ctx, g, &kids) } else { 0.0 };
    // Where the young of this family would go with each trade. Looked up once.
    let mut elsewhere: Vec<(TradeId, Option<(TownId, f64)>)> = Vec::new();
    for (i, k) in kids.iter_mut().enumerate() {
        let i = i as i64;
        let age = ctx.age(k.born);
        if age < ctx.given(&TAKES_UP_AT) {
            continue;
        }
        let (Some(trade), true) = (k.trade.or(g.habits.other), age >= g.habits.school_to as f64) else { continue };
        let t = ctx.kit.trade(trade);
        let done = if t.work > 0.0 { (k.learnt as f64 / t.work).clamp(0.0, 1.0) } else { 1.0 };
        let pay = town.trades[trade.index()].pay;
        let ready = couples::means_of_young(ctx, town, g, trade, done);
        let mut went = [0u32; 2];
        let mut wed = 0;
        for sex in [WOMEN, MEN] {
            // A girl goes into service, where bed and board are the larger part of her wage.
            let covers = f64::max(pay[sex], ctx.given(&IN_SERVICE) * pay[MEN]) * working::grade(ctx, done) / alone;
            let own = ctx.given(&LEAVES_HOME) * maths::ease(12.0, 20.0, age) * covers * covers / (1.0 + covers * covers);
            // Men marry some two years later than women. Nobody whose parents are gone has a home to
            // stay in.
            let marries = Ages::at(&ctx.ages.weds, if sex == MEN { age - 2.0 } else { age }) * ready * town.matches[sex];
            let a_year = own + marries + if grown == 0 { 4.0 } else { 0.0 };
            let share = a_year * years / (1.0 + a_year * years);
            went[sex] = whole(k.n[sex] as f64 * share, luck.nth(2 * i + sex as i64)).min(k.n[sex]);
            k.n[sex] -= went[sex];
            if sex == WOMEN && a_year > 0.0 { wed = whole(went[sex] as f64 * marries / a_year, luck.nth(5000 + i)).min(went[sex]); }
        }
        let n = went[0] + went[1];
        if n == 0 {
            continue;
        }
        town.counted.add(Turn::Wed, wed as f64);
        town.married(wed as f64, wed as f64 * age);
        let (lives, trade) = learning::lives_like(ctx, town, g.kind, trade, g.sums.income, grown, farm, luck.nth(100 + i));
        g.sent_out(trade, n);
        // Whoever goes away for good goes on this day more than on any other.
        let far = trade.and_then(|t| {
            let found = match elsewhere.iter().find(|e| e.0 == t) {
                Some(e) => e.1,
                None => {
                    let found = moving::for_the_young(ctx, town, g, t);
                    elsewhere.push((t, found));
                    found
                }
            };
            let (to, pull) = found?;
            let likely = ctx.given(&SETS_OUT) * pull / (1.0 + 0.5 * pull);
            Some((to, [WOMEN, MEN].map(|sex| luck.why("goes far").nth(2 * i + sex as i64).how_many(went[sex] as u64, likely.min(1.0)) as u32)))
        });
        let (to, away) = far.unwrap_or((g.kind.town, [0; 2]));
        // Couples go together, those who leave and those who stay.
        let mut stay = Cell { born: k.born, n: went, wed, widows: 0 };
        let went_wed = stay.less_women(away[WOMEN], luck.nth(7000 + i))[0];
        stay.n[MEN] -= away[MEN];
        for (cell, to) in [(stay, g.kind.town), (Cell { born: k.born, n: away, wed: went_wed, widows: 0 }, to)] {
            let m = cell.n[0] + cell.n[1];
            if m == 0 { continue; }
            // It takes a little of the family's coin along, a bed and a pot.
            let part = m as f64 / heads as f64 * ctx.given(&DOWRY);
            let coin = g.sums.last_coin.at_least_none().share(part);
            g.sums.last_coin -= coin;
            // And its portion of the farm: a field and a cow if it farms here too, coin for them if it does not.
            let (paid, ground) = crate::farms::portion(ctx, g, part, lives == LivesOn::Land && trade.is_none() && to == g.kind.town);
            let coin = coin + paid;
            // And whoever sets up a farm his part of the bread in the house, for he has no corn of his own before the next harvest. Without it
            // the young farmers of new land starved beside free ground, which nobody goes out to clear who has nothing to eat until it bears.
            let goods = if lives == LivesOn::Land && trade.is_none() { bread_of(ctx, g, m as f64 / heads as f64) } else { Vec::new() };
            // They reckon with what their work is said to pay, by what is told of the town at home, until they have been paid.
            let said = if to == g.kind.town { pay } else { trade.and_then(|t| ctx.heard(town.id, g.kind.lives, to)?.pay.get(t.index()).copied()).unwrap_or(pay) };
            let mut income = [0.0; 5];
            if trade.is_some() {
                income[WAGES] = ((cell.n[WOMEN] as f64 * said[WOMEN] + cell.n[MEN] as f64 * said[MEN]) * working::grade(ctx, done)) as f32;
            }
            out.passes.push(Pass {
                from: g.id,
                to: Kind { town: to, lives, trade, born: decade(k.born) },
                grown: vec![cell],
                kids: Vec::new(),
                skill: if trade == k.trade { done as f32 } else { 0.0 },
                learnt: learning::knows(ctx, town, trade),
                school: k.school,
                childhood: g.means.life,
                coin,
                goods,
                deals: Vec::new(),
                houses: Vec::new(),
                homes: Vec::new(),
                ground,
                income,
                rent: 0.0,
                why: PassWhy::LeftHome,
            });
        }
    }
    g.kids = kids;
}

/// So large a part of what lies in the house of a group to eat and keeps.
fn bread_of(ctx: &Ctx, g: &Group, part: f64) -> Vec<(GoodId, Amount)> {
    let Some(store) = g.store else { return Vec::new() };
    let eaten = |good: GoodId| ctx.kit.place(good).map(|h| &ctx.kit.goods[h]).is_some_and(|k| !k.fresh && k.lasts <= 0.0 && k.serves.iter().any(|s| Some(s.0) == ctx.kit.food));
    ctx.look.books.store(store).goods.iter().filter(|(good, _)| eaten(*good)).map(|(good, n)| (*good, n.share(part))).filter(|x| x.1.is_some()).collect()
}
