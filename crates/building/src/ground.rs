//! Having the ground: staking it out, buying out and clearing whoever stands there, being
//! refused, going to court, and looking for another place.
//!
//! The order is: hear what everybody there wants; stake the outline; if somebody will not
//! sell, wait for a court where the law has one; and only then pay. So nobody is paid for
//! ground that somebody else got first, and nobody builds in the way of a railway while its
//! plans lie before the court. Where walls stand that have to go, the court comes first,
//! since no stake can be put through them. And whoever lost a field to stakes that are pulled
//! out again before they were paid has it back as it was.
//!
//! Every way that is more than a worn track holds its ground like a works does (treaty 41).
//! What is built across one pays its owner for a new course.

use crate::project::{Over, Phase, Project, tag};
use crate::{begin, given, prices, roads};
use base::*;
use board::{Look, ProjectWhat, Tray};
use books::{BookAct, Why};
use facts::Ware;
use land::{Clears, GroundAct, GroundDone, GroundWork, Refused, Site, SiteUse, Use};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Ground {
    /// Who stands there, for each piece of ground that is wanted.
    pub works: Vec<GroundWork>,
    /// Pounds to buy them out and clear up; and the share that a court takes on top.
    pub pays: f64,
    pub costs: f64,
    pub needs_court: bool,
    pub forced: bool,
    /// A court has already said that it may.
    pub may_force: bool,
    /// The plans of a line lie open, and the ground on which nothing stands is staked. Nobody has been paid yet.
    pub lies_open: bool,
    /// Paid for and staked.
    pub is_had: bool,
    /// Whoever had works or yards there has been paid and has gone.
    pub cleared: bool,
    /// Places that were tried in vain; and when the dam stands, how often water was to be let in behind it.
    pub tries: u8,
    /// Another place is looked for tomorrow, and why this one was not to be had.
    pub elsewhere: Option<Said>,
    /// Who held how much of the tracts under the stakes, and for what, before they were put
    /// in.
    pub before: Vec<(TractId, Use, Party, i64)>,
    /// Somebody would not have a stake there. All of today's answers are heard first.
    pub refused: Option<Said>,
}

/// An outline to be staked out.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Stake {
    pub what: SiteUse,
    pub edge: Ring,
    pub gate: Spot,
    pub level_m: f32,
    pub site: Option<SiteId>,
    /// A stretch of a line, held under this name only until the way is open and the ground
    /// can be entered as that way's.
    pub for_now: bool,
    /// A site that is to grow to this outline.
    pub grows: Option<SiteId>,
    /// Walls that stood there half built and were bought. Their ground is paid for.
    pub stood: bool,
}

/// Does the law let a court force a sale here? For a line it may have been given by an act that was made for that one line.
pub fn may_force(look: &Look, town: TownId, line: bool) -> bool { prices::setting(look, town, "law.force_sale", 0.0) >= 1.0 || line && cost::may_force(look, town) }

/// What everybody who stands there wants from somebody, and whether a court is needed for it.
/// None when one of them will not sell and nobody can make them. `line` says that it is for a way.
pub fn price(look: &Look, town: TownId, works: &[GroundWork], who: Party, line: bool) -> Option<(f64, bool)> {
    let mut all = 0.0;
    let mut court = false;
    for w in works {
        if w.clears.is_empty() { continue; }
        if let Some(c) = cost::clearing_for(look, town, w, who, false) {
            all += c;
        } else if may_force(look, town, line) {
            all += cost::clearing_for(look, town, w, who, true)?;
            court = true;
        } else {
            return None;
        }
    }
    Some((all, court))
}

/// Pounds for ground over which there is a right of way already, as a court would set them.
pub fn right_of_way(look: &Look, town: TownId, works: &[GroundWork], who: Party) -> f64 {
    works.iter().filter(|w| !w.clears.is_empty()).filter_map(|w| cost::clearing_for(look, town, w, who, true)).sum()
}

impl Project {
    pub fn go_to_the_ground(&mut self, look: &Look, tray: &mut Tray) {
        // Anything may have been built there since the plan was made.
        // The player's hand asks nobody and pays nobody.
        let asks = if self.purse.is_none() { Some((0.0, false)) } else { begin::asks(look, &self.plan, &self.ground.works) };
        let Some((pays, court)) = asks else {
            return self.look_elsewhere(look, tray, Said::new("building.why.owner_refuses"));
        };
        self.ground.pays = pays;
        self.ground.needs_court = court;
        if !self.can_still_pay(look, tray) { return; }
        if self.waits_for_a_court() && self.walls_in_the_way(look) {
            self.open_the_plans(look, tray);
            return self.go_to_court(look);
        }
        self.phase = Phase::Staking;
        self.asked = look.day;
        self.why = None;
        self.fresh = true;
        if self.clear_sites(look, tray) { return; }
        self.ask_for_ground(look, tray);
        self.if_all_is_had(look, tray);
    }

