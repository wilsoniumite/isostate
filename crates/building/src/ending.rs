//! The last days of a project. A lake is let in, a way is tied to the net and opened, and
//! everything passes to whoever it was built for. Houses are entered in their street by
//! `towns`, which hears that they are finished. One step a day, because each needs the
//! answer to the one before.

use crate::ground::chunks;
use crate::project::{Over, Phase, Project, tag};
use crate::{links, roads, stretch, water};
use base::geo::cross;
use base::*;
use board::{Look, ProjectWhat, Tray};
use books::BookAct;
use facts::Medium;
use land::{Clears, GroundAct, GroundDone, Refused, SiteUse, Use};
use ways::{LinePlan, NodeWhat, PieceWhat, WayAct, WayDone, WayRefused};

/// Does a line run over some ground, if only across a corner of it?
fn comes_through(line: &Line, ground: &Ring) -> bool {
    let r = &ground.0;
    line.0.iter().any(|s| ground.holds(*s)) || line.0.windows(2).any(|w| (0..r.len()).any(|i| cross(w[0], w[1], r[i], r[(i + 1) % r.len()])))
}

impl Project {
    pub fn end_step(&mut self, look: &Look, tray: &mut Tray, step: u8) {
        if step == 0 {
            self.let_go(tray);
            if self.lets_water_in(look, tray) { return; }
        }
        if matches!(self.plan.what, ProjectWhat::Way { .. }) {
            self.end_of_way(look, tray, step);
        } else if step >= 1 {
            self.over = Some(Over::Built);
        } else {
            self.phase = Phase::Ending(1);
        }
    }

    /// What has to be entered in the ground before anybody can use it: the water behind a dam. The land will not have it where anything stands. Until 1 January 2027 nobody listened to that, and
    /// where a village had fenced its pit in the valley meanwhile the dam stood dry for ever. So it is tried again on the next days, and if something is in the way that cannot go the
    /// work ends without its lake and says so. False when there is nothing to be let in any more.
    fn lets_water_in(&mut self, look: &Look, tray: &mut Tray) -> bool {
        const TRIES: u8 = 3;
        if self.floods.is_empty() || self.ground.tries >= TRIES { return false; }
        self.ground.tries += 1;
        for (stake, edge, level_m) in self.floods.clone() {
            let Some(dam) = self.stakes.get(stake as usize).and_then(|s| s.site) else { continue };
            // Nobody is sent away, and no road taken up, for water that cannot come.
            if self.is_barred(look, &edge, dam) { continue; }
            self.take_up_roads(look, tray, &edge);
            self.clear_valley(look, tray, &edge, dam);
            tray.ground(self.party(), tag::LAKE + stake, GroundAct::Flood { dam, edge, level_m });
        }
        true
    }

    /// The land has let the water in, or has not.
    pub fn water_answer(&mut self, stake: u32, answer: &Result<GroundDone, Refused>) { if answer.is_ok() { self.floods.retain(|f| f.0 != stake); } }

    /// The roads through a valley go before the water comes, and those of which a corner lies in it. Their owners have been paid for
    /// a new course; where it runs is for carts to find.
    fn take_up_roads(&mut self, look: &Look, tray: &mut Tray, lake: &Ring) {
        let me = self.party();
        let stands: Vec<SiteId> = look.land.clears(lake).into_iter().filter_map(|c| if let Clears::Site(s) = c { Some(s) } else { None }).collect();
        for id in look.ways.links_in(&lake.bounds(), look.day) {
            let l = &look.ways.links[id];
            let lies_there = || comes_through(&l.line, lake) || links::ground_of(look, id).iter().any(|s| stands.contains(s));
            if look.ways.is_natural(id) || self.cut.iter().any(|c| c.0 == id) || !lies_there() { continue; }
            tray.way(me, tag::OTHER, WayAct::Close { link: id });
            for site in links::ground_of(look, id) { tray.ground(me, tag::OTHER, GroundAct::Leave { site, to: (Use::Idle, l.owner) }); }
            self.cut.push((id, l.ends));
        }
    }

