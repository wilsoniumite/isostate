//! People: how many, how they live, what they earn, and how well they are off.

use super::*;
use crate::{Grain::*, Over::*, Scale, Sum::*, WHOLE};
use board::{GroupLine, LivingLine, Who};
use books::Why;
use facts::Ware;

pub(super) const LIST: &[Measure] = &[
    // In the town itself.
    Measure::new("people", Unit::Count, Towns, Scale::Ratio, Last, Add, |s, put| towns(s, put, |_, l| Some(l.people as f64))).grain(Fine),
    // In the town and on the land that sells there.
    Measure::new("all_people", Unit::Count, Towns, Scale::Ratio, Last, Add, |s, put| {
        let sums = sum_groups(s, |g| heads(g));
        by_town(s, put, &sums);
    })
    .grain(Fine),
    // Gained or lost in a year, beside all who live there. This and the counts after it are those
    // of the last 365 days, head by head, and not the pace of one month: a year's page says how
    // many were born in the year.
    Measure::passes("growth", Unit::Share, Towns, Scale::Sides, Last, WeighedBy("all_people"), |s, put| {
        let all = sum_groups(s, |g| heads(g));
        living(s, put, |t, l| {
            let people = all[t.index()];
            let [born, died, came, left, from_sea, ..] = l.in_a_year;
            (people > 0.0).then(|| (born + came + from_sea - died - left).to_f64() / people)
        });
    }),
    Measure::passes("births", Unit::Count, Towns, Scale::Ratio, Last, Add, |s, put| living(s, put, |_, l| Some(l.in_a_year[0].to_f64()))),
    Measure::passes("deaths", Unit::Count, Towns, Scale::Ratio, Last, Add, |s, put| living(s, put, |_, l| Some(l.in_a_year[1].to_f64()))),
    // People who move from town to town, and those who come by sea.
    Measure::passes("arrivals", Unit::Count, Towns, Scale::Ratio, Last, Add, |s, put| living(s, put, |_, l| Some(l.in_a_year[2].to_f64()))),
    Measure::passes("departures", Unit::Count, Towns, Scale::Ratio, Last, Add, |s, put| living(s, put, |_, l| Some(l.in_a_year[3].to_f64()))),
    Measure::passes("settlers", Unit::Count, Towns, Scale::Ratio, Last, Add, |s, put| living(s, put, |_, l| Some(l.in_a_year[4].to_f64()))),
    // Those among the departures who left the region by ship for want of a living.
    Measure::passes("emigrants", Unit::Count, Towns, Scale::Ratio, Last, Add, |s, put| living(s, put, |_, l| Some(l.in_a_year[5].to_f64()))),
    // Among those who came: back to the town they or their parents had left, and hungry and on foot.
    Measure::passes("came_home", Unit::Count, Towns, Scale::Ratio, Last, Add, |s, put| living(s, put, |_, l| Some(l.in_a_year[6].to_f64()))),
    Measure::passes("by_road", Unit::Count, Towns, Scale::Ratio, Last, Add, |s, put| living(s, put, |_, l| Some(l.in_a_year[7].to_f64()))),
    // Couples who set up a home.
    Measure::passes("weddings", Unit::Count, Towns, Scale::Ratio, Last, Add, |s, put| living(s, put, |_, l| Some(l.in_a_year[8].to_f64()))),
    // Of the women from twenty to forty-five, those who live with a man, and the age at which they
    // set up a home with him. Children to a woman if every year were like the last.
    Measure::new("couples", Unit::Share, Towns, Scale::Even, Mean, WeighedBy("all_people"), |s, put| living(s, put, |_, l| some(l.homes.wed))),
    Measure::new("wed_at", Unit::Years, Towns, Scale::Even, Mean, WeighedBy("all_people"), |s, put| living(s, put, |_, l| some(l.homes.wed_at))).grain(Steps(0.2)),
    Measure::new("born_to", Unit::Ratio, Towns, Scale::Even, Mean, WeighedBy("all_people"), |s, put| living(s, put, |_, l| some(l.homes.born))).grain(Steps(0.05)),
    Measure::new("families_planned", Unit::Share, Towns, Scale::Even, Mean, WeighedBy("all_people"), |s, put| living(s, put, |_, l| Some(l.homes.plans as f64))).nought(),
    // What people died of in the last year: want of food, what goes about, and the town itself with
    // its crowds, its water and its smoke.
    Measure::passes("died_hungry", Unit::Count, Towns, Scale::Ratio, Last, Add, |s, put| living(s, put, |_, l| died_of(l, &["thin", "hunger", "cold"]))),
    Measure::passes("died_of_fever", Unit::Count, Towns, Scale::Ratio, Last, Add, |s, put| living(s, put, |_, l| died_of(l, &["fever"]))),
    Measure::passes("died_of_town", Unit::Count, Towns, Scale::Ratio, Last, Add, |s, put| living(s, put, |_, l| died_of(l, &["crowd", "water", "smoke"]))),
    // Under fifteen, and sixty-five or more.
    Measure::new("children", Unit::Share, Towns, Scale::Even, Mean, WeighedBy("all_people"), |s, put| living(s, put, |_, l| ages(l, 0, 3))),
    Measure::new("old", Unit::Share, Towns, Scale::Even, Mean, WeighedBy("all_people"), |s, put| living(s, put, |_, l| ages(l, 13, 20))),
    Measure::new("lives_to", Unit::Years, Towns, Scale::Even, Mean, WeighedBy("all_people"), |s, put| living(s, put, |_, l| some(l.lives_to))),
    // What a labourer's day buys.
    Measure::new("real_wage", Unit::Ratio, Towns, Scale::Ratio, Mean, WeighedBy("all_people"), |s, put| living(s, put, |_, l| some(l.real_wage))),
    // The year of work: its hours, and what its days are.
    Measure::passes("work_hours", Unit::Hours, Towns, Scale::Even, Mean, WeighedBy("all_people"), |s, put| living(s, put, |_, l| Some(l.works.all()).filter(|h| h.is_some()))),
    Measure::new("worked_days", Unit::Count, Towns, Scale::Even, Mean, WeighedBy("all_people"), |s, put| living(s, put, |_, l| some(l.works.days() as f32))),
    Measure::new("holy_days", Unit::Count, Towns, Scale::Even, Mean, WeighedBy("all_people"), |s, put| living(s, put, |_, l| (l.works.hours > 0.0).then_some(l.works.church as f64))),
    Measure::new("mondays_off", Unit::Count, Towns, Scale::Even, Mean, WeighedBy("all_people"), |s, put| living(s, put, |_, l| (l.works.hours > 0.0).then_some(l.works.mondays as f64))),
    Measure::new("saturdays_off", Unit::Count, Towns, Scale::Even, Mean, WeighedBy("all_people"), |s, put| living(s, put, |_, l| (l.works.hours > 0.0).then_some(l.works.saturdays as f64))),
    Measure::new("holidays_off", Unit::Count, Towns, Scale::Even, Mean, WeighedBy("all_people"), |s, put| living(s, put, |_, l| (l.works.hours > 0.0).then_some(l.works.holidays as f64))),
    // How well a living here compares with elsewhere: what people move by.
    Measure::new("good_life", Unit::Ratio, Towns, Scale::Ratio, Mean, WeighedBy("all_people"), |s, put| living(s, put, |_, l| some(l.good_life))),
    Measure::new("hungry", Unit::Count, Towns, Scale::Ratio, Mean, Add, |s, put| living(s, put, |_, l| (l.hungry > 0).then_some(l.hungry as f64))).nought(),
    // Weeks of bread in the larder at the least there is to live on; for how many weeks of a year people reckon to go short of it; and
    // what of that comes of hearing how others went short.
    Measure::new("larder", Unit::Weeks, Towns, Scale::Ratio, Mean, WeighedBy("all_people"), |s, put| living(s, put, |_, l| Some(l.larder.has as f64))),
    Measure::new("fears_hunger", Unit::Weeks, Towns, Scale::Even, Mean, WeighedBy("all_people"), |s, put| living(s, put, |_, l| (l.larder.said.times > 0.0).then_some(l.larder.fears as f64))),
    Measure::new("told_of_hunger", Unit::Weeks, Towns, Scale::Even, Mean, WeighedBy("all_people"), |s, put| living(s, put, |_, l| (l.larder.said.times > 0.0).then_some(l.larder.heard as f64))),
    // Of a pound lent on something new, or put into it, what those reckon to lose in a year who have coin.
    Measure::new("fears_loss", Unit::ShareAYear, Towns, Scale::Even, Mean, WeighedBy("all_people"), |s, put| {
        let mut sums = vec![(0.0, 0.0); s.board.towns.len()];
        for g in s.board.groups_alive().map(|g| g.1).filter(|g| g.coin.is_some()) {
            let Some(sum) = sums.get_mut(g.town.index()) else { continue };
            sum.0 += g.coin.to_f64() * g.loses[board::On::Venture as usize] as f64;
            sum.1 += g.coin.to_f64();
        }
        mean_by_town(s, put, &sums);
    }),
    // By how much of its price a works has brought more than its founder's sums, or less, as it is told here.
    Measure::new("heard_hope", Unit::Share, Towns, Scale::Sides, Mean, WeighedBy("all_people"), |s, put| towns(s, put, |t, _| s.board.hearing.heard.get(t).map(|h| h.hope as f64))),
    // Whose roof is over them: a house of their own, on a farm or in a street; one on a farm; none.
    Measure::new("own_roof", Unit::Share, Towns, Scale::Even, Mean, WeighedBy("all_people"), |s, put| living(s, put, |_, l| Some(l.own_roof as f64))),
    Measure::new("on_farms", Unit::Share, Towns, Scale::Even, Mean, WeighedBy("all_people"), |s, put| living(s, put, |_, l| Some(l.on_farms as f64))),
    Measure::new("roofless", Unit::Count, Towns, Scale::Ratio, Mean, Add, |s, put| living(s, put, |_, l| (l.roofless > 0).then_some(l.roofless as f64))).nought(),
    // Students who live in a town, and the children of a town who study elsewhere.
    Measure::new("students", Unit::Count, Towns, Scale::Ratio, Last, Add, |s, put| living(s, put, |_, l| Some(l.students as f64))).nought(),
    Measure::new("away", Unit::Count, Towns, Scale::Ratio, Last, Add, |s, put| living(s, put, |_, l| Some(l.away as f64))).nought(),
    Measure::new("schooled", Unit::Share, Towns, Scale::Even, Mean, WeighedBy("all_people"), |s, put| living(s, put, |_, l| Some(l.schooled as f64))),
    // ------------------------------------------------------------ work
    Measure::new("at_work", Unit::Count, Towns, Scale::Ratio, Mean, Add, |s, put| by_town(s, put, &sum_groups(s, |g| g.at_work as f64))),
    Measure::new("without_work", Unit::Count, Towns, Scale::Ratio, Mean, Add, |s, put| by_town(s, put, &sum_groups(s, |g| g.looking as f64))),
    // Of all who would work, the share that finds none.
    Measure::new("without_work_share", Unit::Share, Towns, Scale::Even, Mean, Mean, |s, put| {
        let (looking, at_work) = (sum_groups(s, |g| g.looking as f64), sum_groups(s, |g| g.at_work as f64));
        towns(s, put, |t, _| idle(Some(looking[t.index()] as f32), Some(at_work[t.index()] as f32)).map(f64::from));
    })
    .two("without_work", "at_work", idle),
    // Hours a day of work that nobody was found for.
    Measure::new("hours_wanted", Unit::Hours, Towns, Scale::Ratio, Mean, Add, |s, put| towns(s, put, |t, _| s.hours_wanted(t))),
    // Pounds for an hour, over all trades as many work in them.
    Measure::new("wage", Unit::PoundsAnHour, Towns, Scale::Ratio, Mean, WeighedBy("at_work"), |s, put| {
        let mut sums = vec![(0.0, 0.0); s.board.towns.len()];
        for g in s.board.groups_alive().map(|g| g.1).filter(|g| g.at_work > 0) {
            let (Some(trade), Some(sum)) = (g.trade, sums.get_mut(g.town.index())) else { continue };
            if g.town.index() >= s.board.wares.rows() { continue; }
            let Some(price) = s.board.went_for(g.town, s.facts.ware(Ware::Hours(trade))) else { continue };
            sum.0 += price.to_f64() * g.at_work as f64;
            sum.1 += g.at_work as f64;
        }
        mean_by_town(s, put, &sums);
    }),
    // ------------------------------------------------------------ groups
    // Pounds a head a year, everything counted.
    Measure::passes("income", Unit::Pounds, Groups, Scale::Ratio, Mean, WeighedBy("group_people"), |s, put| groups(s, put, |g| Some(g.income.iter().map(|x| x.to_f64()).sum::<ByYear<f64>>()))),
    Measure::new("group_people", Unit::Count, Groups, Scale::Ratio, Last, Add, |s, put| groups(s, put, |g| Some(heads(g)))).grain(Fine),
    // Coin in the purse and at the bank.
    Measure::new("group_coin", Unit::Pounds, Groups, Scale::Ratio, Last, Add, |s, put| groups(s, put, |g| Some(g.coin.to_f64()))),
    Measure::new("group_rooms", Unit::Count, Groups, Scale::Ratio, Last, Add, |s, put| groups(s, put, |g| Some(g.rooms as f64))),
    Measure::new("group_school", Unit::Years, Groups, Scale::Even, Last, WeighedBy("group_people"), |s, put| groups(s, put, |g| Some(g.school_years as f64))).grain(Steps(0.1)),
    // How well each want is met: 1 is enough.
    Measure::new("want_met", Unit::Ratio, GroupWants, Scale::Even, Mean, Last, |s, put| {
        for (id, g) in alive(s) {
            for (w, met) in g.met.iter().enumerate() { put(At::GroupWant(id, WantId::new(w)), *met); }
        }
    })
    .grain(Steps(0.05)),
    // Pounds a head a year, by where they came from.
    Measure::passes("income_wages", Unit::Pounds, Towns, Scale::Ratio, Mean, WeighedBy("all_people"), |s, put| from(s, put, 0)),
    Measure::passes("income_business", Unit::Pounds, Towns, Scale::Ratio, Mean, WeighedBy("all_people"), |s, put| from(s, put, 1)),
    Measure::passes("income_rent", Unit::Pounds, Towns, Scale::Ratio, Mean, WeighedBy("all_people"), |s, put| from(s, put, 2)),
    Measure::passes("income_shares", Unit::Pounds, Towns, Scale::Ratio, Mean, WeighedBy("all_people"), |s, put| from(s, put, 3)),
    // Pensions, relief and what kin give, without everybody's part of the rent of the ground where a law shares that out: a lord gets as much of it as a
    // widow, so it is a line of its own and the same for each head everywhere.
    Measure::passes("income_relief", Unit::Pounds, Towns, Scale::Ratio, Mean, WeighedBy("all_people"), |s, put| {
        let shared = dividend(s);
        from(s, &mut |at, v| put(at, (v - shared).at_least_none()), 4);
    }),
    Measure::passes("income_dividend", Unit::Pounds, Towns, Scale::Ratio, Mean, WeighedBy("all_people"), |s, put| {
        let shared = dividend(s);
        if shared.is_some() { towns(s, put, |_, _| Some(shared.to_f64())); }
    })
    .nought(),
    // ------------------------------------------------------------ by what they live on
    Measure::new("living_people", Unit::Count, Livings, Scale::Ratio, Last, Add, |s, put| kinds(s, put, |g| (heads(g), 0.0))).grain(Fine).nought(),
    // Of all who live in the town and round it.
    Measure::new("group_share", Unit::Share, Livings, Scale::Even, Mean, Mean, |s, put| {
        let all = sum_groups(s, |g| heads(g));
        kinds(s, &mut |at, v| {
            let At::Living(t, _) = at else { return };
            if let Some(share) = of_all(Some(v), all.get(t.index()).map(|n| *n as f32)) { put(at, share); }
        }, |g| (heads(g), 0.0));
    })
    .two("living_people", "all_people", of_all),
    Measure::passes("living_income", Unit::Pounds, Livings, Scale::Ratio, Mean, WeighedBy("living_people"), |s, put| {
        kinds(s, put, |g| (g.income.iter().map(|x| x.to_f64()).sum::<ByYear<f64>>() * heads(g), heads(g)));
    }),
    Measure::new("living_coin", Unit::Pounds, Livings, Scale::Ratio, Last, Add, |s, put| kinds(s, put, |g| (g.coin.to_f64(), 0.0))).nought(),
    // What each kind of living pays in taxes and gets back as relief and pensions, over the
    // whole region: the board does not say it by town. What kin and neighbours give one another is relief as well, and no affair of the state.
    Measure::passes("living_pays", Unit::Pounds, Livings, Scale::Ratio, Mean, Add, |s, put| {
        public(s, put, |l| matches!(l.to, Who::State | Who::Councils) && l.why == Why::Tax, |l| l.from);
    }),
    Measure::passes("living_gets", Unit::Pounds, Livings, Scale::Ratio, Mean, Add, |s, put| {
        public(s, put, |l| matches!(l.from, Who::State | Who::Councils) && matches!(l.why, Why::Relief | Why::Dividend | Why::Pension), |l| l.to);
    }),
];

