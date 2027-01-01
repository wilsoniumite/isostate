//! What it takes to get from one place to another (design page 8).
//!
//! Knows: every path, road, canal, railway, river, sea lane, pipe and wire, who owns
//! it, what it is made of and what passes on it; and how to find a line for a new one.
//! Does not know: who wants to travel, or what a load is worth. What a carter costs is
//! told to it in [`Rates`].
//! Promises: one answer. Traders, settlers, whoever sites a works and the picture all
//! ask here. The builder and the carrier reckon with the same ground.
//!
//! # Getting about
//!
//! **Nowhere is cut off that one can walk to.** Beside the ways there is always the open
//! ground, with a pack horse, a river waded or crossed in somebody's boat, and every bank
//! and beach is a landing, if a slow one. So a village has a price for everything on the
//! day it is founded, and a road is worth what it takes off that price. `None` means water
//! or the edge of the region.
//!
//! **A load is put down only where its vehicle cannot go on.** Kinds of way that share a
//! vehicle are gone through in one; between pack horse and cart, cart and barge, barge
//! and ship, lorry and train it is taken off and put on, at a bare landing with more trouble
//! than at a quay.
//!
//! **What everybody uses becomes slower.** A full way costs more, with the fourth power of
//! how full it is, reckoned from the mean of thirty days. Nothing is ever shut for being
//! full.
//!
//! **Water has its seasons.** A river low in August floats half a load, and one under ice floats none.
//! So what a way costs depends on when one asks, and [`When`] says it: whoever sends a load today asks
//! for [`When::Today`], whoever means to build, move or settle for the mean of a usual year, and whoever
//! lays in for the winter for the ways that stay open all through it ([`When::Always`]). The hands of a
//! boat are paid while it lies still, so every month in which it goes bears a part of those in which it
//! does not. What the ice does is said in `ice.rs`; the day's water is told by `fields`
//! ([`WayAct::Water`]).
//!
//! # Building
//!
//! [`Ways::find_line`] looks for a line and tells the amounts; `cost` prices them;
//! [`WayAct::Open`] lays it. It goes round whatever [`LinePrices::ground`] says cannot be had,
//! yards above all, and gives up at what [`LineAsk::most`] allows, so whoever asks looks in
//! the purse first. A plan runs from the one spot asked for to the other, except
//! that with `reuse` it ends where it meets a way that is as good already and leads on. Hand
//! the plan and the two nodes meant to `Open` all the same: it joins the new way to the old
//! one there. See `line/mod.rs` for how the line is found and `act.rs` for what an act does.
//!
//! # What is kept
//!
//! Nodes, links, and a little that is remembered of the ground. Whatever is worked out from
//! these (the packed net, the drawers for finding things by place, the lie of the land) is
//! made again when it is first asked for, and comes out the same.

mod act;
mod boxes;
mod fares;
mod given;
mod ground;
mod ice;
mod kept;
mod kinds;
mod lanes;
mod line;
mod net;
mod pack;
mod queue;
mod reach;
mod relief;
mod routes;
mod sweep;
mod trip;
mod water;
mod words;

pub use given::{ABUT_M, FERRY_KM, GATE_M, GIVENS};
pub use ground::wade_km;
pub use ice::{Cold, sky_over};
pub use reach::Sends;

use base::geo::Bounds;
use base::*;
use facts::{Catalogue, Travels};
use land::Land;
use serde::{Deserialize, Serialize};
use std::sync::{Arc, OnceLock};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Ways {
    pub nodes: Table<NodeId, Node>,
    pub links: Table<LinkId, Link>,
    /// What acts have to know of the facts, and of the ground.
    pub(crate) kinds: Table<WayKindId, kinds::KindOf>,
    pub(crate) ground: Arc<ground::Ground>,
    /// Who goes on each kind of way now, as [`WayAct::Carriers`] told.
    pub(crate) carriers: Table<WayKindId, u8>,
    /// The day of the last act.
    pub(crate) today: Option<Day>,
    #[serde(skip)]
    pub(crate) near: OnceLock<Arc<net::Near>>,
    #[serde(skip)]
    pub(crate) pack: OnceLock<Arc<pack::Pack>>,
    #[serde(skip)]
    pub(crate) relief: OnceLock<Arc<relief::Relief>>,
}

