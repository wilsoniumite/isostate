//! Who lives with whom, and how many children they have.
//!
//! **First who marries, and when.** A young woman and a young man set up a home of their own when
//! two people's work, or ground of their own, would keep it about as well as they have lived so
//! far ([`means`]). Where a home is easily kept most of them marry in their early twenties and hardly
//! anybody stays alone; where it is not they wait, and some wait for ever. Whoever has outlived a
//! husband or a wife looks round in the same way, the young ones soon and the old seldom.
//!
//! **Then children come as they come**, by the age of the mother ([`Ages::natural`]). Nobody counts
//! them. So as long as nothing else is thought of, births answer good and bad times slowly, through
//! the couples there are: this is what moved them in England from 1680 to 1820.
//!
//! **Until people plan their families.** Once a town knows how, those begin to who would have more
//! than they want ([`plan`]), and from couple to couple it spreads. What they want follows from how
//! they live beside how they grew up, from whether there is work and land, and from what a child
//! costs: what it eats, wears and learns, its bed, and the pay its mother goes without. How long the
//! children stay at school and how many there are is one choice, out of one purse. Whoever plans has as
//! many as will leave him the number he wants, by what parents have seen of children dying.
//!
//! **A hungry body bears no child**, and in a bad year couples wait. Most of those children come in
//! the two years after it.

use crate::given::*;
use crate::group::{Cell, Group, Kid, MEN, WOMEN, whole};
use crate::kit::{FIRST, HIGH_SCHOOL};
use crate::town::{Ages, Cause, Ctx, Town, Turn};
use crate::{cures, dying, learning, working};
use base::*;
use board::LivesOn;

/// How a home that has so many pounds a year stands beside one that people set up in the
/// ordinary run of things: 1 is that, and nobody marries where it is nought.
///
/// **What is ordinary** a country says itself. How readily people marry was read of England about 1700, where
/// they set up house when they could live as couples round them did, and so they do here. An ordinary
/// home is the one that couples have in the first year ([`ordinary`]), in a year as poor as 1750 or as rich as 1990:
/// but for some decades after 1800 and the 1950s and 1960s English women have married at 24 and later ever since
/// 1550, whatever a home had (Cambridge Group 2024, campop.geog.cam.ac.uk, What age did people marry). Whoever comes
/// to live better or worse than that afterwards marries sooner or later. Held against one figure for all countries, 1.3 bare
/// livings, everybody here was rich, and married twice as readily as those of whom it was read.
///
/// Below an ordinary home every pound tells. Far above it nobody waits for a pound more, and what is
/// left is whether one lives better or worse than at home, and whether there is land. What the pounds buy goes by the cost of
/// living, rent and all, and not by the cheapest loaf of the week (treaty 37). Where nothing was ever
/// for sale nobody can tell, and people do as they always did.
fn stands(ctx: &Ctx, town: &Town, has: f64, better: f64) -> f64 {
    stands_by(ctx, town, has, better).into_iter().product()
}
/// The same by what it comes of: the home, the hope to live better than their parents, and free land.
fn stands_by(ctx: &Ctx, town: &Town, has: f64, better: f64) -> [f64; 3] {
    let usual = ctx.look.board.measure.home;
    let Some(lives) = town.living.buys(has, ctx.given(&HOME_EATS)).filter(|_| usual > 0.0) else { return [1.0; 3] };
    let r = lives / usual;
    [2.0 * r * r / (1.0 + r * r), maths::pow(better, ctx.given(&HOPE_BENDS)), 1.0 + ctx.given(&LAND_CALLS) * farm(ctx, town)]
}

/// Bare livings that the couples of some groups have, by which a home counts as ordinary: the logarithm of it added up over the couples, and how many
/// they are. By ratio, since that is how a home is held against another: whoever has twice as much is as much readier
/// to marry than the middle one as whoever has half is slower ([`stands`]).
pub(crate) fn ordinary(ctx: &Ctx, town: &Town, groups: &[Group]) -> (f64, f64) {
    groups.iter().filter(|g| g.kind.lives != LivesOn::Study).filter_map(|g| Some((g.wed() as f64, town.living.buys(a_home_has(ctx, town, g), ctx.given(&HOME_EATS)).filter(|l| *l > 0.0)?))).fold((0.0, 0.0), |(sum, all), (n, lives)| (sum + n * maths::ln(lives), all + n))
}

