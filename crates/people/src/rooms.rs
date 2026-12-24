//! Rooms to rent: how many a group would live in at what rent, and looking for them.
//!
//! Whoever has no house of his own ([`crate::roofs`]), or too few rooms in it, rents by the room, and in a
//! town and on the land that sells there that is one market. An agreement stands for some years, so a
//! rise in rents reaches few people at a time, and nobody moves house for a penny.

use crate::TAG_ROOMS;
use crate::given::*;
use crate::group::Group;
use crate::purse::units;
use crate::kit::haggles;
use crate::shelf::{RUNGS, UP_TO};
use crate::town::{Ctx, Town};
use crate::working;
use base::*;
use board::Tray;
use books::{BookAct, Leased, Terms};
use market::Bid;

/// Once a week: which agreements still stand, and which the group can no longer pay.
pub(crate) fn week(ctx: &Ctx, g: &mut Group, tray: &mut Tray) {
    let books = ctx.look.books;
    let soon = ctx.day + ctx.given(&LOOKS_AHEAD_DAYS) as i32;
    let (mut all, mut lasting) = (0.0, 0.0);
    let mut dearest: Option<(DealId, f64, f64)> = None;
    g.leases.retain(|&id| {
        let deal = books.deal(id);
        let Terms::Lease { what: Leased::Rooms { rooms, .. }, a_month } = deal.terms else { return false };
        // Put out for not paying. The group crowds into the rooms it has left.
        if deal.missed > 2 {
            tray.book(Party::Group(g.id), TAG_ROOMS, BookAct::End { deal: id });
            return false;
        }
        all += rooms as f64;
        if deal.until.is_none_or(|u| u > soon) {
            lasting += rooms as f64;
        }
        let each = a_month.to_f64() / rooms.max(1) as f64;
        if dearest.is_none_or(|d| each > d.1) {
            dearest = Some((id, each, rooms as f64));
        }
        true
    });
    // What is their own in the streets stands in the land's book.
    g.roofs.street = ctx.look.board.at_home.get(g.id).copied().unwrap_or(g.roofs.street);
    let own = g.roofs.rooms() as f64;
    (all, lasting) = (all + own, lasting + own);
    (g.rooms, g.lasting) = (all as f32, lasting as f32);
    // Far more rooms than it would rent today: the dearest are given up, a part at a time.
    if let (Some(room), Some((id, _, rooms))) = (ctx.kit.room, dearest) {
        // A family lives under one roof: those who have a house of their own rent nothing beside it.
        let wish = g.wants[room].plan as f64 * crate::roofs::tenants(g);
        if lasting - own - rooms > wish * 1.1 && ctx.luck(g.key, "give up rooms").happens(1.0 / 13.0) {
            tray.book(g.party(), TAG_ROOMS, BookAct::End { deal: id });
            g.leases.retain(|l| *l != id);
            g.rooms -= rooms as f32;
            g.lasting = (g.lasting - rooms as f32).max(0.0);
        }
    }
}

/// On the day rooms are let, those whose turn it is look for what they lack.
pub(crate) fn look_for(ctx: &Ctx, town: &Town, groups: &[Group], tray: &mut Tray) {
    let (kit, shelf) = (ctx.kit, &town.shelf);
    let Some(room) = kit.room else { return };
    if !shelf.meets_today(ctx, kit.rooms) {
        return;
    }
    // Before anybody has ever let a room here, people bid by what they could spare for one.
    let rent = if shelf.rent > 0.0 { shelf.rent } else { ctx.given(&FIRST_ROOM_HOURS) * working::common_hour(ctx, town) / 12.0 };
    let want = &kit.wants[room];
    for g in groups.iter() {
        let Some(purse) = g.purse.filter(|_| g.ln_worth != 0.0) else { continue };
        let now = &g.wants[room];
        let stair = UP_TO * haggles(g.phase, kit.rooms.0, ctx.day);
        let least = want.least * now.heads as f64;
        // Whoever has a house of his own lives in it, and rents nothing beside it. What the others will still
        // have in a month; the rest they have to agree on anew.
        let part = crate::roofs::tenants(g);
        let (own, wish) = (g.roofs.rooms() as f64, now.plan as f64);
        // A house of theirs that stands empty comes first.
        let more = wish * (1.0 - part) - own;
        let lacks = if more > 0.0 { more } else { wish - g.lasting as f64 };
        let moves = if lacks > 0.0 { crate::roofs::into_his_own(ctx, town.id, g, lacks, tray) } else { 0.0 };
        if part <= 0.0 { continue; }
        let least = least * part;
        let have = (g.lasting as f64 - own + moves).max(0.0);
        // Those without a roof look every week, the others about once in two months.
        if have >= least && !ctx.luck(g.key, "look for rooms").happens(1.0 / 8.0) {
            continue;
        }
        let mut steps = [(Price::default(), Amount::NONE); 4];
        let mut asked = 0.0;
        for (n, rung) in RUNGS.iter().enumerate() {
            let price = rent * rung;
            let (u, more) = units(want, now, g.ln_worth, false, shelf.needs(kit, room, price * 12.0), price * 12.0, maths::ln(price * 12.0));
            let gap = ((u + more) * part - have).max(0.0);
            // Whoever has a roof fills half of the gap and looks again. A tenth of a room is
            // not worth moving for.
            let take = if have >= least { gap * 0.5 } else { (least - have) + (gap - (least - have)).max(0.0) * 0.5 };
            let take = if take < 0.05 * have { 0.0 } else { take };
            steps[n] = (Price::from_f64(price * stair), Amount::from_f64((take - asked).max(0.0)));
            asked = f64::max(asked, take);
        }
        if asked <= 0.0 {
            continue;
        }
        // Nobody agrees to a rent that would leave nothing to eat.
        let month = (g.yearly() / 12.0 * ctx.given(&RENT_AT_MOST) - g.rent as f64 / 12.0).max(g.last_coin.to_f64() / 12.0);
        let spend = Coin::from_f64(month);
        if spend.is_some() {
            // No two agreements are equally long. If all were, a town that was let in one
            // fortnight would look for rooms in one fortnight again, every other year.
            let differ = ctx.given(&LEASES_DIFFER);
            let years = ctx.given(&LEASE_YEARS) * ctx.luck(g.key, "how long a lease").between(1.0 - differ, 1.0 + differ);
            let days = (365.0 * years).max(30.0) as i32;
            tray.bid(town.id, kit.rooms, Bid { who: g.party(), purse, store: None, steps, spend, days, pledge: None });
        }
    }
}