/// A point on the net of ways. Every town middle, works gate, quay, station and
/// junction has one. New ones are put in wherever a way must begin, end or branch.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Node {
    pub key: Key,
    pub at: Spot,
    pub what: NodeWhat,
    pub since: Day,
    pub gone: Option<Day>,
    /// The links that meet here, standing or closed.
    pub links: Vec<LinkId>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum NodeWhat { Town(TownId), Village(VillageId), Gate(SiteId), Junction, Ford, Landing, Quay(SiteId), Station(SiteId), Farmland(TractId), Edge }

/// One way between two nodes, on the ground it really takes.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Link {
    pub key: Key,
    pub kind: WayKindId,
    pub ends: [NodeId; 2],
    #[serde(with = "kept::line")]
    pub line: Line,
    /// Metres above the sea of the way itself at each spot of `line`.
    #[serde(with = "kept::levels")]
    pub level_m: Vec<f32>,
    pub pieces: Vec<Piece>,
    pub length_m: f64,
    /// Metres climbed going from the first end to the second, and coming back.
    pub climb_m: [f32; 2],
    pub owner: Party,
    /// Asked for each tonne-kilometre and each traveller's kilometre.
    pub toll: [Price; 2],
    pub opened: Day,
    pub closed: Option<Day>,
    /// Lanes or tracks.
    pub lanes: u8,
    /// 1 is new, 0 is gone. Mended by its owner, or grown over.
    pub sound: f32,
    /// What passed in the last thirty days, each way: tonnes and travellers a day.
    pub tonnes: [f32; 2],
    pub people: [f32; 2],
    /// Of these, both ways together, what goes no further than its own market: the carts of farms
    /// and works, the carriers' rounds, and whoever walks in from a village. A road carries some all
    /// along, and none of it would go by a new line between two towns.
    pub near: [f32; 2],
    /// The same over the last year, or since it was opened or bettered if that is less: tonnes and
    /// people a day, both ways, and what of them went no further than its own market. A river is
    /// empty in January and the road beside it full, so whoever judges a way for good asks for
    /// this ([`Link::a_day`]).
    pub(crate) year: [f32; 4],
    pub(crate) counted: u16,
    /// Which part of a full load a boat carries on it in each month, in 255ths: low water
    /// takes some of it and ice all. 255 all year on land.
    pub boats: [u8; 12],
    /// The water it is, if boats go on it.
    pub water: Option<Water>,
    /// Cubic metres a second that can be led to the highest lock of a canal. A boat takes a
    /// lock of it down on either side, so this is what a canal passes at most.
    pub top_water: Option<f32>,
    /// How many times as far a kilometre of it feels as one of a new and empty way: worn,
    /// full or shallow. Noted when it has changed by more than anybody would overlook. `felt` in the
    /// mean of a usual year, `now` with the water of today: [`SHUT`] while ice stops the boats.
    pub felt: f32,
    pub now: f32,
    /// Where it runs between houses, in metres from its first end. No motor goes there as it does
    /// between the fields, and what that costs is in [`Rate`]. Told by [`WayAct::Among`].
    pub among: Vec<[f32; 2]>,
    /// What took its place when it was closed. Acts that still name it are done to that.
    pub became: Option<LinkId>,
    /// Kinds it has been, and the day on which each of them ended.
    pub was: Vec<(Day, WayKindId)>,
    /// What passed since it was last smoothed: tonnes each way, people each way.
    pub(crate) passed: [f32; 4],
    pub(crate) passed_near: [f32; 2],
}

/// What a way feels like on which nobody can go today.
pub const SHUT: f32 = 1.0e15;

/// The water of a river, a lake, a canal or a lane at sea.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Water {
    /// The stretch of river it is.
    pub reach: Option<ReachId>,
    pub salt: bool,
    /// Metres of water that have to grow cold before there is ice.
    pub deep_m: f32,
    /// In 255ths: the part of each month in which there is no ice that stops a boat, and which part of
    /// a full load a boat takes then, both in the mean of many years. `Link::boats` is one times the
    /// other.
    pub open: [u8; 12],
    pub loads: [u8; 12],
    /// Which part of a full load a boat takes today, in 255ths. Nought while ice stops it.
    pub today: u8,
    /// The day on which the ice shut it.
    pub shut: Option<Day>,
}

