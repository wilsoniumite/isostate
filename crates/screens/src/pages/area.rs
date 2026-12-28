//! A piece of country that was drawn on the map, as a place of its own: how large it is, who lives and
//! works there, what the ground is used for, and one of these sums over the years.

use super::Ctx;
use super::cards::thing_link;
use super::goods::MONTHS;
use super::timeline::graph;
use crate::act::Act;
use crate::area::{Area, SUMS};
use crate::figures::Points;
use crate::inks;
use crate::later::{Come, Later};
use crate::parts::*;
use base::*;
use board::{Thing, WorksState};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::sync::Arc;
use ui::{El, GraphLine, TextLook};

/// Its lines over the years, worked out on another thread. The old ones stand until the new are there.
#[derive(Default)]
pub(crate) struct Lines(RefCell<Inner>);
#[derive(Default)]
struct Inner { there: Option<(u64, Upto, Arc<Vec<Points>>)>, coming: Option<(u64, Upto, Later<Vec<Points>>)> }
/// How far the record went out of which they were made, and the last month in it that was lived again.
type Upto = [Option<Day>; 2];

impl Lines {
    pub fn waits(&self) -> bool { self.0.borrow().coming.is_some() }
    pub(super) fn get(&self, c: &Ctx, area: &Arc<Area>) -> Option<Arc<Vec<Points>>> {
        let last = [c.record.last(), c.record.last_again()];
        let mut inner = self.0.borrow_mut();
        if let Some((number, to, later)) = &inner.coming {
            let (number, to) = (*number, *to);
            match later.come() {
                Come::NotYet => {}
                Come::Here(lines) => { inner.there = Some((number, to, Arc::new(lines))); inner.coming = None; }
                Come::Never => inner.coming = None,
            }
        }
        let fresh = inner.there.as_ref().is_some_and(|t| t.0 == area.number && t.1 == last);
        if !fresh && inner.coming.is_none() {
            let (area, present, record) = (area.clone(), c.present(), Arc::new(c.record.clone()));
            inner.coming = Some((area.number, last, Later::start(move || area.lines(&present, &record))));
        }
        inner.there.as_ref().filter(|t| t.0 == area.number).map(|t| t.2.clone())
    }
}

/// The sum of which a line is drawn.
pub(crate) fn which(c: &Ctx) -> usize { SUMS.iter().position(|s| s.0 == c.st.put("area.sum")).unwrap_or(0) }