fn some(x: f32) -> Option<f64> { (x > 0.0).then_some(x as f64) }

fn heads(g: &GroupLine) -> f64 { (g.women + g.men + g.children) as f64 }

fn alive(s: &Sight) -> impl Iterator<Item = (GroupId, &GroupLine)> + '_ {
    s.board.groups_alive().filter(|(_, g)| g.women + g.men + g.children > 0)
}

fn groups<T: Told>(s: &Sight, put: Put<T::Kept>, of: impl Fn(&GroupLine) -> Option<T>) {
    for (id, g) in alive(s) { if let Some(v) = of(g) { put(At::Group(id), v.told()); } }
}

/// Added up over the groups of each town, one place for every town.
fn sum_groups(s: &Sight, of: impl Fn(&GroupLine) -> f64) -> Vec<f64> {
    let mut sums = vec![0.0; s.board.towns.len()];
    for (_, g) in alive(s) { if let Some(sum) = sums.get_mut(g.town.index()) { *sum += of(g); } }
    sums
}

/// Pounds a head from one of the five sources, over all who live in a town and round it.
fn from(s: &Sight, put: Put<ByYear<f32>>, source: usize) {
    let mut sums = vec![(ByYear::NONE, 0.0); s.board.towns.len()];
    for (_, g) in alive(s) {
        if let Some(sum) = sums.get_mut(g.town.index()) {
            sum.0 += g.income[source].to_f64() * heads(g);
            sum.1 += heads(g);
        }
    }
    mean_by_town(s, put, &sums);
}

