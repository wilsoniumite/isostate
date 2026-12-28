//! Homes in old walls (design page 15: mills turned into flats).
//!
//! A works that has died leaves floors, stairs and large windows, often close to the middle of a
//! town where rooms are dear. Once a year whoever has coin to spare walks round each that stands
//! empty in a town and asks what he asks along a street: what would the rooms in it let for, and
//! what would it take? The walls are there already, so partitions, windows, stoves and pipes are
//! all there is to pay for, and what the owner wants for them. Founders ask the same for shops and
//! offices (`works::refit`), and whoever comes first has it.
//!
//! The rooms are let like those of any row of houses, and are entered in the nearest street. The
//! walls stay where they stand, with the works that they were.

use crate::given::*;
use crate::memory::*;
use crate::purses::{Builder, as_builder, has_coin};
use crate::streets::{call, content_to_wait, rooms_after, rent_of_a_room};
use crate::today::{self, Today};
use crate::{Towns, homes};
use base::*;
use board::{Call, Look, Tray, WorksState, indoors_m2};
use books::{BookAct, Why};
use cost::Hope;
use facts::BuildKind;

/// The one way of living in walls that were made for something else, if the facts have it and it
/// can be had here.
fn flats(look: &Look, town: TownId) -> Option<(BuildId, cost::Bill)> {
    let known = |b: &facts::Build| b.knows.iter().all(|i| homes::knows(look, town, *i));
    look.facts.builds.iter().filter(|(_, b)| b.within && b.kind == BuildKind::Home && b.rooms > 0.0 && known(b)).filter_map(|(id, _)| Some((id, cost::build(look, town, id, 1.0)?))).min_by(|a, b| a.1.coin.total_cmp(&b.1.coin).then(a.0.cmp(&b.0)))
}

impl Towns {
    /// Old works that stand empty in the towns, each on a day of its own.
    pub(crate) fn lofts_day(&mut self, look: &Look, today: &Today, tray: &mut Tray) {
        self.old_works.retain(|id, _| look.board.works.get(*id).is_some_and(|w| matches!(w.state, WorksState::Cold | WorksState::Derelict)));
        let all: Vec<(WorksId, Coin)> = self.old_works.iter().map(|(w, c)| (*w, *c)).collect();
        for (id, asked) in all {
            let w = &look.board.works[id];
            if !look.turn(w.key, 365, "could somebody live in it") || look.day.years_since(w.since) < look.given(&LEFT_COLD) { continue; }
            if let Some(called) = self.loft(look, today, id, asked.to_f64(), tray) {
                self.old_works.remove(&id);
                self.called.push(called);
            }
        }
    }

    fn loft(&self, look: &Look, today: &Today, id: WorksId, asked: f64, tray: &mut Tray) -> Option<Called> {
        let w = &look.board.works[id];
        let t = self.towns.get(w.town).filter(|t| t.stands() && today::posted(look, w.town))?;
        let site = w.site.and_then(|s| look.land.sites.get(s)).filter(|s| s.gone.is_none())?;
        // Far out in the fields it stands for itself.
        if t.is_out(site.gate) || w.lode.is_some() { return None; }
        let has_walls = |b: &facts::Build| b.parts.iter().any(|p| p.shell);
        let walls = if w.walls.is_empty() { &w.parts } else { &w.walls };
        let m2: f64 = walls.iter().map(|p| (&look.facts.builds[p.0], p.2 as f64)).filter(|p| has_walls(p.0)).map(|p| indoors_m2(p.0, p.1)).sum();
        let (build, bill) = flats(look, w.town)?;
        let b = &look.facts.builds[build];
        let fits = (m2 / (b.floor_m2 * (1.0 + look.given(&STAIRS)))).floor();
        if fits < 1.0 { return None; }
        let near = |s: &StreetId| look.land.streets.get(*s).filter(|s| s.gone.is_none()).and_then(|s| s.line.nearest(site.gate)).map(|n| n.2);
        let of_the_town = |s: &&StreetId| self.streets.get(**s).and_then(|a| a.as_ref()).is_some_and(|a| a.village.is_none());
        let (street, _) = t.streets.iter().filter(of_the_town).filter_map(|s| Some((*s, near(s)?))).filter(|s| s.1 < look.given(&NEXT_DOOR_M)).min_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)))?;
        let rent = rent_of_a_room(look, today, w.town, t, false)?;
        let all = has_coin(look, today, w.town, t, |_| true);
        let (who, spare) = all[look.luck(w.key, "who walks round it").pick(&all.iter().map(|a| a.1).collect::<Vec<f64>>())?];
        let who: Builder = as_builder(look, today, w.town, who, spare)?;
        let let_out = 1.0 - look.given(&EMPTY_USUAL);
        let can = ((who.spare * look.given(&PUTS_IN) - asked) / (bill.coin * who.own_share).max(1e-9)).floor();
        let mut n = fits.min(can);
        while n >= 1.0 {
            let a_year = rooms_after(look, today, w.town, t, false, rent, n * b.rooms) * b.rooms * let_out - bill.upkeep;
            let worth = Hope { a_year, grows: 0.0, years: look.given(&OLD_WALLS), wait: b.months / 12.0, scrap: 0.0, patience: who.rate }.worth() * n;
            let cost = bill.coin * n;
            let there = || bill.goods.iter().all(|(g, each)| cost::months_to_have(look, w.town, *g, each * n, today.still_take(look, w.town, *g, false)) <= content_to_wait(look, b.months));
            if worth > cost + asked && there() {
                if let Some(to) = look.books.purses_of(Party::Firm(w.firm)).into_iter().find(|p| !look.books.purse(*p).closed) {
                    tray.book(who.who, NO_ANSWER, BookAct::Pay { from: who.purse, to, most: Coin::from_f64(asked), why: Why::Sold });
                }
                tray.call(Call::TakeWalls { works: id, by: who.who });
                let why = Said::new("towns.build.old_walls").with(Arg::Works(id)).with(Arg::Price(Price::from_f64(rent / 12.0)));
                let own = (cost * who.own_share).max(cost.min(who.spare - asked)).max(0.0);
                let wish = Wish { who: who.who, purse: who.purse, build, storeys: b.storeys[0].max(1) as u8, count: n as u32, cost, a_year: a_year * n, own, why };
                let (c, called) = call(look, w.town, street, look.land.streets[street].plan, &wish);
                tray.call(c);
                return Some(called);
            }
            n = (n / 2.0).floor();
        }
        None
    }
}
