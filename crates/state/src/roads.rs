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

/// The town that lies nearest to each link. Found when a link is new, and looked at again
/// once a year, a few each day, because towns come and go.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Minders { of: Table<LinkId, Option<TownId>> }

fn nearest(look: &Look, link: LinkId, will_do: impl Fn(TownId) -> bool) -> Option<TownId> {
    let link = &look.ways.links[link];
    look.board.nearest_town(link.line.at(link.length_m / 2.0).map(|s| s.0).or(link.line.0.first().copied())?, will_do)
}

impl Minders {
    /// The roads of a town that has ended have no minder until each is asked for again, which is within the year
    /// ([`Self::today`]), and until then nobody mends them.
    ///
    /// They are not handed to the nearest town on the day itself. Where the player ends two towns at once, or a town
    /// ends on the day another does, last night's board still has the other one, so the first would hand its roads to a
    /// town that is going too, and that one has had its turn already: 247 of 1250 roads then stood in the name of a town
    /// that was gone a month before (`iso-run check --only dead`).
    pub fn town_ends(&mut self, town: TownId) {
        for (_, of) in self.of.iter_mut().filter(|(_, of)| **of == Some(town)) { *of = None; }
    }

    pub fn today(&mut self, look: &Look) {
        for id in (self.of.len()..look.ways.links.len()).map(LinkId::new) { self.of.add(nearest(look, id, |_| true)); }
        let at = look.day.of_year() as usize;
        for id in (at..self.of.len()).step_by(calendar::DAYS_IN_YEAR as usize).map(LinkId::new) {
            if look.ways.links[id].closed.is_none() { self.of[id] = nearest(look, id, |_| true); }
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
