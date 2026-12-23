//! Who lives in the old country on the first day.
//!
//! A guess, and meant to be no more: the ages are those that the dangers of the time leave
//! alive, and trades are common in the measure of how much work asks for them and how soon
//! they are learnt. The region then lives for some years unseen, and people find their own
//! places in it.

use crate::given::*;
use crate::group::{Cell, Group, Kid, Kind, MEN, WOMEN, decade};
use crate::kit::Kit;
use crate::town::{Ages, Ctx, Town, year_of};
use crate::working::year;
use crate::{People, Place, TAG_OPEN};
use base::*;
use board::{FirstTown, LivesOn, Look, Opening, Tray};
use books::BookAct;
use std::sync::Arc;

/// A way of living, and how many of a hundred grown people live by it.
struct Way {
    lives: LivesOn,
    trade: Option<TradeId>,
    share: f64,
    school: f64,
    /// Coin in its purse beside the usual.
    rich: f64,
}

pub(crate) fn open(look: &Look, opening: &Opening, tray: &mut Tray) -> People {
    let kit = Kit::new(look.facts, look.givens);
    let mut me = People { sea: crate::Sea { open: opening.beginning.settlers, ..Default::default() }, ..People::default() };
    let ages = Ages::new(look.givens);
    {
        let ctx = Ctx::new(*look, &kit, &[], &[], &ages);
        for (i, first) in opening.towns.iter().enumerate() {
            let id = TownId::new(i);
            let key = key_of(&first.name).and(first.at.x as i64 as u64).and(first.at.y as i64 as u64);
            let warmth = look.land.tract_at(first.at).and_then(|t| look.land.tracts.get(t)).map_or([10.0; 12], |t| t.warmth_c);
            let mut town = Town::plain(&ctx, id, key, warmth);
            settle(&ctx, first, &mut town, &mut me.places, tray);
            me.towns.push(town);
        }
    }
    me.kit = Some(Arc::new(kit));
    me
}

