//! Work for hire: how many hours a group has, for how little it would give one, which jobs
//! it holds, and what the town knows of each trade.
//!
//! The wage of a trade is found like any other price. What this side of the market brings
//! is a list: hours of those who have no work now, and the least each would take. That
//! least comes from what else the hours could do: things made at home and sold, ground of one's
//! own, other work anybody can do, or rest, which is worth more to whoever has something to live
//! on. Whoever stands there holds out for what the trade pays, as far as he can hope to be
//! taken on at it ([`Holds`]), and those without work come down as the weeks go by. The door between hire and home opens both ways: whoever is
//! paid less than the bench at home brings goes home, a few at a time.

use crate::TAG_WORK;
use crate::given::*;
use crate::group::{Group, Held, MEN, WOMEN};
pub(crate) use crate::hours::{effect, grade, hands, rest};
use crate::town::{Ctx, OwnLand, Town, TradeNow};
use base::*;
use board::Tray;
use books::{BookAct, Books, Terms};
use market::Ask;
use serde::{Deserialize, Serialize};

/// Pounds for an hour of the work anybody can do, as the town knows it. In its first week it
/// knows nothing yet and asks where everybody asks.
pub(crate) fn common_hour(ctx: &Ctx, town: &Town) -> f64 {
    let hour = ctx.kit.common.map_or(0.0, |t| town.trades[t.index()].hour);
    if hour > 0.0 { hour } else { hour_as_told(ctx, town.id) }
}
pub(crate) fn hour_as_told(ctx: &Ctx, town: TownId) -> f64 { ctx.kit.common.map_or_else(|| ctx.given(&cost::given::FIRST_WAGE), |t| cost::wage(&ctx.look, town, t)) }

