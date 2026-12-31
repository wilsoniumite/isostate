//! Hours: what somebody can do in one, how many of them the house takes, and on how many days of the
//! year people go to work.
//!
//! **What an hour does** goes by strength, by practice and by what somebody is let do. Strength comes
//! late, at about twenty, and goes from the middle thirties; heads and hands that need none last until
//! people are old. So a boy of fourteen is a third of a labourer and one of eighteen nearly all of one,
//! and an old hand at the desk is worth his pay long after the old hand at the capstan. A woman is
//! weaker where the work asks for strength, and that is a part of the gap in pay. Another part is that
//! trades and masters keep the better places for men: a girl of fourteen in the mills earned what a boy
//! did, and a woman of thirty less than half of a man.
//!
//! **The house** is a want like any other, served by hours. A home gives to it as long as an hour more of
//! washing, sweeping and cooking is worth more than what else the hour would bring. What pipes, gas and
//! machines do is that an hour goes further. Most of it is taken as a cleaner house and better dinners,
//! both of which keep people well, and only little comes back as time: hours of housework hardly fell
//! for a hundred years.
//!
//! **The year.** How many days are worked is custom, and custom follows slowly what most would like. They
//! weigh what one more day's pay buys against a day of rest, which is worth the more the fewer there are
//! of them. Where bread is dear and there is much to buy, Saint Monday goes first and then the holy days;
//! where people live well, Saturdays and weeks in summer come. How long a day is was for the master to
//! say until his people could agree among themselves; then it comes down to the length that tires least
//! for what is done in it. The law stands above both. All of it is asked of [`cost::year`].
//!
//! **By whose measure.** What rest and a clean house are worth was read of England and America, from what people did
//! there when an hour's pay was worth so much to them ([`an_hour_was_worth`]). In another country things cost fewer hours or
//! more, and an hour's pay is worth less or more to those who live there: on planet 7 less than a quarter. Held against
//! the English figure people there kept more Saint Mondays from the first weeks on, and swept twice as long. But a labourer
//! weighed one more day against what a day's pay bought where he lived. So both are told in the country's own measure
//! ([`Ctx::taste`], [`board::Measure`]), which is found with the plan of its first day and stays as it is: whoever finds
//! more to buy later, or dearer bread, works longer for it, and whoever has plenty less.

use crate::given::*;
use crate::near;
use crate::group::{Able, Group, MEN, WOMEN};
use crate::town::{Ages, Ctx, Town};
use crate::using;
use base::*;
use board::{LivesOn, YearOfWork};

/// What a year of work left of a man's strength, beside his best: the pay by age in the cotton mills of
/// Lancashire in 1833, where 0.93, 0.74 and 0.67 of the best stood at 37 to 44, 45 to 50 and 51 to 60
/// (comparison/reading/spending.md; read there, few of them above fifty). The end is a guess.
const STRENGTH_LEFT: [(f64, f64); 8] = [(36.0, 1.0), (41.0, 0.93), (48.0, 0.75), (56.0, 0.67), (66.0, 0.45), (75.0, 0.2), (82.0, 0.0), (120.0, 0.0)];

/// The ages between which somebody grows up to a full day's work, as the same page would have them. Over
/// his fifteenth year a boy then does 0.43 of a labourer's, over his seventeenth 0.72 and over his nineteenth
/// 0.94. Mill boys were paid 0.31 to 0.41, 0.46 to 0.60 and 0.78 to 1.02 of it in 1833, so this is still
/// too much before eighteen.
const GROWS_UP: (f64, f64) = (10.0, 20.0);

pub(crate) fn strong(age: f64) -> f64 {
    let left = STRENGTH_LEFT.windows(2).find(|w| age < w[1].0).map_or(0.0, |w| maths::lerp(w[0].1, w[1].1, ((age - w[0].0) / (w[1].0 - w[0].0)).max(0.0)));
    maths::ease(GROWS_UP.0, GROWS_UP.1, age) * left
}

/// The same in work that asks for a head and hands and no strength.
pub(crate) fn handy(age: f64) -> f64 { maths::ease(GROWS_UP.0, GROWS_UP.1, age) * (1.0 - maths::ease(62.0, 84.0, age)) }

