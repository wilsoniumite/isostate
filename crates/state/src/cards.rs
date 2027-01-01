//! What a law and a public building say for themselves when they are pointed at.

use crate::{State, hall::Doing, hall::Hall, services::KINDS};
use base::*;
use board::{Block, Card, Fact, Look, Thing, Value};

const OF_KIND: [&str; KINDS] =
    ["state.kind.land", "state.kind.shopwork", "state.kind.office", "state.kind.business", "state.kind.property", "state.kind.savings", "state.kind.study"];

fn fact(term: &'static str, value: Value) -> Block {
    Block::Fact(Fact { term: Word::new(term), value, parts: Vec::new(), measure: None })
}
fn number(term: &'static str, n: impl Counted, of: Unit) -> Block { fact(term, Value::number(n, of)) }

/// Each answer with what it would have brought or cost each kind of living, a head, and how
/// many people it would have left better off.
pub(crate) fn law(s: &State, look: &Look, id: LawId) -> Option<Card> {
    let law = look.facts.laws.get(id)?;
    let line = s.book.lines.get(id)?;
    let phrase = |a: usize| Arg::Phrase(Word::from(format!("law.{}.{}", law.name, law.answers[a].name)));
    let mut blocks = vec![
        fact("state.law.in_force", Value::Said(Said::new("state.law.is").with(phrase(line.answer as usize)))),
        fact("state.law.since", Value::Said(Said::new(if line.by_hand { "state.law.by_hand" } else { "state.law.in_its_year" }).with(Arg::Year(line.since.year())))),
    ];
    blocks.push(fact("state.law.upheld", Value::Said(Said::new(match law.upheld_by { Some(facts::Upholds::Clerks) => "state.law.by.clerks", Some(facts::Upholds::Watch) => "state.law.by.watch", Some(facts::Upholds::Court) => "state.law.by.court", None => "state.law.by.state" }))));
    if let Some(told) = look.board.laws.get(id) {
        blocks.push(number("state.law.kept", told.kept as f64, Unit::Share));
        for t in &told.loose { blocks.push(fact("state.law.loose", Value::Thing(Thing::Town(*t)))); }
    }
    if crate::laws::waits_for_politics(law) { blocks.push(fact("state.law.does", Value::Said(Said::new("state.law.nothing_yet")))); }
    if law.answers.iter().any(|a| a.effects.iter().any(|e| e.what == "law.relief.to")) {
        let lines = || s.poor.rows().iter().map(|p| p.line);
        let people: f64 = look.board.towns_alive().map(|t| t.1.everybody() as f64).sum();
        blocks.push(number("state.law.poor.lacks", lines().map(|p| p.lacks as f64).sum::<f64>(), Unit::Count));
        blocks.push(number("state.law.poor.fed", lines().map(|p| p.fed as f64).sum::<f64>(), Unit::Count));
        blocks.push(number("state.law.poor.gives", lines().map(|p| p.gives.to_f64()).sum::<ByWeek<f64>>() / people.max(1.0), Unit::Pounds));
    }
    let heads = s.sums.heads();
    for (a, would) in line.would.iter().enumerate() {
        blocks.push(Block::Heading(Word::from(format!("law.{}.{}", law.name, law.answers[a].name))));
        let gains = |sign: f32| -> f64 {
            // A penny a year moves nobody.
            const A_PENNY: f32 = 1.0 / 240.0;
            s.sums.kinds.iter().zip(would).filter(|(_, w)| **w * sign > A_PENNY).map(|(k, _)| k.heads).sum::<f64>()
        };
        if heads > 0.0 {
            blocks.push(number("state.law.for", gains(1.0) / heads, Unit::Share));
            blocks.push(number("state.law.against", gains(-1.0) / heads, Unit::Share));
        }
        // What each head would have got, or paid: the parts of a sum that is nought.
        let parts: Vec<(Word, f64)> = OF_KIND.iter().zip(would).map(|(k, w)| (Word::new(*k), *w as f64)).collect();
        blocks.push(Block::Sum { term: Word::new("state.law.a_head"), lines: parts, beside: None, unit: Unit::PoundsAYear });
        if let Some(m) = line.moves.get(a) { blocks.push(number("state.law.moves", ByYear::of(*m), Unit::Pounds)); }
        if let Some(y) = law.answers[a].year { blocks.push(number("state.law.year", y as f64, Unit::Year)); }
    }
    blocks.push(Block::Story);
    Some(Card { of: Thing::Law(id), blocks })
}

/// A public building: what it cost, what it takes to keep, and how far it does its work.
pub(crate) fn site(s: &State, look: &Look, id: SiteId) -> Option<Card> {
    let halls: Vec<&Hall> = std::iter::once(&s.hall).chain(s.councils.rows().iter().map(|c| &c.hall)).collect();
    let (hall, p) = halls.into_iter().find_map(|h| h.places.iter().find(|p| p.site == id).map(|p| (h, p)))?;
    let build = look.facts.builds.get(p.build)?;
    let mut blocks = vec![
        fact("state.place.what", Value::Said(Said::new("state.place.a").with(Arg::Build(p.build)).with(Arg::Phrase(crate::build::word(p.service as usize))))),
        number("state.place.built", p.built as f64, Unit::Year),
        number("state.place.upkeep", p.upkeep, Unit::PoundsAYear),
    ];
    // What the people of the place have of it, in words.
    blocks.push(fact("state.place.gives", Value::Said(Said::new(format!("state.gives.{}", crate::services::SERVICES[p.service as usize].key)))));
    if let (Some(t), true) = (hall.town, cost::lifts_m3_s(look, p.build, p.size) > 0.0) {
        let d = cost::town_drinks(look, t);
        blocks.push(Block::Fact(Fact { term: Word::new("state.place.river"), value: Value::Number(crate::chores::river_has(look, hall, p, t), Unit::Share), parts: vec![(Word::new("state.place.river.now"), d.today), (Word::new("state.place.river.lakes"), d.lakes), (Word::new("state.place.river.wells"), d.wells), (Word::new("state.place.river.lifts"), cost::lifts_m3_s(look, p.build, hall.has(p.service as usize)))], measure: None }));
    }
    if build.rooms > 0.0 { blocks.push(number("state.place.rooms", p.size * build.rooms, Unit::Count)); }
    if p.cost > 0.0 { blocks.push(number("state.place.cost", p.cost, Unit::Pounds)); }
    match hall.chores.iter().find(|c| c.what == Doing::Place(p.site)) {
        Some(c) => {
            blocks.push(number("state.place.at_work", c.share as f64, Unit::Share));
            let words = |t: TradeId| Word::from(format!("trade.{}", look.facts.trades[t].name));
            let a_day = cost::usual_day(look.givens, look.board);
            // Those who are there: of the hours that it takes the part for which the hall has somebody.
            let parts: Vec<(Word, f64)> = c.hands.iter().map(|(t, h)| (words(*t), h / a_day * hall.filled(*t))).collect();
            let hands: f64 = parts.iter().map(|p| p.1).sum();
            blocks.push(Block::Fact(Fact { term: Word::new("state.place.hands"), value: Value::Number(hands, Unit::Count), parts, measure: None }));
            blocks.push(number("state.place.runs_on", c.cost, Unit::PoundsAYear));
            if c.paid > 0.0 { blocks.push(number("state.place.paid_by_all", c.paid, Unit::Share)); }
        }
        None => blocks.push(fact("state.place.at_work", Value::Said(Said::new("state.place.idle")))),
    }
    if let Some(t) = hall.town { blocks.push(fact("state.place.belongs", Value::Thing(Thing::Town(t)))); }
    blocks.push(Block::Story);
    Some(Card { of: Thing::Site(id), blocks })
}

/// What a hall has in mind, figure by figure, for whoever follows it (`iso-run follow --thinks`).
pub(crate) fn thinks(s: &State, look: &Look, who: Party) -> Vec<(String, f64)> {
    let (hall, more) = match who {
        Party::State if s.stands => (&s.hall, vec![("level", s.level), ("able", s.able)]),
        Party::Council(t) => {
            let Some(c) = s.councils.get(t).filter(|c| c.stands) else { return Vec::new() };
            let p = s.poor.get(t).map(|p| p.line).unwrap_or_default();
            (&c.hall, vec![("rate", c.rate), ("base", c.base), ("base.farms", s.sums.farms.get(t).copied().unwrap_or(0.0)), ("base.works", s.works_ground.get(t).copied().unwrap_or(0.0)), ("grant", c.grant), ("claim", c.claim), ("unpaid", c.unpaid), ("poor.rate", p.rate as f64), ("poor.lacks", p.lacks as f64), ("poor.fed", p.fed as f64), ("poor.gives", p.gives.to_f64().0), ("poor.bread", p.bread as f64)])
        }
        _ => return Vec::new(),
    };
    let mut out: Vec<(String, f64)> = more.into_iter().map(|(n, x)| (n.to_string(), x)).collect();
    let mut put = |name: &str, x: f64| out.push((name.to_string(), x));
    put("coin", hall.coin(look));
    put("laid_by", hall.laid_by);
    put("need", hall.need);
    put("of_law", hall.of_law);
    put("mending", hall.mending(look));
    put("cut", hall.cut as f64);
    put("asks", hall.asks);
    put("comes_in", hall.comes_in());
    for (why, much) in hall.took.0.iter().filter(|x| x.1 > 1.0) { put(&format!("took.{why:?}").to_lowercase(), *much); }
    for (why, much) in hall.spent.0.iter().filter(|x| x.1 > 1.0) { put(&format!("spent.{why:?}").to_lowercase(), *much); }
    if let Some(w) = &hall.wish { put("wish.costs", w.cost); put("wish.days", (look.day - w.since) as f64); }
    if let Some((w, since)) = &hall.rising { put("rising.costs", w.cost); put("rising.days", (look.day - *since) as f64); }
    for p in &hall.places {
        let key = crate::services::SERVICES[p.service as usize].key;
        put(&format!("{key}.size"), p.size);
        put(&format!("{key}.does"), hall.share_of(crate::hall::Doing::Place(p.site)));
    }
    for h in &hall.hands {
        let trade = &look.facts.trades[h.trade].name;
        put(&format!("wants.{trade}"), h.hours);
        put(&format!("has.{trade}"), hall.hired(h.trade));
        // Pounds for a thousand hours: what it pays those it has, and what it reckons with.
        let has = hall.hired(h.trade);
        if has > 0.0 { put(&format!("pays.{trade}"), hall.posts.a_day_of(h.trade) / has * 1000.0); }
        if let Some(town) = hall.town { put(&format!("usual.{trade}"), crate::hall::usual_wage(look, town, h.trade) * 1000.0); }
    }
    // What it reckons with for the goods it uses, in pounds a year, the dearest first.
    if let Some(town) = hall.town {
        let mut buys: Vec<(f64, GoodId)> = hall.goods.iter().filter_map(|g| Some((g.month * 12.0 * crate::hall::price(look, town, g.good)?, g.good))).collect();
        buys.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        for (pounds, good) in buys.into_iter().take(4) { put(&format!("buys.{}", look.facts.goods[good].name), pounds); }
    }
    out
}
