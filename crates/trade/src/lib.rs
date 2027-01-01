//! Merchants and carriers (design pages 8 and 10).
//!
//! Knows: each merchant house, its shelves, what is on the road, and what a carter, a
//! bargeman, a railway and a lorry cost.
//! Does not know: why a price is low.
//! Decides: for each sack, sell it here now, keep it, or send it elsewhere.
//! Offers: what is on its shelves. Wants: goods where they are cheap, vehicles, hands,
//! safe loans.
//! Writes: `rates`, `routes`, `flows`.
//!
//! # How trade goes
//!
//! A **house** ([`house`]) is a family's business in one town, with a desk at home and one in
//! each town it deals with. On the weekday on which a good meets in a town, whoever has a
//! shelf for it there thinks again what a sack is worth ([`sack`]), offers and buys; in the
//! evening it sends on what is missing elsewhere ([`sending`]). Once a month it looks round
//! for something new ([`looking`]). Goods on the road have left the first store and are in
//! the second, but under seal until the day on which they come.
//!
//! A works or a building site that stands still for want of something sends for it itself. The carriers bring that
//! too ([`Trade::fetches`]), from what is left on the stalls of the other town (`world/orders.rs`).
//!
//! Where a house earns well somebody opens a second one ([`rivals`]).
//!
//! The **carriers** of a town ([`carrier`]) are paid by the merchants and pay hands, feed,
//! fuel, vehicles and tolls. What they cost ([`fares`]) is what `rates` says; routes over
//! the net ([`legs`]) follow from it.
//!
//! Houses and carriers both are `Party::Merchant`; [`house::Seat`] says which is which.
//!
//! A district that comes under another town changes nothing here: merchants own no tracts,
//! and see the farms again as buyers and sellers in the other town.
//!
//! What goes by wire or pipe is no matter of merchants. Joined towns are one market for it, and
//! `world` holds that.

mod beside;
mod card;
mod carrier;
mod check;
mod common;
mod drives;
mod fares;
mod flows;
mod founding;
mod gaps;
mod given;
mod house;
mod ice;
mod legs;
mod looking;
mod manger;
mod mouths;
mod purses;
mod rivals;
mod sack;
mod seasons;
mod sending;
mod shops;
mod stalls;
mod stores;
mod thieves;

pub use gaps::{Between, Houses, Kind, Says, Yard};
pub use given::GIVENS;
pub use shops::Shop;

use base::keep::Unreadable;
use base::*;
use board::{Call, Card, CarterLine, Done, EditWhat, Errand, Hears, Look, Night, OffLand, Opening, Part, Thing, TownLine, TradePages, Tray};
use books::{BookAct, BookDone, Why};
use carrier::Carrier;
use common::{Common, Hauler};
use facts::{Medium, Travels, Ware};
use flows::{Flows, Passing};
use house::{Event, House, Out, RUN, SEATS, Seat};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::Arc;
use ways::{Detours, NodeWhat, Reaching, RoutesFrom, WayAct, WayDone, When};

/// All that this part remembers. Its insides are its own.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Trade {
    seats: Table<MerchantId, Seat>,
    houses: Vec<House>,
    carriers: Vec<Carrier>,
    common: Common,
    flows: Flows,
    /// Who goes from each town to which others in a month, as it was last reckoned.
    travels: Table<TownId, Vec<(TownId, f32)>>,
    /// Who means to keep a stall in which village, once its market opens.
    meant: Vec<(VillageId, MerchantId)>,
    /// Markets that have opened, and how many people came to them from which town.
    opens: Vec<(TownId, Vec<(TownId, f64)>)>,
    /// What was looked up today and is not yet on the board. Gone by tomorrow.
    #[serde(skip)]
    fresh: Fresh,
}

#[derive(Clone, Debug, Default)]
struct Fresh {
    routes: Vec<(TownId, Arc<RoutesFrom>)>,
    detours: Vec<(TownId, Arc<Detours>)>,
    reach: Option<Arc<Table<TractId, Reaching>>>,
}

/// What a tonne takes for each kilometre on the roads of an old country, at the prices on the
/// board: feed, the wear of horses and carts, and the hours of whoever goes with them.
pub fn usual_carts(look: &Look) -> board::Takes<f64> { fares::usual_carts(look) }

/// Tonnes and kilometres a year on the round out to so many villagers, and back with what they sell.
pub fn usual_rounds(look: &Look, villagers: f64) -> f64 { fares::first_rounds(look, villagers) }

/// Houses thought through together on one thread.
const BATCH: usize = 32;

/// What it takes to have something fetched from another town today, by whoever does it best.
#[derive(Clone, Copy, Debug)]
pub struct Cart {
    /// Pounds for a measure, and days until it is here, those among them that it waits for a cart or that one takes to come for it.
    pub pounds: f64,
    pub days: f64,
    /// Measures for which there is room this week, and the tonnes that one of them takes up.
    pub room: f64,
    pub load: f64,
    /// Whose carriers have it, where they are paid, which place on the cart it has, and whether that goes home anyhow.
    pub by: TownId,
    pub purse: PurseId,
    pub place: u8,
    pub home: bool,
    /// It goes round by the roads, because no train or boat has room.
    pub round: bool,
}

impl Trade {
    /// What somebody in one town would pay the carriers for bringing him a thing from another that is worth so many pounds to him. None where nobody goes. Where all carts are taken for
    /// weeks there is no room.
    pub fn fetches(&self, look: &Look, from: TownId, to: TownId, good: GoodId, worth: f64) -> Option<Cart> {
        if self.common.is_forbidden(from, good) || self.common.is_forbidden(to, good) { return None; }
        let way = self.common.way(look, from, to, good, worth)?;
        let purse = self.common.hauler(way.by)?.purse;
        let room = if way.waits > look.given(&given::CLEARS_DAYS) { 0.0 } else { way.room };
        Some(Cart { pounds: way.pounds, days: way.weeks * 7.0, room, load: self.common.load_t[good] as f64, by: way.by, purse, place: way.place, home: way.home, round: way.round })
    }

    /// What was fetched today for those who had sent for it, or was bought by somebody of another town, goes on the carts like every other load, over the same roads, and past the same toll bars.
    fn hear_errand(&mut self, look: &Look, e: &Errand, passing: &mut Passing) {
        if !self.hand_over(look, [e.from, e.to, e.by], e.good, e.much.to_f64() * self.common.load_t[e.good] as f64, e.place, e.home, e.round) { return; }
        self.flows.add(e.good, e.from, e.to, e.much, e.coin + e.freight);
        self.on_the_way(look, [e.from, e.to, e.by], e.good, e.much, e.round, passing);
    }

