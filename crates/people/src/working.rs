//! Work for hire: how many hours a group has, for how little it would give one, which jobs
//! it holds, and what the town knows of each trade.
//!
//! The wage of a trade is found like any other price. What this side of the market brings
//! is a list: hours of those who have no work now, and the least each would take. That
//! least comes from what else the hours could do: things made at home and sold, ground of one's
//! own, other work anybody can do, or rest, which is worth more to whoever has something to live
//! on. Those without work hold out for what the trade pays, and
//! come down as the weeks go by. The door between hire and home opens both ways: whoever is
//! paid less than the bench at home brings goes home, a few at a time.

use crate::TAG_WORK;
use crate::given::*;
use crate::group::{Able, Group, Held, MEN, WOMEN};
use crate::town::{Ages, Ctx, OwnLand, Town, TradeNow};
use crate::using;
use base::*;
use board::Tray;
use books::{BookAct, Books, Terms};
use market::Ask;

/// Hours of somebody of this sex beside a man's in work that asks so much for strength.
pub(crate) fn effect(ctx: &Ctx, sex: usize, strength: f64) -> f64 {
    if sex == MEN { 1.0 } else { 1.0 - ctx.given(&WEAKER) * strength }
}

/// What an hour of somebody who has learnt a trade so far is worth beside one who knows it.
pub(crate) fn grade(ctx: &Ctx, skill: f64) -> f64 {
    let raw = ctx.given(&LEARNER);
    raw + (1.0 - raw) * skill.clamp(0.0, 1.0)
}

/// Pounds for an hour of the work anybody can do, as the town knows it. In its first week it
/// knows nothing yet and asks where everybody asks.
pub(crate) fn common_hour(ctx: &Ctx, town: &Town) -> f64 {
    let Some(t) = ctx.kit.common else { return ctx.given(&cost::given::FIRST_WAGE) };
    let hour = town.trades[t.index()].hour;
    if hour > 0.0 { hour } else { cost::wage(&ctx.look, town.id, t) }
}

/// Counts the hours a group has. Asked whenever its people are counted.
///
/// Two days are meant here. A long one is all that somebody can do from morning to night, at
/// home and for hire. What of it goes to hire is counted by the day that is paid (`day`),
/// which is shorter, since there are days on which nobody is hired. A law on hours shortens
/// the second and leaves the washing as it was. So the house takes a part of everybody's day,
/// and what is left is the same part of the day that is paid.
pub(crate) fn hands(ctx: &Ctx, town: &Town, g: &mut Group) {
    // Study is a day's work, and nobody pays for it.
    if g.kind.lives == board::LivesOn::Study {
        g.able = Able::default();
        return;
    }
    let (times, day, long) = (&town.times, town.times.day_hours, ctx.given(&cost::WORKED_DAY).max(1.0));
    let works = |born: i16| Ages::at(&ctx.ages.works, ctx.age(born));
    // Whoever has too little to eat cannot work a full day.
    let fit = using::fit(ctx, g);
    let mut days = [0.0; 2];
    for c in &g.grown {
        for sex in [WOMEN, MEN] {
            days[sex] += c.n[sex] as f64 * works(c.born) * fit;
        }
    }
    let own = g.kind.trade.map(|t| ctx.kit.trade(t));
    let other = g.other.map_or(0.5, |t| ctx.kit.trade(t).strength);
    // Children earn from about ten, until school or the law keeps them. Those who are still
    // too small, and those at school, help a little in the house.
    let (mut small, mut help, mut child, mut learning) = (0.0, 0.0, 0.0, 0.0);
    for k in &g.kids {
        let (age, n) = (ctx.age(k.born), (k.n[0] + k.n[1]) as f64);
        if age < 6.0 {
            small += n;
        }
        let full = n * works(k.born) * fit;
        if age < g.school_to as f64 {
            help += full * ctx.given(&PUPILS_HELP);
        } else if age < times.work_from {
            help += full;
        } else if k.trade.is_some() && k.trade == g.kind.trade {
            let done = own.map_or(1.0, |t| if t.work > 0.0 { (k.learnt as f64 / t.work).clamp(0.0, 1.0) } else { 1.0 });
            learning += full * grade(ctx, done);
        } else {
            child += full;
        }
    }

    // The house comes first, and by custom most of it falls to the women.
    let homes = g.homes();
    let asks = homes * ctx.given(&HOUSE_HOURS) * times.house * g.large_house(ctx.given(&HOUSE_ROOMS)) + small * ctx.given(&CHILD_HOURS);
    let house = (asks - g.spared as f64 - help * long).max(asks * ctx.given(&HOUSE_LEAST));
    let by_women = ctx.given(&HOUSE_BY_WOMEN);
    let (w, m) = (days[WOMEN] * by_women, days[MEN] * (1.0 - by_women));
    let share = if w + m > 0.0 { w / (w + m) } else { 0.0 };
    // Which part of the day of all of them together the house takes.
    let takes = |much: f64, sex: usize| if days[sex] > 0.0 { (much / (days[sex] * long)).min(1.0) } else { 0.0 };
    let taken = [takes(house * share, WOMEN), takes(house * (1.0 - share), MEN)];
    let left = [days[WOMEN] * day * (1.0 - taken[WOMEN]), days[MEN] * day * (1.0 - taken[MEN])];
    // If the house takes half of a day, half of what is left of it lies in pieces between
    // children and meals. That is time for a spinning wheel and not for a mill.
    let pieces = taken[WOMEN];
    // A wage that belongs to her husband is less of a reason to go out for one.
    let stays = if times.own_purse { 0.0 } else { ctx.given(&WIFE_STAYS) };
    let out = [left[WOMEN] * (1.0 - pieces) * (1.0 - stays), left[MEN]];

    let skill = grade(ctx, g.skill as f64);
    let mut able = Able { hands: ((days[WOMEN] + days[MEN]) + child + learning) as f32, house: (house * day / long) as f32, ..Able::default() };
    able.kitchen = (left[WOMEN] - out[WOMEN]) as f32;
    let (mut mine, mut any) = (learning * day, child * day);
    for sex in [WOMEN, MEN] {
        let knows = if own.is_some() { g.learnt[sex] as f64 } else { 0.0 };
        if let Some(t) = own {
            mine += out[sex] * knows * skill * effect(ctx, sex, t.strength);
        }
        any += out[sex] * (1.0 - knows) * effect(ctx, sex, other);
    }
    (able.own, able.other) = (mine as f32, any as f32);
    g.able = able;
}

