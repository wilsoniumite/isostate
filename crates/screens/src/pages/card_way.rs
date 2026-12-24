//! The card of a road, a canal or a railway: from town to town as one thing, with its two ends, who
//! built it and for how much, what passes each way, and what it saves against the way that would be
//! taken if it were not there. What is to be said of the one stretch that was clicked stands at the foot.

use super::cards::{head, thing_link};
use super::goods::MONTHS;
use super::{Ctx, tips};
use crate::act::Act;
use crate::figures;
use crate::inks;
use crate::later::Later;
use crate::naming::{party, thing_of_party};
use crate::parts::*;
use crate::through::{self, Saving, Through};
use base::*;
use board::{Thing, What};
use record::{At, MeasureId};
use std::cell::RefCell;
use std::collections::BTreeMap;
use ui::{El, TextLook};

/// What a way saves, reckoned on another thread. While the years run the last answer stands until the
/// next is there.
#[derive(Default)]
pub(crate) struct Reckoned(RefCell<Inner>);
#[derive(Default)]
struct Inner { of: Option<(u64, LinkId)>, coming: Option<(u64, LinkId, Later<Option<Saving>>)>, there: Option<(LinkId, Option<Saving>)> }

impl Reckoned {
    pub fn waits(&self) -> bool { self.0.borrow().coming.is_some() }
    fn get(&self, c: &Ctx, link: LinkId) -> Option<Option<Saving>> {
        let mut inner = self.0.borrow_mut();
        if let Some((number, of, later)) = &inner.coming {
            let (number, of) = (*number, *of);
            match later.come() {
                crate::later::Come::NotYet => {}
                crate::later::Come::Here(it) => { inner.there = Some((of, it)); inner.of = Some((number, of)); inner.coming = None; }
                crate::later::Come::Never => { inner.there = Some((of, None)); inner.of = Some((number, of)); inner.coming = None; }
            }
        }
        if inner.coming.is_none() && inner.of != Some((c.number, link)) {
            let sight = c.sight.clone();
            inner.coming = Some((c.number, link, Later::start(move || through::through(&sight, link).and_then(|t| through::saving(&sight, &t)))));
        }
        inner.there.filter(|t| t.0 == link).map(|t| t.1)
    }
}

/// Who laid or bettered a part of a way, when, and what it came to.
struct Work { day: Day, link: LinkId, by: Option<Thing>, coin: Option<Coin>, what: What }

/// The works that a way came from, as they were told when they were done. A work of several links is told
/// of the first of them alone, so whatever was opened with it on the same day came with it.
fn works(c: &Ctx, t: &Through) -> Vec<Work> {
    let so_far = c.so_far();
    let links = &c.sight.ways.links;
    let mut out: Vec<Work> = Vec::new();
    for (link, _) in &t.run {
        let Some(l) = links.get(*link) else { continue };
        let days = l.was.iter().map(|w| w.0).chain([l.opened]).filter(|d| *d > c.run.game.beginning.first_day());
        let mut told: Vec<&board::Happening> = so_far.about(Thing::Link(*link));
        for day in days { told.extend(so_far.between(day - 1, day)); }
        for h in told.into_iter().filter(|h| matches!(h.what, What::WayOpened | What::WayBettered)) {
            let Some(of) = h.of.iter().find_map(|t| if let Thing::Link(l) = t { Some(*l) } else { None }) else { continue };
            if !t.run.iter().any(|l| l.0 == of) || out.iter().any(|w| w.day == h.day && w.link == of) { continue; }
            // The company stands last, behind the building of it, which is over.
            let mut projects = h.of.iter().filter(|t| matches!(t, Thing::Project(_)));
            let _ = projects.next();
            let coin = h.said.args.iter().find_map(|a| if let Arg::Coin(x) = a { Some(*x) } else { None });
            // Where there was none, a council or the state had it laid, and it is theirs.
            let by = projects.next().copied().or_else(|| coin.filter(|c| c.0 > 0).and_then(|_| links.get(of)).and_then(|l| thing_of_party(l.owner)));
            out.push(Work { day: h.day, link: of, by, coin, what: h.what });
        }
    }
    out.sort_by_key(|w| w.day);
    out
}

