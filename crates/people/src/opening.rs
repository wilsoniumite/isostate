//! Who lives in the old country on the first day.
//!
//! The ages are those that the dangers of the time leave alive. By what people live is said by
//! the one plan of the first day ([`board::TownYear`]): as many of each trade as have the hours
//! that it is wanted for, smiths and spinners, clerks and teachers, masters and landlords, and
//! those who are left over, who have a cottage and wait for the harvest. Of the work that is done
//! at home each group has the bench that the plan gives it, with its stuff and with what it made
//! lately, and in its house stands what somebody with that income has.

use crate::given::*;
use crate::group::{Cell, Group, Kid, Kind, MEN, WOMEN, decade};
use crate::kit::Kit;
use crate::group::{RELIEF, RENTS, SALES, SHARES, WAGES};
use crate::making;
use crate::near::{IN_TOWN, ON_THE_LAND};
use crate::town::{Ages, Ctx, Town, year_of};
use crate::working::hands;
use crate::{People, Place, TAG_OPEN};
use base::*;
use board::{BORN_WITHIN, FirstTown, FolkYear, LivesOn, Look, Opening, TownYear, Tray, WorkPlace};
use books::BookAct;
use std::sync::Arc;

/// A way of living, and how many of a hundred grown people live by it.
struct Way<'a> {
    folk: &'a FolkYear,
    /// The decades of birth in which there are such people, the first of them and how many. A trade
    /// that feeds a dozen in a town has them all of about one age, and the next town of another.
    born: (i16, i16),
    /// What of all grown people that is, in those decades.
    share: f64,
    /// Pounds a year beside what everybody here has.
    rich: f64,
}

pub(crate) fn open(look: &Look, opening: &Opening, tray: &mut Tray) -> People {
    let kit = Kit::new(look.facts, look.givens);
    let mut me = People { laid_out: true, sea: crate::Sea { open: opening.beginning.settlers, ..Default::default() }, ..People::default() };
    if opening.beginning.start != board::Start::NewLand { me.studies.waits = Some(look.day); }
    let ages = Ages::new(look.givens);
    {
        let ctx = Ctx::new(*look, &kit, &[], &[], &ages);
        let by_age = self::ages(look, opening);
        for (i, first) in opening.towns.iter().enumerate() {
            let id = TownId::new(i);
            let key = key_of(&first.name).and(first.at.x as i64 as u64).and(first.at.y as i64 as u64);
            let warmth = look.land.tract_at(first.at).and_then(|t| look.land.tracts.get(t)).map_or([10.0; 12], |t| t.warmth_c);
            let mut town = Town::plain(&ctx, id, key, warmth);
            // What a room is let for in the plan. Nobody has let one yet, and without it everybody would reckon on this evening
            // as if he lived for nothing: in 1900 a fifth of the purse was spent twice.
            let rent = crate::usual::first_rent(&ctx, id);
            (town.shelf.rent, town.shelf.rents) = (rent, [rent; 2]);
            if opening.past.lives > 0.0 { town.expected_to_live = opening.past.lives; }
            if let Some(year) = opening.year.get(i) { crate::hours::settle(&ctx, &mut town, year.custom); }
            if let Some(year) = opening.year.get(i) { settle(&ctx, first, year, &by_age, &mut town, &mut me.places, tray); }
            for g in &mut town.groups { g.means.plans = opening.past.plans as f32; }
            me.towns.push(town);
        }
    }
    me.kit = Some(Arc::new(kit));
    me
}

