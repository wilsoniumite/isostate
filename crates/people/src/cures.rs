//! What keeps people alive beside food, warmth and clean water: cures, and whoever gives them.
//!
//! A cure in a book heals nobody. Each effect of an idea that lowers deaths says by which good it
//! reaches people (`of`, in `facts/ideas/health.toml`), and it does so as far as a group has had
//! that good: a needle and somebody to put it in, an hour of a nurse, an hour in a hospital. So a
//! town may have heard of penicillin for ten years and bury its children all the same, because
//! nobody near makes any, or because it cannot pay for it.
//!
//! Two kinds of good heal, and they are bought in two ways:
//!
//! * **hours** of a doctor, a nurse or a ward stand in for one another and serve the want for care
//!   like any other good on the shelf;
//! * **cures** ([`facts::Cure`]): nobody has a use for more of one than he needs, and none
//!   stands in for a nurse. A home buys what it needs of each for as long as that is worth its
//!   price ([`wanted`]).

use crate::given::*;
use crate::group::Group;
use crate::kit::Kit;
use crate::shelf::Steps;
use crate::town::{Ctx, Town};
use base::*;
use serde::{Deserialize, Serialize};

const WEEK: f64 = 7.0 / 365.0;

/// How much of one good that heals a group has had: measures a year for each of its people,
/// slowly, and measures since the last week was added up.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Healed {
    pub had: f32,
    pub since: f32,
}

/// The young, the grown, the old, and births: what is left of each when all of a cure is had.
pub(crate) type Leaves = [f64; 4];
const WHAT: [&str; 4] = ["deaths.young", "deaths.grown", "deaths.old", "births"];

/// What every good that heals does here, by what is known in the town. Looked up once a week.
pub(crate) fn known(ctx: &Ctx, town: TownId) -> Vec<Leaves> {
    let e = &ctx.look.board.effects;
    let all = WHAT.map(|what| e.times(Some(town), what, None).max(1e-9));
    let of = |h: &u16| {
        let name = &ctx.look.facts.goods[ctx.kit.goods[*h as usize].good].name;
        std::array::from_fn(|n| e.times(Some(town), WHAT[n], Some(name)) / all[n])
    };
    ctx.kit.heals.iter().map(of).collect()
}

/// Of so much and enough, how many of those who need it have had it. The first doses go to the
/// sickest, and the last to people who hardly needed them: with enough for all, nineteen in twenty
/// have it who should.
fn reached(had: f64, enough: f64) -> f64 { if enough > 0.0 { 1.0 - maths::exp(-3.0 * had / enough) } else { 0.0 } }

/// How far one good reaches the people of a group, 0 to 1.
pub(crate) fn reach(ctx: &Ctx, g: &Group, heal: usize) -> f64 {
    let had = |n: usize| g.healed.get(n).map_or(0.0, |h| h.had as f64);
    let k = &ctx.kit.goods[ctx.kit.heals[heal] as usize];
    match &k.cure {
        // An hour of somebody. What is done at home and what is done on a ward do not help out
        // for each other: a visit sets no leg.
        None => reached(had(heal), ctx.given(&HEALED_BY_HOURS)),
        Some(c) => {
            let given = c.by.map_or(1.0, |a_head| {
                // Whoever gives it does so at home or on a ward.
                let hands: f64 = (0..ctx.kit.heals.len()).filter(|n| ctx.kit.goods[ctx.kit.heals[*n] as usize].cure.is_none()).map(had).sum();
                reached(hands, a_head)
            });
            reached(had(heal), c.a_head) * given
        }
    }
}

/// What the cures a group has leave of the deaths and births that it would have without.
pub(crate) fn leaves(ctx: &Ctx, town: &Town, g: &Group) -> Leaves {
    let mut out = [1.0; 4];
    for (n, does) in town.cures.iter().enumerate() {
        if *does == [1.0; 4] { continue; }
        let reach = reach(ctx, g, n);
        for (all, left) in out.iter_mut().zip(does) { *all *= 1.0 - reach * (1.0 - left); }
    }
    out
}