    /// Gives a load from one town to another to the carriers of one of the two. What of it goes by rail or water with the vehicles of a third yard is given to that.
    #[allow(clippy::too_many_arguments)]
    fn hand_over(&mut self, look: &Look, [from, to, by]: [TownId; 3], good: GoodId, tonnes: f64, place: u8, home: bool, round: bool) -> bool {
        let Some(at) = self.common.hauler(by).map(|h| h.at as usize) else { return false };
        let Some(leg) = self.common.taken_by(look, from, to, by, good, round) else { return false };
        let (out, there) = if by == from { (true, to) } else { (false, from) };
        // By the roads for want of an engine, and it would have cost less by rail: whoever sent it knows that.
        let misses = round && self.common.goes(look, from, to, good).is_some_and(|usual| usual.tonne < leg.0.tonne);
        let hopes = self.common.hopes.get(from).is_some_and(|h| h.iter().any(|l| l.to == to.0));
        let asides = self.carriers[at].take_on(look, &self.common, leg, out, there, good, tonnes, place, home);
        for a in asides { self.give_aside(&a); }
        if misses || hopes { self.misses(look, from, to, good, tonnes); }
        true
    }
    fn give_aside(&mut self, a: &drives::Aside) { if let Some(h) = self.common.hauler(a.by) { self.carriers[h.at as usize].take_aside(a); } }
    fn misses(&mut self, look: &Look, from: TownId, to: TownId, good: GoodId, tonnes: f64) {
        if look.facts.goods[good].travels == Travels::OnFoot { return; }
        let (common, carriers) = (&self.common, &mut self.carriers);
        let hoped = common.hopes.get(from).and_then(|h| h.iter().find(|l| l.to == to.0));
        let Some(leg) = hoped.or_else(|| common.goes(look, from, to, good)) else { return };
        // So many tonnes would have gone by rail or by water, and did not because nobody has a train or a boat for them there. Where it was hands that were lacking an
        // engine would not have helped; and nobody buys one where there is no coal for it at any price.
        let sure = |k: WayKindId| common.drives.get(from).and_then(|d| d.get(k.index())).is_some_and(|d| d.fare.sure);
        let few = |k: WayKindId| if common.driver(from, k).is_none() { sure(k) } else { common.inns.get(from).and_then(|i| i.get(k.index())).is_some_and(|i| i.few) };
        for (kind, km, _) in leg.on.iter().filter(|on| few(on.0) && !cost::by_anybody(look, from, on.0)) {
            if let Some(h) = common.hauler(common.who_buys(from, *kind)) { carriers[h.at as usize].misses(*kind, tonnes * *km as f64); }
        }
    }

    /// As it stands when the old country is laid out. Purses, stores and sites are asked
    /// for on the tray like everything else.
    pub fn open(look: &Look, opening: &Opening, tray: &mut Tray) -> Self { Trade::begin(look, opening, tray) }

    /// Before the first day of a country of a later year: what the carriers ask on what lies there now, and
    /// the ways to all towns. Nobody hires, buys or sends anything.
    pub fn look_at_ways(&mut self, look: &Look, tray: &mut Tray) {
        self.fresh = Fresh::default();
        self.common.wake(look);
        let common = &self.common;
        self.carriers.par_iter_mut().filter(|c| c.gone.is_none()).for_each(|c| {
            // What goes on the ways is another thing in every year.
            c.repriced = true;
            c.reckon_fares(look, common);
        });
        self.common.rates = fares::usual(look, &self.common, &self.carriers, false);
        self.common.costs = fares::usual(look, &self.common, &self.carriers, true);
        let named: Vec<u8> = self.common.rates.by_kind.rows().iter().map(|r| r.carrier).collect();
        if named != self.common.named {
            tray.way(Party::Nobody, 0, WayAct::Carriers { on: named.iter().enumerate().map(|(k, c)| (WayKindId::new(k), *c)).collect() });
            self.common.named = named;
        }
        self.common.stale = look.board.towns_alive().map(|t| t.0).collect();
        self.find_ways(look, tray);
    }

    /// What goes over each way in a day by the plan of the first day, tonnes and people each way, for a
    /// year in which so many times as much went from town to town.
    pub fn usual_passing(&mut self, look: &Look, year: &[board::TownYear], scale: f64) -> Vec<(LinkId, [f32; 2], [f32; 2])> {
        let mut out: BTreeMap<LinkId, ([f32; 2], [f32; 2])> = Default::default();
        let days = rate::YEAR;
        self.travels = Table::filled(look.board.towns.len(), Vec::new());
        let route = |a: TownId, b: TownId, loads: bool| look.board.routes.get(a).and_then(|r| if loads { r.loads.get(b) } else { r.people.get(b) }).and_then(|r| r.as_ref());
        for (t, y) in year.iter().enumerate() {
            let to = TownId::new(t);
            for (good, from, much) in &y.comes {
                let Some(r) = route(*from, to, true) else { continue };
                let tonnes = (much.0 * look.facts.goods[*good].weight_t / days * scale) as f32;
                for (id, forth) in &r.links { out.entry(*id).or_default().0[usize::from(!*forth)] += tonnes; }
            }
            // On foot as ever, and of what they buy of seats a part goes further than the last tram.
            let rides = y.uses.iter().find(|u| Some(u.0) == self.common.journeys).map_or(0.0, |u| u.1.0) * look.given(&given::RIDES_OUT);
            let free = look.board.living.get(to).map(|l| l.about).filter(|a| a.kmh > 0.0).map_or(1.0, |a| a.goes[3] as f64);
            let hours = common::heads(look, to) * cost::hours_out(look.facts).0 * free * look.given(&given::FAR_PART);
            let km = hours * look.given(&cost::WALKS_KMH) + rides;
            for (there, a_km) in legs::journeys(look, &self.common, to) {
                let Some(r) = route(to, there, false) else { continue };
                let people = (km * a_km / days * scale) as f32;
                self.travels[to].push((there, people * rate::MONTH as f32));
                for (id, _) in &r.links { let p = &mut out.entry(*id).or_default().1; (p[0], p[1]) = (p[0] + people, p[1] + people); }
            }
        }
        out.into_iter().map(|(id, (tonnes, people))| (id, tonnes, people)).collect()
    }

    /// Things the houses of a day did to what all of them share.
    pub(crate) fn settle(&mut self, look: &Look, events: Vec<Event>, tray: &mut Tray) {
        self.common.are_sent(events.iter().filter_map(Event::load).collect());
        self.settle_rest(look, events, tray);
    }

