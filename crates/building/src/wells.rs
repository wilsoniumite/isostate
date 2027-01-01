//! A village sinks its well.
//!
//! Where there is none, somebody of every house goes to the brook with two pails, every day and in every
//! weather. That is hours out of the housework of each home, and once a year the village asks whether a
//! shaft in the middle of it would cost less than they are worth. The parish pays, as it does for its lanes,
//! and the menders see to the rope and the lining.
//!
//! The villages of an old country have had theirs for as long as anybody remembers. A village that has only
//! just begun, and those on new land, have not. Who fetches water from far is on the board
//! ([`board::Board::wells`]) for `people`, whose housework it is.

use crate::{Building, begin, given, links, prices};
use base::*;
use board::{Look, Plan, ProjectWhat, Tray};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Which villages have a well.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Wells {
    /// Those that began before anybody looked have had one for ever, unless it was new land.
    looked: bool,
    pub have: Vec<VillageId>,
    /// Which work was or is to be the well of a village that had none. Such a well has a yard of its own and is there for as long as that; those of old have none.
    sunk: BTreeMap<ProjectId, VillageId>,
}

/// The well, as the facts name it.
pub(crate) fn shaft(all: &facts::Catalogue) -> Option<BuildId> { all.build("well_shaft") }

impl Wells {
    pub fn seen(&self) -> Option<Vec<VillageId>> { self.looked.then(|| self.have.clone()) }
}

impl Building {
    pub(crate) fn mind_wells(&mut self, look: &Look, tray: &mut Tray) {
        if !self.wells.looked {
            self.wells.looked = true;
            // Nobody has dug for anybody on land that was settled yesterday.
            if self.old_country { self.wells.have = look.board.villages_alive().map(|v| v.0).collect(); }
        }
        let today: Vec<VillageId> = look.board.villages_alive().filter(|(_, v)| look.turn(v.key, 365, "is there a well")).map(|v| v.0).collect();
        for id in today {
            self.well_gone(look, id);
            if self.wells.have.binary_search(&id).is_err() { self.sink_a_well(look, tray, id); }
        }
    }

    /// Somebody has bought its yard for his line, or the player has closed it: then they fetch water again.
    fn well_gone(&mut self, look: &Look, village: VillageId) {
        let is_gone = |p: &ProjectId| self.past.get(p).is_some_and(|a| a.site.and_then(|s| look.land.sites.get(s)).is_none_or(|s| s.gone.is_some()));
        let Some(p) = self.wells.sunk.iter().find(|(p, v)| **v == village && is_gone(p)).map(|w| *w.0) else { return };
        self.wells.sunk.remove(&p);
        if let Ok(at) = self.wells.have.binary_search(&village) { self.wells.have.remove(at); }
    }

    fn sink_a_well(&mut self, look: &Look, tray: &mut Tray, id: VillageId) {
        let v = &look.board.villages[id];
        if self.wells.sunk.values().any(|x| *x == id) { return; }
        let (Some(town), Some(build)) = (v.town.filter(|t| prices::stands(look, *t)), shaft(look.facts)) else { return };
        let b = &look.facts.builds[build];
        let homes = v.people as f64 / look.given(&given::IN_A_HOUSE);
        if homes < 1.0 { return; }
        let Some((who, purse)) = links::parish(look, town) else { return };
        // One shaft serves so many houses. It is as deep as wells are here, for nobody knows better.
        let size = (homes / look.given(&given::HOUSES_A_WELL)).clamp(b.sizes[0].max(1.0), b.sizes[1]);
        let hour = prices::common(look, town).map_or(0.0, |c| c.1);
        // An hour at home is worth less than one that somebody pays for.
        let gains = homes * look.given(&cost::FETCHES_HOURS) * rate::YEAR * hour * look.given(&given::HOUR_AT_HOME);
        let years = maths::annuity(cost::patience_of(look, who), look.given(&given::RECKONS));
        if gains <= 0.0 { return; }
        // Close to the middle first: everybody goes there, some of them twice a day.
        let near = |within: f64| begin::plots(look, town, b, size, v.at, within, false, None, who, look.luck(v.key, "where the well is sunk"));
        let Some(place) = [40.0, 80.0, 150.0, 300.0].into_iter().map(near).find(|p| !p.is_empty()) else { return };
        let Some((_, plot)) = place.into_iter().min_by(|a, b| a.1.gate.far(v.at).total_cmp(&b.1.gate.far(v.at)).then(a.1.gate.cmp(&b.1.gate))) else { return };
        let why = Said::new("building.well.saves").with(Arg::Village(id)).with(Arg::Number(homes, Unit::Count));
        let mut plan = Plan { for_whom: who, purse, town, what: ProjectWhat::Public { build, size: size as f32 }, plot: Some(plot), cost: Coin::NONE, a_year: ByYear::of(gains).kept(), own: Coin::NONE, why };
        let Some((cost, upkeep, _)) = begin::whole_cost(look, &plan, &[]) else { return };
        let has = look.books.can_pay(purse).to_f64() * look.given(&given::PARISH_PUTS);
        if (gains - upkeep) * years < cost || has < cost { return; }
        (plan.cost, plan.a_year, plan.own) = (Coin::from_f64(cost), ByYear::of(gains - upkeep).kept(), Coin::from_f64(cost));
        if let Some(p) = self.begin(look, plan, begin::Extra::default(), tray) { self.wells.sunk.insert(p, id); }
    }

    /// It is dug, or was given up.
    pub(crate) fn well_sunk(&mut self, project: ProjectId, stands: bool) {
        let Some(id) = self.wells.sunk.get(&project).copied() else { return };
        if !stands { self.wells.sunk.remove(&project); } else if let Err(at) = self.wells.have.binary_search(&id) { self.wells.have.insert(at, id); }
    }
}