/// Once a week: whether any of the jobs it has is worth leaving, and what else it could do.
pub(crate) fn week(ctx: &Ctx, town: &Town, g: &mut Group, tray: &mut Tray) {
    let books = ctx.look.books;
    let who = g.party();
    // A month without pay is enough.
    g.jobs.retain(|j| {
        let paid = books.deal(j.deal).missed < 4;
        if !paid {
            tray.book(who, TAG_WORK, BookAct::End { deal: j.deal });
        }
        paid
    });

    // Fewer hands than hours promised: people died, moved or grew old. The worst paid work
    // is given up first.
    let [own, other] = g.at_work();
    let all = g.able.own + g.able.other;
    let mut over = own + other - all * 1.03;
    if over > 0.0 {
        g.jobs.sort_by(|a, b| a.wage.total_cmp(&b.wage).then(a.deal.cmp(&b.deal)));
        for j in &mut g.jobs {
            if over <= 0.0 {
                break;
            }
            let less = over.min(j.hours);
            over -= less;
            j.hours -= less;
            let act = if j.hours > 0.1 {
                fewer_hours(books, j)
            } else {
                j.hours = 0.0;
                BookAct::End { deal: j.deal }
            };
            tray.book(who, TAG_WORK, act);
        }
        g.jobs.retain(|j| j.hours > 0.0);
    } else if let Some(n) = (0..g.jobs.len()).min_by(|a, b| g.jobs[*a].wage.total_cmp(&g.jobs[*b].wage)) {
        // Whoever is paid clearly less than others now get, and sees that hands are wanted,
        // goes. So a wage that has risen reaches those hired long ago, a few at a time.
        let (j, now) = (g.jobs[n], &town.trades[g.jobs[n].trade.index()]);
        let bears = ctx.given(&BEARS);
        // The bench at home is a reason to leave only where it could do with more hours. What an
        // hour there has brought says nothing of the next one while hands stand idle beside it.
        let home = if g.bench.as_ref().is_some_and(|b| !b.steps.is_empty()) && at_bench(g).1 { g.bench_hour as f64 * (1.0 - bears) } else { 0.0 };
        // And so does a field of one's own that is not half reaped.
        let home = home.max(g.own.misses as f64 * (1.0 - bears));
        if now.short > 0.0 && (j.wage as f64) < now.hour * (1.0 - bears) && ctx.luck(g.key, "leave a job").happens(ctx.given(&LEAVES_JOB)) {
            tray.book(who, TAG_WORK, BookAct::End { deal: j.deal });
            g.jobs.remove(n);
        } else if (j.wage as f64) < home {
            // The bench at home brings more. The wider the gap, the more of them go.
            let stays = j.hours as f64 * (1.0 - ctx.given(&GOES_HOME) * (1.0 - j.wage as f64 / home));
            g.jobs[n].hours = stays as f32;
            tray.book(who, TAG_WORK, fewer_hours(books, &g.jobs[n]));
        }
    }

    let (free, able) = (g.free(), g.able.own + g.able.other);
    let idle = if able > 0.0 { (free[0] + free[1] - g.on_ground()[1] as f32) / able } else { 0.0 };
    g.idle_weeks = if idle < 0.05 { g.idle_weeks * 0.5 } else { g.idle_weeks * 0.97 + idle };

    // Which of the trades that anybody can take up goes best here. Looked at a few times a
    // year, and not changed for a trifle.
    if g.other.is_none() || ctx.luck(g.key, "other work").happens(1.0 / 13.0) {
        let women = g.women() as f64;
        let part = women / (women + g.men() as f64).max(1.0);
        // By what is paid for hire and the likelihood of a place, for these are hours to be hired
        // out. What the trade brings at a bench of one's own is no reason to stand where nobody
        // hires: a bench is chosen by what is made there.
        let pays = |t: usize| {
            let (now, strength) = (&town.trades[t], ctx.kit.trades[t].strength);
            now.hour * now.place * (part * effect(ctx, WOMEN, strength) + (1.0 - part) * effect(ctx, MEN, strength))
        };
        let best = (0..ctx.kit.trades.len())
            .filter(|&t| ctx.kit.trades[t].quick)
            .map(|t| (t, pays(t) * ctx.luck(g.key, "eye for work").nth(t as i64).between(0.85, 1.15)))
            .max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0)));
        if let Some((t, pay)) = best
            && (g.other.is_none() || pay > 1.15 * g.other.map_or(0.0, |o| pays(o.index())))
        {
            g.other = Some(TradeId::new(t));
        }
    }
}