pub(crate) fn whole(c: &Ctx, id: LinkId, out: &mut Vec<El<Act>>) -> bool {
    let Some(t) = through::through(c.sight, id).filter(|t| t.run.len() > 1 || t.km > 1.0) else { return false };
    let ways = &c.sight.ways;
    let links: Vec<(LinkId, bool, &ways::Link)> = t.run.iter().filter_map(|(l, forth)| Some((*l, *forth, ways.links.get(*l)?))).collect();
    out.push(head(c, Thing::Link(id), vec![thing_link(c, Thing::Town(t.towns[0])), faint("›"), thing_link(c, Thing::Town(t.towns[1]))]));
    out.push(pair(term(c.w("way.length"), TextLook::Body, tip("way.length")), El::Text { text: c.num(t.km, Unit::Kilometres), look: TextLook::Number }));
    // Of what it is made, where that is more than one kind.
    let mut kinds: BTreeMap<WayKindId, f64> = BTreeMap::new();
    for (l, _, x) in &links { *kinds.entry(ways.kind_on(*l, c.day()).unwrap_or(x.kind)).or_default() += x.length_m / 1000.0; }
    let mut kinds: Vec<(WayKindId, f64)> = kinds.into_iter().collect();
    kinds.sort_by(|a, b| b.1.total_cmp(&a.1));
    if kinds.len() > 1 { out.push(bar(kinds.iter().enumerate().map(|(i, k)| (k.1, inks::part(i), Some(tip("kind.way_kind").title(Arg::WayKind(k.0)).number(k.1, Unit::Kilometres)))).collect(), 8.0)); }
    out.extend(kinds.iter().take(4).map(|(k, km)| pair(thing_link(c, Thing::WayKind(*k)), small(c.num(*km, Unit::Kilometres)))));

    // When, by whom and for how much.
    let old: f64 = links.iter().filter(|l| l.2.opened <= c.run.game.beginning.first_day()).map(|l| l.2.length_m / 1000.0).sum();
    let (first, last) = (links.iter().map(|l| l.2.opened).min().unwrap_or_default(), links.iter().map(|l| l.2.opened).max().unwrap_or_default());
    let years = if first.year() == last.year() { first.year().to_string() } else { c.say(&Said::new("way.from_to").with(Arg::Year(first.year())).with(Arg::Year(last.year()))) };
    out.push(pair(term(c.w("way.opened"), TextLook::Body, tip("way.opened")), body(if old >= t.km * 0.999 { c.w("way.of_old") } else { years })));
    let built = works(c, &t);
    if !built.is_empty() {
        let all: f64 = built.iter().filter_map(|w| w.coin).map(|x| x.to_f64()).sum();
        let mut about = tip("way.cost");
        for w in built.iter().filter(|w| w.coin.is_some()).take(8) { about = about.part(Word::from(w.day.year().to_string()), w.coin.map_or(0.0, |x| x.to_f64()), Unit::Pounds); }
        // What the player's hand put there cost nobody anything.
        let cost = if all > 0.0 { El::Text { text: c.num(all, Unit::Pounds), look: TextLook::Number } } else { small(c.w("way.by_hand")) };
        out.push(pair(term(c.w("way.cost"), TextLook::Body, about), cost));
        let mut by: Vec<Thing> = Vec::new();
        for b in built.iter().filter_map(|w| w.by) { if !by.contains(&b) { by.push(b); } }
        out.extend(by.iter().take(3).map(|b| pair(small(c.w("way.builder")), thing_link(c, *b))));
        out.extend(built.iter().rev().take(3).map(|w| row(8.0, vec![
            El::Link { text: w.day.year().to_string(), kind: ui::LinkKind::Term, act: Act::ChooseDay(Some(w.day)), tip: Some(tip("card.to_year")) },
            faint(c.w(if w.what == What::WayBettered { "way.bettered_here" } else { "way.opened_here" })),
        ])));
    }
    // Whose it is, by how much of it each has.
    let mut owners: Vec<(Party, f64)> = Vec::new();
    for (_, _, x) in &links {
        match owners.iter_mut().find(|o| o.0 == x.owner) { Some(o) => o.1 += x.length_m / 1000.0, None => owners.push((x.owner, x.length_m / 1000.0)) }
    }
    owners.sort_by(|a, b| b.1.total_cmp(&a.1));
    let many = owners.len() > 1;
    out.extend(owners.iter().take(3).map(|(o, km)| pair(small(c.w("way.owner")), row(8.0, vec![thing_of_party(*o).map_or_else(|| small(c.say(&party(*o))), |t| thing_link(c, t)), if many { small(c.num(*km, Unit::Kilometres)) } else { El::Nothing }]))));

    // What passes each way: over the mean of its length, for carts join it and leave it all along.
    let whole_m: f64 = links.iter().map(|l| l.2.length_m).sum::<f64>().max(1.0);
    let mean = |of: &dyn Fn(&ways::Link, usize) -> f32, toward_last: bool| links.iter().map(|(_, forth, x)| f64::from(of(x, usize::from(*forth != toward_last))) * x.length_m).sum::<f64>() / whole_m;
    let days = f64::from(calendar::DAYS_IN_YEAR);
    let mut tonnes = 0.0;
    for (to, toward_last) in [(t.towns[1], true), (t.towns[0], false)] {
        let (load, people) = (mean(&|x, n| x.tonnes[n], toward_last) * days, mean(&|x, n| x.people[n], toward_last));
        tonnes += load;
        out.push(pair(
            row(6.0, vec![term(c.w("way.toward"), TextLook::Body, tip("way.toward")), thing_link(c, Thing::Town(to))]),
            small(c.say(&Said::new("way.passes").with(Arg::Number(load, Unit::Tonnes)).with(Arg::Number(people.round(), Unit::Count)))),
        ));
    }
    if let Some((busiest, full)) = links.iter().map(|l| (l.0, ways.full_by(l.0, &c.board().rates))).max_by(|a, b| a.1.total_cmp(&b.1)) {
        out.push(pair(term(c.w("way.fullest"), TextLook::Body, tip("way.fullest").figure(c.figure(figures::FULL, At::Link(busiest)))), row(6.0, vec![wide(90.0, gauge(full, if full > 0.9 { inks::falls() } else { inks::navy() }, 7.0)), small(c.num(full, Unit::Share))])));
    }
    // Its traffic over the years, all its links together.
    if let Some(id) = MeasureId::of("traffic") {
        let list: Vec<record::Figure> = links.iter().map(|l| record::Figure { measure: id, at: At::Link(l.0) }).collect();
        let n = list.len().max(1) as f32;
        let points = c.record.sum_line(&list).into_iter().map(|(d, v)| (d, v.map(|v| v / n))).collect::<Vec<_>>();
        if points.iter().filter(|p| p.1.is_some()).count() > 1 {
            let mut g = super::timeline::graph(c, Vec::new(), c.run.span, false);
            g.unit = Some(Unit::Tonnes);
            g.lines = vec![ui::GraphLine { name: c.w("measure.traffic"), points, colour: inks::navy(), dashed: false, faint: false, wide: 2.0 }];
            out.push(El::Graph { graph: g, high: 84.0, pick: Some(|d| Act::ChooseDay(Some(d))) });
        }
    }

    // What it saves against the way that would be taken without it.
    match c.run.worked.saving.get(c, id) {
        None => out.push(pair(term(c.w("way.saves"), TextLook::Body, tip("way.saves")), faint(c.w("card.asked")))),
        Some(Some(s)) if s.without > s.with => {
            let about = tip("way.saves").part("way.saves.here", s.with, Unit::Pounds).part("way.saves.without", s.without, Unit::Pounds).part("way.saves.hours", s.hours[0], Unit::Hours).part("way.saves.hours_without", s.hours[1], Unit::Hours);
            out.push(pair(term(c.w("way.saves"), TextLook::Body, about), El::Text { text: c.num((s.without - s.with) * tonnes, Unit::PoundsAYear), look: TextLook::Number }));
            out.push(small(c.say(&Said::new("way.saves.each").with(Arg::Number(s.with, Unit::Pounds)).with(Arg::Number(s.without, Unit::Pounds)).with(Arg::Number(s.km[1], Unit::Kilometres)))));
        }
        Some(Some(_)) => out.push(pair(term(c.w("way.saves"), TextLook::Body, tip("way.saves")), small(c.w("way.saves.nothing")))),
        Some(None) => {}
    }

    // Whatever stands on it, counted over all of it.
    let mut pieces = Vec::new();
    for (what, word) in super::card_places::PIECES {
        let all: Vec<&ways::Piece> = links.iter().flat_map(|l| &l.2.pieces).filter(|p| p.what == what).collect();
        if all.is_empty() || matches!(what, ways::PieceWhat::Cutting | ways::PieceWhat::Bank) { continue; }
        let long: f64 = all.iter().map(|p| f64::from(p.to_m - p.from_m)).sum();
        pieces.push(pair(term(c.w(word), TextLook::Small, tip(word)), small(c.say(&Said::new("way.piece.so_many").with(Arg::Number(all.len() as f64, Unit::Count)).with(Arg::Number(long, Unit::Metres))))));
    }
    if !pieces.is_empty() { out.push(column(2.0, pieces)); }
    out.push(loads(c, &t));
    true
}