/// Hours of somebody of this sex, grown up, beside a man's in work that asks so much for strength. Here
/// is what she can lift, and what she is let do.
pub(crate) fn effect(ctx: &Ctx, town: &Town, sex: usize, strength: f64) -> f64 {
    if sex == MEN { 1.0 } else { by_strength(ctx, strength) * let_do(ctx, town, 30.0) }
}
pub(crate) fn by_strength(ctx: &Ctx, strength: f64) -> f64 { 1.0 - ctx.given(&WEAKER) * strength }
/// What women of an age are paid for the places that are left to them, beside what the same hands would
/// bring in any. Nobody keeps a girl from what boys of her age do.
pub(crate) fn let_do(ctx: &Ctx, town: &Town, age: f64) -> f64 { 1.0 - ctx.given(&KEPT_DOWN) * (1.0 - town.open as f64) * maths::ease(15.0, 25.0, age) }

/// What an hour's pay of common work was worth in some years to those of whom rest and housework were read, by the
/// reckoning at the head of `facts/people/wants.toml`: a decent English family of 1750, a workman's in a British town
/// in 1904, and all town families of the United States in 1950 and 2002.
const WAS_WORTH: [(f64, f64); 4] = [(1750.0, 0.036), (1904.0, 0.0197), (1950.0, 0.0049), (2002.0, 0.0018)];

/// The same in any year: by ratio between two of them, and before and after as in the first and the last.
pub fn an_hour_was_worth(year: f64) -> f64 {
    let (first, last) = (WAS_WORTH[0], WAS_WORTH[WAS_WORTH.len() - 1]);
    let year = year.clamp(first.0, last.0);
    WAS_WORTH.windows(2).find(|w| year <= w[1].0).map_or(last.1, |w| w[0].1 * maths::pow(w[1].1 / w[0].1, (year - w[0].0) / (w[1].0 - w[0].0)))
}

/// What a further hour of rest is worth here in the units of worth of `wants.toml`: more where the year
/// of work is long, and much less where people have evenings and Saturdays already.
pub(crate) fn rest_worth(ctx: &Ctx, year: f64) -> f64 { ctx.taste(&REST) * maths::pow(year / ctx.given(&cost::YEAR_HOURS).max(1.0), ctx.given(&REST_BENDS)) }

/// What an hour of rest is worth to a group, in pounds, where such an hour is worth so much to whoever
/// works the whole year ([`rest_worth`]). A coin is worth less to those who have many, so they want
/// more for it. And whoever has sat idle half of the year has rest enough: he goes out for next to
/// nothing, if only somebody has work ([`how_busy`]).
///
/// Whoever has not enough to eat does not weigh rest at all. A coin is worth little to them as
/// well when a loaf costs a hundred of them, and by that reckoning the hungry asked a thousand
/// times the usual wage: farms with full ricks could hire nobody, and there was less bread still.
pub(crate) fn rest(worth: f64, g: &Group) -> f64 {
    if g.habits.ln_worth == 0.0 || g.habits.poor || g.means.body < 1.0 { 0.0 } else { worth * g.habits.rests as f64 * maths::exp(-g.habits.ln_worth) }
}

/// Once a week: how much of what a full year's rest is worth an hour of it is worth to a group that is so
/// busy.
pub(crate) fn how_busy(ctx: &Ctx, g: &mut Group) {
    // The hours between children and meals are hours like others. Whoever has all the others at work and those
    // to himself is not at work all the year.
    let able = (g.sums.able.own + g.sums.able.other + g.sums.able.kitchen) as f64;
    let between = (g.between_meals() as f64 - g.on_ground()[0] - g.at_benches() / books::WORKING_DAYS as f64).max(0.0);
    let busy = if able > 0.0 { (1.0 - (g.idle() + between) / able).clamp(0.0, 1.0) } else { 1.0 };
    Group::glide(&mut g.habits.rests, maths::pow(busy, ctx.given(&REST_BENDS)), ctx.given(&RESTS_WEEKS));
}

/// What a home does for itself.
struct House {
    /// Hours of a long day that it takes, and how clean and well fed it is by that, 0 to 1.
    hours: f64,
    kept: f64,
}