/// How many of the hours a day that it could hire out a group spends at its bench instead, and
/// whether the bench takes all it is given. The hours between children and meals go there
/// first, since nobody pays for those.
fn at_bench(g: &Group) -> (f64, bool) {
    let Some(b) = &g.bench else { return (0.0, false) };
    let [own, other] = g.free();
    // What one's own ground wants comes first: a bench can wait for a wet day.
    let [at_home, out] = g.on_ground();
    let (free, kitchen, bench) = ((own + other) as f64 - out, g.able.kitchen as f64 - at_home, b.hours / books::WORKING_DAYS as f64);
    ((bench - kitchen).clamp(0.0, free), bench > 0.9 * (free + kitchen))
}

/// The same job, for as many hours as are left of it.
fn fewer_hours(books: &Books, j: &Held) -> BookAct {
    // The wage in coin stays what was agreed. What is paid in corn is not in the books.
    let wage = if let Terms::Job { wage, .. } = books.deal(j.deal).terms { wage } else { Price::from_f64(j.wage as f64) };
    let terms = Terms::Job { trade: j.trade, hours_a_day: Amount::from_f64(j.hours as f64), wage };
    BookAct::Alter { deal: j.deal, terms, until: books.deal(j.deal).until }
}

/// On the day a trade is hired, everybody who has hours to spare in it stands there.
pub(crate) fn offer(ctx: &Ctx, town: &Town, groups: &[Group], tray: &mut Tray) {
    for (t, trade) in ctx.kit.trades.iter().enumerate() {
        if !town.shelf.meets_today(ctx, trade.ware) {
            continue;
        }
        let id = TradeId::new(t);
        for g in groups {
            let (own, other) = (g.kind.trade == Some(id), g.other == Some(id));
            let Some(purse) = g.purse else { continue };
            if !own && !other {
                continue;
            }
            let free = g.free();
            let hours = if own {
                free[0] + if other { free[1] } else { 0.0 }
            } else {
                // Skilled people with no place take up a spade in the end.
                free[1] + free[0] * (1.0 - maths::exp(-g.idle_weeks as f64 / ctx.given(&HOLDS_WEEKS))) as f32
            };
            // Less than an hour a day of one person is no use to anybody who hires.
            if hours < 1.0 {
                continue;
            }
            // An hour that is spent at the bench now is worth what it brings there. One that is
            // idle would bring no more of that: the bench makes as much as it can sell. And one on
            // their own ground is worth what it bears, so whoever pays more than the last row of
            // turnips has them for the harvest.
            let bench = at_bench(g).0.min(hours as f64);
            let idle = least(ctx, town, g, id, own);
            let part = hours as f64 / ((free[0] + free[1]) as f64).max(1e-9);
            let mut left = hours as f64 - bench;
            let mut lots = [(0.0, 0.0); 7];
            for (lot, (pays, hours)) in lots[2..].iter_mut().zip(g.from_the_field()) {
                let much = (hours * part).min(left);
                left -= much;
                *lot = (much, f64::max(idle, pays));
            }
            (lots[0], lots[1]) = ((left, idle), (bench, f64::max(idle, g.bench_hour as f64)));
            for (much, least) in lots {
                let (amount, least) = (Amount::from_f64(much), Price::from_f64(least));
                if amount.is_some() && least.0 > 0 {
                    tray.ask(town.id, trade.ware, Ask { who: g.party(), purse, store: None, amount, least, what: None });
                }
            }
        }
    }
}