fn settle(ctx: &Ctx, first: &FirstTown, town: &mut Town, places: &mut Table<GroupId, Place>, tray: &mut Tray) {
    let people = first.people + first.country_people;
    if people == 0 {
        return;
    }
    let ages = ages(ctx);
    let whole: f64 = ages.iter().sum();
    // Grown people in a tenth part of the ages, at their fullest: how finely trades can be
    // told apart here without groups of three.
    let fullest: f64 = people as f64 * ages[20..30].iter().sum::<f64>() / whole;
    let country = first.country_people as f64 / people as f64;
    let ways = ways(ctx, country, fullest);
    let shares: Vec<f64> = ways.iter().map(|w| w.share).collect();
    let this_year = year_of(ctx.day).floor() as i16;

    let mut groups: Vec<(Kind, usize, Vec<Cell>, Vec<Kid>)> = Vec::new();
    let find = |groups: &mut Vec<(Kind, usize, Vec<Cell>, Vec<Kid>)>, way: usize, born: i16| -> usize {
        let kind = Kind { town: town.id, lives: ways[way].lives, trade: ways[way].trade, born };
        match groups.iter().position(|g| g.0 == kind) {
            Some(n) => n,
            None => {
                groups.push((kind, way, Vec::new(), Vec::new()));
                groups.len() - 1
            }
        }
    };
    let by_age = share_out(people as i64, &ages);
    // Grown people first, then the children, who go to parents of a likely age.
    let mut at_home: Vec<(i16, i64)> = Vec::new();
    for (age, n) in by_age.into_iter().enumerate() {
        let born = this_year - 1 - age as i16;
        let stay = (n as f64 * (1.0 - maths::ease(14.0, 27.0, age as f64))).round() as i64;
        if stay > 0 {
            at_home.push((born, stay));
        }
        for (sex, n) in [(WOMEN, (n - stay) / 2), (MEN, (n - stay) - (n - stay) / 2)] {
            for (way, n) in share_out(n, &shares).into_iter().enumerate().filter(|(_, n)| *n > 0) {
                let at = find(&mut groups, way, decade(born));
                let cells = &mut groups[at].2;
                match cells.iter_mut().find(|c| c.born == born) {
                    Some(c) => c.n[sex] += n as u32,
                    None => {
                        let mut c = Cell { born, n: [0; 2] };
                        c.n[sex] = n as u32;
                        cells.push(c);
                    }
                }
            }
        }
    }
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
            let trade = if age >= ctx.given(&TAKES_UP_AT) { way.trade.or(ctx.kit.common) } else { None };
            let learnt = trade.map_or(0.0, |t| ctx.kit.trade(t).work.min((age + 1.0 - ctx.given(&TAKES_UP_AT)).max(0.0)));
            groups[i].3.push(Kid { born, n: [(m / 2) as u32, (m - m / 2) as u32], school: (way.school * 0.8).min((age - ctx.given(&SCHOOL_FROM)).max(0.0)) as f32, trade, learnt: learnt as f32 });
        }
    }

    let hours = year(town);
    for (kind, way, grown, kids) in groups {
        let way = &ways[way];
        let id = places.add(Place { town: town.id, into: None });
        let key = kind.key(town.key, kind.trade.map(|t| ctx.look.facts.trades[t].key), ctx.day);
        let mut g = Group::new(id, kind, key, ctx.look.chance, ctx.day, ctx.look.givens, ctx.kit);
        // How they grew up is told from how they live, once that is known.
        g.grew = false;
        (g.grown, g.kids) = (grown, kids);
        g.tidy();
        g.school = way.school as f32;
        g.school_to = (ctx.given(&SCHOOL_FROM) + way.school) as f32;
        g.learnt = crate::learning::knows(ctx, town, kind.trade);
        g.skill = 0.9;
        let heads = g.heads() as f64;
        // What it lives on until it has seen a few weeks of its own.
        g.income[crate::group::WAGES] = (g.grown_ups() as f64 * 0.6 * hours * ctx.given(&cost::given::FIRST_WAGE) * way.rich) as f32;
        g.first = Some(Coin::from_f64(heads * ctx.given(&FIRST_COIN) * way.rich));
        g.fed_first = true;
        // Counted and reckoned on days of their own from the first weeks on.
        let ago = |why: &str, every: f64| ctx.day - (ctx.look.chance.who(key).why(why).unit() * every) as i32;
        g.counted = ago("first count", ctx.given(&COUNTS_DAYS));
        g.looked_round = ago("first look", ctx.given(&LOOKS_ROUND_DAYS));
        g.thought = ago("first thought", ctx.given(&THINKS_DAYS));
        g.reckoned = ctx.day - 1000;
        tray.book(Party::Group(id), TAG_OPEN, BookAct::Open { owner: Party::Group(id), town: town.id });
        town.groups.push(g);
    }
}

/// How many are left alive at each age where dangers are those of 1750 and there are a few
/// more births than deaths.
fn ages(ctx: &Ctx) -> Vec<f64> {
    let danger = [1.35, 1.2, 1.3];
    let mut alive = 1.0;
    let mut list = Vec::with_capacity(ctx.ages.young.len());
    for age in 0..ctx.ages.young.len() {
        list.push(alive * maths::exp(-0.003 * age as f64));
        let risk = ctx.ages.young[age] * danger[0] + ctx.ages.grown * danger[1] + ctx.ages.old[age] * danger[2];
        alive *= (1.0 - risk / (1.0 + 0.5 * risk)).max(0.0);
    }
    list
}