fn settle(ctx: &Ctx, first: &FirstTown, year: &TownYear, ages: &[f64], town: &mut Town, places: &mut Table<GroupId, Place>, tray: &mut Tray) {
    let people = first.people + first.country_people;
    if people == 0 {
        return;
    }
    // It is the last evening of the year before, and those of whom the table says that they are not yet one were born in that year. As long as this was the year of the evening
    // itself the youngest were of 1748 and the next of 1750, and in 1763 nobody came to fourteen.
    let this_year = year_of(ctx.day + 1).floor() as i16;
    let by_age = share_out(people as i64, ages);
    // Those who have a household of their own.
    let grown = |age: usize, n: i64| (n as f64 * maths::ease(14.0, 27.0, age as f64)).round() as i64;
    let mut decades: Vec<(i16, i64)> = Vec::new();
    for (age, n) in by_age.iter().enumerate() {
        let born = decade(this_year - 1 - age as i16);
        match decades.last_mut() {
            Some(d) if d.0 == born => d.1 += grown(age, *n),
            _ => decades.push((born, grown(age, *n))),
        }
    }
    let ways = ways(ctx, town, year, &decades);

    let mut groups: Vec<(Kind, usize, Vec<Cell>, Vec<Kid>)> = Vec::new();
    let find = |groups: &mut Vec<(Kind, usize, Vec<Cell>, Vec<Kid>)>, way: usize, born: i16| -> usize {
        let kind = Kind { town: town.id, lives: ways[way].folk.lives, trade: ways[way].folk.trade, born };
        match groups.iter().position(|g| g.0 == kind) {
            Some(n) => n,
            None => {
                groups.push((kind, way, Vec::new(), Vec::new()));
                groups.len() - 1
            }
        }
    };
    // Grown people first, then the children, who go to parents of a likely age.
    let mut at_home: Vec<(i16, i64)> = Vec::new();
    // What each way of living has had too few or too many of so far. Of a year's people there may be
    // half a teacher, and if each year were rounded by itself there would never be one.
    let mut owed = vec![0.0f64; ways.len()];
    for (age, n) in by_age.into_iter().enumerate() {
        let born = this_year - 1 - age as i16;
        let stay = n - grown(age, n);
        let here = decade(born);
        let shares: Vec<f64> = ways.iter().map(|w| if (w.born.0..=w.born.1).contains(&here) { w.share } else { 0.0 }).collect();
        if stay > 0 {
            at_home.push((born, stay));
        }
        let odd = (n - stay) % 2 * ctx.look.chance.who(town.key).why("a woman or a man").nth(born as i64).happens(0.5) as i64;
        for (sex, n) in [(WOMEN, (n - stay) / 2 + odd), (MEN, (n - stay) - (n - stay) / 2 - odd)] {
            let all: f64 = shares.iter().sum::<f64>().max(1e-9);
            let due: Vec<f64> = shares.iter().zip(&owed).map(|(s, o)| if *s > 0.0 { (n as f64 * s / all + o).max(0.0) } else { 0.0 }).collect();
            let out = share_out(n, &due);
            for (o, (s, m)) in owed.iter_mut().zip(shares.iter().zip(&out)) { if *s > 0.0 { *o += n as f64 * s / all - *m as f64; } }
            for (way, n) in out.into_iter().enumerate().filter(|(_, n)| *n > 0) {
                let at = find(&mut groups, way, decade(born));
                let cells = &mut groups[at].2;
                match cells.iter_mut().find(|c| c.born == born) {
                    Some(c) => c.n[sex] += n as u32,
                    None => {
                        let mut c = Cell { born, ..Cell::default() };
                        c.n[sex] = n as u32;
                        cells.push(c);
                    }
                }
            }
        }
    }
    // Of an odd number one more is a girl or a boy, as it falls. All of them were boys once: ninety girls to a hundred boys in an old
    // country, and on new land forty-seven.
    let sexes = |n: i64, whose: &str, nth: i64| -> [u32; 2] { let odd = n % 2 * ctx.look.chance.who(town.key).why(whose).nth(nth).happens(0.5) as i64; let mut out = [0; 2]; (out[WOMEN], out[MEN]) = ((n / 2 + odd) as u32, (n - n / 2 - odd) as u32); out };
    for (born, n) in at_home {
        // Mothers of every age at which children are born, by how many are born then.
        let homes: Vec<(usize, f64)> = groups
            .iter()
            .enumerate()
            .map(|(i, g)| {
                let women: f64 = g.2.iter().map(|c| c.n[WOMEN] as f64 * Ages::at(&ctx.ages.bears, (born - c.born) as f64)).sum();
                (i, women)
            })
            .collect();
        let weights: Vec<f64> = homes.iter().map(|h| h.1).collect();
        let sent = share_out(n, &weights);
        let all: i64 = sent.iter().sum();
        for (i, m) in sent.into_iter().enumerate() {
            // Whoever has no parents of a likely age here lives with the first household.
            let m = m + if i == 0 { n - all } else { 0 };
            if m <= 0 {
                continue;
            }
            let way = &ways[groups[i].1];
            let age = (this_year - born) as f64;
            let trade = if age >= ctx.given(&TAKES_UP_AT) { way.folk.trade.or(ctx.kit.common) } else { None };
            let learnt = trade.map_or(0.0, |t| ctx.kit.trade(t).work.min((age + 1.0 - ctx.given(&TAKES_UP_AT)).max(0.0)));
            groups[i].3.push(Kid { born, n: sexes(m, "a girl or a boy", born as i64 * 10_000 + i as i64), school: (way.folk.school * ctx.given(&AS_PARENTS)).min((age - ctx.given(&SCHOOL_FROM)).max(0.0)) as f32, trade, learnt: learnt as f32 });
        }
    }

    for (kind, way, grown, kids) in groups {
        let way = &ways[way];
        let id = places.add(Place { town: town.id, into: None });
        let key = kind.key(town.key, kind.trade.map(|t| ctx.look.facts.trades[t].key), ctx.day);
        let mut g = Group::new(id, kind, key, ctx.look.chance, ctx.day, ctx.look.givens, ctx.kit);
        // How they grew up is told from how they live, once that is known.
        g.habits.grew = false;
        if kind.trade.is_some() && kind.trade == ctx.kit.serves { g.sums.roofs.serves = 1.0; }
        (g.grown, g.kids) = (grown, kids);
        g.tidy();
        // Who lives with whom, as people of the time have always married.
        crate::couples::as_ever(ctx, &mut g, |age| maths::ease(14.0, 27.0, age));
        g.means.school = way.folk.school as f32;
        g.habits.school_to = (ctx.given(&SCHOOL_FROM) + way.folk.school * ctx.given(&AS_PARENTS)) as f32;
        g.means.learnt = crate::learning::knows(ctx, town, kind.trade);
        g.means.skill = FIRST_SKILL;
        hands(ctx, town, &mut g);
        let heads = g.heads() as f64;
        // What it lives on until it has seen a few weeks of its own.
        let third = match kind.lives { LivesOn::Property => RENTS, LivesOn::Savings => RELIEF, _ => SHARES };
        for (kind, pounds) in [(WAGES, way.folk.income[0]), (SALES, way.folk.income[1]), (third, way.folk.income[2])] { g.sums.income[kind] = (pounds.0 * heads) as f32; }
        g.coming.first = Some(Coin::from_f64(heads * ctx.given(&FIRST_COIN) * way.rich));
        for (n, gate) in ctx.kit.gates.iter().enumerate() {
            if let crate::kit::Gate::Joined(h) = gate { g.habits.gates[n] = way.folk.joined.iter().find(|j| j.0 == ctx.kit.goods[*h as usize].good).map_or(0.0, |j| j.1) as f32; }
        }
        g.means.healed = crate::cures::as_ever(ctx.kit, &way.folk.uses, &way.folk.stands);
        let new_land = year.new_land;
        g.coming.fed_first = new_land;
        // No two larders are equally full, or everybody would be back at the market in the same week.
        let differ = ctx.given(&LARDERS_DIFFER);
        let full = ctx.look.chance.who(key).why("how full the larder is").between(1.0 - differ, 1.0 + differ);
        g.coming.given = way.folk.stands.iter().map(|(good, n)| (*good, Amount::from_f64(n * heads))).filter(|x| x.1.is_some()).collect();
        let mut lies: Vec<(GoodId, f64)> = laid_in(&ctx.look, ctx.kit, town.id, &way.folk.uses, new_land).into_iter().map(|(g, [trip, kept])| (g, trip + kept)).collect();
        for (good, n) in &mut lies { if let Some(b) = year.brought.iter().find(|b| b.0 == *good) { *n = n.max(way.folk.uses.iter().find(|u| u.0 == *good).map_or(0.0, |u| u.1.0 * b.1)); } }
        g.coming.given.extend(lies.into_iter().map(|(good, n)| (good, Amount::from_f64(n * heads * full))).filter(|x| x.1.is_some()));
        // Counted and reckoned on days of their own from the first weeks on.
        let ago = |why: &str, every: f64| ctx.day - (ctx.look.chance.who(key).why(why).unit() * every) as i32;
        g.days.counted = ago("first count", ctx.given(&COUNTS_DAYS));
        g.days.looked_round = ago("first look", ctx.given(&LOOKS_ROUND_DAYS));
        g.days.thought = ago("first thought", ctx.given(&THINKS_DAYS));
        g.days.reckoned = ctx.day - 1000;
        tray.book(Party::Group(id), TAG_OPEN, BookAct::Open { owner: Party::Group(id), town: town.id });
        town.groups.push(g);
    }
    seat(ctx, year, town);
}

