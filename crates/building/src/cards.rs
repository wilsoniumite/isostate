//! What a project, a company and a way say for themselves on their cards, beyond what
//! stands on the board already.

use crate::account::Account;
use crate::company::{Company, Standing};
use crate::links::income;
use crate::project::{Over, Project};
use crate::unforeseen::CameOut;
use crate::Building;
use base::*;
use board::{Block, Card, Fact, Look, Thing, Value};

fn fact(term: &'static str, value: Value) -> Block { Block::Fact(Fact { term: Word::new(term), value, parts: Vec::new(), measure: None }) }
fn number(term: &'static str, n: f64, unit: Unit) -> Block { fact(term, Value::Number(n, unit)) }
fn said(term: &'static str, s: &Said) -> Block { fact(term, Value::Said(s.clone())) }

/// A list of goods with how much of each, the largest first.
fn goods(term: &'static str, list: impl Iterator<Item = (GoodId, f64)>) -> Option<Block> {
    let to: Vec<(Thing, Option<Said>)> = list.take(8).map(|(g, n)| (Thing::Good(g), Some(Said::new("building.so_much").with(Arg::Amount(g, Amount::from_f64(n)))))).collect();
    (!to.is_empty()).then(|| Block::Links { term: Word::new(term), to })
}

/// The parts of a building are named in the facts; the three of a line are this part's own.
fn stage_name(name: &str) -> Said {
    match name {
        "earth" => Said::new("building.stage.earth"),
        "over and under" => Said::new("building.stage.over_and_under"),
        "surface" => Said::new("building.stage.surface"),
        "all" => Said::new("building.stage.all"),
        other => Said::new("building.stage.part").with(Arg::Name(other.to_string())),
    }
}

/// Who somebody is, as a thing that can be clicked. A council and the state have no card
/// of their own; the town has.
fn whose(who: Party) -> Value {
    match who {
        Party::Group(g) => Value::Thing(Thing::Group(g)),
        Party::Works(w) => Value::Thing(Thing::Works(w)),
        Party::Firm(f) => Value::Thing(Thing::Firm(f)),
        Party::Bank(b) => Value::Thing(Thing::Bank(b)),
        Party::Project(p) => Value::Thing(Thing::Project(p)),
        Party::Council(t) => Value::Said(Said::new("building.who.council").with(Arg::Town(t))),
        Party::Farms(t) => Value::Said(Said::new("building.who.farmers").with(Arg::Town(t))),
        Party::State => Value::Said(Said::new("building.who.state")),
        Party::Merchant(_) => Value::Said(Said::new("building.who.merchant")),
        Party::Hand => Value::Said(Said::new("building.who.player")),
        Party::Nobody => Value::Said(Said::new("building.who.nobody")),
    }
}

impl Building {
    pub(crate) fn card_of(&self, look: &Look, thing: Thing) -> Option<Card> {
        let blocks = match thing {
            Thing::Project(id) => {
                if let Some(p) = self.project(id) {
                    self.of_project(look, p)
                } else if let Some(c) = self.companies.iter().find(|c| c.id == id) {
                    self.of_company(look, c)
                } else if let Some(a) = self.past.get(&id) {
                    of_account(a)
                } else {
                    let m = self.menders.iter().find(|m| m.id == id)?;
                    vec![
                        said("building.card.what", &Said::new("building.what.menders").with(Arg::Town(m.town))),
                        number("building.card.orders", m.orders.len() as f64, Unit::Count),
                        number("building.card.mended_a_year", m.a_year, Unit::PoundsAYear),
                        number("building.card.coin", m.purse.map_or(0.0, |p| look.books.can_pay(p).to_f64()), Unit::Pounds),
                        number("building.card.done_of_it", if m.closed[0] > 0.0 { 1.0 - m.closed[1..].iter().sum::<f64>() / m.closed[0] } else { 1.0 }, Unit::Share),
                        number("building.card.held", m.held(), Unit::Pounds),
                        number("building.card.went_home", m.home, Unit::PoundsAYear),
                        Block::Links { term: Word::new("building.card.masters"), to: look.books.owners(m.party()).into_iter().filter_map(|o| if let Party::Group(g) = o.1 { Some((Thing::Group(g), None)) } else { None }).collect() },
                    ]
                }
            }
            Thing::Link(id) => self.of_link_card(look, id)?,
            Thing::Town(id) => self.of_town(look, id)?,
            Thing::Site(id) => of_account(self.past.get(self.of_site.get(&id)?)?),
            _ => return None,
        };
        Some(Card { of: thing, blocks })
    }

    fn of_project(&self, look: &Look, p: &Project) -> Vec<Block> {
        let coin = p.purse.map_or(0.0, |x| look.books.can_pay(x).to_f64());
        let mut out = vec![
            said("building.card.why", &p.plan.why),
            fact("building.card.for", whose(p.plan.for_whom)),
            Block::Sum {
                term: Word::new("building.card.bill"),
                lines: vec![(Word::new("building.card.spent"), p.spent.to_f64()), (Word::new("building.card.still_to_pay"), p.still_to_pay(look))],
                beside: None,
                unit: Unit::Pounds,
            },
        ];
        out.extend(thought_and_true(p.unforeseen.thought, p.spent.to_f64() + p.still_to_pay(look), &p.unforeseen.came_out));
        out.extend([
            number("building.card.coin", coin, Unit::Pounds),
            number("building.card.brings", p.plan.a_year.to_f64(), Unit::PoundsAYear),
            number("building.card.return_on_rest", p.return_on_rest(look), Unit::ShareAYear),
        ]);
        if let Some(w) = &p.why { out.push(said("building.card.waits_for", w)); }
        if p.at_home.is_some() { out.push(number("building.card.at_home", p.at_home.to_f64(), Unit::Pounds)); }
        if let Some(Over::GivenUp(w)) = &p.over { out.push(said("building.card.given_up", w)); }
        if let Some(g) = p.short_of(look) { out.push(fact("building.card.short_of", Value::Thing(Thing::Good(g)))); }
        // The whole work as one bar, in weeks: what is done of each part, and the rest.
        let mut bar: Vec<(Said, f64)> = p.stages.iter().filter(|s| s.done > 0.0).map(|s| (stage_name(&s.name), s.weeks * s.done)).collect();
        bar.push((Said::new("building.stage.still_to_do"), p.stages.iter().map(|s| s.weeks * (1.0 - s.done).max(0.0)).sum()));
        out.push(Block::Shares { term: Word::new("building.card.stages"), parts: bar });
        let mut left: Vec<(GoodId, f64)> = Vec::new();
        for s in &p.stages { s.goods.iter().for_each(|(g, n)| crate::bill::put(&mut left, *g, n * (1.0 - s.done))); }
        left.retain(|l| l.1 > 1e-6);
        left.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        out.extend(goods("building.card.still_needs", left.into_iter()));
        out.push(number("building.card.hours", p.hours, Unit::Hours));
        out.push(Block::Story);
        out
    }

    fn of_company(&self, look: &Look, c: &Company) -> Vec<Block> {
        let takes: f64 = c.links.iter().map(|l| income(look, *l)).sum();
        let keeps: f64 = c.links.iter().filter_map(|l| self.costs_a_year.get(l)).map(|k| *k as f64).sum();
        let mut out = vec![
            said("building.card.why", &c.why),
            Block::Sum {
                term: Word::new("building.card.a_year"),
                lines: vec![(Word::new("building.card.tolls"), takes), (Word::new("building.card.upkeep"), -keeps)],
                beside: None,
                unit: Unit::PoundsAYear,
            },
            number("building.card.coin", c.purse.map_or(0.0, |p| look.books.can_pay(p).to_f64()), Unit::Pounds),
            number("building.card.laid_out", c.laid_out, Unit::Pounds),
            Block::Links { term: Word::new("building.card.lines"), to: c.links.iter().map(|l| (Thing::Link(*l), None)).collect() },
        ];
        if let Some(r) = &c.raising {
            // What it asks people for, and what has come.
            let came: f64 = r.came.iter().map(|x| x.1.to_f64()).sum();
            out.push(Block::Sum {
                term: Word::new("building.card.raising"),
                lines: vec![(Word::new("building.card.asked_for"), r.wants), (Word::new("building.card.came_in"), came)],
                beside: None,
                unit: Unit::Pounds,
            });
            out.push(number("building.card.stake_earns", r.earns, Unit::ShareAYear));
        }
        // Their parts are of all of them together, whatever they add up to.
        let owners: Vec<(Said, f64)> = look
            .books
            .owners(c.party())
            .into_iter()
            .map(|(_, who, _, parts)| {
                let name = match who {
                    Party::Group(g) => Said::new("building.who.group").with(Arg::Group(g)),
                    Party::Firm(f) => Said::new("building.who.firm").with(Arg::Firm(f)),
                    Party::Bank(b) => Said::new("building.who.bank").with(Arg::Bank(b)),
                    _ => Said::new("building.who.others"),
                };
                (name, parts as f64)
            })
            .collect();
        if !owners.is_empty() { out.push(Block::Shares { term: Word::new("building.card.owners"), parts: owners }); }
        out.push(Block::Story);
        out
    }

    /// What lies in its streets, who rides through them, and what the river has cost it.
    fn of_town(&self, look: &Look, id: TownId) -> Option<Vec<Block>> {
        let mut out = Vec::new();
        for n in self.nets.iter().filter(|n| n.town == id && n.metres > 0.0) {
            let joined = look.board.living.get(id).map_or(0.0, |l| l.joined.iter().filter(|j| look.facts.goods[j.0].laid_as == Some(n.build)).map(|j| j.1).fold(0.0, f32::max));
            let said_of = Said::new("building.net.lies").with(Arg::Build(n.build)).with(Arg::Number(n.metres / 1000.0, Unit::Kilometres)).with(Arg::Number(n.streets.len() as f64, Unit::Count)).with(Arg::Number(n.homes as f64, Unit::Count));
            // Of what all pay for by their rates nobody keeps a list of who is joined.
            let of = if n.charge > 0.0 { said_of.with(Arg::Phrase(Word::new("building.net.joined"))).with(Arg::Number(joined as f64, Unit::Share)) } else { said_of.with(Arg::Phrase(Word::new("building.net.by_rates"))).with(Arg::Number(n.reach[0] as f64, Unit::Share)) };
            out.push(said("building.card.net", &of));
            if n.charge > 0.0 { out.push(number("building.card.net_charge", n.charge as f64, Unit::PoundsAYear)); }
        }
        for t in self.trams.iter().filter(|t| t.town == id) { out.push(number("building.card.tram", t.riders as f64, Unit::Count)); }
        let riders: f64 = self.buses.iter().filter(|b| b.town == id).map(|b| b.riders as f64).sum();
        if riders > 0.0 { out.push(number("building.card.bus", riders, Unit::Count)); }
        let (cost, floods) = self.rivers.iter().filter(|(p, _)| p.1.is_some_and(|s| s.town == id)).fold((0.0, 0u32), |s, (_, r)| (s.0 + r.a_year, s.1 + r.floods as u32));
        if floods > 0 { out.push(said("building.card.floods", &Said::new("building.flood.remembered").with(Arg::Number(floods as f64, Unit::Count)).with(Arg::Coin(Coin::from_f64(cost))))); }
        for w in self.walls.iter().filter(|w| w.before.is_some_and(|s| s.town == id) && w.metres > 0.0) { out.push(number("building.card.wall", w.high_m as f64, Unit::Metres)); }
        // Who mends its roofs and roads.
        if let Some(m) = self.menders.iter().find(|m| m.town == id) { out.push(Block::Links { term: Word::new("building.card.menders"), to: vec![(Thing::Project(m.id), None)] }); }
        (!out.is_empty()).then_some(out)
    }

    fn of_link_card(&self, look: &Look, id: LinkId) -> Option<Vec<Block>> {
        let l = look.ways.links.get(id)?;
        let mut out = vec![
            fact("building.card.owner", whose(l.owner)),
            number("building.card.takes", income(look, id), Unit::PoundsAYear),
        ];
        if let Some(k) = self.costs_a_year.get(&id) { out.push(number("building.card.upkeep", *k as f64, Unit::PoundsAYear)); }
        if let Some(b) = self.behind.get(&crate::menders::Minded::Link(id)).filter(|b| **b > 1.0) { out.push(number("building.card.behind", *b as f64, Unit::Years)); }
        if let Some(a) = self.of_link.get(&id).and_then(|p| self.past.get(p)) { out.extend(of_account(a)); }
        Some(out)
    }

    /// How the ways and yards of a town stand, for the check at the end of a month.
    pub(crate) fn faults(&self, look: &Look) -> Vec<String> {
        let mut out = Vec::new();
        if !self.live.is_sorted_by_key(|p| p.id) { out.push("building: projects are out of order".to_string()); }
        for p in &self.live {
            if p.stages.iter().any(|s| !(0.0..=1.0).contains(&s.done)) { out.push(format!("building: project {} has done more than all of a stage", p.id.0)); }
            if p.spent.0 < 0 { out.push(format!("building: project {} has spent less than nothing", p.id.0)); }
            if let Some(purse) = p.purse { if look.books.purse(purse).owner != p.party() { out.push(format!("building: project {} pays from somebody else's purse", p.id.0)); } }
        }
        for c in &self.companies {
            if (c.standing == Standing::Raising) != c.raising.is_some() { out.push(format!("building: company {} does not know whether it is asking for coin", c.id.0)); }
        }
        for m in &self.menders {
            if m.orders.iter().any(|o| o.goods.iter().any(|g| g.left < -1e-6) || o.hours.iter().any(|h| h.left < -1e-6)) { out.push(format!("building: the menders of town {} have done work nobody ordered", m.town.0)); }
        }
        out
    }
}

/// What it was thought to cost on the day the first spade went in, beside what it comes to, and what
/// nobody had known.
fn thought_and_true(thought: f64, comes_to: f64, came_out: &[CameOut]) -> Vec<Block> {
    if thought <= 0.0 { return Vec::new(); }
    let more: f64 = came_out.iter().map(|c| c.coin.to_f64()).sum();
    let mut out = vec![Block::Sum {
        term: Word::new("building.card.thought_and_true"),
        lines: vec![
            (Word::new("building.card.thought"), thought),
            (Word::new("building.card.more_than_thought"), more),
            (Word::new("building.card.dearer"), comes_to - thought - more),
            (Word::new("building.card.comes_to"), comes_to),
        ],
        beside: None,
        unit: Unit::Pounds,
    }];
    out.extend(what_came_out(came_out));
    out
}

fn what_came_out(came_out: &[CameOut]) -> Option<Block> {
    // Each trouble once, however often it was met.
    let mut parts: Vec<(Said, f64)> = Vec::new();
    for c in came_out.iter().filter(|c| c.coin.is_some()) {
        let (said, coin) = (c.what.said(), c.coin.to_f64());
        match parts.iter_mut().find(|p| p.0 == said) { Some(p) => p.1 += coin, None => parts.push((said, coin)) }
    }
    (!parts.is_empty()).then(|| Block::Shares { term: Word::new("building.card.came_out"), parts })
}

fn of_account(a: &Account) -> Vec<Block> {
    let mut out = vec![
        said("building.card.why", &a.why),
        fact("building.card.for", whose(a.for_whom)),
    ];
    if a.thought.is_some() && a.state == board::ProjectState::Finished {
        out.extend(thought_and_true(a.thought.to_f64(), a.cost.to_f64(), &a.came_out));
    } else {
        out.push(number("building.card.cost", a.cost.to_f64(), Unit::Pounds));
        out.push(number("building.card.first_bill", if a.thought.is_some() { a.thought } else { a.bill }.to_f64(), Unit::Pounds));
        out.extend(what_came_out(&a.came_out));
    }
    out.extend([
        fact("building.card.begun", Value::Said(Said::new("building.on_day").with(Arg::Day(a.since)))),
        fact("building.card.ended", Value::Said(Said::new("building.on_day").with(Arg::Day(a.ended)))),
        number("building.card.top_hands", a.top_hands as f64, Unit::Count),
        number("building.card.hours", a.hours as f64, Unit::Hours),
    ]);
    if let Some(b) = &a.because { out.push(said("building.card.given_up", b)); }
    out.extend(goods("building.card.went_in", a.used.iter().map(|(g, n)| (*g, *n as f64))));
    out.push(Block::Story);
    out
}