    /// Since the coin was gathered a pit may have been sunk where the line was to go, and what is
    /// asked for the ground is another sum. Nobody is bought out before all of it can be paid. False
    /// when it is not worth that any more, and another line or plot is looked for; or when more coin
    /// has to be found first.
    fn can_still_pay(&mut self, look: &Look, tray: &mut Tray) -> bool {
        // The player's hand pays nobody.
        let Some(purse) = self.purse else { return true };
        let rest = self.still_to_pay(look);
        self.bill = self.spent.to_f64() + rest;
        self.fresh = true;
        if self.plan.a_year.is_some() && self.worth() < rest {
            self.look_elsewhere(look, tray, Said::new("building.why.too_dear").with(Arg::Coin(Coin::from_f64(rest))));
            return false;
        }
        if look.books.can_pay(purse).to_f64() >= self.ground.pays * (1.0 + self.ground.costs) { return true; }
        // Stakes that are in stay in: what is lacking is asked for on the next day on which loans
        // meet, and then the ground is gone to again.
        self.phase = Phase::Gathering;
        self.asked = look.day;
        false
    }

    /// Will somebody not sell, and has no court said yet that they must?
    fn waits_for_a_court(&self) -> bool { self.ground.needs_court && !self.ground.forced && !self.ground.may_force }

    fn go_to_court(&mut self, look: &Look) {
        self.ground.costs = look.given(&given::COURT_COSTS);
        let days = look.luck(self.key, "how long the court takes").around(look.given(&given::COURT_DAYS), 0.3);
        self.phase = Phase::Court { until: look.day + days as i32 };
        self.why = Some(Said::new("building.waits.court"));
        self.fresh = true;
    }

    /// Yards or houses that have to go before anything can be staked out.
    fn walls_in_the_way(&self, look: &Look) -> bool {
        let mut clears = self.ground.works.iter().flat_map(|w| &w.clears);
        clears.any(|c| match c {
            Clears::Site(id) => look.land.sites.get(*id).is_some_and(|s| s.gone.is_none() && !matches!(s.what, SiteUse::Way(_)) && s.holder != self.party() && s.holder != self.plan.for_whom),
            Clears::Houses { count, .. } => *count > 0,
            Clears::Field { .. } => false,
        })
    }

    /// The court has spoken, or nobody waits for it any longer.
    pub fn after_the_court(&mut self, look: &Look, tray: &mut Tray) {
        self.ground.forced = true;
        if self.stakes.is_empty() || self.stakes.iter().any(|s| s.site.is_none()) { return self.go_to_the_ground(look, tray); }
        // The stakes are in, and what it costs is said by the court.
        if let Some((pays, _)) = begin::asks(look, &self.plan, &self.ground.works) { self.ground.pays = pays; }
        if !self.can_still_pay(look, tray) { return; }
        self.phase = Phase::Staking;
        self.if_all_is_had(look, tray);
    }

    /// Yards that have to go first: their holders are paid today, and the ground is staked
    /// when they have left. True if there are any.
    fn clear_sites(&mut self, look: &Look, tray: &mut Tray) -> bool {
        if self.ground.cleared { return false; }
        self.ground.cleared = true;
        let me = self.party();
        let mut goes: Vec<(SiteId, Party)> = Vec::new();
        for c in self.ground.works.iter().flat_map(|w| &w.clears) {
            let Clears::Site(id) = c else { continue };
            let Some(s) = look.land.sites.get(*id).filter(|s| s.gone.is_none()) else { continue };
            // A way is crossed and stays.
            if matches!(s.what, SiteUse::Way(_)) || s.holder == me || s.holder == self.plan.for_whom { continue; }
            if !goes.iter().any(|g| g.0 == *id) { goes.push((*id, s.holder)); }
        }
        // Whatever comes of the rest of the ground, these walls are down.
        for (id, holder) in &goes { self.buys_out(look, tray, *id, *holder, site_worth(look, self.town, *id, self.ground.forced)); }
        for w in &mut self.ground.works { w.clears.retain(|c| !matches!(c, Clears::Site(id) if goes.iter().any(|g| g.0 == *id))); }
        !goes.is_empty()
    }

    /// Somebody leaves his yard, and has what it is worth to him.
    fn buys_out(&mut self, look: &Look, tray: &mut Tray, site: SiteId, holder: Party, worth: f64) {
        let (me, most) = (self.party(), Coin::from_f64(worth));
        if let Some(s) = look.land.sites.get(site) { leave(tray, me, site, s); }
        self.ground.pays = (self.ground.pays - worth).max(0.0);
        if let (Some(from), Some(to), true) = (self.purse, prices::purse_of(look.books, holder, self.town), most.is_some()) {
            tray.book(me, tag::OTHER, BookAct::Pay { from, to, most, why: Why::Compensation });
            self.spent += most;
        }
    }

