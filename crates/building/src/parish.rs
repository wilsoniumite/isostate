//! What a parish and a town see to: lanes to the neighbours, quays where loads come off the
//! water, and the yearly round of the menders to halls and pipes.

use crate::links::{dearest_road, parish, town_near};
use crate::menders::Minded;
use crate::names::Named;
use crate::project::{Also, tag};
use crate::traffic;
use crate::{Building, SELF, begin, given, prices, roads};
use base::geo::Bounds;
use base::*;
use board::{Happening, Look, Plan, ProjectWhat, Thing, Tray, What};
use facts::Medium;
use land::{GroundAct, SiteUse, Use};
use ways::LineAsk;

impl Building {
    /// A town's yearly look at its own roads and its waterside.
    pub(crate) fn parish_round(&mut self, look: &Look, tray: &mut Tray, town: TownId) {
        if !self.lay_a_lane(look, tray, town) { self.build_a_quay(look, tray, town); }
    }

    /// The neighbour to whom a lane would save most. The parish reckons all of the saving,
    /// since it is its own carts that go there.
    fn lay_a_lane(&mut self, look: &Look, tray: &mut Tray, town: TownId) -> bool {
        let Some(here) = look.board.towns.get(town) else { return false };
        let Some(kind) = roads::cart_kind(look) else { return false };
        let Some(rate) = roads::rate(look, town, kind) else { return false };
        // The purse first. Nobody walks a line that the parish could not pay for.
        let bears = dearest_road(look, town);
        if bears <= 0.0 { return false; }
        let payer = parish(look, town).map_or(Party::Nobody, |p| p.0);
        let years = maths::annuity(cost::patience_of(look, payer), look.given(&given::RECKONS));
        let mut near: Vec<(f64, TownId, Spot)> = look.board.towns_alive().filter(|t| t.0 != town).map(|(t, l)| (l.middle.far(here.middle), t, l.middle)).filter(|n| n.0 < 90_000.0).collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        near.truncate(8);
        let mut best: Option<(f64, TownId, Spot, traffic::Case)> = None;
        for (i, (far, other, at)) in near.iter().enumerate() {
            // Not past a nearer town: its road will do for that.
            if near[..i].iter().any(|(d, _, spot)| *d < *far && spot.far(*at) < *far * 0.8) { continue; }
            let Some(case) = traffic::case(look, &self.traffic, town, *other) else { continue };
            let km = far / 1000.0 * look.given(&given::WINDS);
            let new = roads::over(&rate, km, km * 5.0, case.hour);
            let saves = case.tonnes * (case.now[0] - new[0]).max(0.0) + case.people * (case.now[1] - new[1]).max(0.0);
            if saves.is_finite() && saves > 0.0 && best.is_none_or(|b| saves > b.0) { best = Some((saves, *other, *at, case)); }
        }
        let Some((saves, other, at, case)) = best else { return false };
        let most = bears.min(saves * years);
        let ask = LineAsk {
            shuns: Vec::new(),
            kind,
            from: here.middle,
            via: Vec::new(),
            to: at,
            use_km: (case.tonnes * rate.tonne_km + case.people * rate.person(case.hour)) * years,
            use_m_up: case.tonnes * rate.tonne_m_up * years,
            reuse: true,
            most,
            known: roads::known_builds(look, town),
        };
        let seen = cost::Prices::new(*look, town);
        // With the pencil first: a line is not walked when neither the saving nor the purse
        // could pay for its bare surface.
        if most < here.middle.far(at) * ways::LinePrices::metre(&seen, kind) { return false; }
        let already = self.live.iter().any(|p| matches!(&p.plan.what, ProjectWhat::Way { ends, line, .. } if line.kind == kind && ends.contains(&here.middle) && ends.contains(&at)));
        if already { return false; }
        let Some(line) = look.ways.find_line(look.land, look.facts, &ask, &seen) else { return false };
        // It lies there already, all but a corner.
        if !line.on.is_empty() && line.guess < 1.0 { return false; }
        if most < line.guess || self.is_shut(look, &line) { return false; }
        let why = Said::new("building.line.lane").with(Arg::Town(town)).with(Arg::Town(other)).with(Arg::Coin(Coin::from_f64(saves)));
        self.pay_for_road(look, tray, town, line, 1, [here.middle, at], saves, None, Party::Nobody, [Price(0); 2], why)
    }