    /// The same when the loads have their places already. Nothing else that happens here asks for them.
    fn settle_rest(&mut self, look: &Look, events: Vec<Event>, tray: &mut Tray) {
        for e in events {
            match e {
                Event::Sent { load, way, tonnes } => {
                    self.hand_over(look, [load.from, load.to, way.by], load.good, tonnes, way.place, way.home, way.round);
                }
                Event::Stays { from, to, good, tonnes } => self.misses(look, from, to, good, tonnes),
                Event::Aside(a) => self.give_aside(&a),
                Event::Road { town, good, by } => {
                    let c = self.common.crowd_mut(town, good);
                    c.road = (c.road + by).max(0.0);
                }
                // While it stood in the list as come in, whoever thought of sending more took a town for empty before which boats full of the same lay in the ice.
                Event::Waits { from, to, good, by, trip } => if let Some(n) = self.common.load_of(from, to, good, by, trip) { self.common.loads[n].comes = look.day + 1; },
                Event::Shelf { town, good, by } => {
                    let c = self.common.crowd_mut(town, good);
                    c.shelves = (c.shelves as i32 + by).max(0) as u16;
                }
                Event::Part { parent, desks, family } => self.part(look, parent, &desks, family, tray),
                Event::Ends { house, why } => self.wind_up(look, house, None, why, tray),
                Event::SeeksOwner => self.common.seeks_owners = true,
            }
        }
    }

    fn gather(&mut self, look: &Look, outs: Vec<Out>, tray: &mut Tray) {
        self.common.are_sent(outs.iter().flat_map(|o| &o.events).filter_map(Event::load).collect());
        for out in outs {
            tray.join(out.tray);
            self.settle_rest(look, out.events, tray);
        }
    }

    fn mind_carriers(&mut self, look: &Look, tray: &mut Tray) {
        let common = &self.common;
        let outs: Vec<Out> = self
            .carriers
            .par_iter_mut()
            .with_min_len(4)
            .map(|c| {
                let mut out = Out::default();
                if c.gone.is_none() {
                    c.day(look, common, &mut out);
                }
                out
            })
            .collect();
        self.gather(look, outs, tray);
        self.common.rates = fares::usual(look, &self.common, &self.carriers, false);
        self.common.costs = fares::usual(look, &self.common, &self.carriers, true);
        // How much a road can pass depends on who goes there, so the ways are told of it.
        let named: Vec<u8> = self.common.rates.by_kind.rows().iter().map(|r| r.carrier).collect();
        if named != self.common.named {
            tray.way(Party::Nobody, 0, WayAct::Carriers { on: named.iter().enumerate().map(|(k, c)| (WayKindId::new(k), *c)).collect() });
            self.common.named = named;
        }
        for h in self.common.haulers.rows_mut() {
            *h = None;
        }
        self.common.inns.grow_to(self.common.haulers.len(), Vec::new());
        self.common.homeward.grow_to(self.common.haulers.len(), Vec::new());
        for (at, c) in self.carriers.iter().enumerate() {
            if let (true, Some(row)) = (c.stands(), self.common.homeward.get_mut(c.town)) { *row = c.homeward(look); }
            if let (true, Some(purse), Some(row)) = (c.stands(), c.purse, self.common.haulers.get_mut(c.town)) {
                *row = Some(Hauler { purse, at: at as u32, wait_days: c.wait_days, drove_days: c.drove_days });
            }
        }
        // Who has another's trains today than yesterday, or the same for another fare, reckons his ways afresh.
        let others = self.common.who_drives(look, &self.carriers);
        for c in self.carriers.iter_mut().filter(|c| others.contains(&c.town)) { c.repriced = true; }
    }

    /// The ways out of the towns whose day it is, and what their merchants keep of them.
    fn find_ways(&mut self, look: &Look, tray: &mut Tray) {
        let every = look.given(&given::ROUTES_DAYS) as i32;
        let none = |t: TownId| look.board.routes.get(t).is_none_or(|r| r.loads.is_empty());
        // Whoever goes round by a road that was taken up looks for another.
        let closed = |id: &LinkId| look.ways.links.get(*id).is_none_or(|l| l.closed.is_some());
        self.common.stale.extend(self.common.round_by.iter().filter(|(_, by)| by.iter().any(|r| r.1.links.iter().any(|(id, _)| closed(id)))).map(|(t, _)| t));
        let due: Vec<TownId> = look
            .board
            .towns_alive()
            .filter(|(t, line)| none(*t) || self.common.stale.contains(t) || look.turn(line.key, every, "routes"))
            .map(|(t, _)| t)
            .collect();
        self.common.stale.clear();
        let found = legs::search(look, &self.common, &due, Travels::Sacks, When::Usual);
        let hopes: Vec<_> = found.par_iter().map(|(town, usual, would)| (*town, legs::hopes(look, &self.common, *town, usual, would.as_ref()))).collect();
        self.fresh.routes = found.into_iter().map(|(t, r, _)| (t, Arc::new(r))).collect();
        for (town, (stops, hopes)) in hopes {
            if let Some(row) = self.common.hopes.get_mut(town) { *row = hopes; }
            if let Some(row) = self.common.stops.get_mut(town) { *row = stops; }
        }
        // And how one gets there without them, where the usual way takes an engine or a ship.
        for (town, by) in legs::roads_round(look, &self.common, &self.fresh.routes) { if let Some(row) = self.common.round_by.get_mut(town) { *row = by; } }
        // Pipes are a net of their own, where there are any.
        let pipes = !due.is_empty() && look.ways.links.iter().any(|(_, l)| l.closed.is_none() && look.facts.way_kinds[l.kind].medium == Medium::Pipe);
        let piped = if pipes { legs::search(look, &self.common, &due, Travels::Pipe, When::Usual) } else { Vec::new() };

        // And what ice and low water make of the ways today.
        let mut other = ice::other_ways(look, &mut self.common);
        other.extend(due.iter().copied());
        let other: Vec<TownId> = other.into_iter().collect();
        // When the last water is as it usually is, those who still go round it are told so.
        if look.ways.has_seasons() || other.iter().any(|t| look.board.detours.get(*t).is_some_and(|d| !d.is_empty())) {
            let today = legs::search(look, &self.common, &other, Travels::Sacks, When::Today);
            let (fresh, common) = (&self.fresh.routes, &self.common);
            self.fresh.detours = today
                .into_par_iter()
                .filter_map(|(town, today, _)| {
                    let usual = fresh.iter().find(|f| f.0 == town).map(|f| &f.1).or_else(|| look.board.routes.get(town))?;
                    Some((town, Arc::new(Detours::beside(usual, &today))))
                })
                .collect();
            let always: Vec<(TownId, Vec<(TownId, f32)>)> = fresh.par_iter().map(|(town, usual)| (*town, legs::always(look, common, *town, usual))).collect();
            for (town, costs) in always { if let Some(row) = self.common.always.get_mut(town) { *row = costs; } }
        }

        // The same ways cost something else when the carriers have reckoned afresh.
        let common = &self.common;
        let (fresh, detours) = (&self.fresh.routes, &self.fresh.detours);
        let again: Vec<(TownId, &[fares::Fare])> = self.carriers.iter().filter(|c| c.gone.is_none() && (c.repriced || other.binary_search(&c.town).is_ok())).map(|c| (c.town, c.fares.as_slice())).collect();
        #[allow(clippy::type_complexity)]
        let found: Vec<(TownId, Vec<legs::Leg>, Vec<legs::Leg>, (Vec<f32>, f32))> = again
            .par_iter()
            .map(|(town, own)| {
                // Before the first day nobody has a yard yet, and each reckons with what he would ask.
                let theirs = common.fares_of(*town);
                let fares = if theirs.is_empty() { own } else { theirs.as_slice() };
                let new = fresh.iter().find(|f| f.0 == *town).map(|f| &f.1);
                let usual = new.or_else(|| look.board.routes.get(*town));
                let today = detours.iter().find(|d| d.0 == *town).map(|d| &d.1).or_else(|| look.board.detours.get(*town)).map(|d| &**d);
                let mut legs = usual.map_or(Vec::new(), |routes| legs::legs(look, common, fares, *town, routes, today, false));
                let rests = usual.map_or((Vec::new(), 0.0), |routes| legs::rests(look, &legs, routes));
                match piped.iter().find(|p| p.0 == *town) {
                    Some((_, routes, _)) => legs.extend(legs::legs(look, common, fares, *town, routes, None, true)),
                    // Not looked for today: what is known of pipes stands.
                    None if !due.contains(town) => legs.extend(common.legs.get(*town).into_iter().flatten().filter(|l| l.pipe).cloned()),
                    None => {}
                }
                let round = common.round_by.get(*town).map_or(Vec::new(), |by| legs::rounds(look, common, fares, *town, by));
                (*town, legs, round, rests)
            })
            .collect();
        for (town, legs, round, (rests, shut)) in found {
            ice::tell(look, &mut self.common, town, shut, tray);
            if let Some(row) = self.common.legs.get_mut(town) { *row = legs; }
            if let Some(row) = self.common.round.get_mut(town) { *row = round; }
            if let Some(row) = self.common.rests.get_mut(town) { *row = rests; }
        }
        self.common.ask_at_inns(look);
        self.common.how_far(look);
    }

