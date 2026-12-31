//! What people die of.
//!
//! At every age there is a likelihood of dying in the best conditions of 1750: well fed, warm, in
//! open country. It has three parts, one for being small, one for being alive at all and one for being
//! old, and medicine takes something off each of them ([`crate::cures`]). What a hard life adds is
//! counted cause by cause, each as a share on top of that, because each is taken away by something
//! of its own:
//!
//! | | goes with |
//! |---|---|
//! | thin food, cold | a better purse |
//! | other people's sickness | room, in the street and in the house; knowing why |
//! | foul water | mains and drains, and only the two together; a clean house |
//! | coal smoke over a town | other fires |
//! | what goes about ([`crate::sickness`]) | vaccines, food, clean water, each its own |
//! | tobacco | less tobacco, a generation later |
//! | childbed ([`crate::couples`]) | somebody who knows how to help |
//! | work in mines and on ships | another trade |
//! | hunger itself | bread |
//! | no roof in the frost ([`crate::roofs`]) | a house |
//!
//! So every death can be put down to its cause as far as the cause made it likelier, and the card of a
//! town can say why people die there.

use crate::given::*;
use crate::group::{Group, MEN, WOMEN, whole};
use crate::town::{Ages, Cause, Ctx, Town};
use crate::{cures, hours, sickness, using};
use base::*;
use board::BORN_WITHIN;

/// What a hard life can add, in the order of [`Danger::adds`].
const ADDS: [Cause; 7] = [Cause::Thin, Cause::Cold, Cause::Crowd, Cause::Water, Cause::Smoke, Cause::Fever, Cause::Tobacco];

/// The dangers a group lives with, beside those of its age.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Danger {
    /// What medicine and care have left of the dangers of being small, of being alive and of being old.
    pub base: [f64; 3],
    /// What each cause adds to those three, as a share.
    pub adds: [[f64; 3]; ADDS.len()],
    /// Hunger itself, a year, for somebody of twenty-five; and the frost, for those who sleep in the open.
    pub starving: f64,
    pub freezing: f64,
    /// Killed at work in a year, of the women and of the men of an age to work.
    pub work: [f64; 2],
}

impl Danger {
    /// How much likelier than in the best conditions of 1750 the small, the grown and the old die.
    pub fn times(&self) -> [f64; 3] { std::array::from_fn(|k| self.base[k] * (1.0 + self.adds.iter().map(|a| a[k]).sum::<f64>())) }
    /// The same, with hunger as the fourth: what a town remembers.
    pub fn usual(&self) -> [f64; 4] {
        let [a, b, c] = self.times();
        [a, b, c, self.starving + self.freezing]
    }
}

/// How much of a town's air, streets and markets somebody of this group meets: all of it in the town
/// itself, and little in its villages.
pub(crate) fn in_town(ctx: &Ctx, g: &Group) -> f64 { maths::lerp(ctx.given(&COUNTRY_MEETS), 1.0, (g.means.inside as f64).clamp(0.0, 1.0)) }

/// Of the harm that foul water does in a town, what is left here. A main without drains fills the
/// cellars, and drains without water stand still: only the two together take it away.
pub(crate) fn foul(town: &Town) -> f64 { 1.0 - (town.water * town.times.water_clean * town.drains).clamp(0.0, 1.0) }

