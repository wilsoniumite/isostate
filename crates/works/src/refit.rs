//! Old walls put to another use (design pages 14 and 15): a mill with offices in it, a
//! warehouse full of shops.
//!
//! What dies first in a works is its trade and not its walls. A spinning mill of 1850 stands for
//! a hundred years after the last spindle has stopped, with five floors, large windows and a
//! place near the middle of the town. So whoever thinks of founding something that needs walls
//! and a roof looks at those that stand empty as well: he pays what is asked for them, clears out
//! what stands there, and builds only what goes inside. The sum is the one of every founder
//! ([`crate::prospect`]), so old walls are taken up where they are cheaper than new ones, and
//! nowhere else.
//!
//! Which parts of a plant are its walls, its floors and its roof follows from what the facts ask
//! for in them (`facts::BuildPart::shell`): there is no list of mills that may become offices. A
//! blast furnace has nothing of the kind, and nobody moves into it.
//!
//! The walls keep their look. The map shows the old mill, with light in its windows.

use crate::Works;
use crate::begin::{Founding, weight};
use crate::demand::Buyers;
use crate::given::*;
use crate::memory::*;
// Also a line on the ground, in `base`. Here it is a plant.
use crate::memory::Line;
use crate::mend;
use crate::prospect::{Eye, Place, Prospect, at_size};
use base::*;
use board::{Happening, Look, Thing, Tray, What, WorksState, indoors_m2};
use facts::BuildKind;

/// Pounds that the walls, floors and roof of a plant cost of its whole bill, for somebody of this
/// patience.
pub(crate) fn shell_costs(look: &Look, town: TownId, build: BuildId, size: f64, patience: f64) -> f64 {
    look.facts.builds[build].parts.iter().filter(|p| p.shell).filter_map(|p| mend::cheapest_to_own(look, town, p, p.grows.at(size), patience)).map(|b| b.coin).sum()
}

/// Works of a town that are for sale and whose walls would do for something else.
fn empty_walls<'a>(all: &'a Works, look: &'a Look, town: TownId, inside: bool) -> impl Iterator<Item = (WorksId, f64)> + 'a {
    all.works_in(town).iter().filter_map(move |id| {
        let w = &all.works[*id];
        let idle = matches!(w.state, WorksState::Cold | WorksState::Derelict) && w.coming.is_empty() && !w.small && !w.shut && w.lode.is_none();
        if !idle || w.for_sale.is_none() || w.site.is_none() { return None; }
        // Nobody opens an office in the fields.
        if inside && look.board.towns.get(town).is_none_or(|t| t.is_out(w.at)) { return None; }
        let m2: f64 = walls_of(w, look).iter().map(|x| indoors_m2(&look.facts.builds[x.build], x.size)).sum();
        (m2 > 0.0).then_some((*id, m2))
    })
}

/// The walls a works would leave behind: those it was put into itself, or else those of its plants.
fn walls_of(w: &Workplace, look: &Look) -> Vec<Walls> {
    if !w.walls.is_empty() { return w.walls.clone(); }
    let stands = |l: &&Line| look.facts.builds[l.build].parts.iter().any(|p| p.shell);
    w.lines.iter().filter(stands).map(|l| Walls { build: l.build, year: l.year, size: l.size }).collect()
}

/// The same thing in walls that stand empty in this town: the best of a few, or None where new
/// ones would do as well, or nobody has any.
pub(crate) fn weigh(eye: &Eye, place: &Place, buyers: &Buyers, recipe: RecipeId, build: BuildId) -> Option<Prospect> {
    let look = eye.look;
    let b = &look.facts.builds[build];
    if place.lode.is_some() || b.kind == BuildKind::Water || !b.parts.iter().any(|p| p.shell) { return None; }
    let one = indoors_m2(b, 1.0);
    if one <= 0.0 { return None; }
    let inside = matches!(b.kind, BuildKind::Shop | BuildKind::Office);
    let (lo, hi) = (b.sizes[0].max(1e-6), b.sizes[1].max(b.sizes[0]).max(1e-6));
    let mut best: Option<Prospect> = None;
    for (id, m2) in empty_walls(eye.all, look, place.town, inside).take(look.given(&PLACES_SEEN) as usize + 1) {
        let w = &eye.all.works[id];
        if m2 < lo * one { continue; }
        let most = hi.min(m2 / one);
        // Kilns, stills and heaps of ore stand in the open: what its walls leave free of the ground has to do for them. A gasworks once moved into three workshops, and had thirty square metres for its holders and its coal.
        let under_roof: f64 = walls_of(w, look).iter().map(|x| look.facts.builds[x.build].floor_m2 * x.size).sum();
        let open = w.site.and_then(|s| look.land.sites.get(s)).map_or(0.0, |s| s.edge.area_m2() - under_roof).max(0.0);
        for part in [1.0, 0.5, 0.25] {
            let size = most * part;
            if size < lo { break; }
            if (b.yard_m2 - b.floor_m2).max(0.0) * size > open { continue; }
            let Some(mut p) = at_size(eye, place, buyers, recipe, build, size, 0.0, &[]) else { continue };
            // The walls are paid for with what is asked for them, ground and all, and with the days
            // it takes to carry out what stands in them.
            let clearing = m2 * look.given(&CLEARS_OUT) * cost::wage(look, place.town, look.facts.trades.iter().find(|t| t.1.usual_for.contains(&facts::Task::Hauling))?.0);
            p.bill = (p.bill - shell_costs(look, place.town, build, size, eye.mind.patience)).max(0.0) + clearing;
            p.ground = w.for_sale?.to_f64().max(crate::market_day::stands_on(look, id, w));
            p.months *= 0.5;
            (p.at, p.buys, p.refits, p.price_now) = (w.at, Some(id), true, buyers.best_today());
            p.weigh_again();
            p.sees_its_hopes(buyers);
            let pays = p.worth > 0.0 && p.own(look) + p.ground * look.given(&LENT) <= eye.could_pay(p.back);
            if pays && best.as_ref().is_none_or(|b| p.worth > b.worth) { best = Some(p); }
        }
    }
    best
}

