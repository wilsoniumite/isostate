//! What there is to say about a town and about a street, beyond what the board says.

use crate::Towns;
use crate::given::*;
use crate::homes;
use crate::today::Today;
use base::*;
use crate::ground;
use crate::villages;
use crate::memory::{Along, Town};
use board::{Block, Card, Fact, Look, Market, Thing, Value};
use books::{Leased, Terms};
use land::{SiteUse, StreetPlan};
use std::collections::BTreeMap;

pub(crate) fn card(me: &Towns, look: &Look, thing: Thing) -> Option<Card> {
    let blocks = match thing {
        Thing::Town(id) => town(me, look, id)?,
        Thing::Village(id) => village(me, look, id)?,
        Thing::Street(id) => street(me, look, id)?,
        Thing::Tract(id) => farmhouses(look, id)?,
        _ => return None,
    };
    Some(Card { of: thing, blocks })
}

fn fact(term: &'static str, value: Value) -> Block { Block::Fact(Fact { term: term.into(), value, parts: Vec::new(), measure: None }) }
fn number(term: &'static str, n: impl Counted, of: Unit) -> Block { fact(term, Value::number(n, of)) }

/// The houses that stand among the fields of a tract, and in how many somebody lives.
fn farmhouses(look: &Look, id: TractId) -> Option<Vec<Block>> {
    let homes = &look.land.tracts.get(id)?.homes;
    let all: u32 = homes.iter().map(|h| h.count).sum();
    if all == 0 { return None; }
    let empty: u32 = homes.iter().map(|h| h.empty).sum();
    let mut out = vec![Block::Heading("towns.card.farmhouses".into())];
    out.push(Block::Fact(Fact { term: "towns.card.farmhouses.are".into(), value: Value::Number(all as f64, Unit::Count), parts: vec![("towns.card.farmhouses.lived_in".into(), (all - empty) as f64), ("towns.card.farmhouses.empty".into(), empty as f64)], measure: None }));
    let parts = homes.iter().map(|h| (Said::new("towns.card.build_of").with(Arg::Number(h.count as f64, Unit::Count)).with(Arg::Build(h.build)).with(Arg::Year(h.built)), h.count as f64)).collect();
    out.push(Block::Shares { term: "towns.card.farmhouses.kinds".into(), parts });
    Some(out)
}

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
    if let Some(l) = look.board.living.get(id) {
        out.push(Block::Fact(Fact {
            term: "towns.card.own_roof".into(),
            value: Value::Number(l.own_roof as f64, Unit::Share),
            parts: vec![("towns.card.own_roof.farms".into(), l.on_farms as f64), ("towns.card.own_roof.streets".into(), (l.own_roof - l.on_farms).max(0.0) as f64)],
            measure: None,
        }));
        if l.roofless > 0 { out.push(number("towns.card.roofless", l.roofless as f64, Unit::Count)); }
    }
    if t.most.0 > t.own() {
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
        out.push(number("towns.card.keepers", rounded(me.keepers(look, &today, id, t.what)), Unit::Count));
        out.push(number("towns.card.dealers", Towns::dealers(look, id) as f64, Unit::Count));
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
    // In its own streets first, as its people are told, and then those of its villages.
    let [rooms, empty] = t.stock(false);
    out.push(number("towns.card.rooms", rooms as f64, Unit::Count));
    out.push(number("towns.card.empty", if rooms > 0.0 { empty / rooms } else { 0.0 } as f64, Unit::Share));
    out.push(number("towns.card.rising", today.rising.get(id.index()).map_or(0.0, |r| r[0]), Unit::Count));
    if let Some(rent) = crate::streets::rent_of_a_room(look, &today, id, t, false) { out.push(number("towns.card.lets_for", rent, Unit::PoundsAYear)); }
    let [rooms, empty] = t.stock(true);
    if rooms > 0.0 { out.push(Block::Fact(Fact { term: "towns.card.lanes".into(), value: Value::Number(rooms as f64, Unit::Count), parts: vec![("towns.card.lanes.lived_in".into(), (rooms - empty) as f64), ("towns.card.lanes.empty".into(), empty as f64)], measure: None })); }
    if let Some(rent) = crate::streets::rent_of_a_room(look, &today, id, t, true) { out.push(number("towns.card.lets_for.lanes", rent, Unit::PoundsAYear)); }
    // Of the houses that somebody would build here to let: how long one takes, and what he would wait for.
    if let Some(h) = t.homes.iter().min_by(|a, b| a.a_year(rate).total_cmp(&b.a_year(rate)).then(a.build.cmp(&b.build))) {
        const LONG: f64 = 120.0;
        let takes = today.takes_months(id, h);
        out.push(if takes < LONG { number("towns.card.takes", takes / 12.0, Unit::Years) } else { fact("towns.card.takes", Value::Said(Said::new("towns.card.takes.long"))) });
        if let Some((good, months)) = crate::streets::waits_for(look, &today, id, h, false) {
            let said = if months < LONG { Said::new("towns.card.waits.years").with(Arg::Good(good)).with(Arg::Number(months / 12.0, Unit::Years)) } else { Said::new("towns.card.waits.long").with(Arg::Good(good)) };
            out.push(fact("towns.card.waits", Value::Said(said)));
        }
    }
    let mut kinds: BTreeMap<BuildId, f64> = BTreeMap::new();
    let mut ages: BTreeMap<i32, f64> = BTreeMap::new();
    let mut lords: BTreeMap<Party, f64> = BTreeMap::new();
    let of_the_town = |s: &&StreetId| me.streets.get(**s).and_then(|a| a.as_ref()).is_some_and(|a| a.village.is_none());
    for s in t.streets.iter().filter(of_the_town).filter_map(|s| look.land.streets.get(*s)).filter(|s| s.gone.is_none()) {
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

/// A village: who lives there, where they sell and what the way costs them, what stands there,
/// and why it has no market.
fn village(me: &Towns, look: &Look, id: VillageId) -> Option<Vec<Block>> {
    let v = me.villages.get(id)?;
    let town = me.sells.get(v.tract).copied().flatten().filter(|t| me.towns.get(*t).is_some_and(|t| t.stands()));
    let mut out = vec![Block::Heading("towns.card.village".into())];
    if let Some(d) = v.gone { out.push(number("towns.card.village.gone", d.year() as f64, Unit::Year)); }
    if let Some(m) = v.market {
        // It has one. Everything else is said on the card of the town.
        out.push(fact("towns.card.village.market", Value::Thing(Thing::Town(m))));
        out.push(Block::Story);
        return Some(out);
    }
    // Counted where they sleep: in the lanes, on the farms round about, and those who have nothing over them.
    out.push(number("towns.card.village.people", v.everybody() as f64, Unit::Count));
    out.push(number("towns.card.village.lanes_hold", v.people as f64, Unit::Count));
    if v.on_farms > 0 { out.push(number("towns.card.village.on_farms", v.on_farms as f64, Unit::Count)); }
    if v.roofless > 0 { out.push(number("towns.card.village.roofless", v.roofless as f64, Unit::Count)); }
    if v.began.year() > calendar::FIRST_YEAR { out.push(number("towns.card.village.began", v.began.year() as f64, Unit::Year)); }

    let today = Today::of(me, look);
    if let Some(town) = town {
        out.push(fact("towns.card.village.sells", Value::Thing(Thing::Town(town))));
        let c = ground::carting(me, look);
        if let Some((km, _)) = ground::way_to(me, look, &c, v.tract, |t| t == town) { out.push(number("towns.card.village.way", km, Unit::Kilometres)); }
        // What the carrier asks for a tonne over the mean of the way, and what it is by weight.
        if let Some(a_tonne) = look.board.carters.get(town).map(|c| c.tonne as f64).filter(|t| *t > 0.0) {
            let round = me.towns[town].way_km as f64;
            let km = ground::way_to(me, look, &c, v.tract, |t| t == town).map_or(round, |w| w.0);
            out.push(number("towns.card.village.tonne", if round > 0.0 { a_tonne * km / round } else { a_tonne }, Unit::Pounds));
        }
    }

    // Why is there no market here? One line that can be watched year by year.
    if let Some(r) = villages::reckon(me, look, &today, id) {
        out.push(Block::Heading("towns.card.village.why".into()));
        let shut = me.shut.iter().any(|s| s.far(v.at) < villages::SHUT_M);
        let hands = me.hands_for(look, &today, v.tract, &r.draws.comes);
        let word = match (r.pays(), shut, r.what) {
            _ if v.ready.is_some() => "towns.card.village.market.ready",
            (_, true, _) => "towns.card.village.market.shut",
            (true, _, _) if v.everybody() == 0 => "towns.card.village.market.nobody",
            (true, _, _) if hands < look.given(&FIRST_HANDS) => "towns.card.village.market.no_hands",
            (true, _, _) => "towns.card.village.market.soon",
            (false, _, Market::Town) => "towns.card.village.market.not_yet",
            (false, _, Market::Post) => "towns.card.village.market.no_post",
        };
        let hours = |n: f64| Arg::Number(rounded(n), Unit::Count);
        out.push(fact("towns.card.village.no_market", Value::Said(Said::new(word).with(hours(r.draws.saved)).with(hours(r.keep)))));
        out.push(number("towns.card.village.keepers", rounded(hands), Unit::Count));
        if let Some(r) = v.ready {
            out.push(number("towns.card.village.hall", r.built as f64, Unit::Share));
            if let Some(Party::Group(g)) = r.by.map(|by| look.last_of(by)) { out.push(fact("towns.card.village.founder", Value::Thing(Thing::Group(g)))); }
            out.push(number("towns.card.village.dealers", r.dealers as f64, Unit::Count));
        }
        // Whoever has it nearer here than to the market of today would come.
        let comes = |tract: &TractId| (look.land.tracts[*tract].area_m2 as f64 / 1.0e6, today.live.get(*tract).map_or(0.0, |l| (l[0] + l[1]) as f64));
        let (km2, people) = r.draws.comes.iter().map(comes).fold((0.0, 0.0), |s, x| (s.0 + x.0, s.1 + x.1));
        out.push(Block::Fact(Fact {
            term: "towns.card.village.would_come".into(),
            value: Value::Number(rounded(people), Unit::Count),
            parts: vec![("towns.card.village.at_the_door".into(), rounded(r.draws.at_the_door))],
            measure: None,
        }));
        out.push(number("towns.card.village.land", km2, Unit::SquareKm));
    }

    out.push(Block::Heading("towns.card.houses".into()));
    let mut kinds: BTreeMap<BuildId, f64> = BTreeMap::new();
    let (mut rooms, mut let_out, mut houses) = (0.0f64, 0.0f64, 0u32);
    for id in &v.streets {
        let (Some(a), Some(s)) = (me.streets.get(*id).and_then(|a| a.as_ref()), look.land.streets.get(*id).filter(|s| s.gone.is_none())) else { continue };
        rooms += a.rooms as f64;
        let_out += a.let_out as f64;
        for h in &s.houses {
            houses += h.count;
            *kinds.entry(h.build).or_default() += h.count as f64;
        }
    }
    out.push(number("towns.card.village.houses", houses as f64, Unit::Count));
    if rooms > 0.0 { out.push(number("towns.card.empty", (1.0 - let_out / rooms).max(0.0), Unit::Share)); }
    if kinds.len() > 1 { out.push(Block::Shares { term: "towns.card.by_kind".into(), parts: kinds.into_iter().map(|(b, n)| (Said::new("towns.card.build").with(Arg::Build(b)), n)).collect() }); }
    let lanes: Vec<(Thing, Option<Said>)> = v.streets.iter().filter(|s| look.land.streets.get(**s).is_some_and(|s| s.gone.is_none())).take(6).map(|s| (Thing::Street(*s), None)).collect();
    out.push(Block::Links { term: "towns.card.village.lanes".into(), to: lanes });

    // What stands there beside the houses: its church, a mill, a pit.
    let near = |at: Spot| at.far(v.at) < VILLAGE_M;
    let mut stands: Vec<(Thing, Option<Said>)> = Vec::new();
    for s in today.sited.iter().filter(|s| near(s.gate)).take(6) {
        stands.push((Thing::Works(s.works), Some(Said::new("towns.card.village.hands").with(Arg::Number(s.hands as f64, Unit::Count)))));
    }
    for s in look.land.sites_in(&base::geo::Bounds::of(&[v.at]).grown(VILLAGE_M), look.day) {
        let site = &look.land.sites[s];
        if matches!(site.what, SiteUse::Public(_)) && near(site.gate) { stands.push((Thing::Site(s), None)); }
    }
    if !stands.is_empty() { out.push(Block::Links { term: "towns.card.village.stands".into(), to: stands }); }
    out.push(Block::Story);
    Some(out)
}

/// So far from the middle of a village somebody still says that it stands in it.
const VILLAGE_M: f64 = 900.0;

/// To two figures: a sum with a guess in it says no more than that.
fn rounded(n: f64) -> f64 {
    if n <= 0.0 { return 0.0; }
    let step = maths::pow(10.0, (maths::ln(n) / maths::ln(10.0)).floor() - 1.0);
    (n / step).round() * step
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

/// Who rents in a street, and whether they are the rich or the poor of the town. Every lease in the books
/// names its tenant, the street and the rent; a group has leases in many streets, and so many of its
/// people are taken to live in each as it has rooms there.
fn tenants(me: &Towns, look: &Look, id: StreetId, a: &Along, t: &Town) -> Vec<Block> {
    let groups = &look.board.groups;
    let heads = |g: &board::GroupLine| f64::from(g.women + g.men + g.children);
    let income = |g: &board::GroupLine| g.income.iter().map(|x| x.to_f64().0).sum::<f64>();
    // Rooms and pounds, street by street, and who has those of this one.
    let mut paid: BTreeMap<StreetId, (f64, ByMonth<f64>)> = BTreeMap::new();
    let mut here: BTreeMap<Party, f64> = BTreeMap::new();
    for l in &t.lets {
        let deal = look.books.deal(l.deal);
        let Terms::Lease { what: Leased::Rooms { street, .. }, a_month } = &deal.terms else { continue };
        if deal.ended.is_some() || *street != l.street || l.shop { continue; }
        let sum = paid.entry(l.street).or_default();
        (sum.0, sum.1) = (sum.0 + f64::from(l.rooms), sum.1 + a_month.to_f64());
        if l.street == id { *here.entry(deal.from).or_default() += f64::from(l.rooms); }
    }
    if here.is_empty() { return Vec::new(); }
    let of_group = |who: &Party| if let Party::Group(g) = who { groups.get(*g).filter(|g| g.gone.is_none()) } else { None };
    let mut who: Vec<(Party, f64, f64)> = here.into_iter().map(|(who, rooms)| (who, rooms, of_group(&who).map_or(0.0, |g| heads(g) * (rooms / f64::from(g.rooms).max(1e-6)).min(1.0)))).collect();
    who.sort_by(|x, y| y.2.total_cmp(&x.2).then(y.1.total_cmp(&x.1)).then(x.0.cmp(&y.0)));
    let mean = |list: &mut dyn Iterator<Item = (f64, f64)>| { let (sum, n) = list.fold((0.0, 0.0), |s, (n, v)| (s.0 + n * v, s.1 + n)); if n > 0.0 { sum / n } else { 0.0 } };
    let mine = mean(&mut who.iter().filter_map(|w| Some((w.2, income(of_group(&w.0)?)))));
    let all = mean(&mut groups.rows().iter().filter(|g| g.town == a.town && g.gone.is_none()).map(|g| (heads(g), income(g))));
    let people: f64 = who.iter().map(|w| w.2).sum();

    let mut out = vec![Block::Heading("towns.card.who".into()), number("towns.card.tenants", people.round(), Unit::Count)];
    out.push(Block::Fact(Fact { term: "towns.card.tenants_have".into(), value: Value::Number(mine, Unit::PoundsAYear), parts: vec![("towns.card.tenants_have.town".into(), all)], measure: None }));
    // What a room really costs those who have one, beside the other streets of the town, or the other lanes.
    let each = |p: &(f64, ByMonth<f64>)| p.1 / p.0.max(1e-6);
    let like: Vec<(StreetId, ByMonth<f64>)> = paid.iter().filter(|(s, _)| me.streets.get(**s).and_then(|x| x.as_ref()).is_some_and(|x| x.village.is_some() == a.village.is_some())).map(|(s, p)| (*s, each(p))).collect();
    if let Some(rent) = paid.get(&id).map(each) {
        out.push(number("towns.card.rent_paid", rent, Unit::Pounds));
        let place = 1 + like.iter().filter(|(s, r)| *r > rent || (*r == rent && *s < id)).count();
        out.push(fact("towns.card.rank", Value::Said(Said::new("towns.card.rank_of").with(Arg::Number(place as f64, Unit::Count)).with(Arg::Number(like.len() as f64, Unit::Count)))));
    }
    out.push(Block::Links {
        term: "towns.card.tenants_are".into(),
        to: who.iter().filter_map(|w| Some((thing_of(w.0)?, Some(if w.2 > 0.0 { Said::new("towns.card.tenant").with(Arg::Number(w.2.round(), Unit::Count)).with(Arg::Number(w.1.round(), Unit::Count)) } else { rooms_said(w.1) })))).collect(),
    });
    out
}

fn street(me: &Towns, look: &Look, id: StreetId) -> Option<Vec<Block>> {
    let s = look.land.streets.get(id)?;
    let a = me.streets.get(id)?.as_ref()?;
    let t = me.towns.get(a.town)?;
    let mut out = tenants(me, look, id, a, t);
    out.push(Block::Heading("towns.card.street".into()));
    if let Some(v) = a.village { out.push(fact("towns.card.of_village", Value::Thing(Thing::Village(v)))); }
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
    let own: u32 = s.houses.iter().map(|h| h.own).sum();
    if own > 0 { out.push(number("towns.card.owner_lives", own as f64, Unit::Count)); }
    // Of all its houses, how far the usual one is on the way from sound to fallen.
    let (gone, houses) = s.houses.iter().fold((0.0, 0u32), |n, h| (n.0 + h.worn[0] as f64 * (h.count - h.empty) as f64 + h.worn[1] as f64 * h.empty as f64, n.1 + h.count));
    if gone > 0.0 { out.push(number("towns.card.worn", gone / 1000.0 / houses.max(1) as f64, Unit::Share)); }
    let fallen: u32 = s.fallen.iter().map(|f| f.count).sum();
    if fallen > 0 { out.push(number("towns.card.fallen", fallen as f64, Unit::Count)); }
    let mut lords: Vec<Party> = s.houses.iter().map(|h| h.owner).collect();
    lords.sort_unstable();
    lords.dedup();
    out.push(Block::Links { term: "towns.card.landlords".into(), to: lords.into_iter().filter_map(|w| Some((thing_of(w)?, None))).collect() });
    if let Some(c) = &a.clearing {
        out.push(fact("towns.card.clearing", Value::Said(c.then.why.clone())));
        out.push(fact("towns.card.then", Value::Said(Said::new("towns.card.build_of").with(Arg::Number(c.then.count as f64, Unit::Count)).with(Arg::Build(c.then.build)).with(Arg::Year(look.day.year())))));
        out.push(number("towns.card.old_left", c.count as f64, Unit::Count));
    } else if let Some(d) = a.empty_since.filter(|_| !s.houses.is_empty()) {
        out.push(number("towns.card.empty_since", d.year() as f64, Unit::Year));
    }
    if let Some(from) = look.board.effects.to(Some(a.town), "law.old_buildings", None).filter(|years| *years >= 1.0) {
        let old: u32 = s.houses.iter().filter(|h| (look.day.year() - h.built) as f64 >= from).map(|h| h.count).sum();
        if old > 0 { out.push(number("towns.card.protected", old as f64, Unit::Count)); }
    }
    out.push(Block::Story);
    Some(out)
}