/// Pounds for an hour below which this group would do something else with it. What the bench
/// brings is asked for beside it, for the hours that are spent there ([`at_bench`]).
fn least(ctx: &Ctx, town: &Town, g: &Group, trade: TradeId, own: bool) -> f64 {
    let now = &town.trades[trade.index()];
    let seen = ctx.look.board.seen(town.id, ctx.kit.trade(trade).ware);
    let going = g.habit.expects(&seen, None).map(|p| p.to_f64()).filter(|p| *p > 0.0).unwrap_or(now.hour);
    let floor = rest(ctx.look.givens, g);
    let floor = match g.other {
        Some(o) if own && o != trade => f64::max(floor, town.trades[o.index()].hour * town.trades[o.index()].place.min(1.0) * ctx.given(&OTHER_WORK)),
        _ => floor,
    };
    // How much of what they hold out for they still hold to after so many weeks. What free land
    // would bring is no reason to hold out: whoever wants some goes and clears it
    // ([`crate::own`]), and then his hours stand here at what they bear there.
    let holds = maths::exp(-g.idle_weeks as f64 / ctx.given(&HOLDS_WEEKS));
    // Of what the trade is said to pay they let go by degrees, and only of a part while others are
    // still hired at it. Where next to nobody is, it is a memory and no wage: the mean of three
    // years stands still when nothing is sold, and a village would wait for it beside unreaped corn.
    let line = &ctx.look.board.wares[(town.id, ctx.kit.trade(trade).ware)];
    let hired = if line.offered.is_some() { (line.sold.to_f64() / line.offered.to_f64()).min(1.0) } else { 1.0 };
    let gives_way = maths::lerp(1.0, ctx.given(&GIVES_WAY), maths::sqrt(hired)) * (1.0 - holds);
    // Members of a union hold out together: they give way more slowly, and while there is
    // work for all of them they ask for a little more each time.
    let union = if own { town.times.union } else { 0.0 };
    let more = if g.idle_weeks < 1.0 { ctx.given(&UNION_ASKS) * union } else { 0.0 };
    f64::max(floor, going * (1.0 + more - gives_way / (1.0 + union)))
}

/// What an hour of rest is worth to a group, in pounds. The worth itself is given, the same
/// for everybody. A coin is worth less to those who have many, so they want more for it.
///
/// Whoever has not enough to eat does not weigh rest at all. A coin is worth little to them as
/// well when a loaf costs a hundred of them, and by that reckoning the hungry asked a thousand
/// times the usual wage: farms with full ricks could hire nobody, and there was less bread still.
pub(crate) fn rest(givens: &Givens, g: &Group) -> f64 {
    if g.ln_worth == 0.0 || g.poor || g.body < 1.0 { 0.0 } else { givens.get(&REST) * maths::exp(-g.ln_worth) }
}

/// Hours in a working year here.
pub(crate) fn year(town: &Town) -> f64 {
    town.times.day_hours * cost::WORK_DAYS
}

