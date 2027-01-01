//! What merchants and carriers can say that is not on the board: what a tonne-kilometre is
//! made of, and how much of a good is on shelves and on the road.

use crate::Trade;
use crate::common::heads;
use crate::fares::{NO_WAY, driven, seen_from};
use crate::house::Seat;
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
/// largest town reckon it, with how far it costs those of other towns more or less, and what all of them ask beyond their costs while vehicles are short.
fn of_way(trade: &Trade, look: &Look, kind: WayKindId) -> Option<Vec<Block>> {
    let way = look.facts.way_kinds.get(kind)?;
    let rate = trade.common.rates.by_kind.get(kind)?;
    let carrier = way.carriers.get(rate.carrier as usize)?;
    let mut blocks = vec![Block::Heading(Word::new("merchant.carriers"))];
    // Where nobody has a carrier for it the rate is a stand-in and no price. It is a mean by ratio, and so not to the last bit what it was made of.
    let goes = |rate: f64| rate < NO_WAY / 2.0;
    if !goes(rate.tonne_km) && !goes(rate.person_km) {
        blocks.push(Block::Fact(Fact { term: Word::new("merchant.carrier"), value: Value::Said(Said::new("merchant.nobody")), parts: Vec::new(), measure: None }));
        return Some(blocks);
    }
    blocks.push(Block::Fact(Fact { term: Word::new("merchant.carrier"), value: Value::Said(Said::new(format!("carrier.{}", carrier.name))), parts: Vec::new(), measure: None }));
    if let Some(vehicle) = carrier.vehicle {
        blocks.push(Block::Fact(Fact { term: Word::new("merchant.vehicle"), value: Value::Thing(Thing::Good(vehicle)), parts: Vec::new(), measure: None }));
    }
    let town = look.board.towns_alive().max_by(|a, b| heads(look, a.0).total_cmp(&heads(look, b.0)).then(b.0.cmp(&a.0))).map(|t| t.0);
    let mut parts = town.map_or(Vec::new(), |town| {
        let drawn = trade.carriers.iter().find(|c| c.town == town && c.stands()).map_or(Vec::new(), |c| c.drawn(look, &trade.common));
        let k = seen_from(look, &trade.common, town, look.given(&cost::WAITING), &|_| false, &drawn, |sees| driven(sees, kind.index(), rate.carrier as usize, carrier));
        let each = |x: f64| x / carrier.carries_t.max(1e-6);
        vec![
            (Word::new("merchant.part.hands"), each(k.hands)),
            (Word::new("merchant.part.burns"), each(k.burns)),
            (Word::new("merchant.part.vehicle"), each(k.vehicle)),
            (Word::new("merchant.part.waiting"), each(k.waiting)),
            (Word::new("merchant.part.keeps"), each(k.keeps)),
        ]
    });
    if let Some(costs) = trade.common.costs.by_kind.get(kind).filter(|_| !parts.is_empty()) {
        let here = parts.iter().map(|p| p.1).sum::<f64>();
        parts.extend([(Word::new("merchant.part.others"), costs.tonne_km - here), (Word::new("merchant.part.short"), rate.tonne_km - costs.tonne_km)]);
    }
    if carrier.carries_t > 0.0 && goes(rate.tonne_km) {
        blocks.push(Block::Fact(Fact { term: Word::new("merchant.tonne_km"), value: Value::Number(rate.tonne_km, Unit::PoundsATonneKm), parts, measure: None }));
        blocks.push(number("merchant.climb", carrier.climb, Unit::Metres));
        blocks.push(number("merchant.load", rate.tonne_load, Unit::Pounds));
        blocks.push(number("merchant.carries", carrier.carries_t, Unit::Tonnes));
    }
    blocks.push(number("merchant.km_day", carrier.km_an_hour * carrier.hours_a_day, Unit::Kilometres));
    if goes(rate.person_km) { blocks.push(number("merchant.person_km", rate.person_km, Unit::Pounds)); }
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
            // What he really sells, and not what he believes that he would have sold while his shelf was empty.
            sells += h.shelves[at].goes as f64;
        }
    }
    // Also where nobody deals in it: that milk does not keep for the way is why it is dear.
    let why: Vec<(Thing, Option<Said>)> = trade.why_dear(look, good).into_iter().map(|(town, said)| (Thing::Town(town), Some(said))).collect();
    if houses == 0 {
        return (!why.is_empty()).then(|| vec![Block::Heading(Word::new("merchant.merchants")), Block::Links { term: Word::new("merchant.why_dear"), to: why }]);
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
    if !why.is_empty() { blocks.push(Block::Links { term: Word::new("merchant.why_dear"), to: why }); }
    Some(blocks)
}

