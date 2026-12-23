//! What there is to say about a town and about a street, beyond what the board says.

use crate::Towns;
use crate::given::*;
use crate::homes;
use crate::today::Today;
use base::*;
use board::{Block, Card, Fact, Look, Thing, Value};
use land::StreetPlan;
use std::collections::BTreeMap;

pub(crate) fn card(me: &Towns, look: &Look, thing: Thing) -> Option<Card> {
    let blocks = match thing {
        Thing::Town(id) => town(me, look, id)?,
        Thing::Street(id) => street(me, look, id)?,
        _ => return None,
    };
    Some(Card { of: thing, blocks })
}

fn fact(term: &'static str, value: Value) -> Block { Block::Fact(Fact { term: term.into(), value, parts: Vec::new(), measure: None }) }
fn number(term: &'static str, n: f64, unit: Unit) -> Block { fact(term, Value::Number(n, unit)) }

fn town(me: &Towns, look: &Look, id: TownId) -> Option<Vec<Block>> {
    let t = me.towns.get(id)?;
    let mut out = vec![Block::Heading("towns.card.place".into())];
    out.push(number("towns.card.founded", t.founded.year() as f64, Unit::Year));
    out.push(fact("towns.card.why", Value::Said(t.why.clone())));
    if let Some(d) = t.gone {
        out.push(number("towns.card.gone", d.year() as f64, Unit::Year));
        out.extend(t.into.map(|i| fact("towns.card.into", Value::Thing(Thing::Town(i)))));
    }
    out.push(Block::Fact(Fact {
        term: "towns.card.people".into(),
        value: Value::Number(t.people as f64, Unit::Count),
        parts: vec![
            ("towns.card.people.town".into(), t.own() as f64),
            ("towns.card.people.land".into(), t.country as f64),
        ],
        measure: None,
    }));
    if t.most.0 > t.people {
        out.push(fact("towns.card.most", Value::Said(Said::new("towns.card.most.when").with(Arg::Number(t.most.0 as f64, Unit::Count)).with(Arg::Year(t.most.1.year())))));
    }
    if !t.stands() {
        out.push(Block::Story);
        return Some(out);
    }

    // Is the market worth its keep, as it asks itself once a year
    let today = Today::of(me, look);
    if let Some((w, hour)) = me.worth_its_keep(look, &today, id).zip(today.hour(look, id)) {
        // Hours are what is weighed. On the card they stand at what an hour is paid here.
        let (saves, keep) = (w.saves * hour, w.keep(t.what) * hour);
        out.push(Block::Heading("towns.card.market".into()));
        out.push(number("towns.card.area", t.area_m2 as f64 / 1.0e6, Unit::SquareKm));
        out.push(Block::Sum {
            term: "towns.card.worth".into(),
            lines: vec![("towns.card.saves".into(), saves), ("towns.card.keep".into(), -keep), ("towns.card.over".into(), saves - keep)],
            beside: None,
            unit: Unit::PoundsAYear,
        });
        if let Some(d) = t.poor_since { out.push(number("towns.card.poor_since", d.year() as f64, Unit::Year)); }
    }

    out.push(Block::Heading("towns.card.ground".into()));
    // By the hectare: a square metre is worth fractions of a penny.
    let c = &t.curve;
    out.push(number("towns.card.ground.middle", c.middle() * 10_000.0, Unit::PoundsAHectare));
    out.push(number("towns.card.ground.edge", c.edge() * 10_000.0, Unit::PoundsAHectare));
    out.push(number("towns.card.nearness", c.far as f64, Unit::PoundsAYear));
    let rate = today.rate(look, id);
    let inner = |h: &&homes::Home| (c.edge_room as f64 + c.far as f64 - h.a_year(rate)) * h.rooms as f64 / h.plot_m2 as f64;
    if let Some(h) = t.homes.iter().max_by(|a, b| inner(a).total_cmp(&inner(b)).then(b.build.cmp(&a.build))) {
        let said = Said::new("towns.card.storeys").with(Arg::Build(h.build)).with(Arg::Number(h.storeys as f64, Unit::Count));
        out.push(fact("towns.card.best_middle", Value::Said(said)));
    }
    if let Some(h) = t.homes.iter().min_by(|a, b| a.a_year(rate).total_cmp(&b.a_year(rate)).then(a.build.cmp(&b.build))) {
        out.push(fact("towns.card.best_edge", Value::Said(Said::new("towns.card.storeys").with(Arg::Build(h.build)).with(Arg::Number(h.storeys as f64, Unit::Count)))));
        out.push(Block::Sum {
            term: "towns.card.room_costs".into(),
            lines: vec![
                ("towns.card.room.build".into(), h.a_year(rate) - (h.keep / h.rooms) as f64 - h.warm as f64),
                ("towns.card.room.keep".into(), (h.keep / h.rooms) as f64),
                ("towns.card.room.warm".into(), h.warm as f64),
            ],
            beside: None,
            unit: Unit::PoundsAYear,
        });
    }

    out.push(Block::Heading("towns.card.houses".into()));
    out.push(number("towns.card.rooms", t.rooms as f64, Unit::Count));
    let empty = if t.rooms > 0.0 { t.empty / t.rooms } else { 0.0 };
    out.push(number("towns.card.empty", empty as f64, Unit::Share));
    out.push(number("towns.card.rising", today.rising.get(id.index()).copied().unwrap_or(0.0), Unit::Count));
    let mut kinds: BTreeMap<BuildId, f64> = BTreeMap::new();
    let mut ages: BTreeMap<i32, f64> = BTreeMap::new();
    let mut lords: BTreeMap<Party, f64> = BTreeMap::new();
    for s in t.streets.iter().filter_map(|s| look.land.streets.get(*s)).filter(|s| s.gone.is_none()) {
        for h in &s.houses {
            let rooms = homes::rooms_in(look.facts, h.build, h.storeys) * h.count as f64;
            *kinds.entry(h.build).or_default() += rooms;
            *lords.entry(h.owner).or_default() += rooms;
            *ages.entry(h.built.div_euclid(50) * 50).or_default() += rooms;
        }
    }
    let mut kinds: Vec<(BuildId, f64)> = kinds.into_iter().collect();
    kinds.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    out.push(Block::Shares { term: "towns.card.by_kind".into(), parts: kinds.into_iter().map(|(b, n)| (Said::new("towns.card.build").with(Arg::Build(b)), n)).collect() });
    out.push(Block::Shares { term: "towns.card.by_age".into(), parts: ages.into_iter().map(|(y, n)| (Said::new("towns.card.since").with(Arg::Year(y)), n)).collect() });
    let mut lords: Vec<(Party, f64)> = lords.into_iter().collect();
    lords.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    out.push(Block::Links { term: "towns.card.landlords".into(), to: lords.iter().take(6).filter_map(|l| Some((thing_of(l.0)?, Some(rooms_said(l.1))))).collect() });
    out.push(Block::Story);
    Some(out)
}

fn rooms_said(n: f64) -> Said { Said::new("towns.card.so_many_rooms").with(Arg::Number(n, Unit::Count)) }

fn thing_of(who: Party) -> Option<Thing> {
    Some(match who {
        Party::Group(g) => Thing::Group(g),
        Party::Firm(f) => Thing::Firm(f),
        Party::Works(w) => Thing::Works(w),
        Party::Bank(b) => Thing::Bank(b),
        Party::Project(p) => Thing::Project(p),
        Party::Council(t) | Party::Farms(t) => Thing::Town(t),
        _ => return None,
    })
}

fn plan_word(plan: StreetPlan) -> &'static str {
    match plan {
        StreetPlan::OldRoad => "towns.plan.old_road",
        StreetPlan::Lane => "towns.plan.lane",
        StreetPlan::Row => "towns.plan.row",
        StreetPlan::Grid => "towns.plan.grid",
        StreetPlan::Curve => "towns.plan.curve",
        StreetPlan::Close => "towns.plan.close",
        StreetPlan::Quay => "towns.plan.quay",
        StreetPlan::Market => "towns.plan.market",
    }
}

fn street(me: &Towns, look: &Look, id: StreetId) -> Option<Vec<Block>> {
    let s = look.land.streets.get(id)?;
    let a = me.streets.get(id)?.as_ref()?;
    let t = me.towns.get(a.town)?;
    let mut out = vec![Block::Heading("towns.card.street".into())];
    out.push(fact("towns.card.town", Value::Thing(Thing::Town(a.town))));
    out.push(fact("towns.card.plan", Value::Said(Said::new(plan_word(s.plan)))));
    out.push(number("towns.card.laid", s.laid.year() as f64, Unit::Year));
    if let Some(d) = s.gone { out.push(number("towns.card.street_gone", d.year() as f64, Unit::Year)); }
    out.push(number("towns.card.long", s.line.length_m(), Unit::Metres));
    out.push(number("towns.card.rooms", a.rooms as f64, Unit::Count));
    out.push(number("towns.card.empty", if a.rooms > 0.0 { (1.0 - a.let_out / a.rooms).max(0.0) as f64 } else { 0.0 }, Unit::Share));
    if a.asked.is_some() { out.push(number("towns.card.asks", a.ask.to_f64() * 12.0, Unit::PoundsAYear)); }
    out.push(number("towns.card.nearness_here", a.saves as f64, Unit::PoundsAYear));
    out.push(number("towns.card.ground.here", t.curve.ground(a.saves as f64) * 10_000.0, Unit::PoundsAHectare));
    let parts: Vec<(Said, f64)> = s
        .houses
        .iter()
        .map(|h| (Said::new("towns.card.build_of").with(Arg::Number(h.count as f64, Unit::Count)).with(Arg::Build(h.build)).with(Arg::Year(h.built)), h.count as f64))
        .collect();
    if !parts.is_empty() { out.push(Block::Shares { term: "towns.card.by_kind".into(), parts }); }
    let mut lords: Vec<Party> = s.houses.iter().map(|h| h.owner).collect();
    lords.sort_unstable();
    lords.dedup();
    out.push(Block::Links { term: "towns.card.landlords".into(), to: lords.into_iter().filter_map(|w| Some((thing_of(w)?, None))).collect() });
    if let Some(c) = &a.clearing {
        out.push(fact("towns.card.clearing", Value::Said(c.then.why.clone())));
        out.push(fact("towns.card.then", Value::Said(Said::new("towns.card.build_of").with(Arg::Number(c.then.count as f64, Unit::Count)).with(Arg::Build(c.then.build)).with(Arg::Year(look.day.year())))));
        out.push(number("towns.card.old_left", c.count as f64, Unit::Count));
    } else if let Some(d) = a.empty_since {
        out.push(number("towns.card.empty_since", d.year() as f64, Unit::Year));
    }
    if look.board.effects.to(Some(a.town), "law.old_buildings", None).is_some_and(|x| x >= 1.0) {
        let old: u32 = s.houses.iter().filter(|h| (look.day.year() - h.built) as f64 >= look.given(&OLD_YEARS)).map(|h| h.count).sum();
        if old > 0 { out.push(number("towns.card.protected", old as f64, Unit::Count)); }
    }
    out.push(Block::Story);
    Some(out)
}