    /// Has a house a shelf for a good at the desk with this store? Then it sells what lies there itself, and nobody else does it for the house.
    pub fn sells_itself(&self, house: MerchantId, store: StoreId, good: GoodId) -> bool {
        let Some(Seat::House(at)) = self.seats.get(house).copied() else { return false };
        let h = &self.houses[at as usize];
        h.desks.iter().position(|d| d.store == Some(store)).is_some_and(|desk| h.find(good, desk as u8).is_ok())
    }

    fn is_to_sweep(&self, look: &Look) -> bool {
        let every = look.given(&given::REACH_DAYS) as i32;
        let towns = look.board.towns_alive().count();
        // It looks at every field in the region, so new ways are gathered for a while first.
        let every = if self.common.new_ways { every / 3 } else { every };
        towns > 0 && self.common.swept.is_none_or(|d| look.day - d >= every)
    }

    /// Every house has its day. And beside them, once in a while, all land looks for its nearest markets: nobody asks for that before the evening, and as long as the houses waited for it so did
    /// everybody else, for up to ninety thousandths of a second.
    fn mind_houses(&mut self, look: &Look, tray: &mut Tray) {
        let sweeps = self.is_to_sweep(look);
        let common = &self.common;
        let turns = [look.turns(look.given(&given::LOOKS_DAYS) as i32, "look round"), look.turns(base::calendar::DAYS_IN_YEAR, "stock taking")];
        let houses = &mut self.houses;
        let mind = || -> Vec<Out> {
            houses
                .par_chunks_mut(BATCH)
                .map(|houses| {
                    let mut out = Out::default();
                    for h in houses {
                        if h.gone.is_none() { h.day(look, common, &turns, &mut out) } else { h.after_end(look, &mut out) }
                    }
                    out
                })
                .collect()
        };
        let (swept, outs) = rayon::join(|| sweeps.then(|| base::timed!("act/trade/houses/the nearest markets of all land", legs::sweep(look, common))), mind);
        if let Some((reach, carted)) = swept {
            self.fresh.reach = Some(reach);
            self.common.carted = carted;
            self.common.swept = Some(look.day);
            self.common.new_ways = false;
        }
        self.gather(look, outs, tray);
        self.forget_ended(look);
    }

    /// A house that gave up long ago, with nothing in the books that is still its own, is struck off. Forty to two hundred of
    /// them end in five years in a small region, and each would be looked at every day and put away with every year until 2050.
    fn forget_ended(&mut self, look: &Look) {
        // A desk that is opened after the first week is its own affair, and nobody has anything coming to him from the house that he left.
        for h in self.houses.iter_mut().filter(|h| h.from.is_some() && look.day - h.since > 7) { h.from = None; }
        // Nor will he keep a stall anywhere who has given up, or in a village that is no more.
        if !self.meant.is_empty() {
            let (seats, houses) = (&self.seats, &self.houses);
            let is_there = |who: MerchantId| match seats.get(who) { Some(Seat::House(at)) => houses[*at as usize].gone.is_none(), Some(Seat::Carrier(_)) => true, _ => false };
            self.meant.retain(|(village, who)| is_there(*who) && look.gone_since(Name::Village(*village)).is_none());
        }
        // What goes to market is looked up afresh three times a year, and on a way that was taken up nobody drives until then.
        if look.day.of_week() == 0 { self.common.carted.retain(|c| look.ways.links.get(c.link).is_some_and(|l| l.closed.is_none())); }
        let done = |h: &House| h.gone.is_some_and(|on| look.day - on > base::calendar::DAYS_IN_YEAR) && h.trips.is_empty() && look.books.purses_of(h.party()).is_empty();
        if !self.houses.iter().any(done) { return; }
        for h in self.houses.iter().filter(|h| done(h)) { if let Some(seat) = self.seats.get_mut(h.id) { *seat = Seat::Ended; } }
        self.houses.retain(|h| !done(h));
        for (at, h) in self.houses.iter().enumerate() { if let Some(seat) = self.seats.get_mut(h.id) { *seat = Seat::House(at as u32); } }
    }

