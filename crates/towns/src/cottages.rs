//! Rows of cottages that a works puts up for its hands.
//!
//! "A village at the pit, then works beside it" (design page 14). A shaft is sunk where the ore lies and not
//! where people live. If its posts stay empty market after market there are two ways out. It can pay more: enough
//! that somebody walks an hour and a half each way for it, and as much more to all who are there already.
//! Or it can build where it stands. It asks for rooms ([`board::Call::NeedsRooms`]), and here both are held
//! against each other: a row of houses that brings its rent, and beside the rent what the longer way of all
//! its hands would cost in wages. A landlord who thinks of the same lane counts nothing but the rent of a room so far from the market place,
//! so a works builds where nobody else would.
//!
//! The houses are the firm's, and stand to let like any others. When the works closes, those who live in them
//! lose the room with the place.

use crate::Towns;
use crate::given::*;
use crate::layout;
use crate::memory::*;
use crate::purses::{self, Ordered, Reckons};
use crate::streets::{self, Row};
use crate::today::{self, Today};
use base::*;
use board::{Look, Tray};
use books::{BookAct, Leased, Terms};
use serde::{Deserialize, Serialize};

/// A works that cannot fill its posts, and asks for rooms by its gate.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub(crate) struct Needs { pub works: WorksId, pub firm: FirmId, pub town: TownId, pub lacks: f32, pub all: f32 }

impl Towns {
    pub(crate) fn cottages_day(&mut self, look: &Look, today: &Today, tray: &mut Tray) {
        for n in std::mem::take(&mut self.needs) {
            let Some(d) = self.cottages(look, today, &n) else { continue };
            self.enter_deed(look.day, None, d, tray);
        }
    }

    fn cottages(&self, look: &Look, today: &Today, n: &Needs) -> Option<streets::Deed> {
        let t = self.towns.get(n.town).filter(|t| t.stands() && today::posted(look, n.town) && !t.homes.is_empty())?;
        let site = look.land.sites.get(look.board.works.get(n.works)?.site?).filter(|s| s.gone.is_none())?;
        // How far it is to the nearest rooms that would hold them. In an empty country they come from the town.
        let rooms = n.lacks as f64 * look.given(&HEADS_A_HAND) * look.given(&ROOMS_A_HEAD);
        let mut near: Vec<(f64, f64)> = t
            .streets
            .iter()
            .filter_map(|s| Some((s, self.streets.get(*s)?.as_ref()?)))
            .filter(|(_, a)| a.rooms - a.let_out >= 1.0)
            .filter_map(|(s, a)| Some((look.land.streets.get(*s).filter(|s| s.gone.is_none())?.line.nearest(site.gate)?.2, (a.rooms - a.let_out) as f64)))
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut held = 0.0;
        let near_m = near.iter().find(|(_, free)| { held += free; held >= rooms }).map_or(t.at.far(site.gate), |x| x.0);
        if near_m < look.given(&VILLAGES_APART_KM) * 1000.0 / 3.0 { return None; }
        // Already begun, for this gate or another: the lane is there and is filling.
        if self.called.iter().any(|c| look.land.streets.get(c.street).is_some_and(|s| s.line.nearest(site.gate).is_some_and(|x| x.2 < 800.0))) { return None; }
        let rising = today.on_street.keys().any(|s| look.land.streets.get(*s).is_some_and(|s| s.line.nearest(site.gate).is_some_and(|x| x.2 < 800.0)));
        if rising { return None; }
        let who = Party::Firm(n.firm);
        let purse = today::purse_in(look, who, n.town)?;
        let builder = purses::as_builder(look, today, n.town, who, look.books.can_pay(purse).to_f64())?;
        let why = Said::new("towns.build.cottages").with(Arg::Works(n.works)).with(Arg::Number(near_m / 1000.0, Unit::Kilometres));
        // Out of the gate and away from the yard, straight on or to one side.
        let yard = site.edge.bounds();
        let away = layout::angle_to(yard.lo.toward(yard.hi, 0.5), site.gate);
        let ways = [0.0, 0.5, -0.5, 1.0, -1.0, 1.5, -1.5].map(|turn| away + turn).to_vec();
        let row = Row { at: site.gate, ways, near_m, hands: n.lacks as f64, walk: n.all.max(n.lacks) as f64, why };
        let luck = look.luck(site.key, "a row of cottages");
        let mut deed = streets::Deed::default();
        streets::row_out_there(look, today, n.town, t, &Reckons::of(look, today, n.town, t, builder), &Ordered::default(), &row, 1.0, luck, &mut deed)?;
        Some(deed)
    }

    /// The works is closed. Whoever lives in its cottages has to look for another room.
    pub(crate) fn out_of_the_cottages(&self, look: &Look, firm: FirmId, works: WorksId, town: TownId, tray: &mut Tray) {
        let (who, Some(t)) = (Party::Firm(firm), self.towns.get(town)) else { return };
        let Some(gate) = look.board.works.get(works).and_then(|w| w.site).and_then(|s| look.land.sites.get(s)).map(|s| s.gate) else { return };
        for l in t.lets.iter().filter(|l| !l.shop) {
            let deal = look.books.deal(l.deal);
            let Terms::Lease { what: Leased::Rooms { street, .. }, .. } = deal.terms else { continue };
            if deal.to != who || deal.ended.is_some() || street != l.street { continue; }
            let there = look.land.streets.get(street).and_then(|s| s.line.nearest(gate)).is_some_and(|x| x.2 < 1500.0);
            if there { tray.book(who, NO_ANSWER, BookAct::End { deal: l.deal }); }
        }
    }
}