pub(crate) fn dangers(ctx: &Ctx, town: &Town, g: &Group) -> Danger {
    let times = &town.times;
    let kit = ctx.kit;
    // Food. Well fed is a good deal more than not starving.
    let fed = g.means.body as f64;
    let thin = ctx.given(&THIN) * ((ctx.given(&WELL_FED) - using::nourished(ctx, g)) / (ctx.given(&WELL_FED) - 1.0)).clamp(0.0, 1.0);
    // A body that has a little too little gives way slowly, and one that has half of what it needs is
    // dead within the year.
    let starving = ctx.given(&HUNGER_KILLS) * maths::pow((1.0 - fed).max(0.0), ctx.given(&HUNGER_BITES));
    // Warmth: less than twice the least a body can bear.
    let cold = match kit.warmth {
        Some(w) if kit.wants[w].least > 0.0 && g.sums.wants[w].heads > 0.0 => {
            let had = g.sums.wants[w].had as f64 / (kit.wants[w].least * g.sums.wants[w].heads as f64);
            ctx.given(&COLD_KILLS) * (1.0 - had / 2.0).clamp(0.0, 1.0)
        }
        _ => 0.0,
    };
    // The town: what its streets and its rooms do together was fitted to English towns, and shared
    // out among its three causes.
    let street = in_town(ctx, g) * town.crowd / (town.crowd + ctx.given(&CROWDED));
    // Nobody lies closer than people can lie: who finds no place in a room is not in it.
    let to_a_room = g.heads() as f64 / (g.sums.rooms as f64).max(g.heads() as f64 / ctx.given(&LIE_IN_A_ROOM)).max(1e-6);
    let room = (to_a_room - 1.0).max(0.0) / (to_a_room + 2.0);
    let (kills, by_water, by_smoke) = (ctx.given(&CROWDING_KILLS), ctx.given(&WATER_PART), ctx.given(&SMOKE_PART));
    // Whoever washes and sweeps keeps a part of the street's sicknesses and of its water outside the door.
    let dirt = hours::lets_in(ctx, g);
    let crowd = kills * (street * dirt * (1.0 - by_water - by_smoke) + ctx.given(&ROOM_CROWDS) * room) * times.crowding;
    let water = kills * street * dirt * by_water * foul(town) * times.crowding;
    // At the smoke of an English town of the 1850s it does its part of the harm of a street of that
    // time, which was about half as bad as a street can be. Twice as much smoke is not twice as bad.
    let soot = town.smoke / ctx.given(&SMOKE_USUAL);
    let smoke = kills * in_town(ctx, g) * by_smoke * soot / (1.0 + soot);
    let fevers = sickness::kills(ctx, town, g);
    let tobacco = ctx.given(&TOBACCO_KILLS) * g.means.smoked[1] as f64 * times.inhaled;

    let (thin_grown, grown, old) = (ctx.given(&THIN_GROWN), ctx.given(&GROWN_FEEL), ctx.given(&OLD_FEEL));
    let town_harm = |n: f64| [n, grown * n, old * n];
    // Hours of a nurse or a doctor, times what they know: somebody who feeds the sick and turns them
    // over saves few. What they give, and everything that is swallowed, stands with the cures.
    let hours = cures::hours_of_care(ctx, g);
    let care = 1.0 - times.care_saves * hours / (hours + ctx.given(&CARE_HOURS));
    let healed = cures::leaves(ctx, town, g);
    Danger {
        base: [times.young * healed[0] * care, times.grown * healed[1] * care, times.old * healed[2] * care],
        adds: [[thin, thin_grown * thin, thin], [cold, 0.0, cold], town_harm(crowd), town_harm(water), town_harm(smoke), fevers, [0.0, tobacco, tobacco]],
        starving,
        freezing: crate::roofs::freezes(ctx, town, g),
        work: at_work(ctx, town, g),
    }
}

/// Killed at work in a year, of the women and of the men who are of an age to work, by the hours
/// they give to each trade.
fn at_work(ctx: &Ctx, town: &Town, g: &Group) -> [f64; 2] {
    let day = town.times.day_hours.max(1.0);
    let [women, men] = [g.women() as f64, g.men() as f64];
    if women + men <= 0.0 { return [0.0; 2]; }
    let usual = ctx.given(&WORK_KILLS);
    let mut dead = [0.0; 2];
    let mut add = |hours: f64, a_year: f64, own: bool| {
        // By custom few trades let women in, and those who are not in them are not killed by them.
        let w = women * if own { g.means.learnt[WOMEN] as f64 } else { 1.0 };
        let m = men * if own { g.means.learnt[MEN] as f64 } else { 1.0 };
        let all = (w + m).max(1e-9);
        dead[WOMEN] += hours / day * a_year * w / all;
        dead[MEN] += hours / day * a_year * m / all;
    };
    for j in &g.holds.jobs {
        let k = ctx.kit.trade(j.trade);
        add(j.hours as f64, k.killed.unwrap_or(usual) * town.safe[j.trade.index()], Some(j.trade) == g.kind.trade);
    }
    let own = g.at_benches() / books::WORKING_DAYS as f64 + g.in_shops().iter().sum::<f32>() as f64 + g.on_ground().iter().sum::<f64>();
    let safe = ctx.kit.common.map_or(1.0, |t| town.safe[t.index()]);
    add(own, usual * safe, false);
    [dead[WOMEN] / women.max(1.0), dead[MEN] / men.max(1.0)]
}

/// The ages between which people are at work, for those who are killed there.
const AT_WORK: std::ops::Range<f64> = 15.0..68.0;

/// Likelihood of dying within a year at an age, as a rate.
fn rate(ages: &Ages, age: f64, d: &[f64; 4]) -> f64 {
    Ages::at(&ages.young, age) * d[0] + ages.grown * d[1] + Ages::at(&ages.old, age) * d[2] + d[3] * Ages::at(&ages.weak, age)
}

/// The same cause by cause, in the order of [`Cause`].
fn by_cause(ages: &Ages, age: f64, sex: usize, d: &Danger) -> [f64; Cause::ALL] {
    let of_age = [Ages::at(&ages.young, age), ages.grown, Ages::at(&ages.old, age)];
    let base: [f64; 3] = std::array::from_fn(|k| of_age[k] * d.base[k]);
    let mut out = [0.0; Cause::ALL];
    (out[Cause::Small as usize], out[Cause::Sickness as usize], out[Cause::Age as usize]) = (base[0], base[1], base[2]);
    for (cause, add) in ADDS.iter().zip(&d.adds) { out[*cause as usize] += base.iter().zip(add).map(|(b, a)| b * a).sum::<f64>(); }
    out[Cause::Hunger as usize] = d.starving * Ages::at(&ages.weak, age);
    out[Cause::NoRoof as usize] = d.freezing * Ages::at(&ages.weak, age);
    if AT_WORK.contains(&age) { out[Cause::Work as usize] = d.work[sex]; }
    out
}