/// The hours that everybody in a town has for hire on the evening on which the country is laid out:
/// those of their trade that they do not sit at a bench of their own, and those of sons, wives and
/// whoever has not learnt it, for work that anybody can do. Farmers give what their own ground asks for
/// first. What the others can do goes to the trades that want more of it than live by it.
pub(crate) fn for_hire(ctx: &Ctx, town: &mut Town, year: &TownYear, tray: &mut Tray) {
    let quick: Vec<usize> = (0..ctx.kit.trades.len()).filter(|t| ctx.kit.trades[*t].quick).collect();
    let mut open: Vec<f64> = quick.iter().map(|t| year.wanted.get(*t).map_or(0.0, |h| h.0) / cost::WORK_DAYS).collect();
    let bench = |g: &Group| crate::working::at_bench(g).0;
    // What their own ground asks for in these weeks they have looked over like every week.
    let ground = |g: &Group| g.on_ground()[1];
    let mut groups = std::mem::take(&mut town.groups);
    for g in &mut groups { crate::own::week(ctx, town, g, &mut Tray::new()); }
    town.groups = groups;
    // Those who live by such work are there already.
    for g in &town.groups {
        if let Some(n) = quick.iter().position(|t| g.kind.trade == Some(TradeId::new(*t))) { open[n] -= g.sums.able.own as f64; }
    }
    for g in &mut town.groups {
        // Where most is still wanted; where nothing is, where most of it is.
        let most = |n: &usize| (open[*n].max(0.0), year.wanted.get(quick[*n]).map_or(0.0, |h| h.0));
        if let Some(n) = (0..quick.len()).max_by(|a, b| { let (a2, b2) = (most(a), most(b)); a2.0.total_cmp(&b2.0).then(a2.1.total_cmp(&b2.1)).then(b.cmp(a)) }) {
            g.habits.other = Some(TradeId::new(quick[n]));
            open[n] -= g.sums.able.other as f64;
        }
        if let Some(folk) = year.folk.iter().find(|f| f.lives == g.kind.lives && f.trade == g.kind.trade && f.servants.is_some()) {
            crate::servants::as_ever(ctx, town.id, g, folk.servants.0 * g.heads() as f64 / cost::WORK_DAYS, tray);
        }
        let Some(purse) = g.purse else { continue };
        let taken = bench(g) + ground(g);
        // Those who have a shop of their own are in it.
        let shop = g.in_shops();
        let (own, other) = ((g.sums.able.own - shop[0]) as f64, (g.sums.able.other - shop[1]) as f64);
        let stays = 1.0 - (taken / (own + other).max(1e-9)).min(1.0);
        for (trade, hours) in [(g.kind.trade, own * stays), (g.habits.other, other * stays)] {
            let (Some(trade), amount) = (trade, Amount::from_f64(hours)) else { continue };
            if hours < 1.0 { continue; }
            let least = Price::from_f64(cost::wage(&ctx.look, town.id, trade));
            tray.ask(town.id, ctx.kit.trade(trade).ware, market::Ask { who: g.party(), purse, store: None, amount, least, each: None, what: None });
        }
    }
}