    /// Is there something in a valley that nobody can take down: a station, a quay, another dam, or whatever else belongs to this work?
    pub(crate) fn is_barred(&self, look: &Look, lake: &Ring, dam: SiteId) -> bool {
        let stays = |id: SiteId| matches!(look.land.sites[id].what, SiteUse::Station | SiteUse::Harbour | SiteUse::Reservoir) || self.stakes.iter().any(|s| s.site == Some(id));
        look.land.clears(lake).into_iter().any(|c| matches!(c, Clears::Site(id) if id != dam && stays(id)))
    }

    /// Nobody holds a valley while the dam rises, for its fields are worked until the water comes. Whoever has put up something there since it was bought is paid now and
    /// goes, and what is the builder's own goes too. What the purse has not got for that whoever it is built for puts in.
    pub(crate) fn clear_valley(&mut self, look: &Look, tray: &mut Tray, lake: &Ring, dam: SiteId) {
        let is_closed = |l: LinkId| look.ways.links.get(l).is_none_or(|l| l.closed.is_some());
        let mut goes: Vec<(SiteId, Party, f64)> = Vec::new();
        for c in look.land.clears(lake) {
            let Clears::Site(id) = c else { continue };
            let s = &look.land.sites[id];
            // Ways are taken up with their ground (`take_up_roads`), and here only what is left of one that has grown over.
            if id == dam || matches!(s.what, SiteUse::Way(l) if !is_closed(l)) { continue; }
            let is_own = s.holder == self.plan.for_whom || matches!(s.what, SiteUse::Way(_));
            goes.push((id, s.holder, if is_own { 0.0 } else { site_worth(look, self.town, id, true) }));
        }
        if let Some(purse) = self.purse {
            let short = Coin::from_f64(goes.iter().map(|g| g.2).sum::<f64>()) - look.books.can_pay(purse);
            if short.is_some() && self.plan.purse != purse { tray.book(self.party(), tag::OWN, BookAct::Pay { from: self.plan.purse, to: purse, most: short, why: Why::Founded }); }
        }
        for (id, holder, worth) in goes { self.buys_out(look, tray, id, holder, worth); }
    }

    /// From the day on which the plans of a line lie open nobody builds in its way, whether it waits for its coin or for a court: the
    /// ground on which nothing stands is staked. Whoever has it is paid when the line is begun, and has it back if it never is. A hundred
    /// kilometres were once given up after nine months, because a brewery had gone up on them meanwhile, and the next line
    /// for the same two towns went the same way.
    pub fn open_the_plans(&mut self, look: &Look, tray: &mut Tray) {
        if self.ground.lies_open || !matches!(&self.plan.what, ProjectWhat::Way { line, .. } if !line.in_place) { return; }
        self.ground.lies_open = true;
        self.note_holders(look);
        for (i, s) in self.stakes.iter().enumerate().filter(|(_, s)| s.site.is_none() && s.grows.is_none()) {
            let around = s.edge.bounds().grown(20.0);
            let walls = look.land.sites_in(&around, look.day).into_iter().filter_map(|id| look.land.sites.get(id)).any(|x| !matches!(x.what, SiteUse::Way(_)) && x.edge.overlaps(&s.edge));
            if walls || !look.land.streets_in(&around, look.day).is_empty() { continue; }
            tray.ground(self.party(), tag::STAKE + i as u32, GroundAct::Take { holder: self.party(), what: s.what, edge: s.edge.clone(), gate: s.gate, level_m: s.level_m, town: Some(self.town_of_stake(i)) });
        }
    }

    /// In whose town a stake stands. A line has a station or a basin at both of its ends, and the one is not the other's: a quay forty kilometres
    /// off was once entered as Stenwood's, where no water is.
    fn town_of_stake(&self, i: usize) -> TownId {
        i.checked_sub(self.first_beside()).and_then(|n| self.also.get(n)).map_or(self.town, |a| a.town)
    }

    fn ask_for_ground(&mut self, look: &Look, tray: &mut Tray) {
        self.note_holders(look);
        for (i, s) in self.stakes.iter().enumerate() {
            if s.site.is_some() { continue; }
            let act = match s.grows {
                Some(site) => GroundAct::Grow { site, edge: s.edge.clone() },
                None => GroundAct::Take { holder: self.party(), what: s.what, edge: s.edge.clone(), gate: s.gate, level_m: s.level_m, town: Some(self.town_of_stake(i)) },
            };
            tray.ground(self.party(), tag::STAKE + i as u32, act);
        }
        if let ProjectWhat::Homes { street: None, plan, .. } = &self.plan.what {
            if let Some(line) = self.new_street(look) {
                tray.ground(self.party(), tag::STREET, GroundAct::LayStreet { town: self.town, line, plan: *plan, half_m: plan.half_m(), deep_m: land::STREET_DEEP_M.value as f32 });
            }
        }
    }

