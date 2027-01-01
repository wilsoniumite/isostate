//! Rooms for a small shop.
//!
//! Nobody put up a house to begin as a shoemaker. He hired the front room of one that stood, and bought his bench, his lasts and his lamp. So whoever
//! founds a small shop, or adds one to a row, builds only what goes inside, as in old walls ([`crate::refit`]), and pays rent for the rest like anybody
//! who lives in rooms: on the market for shop rooms, where merchants look for theirs. Whether a plant would go into rooms follows from the facts: it has walls and a
//! roof that would do for something else (`facts::BuildPart::shell`), and no yard that is larger than its floor. A tannery with sixty pits needs a brook and
//! a field.
//!
//! Where no rooms are to be had he builds, as before. The shops of the first day have their own walls, for nobody knows who put them up. And as long as fewer rooms are hired than the
//! shops take, as many of them stand still.

use crate::given::*;
use crate::memory::*;
// Also a line on the ground, in `base`. Here it is a plant.
use crate::memory::Line;
use crate::sums::{list, ware_line};
use base::*;
use board::{Look, Tray};
use books::{BookAct, Leased, Terms};
use facts::{BuildKind, RoomKind, Ware};
use market::Bid;

/// Square metres of floor in a room of an ordinary house.
fn of_a_room(look: &Look) -> f64 {
    let (m2, rooms) = look.facts.builds.rows().iter().filter(|b| b.kind == BuildKind::Home && b.rooms > 0.0 && !b.for_oneself).fold((0.0, 0.0), |s, b| (s.0 + board::indoors_m2(b, 1.0), s.1 + b.rooms));
    if rooms > 0.0 { m2 / rooms } else { 20.0 }
}

/// Rooms that a small plant would take, whole ones, if it is one that goes into rooms.
pub fn rooms_for(look: &Look, build: BuildId, size: f64) -> Option<f64> {
    let b = &look.facts.builds[build];
    let goes = matches!(b.kind, BuildKind::Plant | BuildKind::Shop) && b.yard_m2 <= b.floor_m2 && b.parts.iter().any(|p| p.shell);
    goes.then(|| (board::indoors_m2(b, size) / of_a_room(look)).ceil().max(1.0))
}

/// What a founder would hire, and pounds a year for it. None where he has to build, since the plant wants a yard or nobody has as many rooms to let.
pub fn to_hire(look: &Look, town: TownId, build: BuildId, size: f64) -> Option<(f64, f64)> {
    let rooms = rooms_for(look, build, size)?;
    let line = ware_line(look.board, town, look.facts.ware(Ware::Room(RoomKind::Shop)));
    let rent = cost::a_room(look, town)?;
    // A room that stands empty is offered at each market. They are whole rooms, and a figure of the last month only comes ever closer to them.
    (line.offered.a_week().0.round() >= rooms).then_some((rooms, (rooms * rent).a_year().0))
}

/// Does an agreement run on for more than a month? For rooms that will soon be gone others are looked for.
fn lasts(deal: &books::Deal, day: Day) -> bool { deal.until.is_none_or(|u| u > day + 30) }

/// Rooms under an agreement, and those of them that it keeps for longer than a month.
fn has(id: WorksId, w: &mut Workplace, look: &Look) -> (f64, f64) {
    let (mut all, mut lasting) = (0.0, 0.0);
    w.leases.retain(|d| {
        let deal = look.books.deal(*d);
        let Terms::Lease { what: Leased::Rooms { rooms, .. }, .. } = deal.terms else { return false };
        if deal.ended.is_some() || deal.from != Party::Works(id) { return false; }
        all += rooms as f64;
        if lasts(deal, look.day) { lasting += rooms as f64; }
        true
    });
    (all, lasting)
}

/// Rooms for those of its shops that stand. Those for a bench that is still being built are on the list already, so that they are there in time.
fn needs(w: &Workplace) -> f64 { (w.rents - w.coming.iter().map(|c| c.rooms).sum::<f64>()).max(0.0) }

/// The part of its shops that have a roof over them.
pub fn roofed(id: WorksId, w: &mut Workplace, look: &Look) -> f64 {
    let needs = needs(w);
    if needs <= 0.0 { return 1.0; }
    let all: f64 = w.lines.iter().map(|l| l.size).sum();
    let hired: f64 = w.lines.iter().map(|l| l.size * l.hired as f64).sum::<f64>() / all.max(1e-9);
    1.0 - hired * (1.0 - (has(id, w, look).0 / needs).min(1.0))
}

/// So large a part of one of its plants goes, and the rooms in which that stands are looked for no more. Those for what is still being built stay on the list.
pub fn wants_less(w: &mut Workplace, line: usize, part: f64) {
    let of = |l: &Line| l.size * l.hired as f64;
    let all: f64 = w.lines.iter().map(of).sum();
    if all > 0.0 { w.rents = (w.rents - needs(w) * of(&w.lines[line]) * part / all).max(0.0); }
}

/// On the day on which shop rooms are let: hires what is lacking, and gives back what no shop is in any more.
pub fn rents(id: WorksId, w: &mut Workplace, look: &Look, tray: &mut Tray) {
    let ware = look.facts.ware(Ware::Room(RoomKind::Shop));
    if (w.rents <= 0.0 && w.leases.is_empty()) || !look.meets(w.town, ware) { return; }
    let Some(purse) = w.purse else { return };
    let lasting = has(id, w, look).1;
    let who = Party::Works(id);
    if lasting >= w.rents + 1.0 {
        // The dearest that is wholly too much goes first. What runs out by itself is not counted, or the room that was hired to follow the old one would be given back for it.
        let each = |d: &DealId| if let Terms::Lease { what: Leased::Rooms { rooms, .. }, a_month } = look.books.deal(*d).terms { (rooms as f64, a_month.to_f64().0 / rooms.max(1) as f64) } else { (0.0, 0.0) };
        let gone = w.leases.iter().copied().filter(|d| lasts(look.books.deal(*d), look.day) && each(d).0 <= lasting - w.rents).max_by(|a, b| each(a).1.total_cmp(&each(b).1).then(b.cmp(a)));
        if let Some(d) = gone {
            tray.book(who, 0, BookAct::End { deal: d });
            w.leases.retain(|x| *x != d);
        }
        return;
    }
    let lacks = (w.rents - lasting).round();
    let Some(rent) = cost::room_comes_for(look, w.town).filter(|_| lacks >= 1.0).map(|r| r.0) else { return };
    // Without a room the whole outfit stands in the street, so he goes up to what a run bears; and that is far more than a rent.
    let steps = list(look, rent * 2.0, rent, lacks);
    let spend = Coin::from_f64(rent * 2.0 * lacks).min(look.books.can_pay(purse));
    let days = rate::YEAR * look.luck(w.key, "rented for").between(0.7, 1.3) * look.given(&ROOMS_FOR_YEARS);
    if spend.is_some() { tray.bid(w.town, ware, Bid { who, purse, store: None, steps, spend, days: days as i32, pledge: None }); }
}

/// The last shutters are closed: the keys go back, and with them the ground under a larger one, which `towns` had let to it for a term of years. Its firm went on paying for that to the end of the term, for a yard on which somebody else had built.
pub fn gives_back(id: WorksId, w: &mut Workplace, look: &Look, tray: &mut Tray) {
    let who = Party::Works(id);
    w.rents = 0.0;
    w.leases.clear();
    for deal in look.books.owes(who).into_iter().filter(|d| matches!(look.books.deal(*d).terms, Terms::Lease { .. })) { tray.book(who, 0, BookAct::End { deal }); }
}