/// How many hours a home gives to itself, and what comes of them. An hour is worth `hour` elsewhere, and
/// `spared` is the part of all the work that things and services do for it.
fn house(ctx: &Ctx, hour: f64, spared: f64) -> House {
    let goes = 1.0 / (1.0 - spared.clamp(-0.5, 0.8));
    let (enough, sates) = (ctx.given(&HOUSE_ENOUGH), ctx.given(&HOUSE_SATES).max(0.05));
    // The formula at the head of wants.toml, solved for what one has; its unit is an hour by hand.
    let much = enough * maths::pow(1.0 + hour * enough / (ctx.taste(&HOUSE_WEIGHT) * goes).max(1e-9), -1.0 / sates);
    let much = much.max(ctx.given(&HOUSE_LEAST));
    House { hours: much / goes, kept: (much / enough).min(1.0) }
}

/// What the rules above come to, for whoever wants to hold them against what was read: hours a day that
/// a home gives to itself and how well it is kept by that, where an hour is worth so many hours of rest
/// elsewhere and things do such a part of the work.
pub(crate) fn a_home(ctx: &Ctx, hour: f64, spared: f64) -> [f64; 2] {
    let h = house(ctx, hour * ctx.taste(&REST), spared);
    [h.hours, h.kept]
}
/// And what somebody of an age does in an hour of work that asks so much for strength beside a man in his
/// best years, a boy or a man, and a girl or a woman while the doors are closed to her.
pub(crate) fn an_hour_at(ctx: &Ctx, age: f64, strength: f64) -> [f64; 2] {
    let his = ctx.ages.does(age, strength);
    [his, his * by_strength(ctx, strength) * (1.0 - ctx.given(&KEPT_DOWN) * maths::ease(15.0, 25.0, age))]
}

/// Hours of a day from morning to night that the houses of a group take, whoever gives them, and how well they are kept by it.
pub(crate) struct Housework {
    /// Fire, water, cooking, washing and sweeping; for the old who cannot be left alone; and for children under six.
    pub house: f64,
    pub old: f64,
    pub small: f64,
    pub kept: f64,
}

/// One pot, one fire and one floor serve parents, children, the old and whoever has not married yet, so the house is
/// counted by the hearth and not by the couple. By couples and those who live alone a family with a grown daughter and
/// a widowed mother had three kitchens, and planet 7 was laid out with 8 hours a day for each hearth where 5 were read.
pub(crate) fn housework(ctx: &Ctx, town: &Town, g: &Group) -> Housework {
    let hearths = g.hearths();
    let houses = hearths * g.large_house(ctx.given(&HOUSE_ROOMS));
    // What an hour of hers is worth elsewhere: her pay, as far as there is work, or rest.
    let any = g.habits.other.map_or(0.5, |t| ctx.kit.trade(t).strength);
    let hour = if g.habits.ln_worth == 0.0 { ctx.taste(&REST) * ctx.given(&HOUR_AT_FIRST) } else { (maths::exp(g.habits.ln_worth) * g.sums.own.hour as f64 * effect(ctx, town, WOMEN, any)).max(town.times.rest * g.habits.rests as f64) };
    let spared = if houses > 0.0 { g.sums.spared as f64 / (houses * ctx.given(&HOUSE_BY_HAND)) } else { 0.0 };
    let home = house(ctx, hour, 1.0 - (1.0 - spared) * town.times.house);
    let small: f64 = g.kids.iter().filter(|k| ctx.age(k.born) < 6.0).map(|k| (k.n[0] + k.n[1]) as f64).sum();
    Housework { house: houses * home.hours, old: hearths * town.tends, small: small * ctx.given(&CHILD_HOURS), kept: home.kept }
}

/// Hours a day that one of its houses would take beside children and the old if an hour of hers always found work at the pay of the
/// day: what was read of people who had some, for whoever wants to hold the rule against it.
pub(crate) fn where_there_is_work(ctx: &Ctx, town: &Town, g: &Group) -> f64 {
    let any = g.habits.other.map_or(0.5, |t| ctx.kit.trade(t).strength);
    house(ctx, maths::exp(g.habits.ln_worth) * crate::working::common_hour(ctx, town) * effect(ctx, town, WOMEN, any), 1.0 - town.times.house).hours
}