    /// Writes down who has the fields that are about to be staked out.
    fn note_holders(&mut self, look: &Look) {
        let mut tracts: Vec<TractId> = self.stakes.iter().filter(|s| s.site.is_none() && s.grows.is_none()).flat_map(|s| look.land.tracts_in(&s.edge)).collect();
        tracts.sort_unstable();
        tracts.dedup();
        for t in tracts {
            // Asked a second time: as it was at first.
            if self.ground.before.iter().any(|b| b.0 == t) { continue; }
            let Some(tract) = look.land.tracts.get(t) else { continue };
            let theirs = tract.held.iter().filter(|h| h.holder != Party::Nobody && !matches!(h.what, Use::Site | Use::Way | Use::Water));
            self.ground.before.extend(theirs.map(|h| (t, h.what, h.holder, h.m2)));
        }
    }

    /// Pulls out stakes that nobody was paid for. The ground is nobody's for a moment, and
    /// whoever has less of a tract now than before has the difference back.
    pub fn give_back(&mut self, look: &Look, tray: &mut Tray) {
        let me = self.party();
        let mut any = false;
        for s in &mut self.stakes {
            if s.grows.is_some() { continue; }
            let Some(site) = s.site.take() else { continue };
            let to = if s.stood { self.plan.for_whom } else { Party::Nobody };
            tray.ground(me, tag::OTHER, GroundAct::Leave { site, to: (Use::Idle, to) });
            any |= !s.stood;
        }
        let before = std::mem::take(&mut self.ground.before);
        if !any { return; }
        // Whoever had it may have moved in with others since, who have his fields now and get this back with them, and the land may have been cut in two.
        let mut theirs: Vec<(TractId, Use, Party, i64)> = Vec::with_capacity(before.len());
        for (tract, what, holder, had) in before {
            let holder = look.last_of(holder);
            match theirs.iter_mut().find(|b| (b.0, b.1, b.2) == (tract, what, holder)) { Some(b) => b.3 += had, None => theirs.push((tract, what, holder, had)) }
        }
        for (tract, what, holder, had) in theirs {
            let has: i64 = look.land.pieces(tract).into_iter().flat_map(|t| &look.land.tracts[t].held).filter(|h| (h.what, h.holder) == (what, holder)).map(|h| h.m2).sum();
            if had > has { tray.ground(me, tag::OTHER, GroundAct::Turn { tract, from: (Use::Idle, Party::Nobody), to: (what, holder), m2: had - has }); }
        }
    }

    /// A street for houses that were asked for without one: through the plot, or on from
    /// the last street of the town.
    fn new_street(&self, look: &Look) -> Option<Line> {
        if let Some(p) = &self.plan.plot {
            let r = &p.edge.0;
            if r.len() < 3 { return None; }
            let middle = p.edge.middle();
            let far = r.iter().copied().max_by(|a, b| a.far(p.gate).total_cmp(&b.far(p.gate)).then(a.cmp(b)))?;
            let long = p.gate.far(middle) * 2.0;
            let end = p.gate.toward(middle, if long > 0.0 { p.gate.far(far) / long * 1.8 } else { 1.0 });
            return Some(Line(vec![p.gate, middle, end]));
        }
        let ProjectWhat::Homes { count, .. } = &self.plan.what else { return None };
        let town = look.board.towns.get(self.town)?;
        let angle = look.luck(self.key, "which way the street goes").nth(self.ground.tries as i64).between(0.0, maths::TAU);
        let from = town.middle.step(angle, begin::radius_m(look, self.town));
        Some(Line(vec![from, from.step(angle, (*count as f64 * 5.0).max(40.0))]))
    }

    /// Asks again for what has had no answer, and gives up on a place after a few times.
    pub fn stake_again(&mut self, look: &Look, tray: &mut Tray) {
        let waited = look.day - self.asked;
        if waited == 1 && self.stakes.iter().all(|s| s.site.is_none()) {
            // The yards that stood there have gone since yesterday.
            self.ask_for_ground(look, tray);
        }
        if waited >= 6 {
            if self.ground.tries > 4 {
                self.over = Some(Over::GivenUp(Said::new("building.why.no_ground")));
                return;
            }
            self.ground.tries += 1;
            self.asked = look.day;
            self.ask_for_ground(look, tray);
        }
        self.if_all_is_had(look, tray);
    }