/// The goods that go over any part of it, by the tonnes and kilometres that each has on it.
fn loads(c: &Ctx, t: &Through) -> El<Act> {
    let b = c.board();
    let mut on: BTreeMap<LinkId, f64> = BTreeMap::new();
    for (l, _) in &t.run { if let Some(x) = c.sight.ways.links.get(*l) { on.insert(*l, x.length_m); } }
    let mut goods: BTreeMap<GoodId, f64> = BTreeMap::new();
    for f in &b.flows {
        let Some(route) = b.routes.get(f.from).and_then(|r| r.loads.get(f.to)).and_then(|r| r.as_ref()) else { continue };
        let along: f64 = route.links.iter().filter_map(|l| on.get(&l.0)).sum();
        if along > 0.0 { *goods.entry(f.good).or_default() += f.a_month.to_f64() * MONTHS * c.facts().goods[f.good].weight_t * along; }
    }
    let whole: f64 = goods.values().sum();
    if whole <= 0.0 { return El::Nothing; }
    let mut goods: Vec<_> = goods.into_iter().collect();
    goods.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    let mut out = vec![term(c.w("way.carries"), TextLook::Heading, tip("way.carries"))];
    out.push(bar(goods.iter().take(8).enumerate().map(|(i, (g, n))| (*n, inks::part(i), Some(tips::good(c, *g)))).collect(), 9.0));
    out.extend(goods.iter().take(6).map(|(g, n)| pair(thing_link(c, Thing::Good(*g)), small(c.num(n / whole, Unit::Share)))));
    column(2.0, out)
}

/// The links that are marked on the map with the one that was clicked.
pub(crate) fn marked(sight: &record::Sight, id: LinkId) -> Vec<LinkId> { through::through(sight, id).map_or(vec![id], |t| t.run.iter().map(|l| l.0).collect()) }