impl Water {
    /// Which part of a full load a boat takes on a river that carries so much. Where the tide comes in
    /// there is water every day.
    pub fn loads_at(r: &land::Reach, flow: f64) -> u8 { (water::load(r, flow) * 255.0).round() as u8 }
    /// Which part of a usual year boats can go at all.
    pub fn open_a_year(&self) -> f64 { self.open.iter().map(|m| *m as f64).sum::<f64>() / (12.0 * 255.0) }
}

/// For when somebody asks what a way costs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum When {
    /// In the mean of a usual year: for whoever builds, settles or plans.
    #[default]
    Usual,
    /// With the ice and the low water of today: for whoever sends something.
    Today,
    /// Only by what is open and floats a good load in every month of a usual year: how it goes when the
    /// rest is shut.
    Always,
}

/// A stretch of a link by what carries it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Piece {
    pub what: PieceWhat,
    pub from_m: f32,
    pub to_m: f32,
    /// Metres high or deep; for a lock, metres raised.
    pub high_m: f32,
    pub material: Option<MaterialId>,
    /// What it was built as, where it is not what the kind of way usually has there: a bridge of long spans
    /// over a great river.
    pub by: Option<BuildId>,
}

impl Piece {
    /// Is the way over water there, or in it? Nobody turns off in the middle of that.
    pub(crate) fn is_over_water(&self) -> bool { matches!(self.what, PieceWhat::Ford | PieceWhat::Ferry | PieceWhat::Bridge) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum PieceWhat {
    Level, Cutting, Bank, Bridge, Viaduct, Tunnel, Lock, Ford, Ferry,
    /// Wagons are wound up it on a rope, by an engine at its top; `high_m` is how much they rise.
    Rope,
    /// Out of reach of any coast, where the sea was made wider than the map has it ([`Ways::widen_sea`]): `high_m` is
    /// how many times as far it is.
    OpenSea,
}

// ---------------------------------------------------------------- carriage

/// What carriers ask, by way kind. Posted by `trade`, which pays them.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Rates {
    pub by_kind: Table<WayKindId, Rate>,
    /// Over open ground, with a pack animal.
    pub open: Rate,
}

/// Pounds. The best carrier known on this kind of way.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Rate {
    /// Which of the kind's carriers this is.
    pub carrier: u8,
    pub tonne_km: f64,
    pub tonne_m_up: f64,
    /// Each time a tonne is taken on or off.
    pub tonne_load: f64,
    pub person_km: f64,
    pub hours_km: f64,
    pub hours_load: f64,
    /// How many times as much an hour on it counts for as one in a seat: nought or 1 for whoever is
    /// carried, more for whoever goes on his own feet.
    pub weary: f64,
    /// What a kilometre between houses costs beyond one between fields, for a tonne and for a seat, and
    /// how many hours more it takes: nothing for whoever goes no faster than a street lets him.
    pub tonne_among: f64,
    pub person_among: f64,
    pub hours_among: f64,
}

impl Rate {
    /// Pounds for a traveller's kilometre, to whom an hour in a seat is worth `hour`.
    pub fn person(&self, hour: f64) -> f64 { self.person_km + self.hours_km * self.weary.max(1.0) * hour }
    /// Pounds more for each kilometre of it that runs between houses, for a tonne and for a traveller.
    pub fn among(&self, hour: f64) -> [f64; 2] { [self.tonne_among, self.person_among + self.hours_among * self.weary.max(1.0) * hour] }
}

/// How to get from one place to another, by the cheapest way for a kind of load.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Route {
    /// Pounds for a tonne, everything counted, tolls too.
    pub tonne: f64,
    pub km: f32,
    pub hours: f32,
    /// How often it is unloaded and loaded again on the way.
    pub changes: u8,
    /// The links used and whether from first end to second.
    pub links: Vec<(LinkId, bool)>,
}