/// Pounds that everybody has got, each head as much: his part of the rent of the ground, and what a government or a town gave back.
fn dividend(s: &Sight) -> ByYear<f32> {
    let coin: ByMonth<f64> = s.board.paid.iter().filter(|l| l.why == Why::Dividend && matches!(l.to, Who::People(_))).map(|l| l.coin.to_f64()).sum();
    let all: f64 = alive(s).map(|(_, g)| heads(g)).sum();
    if all > 0.0 { (coin.a_year() / all).kept() } else { ByYear::NONE }
}

fn living<T: Told>(s: &Sight, put: Put<T::Kept>, of: impl Fn(TownId, &LivingLine) -> Option<T>) {
    towns(s, put, |t, _| s.board.living.get(t).and_then(|l| of(t, l)));
}

/// The share of people between two of the twenty steps of five years.
/// How many died of some of [`board::DIES_OF`] in the last year.
fn died_of(l: &LivingLine, of: &[&str]) -> Option<ByYear<f64>> { Some(board::DIES_OF.iter().zip(l.dead_of).filter(|(d, _)| of.contains(d)).map(|(_, n)| n.to_f64()).sum()) }

fn ages(l: &LivingLine, from: usize, to: usize) -> Option<f64> {
    let of = |steps: &[[u32; 2]]| steps.iter().map(|n| (n[0] + n[1]) as f64).sum::<f64>();
    let all = of(&l.ages);
    (all > 0.0).then(|| of(&l.ages[from..to]) / all)
}