/// Hours of a nurse, a doctor or a helper a year for each person, as hours of a nurse.
pub(crate) fn hours_of_care(ctx: &Ctx, g: &Group) -> f64 {
    let kit = ctx.kit;
    kit.heals.iter().zip(&g.healed).filter(|(h, _)| kit.goods[**h as usize].cure.is_none()).map(|(h, had)| had.had as f64 * kit.goods[*h as usize].heals_by).sum()
}

/// How much of a cure a group takes home at each of four prices.
///
/// It would like as much as everybody in it needs, and buys the part of that which the want for
/// care would fill at such a price if there were nothing else: all of what is cheap for what it
/// does, and little of what is dear beside bread.
pub(crate) fn wanted(ctx: &Ctx, g: &Group, h: usize, steps: &Steps, every_years: f64, have: f64) -> [f64; 4] {
    let k = &ctx.kit.goods[h];
    let (Some(c), Some(w)) = (&k.cure, ctx.kit.care) else { return [0.0; 4] };
    let want = &ctx.kit.wants[w];
    let need = c.a_head * g.wants[w].heads as f64;
    let mut take = [0.0; 4];
    for (n, take) in take.iter_mut().enumerate() {
        let a_unit = if k.lasts > 0.0 { steps.price[n] * (1.0 / k.lasts + ctx.given(&cost::WAITING)) } else { steps.price[n] } / k.heals_by.max(1e-12);
        let wish = need * want.share(g.ln_worth + maths::ln(a_unit.max(1e-12)) + want.scale);
        *take = steps.memory
            * if k.lasts > 0.0 {
                let gap = wish - have;
                (have * every_years / k.lasts + if gap > 0.0 { gap * (every_years / ctx.given(&COMES_ROUND_YEARS)).min(1.0) } else { gap }).max(0.0)
            } else {
                // What is used until the next errand, and a box of it in the cupboard.
                (2.0 * wish * every_years - have).max(0.0)
            };
    }
    // More at a lower price, always.
    for n in 1..4 { take[n] = f64::max(take[n], take[n - 1]); }
    take
}

/// Once a week: what is taken out of the cupboard, and how much of everything a group has had by
/// now. `stock` and `taken` are what lies in the house and what is used of it this week.
pub(crate) fn week(ctx: &Ctx, g: &mut Group, stock: &[f64], taken: &mut [f64]) {
    let kit = ctx.kit;
    let people = (g.heads() as f64).max(1.0);
    let heads = kit.care.map_or(people, |w| g.wants[w].heads as f64);
    g.healed.resize(kit.heals.len(), Healed::default());
    for (h, healed) in kit.heals.iter().zip(&mut g.healed) {
        let h = *h as usize;
        let k = &kit.goods[h];
        let mut keeps = ctx.given(&CARE_LASTS);
        if let Some(c) = &k.cure {
            keeps = c.keeps;
            if k.lasts > 0.0 {
                healed.had = (stock[h] / people) as f32;
                continue;
            }
            let used = stock[h].min(c.a_head * heads * WEEK);
            taken[h] += used;
            healed.since += used as f32;
        }
        let now = std::mem::take(&mut healed.since) as f64 / people / WEEK;
        Group::glide(&mut healed.had, now, keeps / WEEK);
    }
}

/// Whoever joins a group brings along what they have had.
pub(crate) fn blend(mine: &mut Vec<Healed>, theirs: &[Healed], part: f32) {
    if mine.len() < theirs.len() { mine.resize(theirs.len(), Healed::default()); }
    for (n, m) in mine.iter_mut().enumerate() {
        let had = theirs.get(n).map_or(0.0, |t| t.had);
        m.had += (had - m.had) * part;
    }
}

/// Of the people of a town, how many each good that heals reaches: for the card and the fevers.
pub(crate) fn reach_in(ctx: &Ctx, groups: &[Group]) -> Vec<f64> {
    let heads: f64 = groups.iter().map(|g| g.heads() as f64).sum::<f64>().max(1.0);
    (0..ctx.kit.heals.len()).map(|n| groups.iter().map(|g| reach(ctx, g, n) * g.heads() as f64).sum::<f64>() / heads).collect()
}

/// Whether anything that heals is for this good, by its place in [`Kit::goods`].
pub(crate) fn place(kit: &Kit, good: GoodId) -> Option<usize> { kit.place(good).and_then(|h| kit.heals.iter().position(|x| *x as usize == h)) }