/// A route for one load ([`Ways::trip`]), and which part of each of its links it goes along. One comes on to a road somewhere in its middle and leaves another before its end, so of the first and the last of them that is mostly not all.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Trip { pub route: Route, pub parts: Vec<f64> }

impl Trip {
    /// Of the first and of the last of its links it goes along so much, and where there is only one along both parts of it.
    pub(crate) fn of(route: Route, [first, last]: [f64; 2]) -> Trip {
        let mut parts = vec![1.0; route.links.len()];
        if let Some(p) = parts.first_mut() { *p *= first; }
        if let Some(p) = parts.last_mut() { *p *= last; }
        Trip { route, parts }
    }
}

/// From one node to every town, in the mean of a usual year. `None` where nothing leads.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RoutesFrom {
    pub loads: Table<TownId, Option<Route>>,
    /// For a traveller: `tonne` is then pounds for one person, with their time.
    pub people: Table<TownId, Option<Route>>,
}

/// To which towns it is another way today than in the mean of a year, or a dearer or cheaper one,
/// because of ice or low water, and how that one goes: `None` where nobody gets there until the
/// thaw. In the order of the towns, for loads and for travellers.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Detours {
    pub loads: Vec<(TownId, Option<Route>)>,
    pub people: Vec<(TownId, Option<Route>)>,
}

impl Detours {
    /// What is left of today's ways when those are taken out that are the usual ones.
    pub fn beside(usual: &RoutesFrom, today: &RoutesFrom) -> Detours {
        let pick = |usual: &Table<TownId, Option<Route>>, today: &Table<TownId, Option<Route>>| {
            let same = |a: &Option<Route>, b: &Option<Route>| match (a, b) {
                (Some(a), Some(b)) => a.links == b.links && (a.tonne - b.tonne).abs() <= given::NOTICED.value * b.tonne,
                (None, None) => true,
                _ => false,
            };
            today.iter().filter(|(to, r)| usual.get(*to).is_none_or(|u| !same(r, u))).map(|(to, r)| (to, r.clone())).collect()
        };
        Detours { loads: pick(&usual.loads, &today.loads), people: pick(&usual.people, &today.people) }
    }
    pub fn is_empty(&self) -> bool { self.loads.is_empty() && self.people.is_empty() }
}

/// Which market lies nearest to a tract, and which next, by the cost of a tonne.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Reaching {
    pub near: Option<(TownId, f32)>,
    pub next: Option<(TownId, f32)>,
    /// Kilometres to the nearest, and to the next. Beasts walk and milk sours by these and
    /// not by pounds.
    pub km: f32,
    pub next_km: f32,
}

/// What farmers, villagers and their carriers bring over a link in a day, one way.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Carted { pub link: LinkId, pub forth: bool, pub tonnes: f32, pub people: f32 }

impl Link {
    /// Each kind that it has been, and the day on which it became that, the first first. Bettered in its place it is the same way, and it was opened long before.
    pub fn kinds(&self) -> impl Iterator<Item = (Day, WayKindId)> + '_ {
        std::iter::once(self.opened).chain(self.was.iter().map(|w| w.0)).zip(self.was.iter().map(|w| w.1).chain([self.kind]))
    }
    /// The day on which it became what it was on a day.
    pub fn kind_since(&self, day: Day) -> Day { self.kinds().map(|k| k.0).take_while(|d| *d <= day).last().unwrap_or(self.opened) }
    /// Tonnes and people a day, both ways, over the last year.
    pub fn a_day(&self) -> [f64; 2] { [self.year[0] as f64, self.year[1] as f64] }
    /// So much goes on it, as if it had been so for a year: told by whoever puts a country there that has
    /// stood for long.
    pub fn carries(&mut self, tonnes: [f32; 2], people: [f32; 2]) {
        (self.tonnes, self.people, self.near) = (tonnes, people, [0.0; 2]);
        self.year = [tonnes[0] + tonnes[1], people[0] + people[1], 0.0, 0.0];
        self.counted = calendar::DAYS_IN_YEAR as u16;
    }
    /// The same without the carts and the people that only go to their own market.
    pub fn through_a_day(&self) -> [f64; 2] { [0, 1].map(|i| (self.year[i] - self.year[2 + i]).max(0.0) as f64) }

    /// What a kilometre feels like in a month of a usual year on the days on which boats go, and which
    /// part of the month those are. On land every month is alike.
    pub fn in_month(&self, month: usize) -> (f64, f64) {
        let Some(w) = &self.water else { return (self.felt as f64, 1.0) };
        let lies = self.boats_a_year() / w.open_a_year().max(0.05);
        (self.felt as f64 * lies * 255.0 / (w.loads[month] as f64).max(5.0), w.open[month] as f64 / 255.0)
    }
}

