//! Rooms to rent: how many a group would live in at what rent, and looking for them.
//!
//! Whoever has no house of his own ([`crate::roofs`]), or too few rooms in it, rents by the room, in the streets of the
//! town or in a village on its land, by where his work is ([`crate::near`]). An agreement stands for some years, so a
//! rise in rents reaches few people at a time, and nobody moves house for a penny.

use crate::TAG_ROOMS;
use crate::given::*;
use crate::group::Group;
use crate::kit::haggles;
use crate::near::{self, IN_TOWN, ON_THE_LAND, PLACES};
use crate::purse::units;
use crate::shelf::{RUNGS, UP_TO};
use crate::town::{Ctx, Town};
use crate::working;
use base::*;
use board::Tray;
use books::{BookAct, Leased, Terms};
use market::Bid;

/// Once a week: which agreements still stand, and which the group can no longer pay.
pub(crate) fn week(ctx: &Ctx, town: &Town, g: &mut Group, tray: &mut Tray) {
    let books = ctx.look.books;
    let soon = ctx.day + ctx.given(&LOOKS_AHEAD_DAYS) as i32;
    near::week(ctx, town, g);
    let (mut all, mut streets, mut lasting) = (0.0, 0.0, [0.0f64; 2]);
    // The dearest in the streets, and the dearest in the lanes.
    let mut dearest: [Option<(DealId, f64, u32)>; 2] = [None; 2];
    g.holds.leases.retain(|&id| {
        let deal = books.deal(id);
        let Terms::Lease { what: Leased::Rooms { rooms, street }, a_month } = deal.terms else { return false };
        // Put out for not paying. The group crowds into the rooms it has left.
        if deal.missed > 2 {
            tray.book(Party::Group(g.id), TAG_ROOMS, BookAct::End { deal: id });
            return false;
        }
        let place = near::place_of(&ctx.look, street);
        all += rooms as f64;
        if place == IN_TOWN { streets += rooms as f64; }
        if deal.until.is_none_or(|u| u > soon) {
            lasting[place] += rooms as f64;
        }
        let each = a_month.to_f64().0 / rooms.max(1) as f64;
        if dearest[place].is_none_or(|d| each > d.1) {
            dearest[place] = Some((id, each, rooms));
        }
        true
    });
    // What is their own in the streets stands in the land's book.
    if let Some([rooms, houses, in_town]) = ctx.look.board.at_home.get(g.id) {
        g.sums.roofs.street = [*rooms, *houses];
        streets += *in_town as f64;
    }
    let own = g.sums.roofs.rooms() as f64;
    let theirs = if all + own > 0.0 { streets / (all + own) } else { 0.0 };
    g.means.inside = near::with_masters(ctx, g, theirs) as f32;
    let rents: f64 = lasting.iter().sum();
    (g.sums.rooms, g.sums.lasting, g.sums.leased) = ((all + own) as f32, (rents + own) as f32, lasting.map(|n| n as f32));
    // More rooms than they would rent today, or rooms far from their work, now that they have others near it: the dearest are given
    // up, a part at a time.
    let Some(room) = ctx.kit.room else { return };
    // A family lives under one roof: those who have a house of their own rent nothing beside it, unless their work is far from it.
    let wish = g.sums.wants[room].plan as f64 * (crate::roofs::tenants(g) + crate::roofs::moves_to_work(ctx, g).iter().sum::<f64>());
    let over = rents - wish;
    if over < 1.0 { return; }
    // Nobody pays for a room here and for one there for longer than a move takes.
    let too_far = |p: usize| lasting[p] - wish * (1.0 - g.means.near[1 - p] as f64);
    let place = PLACES.into_iter().filter(|p| dearest[*p].is_some()).max_by(|a, b| too_far(*a).total_cmp(&too_far(*b)));
    let Some(place) = place.filter(|p| too_far(*p) >= 1.0) else { return };
    let moves = lasting[1 - place] >= 1.0 && over > wish * 0.02;
    let gives_up = if moves { ctx.luck(g.key, "moves out").happens(1.0 / 3.0) } else { over > wish * 0.1 && ctx.luck(g.key, "give up rooms").happens(1.0 / 13.0) };
    if !gives_up { return; }
    let Some((id, each, rooms)) = dearest[place] else { return };
    let less = (over.min(too_far(place)).floor() as u32).min(rooms);
    if less == 0 { return; }
    let deal = books.deal(id);
    if less == rooms {
        tray.book(g.party(), TAG_ROOMS, BookAct::End { deal: id });
        g.holds.leases.retain(|l| *l != id);
    } else if let Terms::Lease { what: Leased::Rooms { street, .. }, .. } = deal.terms {
        // Some of the families go, and the others stay for the rent that they have agreed on.
        let stays = rooms - less;
        tray.book(g.party(), TAG_ROOMS, BookAct::Alter { deal: id, terms: Terms::Lease { what: Leased::Rooms { street, rooms: stays }, a_month: ByMonth::of(each * stays as f64).kept() }, until: deal.until });
    }
    let less = less as f32;
    (g.sums.rooms, g.sums.lasting, g.sums.leased[place]) = ((g.sums.rooms - less).max(0.0), (g.sums.lasting - less).max(0.0), (g.sums.leased[place] - less).max(0.0));
}