/// Counts the hours a group has. Asked whenever its people are counted.
///
/// Two days are meant here. A long one is all that somebody can do from morning to night, at
/// home and for hire. What of it goes to hire is counted by the day that is paid (`day`),
/// which is shorter, since there are days on which nobody works. A law on hours shortens
/// the second and leaves the washing as it was. So the house takes a part of everybody's day,
/// and what is left is the same part of the day that is paid.
pub(crate) fn hands(ctx: &Ctx, town: &Town, g: &mut Group) {
    // Study is a day's work, and nobody pays for it.
    if g.kind.lives == LivesOn::Study {
        g.sums.able = Able::default();
        return;
    }
    let (times, day, long) = (&town.times, town.times.day_hours, ctx.given(&cost::WORKED_DAY).max(1.0));
    let day = if g.kind.lives == LivesOn::Land { day * out_of_doors(ctx, town) } else { day };
    let own = g.kind.trade.map(|t| ctx.kit.trade(t));
    let other = g.habits.other.map_or(0.5, |t| ctx.kit.trade(t).strength);
    let her_other = g.habits.hers.map_or(other, |t| ctx.kit.trade(t).strength);
    let own_asks = own.map_or(other, |t| t.strength);
    // Whoever has too little to eat cannot work a full day.
    let fit = using::fit(ctx, g);
    // Whole days of those who are there, by sex; and what those days do in their trade and in any other.
    let (mut there, mut mine_by, mut any_by) = ([0.0; 2], [0.0; 2], [0.0; 2]);
    for c in &g.grown {
        let age = ctx.age(c.born);
        for sex in [WOMEN, MEN] {
            let n = c.n[sex] as f64 * fit;
            let place = |asks: f64| if sex == MEN { 1.0 } else { by_strength(ctx, asks) * let_do(ctx, town, age) };
            there[sex] += n * ctx.ages.does(age, 0.5);
            mine_by[sex] += n * ctx.ages.does(age, own_asks) * place(own_asks);
            let any = if sex == MEN { other } else { her_other };
            any_by[sex] += n * ctx.ages.does(age, any) * place(any);
        }
    }
    // Children earn from about ten, until school or the law keeps them. Until then, and beside
    // school, they help a little in the house.
    let (mut help, mut child, mut learning) = (0.0, 0.0, 0.0);
    for k in &g.kids {
        let (age, n) = (ctx.age(k.born), (k.n[0] + k.n[1]) as f64);
        let full = |asks: f64| n * ctx.ages.does(age, asks) * fit;
        if age < g.habits.school_to as f64 {
            help += full(0.5) * ctx.given(&PUPILS_HELP);
        } else if age < times.work_from {
            help += full(0.5);
        } else if k.trade.is_some() && k.trade == g.kind.trade {
            let done = own.map_or(1.0, |t| if t.work > 0.0 { (k.learnt as f64 / t.work).clamp(0.0, 1.0) } else { 1.0 });
            learning += full(own_asks) * grade(ctx, done);
        } else {
            // Whoever is bound to a master works there.
            let gone = k.trade.filter(|t| crate::shop::is_bound(ctx, g, *t)).and_then(|t| town.bound.get(t.index())).map_or(0.0, |b| *b as f64);
            child += full(other) * (1.0 - gone);
        }
    }

    // What the house takes.
    let home = housework(ctx, town, g);
    let asks = home.house + home.old + home.small;
    let house = (asks - help * long).max(asks * 0.5);
    // By custom most of it falls to the women, and the less so the more of a year they are paid for.
    let by_women = 0.5 + ctx.given(&HOUSE_CUSTOM) * (1.0 - g.sums.able.hers as f64);
    let (w, m) = (there[WOMEN] * by_women, there[MEN] * (1.0 - by_women));
    let share = if w + m > 0.0 { w / (w + m) } else { 0.0 };
    // Which part of the day of all of them together the house takes, and what is left.
    let takes = |much: f64, sex: usize| if there[sex] > 0.0 { (much / (there[sex] * long)).min(1.0) } else { 0.0 };
    let taken = [takes(house * share, WOMEN), takes(house * (1.0 - share), MEN)];
    // If the house takes half of a day, half of what is left of it lies in pieces between
    // children and meals. That is time for a spinning wheel and not for a mill.
    // A wage that belongs to her husband is less of a reason to go out for one.
    let stays = if times.own_purse { 0.0 } else { ctx.given(&WIFE_STAYS) };
    let out = [(1.0 - taken[WOMEN]) * (1.0 - taken[WOMEN]) * (1.0 - stays), 1.0 - taken[MEN]];

    let skill = grade(ctx, g.means.skill as f64);
    let mut able = Able {
        hands: (there[WOMEN] + there[MEN] + child + learning) as f32,
        house: (house * day / long) as f32,
        kept: home.kept as f32,
        hers: (out[WOMEN] / out[MEN].max(1e-6)).min(1.0) as f32,
        kitchen: (any_by[WOMEN] * day * (1.0 - taken[WOMEN] - out[WOMEN]).max(0.0)) as f32,
        ..Able::default()
    };
    let (mut mine, mut any) = (learning * day, child * day);
    let mut her_mine = 0.0;
    for sex in [WOMEN, MEN] {
        let knows = if own.is_some() { g.means.learnt[sex] as f64 } else { 0.0 };
        if own.is_some() {
            mine += mine_by[sex] * day * out[sex] * knows * skill;
            if sex == WOMEN { her_mine = mine_by[sex] * day * out[sex] * knows * skill; }
        }
        any += any_by[sex] * day * out[sex] * (1.0 - knows);
    }
    let her_any = any_by[WOMEN] * day * out[WOMEN] * (1.0 - if own.is_some() { g.means.learnt[WOMEN] as f64 } else { 0.0 });
    (able.own, able.other, able.her_part) = (mine as f32, any as f32, if any > 0.0 { (her_any / any) as f32 } else { 0.0 });
    able.her_part_own = if mine > 0.0 { (her_mine / mine) as f32 } else { 0.0 };
    // Whoever has his work where he could not walk to every morning is on the road for a part of the week.
    let far = near::far_from_work(&ctx.look, town.id, g);
    if far > 0.0 {
        let left = 1.0 - far * (near::Way::out_there(ctx, town).hours / day.max(1.0)).min(1.0);
        for x in [&mut able.own, &mut able.other] { *x *= left as f32; }
    }
    g.sums.able = able;
    // A hot dinner out of what is in the house is worth something beside it, and nobody buys it.
    if let Some(t) = ctx.kit.table {
        let least = ctx.given(&HOUSE_LEAST) / ctx.given(&HOUSE_ENOUGH).max(1e-6);
        g.sums.wants[t].free = ((home.kept - least).max(0.0) * ctx.given(&HOT_DINNERS) * g.sums.wants[t].heads as f64) as f32;
    }
}