impl Ways {
    pub fn new() -> Ways { Ways::default() }
    /// The rivers, lakes and sea lanes that are there without anybody building.
    pub fn from_water(land: &Land, all: &Catalogue) -> Ways { water::from_water(land, all) }
    /// The way that a name stands for today: itself, or whatever took its place. None where it was given up.
    pub fn now(&self, link: LinkId) -> Option<LinkId> {
        let mut id = link;
        loop {
            let l = self.links.get(id)?;
            if l.closed.is_none() { return Some(id); }
            id = l.became?;
        }
    }
    /// Makes the open sea so many times as wide for whoever sails over it as it is on the map: only the part of a lane that
    /// runs far from every coast. The lanes, the landings and the land stay the same, so two histories
    /// differ in nothing but how far the other shore is, in days as well as in pounds. To be asked for before anybody has sailed.
    pub fn widen_sea(&mut self, land: &Land, times: f64) { lanes::widen(self, land, times) }

    /// Everything that can be reached from a node, and at what cost. An hour of a
    /// traveller's time is worth `hour`. Called for each town on a day of its own.
    /// `towns` is the node of every town in the order of their ids.
    pub fn routes_from(&self, from: NodeId, towns: &[NodeId], rates: &Rates, travels: Travels, hour: f64, when: When, all: &Catalogue) -> RoutesFrom {
        routes::routes_from(self, from, towns, rates, travels, hour, when, all)
    }
    /// For loads alone.
    pub fn loads_from(&self, from: NodeId, towns: &[NodeId], rates: &Rates, travels: Travels, when: When, all: &Catalogue) -> Table<TownId, Option<Route>> {
        routes::every(self, from, towns, &fares::Fares::for_loads(rates, travels, all).at(when))
    }
    /// Does ice stop the boats on it today?
    pub fn is_shut(&self, link: LinkId) -> bool { self.links.get(link).is_some_and(|l| l.water.is_some_and(|w| w.today == 0)) }
    /// Is any water on which boats go another today than in the mean of a year, by so much that
    /// somebody would go another way for it?
    pub fn has_seasons(&self) -> bool { self.links.iter().any(|(_, l)| l.closed.is_none() && l.now != l.felt) }
    /// The two markets nearest to every tract in use, all found in one sweep outward from
    /// every town at once, over open ground and along the ways.
    ///
    /// Everything that `sends` says of a tract is let run to its market by the same way, and
    /// what that comes to on each link is given beside it: these are the carts on the lanes.
    pub fn reaching(&self, land: &Land, towns: &[(TownId, NodeId)], rates: &Rates, all: &Catalogue, sends: Sends) -> (Table<TractId, Reaching>, Vec<Carted>) {
        reach::reaching(self, land, towns, rates, all, sends)
    }
    /// One route, for a question with one answer. Off the ways it goes over open ground.
    pub fn route(&self, land: &Land, from: Spot, to: Spot, rates: &Rates, travels: Travels, all: &Catalogue) -> Option<Route> {
        self.trip(land, from, to, rates, travels, all).map(|t| t.route)
    }
    /// The same, for whoever reckons with its links one by one.
    pub fn trip(&self, land: &Land, from: Spot, to: Spot, rates: &Rates, travels: Travels, all: &Catalogue) -> Option<Trip> {
        trip::trip(self, land, from, to, rates, travels, all)
    }
    /// About where one goes from one node to another over open ground, round whatever water lies between: for whoever draws it.
    pub fn over_open(&self, from: NodeId, to: NodeId) -> Line {
        let [a, b] = [from, to].map(|n| self.nodes[n].at);
        let spot = |n: NodeId| self.near().home.get(n.index()).copied().flatten().map(|h| h.0);
        let walk = spot(from).zip(spot(to)).and_then(|(a, b)| self.ground.walk(a, b)).unwrap_or_default();
        Line(std::iter::once(a).chain(walk.into_iter().map(|s| self.ground.spots[s as usize])).chain([b]).collect())
    }
    /// The nearest node that a cart can start from.
    pub fn nearest(&self, at: Spot) -> Option<NodeId> {
        let on_land = |n: NodeId| {
            let n = &self.nodes[n];
            let by_road = |l: &LinkId| self.stands(*l) && self.kinds.get(self.links[*l].kind).is_none_or(|k| k.medium == facts::Medium::Road);
            (n.gone.is_none() && (matches!(n.what, NodeWhat::Town(_)) || n.links.iter().any(by_road))).then(|| n.at.far(at))
        };
        self.near().nodes.nearest(at, f64::INFINITY, on_land).map(|n| n.0)
    }
    /// The water that a quay would open on to at this spot: the river that runs past, or the nearest lane of the lake or the sea.
    pub fn water_beside(&self, at: Spot) -> Option<LinkId> {
        let near = self.near().links.nearest(at, given::QUAY_NEAR_KM.value * 1000.0, |l| {
            let l = &self.links[l];
            let wild = l.closed.is_none() && self.kinds.get(l.kind).is_some_and(|k| matches!(k.medium, facts::Medium::River | facts::Medium::Sea) && k.natural());
            if wild { l.line.nearest(at).map(|n| n.2) } else { None }
        });
        near.map(|n| n.0)
    }
    /// The links standing on a day that come through a box.
    pub fn links_in(&self, around: &Bounds, day: Day) -> Vec<LinkId> {
        let mut out = self.near().links.meeting(around);
        out.retain(|l| {
            let l = &self.links[*l];
            l.opened <= day && l.closed.is_none_or(|c| c > day) && l.line.0.windows(2).any(|w| Bounds::of(w).meets(around))
        });
        out
    }
    /// How full a link is, 1 being as much as it can pass with the carriers that go there
    /// now ([`WayAct::Carriers`]); until anybody has told, with the oldest. A canal without
    /// water at its top is full soon.
    pub fn full(&self, link: LinkId, all: &Catalogue) -> f64 {
        let _ = all;
        self.links.get(link).filter(|l| l.closed.is_none()).map_or(0.0, |l| self.fullness(l, None))
    }
    /// The same with the carriers that these rates name.
    pub fn full_by(&self, link: LinkId, rates: &Rates) -> f64 {
        let Some(l) = self.links.get(link).filter(|l| l.closed.is_none()) else { return 0.0 };
        self.fullness(l, rates.by_kind.get(l.kind).map(|r| r.carrier))
    }
    /// How full it would be, by what passes on it now, if it were bettered to such a kind with so
    /// many lanes and this one of its carriers went on it.
    pub fn full_as(&self, link: LinkId, kind: WayKindId, lanes: u8, carrier: u8) -> f64 {
        self.links.get(link).filter(|l| l.closed.is_none()).map_or(0.0, |l| self.fullness_as(l, kind, lanes, Some(carrier)))
    }
    /// How many times as much a kilometre costs whoever uses a way that is so full.
    pub fn slowed(full: f64) -> f64 { given::slowed(full) }

