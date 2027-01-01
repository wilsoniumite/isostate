//! Journeys to another town for what is bought once a year or once in a life.
//!
//! "Small towns sell what is bought every week. Large towns also sell what is bought once a year, so
//! people come to them from further away" (design page 14). Nobody says here what a large town sells. For
//! every thing that lasts a year or more a town looks at what it costs, and whether it is to be had at all,
//! in the towns that its people have heard of; what bringing it home would take; and what a home
//! here would save in a year if it bought all such things in one of them ([`plan`]). Beside that stands one
//! journey there and back, with the hours it takes. Whoever spends much saves much by it, so the
//! well-to-do go from every town with a good fair within a day, and a labourer goes when he marries.
//!
//! As large a part of a group as goes buys its clocks, coats and ploughs there and not at home
//! ([`buy`]), out of a purse that is filled for the week ([`week`]) and emptied again. It brings the things
//! home itself, pays the carrier of its own town for what is heavy, and is on the road like anybody
//! who walks from town to town. So what is rare is sold where many come for it, and not in every town.

use crate::TAG_USE;
use crate::buying::wanted;
use crate::given::*;
use crate::group::Group;
use crate::kit::{comes, haggles};
use crate::shelf::{RUNGS, Steps, UP_TO, cube};
use crate::town::{Ctx, Town};
use base::*;
use board::{LivesOn, Tray};
use books::{BookAct, Why};
use market::Bid;
use serde::{Deserialize, Serialize};
use ways::WayAct;


/// The town to which people here go for such things.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct Fair {
    pub town: TownId,
    /// Pounds for one person there and back, with the hours.
    pub journey: f64,
    /// Pounds that a usual home here would save in a year.
    pub saves: f64,
    /// Pounds that a usual home here spends in a year.
    pub usual: f64,
    pub goods: Vec<Far>,
}

/// One thing that is had better there.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Far {
    /// By its place in the kit.
    pub h: u16,
    /// Pounds for a measure at the stall there, and to bring it home.
    pub price: f64,
    pub way: f64,
}

/// Fewer than this part of a group are nobody.
const SOME: f32 = 0.02;

impl Fair {
    pub fn sells(&self, h: usize) -> bool { self.goods.binary_search_by_key(&(h as u16), |f| f.h).is_ok() }
}