fn of_all(some: Option<f32>, all: Option<f32>) -> Option<f32> { both(some, all).filter(|v| v.1 > 0.0).map(|(s, a)| s / a) }

fn idle(looking: Option<f32>, at_work: Option<f32>) -> Option<f32> {
    let (looking, at_work) = (looking.unwrap_or(0.0), at_work.unwrap_or(0.0));
    (looking + at_work > 0.0).then(|| looking / (looking + at_work))
}

/// Sums over the groups of a town that live on the same: `of` gives an amount and what it
/// is to be divided by, or nought if it is a sum.
fn kinds<T: Told>(s: &Sight, put: Put<T::Kept>, of: impl Fn(&GroupLine) -> (T, f64)) {
    const KINDS: usize = board::LIVINGS.len();
    let mut sums = vec![(T::default(), 0.0, false); s.board.towns.len() * KINDS];
    for (_, g) in alive(s) {
        let Some(sum) = sums.get_mut(g.town.index() * KINDS + g.lives_on as usize) else { continue };
        let (v, by) = of(g);
        *sum = (sum.0 + v, sum.1 + by, true);
    }
    for (i, (v, by, _)) in sums.into_iter().enumerate().filter(|x| x.1.2) {
        put(At::Living(TownId::new(i / KINDS), (i % KINDS) as u8), (if by > 0.0 { v / by } else { v }).told());
    }
}

fn public(s: &Sight, put: Put<ByYear<f32>>, counts: impl Fn(&board::PaidLine) -> bool, whose: impl Fn(&board::PaidLine) -> Who) {
    let mut sums = [ByYear::NONE; board::LIVINGS.len()];
    for l in s.board.paid.iter().filter(|l| counts(l)) {
        if let Who::People(k) = whose(l) { sums[k as usize] += l.coin.a_year(); }
    }
    for k in board::LIVINGS {
        put(At::Living(WHOLE, k as u8), sums[k as usize].kept());
    }
}
