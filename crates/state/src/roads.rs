//! Roads that belong to nobody: which town minds them, and what mending them takes (design
//! pages 8 and 12).
//!
//! `building` lays roads and betters them, with coin from a company, a parish or the county
//! as the law has it, and its menders come to whoever owns one. The old roads have no owner,
//! so no mender calls. Those are the road menders' of the council.
//!
//! A road is mended where those who use it gain more than the work costs. So a busy road
//! stays sound, and a lane that nobody drives any more grows over.

use crate::given::*;
use base::*;
use board::Look;
use facts::{Medium, WayKind};
use serde::{Deserialize, Serialize};
use ways::Link;

/// Of the towns that have a council the nearest to each link, for a post has nobody who could mend a road. Found when a link is new, and looked at again
/// once a year, a few each day, because towns come and go. None where no council is within two days with a cart: there is nobody who upholds its laws there either
/// ([`crate::order`]), and the first council on new land would pay for the roads of the whole country.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Minders {
    of: Table<LinkId, Option<TownId>>,
    /// Roads that have to be looked at again in the morning: their town has ended, or some council has come or gone.
    left: Vec<LinkId>,
}

/// `minds` says which towns have a council.
fn nearest(look: &Look, link: LinkId, minds: &dyn Fn(TownId) -> bool) -> Option<TownId> {
    let link = &look.ways.links[link];
    let at = link.line.at(link.length_m / 2.0).map(|s| s.0).or(link.line.0.first().copied())?;
    look.board.nearest_town(at, minds).filter(|t| look.board.towns[*t].middle.far(at) <= look.given(&cost::given::FAR_KM) * 1000.0)
}

impl Minders {
    /// The roads of a town that has ended go to the next one on the morning after ([`Self::today`]), and do not wait for their
    /// day in the year. Not at once: last night's board still has every other town that ends today, and the first of two would
    /// hand its roads to the second after that one had handed over its own.
    pub fn town_ends(&mut self, town: TownId) {
        for (id, of) in self.of.iter_mut().filter(|(_, of)| **of == Some(town)) {
            *of = None;
            self.left.push(id);
        }
    }

    /// Some town has a council since today, or has none any more.
    pub fn look_again(&mut self) { self.left = self.of.iter().map(|x| x.0).collect(); }

    pub fn today(&mut self, look: &Look, minds: &dyn Fn(TownId) -> bool) {
        for id in (self.of.len()..look.ways.links.len()).map(LinkId::new) { self.of.add(nearest(look, id, minds)); }
        let at = look.day.of_year() as usize;
        let turn = (at..self.of.len()).step_by(calendar::DAYS_IN_YEAR as usize).map(LinkId::new);
        for id in std::mem::take(&mut self.left).into_iter().chain(turn) {
            if look.ways.links[id].closed.is_none() { self.of[id] = nearest(look, id, minds); }
        }
    }

    /// Standing roads in a town's care.
    fn minded<'a>(&'a self, look: &'a Look, town: TownId) -> impl Iterator<Item = (LinkId, &'a Link)> + 'a {
        self.of.iter().filter(move |(_, t)| **t == Some(town)).filter_map(move |(id, _)| {
            let l = look.ways.links.get(id)?;
            let ours = l.owner == Party::Nobody;
            let road = look.facts.way_kinds.get(l.kind).is_some_and(|k| k.medium == Medium::Road);
            (l.closed.is_none() && ours && road).then_some((id, l))
        })
    }
}

/// Pounds a year that all who use a link pay to be carried over it.
fn carriage(look: &Look, l: &Link, kind: WayKindId) -> f64 {
    let Some(r) = look.board.rates.by_kind.get(kind) else { return 0.0 };
    let [tonnes, people] = l.a_day();
    (tonnes * r.tonne_km + people * r.person_km) * l.length_m / 1000.0 * rate::YEAR
}

/// Hours of each trade in a metre of a way when it is new.
fn hours_a_metre(look: &Look, kind: &WayKind) -> Vec<(TradeId, f64)> {
    let mut out: Vec<(TradeId, f64)> = Vec::new();
    for (b, n) in &kind.metre {
        for h in &look.facts.builds[*b].hours {
            match out.iter_mut().find(|o| o.0 == h.trade) {
                Some(o) => o.1 += h.hours * n,
                None => out.push((h.trade, h.hours * n)),
            }
        }
    }
    out
}

/// What it takes to keep a town's roads: which to mend by how much in a month, and the
/// hours of each trade in a month.
#[derive(Clone, Debug, Default)]
pub(crate) struct Mending { pub links: Vec<(LinkId, f64)>, pub hours: Vec<(TradeId, f64)> }

pub(crate) fn mending(minders: &Minders, look: &Look, town: TownId) -> Mending {
    let mut out = Mending::default();
    for (id, l) in minders.minded(look, town) {
        let worn = (1.0 - l.sound as f64).clamp(0.0, 1.0);
        if worn <= 0.0 { continue; }
        // A twelfth of the damage each month: the worst roads get the most work.
        let by = worn / 12.0;
        let hours = hours_a_metre(look, &look.facts.way_kinds[l.kind]);
        let costs: f64 = hours.iter().map(|(t, h)| h * cost::wage(look, town, *t)).sum::<f64>() * l.length_m * worn;
        if carriage(look, l, l.kind) * look.given(&ROAD_RUIN) * worn <= costs { continue; }
        out.links.push((id, by));
        for (t, h) in hours {
            let h = h * l.length_m * by;
            match out.hours.iter_mut().find(|o| o.0 == t) {
                Some(o) => o.1 += h,
                None => out.hours.push((t, h)),
            }
        }
    }
    out
}