pub(crate) fn deaths(ctx: &Ctx, town: &mut Town, g: &mut Group, years: f64) {
    let mut danger = dangers(ctx, town, g);
    // Of the nights without a roof all are counted, and not those of today alone.
    danger.freezing = std::mem::take(&mut g.means.froze) as f64 / years.max(1.0e-6);
    // The town's usual dangers, for the length of a life here.
    let usual = danger.usual();
    // Whoever has too little to burn dies of it when it is cold: as much in each season as that season asks for fire, and over the year what the sum says.
    let season = ctx.kit.warmth.and_then(|w| town.shelf.aisles.get(w)).map_or(1.0, |a| a.season);
    for (_, add) in ADDS.iter().zip(&mut danger.adds).filter(|(of, _)| matches!(of, Cause::Cold)) { *add = add.map(|x| x * season); }
    let luck = ctx.luck(g.key, "death");
    let mut of = [0.0; Cause::ALL];
    // How many of so many of one age and sex die.
    let mut dead = |n: u32, born: i16, sex: usize, luck: Chance| {
        let risks = by_cause(ctx.ages, ctx.age(born), sex, &danger);
        let risk = risks.iter().sum::<f64>() * years;
        // Never more than there are, however long it has been.
        let gone = whole(n as f64 * risk / (1.0 + risk), luck).min(n);
        if gone > 0 { for (all, r) in of.iter_mut().zip(risks) { *all += gone as f64 * r * years / risk; } }
        gone
    };
    let men = g.men();
    let mut husbands = 0;
    for (i, c) in g.grown.iter_mut().enumerate() {
        let gone = [WOMEN, MEN].map(|sex| dead(c.n[sex], c.born, sex, luck.nth(2 * i as i64 + sex as i64)));
        c.less_women(gone[WOMEN], luck.nth(i as i64));
        c.n[MEN] -= gone[MEN];
        husbands += gone[MEN];
    }
    for (i, k) in g.kids.iter_mut().enumerate() {
        for sex in [WOMEN, MEN] { k.n[sex] -= dead(k.n[sex], k.born, sex, luck.nth(2000 + 2 * i as i64 + sex as i64)); }
    }
    widow(g, men, husbands, luck.why("whose husband"));
    if of.iter().sum::<f64>() > 0.0 { base::toll::note("dead", g.id.0, || [g.means.body as f64].into_iter().chain(of).collect()); }
    for (n, cause) in of.into_iter().zip(Cause::EACH) { town.dies(cause, n, g.means.inside as f64, ctx.given(&COUNTRY_MEETS)); }
    let weight = (g.heads() as f64 / town.face.people.max(1.0)).min(1.0);
    for (r, d) in town.risk.iter_mut().zip(usual) { *r += (d - *r) * weight * 0.5; }
}

/// So many of the men of a group have died, and as many of them as were married leave a widow.
fn widow(g: &mut Group, men: u32, dead: u32, luck: Chance) {
    let wed = g.wed();
    if dead == 0 || wed == 0 || men == 0 { return; }
    let mut left = whole(dead as f64 * (wed as f64 / men as f64).min(1.0), luck.nth(0)).min(wed);
    // The older sooner: their husbands were older too.
    let weights: Vec<f64> = g.grown.iter().map(|c| c.wed as f64 * (1.0 + 0.05 * ((g.kind.born + BORN_WITHIN) as f64 - c.born as f64).max(0.0))).collect();
    let all: f64 = weights.iter().sum();
    let many = left;
    for (i, (c, w)) in g.grown.iter_mut().zip(weights).enumerate() {
        let n = whole(many as f64 * w / all, luck.nth(1 + i as i64)).min(c.wed).min(left);
        (c.wed, c.widows, left) = (c.wed - n, c.widows + n, left - n);
    }
    for c in &mut g.grown {
        let n = left.min(c.wed);
        (c.wed, c.widows, left) = (c.wed - n, c.widows + n, left - n);
    }
}

/// Years somebody born today would live if everything stayed as it is.
pub(crate) fn lives_to(ctx: &Ctx, danger: [f64; 4]) -> f64 {
    let (mut alive, mut years) = (1.0, 0.0);
    for age in 0..ctx.ages.young.len() {
        let risk = rate(ctx.ages, age as f64, &danger);
        let next = alive * (1.0 - risk / (1.0 + 0.5 * risk)).max(0.0);
        years += 0.5 * (alive + next);
        alive = next;
    }
    years
}

/// The share of children who live to be fifteen.
pub(crate) fn grow_up(ctx: &Ctx, danger: &Danger) -> f64 {
    let d = danger.usual();
    let risk: f64 = (0..15).map(|age| rate(ctx.ages, age as f64, &d)).sum();
    maths::exp(-risk)
}