/// How free land calls the young to it: as far as a farm there would feed those who begin it.
pub(crate) fn farm(ctx: &Ctx, town: &Town) -> f64 { town.land.place * (town.land.hour / working::common_hour(ctx, town).max(1e-12)).min(1.0) }

/// Pounds a year of a home that lives as this group does: what such homes here really have, ground and all, and what the
/// trade is said to pay, with the likelihood of a place in it.
fn a_home_has(ctx: &Ctx, town: &Town, g: &Group) -> f64 {
    let have = g.net() / g.homes().max(1e-6);
    match g.kind.trade {
        Some(t) => 0.5 * (have + learning::couple(ctx, town, t.index())),
        None => have,
    }
}

/// How ready the unmarried of a group are to set up a home, beside those of England about 1700.
pub(crate) fn means(ctx: &Ctx, town: &Town, g: &Group) -> f64 { stands(ctx, town, a_home_has(ctx, town, g), g.better()) }
pub(crate) fn why_ready(ctx: &Ctx, town: &Town, g: &Group) -> [f64; 3] { stands_by(ctx, town, a_home_has(ctx, town, g), g.better()) }

/// The same for children who still live at home, by the trade they know. They cannot live on what
/// their parents have.
pub(crate) fn means_of_young(ctx: &Ctx, town: &Town, g: &Group, trade: TradeId, done: f64) -> f64 {
    stands(ctx, town, learning::couple(ctx, town, trade.index()) * working::grade(ctx, done), g.better())
}

/// How likely somebody finds a match, beside a town with as many single men as single women: for
/// women and for men. Worked out once a week from who lives in the town.
pub(crate) fn matches(ctx: &Ctx, groups: &[Group]) -> [f64; 2] {
    let of_age = |born: i16| (18.0..50.0).contains(&ctx.age(born));
    let (mut women, mut men) = (0.0f64, 0.0f64);
    for g in groups.iter().filter(|g| g.kind.lives != LivesOn::Study) {
        let (mut all, mut wed) = (0.0, 0.0);
        for c in g.grown.iter().filter(|c| of_age(c.born)) {
            women += (c.n[WOMEN] - c.wed) as f64;
            all += c.n[MEN] as f64;
            wed += c.wed as f64;
        }
        men += f64::max(all - wed, 0.0);
        for k in g.kids.iter().filter(|k| of_age(k.born)) {
            women += k.n[WOMEN] as f64;
            men += k.n[MEN] as f64;
        }
    }
    let all = women + men;
    if all <= 0.0 { [1.0; 2] } else { [2.0 * men / all, 2.0 * women / all] }
}

/// The unmarried of a group look for a husband or a wife.
pub(crate) fn wed(ctx: &Ctx, town: &mut Town, g: &mut Group, years: f64) {
    if g.kind.lives == LivesOn::Study { return; }
    let ready = means(ctx, town, g) * town.matches[WOMEN] * years;
    let luck = ctx.luck(g.key, "wed");
    let men: u32 = g.men();
    let mut free = men.saturating_sub(g.wed());
    let (mut many, mut ages) = (0.0, 0.0);
    for (i, c) in g.grown.iter_mut().enumerate() {
        let age = ctx.age(c.born);
        let single = c.n[WOMEN] - c.wed - c.widows;
        for (who, n, a_year) in [(0, single, Ages::at(&ctx.ages.weds, age)), (1, c.widows, Ages::at(&ctx.ages.weds_again, age))] {
            let x = a_year * ready;
            // Of a group with no man left nobody can marry within it; the next group's men live by
            // another purse.
            let now = whole(n as f64 * x / (1.0 + x), luck.nth(2 * i as i64 + who)).min(n).min(free);
            if now == 0 { continue; }
            free -= now;
            c.wed += now;
            if who == 1 { c.widows -= now } else { (many, ages) = (many + now as f64, ages + now as f64 * age) }
            town.counted.add(Turn::Wed, now as f64);
        }
    }
    town.married(many, ages);
}

