//! A whole way, and the prices by which a line for one is looked for.
//!
//! The finder tries many thousands of spots, so everything it asks for is worked out once
//! for the town that builds, and each tract, street and site it comes to once.

use crate::Bill;
use crate::bill::{Ladder, bill, months};
use crate::given::{BRIDGE_M, LOCK_M, PLOT_DEEP, ROOM};
use crate::ground::{clearing, dig_m3, field, fill_m3, houses, ready, site};
use crate::page::{self, Page};
use crate::sum::{NEVER, Size};
use crate::town::{Town, with};
use base::geo::Bounds;
use base::*;
use board::Look;
use land::{SiteUse, Use};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;
use std::sync::Arc;
use ways::{LinePlan, LinePrices, PieceWhat};

/// May a court make somebody sell here?
fn may_force(look: &Look, town: TownId) -> bool {
    look.board.effects.to(Some(town), "law.force_sale", None).is_some_and(|x| x >= 1.0)
}

/// Earth, metres, bridges, tunnels, land. For one track or lane. Many put their coin together
/// for a line, so it is built of what is cheapest to own at the usual patience; the finder
/// looks for it at the same prices.
pub(crate) fn way(town: &Town, plan: &LinePlan) -> Option<Bill> {
    let kind = town.facts().way_kinds.get(plan.kind)?;
    if !town.knows(&kind.knows) {
        return None;
    }
    let mut all = ready(town, &plan.work);
    let mut longest = 0.0f64;
    for (build, n) in &kind.metre {
        all.add(&bill(town, *build, n * plan.length_m, 1.0, &town.waiting)?);
    }
    for piece in &plan.pieces {
        let metres = (piece.to_m - piece.from_m).max(1.0) as f64;
        let high = piece.high_m.max(0.0) as f64;
        let over = |build: Option<BuildId>| Ladder::of(town, build?).bill(high, metres, town);
        let one = match piece.what {
            PieceWhat::Level | PieceWhat::Cutting | PieceWhat::Bank | PieceWhat::Ford => continue,
            PieceWhat::Bridge => over(kind.bridge.or(kind.viaduct))?,
            PieceWhat::Viaduct => over(kind.viaduct.or(kind.bridge))?,
            PieceWhat::Tunnel => over(kind.tunnel)?,
            PieceWhat::Lock => bill(town, kind.lock?, locks(&town.look, kind.lock?, high), 1.0, &town.waiting)?,
            PieceWhat::Ferry => bill(town, kind.ferry?, 1.0, 1.0, &town.waiting)?,
        };
        longest = longest.max(one.months);
        all.add(&one);
    }

    // Gangs stand all along the line and work at the same time. What takes longest by
    // itself, a tunnel or a great bridge, may take longer than all of them.
    let hours: f64 = all.hours.iter().map(|h| h.1).sum();
    all.months = months(town, hours, plan.length_m / town.look.given(&ROOM).max(1.0)).max(longest);

    let land = clearing(town, &plan.work, Party::Nobody, may_force(&town.look, town.id))?;
    all.coin += land;
    all.parts.ground += land as f32;
    Some(all)
}

/// How large a lock, or a flight of them, raises a boat so far. The least that is built
/// anywhere raises it a little.
fn locks(look: &Look, lock: BuildId, high: f64) -> f64 {
    let one = look.facts.builds.get(lock).map(|b| b.high_m).filter(|m| *m > 0.0).unwrap_or(look.given(&LOCK_M));
    (high / one.max(0.1)).max(0.4)
}

// ---------------------------------------------------------------- prices for the finder

/// Prices for the line finder, as somebody in this town sees them. What cannot be had here
/// costs without end (`f64::INFINITY`): no line goes that way.
///
/// A crossing is priced by the metre, but for two things that are counted by the one: a
/// lock, which is asked for by the metres it raises, and a ferry with its two landings.
pub struct Prices<'a> {
    pub look: Look<'a>,
    pub town: TownId,
    dig: Vec<f64>,
    fill: f64,
    metre: Vec<f64>,
    over: BTreeMap<BuildId, Over>,
    page: Rc<Arc<Page>>,
    forced: bool,
    fields: RefCell<BTreeMap<TractId, Option<f64>>>,
    streets: RefCell<BTreeMap<StreetId, Option<f64>>>,
    sites: RefCell<BTreeMap<SiteId, Option<f64>>>,
}

enum Over {
    Metre(Ladder),
    /// Pounds for a lock of size 1.
    Lock(f64),
    One(f64),
}