/// On the days on which rooms are let, those whose turn it is look for what they lack.
pub(crate) fn look_for(ctx: &Ctx, town: &Town, groups: &[Group], tray: &mut Tray) {
    for (place, ware) in [(IN_TOWN, ctx.kit.rooms), (ON_THE_LAND, ctx.kit.lanes)] {
        if town.shelf.meets_today(ctx, ware) { look_in(ctx, town, groups, place, ware, tray); }
    }
}

fn look_in(ctx: &Ctx, town: &Town, groups: &[Group], place: usize, ware: WareId, tray: &mut Tray) {
    let (kit, shelf) = (ctx.kit, &town.shelf);
    let Some(room) = kit.room else { return };
    // Before anybody has ever let a room here, people bid by what they could spare for one.
    let first = || ByYear::of(ctx.given(&FIRST_ROOM_HOURS) * working::common_hour(ctx, town)).a_month();
    let rents = ctx.look.board.rents(ctx.look.facts, town.id, near::asked).unwrap_or_else(|| [first(); 2]).map(|r| r.0);
    let want = &kit.wants[room];
    // Is there any room to let in the other of the two?
    let other_full = ctx.look.board.towns.get(town.id).is_some_and(|t| if place == IN_TOWN { t.lane_rooms_empty } else { t.rooms_empty.saturating_sub(t.lane_rooms_empty) } == 0);
    // What the carrier takes for bringing out what they buy and work up, by the room in which somebody lives out there: some have a heavy trade, and
    // whoever has nobody out there goes by all the others.
    let outside = |g: &Group| g.sums.rooms as f64 * (1.0 - g.means.inside as f64);
    let (paid, rooms_out) = groups.iter().filter(|g| g.kind.lives != board::LivesOn::Land).fold((0.0, 0.0), |s, g| (s.0 + g.sums.freight as f64, s.1 + outside(g)));
    let usual = if rooms_out >= 1.0 { paid / rooms_out } else { 0.0 };
    for g in groups.iter() {
        let Some(purse) = g.purse.filter(|_| g.habits.ln_worth != 0.0) else { continue };
        let now = &g.sums.wants[room];
        let stair = UP_TO * haggles(g.phase, ware.0, ctx.day);
        let least = want.least * now.heads as f64;
        // Whoever has a house of his own by his work lives in it, and rents nothing beside it. What the others will still
        // have in a month; the rest they have to agree on anew.
        let part = crate::roofs::tenants(g);
        let come = crate::roofs::moves_to_work(ctx, g)[place];
        let (own, wish) = (g.sums.roofs.rooms() as f64, now.plan as f64);
        // A house of theirs that stands empty comes first, where they could go to their work from it.
        let more = wish * (1.0 - part) - own;
        let lacks = if more > 0.0 { more } else { wish - g.sums.lasting as f64 } * (1.0 - g.means.near[1 - place] as f64);
        let moves = if lacks > 0.0 { crate::roofs::into_his_own(ctx, town.id, g, place, lacks, tray) } else { 0.0 };
        if part + come <= 0.0 { continue; }
        let least = least * part;
        let have = (g.sums.lasting as f64 - own + moves).max(0.0);
        // Those without a roof look every week, the others about once in two months.
        if have >= least && !ctx.luck(g.key, "look for rooms").happens(1.0 / 8.0) {
            continue;
        }
        let here = g.sums.leased[place] as f64;
        let brings = if outside(g) >= 0.1 * g.sums.rooms as f64 && outside(g) >= 1.0 { g.sums.freight as f64 / outside(g) } else { usual };
        let choice = near::Choice::of(ctx, town, g, wish, brings);
        // Whoever has to have a room and finds none to let puts one up himself, so he gives no more for one than his own would cost him in a lane, and for one in the streets as much more
        // as it spares him to live there. Whoever has the least that he needs, or finds rooms to let, gives what they are worth to him. A few who had to have a room, whatever it
        // cost, once drove the rent in a new town up twofold week after week, to thousands of pounds a year, until a third of the town starved beside cheap bread.
        let own_room = crate::roofs::room_of_his_own(ctx, town, g);
        let most = PLACES.map(|p| own_room + if p == IN_TOWN { (choice.lanes + choice.way - choice.streets).max(0.0) } else { 0.0 });
        let puts_up = have < least && crate::roofs::none_to_let(ctx, town, g, least - have);
        let mut steps = [(Price::default(), Amount::NONE); 4];
        let mut asked = 0.0;
        for (n, rung) in RUNGS.iter().enumerate() {
            let price = if puts_up { (rents[place] * rung).min(most[place] / 12.0) } else { rents[place] * rung };
            let has_to = shelf.needs(kit, room, price * 12.0) && price * 12.0 <= most[place];
            let (u, more) = units(want, now, g.habits.ln_worth, false, has_to, price * 12.0, maths::ln(price * 12.0));
            // How many of them they would have here if a room cost that; and those for which their work is the reason, for which they would
            // leave others that they have where it is not. Those who have a house of their own there come for that reason alone.
            let mut ask = rents.map(|r| r * 12.0);
            ask[place] = price * 12.0;
            let rather = |works_at: [f32; 2]| { let in_town = choice.in_town(ctx.look.givens, works_at, ask); if place == IN_TOWN { in_town } else { 1.0 - in_town } };
            let (would, bound) = (rather(g.means.near), if g.means.near[place] > 0.0 { rather(PLACES.map(|p| (p == place) as u8 as f32)) } else { 0.0 });
            let all = (u + more) * (part + come);
            let theirs = (u + more) * (part * would + come * bound);
            let for_work = ((u + more) * (part * g.means.near[place] as f64 + come) * bound).min(theirs);
            let gap = (theirs - here).max(0.0).min((all - have).max(0.0) + (for_work - here).max(0.0));
            // Whoever has a roof fills half of the gap and looks again. A tenth of a room is
            // not worth moving for. Whoever has to leave his room in a month looks for the next where he would live, and anywhere if there is none to let there;
            // and whoever has none at all takes one wherever it is.
            let lacks = (least.min((u + more) * part) - have).max(0.0) * if other_full || g.sums.roofs.out >= 1.0 { 1.0 } else { would };
            let take = lacks + (gap - lacks).max(0.0) * 0.5;
            let take = if take < 0.05 * have { 0.0 } else { take };
            steps[n] = (Price::from_f64(price * stair), Amount::from_f64((take - asked).max(0.0)));
            asked = f64::max(asked, take);
        }
        if asked <= 0.0 {
            continue;
        }
        // Nobody agrees to a rent that would leave nothing to eat. Whoever moves to his work leaves a room for which he paid until now.
        let leaves = g.sums.rent as f64 / 12.0 * ((have + asked - wish * part).max(0.0) / have.max(1.0)).min(1.0);
        let month = (g.yearly() / 12.0 * ctx.given(&RENT_AT_MOST) - g.sums.rent as f64 / 12.0 + leaves).max(g.sums.last_coin.to_f64() / 12.0);
        let spend = Coin::from_f64(month);
        if spend.is_some() {
            // No two agreements are equally long. If all were, a town that was let in one
            // fortnight would look for rooms in one fortnight again, every other year.
            let differ = ctx.given(&LEASES_DIFFER);
            let years = ctx.given(&LEASE_YEARS) * ctx.luck(g.key, "how long a lease").between(1.0 - differ, 1.0 + differ);
            let days = (rate::YEAR * years).max(30.0) as i32;
            tray.bid(town.id, ware, Bid { who: g.party(), purse, store: None, steps, spend, days, pledge: None });
        }
    }
}