/// Once a week: whether any of the jobs it has is worth leaving, and what else it could do.
pub(crate) fn week(ctx: &Ctx, town: &Town, g: &mut Group, tray: &mut Tray) {
    let books = ctx.look.books;
    let who = g.party();
    // A month without pay is enough.
    g.holds.jobs.retain(|j| {
        let paid = books.deal(j.deal).missed < 4;
        if !paid {
            tray.book(who, TAG_WORK, BookAct::End { deal: j.deal });
        }
        paid
    });

    // Fewer hands than hours promised: people died, moved or grew old. The worst paid work
    // is given up first.
    // Whoever has a shop of his own is in it first.
    let ([own, other], shop) = (g.at_work(), g.in_shops());
    let all = g.sums.able.own + g.sums.able.other;
    let mut over = own + other + shop[0] + shop[1] - all * 1.03;
    // A place that still stands in the name of those with whom they lived until this week is no longer theirs to give up, or not yet.
    let theirs = |j: &Held| books.get_deal(j.deal).is_some_and(|d| d.to == who);
    if over > 0.0 {
        g.holds.jobs.sort_by(|a, b| a.wage.total_cmp(&b.wage).then(a.deal.cmp(&b.deal)));
        for j in g.holds.jobs.iter_mut().filter(|j| theirs(j)) {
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
        g.holds.jobs.retain(|j| j.hours > 0.0);
    } else if let Some(n) = (0..g.holds.jobs.len()).filter(|n| theirs(&g.holds.jobs[*n])).min_by(|a, b| g.holds.jobs[*a].wage.total_cmp(&g.holds.jobs[*b].wage)) {
        // Whoever is paid clearly less than others now get, and sees that hands are wanted,
        // goes. So a wage that has risen reaches those hired long ago, a few at a time.
        let (j, now) = (g.holds.jobs[n], &town.trades[g.holds.jobs[n].trade.index()]);
        let bears = ctx.given(&BEARS);
        // The bench at home is a reason to leave only where it could do with more hours. What an
        // hour there has brought says nothing of the next one while hands stand idle beside it.
        let home = if at_bench(g).1 { g.habits.bench_hour as f64 * (1.0 - bears) } else { 0.0 };
        // And so does a field of one's own that is not half reaped.
        let home = home.max(g.sums.own.misses as f64 * (1.0 - bears));
        if now.short > 0.0 && (j.wage as f64) < now.hour * (1.0 - bears) && ctx.luck(g.key, "leave a job").happens(ctx.given(&LEAVES_JOB)) {
            tray.book(who, TAG_WORK, BookAct::End { deal: j.deal });
            g.holds.jobs.remove(n);
        } else if (j.wage as f64) < home {
            // The bench at home brings more. The wider the gap, the more of them go.
            let stays = j.hours as f64 * (1.0 - ctx.given(&GOES_HOME) * (1.0 - j.wage as f64 / home));
            g.holds.jobs[n].hours = stays as f32;
            tray.book(who, TAG_WORK, fewer_hours(books, &g.holds.jobs[n]));
        }
    }

    crate::hours::how_busy(ctx, g);
    let (free, able) = (g.free(), g.sums.able.own + g.sums.able.other);
    let idle = if able > 0.0 { (free[0] + free[1] - g.on_ground()[1] as f32) / able } else { 0.0 };
    g.habits.idle_weeks = if idle < 0.05 { g.habits.idle_weeks * 0.5 } else { g.habits.idle_weeks * 0.97 + idle };

    // Which of the trades that anybody can take up goes best here, for the men and for the women.
    // Looked at a few times a year, and not changed for a trifle.
    if g.habits.other.is_none() || g.habits.hers.is_none() || ctx.luck(g.key, "other work").happens(1.0 / 13.0) {
        // By what is paid for hire and the likelihood of a place, for these are hours to be hired
        // out. What the trade brings at a bench of one's own is no reason to stand where nobody
        // hires: a bench is chosen by what is made there.
        let best = |sex: usize, now: Option<TradeId>, luck: Chance| -> Option<TradeId> {
            let pays = |t: usize| town.trades[t].hour * town.trades[t].place * effect(ctx, town, sex, ctx.kit.trades[t].strength);
            let (t, pay) = (0..ctx.kit.trades.len())
                .filter(|&t| ctx.kit.trades[t].quick)
                .map(|t| (t, pays(t) * luck.nth(t as i64).between(0.85, 1.15)))
                .max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0)))?;
            if now.is_none_or(|o| pay > 1.15 * pays(o.index())) { Some(TradeId::new(t)) } else { now }
        };
        let was = g.habits.hers;
        g.habits.other = best(MEN, g.habits.other, ctx.luck(g.key, "eye for work"));
        g.habits.hers = best(WOMEN, g.habits.hers, ctx.luck(g.key, "her eye for work"));
        // At a wheel an hour of hers is worth more than at a spade.
        if g.habits.hers != was { g.recount = true; }
    }
}

