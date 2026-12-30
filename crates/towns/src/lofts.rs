//! Homes in old walls (design page 15: mills turned into flats).
//!
//! A works that has died leaves floors, stairs and large windows, often close to the middle of a
//! town where rooms are dear. Whoever has coin for a house (`purses`) knows those that stand
//! empty in his town and reckons with them as with any plot: what would the rooms in it let for, and
//! what would it take? The walls are there already, so partitions, windows, stoves and pipes are
//! all there is to pay for, and what the owner wants for them. Founders ask the same for shops and
//! offices (`works::refit`), and whoever comes first has it.
//!
//! The rooms are let like those of any row of houses, and are entered in the nearest street. The
//! walls stay where they stand, with the works that they were.

use crate::given::*;
use crate::homes::{self, Home};
use crate::streets::Ground;
use crate::Towns;
use base::geo::Bounds;
use base::*;
use board::{Look, WorksState, indoors_m2};
use facts::BuildKind;

/// Walls that somebody could live in: what their owner asks for them, the street into which the doors open, and the flats that fit in as if they were houses on ground that costs nothing.
#[derive(Clone)]
pub(crate) struct OldWalls { pub works: WorksId, pub firm: FirmId, pub asked: f64, pub street: StreetId, pub flat: Home, pub ground: Ground }

/// The one way of living in walls that were made for something else, if the facts have it and it
/// can be had here.
fn flats(look: &Look, town: TownId) -> Option<(BuildId, cost::Bill)> {
    let known = |b: &facts::Build| b.knows.iter().all(|i| homes::knows(look, town, *i));
    look.facts.builds.iter().filter(|(_, b)| b.within && b.kind == BuildKind::Home && b.rooms > 0.0 && known(b)).filter_map(|(id, _)| Some((id, cost::build(look, town, id, 1.0)?))).min_by(|a, b| a.1.coin.total_cmp(&b.1.coin).then(a.0.cmp(&b.0)))
}

impl Towns {
    /// Works that have been lit again since somebody wanted to sell their walls, or are gone, are for sale no more.
    pub(crate) fn walls_for_sale(&mut self, look: &Look) {
        self.old_works.retain(|id, _| look.board.works.get(*id).is_some_and(|w| matches!(w.state, WorksState::Cold | WorksState::Derelict)));
    }

    /// Old works that stand empty in a town and are for sale.
    pub(crate) fn old_walls(&self, look: &Look, town: TownId) -> Vec<OldWalls> {
        let left = |id: WorksId| { let w = &look.board.works[id]; w.town == town && look.day.years_since(w.since) >= look.given(&LEFT_COLD) };
        let mut all = self.old_works.iter().filter(|w| left(*w.0)).peekable();
        if all.peek().is_none() { return Vec::new(); }
        let Some((build, bill)) = flats(look, town) else { return Vec::new() };
        all.filter_map(|(id, asked)| self.lofts(look, *id, asked.to_f64(), build, &bill)).collect()
    }

    fn lofts(&self, look: &Look, id: WorksId, asked: f64, build: BuildId, bill: &cost::Bill) -> Option<OldWalls> {
        let w = &look.board.works[id];
        let t = self.towns.get(w.town)?;
        let site = w.site.and_then(|s| look.land.sites.get(s)).filter(|s| s.gone.is_none())?;
        // Far out in the fields it stands for itself.
        if t.is_out(site.gate) || w.lode.is_some() { return None; }
        let has_walls = |b: &facts::Build| b.parts.iter().any(|p| p.shell);
        let walls = if w.walls.is_empty() { &w.parts } else { &w.walls };
        let m2: f64 = walls.iter().map(|p| (&look.facts.builds[p.0], p.2 as f64)).filter(|p| has_walls(p.0)).map(|p| indoors_m2(p.0, p.1)).sum();
        let b = &look.facts.builds[build];
        let fits = (m2 / (b.floor_m2 * (1.0 + look.given(&STAIRS)))).floor();
        if fits < 1.0 { return None; }
        let near = |s: &StreetId| look.land.streets.get(*s).filter(|s| s.gone.is_none()).and_then(|s| s.line.nearest(site.gate)).map(|n| n.2);
        let of_the_town = |s: &StreetId| self.streets.get(*s).and_then(|a| a.as_ref()).is_some_and(|a| a.village.is_none() && a.town == w.town);
        // Only of those round about. To ask every street of a town how far off it runs took a third of all that its builders think of on a day.
        let next_door = look.given(&NEXT_DOOR_M);
        let round = look.land.streets_in(&Bounds::of(&[site.gate]).grown(next_door), look.day);
        let (street, _) = round.into_iter().filter(of_the_town).filter_map(|s| Some((s, near(&s)?))).filter(|s| s.1 < next_door).min_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)))?;
        // A room there is let as the usual one, and each flat takes a metre of a front that is as long as there are flats.
        let flat = Home {
            build, storeys: b.storeys[0].max(1) as u8, rooms: b.rooms as f32, plot_m2: 0.0, floor_m2: b.floor_m2 as f32, cost: bill.coin as f32, keep: bill.upkeep as f32, warm: t.usual_warm,
            years: look.given(&OLD_WALLS) as f32, months: b.months as f32, steepest: 0.0, wall: None, front_m: 1.0,
        };
        let ground = Ground { slope: 0.0, digs: 0.0, saves: t.usual_saves as f64, shops: 0.0, free_m: fits, deep_m: f64::INFINITY, price_m2: 0.0, clears: 0.0, lane: false };
        Some(OldWalls { works: id, firm: w.firm, asked, street, flat, ground })
    }
}