    /// What others called. New purses first, since they may be needed at once.
    fn hear_calls(&mut self, look: &Look, done: &Done, tray: &mut Tray) {
        for call in &done.calls {
            match call {
                Call::Opened { owner: Party::Merchant(id), purse, store } => self.opened(look, *id, *purse, *store, tray),
                Call::TownFounded { town } => {
                    let mut came: Vec<(TownId, f64)> = Vec::new();
                    for c in &done.calls {
                        let Call::District { tract, from: Some(from), to } = c else { continue };
                        let people = look.board.live.get(*tract).filter(|_| to == town).map_or(0.0, |l| (l[0] + l[1]) as f64);
                        if people <= 0.0 { continue; }
                        match came.iter_mut().find(|c| c.0 == *from) {
                            Some(c) => c.1 += people,
                            None => came.push((*from, people)),
                        }
                    }
                    self.opens.push((*town, came));
                }
                Call::MarketMeant { village, town, people } => self.would_deal(look, *village, *town, *people as f64, tray),
                Call::TownGone { town, into } => self.town_gone(look, *town, *into, tray),
                Call::Failed { who: Party::Merchant(id), to, .. } => self.failed(look, *id, *to, tray),
                Call::Stake { by, purse, town, coin, earns, parts, gains: Some(gains), .. } if coin.is_some() && *parts > 0 => {
                    purses::for_a_road(&mut self.houses, look, &purses::List { by: *by, purse: *purse, town: *town, coin: coin.to_f64(), earns: *earns, parts: *parts }, gains, tray);
                }
                // A way made better. One that is new was heard of on the day it was laid.
                Call::Built { link: Some(link), .. } if look.ways.links.get(*link).is_some_and(|l| look.day - l.opened > 1) => self.hear_way(look, *link),
                _ => {}
            }
        }
        // One that a player founded this morning is on the board from tonight.
        let known = look.board.towns.len();
        let (now, later): (Vec<_>, Vec<_>) = std::mem::take(&mut self.opens).into_iter().partition(|o| o.0.index() < known);
        self.opens = later;
        for (town, came) in now {
            self.town_founded(look, town, tray);
            self.follow(look, town, &came, tray);
        }
    }

    /// A way has opened, whoever laid it. Those who live at its ends hear of it at once,
    /// everybody else in time.
    fn hear_way(&mut self, look: &Look, link: LinkId) {
        self.common.new_ways = true;
        let Some(link) = look.ways.links.get(link) else { return };
        for end in link.ends {
            let Some(node) = look.ways.nodes.get(end) else { continue };
            let near = match node.what {
                NodeWhat::Town(town) => Some(town),
                _ => look.board.nearest_town(node.at, |_| true),
            };
            self.common.stale.extend(near);
        }
    }

    /// Coin that partners put into a house is no gain of it, nor is what comes back to it out of a road for which it had signed: when it went there it was no loss.
    fn hear_partners(&mut self, done: &Done) {
        for h in self.houses.iter_mut().filter(|h| h.gone.is_none()) {
            let put_in = |r: &&board::Received| match r.why { Why::Founded => h.asked.is_some(), Why::WoundUp => matches!(r.from, Party::Project(_)), _ => false };
            let coin: Coin = done.came_to(h.party()).iter().filter(put_in).map(|r| r.coin).sum();
            h.paid_out -= coin.to_f64() as f32;
        }
    }

    /// What the books made of yesterday evening's and this morning's acts.
    fn hear_books(&mut self, look: &Look, done: &Done, passing: &mut Passing, tray: &mut Tray) {
        let mut events = Vec::new();
        for (who, tag, what) in &done.book {
            let (Party::Merchant(id), true) = (*who, *tag != 0) else { continue };
            match (self.seats.get(id).copied(), what) {
                (Some(Seat::Carrier(at)), BookDone::Ran(share)) if *tag >= RUN => self.carriers[at as usize].ran((*tag - RUN) as usize, *share),
                (Some(Seat::Carrier(at)), BookDone::Ran(share)) if *tag == SEATS => self.carriers[at as usize].seated(*share),
                (Some(Seat::House(at)), BookDone::Moved(_) | BookDone::Refused) if *tag < RUN => {
                    let moved = if let BookDone::Moved(a) = what { *a } else { Amount::NONE };
                    let h = &mut self.houses[at as usize];
                    let short = h.trips.iter().find(|t| t.id == *tag && !t.left).filter(|t| moved < t.amount);
                    // What was not there to be sent has left no gate, and nobody hears of it.
                    if let Some(n) = short.and_then(|t| self.common.load_of(h.desks[t.from as usize].town, h.desks[t.to as usize].town, t.good, id, *tag)) {
                        if moved.is_some() { self.common.loads[n].much = moved.to_f64() as f32 } else { self.common.loads.remove(n); }
                    }
                    let Some(trip) = h.left(look, *tag, moved, &mut events) else { continue };
                    let (from, to) = (h.desks[trip.from as usize].town, h.desks[trip.to as usize].town);
                    self.flows.add(trip.good, from, to, trip.amount, trip.coin);
                    self.on_the_way(look, [from, to, trip.by], trip.good, trip.amount, trip.round, passing);
                }
                _ => {}
            }
        }
        self.settle(look, events, tray);
    }

    /// Spreads a load over the ways it takes, and notes the tolls.
    fn on_the_way(&mut self, look: &Look, [from, to, by]: [TownId; 3], good: GoodId, amount: Amount, round: bool, passing: &mut Passing) {
        let tonnes = amount.to_f64() * self.common.load_t[good] as f64;
        let pipe = self.common.goes(look, from, to, good).is_some_and(|l| l.pipe);
        // On the board from here to there, or from there to here and read backwards.
        let on_board = |a: TownId, b: TownId| look.board.load_goes(a, b).map(|r| r.links.as_slice());
        let in_pipe = |a: TownId, b: TownId| self.common.legs.get(a).and_then(|l| l.iter().find(|l| l.pipe && l.to == b.0)).map(|l| l.links.as_slice());
        let by_road = |a: TownId, b: TownId| self.common.round.get(a).and_then(|l| l.iter().find(|l| l.to == b.0)).map(|l| l.links.as_slice());
        let find = |a: TownId, b: TownId| if round { by_road(a, b) } else if pipe { in_pipe(a, b) } else { on_board(a, b) };
        let Some((links, turned)) = find(from, to).map(|l| (l, false)).or_else(|| find(to, from).map(|l| (l, true))) else { return };
        let hauler = self.common.hauler(by).map(|h| h.at as usize);
        for (id, forth) in links {
            passing.pass(*id, *forth != turned, tonnes, 0.0);
            let Some(link) = look.ways.links.get(*id) else { continue };
            let toll = link.toll[0].to_f64() * link.length_m / 1000.0 * tonnes;
            if let (true, Some(at)) = (toll > 0.0, hauler) {
                self.carriers[at].tolls.push((*id, toll as f32));
            }
        }
    }