/// How many of the hours a day that it could hire out a group spends at its bench instead, and
/// whether the bench takes all it is given. The hours between children and meals go there
/// first, since nobody pays for those.
pub(crate) fn at_bench(g: &Group) -> (f64, bool) {
    let hours = g.at_benches();
    if hours <= 0.0 { return (0.0, false); }
    let [own, other] = g.free();
    // What one's own ground and a roof want comes first: a bench can wait for a wet day.
    let [at_home, out] = g.on_ground();
    let (free, kitchen, bench) = (((own + other - g.sums.roofs.raises) as f64 - out).max(0.0), g.between_meals() as f64 - at_home, hours / books::WORKING_DAYS as f64);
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
            let (own, other, hers) = (g.kind.trade == Some(id), g.habits.other == Some(id), g.habits.hers.or(g.habits.other) == Some(id));
            let Some(purse) = g.purse else { continue };
            if !own && !other && !hers {
                continue;
            }
            let free = g.free();
            let her = g.free_hers();
            let anybody = if other { free[1] - her } else { 0.0 } + if hers { her } else { 0.0 };
            let hours = if own {
                free[0] + anybody
            } else if other {
                // Skilled people with no place take up a spade in the end.
                anybody + free[0] * (1.0 - maths::exp(-g.habits.idle_weeks as f64 / ctx.given(&HOLDS_WEEKS))) as f32
            } else {
                anybody
            };
            // Less than an hour a day of one person is no use to anybody who hires.
            if hours < 1.0 {
                continue;
            }
            // An hour that is spent at the bench now is worth what it brings there. One that is
            // idle would bring no more of that: the bench makes as much as it can sell. And one on
            // their own ground is worth what it bears, so whoever pays more than the last row of
            // turnips has them for the harvest.
            // Whoever stands in two or three of these markets has his bench only once, so each hears of a part of its hours.
            let part = hours as f64 / ((free[0] + free[1]) as f64).max(1e-9);
            let bench = (at_bench(g).0 * part).min(hours as f64);
            let holds = Holds::of(ctx, town, g, id, own);
            let mut left = hours as f64 - bench;
            let mut lots = [(0.0, 0.0); 7];
            for (lot, (pays, hours)) in lots[2..].iter_mut().zip(g.from_the_field()) {
                let much = (hours * part).min(left);
                left -= much;
                *lot = (much, holds.out_for(pays));
            }
            (lots[0], lots[1]) = ((left, holds.out_for(0.0)), (bench, holds.out_for(g.habits.bench_hour as f64)));
            for (much, least) in lots {
                let (amount, least) = (Amount::from_f64(much), Price::from_f64(least));
                if amount.is_some() && least.0 > 0 {
                    tray.ask(town.id, trade.ware, Ask { who: g.party(), purse, store: None, amount, least, each: None, what: None });
                }
            }
        }
    }
}

/// What somebody holds out for who stands where his trade is hired.
///
/// He knows what it pays, how many of his trade have a place and how many stand there with him, and what else the hour would bring him. Whoever
/// says no to less than the usual wage has that wage for the part of the time in which he has a place, and for the rest what the hour brings him otherwise. So he
/// would as soon take at once a wage of which the usual one makes up so large a part as those with a place have of all who live by the trade.
/// Where nearly everybody has one that is nearly all of it. Where nobody
/// has it is nothing, and he comes for a little more than he has at his bench, whatever was paid once.
///
/// As long as people held out for what the trade was said to pay, and gave way only for the weeks in which they had nothing to do at all, a miner who sat
/// at a bench for a third of a penny an hour asked thirty shillings for an hour in a pit, for ninety-six years, because the borers of one summer had been paid that.
#[derive(Clone, Copy, Debug)]
struct Holds {
    /// What an hour is worth to him if he has nothing else to do with it: rest, or work that anybody can do.
    floor: f64,
    /// What the trade pays, and how much of the way to it from what he has otherwise he holds out for.
    going: f64,
    hopes: f64,
}

