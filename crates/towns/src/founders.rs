//! Who keeps a market: what has to be there before one is held, and what it ends for.
//!
//! That a market would pay its way in walking and carting (`ground`, `villages`) is a reason to
//! have one, and nobody lives by a reason. For a long time that was all it took, and a village of
//! three hundred farmers had a full market overnight, with four hundred hands that stood in no
//! house. Now it goes in steps:
//!
//! 1. **Founders.** Somebody in the town where the village sells has coin for a hall: first of all
//!    those who own land and let it, since their fields are worth more the nearer they lie to a market. It
//!    is built in the village like anything else that is built, and takes its months. Before that
//!    there have to be enough people who do not farm, a smith, a baker, an inn: some live there, and others will come
//!    after their customers (`Towns::hands_for`; `people`, along.rs).
//! 2. **Dealers.** Merchants of the old market are told of it ([`Call::MarketMeant`]) and say whether
//!    they would keep a stall ([`Call::WouldDeal`]).
//! 3. **A post** is what opens when half of the hall stands and somebody means to come, if it would still
//!    pay. The ground is paved by then, and there are stalls; timber for the rest may be long in coming.
//!    A full market comes of it when most of the hands that one takes live in its streets.
//! 4. **It ends when they leave.** With fewer than half of them, or without a single dealer, a market
//!    is not worth its keep, whatever it would save.
//!
//! What a player founds by hand is there at once, and has to live by the same rules after that.

use crate::Towns;
use crate::given::*;
use crate::markets;
use crate::memory::*;
use crate::place::Cause;
use crate::today::{self, Today};
use crate::villages::{self, Site};
use base::*;
use board::{Call, LivesOn, Look, Market, Plan, ProjectState, ProjectWhat, Tray};
use land::{GroundAct, PlotWant};
use serde::{Deserialize, Serialize};

/// A market that is being got ready.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub(crate) struct Ready {
    pub since: Day,
    pub cause: Cause,
    /// Who began to pay for the hall, whoever he has moved in with since ([`board::now`]). None where nobody knows how to build one, and where one stands already.
    pub by: Option<Party>,
    /// The part of it that stands, and its site.
    pub built: f32,
    pub hall: Option<SiteId>,
    /// Merchants who mean to keep a stall.
    pub dealers: u16,
}

/// Ways of living by which somebody can be among the hands that keep a market.
pub(crate) const KEEPERS: [LivesOn; 3] = [LivesOn::Shopwork, LivesOn::Office, LivesOn::Business];

/// Those of them who go after their customers when these have a market of their own (`people`, along.rs, `COME_ALONG`). A master stays with his
/// shop, and whoever counted him as well opened a market for hands that never came.
const GO_ALONG: [LivesOn; 2] = [LivesOn::Shopwork, LivesOn::Office];

/// Hands in the streets of a town who live in one of these ways.
fn in_its_streets(look: &Look, today: &Today, id: TownId, ways: &[LivesOn]) -> f64 {
    let heads: f64 = today
        .groups_of(id)
        .map(|g| &look.board.groups[g])
        .filter(|g| ways.contains(&g.lives_on))
        .map(|g| (g.women + g.men + g.children) as f64 * (g.inside as f64).clamp(0.0, 1.0))
        .sum();
    heads / look.given(&HEADS_A_HAND)
}

impl Towns {
    /// Hands near a place that do not work on the land. Of those who live among the fields the board says
    /// only how many they are; as many of them as usual in the villages of the town stand at an anvil or a loom.
    pub(crate) fn hands_near(&self, look: &Look, today: &Today, tract: TractId) -> f64 {
        let (land, door_m) = (look.land, look.given(&AT_THE_DOOR_KM) * 1000.0);
        let middle = land.tracts[tract].middle;
        let mut heads = 0.0;
        markets::walk_out(land, tract, look.given(&FAR_KM), |id, _| {
            if land.tracts[id].middle.far(middle) > door_m { return false; }
            let crafts = self.sells.get(id).copied().flatten().and_then(|t| today.crafts.get(t.index())).copied().unwrap_or(0.0);
            heads += today.live.get(id).map_or(0.0, |l| l[0] as f64 * crafts + l[1] as f64);
            true
        });
        heads / look.given(&HEADS_A_HAND)
    }