    /// Nobody built it: a river, a lake or a sea lane.
    pub fn is_natural(&self, link: LinkId) -> bool { self.links.get(link).is_some_and(|l| self.is_wild(l.kind)) }
    /// The kind a link was on a day.
    pub fn kind_on(&self, link: LinkId, day: Day) -> Option<WayKindId> {
        let l = self.links.get(link)?;
        Some(l.was.iter().find(|w| w.0 > day).map_or(l.kind, |w| w.1))
    }
    /// Tonnes a day that the water at its top would let a canal pass, if this plan were
    /// dug. None where it has no lock and needs no water.
    pub fn water_for(&self, plan: &LinePlan) -> Option<f64> {
        if !plan.pieces.iter().any(|p| p.what == PieceWhat::Lock) { return None; }
        let strip = net::Strip { line: plan.line.0.clone(), level: plan.level_m.clone(), pieces: Vec::new() };
        let (at, high) = strip.highest()?;
        let k = self.kinds.get(plan.kind)?;
        let carrier = self.carriers.get(plan.kind).copied().unwrap_or(k.first) as usize;
        let load = k.carries.get(carrier).copied().unwrap_or(0.0) as f64;
        Some(self.ground.water_for(at, high) * 86_400.0 / (2.0 * given::LOCK_M3.value) * load)
    }