/// What stood in it is sold, and the rest lies behind it.
fn clear_out(id: WorksId, w: &mut Workplace, walls: Vec<Walls>, look: &Look, tray: &mut Tray) {
    for line in std::mem::take(&mut w.lines) {
        mend::take_down(id, w, &line, true, look, tray);
    }
    w.mends.clear();
    w.walls = walls;
}

impl Works {
    /// Somebody has bought the walls to let rooms in them ([`board::Call::TakeWalls`]).
    pub(crate) fn walls_taken(&mut self, id: WorksId, look: &Look, tray: &mut Tray) {
        let Some(w) = self.works.get_mut(id).filter(|w| matches!(w.state, WorksState::Cold | WorksState::Derelict)) else { return };
        let Some(asked) = w.for_sale.take() else { return };
        let walls = walls_of(w, look);
        clear_out(id, w, walls, look, tray);
        w.homes = true;
        w.change(WorksState::Homes, look.day);
        w.touched = look.day;
        let firm = w.firm;
        tray.tell(Happening {
            day: look.day,
            what: What::WorksSold,
            of: vec![Thing::Works(id), Thing::Town(w.town)],
            at: Some(w.at),
            said: Said::new("works.lived_in").with(Arg::Works(id)).with(Arg::Town(w.town)),
            because: Some(Said::new("works.why.lived_in").with(Arg::Good(w.good))),
            weight: 1.0,
        });
        self.has_back(firm, id, asked, look);
    }

    /// The old works is bought. Its machines go to whoever melts them, the walls stay, and the
    /// builders come for what goes inside.
    pub(crate) fn refit(&mut self, mut b: Founding, had: Coin, from: PurseId, look: &Look, tray: &mut Tray) {
        let id = b.works;
        let w = &mut self.works[id];
        let Some(asked) = w.for_sale.take() else { return };
        let (old, was) = (w.firm, w.good);
        let walls = walls_of(w, look);
        clear_out(id, w, walls, look, tray);
        w.good = b.prospect.good;
        // Of the old works only the walls are left, and what was hoped of it is no concern of the new one.
        w.origin = Some(b.prospect.origin(look.day));
        w.accounts = Accounts::default();
        w.mind = market::Habit { patience: self.firms[b.firm].temper.patience(), ..w.mind };
        w.change(WorksState::Rising, look.day);
        w.touched = look.day;
        let (town, at) = (w.town, w.at);
        let paid = self.pays_for(id, (b.firm, from), asked, had, look, tray);
        self.passes_to(id, b.firm, look);
        tray.tell(Happening {
            day: look.day,
            what: What::WorksSold,
            of: vec![Thing::Works(id), Thing::Firm(b.firm), Thing::Firm(old), Thing::Town(town), Thing::Good(b.prospect.good)],
            at: Some(at),
            said: Said::new("works.refitted").with(Arg::Works(id)).with(Arg::Town(town)).with(Arg::Build(b.prospect.build)),
            because: Some(Said::new("works.why.old_walls").with(Arg::Coin(paid)).with(Arg::Good(was))),
            weight: weight(b.prospect.hands),
        });
        b.prospect.ground = 0.0;
        self.call_builders(b, had - paid, from, look, tray);
    }

    /// A works comes under another firm.
    pub(crate) fn passes_to(&mut self, id: WorksId, firm: FirmId, look: &Look) {
        let old = self.works[id].firm;
        if old == firm { return; }
        self.firms[old].works.retain(|x| *x != id);
        self.firms[old].touched = look.day;
        self.works[id].firm = firm;
        if !self.firms[firm].works.contains(&id) { self.firms[firm].works.push(id); }
        self.firms[firm].touched = look.day;
    }
}
