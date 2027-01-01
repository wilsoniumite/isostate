//! The card of a thing, put together from what every part has to say of it.

use crate::World;
use crate::parts::{BANKS, BUILDING, FIELDS, KNOWING, PEOPLE, STATE, TOWNS, TRADE, WORKS};
use base::*;
use board::{Block, Card, Fact, Thing, Value};
use land::{HeapPlace, SiteUse};

/// Whose thing it is. That part speaks first.
fn owner(w: &World, of: Thing) -> usize {
    match of {
        Thing::Town(_) | Thing::Village(_) | Thing::Street(_) => TOWNS,
        Thing::Tract(_) | Thing::Plant(_) | Thing::Animal(_) => FIELDS,
        Thing::Site(id) => match w.land.sites.get(id).map(|s| s.what) {
            // Who keeps a public house open has more to say of it than who built it.
            Some(SiteUse::Public(_) | SiteUse::Park) => STATE,
            Some(SiteUse::Works | SiteUse::Mine | SiteUse::Pit | SiteUse::Tip) => WORKS,
            Some(SiteUse::Farm) => FIELDS,
            Some(SiteUse::Station | SiteUse::Harbour | SiteUse::Reservoir | SiteUse::Way(_)) | None => BUILDING,
        },
        Thing::Link(_) | Thing::Project(_) => BUILDING,
        Thing::Works(_) | Thing::Firm(_) | Thing::Recipe(_) => WORKS,
        Thing::Group(_) | Thing::Trade(_) | Thing::Want(_) => PEOPLE,
        Thing::Good(_) | Thing::WayKind(_) => TRADE,
        Thing::Bank(_) => BANKS,
        Thing::Law(_) | Thing::Region | Thing::State => STATE,
        // No part keeps it: the world weighs it itself (`weighed`).
        Thing::Heap(_) => KNOWING,
        Thing::Bed(_) | Thing::Idea(_) | Thing::Reach(_) | Thing::Lake(_) => KNOWING,
    }
}

pub(crate) fn card(w: &World, of: Thing) -> Option<Card> {
    if let Thing::Heap(id) = of { return heap(w, id); }
    let look = look!(w);
    // An empty card where no part has anything to say: of nothing at all whoever asked could not tell that it has been answered.
    let cards = w.parts.cards(&look, of, owner(w, of));
    let mut blocks = Vec::new();
    let mut story = false;
    for block in cards.into_iter().flat_map(|c| c.blocks) {
        // A thing has one story, and it stands at the end.
        if matches!(block, Block::Story) { story = true } else { blocks.push(block) }
    }
    blocks.extend(left_there(w, of));
    if story {
        blocks.push(Block::Story);
    }
    Some(Card { of, blocks })
}

fn fact(term: impl Into<Word>, value: Value) -> Block { Block::Fact(Fact { term: term.into(), value, parts: Vec::new(), measure: None }) }

/// What lies about a thing, on its own card: the heaps of a town, the tip of a works, what a bed's bank holds; and of a good, how much
/// of what there is had been something else before.
fn left_there(w: &World, of: Thing) -> Vec<Block> {
    if let Thing::Good(g) = of {
        let m = &w.board.matter;
        let old = m.old.get(g.index()).copied().unwrap_or(0.0) as f64;
        let (year, ever) = m.won.get(g.index()).copied().unwrap_or_default();
        let mut out = Vec::new();
        if old > 0.0005 { out.push(fact("world.old_share", Value::Number(old, Unit::Share))); }
        if ever > 0.0 { out.push(Block::Fact(Fact { term: "world.won_back".into(), value: Value::number(year, Unit::OfGood), parts: vec![("world.won_ever".into(), ever as f64)], measure: None })); }
        return out;
    }
    let weighs = |g: GoodId| w.facts.goods[g].weight_t;
    let mut here: Vec<(f64, HeapId)> = w
        .land
        .heaps
        .iter()
        .filter(|(_, h)| match (of, h.place) {
            (Thing::Town(t), _) => h.town == Some(t),
            (Thing::Works(x), HeapPlace::Works(y)) => x == y,
            (Thing::Project(x), HeapPlace::Ruin(y)) => x == y,
            (Thing::Site(x), HeapPlace::Site(y)) => x == y,
            (Thing::Bed(x), place) => place == HeapPlace::Bank(x),
            _ => false,
        })
        .map(|(id, h)| (h.tonnes(&weighs), id))
        .filter(|x| x.0 >= 1.0)
        .collect();
    here.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    if here.is_empty() { return Vec::new(); }
    let to = here.into_iter().take(6).map(|(t, id)| (Thing::Heap(id), Some(Said::new("world.heap.so_much").with(Arg::Number(t, Unit::Tonnes))))).collect();
    vec![Block::Links { term: "world.heaps_here".into(), to }]
}