/// The figures behind what a house or a carrier does, for `iso-run follow`. Those of a shelf
/// are called by their good and their town: `maize@Birchford.want`.
pub(crate) fn thinks(trade: &Trade, look: &Look, who: Party) -> Vec<(String, f64)> {
    let Party::Merchant(id) = who else { return Vec::new() };
    let mut out: Vec<(String, f64)> = Vec::new();
    match trade.seats.get(id) {
        Some(Seat::House(h)) => {
            let Some(h) = trade.houses.get(*h as usize) else { return out };
            let name = |d: u8| look.board.towns.get(h.desks[d as usize].town).map_or("?", |t| t.name.as_str());
            for (k, x) in [("house.worth", h.worth), ("house.gains", h.gains), ("house.borrows", h.borrows), ("house.pinch", h.pinch), ("house.margin", h.habit.margin as f32), ("house.patience", h.habit.patience as f32)] { out.push((k.to_string(), x as f64)); }
            for (n, d) in h.desks.iter().enumerate() {
                let desk = format!("desk@{}", name(n as u8));
                out.push((format!("{desk}.coin"), d.purse.map_or(0.0, |p| look.books.can_pay(p).to_f64())));
                out.push((format!("{desk}.outlay"), d.outlay as f64));
            }
            for (i, s) in h.shelves.iter().enumerate() {
                let shelf = format!("{}@{}", look.facts.goods[s.good].name, name(s.desk));
                let figures = [("buys", f64::from(u8::from(s.buys))), ("has", h.lies(look, i)), ("road", s.road), ("sells", s.sells as f64), ("want", s.want as f64), ("lot", s.lot as f64), ("worth", s.worth as f64), ("paid", s.paid as f64), ("lead", s.lead as f64), ("laid", s.laid as f64), ("seasonal", f64::from(u8::from(s.comes.is_some())))];
                for (k, x) in figures { out.push((format!("{shelf}.{k}"), x)); }
                let town = h.desks[s.desk as usize].town;
                out.push((format!("{shelf}.keeping"), crate::sack::keeping(look, &h.habit, town, s.good, s.worth as f64)));
                out.extend(h.told(look, &trade.common, town, s, h.lies(look, i) + s.road as f64));
                if s.desk != 0 {
                    if let Some(way) = trade.common.way(look, town, h.home(), s.good, s.worth as f64) { out.push((format!("{shelf}.way_home"), way.pounds)); }
                }
                for (n, p) in h.pulls(i, look, &trade.common).iter().take(3).enumerate() {
                    out.push((format!("{shelf}.to{n}.{}.top", name(p.desk)), p.top));
                    out.push((format!("{shelf}.to{n}.{}.lacks", name(p.desk)), p.lacks));
                }
            }
        }
        Some(Seat::Carrier(c)) => {
            let Some(c) = trade.carriers.get(*c as usize) else { return out };
            let kinds = look.facts.way_kinds.rows();
            for (k, w) in c.work.iter().enumerate().filter(|(_, w)| w.km > 0.0 || w.people > 0.0) {
                out.push((format!("{}.km_a_day", kinds[k].name), w.km as f64));
                out.push((format!("{}.sound", kinds[k].name), w.sound as f64));
                out.push((format!("{}.yard", kinds[k].name), w.yard[0] as f64));
                out.push((format!("{}.wait_days", kinds[k].name), w.wait_days as f64));
                out.push((format!("{}.fed", kinds[k].name), c.fed_on[k] as f64));
                out.push((format!("{}.tonne_km", kinds[k].name), c.fares[k].rate.tonne_km));
                out.push((format!("{}.tonne_load", kinds[k].name), c.fares[k].rate.tonne_load));
                // A kilometre of the vehicle it sends, taken apart.
                let Some(sends) = kinds[k].carriers.get(c.fares[k].rate.carrier as usize) else { continue };
                let km = seen_from(look, &trade.common, c.town, c.habit.patience.max(0.0), &|_| true, &c.drawn(look, &trade.common), |sees| driven(sees, k, c.fares[k].rate.carrier as usize, sends));
                for (part, x) in [("hands", km.hands), ("burns", km.burns), ("vehicle", km.vehicle), ("waiting", km.waiting), ("keeps", km.keeps)] { out.push((format!("{}.{}.{part}", kinds[k].name, sends.name), x)); }
            }
            // Which part of the work the horses do, and which the oxen.
            for (b, part) in trade.common.manger.beasts.iter().zip(c.drawn(look, &trade.common)) { out.push((format!("drawn.{}", look.facts.goods[b.good].name), part)); }
            for (k, x) in [("wait_days", c.wait_days as f64), ("waits_h", c.waits_h as f64), ("rush", c.rush(look)), ("fed", c.fed as f64), ("hired", c.jobs.hours())] { out.push((k.to_string(), x)); }
        }
        None | Some(Seat::Ended) => {}
    }
    out
}