/// By what people live, on the land and in the town together.
fn ways(ctx: &Ctx, country: f64, fullest: f64) -> Vec<Way> {
    let (kit, all) = (ctx.kit, ctx.look.facts);
    let town = 1.0 - country;
    // Which trades does the work known on the first day ask for, and how often?
    let mut asked = vec![0.0f64; kit.trades.len()];
    for (_, r) in all.recipes.iter() {
        if r.knows.iter().any(|i| all.ideas[*i].year > calendar::FIRST_YEAR) {
            continue;
        }
        let hours: f64 = r.hours.iter().map(|h| h.hours).sum();
        if hours > 0.0 {
            for h in &r.hours {
                asked[h.trade.index()] += h.hours / hours;
            }
        }
    }
    let mut trades: Vec<(usize, f64)> = asked
        .iter()
        .enumerate()
        .filter(|(t, n)| **n > 0.0 && Some(TradeId::new(*t)) != kit.field)
        .map(|(t, n)| (t, maths::sqrt(*n) / (1.0 + 0.3 * (kit.trades[t].school + kit.trades[t].work))))
        .collect();
    trades.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));

    let owners = ctx.given(&FIRST_OWNERS);
    let on_land = country * ctx.given(&FIRST_ON_LAND);
    let crafts = 1.0 - on_land - owners * 1.6;
    // No trade so rare that ten years of it would be a handful of people.
    let least = ctx.given(&FEW) * 1.5 / fullest.max(1.0);
    loop {
        let sum: f64 = trades.iter().map(|t| t.1).sum();
        match trades.last() {
            Some(last) if trades.len() > 1 && last.1 / sum * crafts < least => {
                trades.pop();
            }
            _ => break,
        }
    }
    let sum: f64 = trades.iter().map(|t| t.1).sum::<f64>().max(1e-9);
    let mut ways: Vec<Way> = trades
        .iter()
        .map(|&(t, n)| Way {
            lives: kit.trades[t].lives,
            trade: Some(TradeId::new(t)),
            share: n / sum * crafts,
            school: f64::max(kit.trades[t].school, 1.0),
            rich: 1.0 + 0.2 * (kit.trades[t].school + kit.trades[t].work),
        })
        .collect();
    if let Some(field) = kit.field {
        // Those who have a farm to live from, and those who hire themselves out and have a garden
        // or a strip or two beside it. `fields` shares the ground out between them.
        let farmers = ctx.given(&FIRST_FARMERS);
        ways.push(Way { lives: LivesOn::Land, trade: None, share: on_land * farmers, school: 1.0, rich: 1.2 });
        ways.push(Way { lives: LivesOn::Land, trade: Some(field), share: on_land * (1.0 - farmers), school: 0.8, rich: 0.7 });
    }
    // Landlords everywhere, masters where there is a town to sell in.
    ways.push(Way { lives: LivesOn::Property, trade: None, share: owners, school: 7.0, rich: 12.0 });
    ways.push(Way { lives: LivesOn::Business, trade: None, share: owners * (0.2 + 0.4 * town), school: 5.0, rich: 6.0 });
    ways.retain(|w| w.share > 0.0);
    ways
}

/// Food for some months for whoever sits down in a new home: of what keeps, and grows in a
/// climate like this one with what is known on the first day.
pub(crate) fn larder(look: &Look, kit: &Kit, warmth: &[f32; 12], mouths: f64, weeks: f64) -> Vec<(GoodId, Amount)> {
    let Some(food) = kit.food else { return Vec::new() };
    let cold = warmth.iter().copied().fold(f32::MAX, f32::min) as f64;
    let warm = warmth.iter().copied().fold(f32::MIN, f32::max) as f64;
    let mut found: Vec<(GoodId, f64)> = Vec::new();
    for (_, c) in look.facts.crops.iter().filter(|(_, c)| c.knows.is_empty()) {
        let [a, b] = c.limits.coldest_month_c;
        let [x, y] = c.limits.warmest_month_c;
        if cold < a || cold > b || warm < x || warm > y {
            continue;
        }
        for &(grown, _) in &c.gives {
            // As it is, or as hands can make it eatable: grain into flour.
            let made = look.facts.find.used_by.get(grown).into_iter().flatten().filter_map(|r| {
                let r = &look.facts.recipes[*r];
                (r.at_home && r.knows.is_empty() && r.makes.len() == 1 && r.takes.len() == 1).then(|| r.main())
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
                }
            }
        }
    }
    let need = kit.wants[food].least * 1.4 * mouths * weeks / 52.0;
    let each = need / found.len().max(1) as f64;
    found.into_iter().map(|(good, much)| (good, Amount::from_f64(each / much))).collect()
}