impl<'a> Prices<'a> {
    pub fn new(look: Look<'a>, town: TownId) -> Self {
        let facts = look.facts;
        let (dig, fill, metre, over) = with(&look, town, |t| {
            let one = Size::new(1.0);
            let each = |build: BuildId| {
                let known = t.packed.builds.get(build.index()).is_some_and(|b| t.knows(b.knows.of(&t.packed.ideas)));
                t.raised(build).filter(|_| known).map_or(NEVER, |r| r.coin(&one))
            };
            let dig: Vec<f64> = facts.rocks.ids().map(|r| dig_m3(t, r)).collect();
            let metre: Vec<f64> = facts
                .way_kinds
                .rows()
                .iter()
                .map(|k| if t.knows(&k.knows) { k.metre.iter().map(|(b, n)| each(*b) * n).sum::<f64>() } else { NEVER })
                .collect();
            let mut over = BTreeMap::new();
            for kind in facts.way_kinds.rows() {
                for build in [kind.bridge, kind.viaduct, kind.tunnel].into_iter().flatten() {
                    over.entry(build).or_insert_with(|| Over::Metre(Ladder::of(t, build)));
                }
                if let Some(lock) = kind.lock {
                    over.insert(lock, Over::Lock(each(lock)));
                }
                if let Some(ferry) = kind.ferry {
                    over.insert(ferry, Over::One(each(ferry)));
                }
            }
            (dig, fill_m3(t), metre, over)
        });
        Prices {
            look,
            town,
            dig,
            fill,
            metre,
            over,
            page: page::of(&look),
            forced: may_force(&look, town),
            fields: RefCell::default(),
            streets: RefCell::default(),
            sites: RefCell::default(),
        }
    }

    /// Looks a price up, or works it out the first time.
    fn once<I: Id>(&self, list: &RefCell<BTreeMap<I, Option<f64>>>, id: I, work_out: impl FnOnce(&Town) -> Option<f64>) -> Option<f64> {
        if let Some(known) = list.borrow().get(&id) {
            return *known;
        }
        let found = work_out(&Town::new(&self.look, self.town, &self.page));
        list.borrow_mut().insert(id, found);
        found
    }
}

impl LinePrices for Prices<'_> {
    fn dig(&self, rock: RockId) -> f64 {
        self.dig.get(rock.index()).copied().unwrap_or(self.fill)
    }

    fn fill(&self) -> f64 {
        self.fill
    }

    fn metre(&self, kind: WayKindId) -> f64 {
        self.metre.get(kind.index()).copied().unwrap_or(NEVER)
    }

    fn crossing(&self, build: BuildId, high_m: f64) -> f64 {
        match self.over.get(&build) {
            None => NEVER,
            Some(Over::Metre(ladder)) => ladder.at(if high_m > 0.0 { high_m } else { self.look.given(&BRIDGE_M) }),
            Some(Over::Lock(each)) => each * locks(&self.look, build, high_m),
            Some(Over::One(each)) => *each,
        }
    }

    fn ground(&self, at: Spot) -> Option<f64> {
        let land = self.look.land;
        let tract = land.tract_at(at)?;
        // Walls first: whatever has an outline stands where it stands.
        let here = Bounds { lo: at, hi: at };
        for id in land.sites_in(&here, self.look.day) {
            let s = &land.sites[id];
            // Two ways may cross.
            if matches!(s.what, SiteUse::Way(_)) || !s.edge.holds(at) {
                continue;
            }
            return self.once(&self.sites, id, |t| Some(site(t, id, self.forced)? / s.edge.area_m2().max(1.0)));
        }
        let deep = self.look.given(&PLOT_DEEP);
        let near = here.grown(deep);
        for id in land.streets_in(&near, self.look.day) {
            let s = &land.streets[id];
            let houses_there: u32 = s.houses.iter().map(|h| h.count).sum();
            if houses_there == 0 || s.line.nearest(at).is_none_or(|n| n.2 > deep) {
                continue;
            }
            // Houses stand on both sides and are not everywhere, so a line that comes
            // through pays for as many as stand on so much ground in the mean.
            let plots_m2 = (s.front_m as f64 * deep).max(1.0);
            return self.once(&self.streets, id, |t| Some(houses(t, id, houses_there as f64, self.forced)? / plots_m2));
        }
        self.once(&self.fields, tract, |t| {
            let tract_ = &land.tracts[tract];
            let mut all = 0.0;
            for held in tract_.held.iter().filter(|h| h.holder != Party::Nobody) {
                if matches!(held.what, Use::Site | Use::Way | Use::Water | Use::Town) {
                    continue;
                }
                all += field(t, tract, held.what, self.forced)? * held.m2 as f64;
            }
            Some(all / tract_.area_m2.max(1) as f64)
        })
    }
}