    /// The hands that could keep the market of a town. For a full one those of its own streets who live
    /// from a trade, a desk or a business: whoever has a forge in the next village mends the ploughs of that
    /// village. A post is so small that whoever lives at its door may see to it as well.
    pub(crate) fn keepers(&self, look: &Look, today: &Today, id: TownId, what: Market) -> f64 {
        let t = &self.towns[id];
        let near = if what == Market::Post { look.land.tract_at(t.at).map_or(0.0, |tract| self.hands_near(look, today, tract)) } else { 0.0 };
        in_its_streets(look, today, id, &KEEPERS) + near
    }

    /// The hands that could keep a market in a village on its first day: those who live near it and do not farm, and of the smiths and bakers of
    /// the town where its people buy now as many as would go after them. When only the first were counted no market ever began where all
    /// farm: on new land 2,700 people had sixty kilometres to the next smith, for want of a smith at their door.
    pub(crate) fn hands_for(&self, look: &Look, today: &Today, tract: TractId, comes: &[TractId]) -> f64 {
        let near = self.hands_near(look, today, tract);
        let Some(town) = self.sells.get(tract).copied().flatten().filter(|t| self.towns[*t].stands()) else { return near };
        let people: f64 = comes.iter().filter(|t| self.sells[**t] == Some(town)).filter_map(|t| today.live.get(*t)).map(|l| (l[0] + l[1]) as f64).sum();
        let all = look.board.towns.get(town).map_or(0.0, |t| t.everybody() as f64).max(1.0);
        near + in_its_streets(look, today, town, &GO_ALONG) * (people / all).min(1.0) * look.given(&cost::given::FOLLOWS_CUSTOM)
    }

    /// Merchants with something to sell in a town, its carriers not counted among them. An empty store says
    /// nothing: a house that has once had a desk in a town keeps the room for as long as it trades anywhere.
    pub(crate) fn dealers(look: &Look, id: TownId) -> usize {
        let carries = look.board.carters.get(id).and_then(|c| c.purse).and_then(|p| look.books.get_purse(p)).map(|p| p.owner);
        look.books.stores().filter(|(_, s)| s.town == id && !s.goods.is_empty() && matches!(s.owner, Party::Merchant(_)) && Some(s.owner) != carries).count()
    }

    /// Hands without whom such a market is not held. Whoever has one keeps it until half of them have gone.
    pub(crate) fn hands_needed(full: f64, what: Market, has: bool, g: &Givens) -> f64 {
        let of = if what == Market::Town { full * g.get(&MOST_OF_THEM) } else { g.get(&FIRST_HANDS) };
        if has { of / 2.0 } else { of }
    }

    /// A market would pay in this village. Somebody sees to it that there is a hall, and asks who would
    /// come.
    pub(crate) fn make_ready(&mut self, look: &Look, today: &Today, site: Site, tray: &mut Tray) {
        let v = &self.villages[site.village];
        if v.ready.is_some() { return; }
        let Some(town) = self.sells.get(v.tract).copied().flatten().filter(|t| self.towns[*t].stands()) else { return };
        // One that is being got ready already draws the same people.
        let rival = |(id, o): (VillageId, &Village)| id != site.village && o.ready.is_some() && o.stands() && site.comes.contains(&o.tract);
        if self.villages.iter().any(rival) { return; }
        if self.hands_for(look, today, v.tract, &site.comes) < look.given(&FIRST_HANDS) { return; }
        let people: f64 = site.comes.iter().filter_map(|t| today.live.get(*t)).map(|l| (l[0] + l[1]) as f64).sum();
        // Where nobody has ever heard of a hall they meet under a tree.
        let build = look.facts.build("market_hall").filter(|b| look.facts.builds[*b].knows.iter().all(|i| crate::homes::knows(look, town, *i)));
        let (by, built, hall) = match (hall_there(look, v.at), build) {
            (Some(there), _) => there,
            (None, Some(build)) => match self.founder(look, today, site.village, town, build) {
                Some((plan, who)) => { tray.call(Call::Build(Box::new(plan))); (Some(who), 0.0, None) }
                None => return,
            },
            (None, None) => (None, 0.0, None),
        };
        tray.call(Call::MarketMeant { village: site.village, town, people: people.round() as u32 });
        self.villages[site.village].ready = Some(Ready { since: look.day, cause: site.cause, by, built, hall, dealers: 0 });
    }