    /// One answer to the stakes. What follows from all of them is for [`Project::all_heard`].
    pub fn staked(&mut self, tray: &mut Tray, i: usize, answer: &Result<GroundDone, Refused>) {
        if let (Phase::Court { .. } | Phase::Gathering, Ok(GroundDone::Site(site)), true) = (self.phase, answer, self.ground.lies_open)
            && let Some(s) = self.stakes.get_mut(i).filter(|s| s.site.is_none())
        {
            s.site = Some(*site);
            return;
        }
        if self.phase != Phase::Staking {
            // An answer that came after the place was given up: give the ground back.
            if let Ok(GroundDone::Site(site)) = answer {
                if !self.stakes.iter().any(|s| s.site == Some(*site)) {
                    tray.ground(self.party(), tag::OTHER, GroundAct::Leave { site: *site, to: (Use::Idle, Party::Nobody) });
                }
            }
            return;
        }
        let why = match answer {
            Ok(GroundDone::Site(site)) => {
                if let Some(s) = self.stakes.get_mut(i) { if s.site.is_none() { s.site = Some(*site); } }
                return;
            }
            Ok(_) => return,
            Err(Refused::Stands(_)) => "building.why.taken",
            Err(Refused::UnderWater) => "building.why.under_water",
            Err(_) => "building.why.no_ground",
        };
        self.ground.refused.get_or_insert(Said::new(why));
    }

    pub fn street_laid(&mut self, answer: &Result<GroundDone, Refused>) {
        match answer {
            Ok(GroundDone::Street(id)) => {
                if let ProjectWhat::Homes { street, .. } = &mut self.plan.what { *street = Some(*id); }
            }
            _ => { self.ground.refused.get_or_insert(Said::new("building.why.no_ground")); }
        }
    }

    /// Every answer of the day has come: is all of the ground there, or was a part refused?
    pub fn all_heard(&mut self, look: &Look, tray: &mut Tray) {
        if self.phase != Phase::Staking { return; }
        match self.ground.refused.take() {
            Some(why) => self.look_elsewhere(look, tray, why),
            None => self.if_all_is_had(look, tray),
        }
    }

    fn if_all_is_had(&mut self, look: &Look, tray: &mut Tray) {
        if self.phase != Phase::Staking || self.stakes.iter().any(|s| s.site.is_none()) { return; }
        if matches!(self.plan.what, ProjectWhat::Homes { street: None, .. }) { return; }
        if self.waits_for_a_court() { return self.go_to_court(look); }
        self.pay_for_ground(look, tray);
        (self.ground.is_had, self.ground.tries) = (true, 0);
        // What the player puts there needs no work.
        self.phase = if self.stages.is_empty() { Phase::Ending(0) } else { Phase::Rising };
        self.draw_hidden(look);
        self.low_since = None;
        self.moved = look.day;
        self.fresh = true;
    }

    /// Somebody stands there. For a works or a hall the next best plot near by; for a line
    /// another line between the same ends.
    ///
    /// Its own stakes come out first, and that takes until tonight. Were it to look today, it would
    /// find its own quay in its way, which nobody sells.
    fn look_elsewhere(&mut self, look: &Look, tray: &mut Tray, why: Said) {
        self.give_back(look, tray);
        self.ground.tries += 1;
        (self.ground.cleared, self.ground.lies_open) = (false, false);
        if self.ground.tries > 3 {
            self.over = Some(Over::GivenUp(why));
            return;
        }
        self.ground.elsewhere = Some(why);
        self.phase = Phase::Gathering;
        self.asked = look.day;
        self.fresh = true;
    }

    /// The day after: another place, and another bill.
    pub fn find_elsewhere(&mut self, look: &Look, tray: &mut Tray, why: Said) {
        if !begin::find_place_again(look, self) {
            self.over = Some(Over::GivenUp(why));
            return;
        }
        // What the player puts there has no bill, and nobody to give it coin.
        if self.purse.is_none() && self.stages.is_empty() { return self.go_to_the_ground(look, tray); }
        // The ground is another, so its bill is too.
        if let Some(drawn) = self.draw(look) {
            self.bill = drawn.coin + self.ground.pays;
            self.upkeep = drawn.upkeep;
            self.stages = drawn.stages.into();
            self.made_of = drawn.made_of;
        }
        // Another line is another sum. Whoever pays for it asks again whether it is worth it, and
        // not only once a year.
        let rest = self.still_to_pay(look);
        if self.plan.a_year.is_some() && self.worth() < rest {
            self.over = Some(Over::GivenUp(Said::new("building.why.too_dear").with(Arg::Coin(Coin::from_f64(rest)))));
            return;
        }
        self.phase = Phase::Gathering;
        self.asked = look.day - 2;
        self.fresh = true;
    }