/// The week that was: the first morning is no beginning. Everybody has sat down over the purse in the last
/// month and knows what he means to buy, and had it these last weeks; a bench has sold last week what it
/// sells every week. Without that nobody would buy anything until he had reckoned for the first time, and
/// every bench would take its first days, on which no market had met yet, for a week without a buyer: they
/// stood still on the first morning, all of them, and with them whoever sold them their stuff.
pub(crate) fn last_week(ctx: &Ctx, town: &Town, year: &TownYear, g: &mut Group, tray: &mut Tray) {
    let Some(purse) = g.purse else { return };
    g.sums.last_coin = ctx.look.books.coin(purse);
    g.coming.coin_comes = None;
    // And the rent is paid out of it, by all who do not live in a house of their own.
    if let Some(folk) = year.folk.iter().find(|f| f.lives == g.kind.lives && f.trade == g.kind.trade) {
        let rents = folk.rooms * g.heads() as f64 * crate::roofs::tenants(g);
        g.sums.rooms = g.sums.roofs.rooms() + rents as f32;
        g.sums.rent = (rents * town.shelf.rent.a_year().0) as f32;
    }
    crate::purse::heads(ctx, town, g);
    crate::purse::reckon(ctx, town, g, tray);
    // What it rents it hears of tonight, when the leases are written.
    let lived_in = g.sums.rooms;
    g.sums.rooms = g.sums.roofs.rooms();
    // He has long worked for what the plan pays him, so an hour of rest is worth no more to him than the worst paid
    // hour of it. Those with fewer mouths to feed would ask a fifth more than anybody gives, and with them
    // half of the yarn of a town would stay on its shelves.
    let full = town.times.rest * maths::exp(-g.habits.ln_worth);
    let hours = year.folk.iter().find(|f| f.lives == g.kind.lives && f.trade == g.kind.trade).map(|f| f.hours);
    let hired = g.kind.trade.filter(|_| hours.is_some_and(|h| h.hire + h.land > 0.0)).map(|t| cost::wage(&ctx.look, town.id, t));
    let least = g.sums.benches.iter().map(|b| b.pays(ctx, town)).filter(|p| *p > 0.0).chain(hired).fold(f64::INFINITY, f64::min);
    if least.is_finite() && full > 0.0 { g.habits.rests = (least / full).min(1.0) as f32; }
    g.days.reckoned = ctx.day - (ctx.look.chance.who(g.key).why("first reckoning").unit() * ctx.given(&RECKONS_DAYS)) as i32;
    for w in &mut g.sums.wants { w.had = w.plan; }
    // A roof is no purchase of last week: he has lived under it for years. Without that nobody had a room on any page for
    // the first months. (Servants who live in are not among the heads of this want.)
    if let Some(r) = ctx.kit.room { g.sums.wants[r].had = lived_in * (1.0 - crate::servants::live_in(ctx, g)) as f32; }
    // Its own day of the week comes in so many days. Of the week that ends then, this part lies before the first
    // morning.
    let visit = making::days_to(ctx, g);
    let before = 1.0 - visit as f64 / 7.0;
    let weeks = rate::WEEKS_IN_YEAR;
    let come = |good: GoodId| (1..visit).any(|n| town.shelf.weekday[ctx.look.facts.ware(facts::Ware::Good(good)).index()] as i32 == (ctx.day + n).of_week());
    let sales: f64 = g.sums.benches.iter().map(|b| b.a_week() - b.pays_for_stuff(ctx, town, |_| false)).sum();
    for (kind, came) in g.sums.week.came.iter_mut().enumerate() {
        let a_week = g.sums.income[kind] as f64 / weeks;
        // What a bench sells comes on the market days of its goods, and the rest on any day.
        *came += Coin::from_f64((a_week - if kind == SALES { sales } else { 0.0 }).max(0.0) * before);
    }
    for b in &mut g.sums.benches {
        g.sums.week.came[SALES] += b.sold_last_week(come);
        g.sums.week.stuff += Coin::from_f64(b.pays_for_stuff(ctx, town, come));
    }
}