/// Once a week for the whole town: which market is worth the journey, and for what.
pub(crate) fn plan(ctx: &Ctx, town: &Town, groups: &[Group]) -> Option<Fair> {
    let board = ctx.look.board;
    let routes = board.routes.get(town.id)?;
    let homes: f64 = groups.iter().map(|g| g.hearths()).sum();
    if homes < 1.0 { return None; }
    let usual = groups.iter().map(|g| g.sums.spends as f64).sum::<f64>() / homes;
    // Those who go already buy nothing at home of what the fair sells, so what is sold here of that is what the others have: by what each of them spends, so large a part.
    let spent = |of: fn(&Group) -> f64| groups.iter().map(|g| g.sums.spends as f64 * of(g)).sum::<f64>();
    let stay = if usual > 0.0 { (spent(|g| 1.0 - g.habits.goes as f64) / (usual * homes)).max(1e-9) } else { 1.0 };
    let rare = ctx.given(&BOUGHT_SELDOM);
    let lasting: Vec<usize> = (0..ctx.kit.goods.len()).filter(|h| { let k = &ctx.kit.goods[*h]; k.lasts >= rare && k.cure.is_none() && !k.seat && !k.fresh }).collect();
    let of = |there: TownId| -> Option<(f64, Fair)> {
        // One of a household goes, once a year.
        let journey = 2.0 * routes.people.get(there)?.as_ref()?.tonne;
        // Those who live there buy at the same stalls.
        let buyers = homes * (1.0 + board.towns[there].everybody() as f64 / board.towns[town.id].everybody().max(1) as f64);
        let mut fair = Fair { town: there, journey, saves: 0.0, usual, goods: Vec::new() };
        // Of several things for one want that nobody sells here a home has one or the other, so what they
        // would give for them does not add up (`WishLine`): the best of them counts.
        let mut lacks: Vec<(WantId, f64)> = Vec::new();
        for &h in &lasting {
            let k = &ctx.kit.goods[h];
            // What is told here of the last market there.
            let line = board.ware_heard(town.id, LivesOn::Shopwork, there, k.ware);
            if line.offered.is_none() { continue; }
            let Some(price) = line.price.or(line.next).map(|p| p.to_f64()).filter(|p| *p > 0.0) else { continue };
            let Some(way) = cost::carriage(&ctx.look, there, town.id, k.good) else { continue };
            let (home, own) = (&town.shelf.offers[h], &board.wares[(town.id, k.ware)]);
            // Measures a year that a home here would have from there, and pounds that it saves by all of them.
            let (many, saves, instead) = if home.sure > 0.0 {
                let many = own.sold.a_year().0 / homes / if town.fair.as_ref().is_some_and(|f| f.sells(h)) { stay } else { 1.0 };
                (many, many * (home.price - price - way), None)
            } else {
                // Not to be had here at any price: worth what homes would give for it, less what it comes to.
                let Some(a_year) = town.shelf.a_year_of(ctx, h, price + way) else { continue };
                let Ok(n) = town.wishes.binary_search_by_key(&k.good, |w| w.good) else { continue };
                let (mut before, mut worth) = (0.0, 0.0);
                for s in town.wishes[n].steps.iter().take_while(|s| s.pounds as f64 > a_year) {
                    worth += (s.many as f64 - before).max(0.0) * (s.pounds as f64 - a_year);
                    before = f64::max(before, s.many as f64);
                }
                // So many would stand in the homes. In a year as many are bought as wear out.
                (before / k.lasts / homes, worth / homes, Some(town.wishes[n].want))
            };
            // One loom on a stall is no reason for a whole town to go, though it stands there at every market until it is sold.
            let there_a_year = line.sold.a_year().0 + cost::left_over(&line);
            let saves = saves * (there_a_year / buyers / many.max(1e-12)).min(1.0);
            if saves <= 0.0 { continue; }
            match instead.map(|w| (w, lacks.iter().position(|l| l.0 == w))) {
                None => fair.saves += saves,
                Some((w, None)) => lacks.push((w, saves)),
                Some((_, Some(n))) => lacks[n].1 = lacks[n].1.max(saves),
            }
            fair.goods.push(Far { h: h as u16, price, way });
        }
        fair.saves += lacks.iter().map(|l| l.1).sum::<f64>();
        // Where people go already they go on, unless another is clearly better.
        let habit = if town.fair.as_ref().is_some_and(|f| f.town == there) { 1.25 } else { 1.0 };
        (fair.saves > 0.0).then(|| (fair.saves * habit - journey, fair))
    };
    let best = town.heard.iter().filter(|h| ctx.faces.get(h.town.index()).is_some_and(|f| f.alive)).filter_map(|h| of(h.town)).max_by(|a, b| a.0.total_cmp(&b.0).then(b.1.town.cmp(&a.1.town)))?.1;
    // Too little even for those who spend several times what others do.
    (best.saves * 4.0 > best.journey).then_some(best)
}

/// One of the things for which they go, as it looks today to everybody here who does.
#[derive(Clone, Debug)]
pub(crate) struct Stall {
    steps: Steps,
    /// The part of what they lack that they come round to buying before the next trip.
    round: f64,
    /// The weekday on which it meets there.
    day: i32,
}

/// All of [`Fair::goods`], once in the morning: each family that goes would otherwise add up the same prices, for every day of the week that
/// comes.
pub(crate) fn stalls(ctx: &Ctx, town: &Town) -> Vec<Stall> {
    let Some(fair) = town.fair.as_ref().filter(|f| f.town.index() < ctx.look.board.towns.len()) else { return Vec::new() };
    let one = |f: &Far| {
        let h = f.h as usize;
        let every = town.shelf.offers[h].every as f64 * rate::WEEK_IN_YEARS;
        let round = crate::taking::comes_round(ctx, town.id, h, every).unwrap_or((every / ctx.given(&COMES_ROUND_YEARS)).min(1.0));
        Stall { steps: town.shelf.steps_at(ctx, h, f.price + f.way, RUNGS), round, day: ctx.look.market_day(fair.town, ctx.kit.goods[h].ware) }
    };
    fair.goods.iter().map(one).collect()
}