    /// Pays everybody who stood there, each by what they lose, and takes down their houses.
    fn pay_for_ground(&mut self, look: &Look, tray: &mut Tray) {
        if self.ground.works.is_empty() { return; }
        let me = self.party();
        let mut dues: Vec<(Party, f64)> = Vec::new();
        let mut down: BTreeMap<StreetId, Vec<(land::Row, u32)>> = BTreeMap::new();
        // What wheels wear goes between the hedges and is counted by the measure. A made road
        // is staked out, or entered with its outline when it opens.
        let by_measure = match &self.plan.what {
            ProjectWhat::Way { line, .. } => look.facts.way_kinds.get(line.kind).is_some_and(|k| !roads::holds_ground(k)),
            _ => false,
        };
        for w in &self.ground.works {
            for c in &w.clears {
                match c {
                    Clears::Field { tract, what, m2, holder } => {
                        let holder = &look.last_of(*holder);
                        dues.push((*holder, field_worth(look, self.town, *tract, *m2)));
                        if by_measure {
                            tray.ground(me, tag::OTHER, GroundAct::Turn { tract: *tract, from: (*what, *holder), to: (Use::Way, self.plan.for_whom), m2: *m2 });
                        }
                    }
                    Clears::Houses { street, count } => {
                        for (row, n) in worst_houses(look, *street, *count) {
                            dues.push((row.owner, n as f64 * house_worth(look, self.town, *street, row.build)));
                            tray.ground(me, tag::OTHER, GroundAct::Unhouse { street: *street, row, count: n });
                            down.entry(*street).or_default().push((row, n));
                        }
                    }
                    Clears::Site(id) => {
                        // Each by what was reckoned for it: a works by its walls, a road by
                        // the new course it has to be given.
                        let Some(s) = look.land.sites.get(*id) else { continue };
                        dues.push((s.holder, site_worth(look, self.town, *id, true)));
                    }
                }
            }
        }
        for (street, down) in &down {
            for (_, act) in cost::tenants_go(look, *street, down) { tray.book(me, tag::OTHER, act); }
        }
        let Some(purse) = self.purse else { return };
        let theirs = |p: Party| p != Party::Nobody && p != me && p != self.plan.for_whom;
        let weights: Vec<f64> = dues.iter().map(|d| if theirs(d.0) { d.1.max(0.01) } else { 0.0 }).collect();
        let shares = share_out(Coin::from_f64(self.ground.pays).0, &weights);
        // One payment to each, not one for every hedge.
        let mut each: Vec<(Party, Coin)> = dues.iter().zip(shares).map(|(d, c)| (d.0, Coin(c))).filter(|d| d.1.is_some()).collect();
        each.sort_by_key(|e| e.0);
        each.dedup_by(|b, a| {
            let same = a.0 == b.0;
            if same { a.1 += b.1; }
            same
        });
        for (who, most) in each {
            let Some(to) = prices::purse_of(look.books, who, self.town) else { continue };
            tray.book(me, tag::OTHER, BookAct::Pay { from: purse, to, most, why: Why::Compensation });
            self.spent += most;
        }
        if self.ground.needs_court {
            if let Some(to) = prices::purse_of(look.books, Party::State, self.town) {
                let most = Coin::from_f64(self.ground.pays * self.ground.costs);
                tray.book(me, tag::OTHER, BookAct::Pay { from: purse, to, most, why: Why::Compensation });
                self.spent += most;
            }
        }
    }
}

/// Walls down, and the ground goes back to whoever holds it. Where that was a quay the boats land on the bare bank from now on, whoever took it away: the years, the player, or something
/// that is to be built there.
pub fn leave(tray: &mut Tray, me: Party, id: SiteId, site: &Site) {
    tray.ground(me, tag::OTHER, GroundAct::Leave { site: id, to: (Use::Idle, site.holder) });
    if site.what == SiteUse::Harbour { tray.way(me, tag::OTHER, ways::WayAct::LoseQuay { site: id }); }
}

/// Rent of a square metre for a year at the edge of a town.
pub fn ground_price(look: &Look, town: TownId) -> f64 { look.board.towns.get(town).map_or(0.0, |t| t.ground[1].to_f64().0) }

/// What so much of a tract is worth to whoever farms it.
fn field_worth(look: &Look, town: TownId, tract: TractId, m2: i64) -> f64 {
    let rent = look.board.tracts.get(tract).map_or(0.0, |t| t.rent.to_f64().0 / 10_000.0);
    m2 as f64 * rent.max(ground_price(look, town) * 0.1).max(1e-6) / look.given(&cost::WAITING)
}

/// What the holder of a site has to be paid for it: by the same sum as in the bill, and
/// where that has no answer by its bare ground.
fn site_worth(look: &Look, town: TownId, site: SiteId, forced: bool) -> f64 {
    let alone = GroundWork { clears: vec![Clears::Site(site)], ..GroundWork::default() };
    cost::clearing(look, town, &alone, forced).or_else(|| cost::clearing(look, town, &alone, true)).unwrap_or_else(|| {
        let m2 = look.land.sites.get(site).map_or(0.0, |s| s.edge.area_m2());
        m2 * ground_price(look, town) / look.given(&cost::WAITING)
    })
}