/// The rooms that everybody in a town has lived in for years, on the evening on which the country is laid
/// out: as many as the plan gives a household like theirs, in the streets or in the lanes by where its work is, as it would look for them on any
/// other day ([`crate::near`]). It is known by now who works for whom. The rents of the two lie so far apart that as large a part of the
/// rooms is let in the one as in the other: if more people had their work in the town than its streets were laid for, rooms there have been
/// dear for years, and who can live elsewhere does.
///
/// They were laid for so many people and the villages for the rest. When rooms were given out to whoever stood first in line, the town was full to
/// the last one while three in ten stood empty in the villages, and in the largest region 168,000 people slept where 114,000 rooms had been built
/// for 126,000; they had gone by June.
pub(crate) fn roofs(ctx: &Ctx, town: &mut Town, year: &TownYear, tray: &mut Tray) {
    let look = &ctx.look;
    // Whoever has only just come ashore has no field yet, and sleeps where there is a roof.
    let near: Vec<[f32; 2]> = town.groups.iter().map(|g| if year.new_land { [0.0; 2] } else { crate::near::works_at(ctx, town, g).map(|n| n as f32) }).collect();
    for (g, near) in town.groups.iter_mut().zip(near) { g.means.near = near; }
    let (mut rooms, mut by_foot, mut far) = ([0.0f64; 2], 0.0, 0.0);
    for (id, s) in look.land.streets.iter().filter(|(_, s)| s.town == town.id && s.gone.is_none()) {
        let n = s.houses.iter().map(|h| cost::rooms_in(look.facts, h.build, h.storeys) * h.for_others() as f64).sum::<f64>();
        let lane = look.board.lane_of.get(id).copied().flatten();
        rooms[lane.is_some() as usize] += n;
        let Some((v, t)) = lane.and_then(|v| look.board.villages.get(v)).zip(look.board.towns.get(town.id)) else { continue };
        if !t.is_out(v.at) { by_foot += n; }
        far += n * v.at.far(t.middle) / 1000.0;
    }
    // Nobody has counted the way to market yet, nor the dead.
    let usual = crate::usual::first_rent(ctx, town.id).a_year().0;
    let way = crate::near::Way::of(ctx, town, far / rooms[ON_THE_LAND].max(1.0) * ctx.given(&STREETS_WIND), usual / ctx.given(&TAKES_IN));
    let near = by_foot / rooms[ON_THE_LAND].max(1.0);
    let choice = |g: &Group, rooms: f64| crate::near::Choice { near, way: way.pounds * g.sums.able.hands as f64 / rooms.max(1.0), ..Default::default() };
    // What each would have in all, less what is his own. Servants sleep where they serve.
    let line: Vec<(&Group, f64)> = town.groups.iter().filter_map(|g| {
        let folk = year.folk.iter().find(|f| f.lives == g.kind.lives && f.trade == g.kind.trade)?;
        Some((g, folk.rooms * g.heads() as f64 * (1.0 - crate::servants::live_in(ctx, g)) * crate::roofs::tenants(g)))
    }).collect();
    let wanted = |rents: [f64; 2]| line.iter().fold([0.0f64; 2], |s, (g, n)| { let part = choice(g, *n).in_town(look.givens, g.means.near, rents); [s[0] + n * part, s[1] + n * (1.0 - part)] });
    // Pounds a year. Found by halving, between a tenth of the one and ten times.
    let (mut low, mut high) = (maths::ln(0.1), maths::ln(10.0));
    for _ in 0..30 {
        let middle = (low + high) / 2.0;
        let [a, b] = wanted([usual * maths::exp(middle), usual]);
        if a * rooms[ON_THE_LAND].max(1.0) > b * rooms[IN_TOWN].max(1.0) { low = middle } else { high = middle }
    }
    let beside = [usual * maths::exp((low + high) / 2.0), usual];
    // On the mean they are what the plan of the first day reckoned with.
    let [a, b] = wanted(beside);
    let by = usual * (a + b) / (beside[0] * a + beside[1] * b).max(1e-9);
    let rents = beside.map(|r| r * by);
    town.shelf.rents = rents.map(|r| ByYear::of(r).a_month());
    let days = (ctx.given(&LEASE_YEARS) * rate::YEAR) as i32;
    for (g, n) in line {
        let Some(purse) = g.purse else { continue };
        let part = choice(g, n).in_town(look.givens, g.means.near, beside);
        for (ware, rent, rooms) in [(ctx.kit.rooms, rents[IN_TOWN], n * part), (ctx.kit.lanes, rents[ON_THE_LAND], n * (1.0 - part))] {
            let rooms = Amount::from_f64(rooms);
            if !rooms.is_some() { continue; }
            let none = (Price::default(), Amount::NONE);
            tray.bid(town.id, ware, market::Bid { who: g.party(), purse, store: None, steps: [(Price::from_f64(rent / 12.0), rooms), none, none, none], spend: Coin::NONE, days, pledge: None });
        }
    }
}

/// Work that the plan leaves to be done at home.
struct AtHome {
    recipe: RecipeId,
    /// Whose work it is, and hours a week of practised hands that nobody has yet.
    trade: Option<TradeId>,
    hours: f64,
    practised: f64,
}