/// The part of a group's homes from which somebody goes, by what they would save.
fn goes(fair: &Fair, g: &Group) -> f64 {
    let spends = g.sums.spends as f64 / g.hearths().max(1e-9) / fair.usual.max(1e-9);
    let times = cube(fair.saves * spends / fair.journey.max(1e-9));
    times / (1.0 + times)
}

/// Once a week for each group: who goes, with how much in the purse, and what those bring home who have
/// been there.
pub(crate) fn week(ctx: &Ctx, town: &Town, g: &mut Group, tray: &mut Tray) {
    let share = town.fair.as_ref().filter(|_| g.habits.ln_worth != 0.0).map_or(0.0, |f| goes(f, g)) as f32;
    // Not all of them hear of it in the same week.
    g.habits.goes += (share - g.habits.goes) * 0.25;
    let Some(fair) = town.fair.as_ref().filter(|_| g.habits.goes > SOME) else { return };
    let (who, books) = (g.party(), ctx.look.books);
    let (Some(home), Some(store)) = (g.purse, g.store) else { return };
    let (Some(purse), Some(there)) = (books.purse_at(who, fair.town), books.store_at(who, fair.town)) else {
        tray.book(who, TAG_USE, BookAct::Open { owner: who, town: fair.town });
        return;
    };
    // What was bought there comes home. The carrier has his part for what is no load for a back.
    let (mut tonnes, mut freight) = (0.0, 0.0);
    for &(good, most) in &books.store(there).goods {
        if !most.is_some() { continue; }
        tray.book(who, TAG_USE, BookAct::Move { from: there, to: store, good, most, why: Why::Moved });
        let much = most.to_f64();
        tonnes += much * ctx.look.facts.goods[good].weight_t;
        freight += ctx.kit.place(good).and_then(|h| fair.goods.iter().find(|f| f.h as usize == h)).map_or(0.0, |f| f.way * much);
    }
    let freight = Coin::from_f64(freight);
    if let Some(to) = ctx.look.board.carters.get(town.id).and_then(|c| c.purse).filter(|_| freight.is_some()) { tray.book(who, TAG_USE, BookAct::Pay { from: home, to, most: freight, why: Why::Freight }); }
    // What this week may take. What is left of it is sent home with the next (`purse::promises`), on this morning and before the market of today: so that is paid for
    // anew, and the same day in a week too, or they would not see then that they have anything there ([`buy`]).
    let mut takes = 0.0;
    for ahead in 0..=7 {
        let day = ctx.day + ahead;
        for (f, stall) in fair.goods.iter().zip(&town.stalls) {
            let k = &ctx.kit.goods[f.h as usize];
            if stall.day != day.of_week() || !comes(g.phase, k.phase, day.0.div_euclid(7), town.shelf.offers[f.h as usize].every) { continue; }
            let lies = books.has(store, k.good).to_f64();
            if let Some(take) = asks(ctx, town, g, f, stall, lies) { takes += (0..3).map(|n| take.1[n] * take.0[n]).fold(0.0, f64::max) * UP_TO; }
        }
    }
    // Some weeks of bread and rent stay at home, and what the bench has to pay for its stuff.
    let keep = crate::buying::keeps_back(ctx, town, g);
    let coin = Coin::from_f64(takes.min((books.can_pay(home) + books.coin(purse)).to_f64() - keep));
    if coin.0 > 0 { tray.book(who, TAG_USE, BookAct::Pay { from: home, to: purse, most: coin, why: Why::Moved }); }
    // A fiftieth of those who go in a year is on the road this week, there and back.
    let people = (g.hearths() * g.habits.goes as f64 * rate::WEEK_IN_YEARS) as f32;
    if let Some(Some(r)) = ctx.look.board.routes.get(town.id).and_then(|r| r.people.get(fair.town)) {
        for (link, forth) in &r.links {
            tray.way(who, TAG_USE, WayAct::Pass { link: *link, forth: *forth, tonnes: 0.0, people, near: false });
            tray.way(who, TAG_USE, WayAct::Pass { link: *link, forth: !*forth, tonnes: tonnes as f32, people, near: false });
        }
    }
}