/// Hours a day for each hearth of a town that go to the old who cannot be left alone, but for those whom somebody looks after
/// for pay (`care`, by the month, at home or in a care home). [`hands`] takes them back by the same hearths, so that none are lost.
pub(crate) fn tends(ctx: &Ctx, town: TownId, groups: &[Group]) -> f64 {
    let frail = |age: f64| ctx.given(&FRAIL) * maths::ease(70.0, 90.0, age);
    let old: f64 = groups.iter().flat_map(|g| &g.grown).map(|c| (c.n[0] + c.n[1]) as f64 * frail(ctx.age(c.born))).sum();
    let paid = ctx.look.facts.good("care").map_or(0.0, |g| ctx.look.board.wares[(town, ctx.look.facts.find.good_ware[g])].sold.to_f64().0);
    let hearths: f64 = groups.iter().filter(|g| g.kind.lives != LivesOn::Study).map(|g| g.hearths()).sum();
    if hearths > 0.0 { (old - paid).max(0.0) * ctx.given(&TENDED_HOURS) / hearths } else { 0.0 }
}

/// How much more than on the mean of the year people on the land do in a day at this time of it: by
/// daylight, and where hands are lacking, as in the harvest, on Mondays and holy days as well.
fn out_of_doors(ctx: &Ctx, town: &Town) -> f64 {
    let field = ctx.kit.field.map(|t| town.trades[t.index()]).unwrap_or_default();
    let lacks = maths::ease(0.0, 0.2, field.short / field.hands.max(1.0));
    let year = cost::year(&ctx.look, town.id);
    let days = maths::lerp(1.0, cost::WORK_DAYS / year.days().max(1.0), lacks);
    cost::by_daylight(&ctx.look) * days
}

/// How much of the dirt of a street comes into the house of a group, beside one of 1750: a house that is
/// swept and washed keeps a part of the sicknesses out that crowding brings.
pub(crate) fn lets_in(ctx: &Ctx, g: &Group) -> f64 { 1.0 - ctx.given(&CLEAN_SAVES) * (g.sums.able.kept as f64 - ctx.given(&KEPT_THEN)) }

/// What an hour of somebody who has learnt a trade so far is worth beside one who knows it.
pub(crate) fn grade(ctx: &Ctx, skill: f64) -> f64 {
    let raw = ctx.given(&LEARNER);
    raw + (1.0 - raw) * skill.clamp(0.0, 1.0)
}