/// What the town knows of each trade, once a week: what it pays, how many have it, how many
/// are learning it, and what will be left of the pay when those are ready.
pub(crate) fn town_trades(ctx: &Ctx, town: &mut Town, groups: &[Group]) {
    let kit = ctx.kit;
    let day = town.times.day_hours;
    let mut now = vec![TradeNow::default(); kit.trades.len()];
    for g in groups {
        for j in &g.jobs {
            now[j.trade.index()].jobs += j.hours as f64;
        }
        if let Some(t) = g.kind.trade {
            now[t.index()].hands += g.able.own as f64;
        }
        if let Some(t) = g.other {
            now[t.index()].hands += g.able.other as f64;
        }
        for k in &g.kids {
            if let Some(t) = k.trade {
                now[t.index()].learners += (k.n[0] + k.n[1]) as f64 * day;
            }
        }
        if let Some(b) = &g.bench
            && let Some(t) = b.trade
        {
            // Hours at one's own bench are a place in the trade like any other.
            now[t.index()].jobs += b.hours as f64 / 6.0;
        }
        // And so are those on one's own ground.
        if let Some(t) = kit.field {
            now[t.index()].jobs += g.on_ground().iter().sum::<f64>();
        }
    }
    let seen = |t: usize| -> Option<f64> {
        let line = &ctx.look.board.wares[(town.id, kit.trades[t].ware)];
        let paid = match (line.price.map(Price::to_f64), line.slow.map(Price::to_f64)) {
            (Some(a), Some(b)) => Some(0.5 * (a + b)),
            (a, b) => a.or(b),
        };
        paid.filter(|p| *p > 0.0)
    };
    let hours = year(town);
    for (t, trade) in kit.trades.iter().enumerate() {
        let line = &ctx.look.board.wares[(town.id, trade.ware)];
        let n = &mut now[t];
        let paid = seen(t);
        n.seen = paid.is_some();
        // What nobody has been paid here yet is asked where everybody asks it.
        n.hour = paid.unwrap_or_else(|| cost::wage(&ctx.look, town.id, TradeId::new(t)));
        // Hours lacking at the old wage: once it has climbed, `unmet` no longer shows them. The
        // board counts the market days of thirty days.
        n.short = line.lacking().to_f64() * 7.0 / 30.0;
        n.learners += crate::studies::will_come(ctx, t, groups.iter().map(|g| g.heads() as f64).sum()) * day;
        let gone = maths::exp(-(trade.work + 1.0) / ctx.given(&WORKING_LIFE));
        let there = n.hands * gone + n.learners;
        let places = n.jobs + n.short;
        n.place = if places <= 0.0 {
            0.0
        } else if places >= there {
            // The old leave gaps, or more is wanted than there are hands: the pay will rise,
            // less and less with every hand that is missing.
            1.0 + 0.5 * maths::ln(places / there.max(places * 1e-3))
        } else {
            places / there
        };
        n.speed = ctx.look.board.effects.times(Some(town.id), "learn.speed", Some(&ctx.look.facts.trades[TradeId::new(t)].name)) * (1.0 + ctx.given(&LIBRARY_HELPS) * town.library);
        // All who know it cannot live by one thing of which little is wanted.
        let hands = n.hands * books::WORKING_DAYS as f64;
        n.bench = town.crafts.iter().filter(|c| c.trade == Some(TradeId::new(t))).map(|c| c.brings(hands)).fold(0.0, f64::max);
        let an_hour = f64::max(n.hour * n.place, n.bench);
        for sex in [WOMEN, MEN] {
            n.pay[sex] = an_hour * hours * effect(ctx, sex, trade.strength);
        }
    }
    town.trades = now;

    // Ground of their own, for as many of those who would work it as there is ground.
    let free = ctx.free.get(town.id.index()).copied().unwrap_or_default();
    let would: f64 = [kit.common, kit.field].into_iter().flatten().map(|t| town.trades[t.index()].hands).sum::<f64>() * cost::WORK_DAYS;
    let there = free.hectares * free.hours;
    town.land = OwnLand { hour: free.hour, place: if there > 0.0 { there / (there + would) } else { 0.0 } };
    // Whoever thinks of living from the land sees how those live who do: a year of theirs brings
    // what is hired out and what comes home from the field. As far as there is ground for one more.
    if let Some(t) = kit.field {
        let (mut brings, mut hands) = (0.0, 0.0);
        for g in groups.iter().filter(|g| g.kind.lives == board::LivesOn::Land) {
            hands += g.able.hands as f64;
            // Bread from one's own field is worth what it costs in the shop this week, to whoever
            // cannot buy any there.
            let eats = kit.food.map_or(0.0, |w| g.own.food as f64 * g.wants[w].plan as f64 * town.shelf.aisles.get(w).map_or(0.0, |a| a.least));
            brings += ctx.look.board.holds(g.id).map_or(0.0, |h| (h.brings as f64).max(eats));
        }
        let own = if hands > 0.0 { brings / hands * town.land.place } else { 0.0 };
        for (sex, pay) in town.trades[t.index()].pay.iter_mut().enumerate() { *pay = pay.max(own * effect(ctx, sex, kit.trade(t).strength)); }
    }
}