pub(crate) fn page(c: &Ctx) -> El<Act> {
    let Some(area) = &c.run.area else { return column(8.0, vec![heading(c.w("area")), small(c.w("area.none")), tipped(c.w("area.draw"), Act::DrawArea, tip("area.draw"))]) };
    let b = c.board();
    let km2 = area.km2();
    let sums = c.run.worked.area.get(c.number, area.number, || area.sums(&c.present(), c.record, c.day()));
    let mut out = vec![
        row(8.0, vec![fill(title(c.say(&Said::new("area.of").with(Arg::Number(km2, Unit::SquareKm))))), tipped(c.w("area.draw_again"), Act::DrawArea, tip("area.draw")), button(c.w("place.let_go"), Act::LetGoOfArea)]),
    ];
    // What the ground is used for, as one bar.
    let ha = km2 * 100.0;
    let used = [("area.fields", sums[2]), ("area.grass", sums[3]), ("area.woods", sums[4]), ("area.else", (ha - sums[2] - sums[3] - sums[4]).max(0.0))];
    out.push(bar(used.iter().enumerate().map(|(i, (w, n))| (*n, inks::part(i), Some(tip(*w).number(n / ha.max(1e-9), Unit::Share)))).collect(), 12.0));
    let which = which(c);
    for (n, (word, unit)) in SUMS.iter().enumerate() {
        // A click draws its line.
        let name = El::Term { text: c.w(word), look: if n == which { TextLook::Heading } else { TextLook::Body }, tip: tip(*word), act: Some(Act::Put("area.sum".to_string(), word.to_string())) };
        out.push(pair(name, El::Text { text: c.num(if *unit == Unit::Count { sums[n].round() } else { sums[n] }, *unit), look: TextLook::Number }));
    }
    match c.run.worked.area_lines.get(c, area) {
        Some(lines) => {
            let mut g = graph(c, Vec::new(), c.run.span, false);
            g.unit = Some(SUMS[which].1);
            g.lines = vec![GraphLine { name: c.w(SUMS[which].0), points: lines[which].clone(), colour: inks::navy(), dashed: false, faint: false, wide: 2.2 }];
            out.push(El::Graph { graph: g, high: 130.0, pick: Some(|d| Act::ChooseDay(Some(d))) });
        }
        None => out.push(faint(c.w("card.asked"))),
    }

    let mut towns: Vec<(TownId, f64, f64)> = area.towns().filter_map(|(id, share)| Some((id, share, f64::from(b.towns.get(id).filter(|t| t.gone.is_none())?.people) * share))).collect();
    towns.sort_by(|a, b| b.2.total_cmp(&a.2).then(a.0.cmp(&b.0)));
    if !towns.is_empty() {
        out.push(term(c.w("area.towns"), TextLook::Heading, tip("area.towns")));
        out.extend(towns.iter().take(8).map(|(t, share, n)| {
            let people = Arg::Number(n.round(), Unit::Count);
            // One that the line cuts through says how much of it is meant.
            let text = if *share < 0.995 { c.say(&Said::new("area.part_of_town").with(people).with(Arg::Number(*share, Unit::Share))) } else { c.num(n.round(), Unit::Count) };
            pair(thing_link(c, Thing::Town(*t)), small(text))
        }));
    }
    let mut works: Vec<(WorksId, f32)> = b
        .works
        .iter()
        .filter(|(_, w)| !matches!(w.state, WorksState::Gone | WorksState::Rising))
        .filter(|(_, w)| w.site.and_then(|s| c.sight.land.sites.get(s)).is_some_and(|s| area.holds(s.gate)))
        .map(|(id, w)| (id, w.hands))
        .collect();
    works.sort_by(|a, b| b.1.total_cmp(&a.1));
    // What its works make, by what it would fetch in their towns.
    let mut made: BTreeMap<GoodId, f64> = BTreeMap::new();
    for (id, _) in &works {
        let w = &b.works[*id];
        for o in &w.makes {
            let Some(good) = c.facts().recipes.get(o.recipe).map(|r| r.main()) else { continue };
            let price = (w.town.index() < b.wares.rows()).then(|| b.went_for(w.town, c.facts().find.good_ware[good])).flatten().map_or(0.0, |p| p.to_f64());
            *made.entry(good).or_default() += f64::from(o.a_month) * MONTHS * price;
        }
    }
    if !works.is_empty() {
        out.push(term(c.say(&Said::new("area.works").with(Arg::Number(works.len() as f64, Unit::Count))), TextLook::Heading, tip("area.works")));
        out.extend(works.iter().take(8).map(|(w, hands)| pair(thing_link(c, Thing::Works(*w)), small(c.say(&Said::new("street.hands").with(Arg::Number(f64::from(*hands).round(), Unit::Count)))))));
    }
    let mut made: Vec<(GoodId, f64)> = made.into_iter().filter(|m| m.1 > 0.0).collect();
    made.sort_by(|a, b| b.1.total_cmp(&a.1));
    if !made.is_empty() {
        out.push(term(c.w("area.made"), TextLook::Heading, tip("area.made")));
        out.extend(made.iter().take(6).map(|(g, n)| pair(thing_link(c, Thing::Good(*g)), small(c.num(*n, Unit::PoundsAYear)))));
    }
    let beds: Vec<El<Act>> = c.sight.land.beds.iter().filter(|(id, l)| l.heap.is_none() && area.holds(l.edge.middle()) && b.lodes.get(*id).is_some_and(|x| x.found.is_some())).take(8).map(|(id, _)| thing_link(c, Thing::Bed(id))).collect();
    if !beds.is_empty() {
        out.push(term(c.w("tract.below"), TextLook::Heading, tip("area.beds")));
        out.push(column(1.0, beds));
    }
    column(5.0, out)
}