/// Hours a year that a group would like to work: as many as leave an hour's pay worth what the hour and
/// the toil of it are. The hungry take whatever there is.
pub(crate) fn would_work(ctx: &Ctx, town: &Town, g: &Group) -> Option<f64> {
    let trade = g.kind.trade.or(if g.kind.lives == LivesOn::Land { ctx.kit.field } else { None })?;
    if g.habits.ln_worth == 0.0 || g.sums.able.hands <= 0.0 { return None; }
    let most = cost::WORK_DAYS * ctx.given(&LONGEST_DAY);
    if g.habits.poor || g.means.body < 1.0 { return Some(most); }
    Some(wishes(ctx, maths::exp(g.habits.ln_worth) * town.trades[trade.index()].hour))
}

/// The same for whoever is paid so much worth for an hour.
fn wishes(ctx: &Ctx, pay: f64) -> f64 {
    let one = ctx.taste(&REST) * ctx.given(&TOIL);
    let hours = ctx.given(&cost::YEAR_HOURS) * maths::pow((pay / one).max(1e-6), 1.0 / ctx.given(&REST_BENDS).max(0.1));
    hours.min(cost::WORK_DAYS * ctx.given(&LONGEST_DAY))
}

/// Once a week the custom of a town goes a little way towards what those who work there would like.
pub(crate) fn custom(ctx: &Ctx, town: &Town, groups: &[Group]) -> YearOfWork {
    let mut year = town.custom;
    if let Some(wish) = all_would(ctx, town, groups) { moves(ctx, &mut year, wish, town.times.union >= 1.0); }
    year
}

/// Hours a year that the people of a town would like to work, on the mean of their hands.
fn all_would(ctx: &Ctx, town: &Town, groups: &[Group]) -> Option<f64> {
    let (mut sum, mut hands) = (0.0, 0.0);
    for g in groups {
        if let Some(hours) = would_work(ctx, town, g) { (sum, hands) = (sum + hours * g.sums.able.hands as f64, hands + g.sums.able.hands as f64); }
    }
    (hands > 0.0).then(|| sum / hands)
}

/// Years for which the law has said something in an old country, by the year in which it says it by itself.
fn for_years(ctx: &Ctx, what: &str, to: f64) -> f64 {
    let answers = ctx.look.facts.laws.iter().flat_map(|(_, l)| &l.answers);
    let since = answers.filter(|a| a.effects.iter().any(|e| e.what == what && e.to == Some(to))).filter_map(|a| a.year).min();
    ctx.now - since.unwrap_or(calendar::FIRST_YEAR) as f64
}

/// An old country that opens later than 1750 has kept its customs for as long, and they have gone where its people would have them. How far
/// that is the plan of the first day knows, which reckoned with those hours ([`by_then`], [`board::TownYear::custom`]). And women have come to
/// a man's pay for as long as the law has asked for that.
pub(crate) fn settle(ctx: &Ctx, town: &mut Town, custom: YearOfWork) {
    if custom.hours > 0.0 { town.custom = custom; }
    if town.times.equal_pay { town.open = 1.0 - maths::exp(-for_years(ctx, "law.women_pay", 1.0).max(0.0) / ctx.given(&GENERATION)) as f32; }
}

/// Hours a year that somebody would like to work who is paid so many pounds for one, when an hour of rest is worth so many to him, if he
/// is at work all the year ([`board::Basket::rest`]).
pub(crate) fn would_like(ctx: &Ctx, town: &Town, hour: f64, rest: f64) -> f64 { wishes(ctx, hour / rest.max(1e-12) * town.times.rest) }

/// What has become by now of the year of work of 1750 in a town whose people would like to work so many hours today. They have come to
/// wish for that little by little, as their pay did: in 1750 custom and wish were one, as far as anybody knows, and in the years between
/// the wish has gone from the one to the other by the same part each year. People could agree among themselves for as long as the law has
/// let them.
///
/// All of it once happened in the first week, by what people wished on their first evening and as if they had wished it since 1750: a hand
/// of 1900 worked 1,905 hours in place of the 2,668 for which the country had been laid out.
pub(crate) fn by_then(ctx: &Ctx, town: &Town, wish: f64) -> YearOfWork {
    let weeks = |years: f64| (years.max(0.0) * calendar::DAYS_IN_YEAR as f64 / 7.0) as i64;
    let agreed = if town.times.union >= 1.0 { weeks(for_years(ctx, "law.union", town.times.union)) } else { 0 };
    let (all, mut year) = (weeks(ctx.now - calendar::FIRST_YEAR as f64), cost::usual_year(ctx.look.givens));
    let usual = year.all().0;
    let by = maths::ln((wish / usual).max(0.05)) / all.max(1) as f64;
    for n in 0..all { moves(ctx, &mut year, usual * maths::exp(by * n as f64), all - n <= agreed); }
    year
}