    /// Loads that come over an open beach cost many hands. What a quay, a dock or a port
    /// would save of them, against its bill.
    fn build_a_quay(&mut self, look: &Look, tray: &mut Tray, town: TownId) -> bool {
        let Ok(q) = self.quay_for(look, town) else { return false };
        let Some((who, purse)) = parish(look, town) else { return false };
        let own = Coin::from_f64(q.cost).min(look.books.coin(purse).share(look.given(&given::QUAY_PUTS)));
        if own.to_f64() < q.cost * look.given(&given::QUAY_LEAST) { return false; }
        let plan = Plan { for_whom: who, purse, cost: Coin::from_f64(q.cost), own, ..q.plan };
        self.begin(look, plan, begin::Extra { also: q.also, ..begin::Extra::default() }, tray).is_some()
    }

    /// What somebody makes of the waterside of a town, for whoever asks why there is no quay: what it would save in a year, what it
    /// would cost, what the council could put into it, and what speaks against it.
    pub(crate) fn thinks_of_a_quay(&self, look: &Look, town: TownId) -> QuayThought {
        let bears = parish(look, town).map_or(0.0, |(_, p)| look.books.coin(p).share(look.given(&given::QUAY_PUTS)).to_f64() / look.given(&given::QUAY_LEAST).max(0.01));
        let thought = |tonnes, gains, cost, end| QuayThought { town, tonnes, gains, cost, bears, end };
        match self.quay_for(look, town) {
            Ok(q) => thought(q.tonnes, q.plan.a_year.to_f64(), q.cost, if bears < q.cost { NoQuay::NoPurse } else { NoQuay::Wanted }),
            Err((end, [tonnes, gains, cost])) => thought(tonnes, gains, cost, end),
        }
    }