/// Gives every group the benches at which it has always sat, with the stuff for some weeks and with
/// what it has made and not sold yet.
///
/// First those whose trade a thing is: a smith makes the ploughs, and all that smiths make has its part of them.
/// Then everybody else who has hours for it, for whatever is still to be done, the largest first.
fn seat(ctx: &Ctx, year: &TownYear, town: &mut Town) {
    let weeks = rate::WEEKS_IN_YEAR;
    let mut open: Vec<AtHome> = year
        .work
        .iter()
        .filter(|w| w.place == WorkPlace::Home)
        .map(|w| {
            let r = &ctx.look.facts.recipes[w.recipe];
            let practised: f64 = w.hours.iter().map(|h| h.1).sum();
            AtHome { recipe: w.recipe, trade: making::whose(r), hours: w.runs.0 * practised / weeks, practised: r.hours.iter().map(|h| h.hours).sum::<f64>().max(1e-9) }
        })
        .collect();
    open.sort_by(|a, b| b.hours.total_cmp(&a.hours).then(a.recipe.cmp(&b.recipe)));
    let mut groups = std::mem::take(&mut town.groups);
    // Hours a week that each has for it: that part of all its hours which the plan gives to those who live like it, and
    // what they would rather rest stays their own. By heads a family with many small children would have had more to do
    // there than hours in the day. A landlord's wife does not spin for a weaver.
    let part = |g: &Group| {
        let Some(h) = year.folk.iter().find(|f| f.lives == g.kind.lives && f.trade == g.kind.trade).map(|f| f.hours) else { return 0.0 };
        h.bench / (h.land + h.hire + h.bench + h.left).max(1e-9)
    };
    let mut spare: Vec<f64> = groups.iter().map(|g| part(g) * (g.sums.able.own + g.sums.able.other + g.sums.able.kitchen) as f64 * cost::WORK_DAYS / weeks).collect();
    let slow = |g: &Group, w: &AtHome| making::hours_of(ctx, g, w.recipe).map(|h| h / w.practised);
    // Sits down for no more than so many hours of practised hands.
    let sit = |n: usize, w: &mut AtHome, most: f64, groups: &mut [Group], spare: &mut [f64]| -> bool {
        let Some(slow) = slow(&groups[n], w) else { return false };
        let does = spare[n].min(most * slow);
        if does < 1.0 || groups[n].sums.benches.len() >= making::BENCHES || groups[n].sums.benches.iter().any(|b| b.steps.first().is_some_and(|s| s.recipe == w.recipe)) { return false; }
        let Some((mut bench, stuff)) = making::as_ever(ctx, town, &groups[n], w.recipe, does) else { return false };
        // The same holds for the stuff of a bench: iron for the smith, until somebody smelts some.
        let stuff: Vec<(GoodId, Amount)> = stuff.into_iter().map(|(good, n)| (good, year.brought.iter().find(|b| b.0 == good).map_or(n, |b| n.max(Amount::from_f64(bench.a_week_of(good) * weeks * b.1))))).collect();
        for (good, n) in &stuff { if bench.works_up(*good) { bench.lays_by(*good, n.to_f64()); } }
        groups[n].sums.benches.push(bench);
        groups[n].coming.given.extend(stuff);
        spare[n] -= does;
        w.hours -= does / slow;
        true
    };
    let trades: Vec<TradeId> = { let mut all: Vec<TradeId> = open.iter().filter_map(|w| w.trade).collect(); all.sort_unstable(); all.dedup(); all };
    for trade in trades {
        let theirs: Vec<usize> = (0..groups.len()).filter(|n| groups[*n].kind.trade == Some(trade)).collect();
        let has: f64 = theirs.iter().map(|n| spare[*n]).sum();
        let asks: f64 = open.iter().filter(|w| w.trade == Some(trade)).filter_map(|w| Some(w.hours * slow(&groups[*theirs.first()?], w)?)).sum();
        let part = (has / asks.max(1e-9)).min(1.0);
        for w in open.iter_mut().filter(|w| w.trade == Some(trade)) {
            // Whoever has most hours left takes it, and what is too much for him the next.
            let mut wants = w.hours * part;
            for _ in 0..theirs.len() {
                let Some(n) = theirs.iter().copied().filter(|n| groups[*n].sums.benches.iter().all(|b| b.steps.first().is_none_or(|s| s.recipe != w.recipe))).max_by(|a, b| spare[*a].total_cmp(&spare[*b]).then(b.cmp(a))) else { break };
                let before = w.hours;
                if wants < 0.5 || !sit(n, w, wants, &mut groups, &mut spare) { break; }
                wants -= before - w.hours;
            }
        }
    }
    let order: Vec<u64> = groups.iter().map(|g| ctx.look.chance.who(g.key).why("who sits down first").draw()).collect();
    for w in &mut open {
        let mut tried = vec![false; groups.len()];
        while w.hours > 0.5 {
            // The nearest to what it takes, and rather too many hours than too few.
            let fits = |n: usize| -> Option<f64> {
                let needs = slow(&groups[n], w)? * w.hours;
                if spare[n] < 1.0 { return None; }
                Some(if spare[n] >= needs { 1.0 + needs / spare[n] } else { spare[n] / needs })
            };
            let best = (0..groups.len()).filter(|n| !tried[*n]).filter_map(|n| Some((n, fits(n)?))).max_by(|a, b| a.1.total_cmp(&b.1).then(order[b.0].cmp(&order[a.0])));
            let Some((n, _)) = best else { break };
            tried[n] = true;
            let hours = w.hours;
            sit(n, w, hours, &mut groups, &mut spare);
        }
    }
    town.groups = groups;
}

/// How many there are of each age: in a later year as births and deaths since have left them
/// ([`crate::Cohorts`]), else as the calendar begins.
pub(crate) fn ages(look: &Look, opening: &Opening) -> Vec<f64> {
    let all = if opening.past.ages.is_empty() { crate::Cohorts::begin(look.givens, crate::cohorts::USUAL, opening.beginning.full).ages() } else { opening.past.ages.clone() };
    if opening.beginning.start == board::Start::NewLand { who_goes(look, &all) } else { all }
}

/// Of the people of an old country, those who go where nobody has lived before, by age: as those move who move on any other day
/// ([`crate::moving::leaves`]), most of them between fifteen and thirty-five, and each child with its mother. So nobody lands who is
/// too old to clear a field, and there are more small children than half-grown ones.
fn who_goes(look: &Look, all: &[f64]) -> Vec<f64> {
    let (bears, late) = (Ages::new(look.givens).bears, look.given(&LATE_LEAVE));
    let goes = |age: usize| crate::moving::leaves(late, age as f64 + 0.5);
    let with_her = |child: usize| {
        let mothers = |part: &dyn Fn(usize) -> f64| (child..all.len()).map(|a| all[a] * Ages::at(&bears, (a - child) as f64) * part(a)).sum::<f64>();
        mothers(&goes) / mothers(&|_| 1.0).max(1e-12)
    };
    (0..all.len()).map(|age| all[age] * maths::lerp(with_her(age), goes(age), maths::ease(14.0, 27.0, age as f64))).collect()
}