/// A week in the life of a custom: people would like to work so many hours in a year, and they may agree
/// with one another or not.
fn moves(ctx: &Ctx, year: &mut YearOfWork, wish: f64, agree: bool) {
    let week = 7.0 / calendar::DAYS_IN_YEAR as f64;
    // The length of the day. Whoever may agree with others asks for a shorter one, as long as he does not
    // want more hours than he has; and nobody needs to ask to be kept longer.
    let short = ctx.given(&SHORT_DAY).min(year.hours as f64);
    if wish < year.all().0 && agree {
        year.hours += ((short - year.hours as f64) * week / ctx.given(&AGREES_YEARS)) as f32;
    } else if wish > cost::WORK_DAYS * year.hours as f64 {
        year.hours += ((wish / cost::WORK_DAYS - year.hours as f64) * week / ctx.given(&CUSTOM_YEARS)) as f32;
    }
    // The days. What was kept for the saint or the church is given up in this order and does not come
    // back: a later age that wants its rest takes the Saturday, and then some weeks together.
    let gap = (wish / (year.hours as f64).max(1.0)).min(cost::WORK_DAYS) - year.days();
    let mut left = (gap.abs() * week / ctx.given(&CUSTOM_YEARS)) as f32;
    if gap > 0.0 {
        for off in [&mut year.mondays, &mut year.saturdays, &mut year.church, &mut year.holidays] {
            let less = left.min(*off);
            *off -= less;
            left -= less;
        }
    } else {
        // Where the day is as long as ever, people stay away on Mondays, as they always did.
        const A_YEAR: f32 = 52.0;
        let long = year.hours as f64 > 0.5 * (ctx.given(&SHORT_DAY) + ctx.given(&cost::WORKED_DAY));
        let steps = if long { [(&mut year.mondays, A_YEAR), (&mut year.holidays, 6.0)] } else { [(&mut year.saturdays, A_YEAR / 2.0), (&mut year.holidays, 12.0)] };
        for (off, most) in steps {
            let more = left.min((most - *off).max(0.0));
            *off += more;
            left -= more;
        }
        let more = left.min((A_YEAR - year.saturdays).max(0.0));
        year.saturdays += more;
        year.holidays += left - more;
    }
}

/// What would become of the custom of 1750 if an hour's pay were worth so many hours of rest in one year
/// and another (points on a line, by ratio), and people might agree from a year on. For whoever wants to
/// hold the rule against what was read.
pub(crate) fn through_the_years(ctx: &Ctx, pay: &[(f64, f64)], agree_from: f64, tell: &[f64]) -> Vec<YearOfWork> {
    let mut year = cost::usual_year(ctx.look.givens);
    let mut out = Vec::new();
    let (first, last) = (pay.first().map_or(0.0, |p| p.0), tell.last().copied().unwrap_or(0.0));
    let weeks = 365.0 / 7.0;
    for n in 0..=((last - first) * weeks) as i64 {
        let now = first + n as f64 / weeks;
        while out.len() < tell.len() && now + 1.0 / weeks > tell[out.len()] { out.push(year); }
        let worth = pay.windows(2).find(|w| now < w[1].0).map_or(pay[pay.len() - 1].1, |w| w[0].1 * maths::pow(w[1].1 / w[0].1, (now - w[0].0) / (w[1].0 - w[0].0)));
        let wish = wishes(ctx, worth * ctx.taste(&REST));
        moves(ctx, &mut year, wish, now >= agree_from);
    }
    out
}

impl Ages {
    /// The share of a full day's work that somebody of an age can do, in work that asks so much for
    /// strength.
    pub fn does(&self, age: f64, strength: f64) -> f64 { strength * Ages::at(&self.strong, age) + (1.0 - strength) * Ages::at(&self.handy, age) }
}