    /// Looks for a line. Takes the ground as it is, buys nothing, asks nobody: gives
    /// the line that is cheapest by `prices`, with every cutting, bridge and tunnel on
    /// it. `None` where no line is possible for this kind, or none for what may be spent.
    ///
    /// With `reuse` the plan leaves out whatever is as good already at either end, and stops
    /// where it meets it; `None` then also means that nothing is left to build. It takes some
    /// milliseconds, a long railway some tens of them, so whoever has many ends in mind asks
    /// [`Ways::route`] first which are worth it.
    pub fn find_line(&self, land: &Land, all: &Catalogue, ask: &LineAsk, prices: &dyn LinePrices) -> Option<LinePlan> {
        line::find(self, land, all, ask, prices)
    }

    /// The only door through which the ways change.
    pub fn act(&mut self, act: WayAct, day: Day) -> Result<WayDone, WayRefused> { act::act(self, act, day) }

    /// How many ferries, each with its boat, its crew and its landings, it takes to serve so much
    /// water. Whoever prices a [`PieceWhat::Ferry`] asks it.
    pub fn ferries(metres: f64) -> f64 { 1.0 + metres.max(0.0) / given::FERRY_SERVES_M.value }

    // What is worked out from the rest, when it is first asked for. None of these may share
    // its work among threads: others may be waiting for it on the very threads it wants.
    pub(crate) fn pack(&self) -> &pack::Pack { self.pack.get_or_init(|| Arc::new(pack::Pack::of(self))) }
    pub(crate) fn relief(&self, land: &Land) -> &relief::Relief { self.relief.get_or_init(|| Arc::new(relief::Relief::of(land))) }
}

#[derive(Clone, Debug)]
pub struct LineAsk {
    pub kind: WayKindId,
    /// Somebody only wonders whether it would pay: he goes the same way without asking after every yard and garden wall. Whoever means to lay it goes once more.
    pub rough: bool,
    pub from: Spot,
    /// Spots between the two ends that it has to go by, in their order. It rounds the corner
    /// there as it would any other, so it may pass a little beside them.
    pub via: Vec<Spot>,
    pub to: Spot,
    /// Worth of one tonne carried a kilometre and lifted a metre over the whole life of
    /// the way, so that a busy line is laid straighter than a quiet one.
    ///
    /// Read as: pounds, for all that will ever pass, that one kilometre more costs, and one
    /// metre more to climb. So tonnes a year, times what a tonne pays, times the years as
    /// they are worth today. The same again for travellers and their time.
    pub use_km: f64,
    pub use_m_up: f64,
    /// May follow and better what is already there. The ground of a made road is had with it.
    /// That of a track which wheels have worn is not: whose fields it runs over stands in the
    /// plan's `work.clears`, as for a new line.
    pub reuse: bool,
    /// Links that it may not follow, though they lie there: whoever wants a road round a town does not
    /// want the one that goes through it.
    pub shuns: Vec<LinkId>,
    /// The most it may cost to build, in pounds, by `prices`: what [`LinePlan::guess`] will
    /// say. The search stops when no line can be had for that. `f64::INFINITY` for whoever
    /// only wants to know.
    pub most: f64,
    /// Which builds are known, for bridges and tunnels.
    pub known: Vec<BuildId>,
}