    // ------------------------------------------------------------ a way

    fn end_of_way(&mut self, look: &Look, tray: &mut Tray, step: u8) {
        let ProjectWhat::Way { line, lanes, ends } = &self.plan.what else { return };
        let owner = self.plan.for_whom;
        match step {
            0 => {
                if line.in_place {
                    // The same line with another surface, another track, or another owner. What has
                    // meanwhile become as good, or somebody else's who takes a toll there, is left.
                    let betters = |k: WayKindId| k == line.kind || look.facts.way_kinds.get(line.kind).is_some_and(|n| n.betters.contains(&k));
                    let theirs = |p: Party| p != owner && links::is_private(p);
                    let mut lie = stretch::lies_under(look, line);
                    lie.retain(|l| { let l = &look.ways.links[*l]; betters(l.kind) && !theirs(l.owner) });
                    let Some(first) = lie.first().copied() else {
                        self.over = Some(Over::GivenUp(Said::new("building.why.road_gone")));
                        return;
                    };
                    let to_be_staked = roads::becomes_a_road(look, line);
                    if to_be_staked {
                        let mut were: Vec<Party> = lie.iter().map(|l| look.ways.links[*l].owner).collect();
                        were.sort_unstable();
                        were.dedup();
                        for was in were { self.lay_open_track(look, tray, line, was); }
                    }
                    for link in &lie {
                        let (link, lies) = (*link, &look.ways.links[*link]);
                        if lies.kind != line.kind { tray.way(self.party(), tag::OTHER, WayAct::Better { link, kind: line.kind }); }
                        if *lanes > lies.lanes { tray.way(self.party(), tag::OTHER, WayAct::Widen { link, lanes: *lanes }); }
                        if lies.owner != owner { links::hand_link(look, tray, self.party(), link, owner); }
                        if self.toll != lies.toll { tray.way(self.party(), tag::OTHER, WayAct::Toll { link, toll: self.toll }); }
                    }
                    self.link = Some(first);
                    self.links = lie;
                    self.phase = Phase::Ending(if to_be_staked { 4 } else { 5 });
                    return;
                }
                let ends = *ends;
                let kind = line.kind;
                for (i, spot) in ends.into_iter().enumerate() {
                    match self.node_at(look, i as u8, spot) {
                        Some(node) => self.nodes[i] = Some(node),
                        None => {
                            let (at, what) = self.end_place(look, i as u8, spot, kind);
                            tray.way(self.party(), tag::NODE + i as u32, WayAct::Node { at, what });
                        }
                    }
                }
                self.asked = look.day;
                self.phase = Phase::Ending(1);
            }
            1 => {
                if let [Some(a), Some(b)] = self.nodes {
                    if a == b {
                        // Both ends came out at one spot: there is nothing to open.
                        self.over = Some(Over::GivenUp(Said::new("building.why.no_line")));
                        return;
                    }
                    tray.way(self.party(), tag::LINK, WayAct::Open { plan: line.clone(), ends: [a, b], owner, lanes: (*lanes).max(1) });
                    self.asked = look.day;
                    self.phase = Phase::Ending(2);
                } else if look.day - self.asked > 5 {
                    self.phase = Phase::Ending(0);
                }
            }
            2 => {
                if self.link.is_some() {
                    self.phase = Phase::Ending(3);
                    self.end_of_way(look, tray, 3);
                } else if look.day - self.asked > 5 {
                    self.phase = Phase::Ending(1);
                }
            }
            3 => {
                let Some(first) = self.link.filter(|l| look.ways.links.get(*l).is_some()) else { return };
                // Where the line met others it was laid as several links, numbered in a row.
                let opened = look.ways.links[first].opened;
                let all: Vec<LinkId> = look
                    .ways
                    .links
                    .ids()
                    .skip(first.index())
                    .take_while(|l| {
                        let l = &look.ways.links[*l];
                        l.kind == line.kind && l.owner == owner && l.opened == opened
                    })
                    .collect();
                let water: f32 = self.also.iter().enumerate().filter(|(i, a)| a.lake.is_some() && !self.is_dry(self.first_beside() + i)).map(|(_, a)| water::gives_m3_s(look, a.size)).sum();
                for link in &all {
                    if self.toll.iter().any(|t| t.0 > 0) { tray.way(self.party(), tag::OTHER, WayAct::Toll { link: *link, toll: self.toll }); }
                    if water > 0.0 && look.ways.links[*link].top_water.is_some() { tray.way(self.party(), tag::OTHER, WayAct::Feed { link: *link, m3_s: water }); }
                }
                if self.instead_of.is_some() {
                    // The stretch through the water, between the same two banks.
                    for n in self.nodes.iter().flatten().take(1) {
                        for old in &look.ways.nodes[*n].links {
                            let l = &look.ways.links[*old];
                            let same = l.closed.is_none() && !all.contains(old) && self.nodes.iter().flatten().all(|n| l.ends.contains(n));
                            if !same || !l.pieces.iter().any(|p| matches!(p.what, PieceWhat::Ford | PieceWhat::Ferry)) { continue; }
                            tray.way(self.party(), tag::OTHER, WayAct::Close { link: *old });
                            for site in links::ground_of(look, *old) { tray.ground(self.party(), tag::OTHER, GroundAct::Leave { site, to: (Use::Idle, l.owner) }); }
                        }
                    }
                }
                self.links = all;
                for s in self.stakes.iter_mut().filter(|s| s.for_now) {
                    if let Some(site) = s.site.take() { tray.ground(Party::Project(self.id), tag::OTHER, GroundAct::Leave { site, to: (Use::Idle, owner) }); }
                }
                self.clear_by_hand(look, tray, line);
                self.phase = Phase::Ending(4);
            }
            4 => {
                // The ground is entered with its outline, now as this way's own. A stretch of
                // an old track where somebody has built a yard since is left out.
                if let Some(kind) = look.facts.way_kinds.get(line.kind).filter(|k| roads::holds_ground(k)) {
                    let yards: Vec<Ring> = self.also.iter().map(|a| a.plot.edge.clone()).collect();
                    for piece in chunks(look, line, kind.wide_m, &yards, true) {
                        let (Some(gate), Some((middle, _))) = (piece.0.first().copied(), piece.at(piece.length_m() / 2.0)) else { continue };
                        let far = |l: LinkId| look.ways.links[l].line.nearest(middle).map_or(f64::INFINITY, |n| n.2);
                        let Some(link) = self.links.iter().copied().min_by(|a, b| far(*a).total_cmp(&far(*b)).then(a.cmp(b))) else { continue };
                        let act = GroundAct::Take { holder: owner, what: SiteUse::Way(link), edge: piece.strip(kind.wide_m), gate, level_m: 0.0, town: None };
                        tray.ground(self.party(), tag::OTHER, act);
                    }
                }
                self.phase = Phase::Ending(5);
            }
            _ => {
                // Where somebody else's way was opened first the stakes are still in.
                for s in self.stakes.iter_mut().filter(|s| s.for_now) {
                    if let Some(site) = s.site.take() { tray.ground(Party::Project(self.id), tag::OTHER, GroundAct::Leave { site, to: (Use::Idle, owner) }); }
                }
                self.over = Some(Over::Built);
            }
        }
    }

