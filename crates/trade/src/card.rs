//! What merchants and carriers can say that is not on the board: what a tonne-kilometre is
//! made of, and how much of a good is on shelves and on the road.

use crate::Trade;
use crate::common::heads;
use crate::fares::{kilometre, seen_from};
use base::*;
use board::{Block, Card, Fact, Look, Thing, Value};
use facts::Travels;

pub(crate) fn card(trade: &Trade, look: &Look, thing: Thing) -> Option<Card> {
    let blocks = match thing {
        Thing::WayKind(kind) => of_way(trade, look, kind)?,
        Thing::Good(good) => of_good(trade, look, good)?,
        _ => return None,
    };
    Some(Card { of: thing, blocks })
}

fn number(term: &'static str, value: f64, unit: Unit) -> Block {
    Block::Fact(Fact { term: Word::new(term), value: Value::Number(value, unit), parts: Vec::new(), measure: None })
}

/// What carriers ask on a kind of way, and a kilometre taken apart as the carriers of the
/// largest town reckon it.
fn of_way(trade: &Trade, look: &Look, kind: WayKindId) -> Option<Vec<Block>> {
    let way = look.facts.way_kinds.get(kind)?;
    let rate = trade.common.rates.by_kind.get(kind)?;
    let carrier = way.carriers.get(rate.carrier as usize)?;
    let mut blocks = vec![Block::Heading(Word::new("merchant.carriers"))];
    blocks.push(Block::Fact(Fact { term: Word::new("merchant.carrier"), value: Value::Said(Said::new(format!("carrier.{}", carrier.name))), parts: Vec::new(), measure: None }));
    if let Some(vehicle) = carrier.vehicle {
        blocks.push(Block::Fact(Fact { term: Word::new("merchant.vehicle"), value: Value::Thing(Thing::Good(vehicle)), parts: Vec::new(), measure: None }));
    }
    let town = look.board.towns_alive().max_by(|a, b| heads(look, a.0).total_cmp(&heads(look, b.0)).then(b.0.cmp(&a.0))).map(|t| t.0);
    let parts = town.map_or(Vec::new(), |town| {
        let k = seen_from(look, &trade.common, town, look.given(&cost::WAITING), &|_| false, |sees| kilometre(sees, carrier));
        let each = |x: f64| x / carrier.carries_t.max(1e-6);
        vec![
            (Word::new("merchant.part.hands"), each(k.hands)),
            (Word::new("merchant.part.burns"), each(k.burns)),
            (Word::new("merchant.part.vehicle"), each(k.vehicle)),
            (Word::new("merchant.part.waiting"), each(k.waiting)),
            (Word::new("merchant.part.keeps"), each(k.keeps)),
        ]
    });
    if carrier.carries_t > 0.0 {
        blocks.push(Block::Fact(Fact { term: Word::new("merchant.tonne_km"), value: Value::Number(rate.tonne_km, Unit::PoundsATonneKm), parts, measure: None }));
        blocks.push(number("merchant.climb", carrier.climb, Unit::Metres));
        blocks.push(number("merchant.load", rate.tonne_load, Unit::Pounds));
        blocks.push(number("merchant.carries", carrier.carries_t, Unit::Tonnes));
    }
    blocks.push(number("merchant.km_day", carrier.km_an_hour * carrier.hours_a_day, Unit::Kilometres));
    blocks.push(number("merchant.person_km", rate.person_km, Unit::Pounds));
    Some(blocks)
}

/// How merchants stand to a good, over the whole region.
fn of_good(trade: &Trade, look: &Look, good: GoodId) -> Option<Vec<Block>> {
    let g = look.facts.goods.get(good)?;
    if matches!(g.travels, Travels::Never) || !trade.common.deals_in(good) {
        return None;
    }
    let (mut houses, mut lies, mut road, mut sells) = (0u32, 0.0, 0.0, 0.0);
    for h in trade.houses.iter().filter(|h| h.gone.is_none()) {
        let shelves = h.of(good);
        if shelves.is_empty() {
            continue;
        }
        houses += 1;
        for at in shelves {
            lies += h.lies(look, at);
            road += h.shelves[at].road as f64;
            sells += h.shelves[at].sells as f64;
        }
    }
    if houses == 0 {
        return None;
    }
    let (a_month, coin) = trade.flows.of(good);
    let mut blocks = vec![
        Block::Heading(Word::new("merchant.merchants")),
        number("merchant.houses", houses as f64, Unit::Count),
        number("merchant.lies", lies, Unit::OfGood),
        number("merchant.road", road, Unit::OfGood),
        number("merchant.month", a_month, Unit::OfGood),
        number("merchant.month_worth", coin, Unit::Pounds),
    ];
    if sells > 0.0 {
        blocks.push(number("merchant.weeks", lies / sells, Unit::Weeks));
    }
    let ahead = trade.common.seasons.ahead(good);
    if ahead >= 1.0 {
        blocks.push(number("merchant.season", ahead, Unit::Weeks));
    }
    Some(blocks)
}