    /// Everything bought and sold today.
    fn hear_trades(&mut self, look: &Look, done: &Done, passing: &mut Passing, tray: &mut Tray) {
        // A house buys a good of many on one day, and all of it lies in the store by now. So it is written down in one sum.
        let mut bought: BTreeMap<(u32, TownId, GoodId), (Amount, Coin)> = BTreeMap::new();
        for t in &done.trades {
            let ware = look.facts.wares[t.ware];
            // People go to the market of a larger town for what they buy once a year, and its carriers bring it home to them.
            if let (Party::Group(who), Ware::Good(good)) = (t.buyer, ware) && let Some(home) = look.board.groups.get(who).map(|g| g.town).filter(|home| *home != t.town) {
                if let Some(round) = self.common.goes_home(look, t.town, home, good) { self.hear_errand(look, &Errand { who: t.buyer, from: t.town, to: home, good, much: t.amount, coin: t.coin, freight: Coin::NONE, by: t.town, place: 0, home: false, round }, passing); }
            }
            if let Party::Merchant(id) = t.seller {
                match (self.seats.get(id).copied(), ware) {
                    (Some(Seat::House(at)), Ware::Good(good)) => {
                        let counter = self.common.counter_h[good];
                        // Of what other merchants buy here a part leaves the town again, and some of them only put it on a shelf across the street.
                        let deals = matches!(t.buyer, Party::Merchant(id) if matches!(self.seats.get(id), Some(Seat::House(_))));
                        let stays = if deals { mouths::stays_here(&common::line(look, t.town, t.ware)) } else { 0.0 };
                        let h = &mut self.houses[at as usize];
                        h.owed += t.later.to_f64() as f32;
                        h.trust.lets = (h.trust.lets - t.later).at_least_none();
                        h.sold(look, t.town, good, t.amount, stays, if matches!(t.buyer, Party::Group(_)) { counter } else { 0.0 });
                    }
                    (Some(Seat::Carrier(at)), Ware::Good(good)) if Some(good) == self.common.journeys => {
                        self.carriers[at as usize].sold += t.amount.to_f64() as f32;
                        self.travel(look, at as usize, t.amount.to_f64(), passing);
                    }
                    _ => {}
                }
            }
            if let Party::Merchant(id) = t.buyer {
                match (self.seats.get(id).copied(), ware, t.deal) {
                    (Some(Seat::House(at)), Ware::Good(good), _) => {
                        let service = self.common.services.iter().position(|s| *s == Some(good));
                        match service {
                            Some(i) => self.houses[at as usize].served(t.town, i, good, t.amount, tray),
                            None => {
                                let sum = bought.entry((at, t.town, good)).or_insert((Amount::NONE, Coin::NONE));
                                sum.0 += t.amount;
                                sum.1 += t.coin;
                            }
                        }
                    }
                    (Some(Seat::House(at)), Ware::Loan(_), Some(deal)) if matches!(look.books.deal(deal).terms, books::Terms::Loan { .. }) => self.houses[at as usize].loans.push(deal),
                    (Some(Seat::House(at)), Ware::Room(_), Some(deal)) => {
                        let h = &mut self.houses[at as usize];
                        if let Some(d) = h.desk_in(t.town) {
                            h.desks[d].rooms.push(deal);
                        }
                    }
                    (Some(Seat::Carrier(at)), Ware::Hours(_), _) => {
                        // He writes hours down with seven figures, like all he counts by the day.
                        if let Some(new) = self.carriers[at as usize].jobs.took_on(look, t) { new.hours = new.hours as f32 as f64; }
                    }
                    _ => {}
                }
            }
        }
        for ((at, town, good), (amount, coin)) in bought { self.houses[at as usize].bought(look, town, good, amount, coin); }
    }

    /// Whoever goes from one town to another on his own feet buys nothing of anybody, so no trade
    /// tells of him. But the roads bear him, the inns see him, and whoever thinks of a coach or a
    /// railway counts him: he is who would ride. One town in seven each day, for its week.
    fn on_foot(&mut self, look: &Look, weekday: u32, passing: &mut Passing) {
        let rides: Vec<(TownId, f64, f64)> = self.carriers.iter().filter(|c| c.sold > 0.0 && c.pace > 0.0).map(|c| (c.town, c.sold as f64 / c.pace as f64, c.sold as f64)).collect();
        self.travels.grow_to(look.board.towns.len(), Vec::new());
        for (town, _) in look.board.towns_alive().filter(|(t, _)| t.0 % 7 == weekday) {
            let ridden = rides.iter().filter(|r| r.0 == town).map(|r| r.1).sum::<f64>();
            let free = look.board.living.get(town).map(|l| l.about).filter(|a| a.kmh > 0.0).map_or(1.0, |a| a.goes[3] as f64);
            // It is the hours that are given to it. Whoever has spent them in a coach has been further, and
            // does not go again on foot.
            let hours = ((common::heads(look, town) * cost::hours_out(look.facts) * free * look.given(&given::FAR_PART)).a_week().0 - ridden).max(0.0);
            let km = hours * look.given(&cost::WALKS_KMH);
            let sold = rides.iter().filter(|r| r.0 == town).map(|r| r.2).sum::<f64>();
            self.travels[town].clear();
            for (there, a_km) in legs::journeys(look, &self.common, town) {
                let Some(route) = look.board.person_goes(town, there) else { continue };
                self.travels[town].push((there, ((km + sold) * a_km * rate::WEEKS_IN_MONTH) as f32));
                // Where the best way is by rail or by water he has to buy a seat.
                let walks = |id: &LinkId| look.ways.links.get(*id).and_then(|l| look.facts.way_kinds.get(l.kind)).is_some_and(|k| k.medium == Medium::Road);
                if !route.links.iter().all(|(id, _)| walks(id)) { continue; }
                for (id, forth) in &route.links {
                    passing.pass(*id, *forth, 0.0, km * a_km);
                    passing.pass(*id, !*forth, 0.0, km * a_km);
                }
            }
        }
    }

    /// People who bought a journey, spread over the towns they are likely to go to: many to
    /// a large town, few to a distant one.
    fn travel(&mut self, look: &Look, at: usize, km: f64, passing: &mut Passing) {
        let town = self.carriers[at].town;
        for (there, a_km) in legs::journeys(look, &self.common, town) {
            let Some(route) = look.board.person_goes(town, there) else { continue };
            let people = km * a_km;
            for (id, forth) in &route.links {
                passing.pass(*id, *forth, 0.0, people);
                passing.pass(*id, !*forth, 0.0, people);
                let Some(link) = look.ways.links.get(*id) else { continue };
                let toll = link.toll[1].to_f64() * link.length_m / 1000.0 * people * 2.0;
                if toll > 0.0 {
                    self.carriers[at].tolls.push((*id, toll as f32));
                }
            }
        }
    }
}

