//! What was given up half built. The walls stand, and whoever wants the same thing in the
//! same town takes them on for less than new ones cost. Otherwise frost and rain take them
//! in a generation.

use crate::bill::Stage;
use crate::project::{Project, tag};
use crate::{Building, begin, given, prices};
use base::*;
use board::{Call, Look, Plan, ProjectWhat, Tray};
use books::{BookAct, Why};
use land::{GroundAct, Use};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Ruin {
    pub project: ProjectId,
    pub site: Option<SiteId>,
    pub what: ProjectWhat,
    pub town: TownId,
    pub holder: Party,
    pub stages: Vec<Stage>,
    pub spent: f64,
    pub size: f64,
    pub since: Day,
}

impl Building {
    /// A half-built thing of the kind that a plan asks for, in its town.
    pub(crate) fn ruin_for(&self, plan: &Plan) -> Option<usize> {
        self.ruins.iter().position(|r| {
            r.town == plan.town
                && r.site.is_some()
                && match (&r.what, &plan.what) {
                    (ProjectWhat::Plant { build: a, lode: l, .. }, ProjectWhat::Plant { build: b, lode: m, onto: None, .. }) => a == b && l == m,
                    (ProjectWhat::Public { build: a, .. }, ProjectWhat::Public { build: b, .. }) => a == b,
                    _ => false,
                }
        })
    }

    /// A new project goes on where another stopped. What stands of it is worth less with
    /// every year, and its holder is paid a part of that.
    pub(crate) fn take_on(&mut self, look: &Look, p: &mut Project, at: usize, tray: &mut Tray) {
        let ruin = self.ruins.remove(at);
        let stands = (1.0 - look.day.years_since(ruin.since) / look.given(&given::RUIN_YEARS)).max(0.0);
        let Some((_, size)) = begin::main_part(look, &p.plan.what) else { return };
        // Walls for a hall half as large are walls for half of this one.
        let fits = (ruin.size / size.max(1e-9)).min(1.0);
        for new in &mut p.stages {
            if let Some(old) = ruin.stages.iter().find(|s| s.name == new.name) { new.done = (old.done * stands * fits).min(1.0); }
        }
        if let (Some(site), Some(first)) = (ruin.site, p.stakes.first_mut()) {
            // Its own outline and gate, where they stand.
            if let Some(s) = look.land.sites.get(site) {
                first.edge = s.edge.clone();
                first.gate = s.gate;
                first.level_m = s.level_m;
            }
            first.site = Some(site);
            first.stood = true;
            tray.ground(p.party(), tag::OTHER, GroundAct::Hand { site, to: p.party() });
        }
        p.ground.works.clear();
        p.ground.pays = 0.0;
        if ruin.holder != p.plan.for_whom && ruin.holder != Party::Nobody {
            if let Some(to) = prices::purse_of(look.books, ruin.holder, p.town) {
                let most = Coin::from_f64(ruin.spent * stands * look.given(&given::RUIN_PRICE));
                tray.book(p.party(), tag::OTHER, BookAct::Pay { from: p.plan.purse, to, most, why: Why::Bought(look.facts.ware(facts::Ware::Ground(facts::GroundKind::Works))) });
                p.spent += most;
            }
        }
        p.plan.why = p.plan.why.clone().with(Arg::Project(ruin.project));
    }

    /// Leaves what was built where it stands and tells whoever wanted it.
    pub(crate) fn leave_standing(&mut self, look: &Look, p: &mut Project, why: Said, tray: &mut Tray) {
        // Ground that nobody has been paid for goes back to those who had it.
        if !p.ground.is_had { p.give_back(look, tray); }
        // Where hardly a stone was laid, the ground is ground again.
        let stands = p.share_done() > 0.02;
        for s in &p.stakes {
            let Some(site) = s.site else { continue };
            if s.grows.is_some() { continue; }
            let act = if stands && !s.for_now {
                GroundAct::Hand { site, to: p.plan.for_whom }
            } else {
                GroundAct::Leave { site, to: (Use::Idle, p.plan.for_whom) }
            };
            tray.ground(p.party(), tag::OTHER, act);
        }
        if let (Some(site), true) = (p.site(), stands) {
            self.ruins.push(Ruin {
                project: p.id,
                site: Some(site),
                what: p.plan.what.clone(),
                town: p.town,
                holder: p.plan.for_whom,
                stages: p.stages.clone(),
                spent: p.spent.to_f64(),
                size: begin::main_part(look, &p.plan.what).map_or(1.0, |m| m.1),
                since: look.day,
            });
        }
        tray.book(p.party(), tag::OTHER, BookAct::PassOn { from: p.party(), to: p.plan.for_whom, home: p.town });
        tray.call(Call::GivenUp { project: p.id, for_whom: p.plan.for_whom, what: p.plan.what.clone(), town: p.town, why });
    }

    /// Ruins that have fallen down are ground again.
    pub(crate) fn clear_ruins(&mut self, look: &Look, tray: &mut Tray) {
        let lasts = look.given(&given::RUIN_YEARS);
        self.ruins.retain(|r| {
            if look.day.years_since(r.since) < lasts { return true; }
            if let Some(site) = r.site { tray.ground(crate::SELF, tag::OTHER, GroundAct::Leave { site, to: (Use::Idle, look.land.sites.get(site).map_or(r.holder, |s| s.holder)) }); }
            false
        });
    }
}