    /// The quay, the dock or the port that would leave a town most, drawn up as it would be built, with its bill. Else what speaks
    /// against it, with the tonnes that come by water, what the best would save in a year and its bill as far as it was reckoned.
    pub(crate) fn quay_for(&self, look: &Look, town: TownId) -> Result<Quay, (NoQuay, [f64; 3])> {
        let Some(here) = look.board.towns.get(town) else { return Err((NoQuay::NoWater, [0.0; 3])) };
        if self.live.iter().any(|p| p.town == town && p.stakes.iter().any(|s| s.what == SiteUse::Harbour)) { return Err((NoQuay::UnderWay, [0.0; 3])); }
        // Where the player has closed a quay the boats land on the bank.
        if self.shut_quays.contains(&town) { return Err((NoQuay::Closed, [0.0; 3])); }
        // Everything that passes on the water within reach of the town.
        let within = begin::radius_m(look, town) + 2500.0;
        let around = Bounds::of(&[here.middle]).grown(within);
        let mut water: Option<(f64, LinkId, WayKindId)> = None;
        for id in look.ways.links_in(&around, look.day) {
            let l = &look.ways.links[id];
            let Some(kind) = look.facts.way_kinds.get(l.kind) else { continue };
            if !matches!(kind.medium, Medium::River | Medium::Sea) || l.closed.is_some() { continue; }
            let tonnes = l.a_day()[0] * 365.0;
            if water.is_none_or(|w| tonnes > w.0) { water = Some((tonnes, id, l.kind)); }
        }
        let Some((tonnes, link, kind)) = water else { return Err((NoQuay::NoWater, [0.0; 3])) };
        // Loads on and off here, not what sails past: no more than what the town sends and gets.
        let own: f64 = self.traffic.pairs.iter().filter(|p| p.a == town || p.b == town).map(|p| p.tonnes as f64).sum();
        let tonnes = tonnes.min(own);
        if tonnes <= 0.0 { return Err((NoQuay::NoLoads, [0.0; 3])); }
        let Some(rate) = roads::rate(look, town, kind) else { return Err((NoQuay::NoLoads, [tonnes, 0.0, 0.0])) };

        let named = Named::of(look.facts);
        let choices = [
            (named.quay, look.given(&given::QUAY_T), look.given(&given::QUAY_SAVES)),
            (named.dock, look.given(&given::DOCK_T), look.given(&given::DOCK_SAVES)),
            (named.container_port, look.given(&given::PORT_T), look.given(&given::PORT_SAVES)),
        ];
        // What is there already, and how much of the loading it saves.
        let mut there = 0.0;
        for (id, s) in look.land.sites.iter() {
            if s.gone.is_some() || s.what != SiteUse::Harbour || s.town != Some(town) { continue; }
            let of = self.of_site.get(&id).and_then(|p| self.past.get(p)).and_then(|a| begin::main_part(look, &a.what));
            for (build, takes, saves) in &choices {
                if let Some((b, size)) = of { if Some(b) == *build { there += (takes * size / tonnes.max(1.0)).min(1.0) * saves; } }
            }
        }
        let who = parish(look, town).map_or(Party::Council(town), |p| p.0);
        let years = maths::annuity(cost::patience_of(look, who), look.given(&given::RECKONS));
        let mut best: Option<(f64, BuildId, f64, f64)> = None;
        // The nearest to being worth it, for whoever asks.
        let mut nearly = (f64::NEG_INFINITY, [tonnes, 0.0, 0.0]);
        for (build, takes, saves) in choices {
            let Some(id) = build else { continue };
            let Some(b) = look.facts.builds.get(id).filter(|b| prices::knows(look, town, &b.knows)) else { continue };
            // Room for half as much again as comes now, but no less than the least one makes.
            let size = (tonnes * 1.5 / takes).max(b.sizes[0]);
            // The rate is that of a quay; over an open bank it takes as much more as a quay saves.
            let open_bank = rate.tonne_load / (1.0 - look.given(&given::QUAY_SAVES)).max(0.1);
            let gains = tonnes * open_bank * (saves - there).max(0.0);
            if gains <= 0.0 { continue; }
            let Some(bill) = cost::build(look, town, id, size) else { continue };
            let net = (gains - bill.upkeep) * years - bill.coin;
            if net > nearly.0 { nearly = (net, [tonnes, gains - bill.upkeep, bill.coin]); }
            if net > 0.0 && best.is_none_or(|x| net > x.0) { best = Some((net, id, size, gains)); }
        }
        let nearly = nearly.1;
        let Some((_, build, size, gains)) = best else { return Err((if there > 0.0 { NoQuay::ThereAlready } else { NoQuay::NotWorthIt }, nearly)) };
        let b = &look.facts.builds[build];
        let near = look.ways.links[link].line.nearest(here.middle).map_or(here.middle, |n| n.0);
        let found = begin::plots(look, town, b, size, near, within, true, None, Party::Council(town), look.luck(here.key, "where the quay goes"));
        let Some(plot) = found.into_iter().min_by(|x, y| x.0.total_cmp(&y.0).then(x.1.gate.cmp(&y.1.gate))).map(|p| p.1) else { return Err((NoQuay::NoGround, nearly)) };

        // A port under a cliff: every load goes up the wall, by a crane if one is known.
        let mut also = Vec::new();
        let wall = look.land.height(here.middle) as f64 - look.land.height(plot.gate) as f64;
        if wall > look.given(&given::CLIFF_M) && plot.gate.far(here.middle) < 2500.0 {
            if let Some((id, c)) = named.cliff_crane.and_then(|c| Some((c, look.facts.builds.get(c)?))).filter(|(_, c)| prices::knows(look, town, &c.knows)) {
                // Forty lifts an hour of two tonnes: some 200,000 t a year for one crane.
                let size = (tonnes / 200_000.0).max(c.sizes[0]);
                let place = begin::plots(look, town, c, size, plot.gate, 400.0, false, None, who, look.luck(here.key, "where the crane goes"));
                if let Some((_, p)) = place.into_iter().next() { also.push(Also { build: id, size, plot: p, what: SiteUse::Harbour, end: None, town, lake: None, main_m: 0.0 }); }
            }
        }
        let why = Said::new("building.quay.saves").with(Arg::Number(tonnes, Unit::Tonnes)).with(Arg::Coin(Coin::from_f64(gains)));
        let mut plan = Plan { for_whom: who, purse: PurseId(0), town, what: ProjectWhat::Public { build, size: size as f32 }, plot: Some(plot), cost: Coin::NONE, a_year: Coin::from_f64(gains), own: Coin::NONE, why };
        let Some((cost, upkeep, _)) = begin::whole_cost(look, &plan, &also) else { return Err((NoQuay::NotToBeHad, nearly)) };
        if (gains - upkeep) * years < cost { return Err((NoQuay::NotWorthIt, [tonnes, gains - upkeep, cost])); }
        plan.a_year = Coin::from_f64(gains - upkeep);
        Ok(Quay { plan, also, cost, tonnes })
    }

    // ------------------------------------------------------------ halls and pipes