impl House {
    /// One day of a merchant. `turns` say who looks round today and who takes stock.
    pub(crate) fn day(&mut self, look: &Look, common: &Common, turns: &[Turns; 2], out: &mut Out) {
        base::timed!("act/trade/houses/mind/arrivals", self.arrivals(look, out));
        let step = base::watch!("act/trade/houses/mind/market days");
        let today = look.day.of_week() as u8;
        let mut wishes = Vec::new();
        for at in 0..self.shelves.len() {
            if self.shelves.weekday(at) == today {
                wishes.extend(self.market_day(at, look, common, out));
            }
        }
        drop(step);
        base::timed!("act/trade/houses/mind/spend", self.spend(wishes, look, out));
        base::timed!("act/trade/houses/mind/errands", self.errands(look, common, out));
        if today == self.reckons {
            let _step = base::watch!("act/trade/houses/mind/reckon");
            self.reckon(look, common, out);
            // A merchant hears first which bank is talked about, and has most of its paper.
            for purse in self.desks.iter().filter_map(|d| d.purse) {
                for act in cost::wants_coin(look, self.key, purse) { out.tray.book(self.party(), 0, act); }
            }
        }
        if turns[0].is(self.key) {
            let _step = base::watch!("act/trade/houses/mind/look round");
            self.look_round(look, common, out);
        }
        // Last of all, for whoever gives up puts up no shelf after that. Somebody who has asked the whole town for partners in vain gives up too.
        // But not he who has found some since he last went through his books.
        if self.venture.is_some() && look.day - self.since > look.given(&given::STAKE_DAYS) as i32 + 14 && look.books.owners(self.party()).is_empty() {
            out.events.push(Event::Ends { house: self.id, why: Said::new("merchant.house.ended.no_partners") });
        } else if turns[1].is(self.key) {
            let _step = base::watch!("act/trade/houses/mind/stock taking");
            self.stock_taking(look, common, out);
        }
    }

    /// The evening of a market day: what lies here and is missing elsewhere goes on its way.
    fn evening(&mut self, look: &Look, common: &Common, out: &mut Out) {
        let today = look.day.of_week() as u8;
        for at in 0..self.shelves.len() {
            if self.shelves.weekday(at) == today {
                self.send_on(at, look, common, out);
            }
        }
    }

    fn sold(&mut self, look: &Look, town: TownId, good: GoodId, amount: Amount, stays: f64, counter_h: f32) {
        let Some(d) = self.desk_in(town) else { return };
        if let Ok(s) = self.find(good, d as u8) {
            self.shelves[s].sold += amount.to_f64() as f32;
            self.shelves[s].passed += (amount.to_f64() * stays) as f32;
            self.shelves[s].stirred = look.day;
        }
        self.desks[d].due[0] += amount.to_f64() as f32 * counter_h;
    }

    /// All that was bought of a good at one desk today.
    fn bought(&mut self, look: &Look, town: TownId, good: GoodId, amount: Amount, coin: Coin) {
        let Some(d) = self.desk_in(town) else { return };
        let Ok(s) = self.find(good, d as u8) else { return };
        let new = amount.to_f64();
        let before = self.at_hand(look, s) - new;
        self.shelves[s].takes_in(before, new, coin.to_f64() / new.max(1e-9));
        self.shelves[s].stirred = look.day;
    }

    /// A clerk or a shop hand has come and done the work: it is used on the spot.
    fn served(&mut self, town: TownId, service: usize, good: GoodId, amount: Amount, tray: &mut Tray) {
        let Some(d) = self.desk_in(town) else { return };
        let due = &mut self.desks[d].due[service];
        *due = (*due - amount.to_f64() as f32).max(0.0);
        if let Some(store) = self.desks[d].store {
            tray.book(self.party(), 0, BookAct::Run { store, takes: vec![(good, amount)], gives: Vec::new(), why: Why::UsedUp, rest: books::Rest::Usual });
        }
    }
}

impl Trade {
    /// Its pages of the board. It reads three of tonight: who has a market, what lies in the barns, and who has heard what.
    pub fn post(&self, night: &Night, mine: &mut TradePages, towns: &Table<TownId, TownLine>, off_land: &Table<TownId, Vec<OffLand>>, hears: Hears) {
        *mine.rates = self.common.rates.clone();
        mine.trust.extend(self.houses.iter().filter(|h| h.gone.is_none() && h.trust.days > 0).map(|h| (h.id, h.trust)));
        let houses = self.houses.iter().filter_map(|h| Some((h.id, h.gone?)));
        let carriers = self.carriers.iter().filter_map(|c| Some((c.id, c.gone?)));
        mine.over.extend(houses.chain(carriers).filter(|o| !night.books.purses_of(Party::Merchant(o.0)).is_empty()));
        let rows = self.fresh.routes.iter().map(|r| r.0.index() + 1).max().unwrap_or(0).max(towns.len());
        mine.routes.grow_to(rows, Arc::new(RoutesFrom::default()));
        for (town, routes) in &self.fresh.routes {
            mine.routes[*town] = routes.clone();
        }
        mine.detours.grow_to(rows, Arc::new(Detours::default()));
        for (town, detours) in &self.fresh.detours { mine.detours[*town] = detours.clone(); }
        *mine.ahead = ice::ahead(self, &mine.wares, night.facts);
        if let Some(reach) = &self.fresh.reach {
            *mine.reach = reach.clone();
        }
        *mine.flows = self.flows.page();
        mouths::post(&self.common, night, &mut mine.wares, towns, off_land, hears);
        *mine.travels = self.travels.iter().filter(|(t, _)| towns.get(*t).is_some_and(|t| t.gone.is_none())).flat_map(|(from, to)| to.iter().map(move |(to, a_month)| board::Travel { from, to: *to, a_month: ByMonth::of(*a_month) })).collect();
        mine.travels.sort_by_key(|t| (t.from, t.to));
        mine.carters.grow_to(towns.len(), CarterLine::default());
        mine.carters.rows_mut().fill(CarterLine::default());
        for c in self.carriers.iter().filter(|c| c.stands()) {
            // Nobody waits longer than from one round to the next. While the carriers are further
            // behind than that, villagers go with a cart of their own.
            let comes = c.round_waits <= 7.0;
            if let Some(line) = mine.carters.get_mut(c.town) { *line = CarterLine { purse: c.purse.filter(|_| comes), tonne: c.round, a_month: ByDay::of(c.rounds[0]).a_month().kept(), seat_kmh: c.pace, rides: c.purse }; }
        }
    }
}