/// Of the women of an old country, those who live with a man on the first day, and those who have
/// outlived one: by age, as it comes of the usual marriages and deaths of the time. `own_home` says
/// which part of an age has a household of its own.
pub(crate) fn as_ever(ctx: &Ctx, g: &mut Group, own_home: impl Fn(f64) -> f64) {
    let luck = ctx.look.chance.who(g.key).why("who had married");
    let mut men = g.men();
    for (i, c) in g.grown.iter_mut().enumerate() {
        let age = ctx.age(c.born);
        let [wed, widows] = ctx.ages.lived.get(age as usize).copied().unwrap_or([0.0; 2]);
        let of = 1.0 / own_home(age).max(1e-3);
        let n = c.n[WOMEN];
        c.wed = whole(n as f64 * (wed * of).min(1.0), luck.nth(2 * i as i64)).min(n).min(men);
        men -= c.wed;
        c.widows = whole(n as f64 * (widows * of).min(1.0), luck.nth(2 * i as i64 + 1)).min(n - c.wed);
    }
}

// ---------------------------------------------------------------- what a child costs

/// What a child costs a couple over the years in which it grows up, as a share of what they have.
/// `school_to` is the age to which it stays at school.
pub(crate) fn child_costs(ctx: &Ctx, town: &Town, g: &Group, school_to: f64) -> f64 {
    let has = (g.net() / g.homes().max(1e-6)).max(1e-9);
    let shelf = &town.shelf;
    // It lives as its parents do, on the smaller part of what one of them has. The rich give a child
    // less of that than the poor can: what a child costs grew with the root of what its parents had.
    let near = if town.face.life > 0.0 && g.means.life > 0.0 { maths::sqrt((town.face.life / g.means.life as f64).clamp(0.1, 10.0)) } else { 1.0 };
    let keep = g.net() / crate::purse::mouths(g) * ctx.given(&CHILD_LIVES) * near;
    let bed = shelf.rent.a_year().0 * ctx.kit.room.map_or(0.0, |w| ctx.kit.wants[w].young * ctx.given(&CHILD_ROOM));
    let (from, high) = (ctx.given(&SCHOOL_FROM), ctx.given(&HIGH_FROM));
    // Months of each school, and of those the ones that somebody else pays for.
    let fees: f64 = [(FIRST, from, high), (HIGH_SCHOOL, high, GROWN)]
        .into_iter()
        .map(|(level, a, b)| {
            let years = (school_to.min(b) - a).max(0.0);
            let free = ((town.times.school_to.min(school_to).min(b) - a).max(0.0) * town.schools).min(years);
            (years - free) * ctx.given(&SCHOOL_MONTHS) * shelf.school(ctx.kit, level).unwrap_or(0.0)
        })
        .sum::<f64>()
        / GROWN;
    // What its mother goes without. At home and in the field a child is beside her while she works;
    // out for hire it is not.
    let pay = g.kind.trade.filter(|_| g.means.learnt[WOMEN] > 0.5).or(g.habits.other).map_or(0.0, |t| town.trades[t.index()].pay[WOMEN]);
    let hours = pay * ctx.given(&CHILD_HOLDS) * out_for_hire(ctx, g);
    // It earns from about ten, or from the end of school, where hands find work; and until it leaves.
    let start = school_to.max(town.times.work_from).max(9.0) as usize;
    let strong: f64 = (start..GROWN as usize).map(|a| ctx.ages.does(a as f64, 0.5)).sum();
    let earns = ctx.kit.common.map_or(0.0, |t| town.trades[t.index()].pay[MEN]) * finds_work(g) * strong / GROWN;
    // Whoever has next to nothing cannot give more for it than that.
    ((keep + bed + fees + hours - earns).max(0.0) / has).min(1.0)
}

/// The years for which parents keep a child.
pub(crate) const GROWN: f64 = 20.0;

/// Of the hands of a group, the part that is not idle: a mill town has work for its children, and a
/// country of idle hands has none.
fn finds_work(g: &Group) -> f64 {
    let able = (g.sums.able.own + g.sums.able.other) as f64;
    if able > 0.0 { (1.0 - g.idle() / able).clamp(0.0, 1.0) } else { 0.0 }
}