    /// The menders come round once a year to schools, halls, stations, quays and dams, and ask
    /// each owner for a year's repairs. The landlords send them to their houses (`towns`), and
    /// plants are mended by their works.
    pub(crate) fn mind_sites(&mut self, look: &Look, tray: &mut Tray) {
        for i in prices::visited(look, "a look at a hall", look.land.sites.len()) {
            let id = SiteId::new(i);
            let s = &look.land.sites[id];
            if s.gone.is_some() || !matches!(s.what, SiteUse::Public(_) | SiteUse::Station | SiteUse::Harbour | SiteUse::Reservoir | SiteUse::Park) { continue; }
            // Still being built, or a ruin that nobody keeps.
            if matches!(s.holder, Party::Project(p) if self.live.iter().any(|x| x.id == p)) || self.ruins.iter().any(|r| r.site == Some(id)) { continue; }
            let built = self.of_site.get(&id).and_then(|p| self.past.get(p));
            let main = built.and_then(|a| begin::main_part(look, &a.what)).filter(|(b, _)| begin::site_use(look, *b, &[]) == s.what);
            let also = self.also_built.get(&id).copied();
            let Some((build, size)) = also.or(main).or_else(|| by_its_ground(look, s)) else { continue };
            let Some(town) = s.town.filter(|t| prices::stands(look, *t)).or_else(|| town_near(look, s.gate)) else { continue };
            // Whoever teaches or nurses there is hired by the council; who minds the points
            // and the sluices comes with the thing.
            let minded = !matches!(s.what, SiteUse::Public(_) | SiteUse::Park);
            let years = { let b = self.behind.entry(Minded::Site(id)).or_insert(0.0); *b += 1.0; *b };
            let Some(one) = self.wear_of_one(look, town, build, minded, s.holder) else { continue };
            let at = self.menders_of(look, town, tray);
            self.menders[at].offer(look, tray, s.holder, Minded::Site(id), &one, size * years as f64, years, 0.0, Vec::new());
            if years as f64 > cost::stands_unmended(look, build, None) {
                tray.ground(SELF, tag::OTHER, GroundAct::Leave { site: id, to: (Use::Idle, s.holder) });
                self.behind.remove(&Minded::Site(id));
                self.stops.retain(|x| x.site != Some(id));
                tray.tell(Happening {
                    day: look.day,
                    what: What::ProjectStopped,
                    of: vec![Thing::Site(id), Thing::Town(town)],
                    at: Some(s.gate),
                    said: Said::new("building.told.hall_fell").with(Arg::Build(build)).with(Arg::Town(town)),
                    because: Some(Said::new("building.fell.nobody_mended")),
                    weight: 1.0,
                });
            }
        }
    }

    /// The menders have finished something.
    pub(crate) fn mended(&mut self, done: Vec<(Minded, f32)>) {
        for (what, years) in done {
            if let Some(b) = self.behind.get_mut(&what) { *b = (*b - years).max(0.0); }
        }
    }
}

/// A quay as it was drawn up: whoever begins it puts his purse to the plan.
pub(crate) struct Quay { pub plan: Plan, pub also: Vec<Also>, pub cost: f64, pub tonnes: f64 }

/// What came of thinking about a quay. Tonnes a year that come by water, and pounds.
#[derive(Clone, Copy, Debug)]
pub struct QuayThought { pub town: TownId, pub tonnes: f64, pub gains: f64, pub cost: f64, pub bears: f64, pub end: NoQuay }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoQuay {
    /// No boat comes near.
    NoWater,
    /// Nothing is landed there.
    NoLoads,
    UnderWay,
    /// The player has closed it.
    Closed,
    /// One is there, and a larger one would save less than it costs.
    ThereAlready,
    NotWorthIt,
    /// There is no place at the water for it.
    NoGround,
    /// Something it is made of is not to be had, or somebody will not sell.
    NotToBeHad,
    /// It would pay, and the council has too little coin.
    NoPurse,
    /// It would pay, and nothing speaks against it: the council comes to it on its day of the year.
    Wanted,
}

/// What stands on a site that nobody here built: the halls of the old country.
fn by_its_ground(look: &Look, s: &land::Site) -> Option<(BuildId, f64)> {
    let named = Named::of(look.facts);
    let build = match s.what {
        SiteUse::Public(b) => b,
        SiteUse::Station => named.station?,
        SiteUse::Harbour => named.quay?,
        SiteUse::Reservoir => named.reservoir?,
        _ => return None,
    };
    let b = look.facts.builds.get(build)?;
    let one = b.floor_m2 + b.yard_m2;
    (one > 0.0).then(|| (build, s.edge.area_m2() / one))
}