/// What lies in a heap, what each thing in it would bring, and what it would cost to get it out.
fn heap(w: &World, id: HeapId) -> Option<Card> {
    let h = w.land.heaps.get(id)?;
    let look = look!(w);
    let all = h.tonnes(&|g| w.facts.goods[g].weight_t);
    let what = match h.place {
        HeapPlace::Town(_) => "world.heap.is.town",
        HeapPlace::Works(_) => "world.heap.is.works",
        HeapPlace::Bank(_) => "world.heap.is.bank",
        HeapPlace::Ruin(_) | HeapPlace::Site(_) => "world.heap.is.ruin",
    };
    let mut blocks = vec![fact("world.heap.what", Value::Said(Said::new(what)))];
    let whose = match h.owner {
        Party::Council(t) => Value::Said(Said::new("world.heap.councils").with(Arg::Town(t))),
        Party::Farms(t) => Value::Said(Said::new("world.heap.farms").with(Arg::Town(t))),
        Party::Works(x) => Value::Thing(Thing::Works(x)),
        Party::Firm(x) => Value::Thing(Thing::Firm(x)),
        Party::Group(x) => Value::Thing(Thing::Group(x)),
        Party::Nobody => Value::Said(Said::new("world.heap.nobodys")),
        _ => Value::Said(Said::new("world.heap.somebodys")),
    };
    blocks.push(fact("world.heap.whose", whose));
    blocks.push(fact("world.heap.since", Value::Said(Said::new("world.heap.year").with(Arg::Year(h.since.year())))));
    blocks.push(fact("world.heap.tonnes", Value::Number(all, Unit::Tonnes)));

    let stuffs = &w.facts.stuffs.all;
    let mut parts: Vec<(Said, f64)> = h.stuffs.iter().zip(stuffs.rows()).filter(|x| *x.0 > 0.002 * all).map(|(t, s)| (Said::new(format!("stuff.{}", s.name)), *t)).collect();
    let whole: f64 = h.whole.iter().map(|(g, n)| w.facts.goods[*g].weight_t * n).sum();
    if whole > 0.002 * all { parts.push((Said::new("world.heap.still_whole"), whole)); }
    parts.sort_by(|a, b| b.1.total_cmp(&a.1));
    if parts.len() > 9 {
        let rest: f64 = parts.split_off(8).iter().map(|p| p.1).sum();
        parts.push((Said::new("world.heap.all_else"), rest));
    }
    if !parts.is_empty() { blocks.push(Block::Shares { term: "world.heap.of".into(), parts }); }

    // Each thing by itself: what it would bring at the price of the town, and the hours and the cart it asks for.
    if let Some(town) = h.town.filter(|t| w.board.towns.get(*t).is_some_and(|t| t.gone.is_none())) {
        let an_hour = w.facts.trades.iter().find(|(_, t)| t.usual_for.contains(&facts::Task::Hauling)).map_or(0.0, |t| cost::wage(&look, town, t.0));
        let mut lines: Vec<(f64, Block)> = Vec::new();
        for (ore_id, ore) in w.facts.ores.iter().filter(|(_, o)| o.old.is_some()) {
            let Some((tonnes, grade)) = w.lies_of(h, ore, all).filter(|x| x.0 > 0.01) else { continue };
            let good = &w.facts.goods[ore.good];
            let ways = w.facts.find.made_by[ore.good].iter().map(|r| &w.facts.recipes[*r]).filter(|r| r.at_home && r.digs == Some(ore_id) && r.lies.is_some_and(|l| l.holds(facts::Origin::LeftByPeople, 0.0, grade)));
            let Some(hours) = ways.map(|r| r.hours.iter().map(|h| h.hours).sum::<f64>() / (r.makes[0].1 * good.weight_t).max(1e-12)).min_by(f64::total_cmp) else { continue };
            let line = &w.board.wares[(town, w.facts.find.good_ware[ore.good])];
            let Some(price) = line.going.or(line.price).or(line.next).map(|p| p.to_f64()) else { continue };
            let (brings, costs) = (price * tonnes / good.weight_t.max(1e-12), hours * tonnes * an_hour);
            let from = match &ore.old {
                Some(facts::Old::Out(of)) => of.first().map(|(s, _)| Word::from(format!("stuff.{}", stuffs[*s].name))),
                _ => None,
            };
            let said = Said::new(match (&from, brings > costs) {
                (None, true) => "world.heap.whole_pays",
                (None, false) => "world.heap.whole_does_not_pay",
                (_, true) => "world.heap.pays",
                (_, false) => "world.heap.does_not_pay",
            });
            let said = said.with(Arg::Number(tonnes, Unit::Tonnes)).with(Arg::Number(brings, Unit::Pounds)).with(Arg::Number(costs, Unit::Pounds)).with(Arg::Phrase(from.unwrap_or(Word::new("world.heap.still_whole"))));
            lines.push((brings - costs, fact(format!("good.{}", good.name), Value::Said(said))));
        }
        lines.sort_by(|a, b| b.0.total_cmp(&a.0));
        if !lines.is_empty() { blocks.push(Block::Heading("world.heap.brings".into())); }
        blocks.extend(lines.into_iter().take(12).map(|l| l.1));
    }
    let from = match h.place {
        HeapPlace::Town(t) => Some(Thing::Town(t)),
        HeapPlace::Works(x) => Some(Thing::Works(x)),
        HeapPlace::Bank(b) => Some(Thing::Bed(b)),
        HeapPlace::Site(s) => Some(Thing::Site(s)),
        HeapPlace::Ruin(p) => Some(Thing::Project(p)),
    };
    blocks.extend(from.map(|t| fact("world.heap.from", Value::Thing(t))));
    Some(Card { of: Thing::Heap(id), blocks })
}