    /// For a line that the player lays nothing is staked. What stood in its way was cleared when he drew it, and in the days since somebody may have begun a yard there: that goes
    /// like those before it, or the line would never have that ground.
    fn clear_by_hand(&self, look: &Look, tray: &mut Tray, line: &LinePlan) {
        let Some(kind) = look.facts.way_kinds.get(line.kind).filter(|k| roads::holds_ground(k) && self.plan.why.word == Word::new("building.why.by_hand")) else { return };
        for piece in chunks(look, line, kind.wide_m, &[], false) {
            for site in look.land.clears(&piece.strip(kind.wide_m)).into_iter().filter_map(|c| if let Clears::Site(site) = c { Some(site) } else { None }) {
                let s = &look.land.sites[site];
                if matches!(s.what, SiteUse::Way(_) | SiteUse::Station | SiteUse::Harbour | SiteUse::Reservoir) || s.holder == self.plan.for_whom || s.holder == self.party() { continue; }
                tray.ground(self.party(), tag::OTHER, GroundAct::Leave { site, to: (Use::Idle, s.holder) });
            }
        }
    }

    /// A track that is made a road was counted by the measure, if at all. That is given up,
    /// so that its outline finds the ground free.
    fn lay_open_track(&self, look: &Look, tray: &mut Tray, line: &LinePlan, was: Party) {
        let Some(kind) = look.facts.way_kinds.get(line.kind) else { return };
        for piece in chunks(look, line, kind.wide_m, &[], true) {
            let strip = piece.strip(kind.wide_m);
            let m2 = strip.area_m2() as i64;
            for tract in look.land.tracts_in(&strip) {
                tray.ground(self.party(), tag::OTHER, GroundAct::Turn { tract, from: (Use::Way, was), to: (Use::Idle, self.plan.for_whom), m2 });
            }
        }
    }