/// By what the people of a town live, as the plan has it. `decades` are the grown people by when they
/// were born, the youngest first.
fn ways<'a>(ctx: &Ctx, town: &Town, year: &'a TownYear, decades: &[(i16, i64)]) -> Vec<Way<'a>> {
    let all: f64 = decades.iter().map(|d| d.1 as f64).sum::<f64>().max(1.0);
    let mean = year.folk.iter().map(|f| f.share * f.income.iter().map(|x| x.0).sum::<f64>()).sum::<f64>() / year.folk.iter().map(|f| f.share).sum::<f64>().max(1e-9);
    // Those at an age to work, from whom the few of a rare trade are taken.
    let least = ctx.given(&FEW) * 1.5;
    // The only doctor of a town is a man of forty and not one of seventy-five, or there is none two years later.
    let at_work = |born: i16| (20.0..ctx.given(&RESTS_FROM)).contains(&(ctx.now - born as f64 - BORN_WITHIN as f64 / 2.0));
    let working: Vec<(i16, i64)> = decades.iter().copied().filter(|d| at_work(d.0) && d.1 as f64 > least && d.1 as f64 > 0.05 * all).collect();
    let mut out = Vec::new();
    for (n, folk) in year.folk.iter().enumerate().filter(|f| f.1.lives != LivesOn::Savings) {
        let mut heads = folk.share * all;
        if working.is_empty() { continue; }
        // One man who mends clocks lives by something else as well, or there are a dozen here and none
        // in the next towns: in so many towns there is a household group of them as makes the number of
        // the plan right for the whole country.
        if heads < least {
            if !ctx.look.chance.who(town.key).why("whether there are any").nth(n as i64).happens(heads / least) { continue; }
            heads = least;
        }
        let many = (heads / least).floor().max(1.0) as usize;
        let (born, share) = if many >= working.len() {
            ((i16::MIN, i16::MAX), heads / all)
        } else {
            let luck = ctx.look.chance.who(town.key).why("of what age they are").nth(n as i64);
            let from = (luck.unit() * (working.len() - many + 1) as f64) as usize;
            let some = &working[from.min(working.len() - many)..][..many];
            let there: f64 = some.iter().map(|d| d.1 as f64).sum();
            let ends = some.iter().map(|d| d.0);
            ((ends.clone().min().unwrap_or(i16::MIN), ends.max().unwrap_or(i16::MAX)), heads / there.max(1.0))
        };
        out.push(Way { folk, born, share, rich: folk.income.iter().map(|x| x.0).sum::<f64>() / mean.max(1e-9) });
    }
    // Those at rest are the old: of each decade so many beside those who work as have stopped by that age.
    if let Some(folk) = year.folk.iter().find(|f| f.lives == LivesOn::Savings && f.share > 0.0) {
        for (born, _) in decades {
            let part = crate::learning::rests_by(ctx, town, ctx.now - *born as f64 - BORN_WITHIN as f64 / 2.0).min(0.99);
            let others: f64 = out.iter().filter(|w: &&Way| !matches!(w.folk.lives, LivesOn::Savings | LivesOn::Property | LivesOn::Business) && (w.born.0..=w.born.1).contains(born)).map(|w| w.share).sum();
            if part > 0.0 && others > 0.0 { out.push(Way { folk, born: (*born, *born), share: others * part / (1.0 - part), rich: folk.income.iter().map(|x| x.0).sum::<f64>() / mean.max(1e-9) }); }
        }
    }
    out
}

/// What lies in the house on the first day of what is used up, by what is used in a year: enough until it goes to market
/// again, which it does for each thing on days of its own and seldom for what takes little of the purse
/// ([`crate::shelf::every`]); and beyond that what a household keeps at other times ([`crate::stores`]) that has only
/// heard of shortages. What is eaten within days is bought when it is wanted.
/// Those who begin on new land have their food with them ([`larder`]).
pub(crate) fn laid_in(look: &Look, kit: &Kit, town: TownId, uses: &[(GoodId, ByYear<f64>)], new_land: bool) -> Vec<(GoodId, [f64; 2])> {
    let bill = Bill::of(look, kit, town, uses);
    let one = |(good, a_year): &(GoodId, ByYear<f64>)| {
        let a_year = a_year.0;
        let k = &kit.goods[kit.place(*good)?];
        let food = kit.food.is_some_and(|w| k.serves.iter().any(|s| s.0 == w));
        if food && new_land { return None; }
        let kept = bill.keeps(*good, k, a_year)?;
        // On the middle it is half way between two journeys, with the week of the journey still to go.
        let trip = 0.5 * (1.0 + crate::shelf::every(look.givens, a_year * bill.price(*good) / bill.all));
        Some((*good, [a_year * trip / rate::WEEKS_IN_YEAR, kept]))
    };
    uses.iter().filter_map(one).collect()
}