/// What the line finder has to know about cost, told by `cost`. All in pounds. What cannot
/// be had costs `f64::INFINITY`, and then no line goes that way.
pub trait LinePrices {
    /// To dig, carry off and lay a cubic metre of this rock.
    fn dig(&self, rock: RockId) -> f64;
    fn fill(&self) -> f64;
    /// A metre of this way on level ground.
    fn metre(&self, kind: WayKindId) -> f64;
    /// A metre of a crossing, so high or so deep: a tunnel under so much of a hill is another
    /// thing than one with a shaft every furlong. Two are not counted by the metre: a lock,
    /// which raises a boat by `high_m`, and a ferry with its two landings ([`Ways::ferries`]). Of a slope
    /// with a rope `high_m` says how long it is, and what is told is the whole of it.
    fn crossing(&self, build: BuildId, high_m: f64) -> f64;
    /// To buy and clear a square metre at a spot. None where it cannot be had: then the line
    /// goes round, as it does round yards and houses that nobody will sell. Ways that lie
    /// there already are no hindrance, since one can cross them.
    fn ground(&self, at: Spot) -> Option<f64>;
}

/// A line that somebody could build, with amounts and what it was reckoned to cost.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LinePlan {
    pub kind: WayKindId,
    pub line: Line,
    pub level_m: Vec<f32>,
    pub pieces: Vec<Piece>,
    pub length_m: f64,
    pub climb_m: [f32; 2],
    pub work: land::GroundWork,
    /// Links it takes over or runs along.
    pub on: Vec<LinkId>,
    /// These are all of it: it lies where they lie, and only its surface or its lanes are new.
    /// No line finder says so; it is for whoever betters a way.
    pub in_place: bool,
    /// Where it had to go by. Whoever has to look for another line asks with these again.
    pub via: Vec<Spot>,
    pub guess: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum WayAct {
    Node { at: Spot, what: NodeWhat },
    Open { plan: Box<LinePlan>, ends: [NodeId; 2], owner: Party, lanes: u8 },
    /// Puts a node into the middle of a link, which becomes two.
    Branch { link: LinkId, at: Spot },
    Better { link: LinkId, kind: WayKindId },
    Widen { link: LinkId, lanes: u8 },
    Toll { link: LinkId, toll: [Price; 2] },
    Hand { link: LinkId, to: Party },
    /// Everything somebody owned passes to somebody else.
    PassOn { from: Party, to: Party },
    /// What passed today, to be smoothed into `tonnes` and `people`; and into `near` if it only
    /// went to its own market or came from there.
    Pass { link: LinkId, forth: bool, tonnes: f32, people: f32, near: bool },
    Mend { link: LinkId, by: f32 },
    /// A flood, or whatever else breaks a part of it on one day.
    Hurt { link: LinkId, by: f32 },
    /// What boats find on the water today, where that has changed: which part of a full load they can
    /// take, in 255ths, and nought where ice stops them.
    Water { on: Vec<(LinkId, u8)> },
    /// A day's wear on everything; what nobody uses or mends grows over.
    Weather { days: i32 },
    Close { link: LinkId },
    /// Nobody keeps it any more. Its rails go or its gates rot, and what is left is what feet and wheels
    /// make of its bed: a path along a dead line or a dead canal, an earth road where a better one lay.
    Leave { link: LinkId },
    /// Which of its carriers goes on each kind of way now, by the number that
    /// [`Rate::carrier`] gives. Decides how much a lane passes. Whoever posts the rates tells
    /// it when one of them changes.
    Carriers { on: Vec<(WayKindId, u8)> },
    /// Between which of its metres a road runs among houses.
    Among { link: LinkId, parts: Vec<[f32; 2]> },
    /// A reservoir or a new ditch brings so much more water to the top of a canal.
    Feed { link: LinkId, m3_s: f32 },
    /// A quay is closed or has fallen. Boats land on the bare bank there from now on.
    LoseQuay { site: SiteId },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum WayDone {
    Done,
    /// The node asked for. Also what a [`WayAct::Branch`] close to the end of a link gives:
    /// the node that is there already.
    Node(NodeId),
    /// The first link of a new way. Where the plan met others there are more, with the
    /// numbers after it.
    Link(LinkId),
    /// A link cut in two: itself, which is the first part now, and the new second part. The
    /// node between them is the first end of the second.
    Two(LinkId, LinkId),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum WayRefused { NoSuch, Closed, Same }