/// What a house in a street is worth: what its rooms would let for there.
pub fn house_worth(look: &Look, town: TownId, street: StreetId, build: BuildId) -> f64 {
    let rooms = look.facts.builds.get(build).map_or(1.0, |b| b.rooms.max(1.0));
    let ware = look.facts.ware(Ware::Room(look.board.rooms_of(street)));
    match prices::line(look, town, ware).and_then(|w| w.price.or(w.slow)) {
        Some(p) => p.to_f64() * rooms * 12.0 / look.given(&cost::WAITING),
        None => cost::build(look, town, build, 1.0).map_or(1.0, |b| b.coin * 0.5),
    }
}

/// The oldest houses of a street, so many of them: they stand nearest the middle, where the
/// new thing goes.
fn worst_houses(look: &Look, street: StreetId, count: u32) -> Vec<(land::Row, u32)> {
    let Some(s) = look.land.streets.get(street) else { return Vec::new() };
    let mut rows: Vec<_> = s.houses.iter().collect();
    rows.sort_by_key(|h| (h.built, h.build, h.owner));
    let mut left = count;
    let mut out = Vec::new();
    for h in rows {
        let n = left.min(h.count);
        if n > 0 { out.push((h.row(), n)); }
        left -= n;
    }
    out
}

/// The stretches of a line to be staked out. A track that wheels have worn is reckoned by the
/// measure and goes between the hedges; whatever was made holds its ground against all.
///
/// The land has no name for a way that is only being built, and a way has no number before
/// it is open. Until then its ground is held in the name of the way it sets out from, and
/// the holder, a project, says that it is not that way's own.
pub fn stakes_along(look: &Look, plan: &ways::LinePlan, yards: &[Ring]) -> Vec<Stake> {
    let Some(kind) = look.facts.way_kinds.get(plan.kind) else { return Vec::new() };
    if !roads::holds_ground(kind) { return Vec::new(); }
    let near = plan.line.0.first().and_then(|s| look.ways.nearest(*s)).and_then(|n| look.ways.nodes.get(n)).and_then(|n| n.links.first());
    let name = near.or(plan.on.first()).copied().unwrap_or(LinkId(0));
    chunks(look, plan, kind.wide_m, yards, false)
        .into_iter()
        .filter_map(|line| {
            let gate = *line.0.first()?;
            let edge = line.strip(kind.wide_m);
            (edge.0.len() >= 3).then_some(Stake { what: SiteUse::Way(name), edge, gate, level_m: 0.0, site: None, for_now: true, grows: None, stood: false })
        })
        .collect()
}

/// Roads and railways that a new line goes across. Each owner is paid for giving theirs a
/// new course there. What the line only sets out from is not crossed. And yards of which it
/// takes no more than a corner: the line finder looks at the middle of the way, and a stake is
/// refused at its edge.
pub fn crossed(look: &Look, plan: &ways::LinePlan) -> GroundWork {
    let holds = |k: WayKindId| look.facts.way_kinds.get(k).filter(|k| roads::holds_ground(k));
    let (Some(kind), Some(first), Some(last)) = (holds(plan.kind), plan.line.0.first(), plan.line.0.last()) else { return GroundWork::default() };
    let mut met: Vec<SiteId> = Vec::new();
    for line in chunks(look, plan, kind.wide_m, &[], false) {
        let strip = line.strip(kind.wide_m);
        met.extend(look.land.sites_in(&strip.bounds(), look.day).into_iter().filter(|id| {
            let s = &look.land.sites[*id];
            s.edge.overlaps(&strip) && !s.edge.holds(*first) && !s.edge.holds(*last)
        }));
    }
    met.sort_unstable();
    met.dedup();
    let clears = met.into_iter().map(Clears::Site).filter(|c| !plan.work.clears.contains(c)).collect();
    GroundWork { clears, ..GroundWork::default() }
}

/// Whose fields a worn track runs over that is to be made a road, and so gets ground of its
/// own. Yards that were built on it meanwhile stay, and the road goes round their corner.
pub fn under_a_track(look: &Look, plan: &ways::LinePlan) -> GroundWork {
    let Some(kind) = look.facts.way_kinds.get(plan.kind).filter(|_| roads::becomes_a_road(look, plan)) else { return GroundWork::default() };
    let clears = chunks(look, plan, kind.wide_m, &[], false).into_iter().flat_map(|line| look.land.fields_under(&line.strip(kind.wide_m))).collect();
    GroundWork { clears, ..GroundWork::default() }
}

/// Every how many metres a line is looked at, to see whether a yard lies there.
const STEP_M: f64 = 5.0;

/// A yard, the line round it, and the box beyond which nothing is near it.
struct Yard<'a> { edge: &'a Ring, round: Line, near: geo::Bounds }

fn yards_of(yards: &[Ring], aside: f64) -> Vec<Yard<'_>> {
    let round = |edge: &Ring| Line(edge.0.iter().chain(edge.0.first()).copied().collect());
    yards.iter().map(|edge| Yard { edge, round: round(edge), near: edge.bounds().grown(aside) }).collect()
}