/// What of all that a household keeps against a bad year goes bad in a year, and is bought again. It is all that the reserve of an old country takes
/// of its fields: what is laid in was laid in long ago.
pub(crate) fn goes_bad(look: &Look, kit: &Kit, town: TownId, uses: &[(GoodId, ByYear<f64>)]) -> Vec<(GoodId, ByYear<f64>)> {
    let bill = Bill::of(look, kit, town, uses);
    let rots = uses.iter().map(|(g, n)| (*g, n.0, look.facts.goods[*g].spoils_a_day)).filter(|x| x.2 > 0.0);
    rots.filter_map(|(g, n, a_day)| Some((g, ByDay::of(bill.keeps(g, &kit.goods[kit.place(g)?], n)? * a_day).a_year()))).filter(|x| x.1.is_some()).collect()
}


/// What a household pays in a year for all that it uses, want by want.
struct Bill<'a> { look: &'a Look<'a>, kit: &'a Kit, town: TownId, wants: Vec<f64>, all: f64 }

impl<'a> Bill<'a> {
    fn of(look: &'a Look<'a>, kit: &'a Kit, town: TownId, uses: &[(GoodId, ByYear<f64>)]) -> Bill<'a> {
        let mut me = Bill { look, kit, town, wants: vec![0.0; kit.wants.len()], all: 0.0 };
        for (good, a_year) in uses {
            let bill = a_year.0 * me.price(*good);
            me.all += bill;
            if let Some(w) = kit.place(*good).and_then(|h| Self::want(&kit.goods[h])) { me.wants[w] += bill; }
        }
        me.all = f64::max(me.all, 1e-9);
        me
    }

    /// The want for which it is bought: sugar for the table, though it fills as well.
    fn want(k: &crate::kit::HomeGood) -> Option<usize> { k.serves.get(k.first as usize).map(|s| s.0) }

    fn price(&self, good: GoodId) -> f64 { self.look.board.wares.row(self.town).get(self.look.facts.ware(facts::Ware::Good(good)).index()).and_then(|l| l.price).map_or(0.0, Price::to_f64) }

    /// How much of a good it keeps beyond the next journey for it, of which it uses so much in a year. None of what is fresh or lasts.
    fn keeps(&self, good: GoodId, k: &crate::kit::HomeGood, a_year: f64) -> Option<f64> {
        if k.fresh || k.lasts > 0.0 { return None; }
        let w = Self::want(k)?;
        Some(a_year * crate::stores::at_first(self.look, self.kit, self.town, good, w, self.wants[w] / self.all, self.price(good)) / rate::WEEKS_IN_YEAR)
    }
}

/// Food for whoever has landed on new ground, until his first corn is reaped and threshed there: of what keeps, and grows in a
/// climate like this one with what is known on the first day. Those who go lay in no less, and some of them more (`full`, 1 for the
/// least): the first ships to Pennsylvania were told to bring provisions for the first year, and the loyalists who came to Upper Canada in
/// 1784 were fed for three (from memory, and read in short: comparison/reading/holdings.md, "Until the first returns" 6 to 18 months).
pub(crate) fn larder(look: &Look, kit: &Kit, warmth: &[f32; 12], mouths: f64, full: f64) -> Vec<(GoodId, Amount)> {
    let Some(food) = kit.food else { return Vec::new() };
    let cold = warmth.iter().copied().fold(f32::MAX, f32::min) as f64;
    let warm = warmth.iter().copied().fold(f32::MIN, f32::max) as f64;
    let mut found: Vec<(GoodId, f64)> = Vec::new();
    // Days until the last of it is in. In the south the year stands on its head.
    let mean = |months: [usize; 3]| months.iter().map(|m| warmth[*m]).sum::<f32>();
    let turned = if mean([11, 0, 1]) > mean([5, 6, 7]) { 6 } else { 0 };
    let mut days = 0.0f64;
    for (_, c) in look.facts.crops.iter().filter(|(_, c)| c.knows.iter().all(|i| look.board.knows(TownId(0), *i))) {
        let [a, b] = c.limits.coldest_month_c;
        let [x, y] = c.limits.warmest_month_c;
        if cold < a || cold > b || warm < x || warm > y {
            continue;
        }
        for &(grown, _) in &c.gives {
            // As it is, or as hands can make it eatable: grain into flour.
            let made = look.facts.find.used_by.get(grown).into_iter().flatten().filter_map(|r| {
                let r = &look.facts.recipes[*r];
                (r.at_home && r.knows.iter().all(|i| look.board.knows(TownId(0), *i)) && r.makes.len() == 1 && r.takes.len() == 1).then(|| r.main())
            });
            for good in std::iter::once(grown).chain(made) {
                let Some(h) = kit.place(good) else { continue };
                let k = &kit.goods[h];
                if let Some((_, much)) = k.serves.iter().find(|s| s.0 == food)
                    && !k.fresh
                    && k.spoils < 0.004
                    && found.iter().all(|f| f.0 != good)
                {
                    found.push((good, *much));
                    // Till the end of the month in which it is reaped.
                    let ends = ((c.reaped.0 as i32 + turned).rem_euclid(12) + 1) * calendar::DAYS_IN_YEAR / 12;
                    days = days.max((ends - look.day.of_year()).rem_euclid(calendar::DAYS_IN_YEAR) as f64);
                }
            }
        }
    }
    let need = kit.wants[food].least * 1.4 * mouths * (days + look.given(&NEW_CORN_DAYS)) / rate::YEAR * full;
    let each = need / found.len().max(1) as f64;
    found.into_iter().map(|(good, much)| (good, Amount::from_f64(each / much))).collect()
}