/// Of the hours a group works, those for hire away from the house and the field.
fn out_for_hire(ctx: &Ctx, g: &Group) -> f64 {
    let hired: f64 = g.holds.jobs.iter().filter(|j| Some(j.trade) != ctx.kit.field).map(|j| j.hours as f64).sum();
    let all = g.holds.jobs.iter().map(|j| j.hours as f64).sum::<f64>() + g.at_benches() / books::WORKING_DAYS as f64 + g.in_shops().iter().sum::<f32>() as f64 + g.on_ground().iter().sum::<f64>();
    if all > 0.0 { hired / all } else { 0.0 }
}

/// Children a couple would like to see grow up, if each cost them this share of what they have.
fn would_like(ctx: &Ctx, town: &Town, g: &Group, costs: f64) -> f64 {
    let better = maths::pow(g.better(), ctx.given(&HOPE_BENDS));
    let farm = farm(ctx, town);
    let work = 1.0 - ctx.given(&IDLE_WEIGHS) * (1.0 - finds_work(g)) * (1.0 - farm) + ctx.given(&LAND_CALLS) * farm;
    ctx.given(&CHILDREN_WISHED) * better * work * maths::exp(-costs / ctx.given(&CHILD_WEIGHS))
}

/// One way of bringing children up: how long they stay at school, what it does for each of them, and
/// pounds a year that school costs a family for each while it grows up, fees and wages not brought
/// home together.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Schooling { pub to: f64, pub gives: f64, pub costs: f64 }

/// How many children, and how long each stays at school: one choice, out of what the family can
/// spare. `ways` are the kinds of schooling there are here, the shortest first.
///
/// Those who take children as they come send them for as long as it pays and as the purse bears, with
/// as many as they have. Those who plan weigh the two against each other: a couple would sooner have
/// two who become clerks than five who become labourers, or the other way round.
pub(crate) fn plan(ctx: &Ctx, town: &Town, g: &mut Group, ways: &[Schooling], spare: f64) -> f64 {
    let homes = g.homes().max(1e-6);
    let (has, spare) = (g.net() / homes, spare / homes);
    let comes = comes_by_itself(ctx, town) * town.expected_to_live;
    let (mut taken, mut planned) = ((0.0, f64::MIN), (0.0, f64::MIN, comes, 0.0));
    for w in ways {
        let each = w.costs;
        if (comes * each <= spare || each <= 0.0) && w.gives > taken.1 { taken = (w.to, w.gives); }
        let costs = child_costs(ctx, town, g, w.to);
        let mut n = would_like(ctx, town, g, costs);
        if each > 0.0 { n = n.min(spare / each); }
        // What children are worth to people whose wish falls off so with their cost, and what is
        // made of them.
        let worth = n * (GROWN * has * ctx.given(&CHILD_WEIGHS) + w.gives);
        if worth > planned.1 { planned = (w.to, worth, n, costs); }
    }
    if planned.1 == f64::MIN {
        let costs = child_costs(ctx, town, g, g.habits.school_to as f64);
        planned = (g.habits.school_to as f64, 0.0, would_like(ctx, town, g, costs), costs);
    }
    (g.means.wish, g.means.child_costs) = (planned.2 as f32, planned.3 as f32);
    maths::lerp(taken.0, planned.0, g.means.plans as f64)
}

/// Children who are born to a woman who marries at the usual age here and lives with her husband
/// until she is past bearing, if they come as they come.
fn comes_by_itself(ctx: &Ctx, town: &Town) -> f64 { (town.wed_at as usize..50).map(|a| Ages::at(&ctx.ages.natural, a as f64)).sum() }

/// Of all the children such a woman might bear, those born to couples who plan come early: they stop
/// when they have enough.
pub(crate) fn early(age: f64) -> f64 { 1.0 - maths::ease(26.0, 42.0, age) }

// ---------------------------------------------------------------- births

/// Those who take up planning: whoever would have more than he wants asks how others do it.
fn spread(ctx: &Ctx, town: &Town, g: &mut Group, years: f64) {
    if !town.times.planned { return; }
    let comes = comes_by_itself(ctx, town) * town.expected_to_live;
    let too_many = (1.0 - g.means.wish as f64 / comes.max(1e-6)).max(0.0);
    let now = (g.means.plans as f64).max(ctx.given(&FIRST_PLANNERS));
    g.means.plans = (now + now * (1.0 - now) * ctx.given(&PLANS_SPREAD) * too_many * years).clamp(0.0, 1.0) as f32;
}