/// Does a spot lie in one of these yards, or nearer than so much to one?
fn in_a_yard(s: Spot, yards: &[Yard], aside: f64) -> bool {
    yards.iter().any(|y| y.near.holds(s) && (y.edge.holds(s) || y.round.nearest_within(s, aside).is_some_and(|n| n.2 < aside)))
}

/// Yards that stand on a line: those that somebody has built on an old track before it was made a road, which were not
/// bought and stay where they are, and one that went up while a new line was on its way. Whoever stood in the way of a new line before that
/// was bought out.
fn stand_on_a_track(look: &Look, plan: &ways::LinePlan, aside: f64) -> Vec<Ring> {
    let sites = look.land.sites_in(&plan.line.bounds().grown(aside), look.day).into_iter().map(|id| &look.land.sites[id]);
    sites.filter(|s| !matches!(s.what, SiteUse::Way(_))).map(|s| s.edge.clone()).collect()
}

/// What is left of a stretch of a line when it ends before each yard and goes on behind it.
fn between_yards(line: &Line, (from, to): (f64, f64), yards: &[Ring], aside: f64) -> Vec<(f64, f64)> {
    let steps = ((to - from) / STEP_M).ceil().max(1.0);
    let yards = yards_of(yards, aside);
    let mut out: Vec<(f64, f64)> = Vec::new();
    // Where the open stretch at hand began, and how far it has come.
    let mut open: Option<(f64, f64)> = None;
    for i in 0..=steps as usize {
        let m = from + (to - from) * i as f64 / steps;
        if line.at(m).is_some_and(|(s, _)| !in_a_yard(s, &yards, aside)) {
            open = Some((open.map_or(m, |o| o.0), m));
        } else {
            out.extend(open.take());
        }
    }
    out.extend(open);
    out.retain(|(x, y)| y - x > 1.0);
    out
}

/// A line cut into stretches short enough to have an outline, leaving out what runs under
/// ground, what lies in its own stations, and yards that stand on an old track.
///
/// `lies` says that it lies there already. Then it goes round whatever stands on it: a stretch with one shed in it was once
/// refused whole, twelve hundred metres of it, and was never the line's own.
pub fn chunks(look: &Look, plan: &ways::LinePlan, wide_m: f64, yards: &[Ring], lies: bool) -> Vec<Line> {
    let long = plan.line.length_m();
    let aside = wide_m / 2.0 + 2.0;
    // No station is longer than this from its gate to its far end.
    const LOOKS_M: i32 = 1500;
    let stations = yards_of(yards, aside);
    let last = |at: &dyn Fn(f64) -> f64| {
        if yards.is_empty() { return 0.0; }
        (0..LOOKS_M / STEP_M as i32).map(|i| i as f64 * STEP_M).take_while(|m| *m < long / 2.0).filter(|m| plan.line.at(at(*m)).is_some_and(|(s, _)| in_a_yard(s, &stations, aside))).fold(0.0, |_, m| m + aside)
    };
    let from = last(&|m| m);
    let to = long - last(&|m| long - m);

    // Stretches above ground, then each of them cut to length.
    let mut open = vec![(from, to)];
    for p in plan.pieces.iter().filter(|p| p.what == ways::PieceWhat::Tunnel) {
        let (a, b) = (p.from_m as f64, p.to_m as f64);
        open = open.into_iter().flat_map(|(x, y)| [(x, y.min(a)), (x.max(b), y)]).filter(|(x, y)| y - x > 1.0).collect();
    }
    let stand = if lies || plan.in_place { stand_on_a_track(look, plan, aside) } else { Vec::new() };
    if !stand.is_empty() { open = open.into_iter().flat_map(|stretch| between_yards(&plan.line, stretch, &stand, aside)).collect(); }
    let each = look.given(&given::STAKED_M).max(wide_m * 4.0);
    let mut out = Vec::new();
    for (x, y) in open {
        let n = ((y - x) / each).ceil().max(1.0) as usize;
        for i in 0..n {
            let step = (y - x) / n as f64;
            let line = part(&plan.line, x + step * i as f64, x + step * (i + 1) as f64);
            if line.0.len() > 1 { out.push(line); }
        }
    }
    out
}

/// So much of a line, from one distance along it to another.
fn part(line: &Line, from: f64, to: f64) -> Line {
    let mut out: Vec<Spot> = line.at(from).map(|a| a.0).into_iter().collect();
    let mut along = 0.0;
    for w in line.0.windows(2) {
        along += w[0].far(w[1]);
        if along > from + 1.0 && along < to - 1.0 { out.push(w[1]); }
    }
    out.extend(line.at(to).map(|a| a.0));
    out.dedup();
    Line(out)
}