    /// Is there a hall in this village, or would somebody pay for one?
    pub(crate) fn has_founder(&self, look: &Look, today: &Today, id: VillageId) -> bool {
        if hall_there(look, self.villages[id].at).is_some() { return true; }
        let town = self.sells.get(self.villages[id].tract).copied().flatten().filter(|t| self.towns[*t].stands());
        town.zip(look.facts.build("market_hall")).is_some_and(|(t, b)| self.founder(look, today, id, t, b).is_some())
    }

    /// Who would pay for a hall, and what is to be built. Out of what he has at hand, since nobody lends
    /// on what brings no rent of its own.
    fn founder(&self, look: &Look, today: &Today, village: VillageId, town: TownId, build: BuildId) -> Option<(Plan, Party)> {
        let (v, b) = (&self.villages[village], &look.facts.builds[build]);
        let size = b.sizes[0];
        let bill = cost::build(look, town, build, size)?;
        let could = |g: GroupId| {
            let purse = today::purse_in(look, Party::Group(g), town)?;
            Some((g, purse, look.books.can_pay(purse).to_f64() * look.given(&PUTS_IN)))
        };
        // Whoever has land first, then whoever has a business or something put by, and on new land anybody.
        let ranks: [&[LivesOn]; 3] = [&[LivesOn::Property], &[LivesOn::Business, LivesOn::Savings], &KEEPERS];
        let luck = look.luck(v.key, "who founds a market");
        let (group, purse) = ranks.iter().find_map(|of| {
            let some: Vec<(GroupId, PurseId, f64)> = today.groups_of(town).filter(|g| of.contains(&look.board.groups[*g].lives_on)).filter_map(could).filter(|c| c.2 >= bill.coin).collect();
            luck.pick(&some.iter().map(|c| c.2).collect::<Vec<_>>()).map(|i| (some[i].0, some[i].1))
        })?;
        let who = Party::Group(group);
        let want = PlotWant { floor_m2: b.floor_m2 * size, yard_m2: b.yard_m2 * size, steepest: b.steepest, weighs_t_m2: b.weighs_t_m2, on_water: None, over: None, within_m: HALL_WITHIN_M, mine: Some(who) };
        // As near to where the lanes meet as there is ground for it.
        let plot = [0.12, 0.25, 0.5, 1.0].iter().find_map(|near| {
            let want = PlotWant { within_m: HALL_WITHIN_M * near, ..want.clone() };
            look.land.plots(v.at, &want, look.facts, look.luck(v.key, "where the hall stands")).into_iter().min_by(|a, b| a.gate.far(v.at).total_cmp(&b.gate.far(v.at)).then(a.gate.cmp(&b.gate)))
        })?;
        let ground = cost::ground(look, town, &plot.work).coin + cost::clearing_for(look, town, &plot.work, who, false)?;
        let cost = Coin::from_f64(bill.coin + ground);
        let why = Said::new("towns.why.hall").with(Arg::Village(village));
        Some((Plan { for_whom: who, purse, town, what: ProjectWhat::Public { build, size: size as f32 }, plot: Some(plot), cost, a_year: ByYear::NONE, own: cost, why }, who))
    }

    /// How far the halls have come that are being built for markets.
    fn look_at_halls(&mut self, look: &Look) {
        let Some(hall) = look.facts.build("market_hall") else { return };
        for (_, v) in self.villages.iter_mut() {
            let (Some(r), at) = (&mut v.ready, v.at) else { continue };
            let Some(by) = r.by.map(|by| look.last_of(by)) else { continue };
            // One that was rising there before anybody asked for a market again is known by its ground.
            let (since, there) = (r.since, r.hall);
            let meant = |p: &board::ProjectLine| p.since >= since || p.site.is_some() && p.site == there;
            // The builders hear within a week that a family has moved in with another, so both names are asked who goes by them now.
            for (_, p) in look.board.projects.iter().filter(|(_, p)| meant(p) && matches!(p.what, ProjectWhat::Public { build, .. } if build == hall) && look.last_of(p.for_whom) == by) {
                let Some(site) = p.site.filter(|s| look.land.sites.get(*s).is_some_and(|s| s.gate.far(at) <= 2.0 * HALL_WITHIN_M)) else { continue };
                (r.built, r.hall) = (p.share_done, Some(site));
            }
        }
    }