/// How many children the women of a group have in a year, by their age.
struct Bears {
    /// Of the births that would come by themselves, the part that those who plan have, and what a
    /// medicine against more of them leaves.
    part: f64,
    by_chance: f64,
    plans: f64,
    /// How far they are fit to bear any, and that together with how a bad year makes them wait.
    fit: f64,
    now: f64,
    /// What a woman without a man has beside one who has one; what ideas leave of all births.
    alone: f64,
    times: f64,
}

impl Bears {
    fn of(ctx: &Ctx, town: &Town, g: &Group) -> Bears {
        // Those who plan: so many must be born for so many to live.
        let wants = g.means.wish as f64 / town.expected_to_live.max(1e-3);
        let might: f64 = (town.wed_at as usize..50).map(|a| Ages::at(&ctx.ages.natural, a as f64) * early(a as f64)).sum();
        // A hungry body bears none, and whoever lives worse than of late waits for better days.
        let fit = maths::ease(0.0, ctx.given(&FERTILE), g.means.body as f64);
        let waits = if g.habits.grew { maths::pow((g.means.life as f64 / (g.means.usual as f64).max(0.05)).clamp(0.05, 1.5), ctx.given(&YEAR_BENDS)) } else { 1.0 };
        let by_chance = cures::leaves(ctx, town, g)[3];
        Bears { part: wants / might.max(1e-6), by_chance, plans: g.means.plans as f64, fit, now: fit * waits, alone: ctx.given(&ALONE_BEARS), times: town.times.births }
    }
    /// Births a year of the women born in one year, if they are fit and do not wait.
    fn a_year(&self, ctx: &Ctx, c: &Cell) -> f64 {
        let age = ctx.age(c.born);
        let natural = Ages::at(&ctx.ages.natural, age);
        let planned = (natural * early(age) * self.part).min(natural) * self.by_chance;
        (c.wed as f64 * maths::lerp(natural, planned, self.plans) + (c.n[WOMEN] - c.wed) as f64 * natural * self.alone * maths::lerp(1.0, self.by_chance, self.plans)) * self.times
    }
}

/// Who lives with whom in a town, and how many children they have: for the board.
pub(crate) fn told(ctx: &Ctx, town: &Town, groups: &[Group]) -> board::HomesLine {
    // By age: women, and births they have in a year.
    let mut ages = [[0.0f64; 2]; 50];
    let (mut women, mut wed, mut widows) = (0.0, 0.0, 0.0);
    let (mut couples, mut wish, mut costs, mut plans, mut ready, mut alone) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    let (mut due, mut come) = (0.0, 0.0);
    for g in groups.iter().filter(|g| g.kind.lives != LivesOn::Study) {
        let bears = Bears::of(ctx, town, g);
        let back = g.means.put_off as f64 * g.wed() as f64 * bears.fit / ctx.given(&BACK_YEARS);
        let all: f64 = g.grown.iter().map(|c| bears.a_year(ctx, c)).sum();
        for c in &g.grown {
            let age = ctx.age(c.born);
            let n = bears.a_year(ctx, c);
            if let Some(a) = ages.get_mut(age as usize) {
                a[0] += c.n[WOMEN] as f64;
                a[1] += n * bears.now + if all > 0.0 { back * n / all } else { 0.0 };
            }
            if (20.0..45.0).contains(&age) {
                (women, wed, widows) = (women + c.n[WOMEN] as f64, wed + c.wed as f64, widows + c.widows as f64);
            }
        }
        for k in &g.kids {
            let age = ctx.age(k.born);
            if let Some(a) = ages.get_mut(age as usize) { a[0] += k.n[WOMEN] as f64; }
            if (20.0..45.0).contains(&age) { women += k.n[WOMEN] as f64; }
        }
        (due, come) = (due + all, come + all * bears.now + back);
        let n = g.wed() as f64;
        (couples, wish, costs, plans) = (couples + n, wish + n * g.means.wish as f64, costs + n * g.means.child_costs as f64, plans + n * g.means.plans as f64);
        let single = (g.women() - g.wed()) as f64;
        if ctx.now - (g.kind.born as f64) < 45.0 { (alone, ready) = (alone + single, ready + single * means(ctx, town, g)); }
    }
    let away: f64 = groups.iter().flat_map(|g| crate::season::at_work_away(ctx, g)).sum::<f64>() / town.times.day_hours.max(1.0);
    let of = |x: f64, all: f64| if all > 0.0 { (x / all) as f32 } else { 0.0 };
    board::HomesLine {
        wed: of(wed, women),
        widows: of(widows, women),
        wed_at: town.wed_at as f32,
        ready: of(ready, alone),
        born: ages[15..].iter().map(|a| if a[0] > 0.0 { a[1] / a[0] } else { 0.0 }).sum::<f64>() as f32,
        wish: of(wish, couples),
        child_costs: of(costs, couples),
        plans: of(plans, couples),
        away: away as f32,
        put_off: if due > 0.0 { (1.0 - come / due) as f32 } else { 0.0 },
    }
}

