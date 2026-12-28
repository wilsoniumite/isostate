//! Merchants who go along with their customers.
//!
//! People whose village gets a market of its own have bought salt, iron and cloth all their lives from the
//! merchants of the old one. Those merchants hear that a hall is being built ([`Call::MarketMeant`]), and
//! whoever sells enough to them means to come ([`Call::WouldDeal`]). When the market opens they have a
//! desk there from the first day, with a shelf for each thing that is worth the cart, and the custom of
//! those who have gone; at home they sell so much less. The shelves are filled like all others, by the
//! next cart. A market in which nobody means to deal is not opened (`towns::founders`).

use crate::Trade;
use crate::common::{Common, wage};
use crate::given::*;
use crate::house::House;
use base::*;
use board::{Call, Look, Tray};

/// Which of a house's shelves in a town would be worth one for so large a part of its customers.
fn worth_a_stall(look: &Look, common: &Common, h: &House, town: TownId, share: f64) -> Vec<usize> {
    let Some(desk) = h.desk_in(town).filter(|d| h.gone.is_none() && h.desks[*d].open().is_some()) else { return Vec::new() };
    let least = look.given(&LOT_HOURS) * wage(look, common, town, common.labourer);
    // Some weeks of it come with one cart, and have to pay for the waybill.
    let weeks = |s: &crate::house::Shelf| 1.0 + h.safe_on(look, common, town, s, &crate::common::line(look, town, look.facts.ware(facts::Ware::Good(s.good))));
    let pays = |s: &crate::house::Shelf| s.desk as usize == desk && s.sells as f64 * share * s.worth as f64 * weeks(s) >= least && common.stirs[s.good];
    h.shelves.iter().enumerate().filter(|(_, s)| pays(s)).map(|x| x.0).collect()
}

/// The part of all who buy in a town.
fn part_of(look: &Look, town: TownId, people: f64) -> f64 { look.board.towns.get(town).map_or(0.0, |t| (people / t.everybody().max(1) as f64).min(1.0)) }

impl Trade {
    /// A market is being got ready in a village.
    pub(crate) fn would_deal(&mut self, look: &Look, village: VillageId, town: TownId, people: f64, tray: &mut Tray) {
        let share = part_of(look, town, people);
        for h in &self.houses {
            if worth_a_stall(look, &self.common, h, town, share).is_empty() { continue; }
            self.meant.push((village, h.id));
            tray.call(Call::WouldDeal { village, by: h.id });
        }
    }

    /// A market has opened, and so many people have come to it from other towns: `came`. Of one that
    /// nobody was told of before, because a player founded it, everybody hears today.
    pub(crate) fn follow(&mut self, look: &Look, new: TownId, came: &[(TownId, f64)], tray: &mut Tray) {
        let village = look.board.villages.iter().find(|(_, v)| v.market == Some(new)).map(|x| x.0);
        let meant: Vec<MerchantId> = self.meant.iter().filter(|m| Some(m.0) == village).map(|m| m.1).collect();
        self.meant.retain(|m| Some(m.0) != village);
        let mut events = Vec::new();
        self.common.crowd.grow_to(look.board.towns.len().max(new.index() + 1));
        for &(old, people) in came {
            let share = part_of(look, old, people);
            let far = look.board.towns.get(old).zip(look.board.towns.get(new)).map_or(0.0, |(a, b)| a.middle.far(b.middle)) / 1000.0;
            for at in 0..self.houses.len() {
                if !meant.is_empty() && !meant.contains(&self.houses[at].id) { continue; }
                let goods: Vec<GoodId> = worth_a_stall(look, &self.common, &self.houses[at], old, share).into_iter().map(|n| self.houses[at].shelves[n].good).collect();
                if goods.is_empty() { continue; }
                let h = &mut self.houses[at];
                let Some(home) = h.desk_in(old) else { continue };
                let there = h.desk_for(look, &self.common, new, tray);
                for good in goods {
                    let Ok(n) = h.find(good, home as u8) else { continue };
                    let bought = h.shelves[h.of(good)].iter().any(|s| s.buys);
                    let s = &mut h.shelves[n];
                    // Fetched from where it is had now; from the old market if nobody says where that is.
                    s.buys |= !bought;
                    let (sells, goes, worth, paid, short) = (s.sells * share as f32, s.goes * share as f32, s.worth, s.paid, s.short);
                    // As much of what there ought to be goes along as of the customers.
                    let want = s.want * share as f32;
                    s.sells -= sells;
                    s.goes -= goes;
                    s.want -= want;
                    let n = h.shelf_for(look, good, there as u8, &mut events);
                    let s = &mut h.shelves[n];
                    s.sells += sells;
                    s.goes += goes;
                    (s.worth, s.paid, s.short) = (worth, paid, short);
                    s.want = want.max(s.sells);
                    s.lead = (far / look.given(&A_DAY_KM) + 1.0) as f32 / 7.0;
                }
            }
        }
        self.settle(look, events, tray);
    }
}