    /// The plan was given up, half built or before anybody broke ground. Whoever asks next year may find
    /// another founder. A market that is open already does without a roof.
    pub(crate) fn hall_given_up(&mut self, look: &Look, by: Party, town: TownId) {
        let by = look.last_of(by);
        for (_, v) in self.villages.iter_mut() {
            let theirs = v.ready.is_some_and(|r| r.by.is_some_and(|b| look.last_of(b) == by) && r.hall.is_none_or(|s| look.land.sites.get(s).is_none_or(|s| s.gone.is_some())));
            if theirs && self.sells.get(v.tract).copied().flatten() == Some(town) { v.ready = None; }
        }
    }

    /// Halls that have come far enough: does somebody come, and would it still pay? Then the market
    /// opens. Asked once a month.
    pub(crate) fn open_markets(&mut self, look: &Look, today: &Today, tray: &mut Tray) {
        let ready: Vec<VillageId> = self.villages.iter().filter(|(_, v)| v.ready.is_some() && look.turn(v.key, 30, "is the market to open")).map(|x| x.0).collect();
        if ready.is_empty() { return; }
        self.look_at_halls(look);
        for id in ready {
            let Some(r) = self.villages[id].ready else { continue };
            // Raised by hand meanwhile, or waited for too long.
            if !self.villages[id].stands() || look.day.years_since(r.since) > look.given(&LAST_YEARS) {
                self.villages[id].ready = None;
                continue;
            }
            if r.dealers == 0 || (r.by.is_some() && (r.built as f64) < look.given(&OPENS_AT)) { continue; }
            let Some(d) = villages::still_pays(self, look, today, id) else { continue };
            let town = self.raise(look, today, Site { village: id, what: Market::Post, cause: r.cause, comes: self.with_their_fields(look, d.draws.comes) }, tray);
            self.towns[town].hall = r.hall;
            self.villages[id].ready = None;
        }
    }

    /// The hall of a post is its founders'. A town has a council, and it is given to that.
    pub(crate) fn halls_to_councils(&mut self, look: &Look, tray: &mut Tray) {
        for (id, t) in self.towns.iter_mut().filter(|(_, t)| t.hall.is_some() && t.what == Market::Town && t.stands()) {
            let council = Party::Council(id);
            if look.books.purse_at(council, id).is_none() { continue; }
            let Some((site, s)) = t.hall.and_then(|h| Some((h, look.land.sites.get(h).filter(|s| s.gone.is_none())?))) else {
                t.hall = None;
                continue;
            };
            // Until it is finished it is the builders'.
            if let Party::Group(_) = s.holder {
                tray.ground(s.holder, NO_ANSWER, GroundAct::Hand { site, to: council });
                t.hall = None;
            }
        }
    }
}

/// A hall that is in a village already, whole or rising: a market was held there once, or nobody came in time to the one that it was built for. Who pays for it as long as it
/// is not whole, how much of it stands, and its site. Of one that was given up only walls are left, and a new plan goes on from those (`building`, ruins.rs).
fn hall_there(look: &Look, at: Spot) -> Option<(Option<Party>, f32, Option<SiteId>)> {
    let hall = look.facts.build("market_hall")?;
    let around = base::geo::Bounds::of(&[at]).grown(2.0 * HALL_WITHIN_M);
    look.land.sites_in(&around, look.day).into_iter().filter(|id| { let s = &look.land.sites[*id]; s.what == land::SiteUse::Public(hall) && s.gate.far(at) <= 2.0 * HALL_WITHIN_M }).find_map(|id| {
        match look.board.projects.iter().rev().find(|(_, p)| p.site == Some(id)).map(|x| x.1) {
            Some(p) if p.state == ProjectState::GivenUp => None,
            Some(p) if p.state != ProjectState::Finished => Some((Some(p.for_whom), p.share_done, Some(id))),
            _ => Some((None, 1.0, Some(id))),
        }
    })
}

/// A hall stands where the lanes of the village meet, or a few steps from there.
const HALL_WITHIN_M: f64 = 600.0;