impl Holds {
    fn of(ctx: &Ctx, town: &Town, g: &Group, trade: TradeId, own: bool) -> Holds {
        let now = &town.trades[trade.index()];
        let ware = ctx.kit.trade(trade).ware;
        // What a crumb fetched is no wage of the trade.
        let seen = Some(ctx.look.board.seen(town.id, ware)).filter(|_| cost::is_hired(&ctx.look, town.id, trade));
        let going = seen.and_then(|seen| g.temper.habit.expects(&seen, None)).map(|p| p.to_f64()).filter(|p| *p > 0.0).unwrap_or(now.hour);
        let floor = rest(town.times.rest, g);
        // What free land would bring is no reason to hold out: whoever wants some goes and clears it
        // ([`crate::own`]), and then his hours stand here at what they bear there.
        let floor = match g.habits.other {
            Some(o) if own && o != trade => f64::max(floor, town.trades[o.index()].hour * town.trades[o.index()].place.min(1.0) * ctx.given(&OTHER_WORK)),
            _ => floor,
        };
        // Nobody hires himself out for less than bed and board, which is what a master gave a pauper's child and nobody ever less. Hungry people do not weigh rest, and
        // where hardly any of them was hired they came down to a hundredth of a penny. But where bread is dear beyond all reason they take what the trade pays.
        let floor = floor.max((town.shelf.bare / year(town).max(1.0)).min(going));
        // Of all hours of the trade those that have a place, beside those that stood here at one market.
        let stood = ctx.look.board.wares[(town.id, ware)].offered.a_week().0;
        let hired = if stood > 0.0 { now.hired / (now.hired + stood) } else { 1.0 };
        // Members of a union hold out together: they give way more slowly, and while there is
        // work for all of them they ask for a little more each time.
        let union = if own { town.times.union } else { 0.0 };
        let more = if g.habits.idle_weeks < 1.0 { ctx.given(&UNION_ASKS) * union } else { 0.0 };
        // Whoever has been without work for long cannot wait for as long as that again.
        let gives_way = ctx.given(&GIVES_WAY) * (1.0 - maths::exp(-g.habits.idle_weeks as f64 / ctx.given(&HOLDS_WEEKS))) / (1.0 + union);
        Holds { floor, going: going * (1.0 + more), hopes: hired * (1.0 - gives_way) }
    }

    /// Pounds for an hour that would otherwise bring him so much, at the bench or on ground of his own.
    fn out_for(&self, brings: f64) -> f64 {
        let has = f64::max(self.floor, brings);
        has + (self.going - has).max(0.0) * self.hopes
    }
}

/// Some of a group who are taken on in a trade that nobody left here has learnt.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Called { pub group: GroupId, pub trade: TradeId, pub n: f32 }

/// Once a week: who is asked to grow into a trade that is learnt at school. Where more hours of a clerk or a
/// teacher are wanted than all who know it here could give, and there is coin for them, whoever wants
/// them takes on somebody who reads best and would come for a learner's pay. So the first school of a
/// country finds its first teachers, and a hall whose clerks have died others. What is learnt at a
/// university is learnt there, or beside somebody who does it. But where nobody in a town does it, the first
/// one teaches himself: an attorney's son who built instruments became the first who called himself a
/// civil engineer. He has to have been to school for as long as a university asks for.
pub(crate) fn calls(ctx: &Ctx, town: &Town, groups: &[Group]) -> Vec<Called> {
    let mut out = Vec::new();
    for (t, trade) in ctx.kit.trades.iter().enumerate().filter(|(_, k)| k.school > 0.0 && !k.quick) {
        let now = &town.trades[t];
        // Those who are learning it have nobody to learn from when the last who knew it is dead.
        if trade.study > 0.0 && now.hands > 0.0 { continue; }
        let reads = if trade.study > 0.0 { trade.school - trade.study - 1.0 } else { 1.0 };
        let gap = now.jobs + now.short - now.hands;
        let line = &ctx.look.board.wares[(town.id, trade.ware)];
        // Less than half a day of one of them is found somehow.
        let hired = line.turned_away.or(line.price).map(Price::to_f64).filter(|_| gap > 0.5 * town.times.day_hours && line.lacking().is_some());
        // Some of these are hired by nobody: whoever is ill sends for the doctor himself. Where the last one has died and is asked for
        // in vain, somebody who has read enough sets up as one, and what he does not know he learns on his patients.
        let own = || town.crafts.iter().filter(|c| c.trade == Some(TradeId::new(t)) && c.in_vain > 0.5 * town.times.day_hours * books::WORKING_DAYS as f64).max_by(|a, b| a.an_hour.total_cmp(&b.an_hour));
        let asked = if trade.study > 0.0 && hired.is_none() { own().map(|c| (c.an_hour, c.in_vain / books::WORKING_DAYS as f64)) } else { None };
        let Some((pays, gap)) = hired.map(|p| (p, gap)).or(asked) else { continue };
        let raw = grade(ctx, 0.0);
        let comes = |g: &Group| {
            let years = ctx.given(&RESTS_FROM) - g.mean_age(ctx.now);
            // What an hour brings them where they are. Of a trade with too few places only a part is work.
            let hour = |t: Option<TradeId>| t.map_or(0.0, |t| town.trades[t.index()].hour * town.trades[t.index()].place.min(1.0));
            let has = [hour(g.kind.trade), hour(g.habits.other), g.habits.bench_hour as f64, g.sums.own.hour as f64, rest(town.times.rest, g)].into_iter().fold(0.0, f64::max);
            g.kind.trade != Some(TradeId::new(t)) && g.kind.lives != board::LivesOn::Study && g.means.school as f64 >= reads && years > 2.0 * trade.work && raw * pays > has * (1.0 + ctx.given(&CHANGE_COSTS))
        };
        let Some(g) = groups.iter().filter(|g| comes(g)).max_by(|a, b| a.means.school.total_cmp(&b.means.school).then(b.id.cmp(&a.id))) else { continue };
        // Of a couple one works at it, and a beginner does a third of what he will. They are not all
        // taken on in one week: by the next some of the places may be gone.
        let n = (gap / (town.times.day_hours * raw * 0.5) * ctx.given(&CALLED_A_WEEK)).max(1.0);
        out.push(Called { group: g.id, trade: TradeId::new(t), n: n.min(0.5 * g.grown_ups() as f64) as f32 });
    }
    out
}