/// How much those of a group who go would take of one thing, at each of four prices with the way
/// home in them.
fn asks(ctx: &Ctx, town: &Town, g: &Group, f: &Far, stall: &Stall, lies: f64) -> Option<([f64; 4], [f64; 4])> {
    // Only what lasts is worth the journey, and nobody goes that far to fill his larder.
    let every = town.shelf.offers[f.h as usize].every;
    let some = every > 1 && g.hearths() >= 2.0 * every as f64;
    let take = wanted(ctx, town, (g, g.hearths()), f.h as usize, &stall.steps, lies, stall.round, false, some).0.map(|t| t * g.habits.goes as f64);
    (take[3] > 0.0).then_some((stall.steps.price, take))
}

/// On the market day of each such thing in the town where they go, they stand at the stall.
pub(crate) fn buy(ctx: &Ctx, town: &Town, groups: &[Group], tray: &mut Tray) {
    let Some(fair) = &town.fair else { return };
    if fair.town.index() >= ctx.look.board.towns.len() || ctx.look.board.towns[fair.town].gone.is_some() { return; }
    let books = ctx.look.books;
    let week = ctx.day.0.div_euclid(7);
    let mut purses: Vec<Option<f64>> = vec![None; groups.len()];
    for (f, stall) in fair.goods.iter().zip(&town.stalls) {
        let k = &ctx.kit.goods[f.h as usize];
        if stall.day != ctx.day.of_week() { continue; }
        let every = town.shelf.offers[f.h as usize].every;
        for (g, left) in groups.iter().zip(&mut purses) {
            if g.habits.goes <= SOME || g.habits.ln_worth == 0.0 || !comes(g.phase, k.phase, week, every) { continue; }
            let who = g.party();
            let (Some(purse), Some(store), Some(home)) = (books.purse_at(who, fair.town), books.store_at(who, fair.town), g.store) else { continue };
            let left = left.get_or_insert_with(|| books.can_pay(purse).to_f64());
            if *left <= 0.0 { continue; }
            let Some((prices, take)) = asks(ctx, town, g, f, stall, books.has(home, k.good).to_f64() + books.has(store, k.good).to_f64()) else { continue };
            let stair = UP_TO * haggles(g.phase, k.phase, ctx.day);
            let mut rungs = [(Price::default(), Amount::NONE); 4];
            let (mut asked, mut dearest) = (0.0, 0.0f64);
            for n in 0..4 {
                let bid = prices[n] * stair - f.way;
                if bid <= 0.0 { break; }
                rungs[n] = (Price::from_f64(bid), Amount::from_f64((take[n] - asked).max(0.0)));
                asked = f64::max(asked, take[n]);
                if n < 3 { dearest = dearest.max(take[n] * bid); }
            }
            let spend = Coin::from_f64(left.min(dearest));
            if spend.0 <= 0 { continue; }
            *left -= spend.to_f64();
            tray.bid(fair.town, k.ware, Bid { who, purse, store: Some(store), steps: rungs, spend, days: 0, pledge: None });
        }
    }
}

/// Of all homes here, the part from which somebody goes, and where to.
pub(crate) fn told(town: &Town, groups: &[Group]) -> Option<(TownId, f32)> {
    let fair = town.fair.as_ref()?;
    let homes: f64 = groups.iter().map(|g| g.hearths()).sum();
    let go: f64 = groups.iter().filter(|g| g.habits.goes > SOME).map(|g| g.hearths() * g.habits.goes as f64).sum();
    (go > 0.0 && homes > 0.0).then(|| (fair.town, (go / homes) as f32))
}