impl Part for Trade {
    fn name(&self) -> &'static str { "trade" }
    fn givens(&self) -> &'static [&'static Given] { GIVENS }

    fn engage(&mut self, look: &Look, opening: &Opening, tray: &mut Tray) {
        let carts = fares::usual_carts(look);
        for c in &self.carriers { c.keeps(look, opening, &carts, tray); }
        for h in self.houses.iter_mut().filter(|h| h.gone.is_none()) {
            h.trades(look, tray);
            h.trust.since = cost::stood_since(look, h.key);
        }
    }

    fn act(&mut self, look: &Look, tray: &mut Tray) {
        self.fresh = Fresh::default();
        self.common.wake(look);
        {
            let _step = watch!("act/trade/carriers");
            self.mind_carriers(look, tray);
        }
        {
            let _step = watch!("act/trade/routes to all towns");
            self.find_ways(look, tray);
        }
        let _step = watch!("act/trade/houses");
        base::timed!("act/trade/houses/mind", self.mind_houses(look, tray));
        base::timed!("act/trade/houses/rivals", self.rivals(look, tray));
    }

    fn hear(&mut self, look: &Look, done: &Done, tray: &mut Tray) {
        let mut passing = Passing::default();
        // What was handed on last evening is with the daughter houses since this morning.
        self.houses.iter_mut().for_each(|h| h.handed.clear());
        // The loads first: the books have moved them already. Who hears of a new store before
        // that takes what is under seal in it for goods that lie there, and hands them down.
        base::timed!("hear/trade/books", self.hear_books(look, done, &mut passing, tray));
        base::timed!("hear/trade/calls", self.hear_calls(look, done, tray));
        for (_, _, answer) in &done.ways {
            if let Ok(WayDone::Link(link)) = answer {
                self.hear_way(look, *link);
            }
        }
        base::timed!("hear/trade/partners", self.hear_partners(done));
        for r in done.received.iter().filter(|r| r.why == Why::Freight) {
            let (Party::Group(from), Party::Merchant(id)) = (r.from, r.to) else { continue };
            let Some(Seat::Carrier(at)) = self.seats.get(id).copied() else { continue };
            let c = &mut self.carriers[at as usize];
            // Whoever pays the carriers of another town has had something brought from its market. That is no round through the villages, and they have it on their carts already ([`Trade::hear_trades`]).
            if look.board.groups.get(from).is_none_or(|g| g.town == c.town) { c.went_round(look, r.coin); }
        }
        base::timed!("hear/trade/trades", self.hear_trades(look, done, &mut passing, tray));
        for e in &done.errands { self.hear_errand(look, e, &mut passing); }
        let common = &self.common;
        let outs: Vec<Out> = self
            .houses
            .par_chunks_mut(BATCH)
            .map(|houses| {
                let mut out = Out::default();
                for h in houses.iter_mut().filter(|h| h.gone.is_none()) {
                    let _step = base::watch!("hear/trade/evening");
                    h.evening(look, common, &mut out);
                }
                out
            })
            .collect();
        let step = base::watch!("hear/trade/gather");
        self.gather(look, outs, tray);
        self.flows.turn();
        drop(step);
        // Farmers and villagers were on the lanes too. A seventh of the links each day, with a
        // week's carts on each.
        let weekday = look.day.of_week() as u32;
        let mut near = Passing::default();
        near.near = true;
        for c in self.common.carted.iter().filter(|c| c.link.0 % 7 == weekday) { near.pass(c.link, c.forth, c.tonnes as f64 * 7.0, c.people as f64 * 7.0); }
        base::timed!("hear/trade/on foot", self.on_foot(look, weekday, &mut passing));
        for all in [passing, near] { all.tell(look, |act| tray.way(Party::Nobody, 0, act)); }
    }

    fn edit(&mut self, look: &Look, edit: &EditWhat, tray: &mut Tray) -> bool {
        match edit {
            EditWhat::ForbidTrade { town, good, forbid } => {
                if !common::alive(look, *town) {
                    return false;
                }
                if *forbid {
                    self.common.forbidden.insert((*town, *good));
                } else {
                    self.common.forbidden.remove(&(*town, *good));
                }
                true
            }
            // Goods from nowhere go onto the shelf of whoever deals in them.
            EditWhat::GiveGoods { town, good, amount } => {
                let common = &self.common;
                let family = common.family_of.get(*good).copied();
                let deals = |h: &House| family.is_some_and(|f| h.families.contains(&f));
                let Some(h) = self
                    .houses
                    .iter_mut()
                    .filter(|h| h.gone.is_none() && h.home() == *town && h.desks[0].store.is_some())
                    .max_by(|a, b| deals(a).cmp(&deals(b)).then(a.worth.total_cmp(&b.worth)).then(b.id.cmp(&a.id)))
                else {
                    return false;
                };
                let Some(store) = h.desks[0].store else { return false };
                let mut events = Vec::new();
                let shelf = h.shelf_for(look, *good, 0, &mut events);
                // Nobody paid for it, and where it is new nobody can say what it fetches. So it is
                // reckoned at what one would cost there, or it would lie unasked for ever.
                if h.shelves[shelf].paid <= 0.0 && let Some(costs) = cost::to_have(look, *town, *good) { h.shelves[shelf].paid = costs as f32; }
                let what = vec![(*good, Amount(amount.0.abs()))];
                let (takes, gives) = if amount.0 < 0 { (what, Vec::new()) } else { (Vec::new(), what) };
                tray.book(Party::Hand, 0, BookAct::Run { store, takes, gives, why: Why::ByHand, rest: books::Rest::Usual });
                self.settle(look, events, tray);
                true
            }
            _ => false,
        }
    }

    fn card(&self, look: &Look, thing: Thing) -> Option<Card> { card::card(self, look, thing) }
    fn thinks(&self, look: &Look, who: Party) -> Vec<(String, f64)> { card::thinks(self, look, who) }
    fn check(&self, look: &Look) -> Vec<String> { check::check(self, look) }
    fn names(&self, each: &mut dyn FnMut(&base::leaves::Place, Name)) {
        base::leaves::names(self, each);
        // Two lists hold towns by bare numbers, which say nothing of what they are: where a cart from each town goes, and to which each carrier has some on the way.
        #[derive(serde::Serialize)]
        struct ByNumber { legs: Table<TownId, Vec<TownId>>, homes: Vec<TownId> }
        let legs = Table::from_vec(self.common.legs.rows().iter().map(|row| row.iter().map(|l| TownId(l.to)).collect()).collect());
        base::leaves::names(&ByNumber { legs, homes: self.carriers.iter().flat_map(|c| c.homes.iter().map(|h| TownId(h.town))).collect() }, each);
    }
    fn remembers(&self) -> &'static [(&'static str, &'static str)] {
        &[
            ("common.loads", "a load is on the road and heard of, whatever has become of him who sent it"),
            ("houses.trips.by", "a load is on the road, whoever's cart it went with"),
            ("flows", "what went between two towns in about the last month, and less of it every day"),
            ("houses.desks.town", "a desk in a town that is no more stands empty: the others are known by their place behind it"),
            ("houses.id", "whoever has ended stays on the list until his books are closed"),
            ("carriers.id", "the same of the carriers"),
        ]
    }
    fn keep(&self) -> Vec<u8> { base::keep::to_bytes(self) }
    fn fetch(&mut self, bytes: &[u8]) -> Result<(), Unreadable> { *self = base::keep::from_bytes(bytes)?; Ok(()) }
}