/// Hours in a working year here.
pub(crate) fn year(town: &Town) -> f64 {
    town.times.day_hours * cost::WORK_DAYS
}

/// Which part of what a group does in its trade now it will still do when somebody who begins to learn it
/// today has learnt it. By their ages: the clerks of a small town are often all of about one age, and when
/// they go it is within a few years.
fn still_there(ctx: &Ctx, g: &Group, trade: &crate::kit::TradeKit) -> f64 {
    let wait = trade.work + 1.0;
    let at = |years: f64| g.grown.iter().map(|c| (c.n[0] + c.n[1]) as f64 * ctx.ages.does(ctx.age(c.born) + years, trade.strength)).sum::<f64>();
    let (now, then) = (at(0.0), at(wait));
    // Those who die meanwhile have left it as well.
    if now > 0.0 { (then / now).min(1.0) * maths::exp(-ctx.ages.grown * wait) } else { 1.0 }
}

/// Whatever is learnt in less than so many years anybody may try, without having seen somebody live by it.
const SEEN_WITHIN: f64 = 1.0;

/// What the town knows of each trade, once a week: what it pays, how many have it, how many
/// are learning it, and what will be left of the pay when those are ready.
pub(crate) fn town_trades(ctx: &Ctx, town: &mut Town, groups: &[Group]) {
    let kit = ctx.kit;
    let day = town.times.day_hours;
    let mut now = vec![TradeNow::default(); kit.trades.len()];
    // Of those who know each trade, hours a day of the ones who will still be at it when somebody who
    // begins to learn it now is ready.
    let mut stays = vec![0.0f64; kit.trades.len()];
    for g in groups {
        for j in &g.holds.jobs {
            let n = &mut now[j.trade.index()];
            (n.jobs, n.hired) = (n.jobs + j.hours as f64, n.hired + j.hours as f64);
        }
        if let Some(t) = g.kind.trade {
            now[t.index()].hands += g.sums.able.own as f64;
            stays[t.index()] += g.sums.able.own as f64 * still_there(ctx, g, kit.trade(t));
        }
        let her = (g.sums.able.other * g.sums.able.her_part) as f64;
        if let Some(t) = g.habits.other { (now[t.index()].hands, stays[t.index()]) = (now[t.index()].hands + g.sums.able.other as f64 - her, stays[t.index()] + g.sums.able.other as f64 - her); }
        if let Some(t) = g.habits.hers.or(g.habits.other) { (now[t.index()].hands, stays[t.index()]) = (now[t.index()].hands + her, stays[t.index()] + her); }
        for k in &g.kids {
            if let Some(t) = k.trade {
                now[t.index()].learners += (k.n[0] + k.n[1]) as f64 * day;
            }
        }
        for b in &g.sums.benches {
            // Hours at one's own bench are a place in the trade like any other.
            if let Some(t) = b.trade { now[t.index()].jobs += b.hours / books::WORKING_DAYS as f64; }
        }
        for s in &g.holds.shops {
            if let Some(t) = s.trade { now[t.index()].jobs += s.hours as f64; }
        }
        // And so are those on one's own ground.
        if let Some(t) = kit.field {
            now[t.index()].jobs += g.on_ground().iter().sum::<f64>();
        }
    }
    let hand = cost::a_whole_hand(ctx.look.givens, ctx.look.board);
    let seen = |t: usize| -> Option<f64> {
        let line = &ctx.look.board.wares[(town.id, kit.trades[t].ware)];
        // What a crumb of it fetched is no wage. Where nobody has been taken on this month it is what those would come for who stand there, or what the last ones were promised.
        if line.sold.0.to_f64() < hand { return cost::is_hired(&ctx.look, town.id, TradeId::new(t)).then(|| cost::wage(&ctx.look, town.id, TradeId::new(t))); }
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
        // Hours lacking at the old wage: once it has climbed, `unmet` no longer shows them. At one market, for they are asked for at each again.
        n.short = line.lacking().a_week().0;
        n.learners += crate::studies::will_come(ctx, t, groups.iter().map(|g| g.heads() as f64).sum()) * day;
        let there = stays[t] + n.learners;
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
        // All who know it cannot live by one thing of which little is wanted, nor can all who are learning
        // it: a bench has so many places as well as a master. And nobody sends a child to school for years on
        // the strength of what would be given for a thing in vain: the pay that is seen is what those who sit
        // there have really had, and where nobody does, no more than such learning is worth anywhere. What some
        // would give for a book copied by hand is ten times a clerk's wage, and nobody copies more than one.
        let hands = there * books::WORKING_DAYS as f64;
        let hoped = town.crafts.iter().filter(|c| c.trade == Some(TradeId::new(t))).map(|c| c.brings(hands)).fold(0.0, f64::max);
        let (had, sat) = groups.iter().flat_map(|g| &g.sums.benches).filter(|b| b.trade == Some(TradeId::new(t))).fold((0.0, 0.0), |(had, sat), b| (had + b.brings(), sat + b.hours));
        n.bench = if sat > 0.5 { hoped.min(had / sat) } else if trade.school + trade.work < SEEN_WITHIN { hoped } else { hoped.min(n.hour) };
        let an_hour = f64::max(n.hour * n.place, n.bench);
        for sex in [WOMEN, MEN] {
            n.pay[sex] = an_hour * hours * effect(ctx, town, sex, trade.strength);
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
            hands += g.sums.able.hands as f64;
            // Bread from one's own field is worth what it costs in the shop this week, to whoever
            // cannot buy any there.
            let eats = kit.food.map_or(0.0, |w| g.sums.own.food as f64 * g.sums.wants[w].plan as f64 * town.shelf.aisles.get(w).map_or(0.0, |a| a.least));
            brings += ctx.look.board.holds(g.id).map_or(0.0, |h| h.brings.to_f64().0.max(eats));
        }
        let own = if hands > 0.0 { brings / hands * town.land.place } else { 0.0 };
        let works = [WOMEN, MEN].map(|sex| own * effect(ctx, town, sex, kit.trade(t).strength));
        for (pay, own) in town.trades[t.index()].pay.iter_mut().zip(works) { *pay = pay.max(own); }
    }
}