pub(crate) fn births(ctx: &Ctx, town: &mut Town, g: &mut Group, years: f64) {
    let danger = dying::dangers(ctx, town, g);
    let seen = dying::grow_up(ctx, &danger);
    // What parents expect of a child's life is what they have seen, over a generation.
    let slow = (years / ctx.given(&GENERATION)).min(1.0) * (g.heads() as f64 / town.face.people.max(1.0)).min(1.0);
    town.expected_to_live += (seen - town.expected_to_live) * slow;
    Group::glide(&mut g.means.usual, g.means.life as f64, ctx.given(&USUAL_YEARS) / years.max(1e-3));
    if g.kind.lives == LivesOn::Study { return; }
    if g.means.wish <= 0.0 {
        // Nobody of this group has thought it over yet.
        let costs = child_costs(ctx, town, g, g.habits.school_to as f64);
        (g.means.wish, g.means.child_costs) = (would_like(ctx, town, g, costs) as f32, costs as f32);
    }
    spread(ctx, town, g, years);

    let bears = Bears::of(ctx, town, g);
    let mut due: Vec<f64> = g.grown.iter().map(|c| bears.a_year(ctx, c)).collect();
    let all: f64 = due.iter().sum();
    if all <= 0.0 { return; }
    let wives = g.wed().max(1) as f64;
    let comes = all * bears.now;
    // Those who had to wait have their child when the bad time is over. Nobody waits for ever: she
    // grows older meanwhile.
    let back = g.means.put_off as f64 * wives * bears.fit * (years / ctx.given(&BACK_YEARS)).min(1.0);
    g.means.put_off = (g.means.put_off as f64 + ((all - comes) * years - back) / wives).max(0.0) as f32;
    g.means.put_off *= 1.0 - (years / ctx.given(&TOO_LATE_YEARS)).min(1.0) as f32;
    let luck = ctx.luck(g.key, "birth");
    let born = whole(comes * years + back, luck.nth(0));
    if born == 0 { return; }

    // Some mothers die of it, most of them where nobody at hand knows how to help.
    let die = ctx.given(&CHILDBED) * town.times.childbed * cures::leaves(ctx, town, g)[4];
    let dead = whole(born as f64 * die, luck.nth(3));
    for n in 0..dead as i64 {
        let Some(i) = luck.why("which mother").nth(n).pick(&due) else { break };
        let c = &mut g.grown[i];
        // Nearly always somebody's wife: as many of them are, as of the women of her age.
        c.less_women(1, luck.why("which mother").nth(1000 + n));
        if c.n[WOMEN] == 0 { due[i] = 0.0; }
        town.dies(Cause::Childbed, 1.0, g.means.inside as f64, 1.0);
    }
    // And some do not outlive their first week.
    let frail = ctx.given(&NEWBORN_DIE) * danger.times()[0];
    let live = born - whole(born as f64 * frail / (1.0 + frail), luck.nth(1)).min(born);
    let boys = luck.nth(2).how_many(live as u64, ctx.given(&BOYS)) as u32;
    let year = ctx.now.floor() as i16;
    g.kids.push(Kid { born: year, n: [live - boys, boys], ..Kid::default() });
    town.bears(born as f64, g.means.inside as f64);
    town.dies(Cause::Small, (born - live) as f64, g.means.inside as f64, 1.0);
}