    pub fn way_answer(&mut self, answer: &Result<WayDone, WayRefused>, which: u32) {
        match (which, answer) {
            (tag::LINK, Ok(WayDone::Link(l))) => self.link = Some(*l),
            // Somebody has laid as good a way there meanwhile. The work is done all the same.
            (tag::LINK, Err(WayRefused::Same)) => self.phase = Phase::Ending(5),
            (n, Ok(WayDone::Node(node))) if n == tag::NODE || n == tag::NODE + 1 => self.nodes[(n - tag::NODE) as usize] = Some(*node),
            _ => {}
        }
    }

    /// The node that an end of the line can use, if one is there already.
    fn node_at(&self, look: &Look, end: u8, spot: Spot) -> Option<NodeId> {
        // A station of its own has its own node, that nobody has made yet.
        if self.also.iter().any(|a| a.end == Some(end)) { return None; }
        // The two banks of a brook are not one place.
        let near = if let ProjectWhat::Way { line, .. } = &self.plan.what { (line.length_m / 4.0).min(30.0) } else { 30.0 };
        let node = look.ways.nearest(spot)?;
        (look.ways.nodes.get(node)?.at.far(spot) < near).then_some(node)
    }

    /// Where the node of an end goes and what stands there.
    fn end_place(&self, look: &Look, end: u8, spot: Spot, kind: WayKindId) -> (Spot, NodeWhat) {
        for (i, a) in self.also.iter().enumerate() {
            if a.end != Some(end) { continue; }
            if let Some(site) = self.stakes.get(self.first_beside() + i).and_then(|s| s.site) {
                let what = if a.what == SiteUse::Harbour { NodeWhat::Quay(site) } else { NodeWhat::Station(site) };
                return (spot, what);
            }
        }
        let water = look.facts.way_kinds.get(kind).is_some_and(|k| matches!(k.medium, Medium::Canal | Medium::River | Medium::Sea));
        (spot, if water { NodeWhat::Landing } else { NodeWhat::Junction })
    }

    /// Everything that was the project's goes to whoever it was built for: walls, what is
    /// left in the yard, coin that was not needed, and the debts.
    pub fn hand_over(&self, tray: &mut Tray) {
        let to = self.plan.for_whom;
        for s in self.stakes.iter().filter(|s| !s.for_now && s.grows.is_none()) {
            if let Some(site) = s.site { tray.ground(self.party(), tag::OTHER, GroundAct::Hand { site, to }); }
        }
        tray.book(self.party(), tag::OTHER, BookAct::PassOn { from: self.party(), to, home: self.town });
    }
}
