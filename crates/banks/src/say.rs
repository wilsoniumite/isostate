//! What a bank shows: its line on the board, and its card.

use crate::memory::{Bank, at, on, told};
use crate::papers::others_on;
use crate::{Banks, given};
use base::*;
use board::{BankLine, BanksPages, Block, Card, Door, Fact, Look, Night, Thing, Value};
use books::Terms;
use facts::LoanKind;

impl Banks {
    /// Its page of the board.
    pub fn post(&self, night: &Night, mine: &mut BanksPages) {
        // One row for every bank there ever was, each as it was last counted, so that till
        // and loans on one side and savers and owners on the other always agree.
        *mine.banks = Table::from_vec(self.banks.rows().iter().map(|b| line(night, b)).collect());
    }
}

fn line(night: &Night, b: &Bank) -> BankLine {
    let c = if b.gone.is_some() { Default::default() } else { b.counted };
    BankLine {
        key: b.key,
        town: b.town,
        door: b.door,
        till: c.till,
        notes: c.notes,
        lent: c.all_lent(),
        doubt: c.all_doubt(),
        to_banks: c.to_banks,
        owes_savers: c.savers,
        own: c.own(),
        pays: b.pays as f32,
        asks: [b.asks[0] as f32, b.asks[1] as f32],
        lends: [b.lends[0] as f32, b.lends[1] as f32],
        least: [b.least[0] as f32, b.least[1] as f32],
        lost: ByMonth::of(b.lost_month).kept(),
        refused: b.refused,
        stopped: c.claims.is_some(),
        gone: b.gone,
        into: b.into,
        lived: BankLine::RISKS.map(|on| b.lived.risked(on)),
        had: Coin::from_f64(b.had(night.givens, night.day)),
    }
}

fn fact(term: &'static str, value: f64, unit: Unit) -> Block {
    Block::Fact(Fact { term: Word::new(term), value: Value::Number(value, unit), parts: Vec::new(), measure: None })
}

impl Bank {
    /// Only what the board does not say already: how the asks come about, who owes most,
    /// whose bank it is, and what it goes by.
    pub fn card(&self, look: &Look, me: BankId) -> Card {
        let who = Party::Bank(me);
        let c = &self.counted;
        let mut blocks = vec![
            Block::Heading(Word::new("banks.card.lends")),
            Block::Shares {
                term: Word::new("banks.card.coin_is"),
                parts: vec![
                    (Said::new("banks.card.till"), c.till.to_f64()),
                    (Said::new("banks.card.safe"), c.good(LoanKind::Safe).to_f64()),
                    (Said::new("banks.card.venture"), c.good(LoanKind::Venture).to_f64()),
                    (Said::new("banks.card.other_banks"), c.to_banks.to_f64()),
                ],
            },
        ];
        for (kind, term, in_vain) in [(LoanKind::Safe, "banks.card.asks_safe", "banks.card.lends_no_safe"), (LoanKind::Venture, "banks.card.asks_venture", "banks.card.lends_no_venture")] {
            // The next pound, as if a tenth of the till had just been lent.
            let free = c.free().to_f64();
            if self.door != Door::Open { continue; }
            // What it would have to ask, where nobody may or would pay so much, says why it lends on none.
            let (lends, term) = if self.lends[at(kind)] > 0.0 { (self.lends[at(kind)], term) } else { (1.0, in_vain) };
            let Some(rate) = self.rate(look, kind, free * 0.1, free * 0.1, lends) else { continue };
            blocks.push(Block::Sum {
                term: Word::new(term),
                lines: vec![
                    (Word::new("banks.card.to_savers"), rate.savers),
                    (Word::new("banks.card.to_owners"), rate.owners),
                    (Word::new("banks.card.for_losses"), rate.losses),
                    (Word::new("banks.card.for_clerks"), rate.clerks),
                    (Word::new("banks.card.empty_till"), rate.empty_till),
                    (Word::new("banks.card.dearer"), rate.dearer),
                    (Word::new("banks.card.in_all"), rate.whole()),
                ],
                beside: None,
                unit: Unit::ShareAYear,
            });
            // Whoever may not take that takes what he may.
            let takes = self.asks[at(kind)];
            if self.lends[at(kind)] > 0.0 && takes > 0.0 && takes < rate.whole() - 5e-4 { blocks.push(fact("banks.card.takes", takes, Unit::ShareAYear)); }
        }

        if self.door == Door::Notary {
            let minds = self.loans.iter().filter(|(_, n)| n.minded).map(|(id, _)| look.books.deal(*id)).filter_map(|d| match d.terms { Terms::Loan { owed, .. } if d.ended.is_none() => Some(owed), _ => None });
            let (many, much) = minds.fold((0, Coin::NONE), |a, o| (a.0 + 1, a.1 + o));
            blocks = vec![Block::Heading(Word::new("banks.card.attorney")), fact("banks.card.minds", much.to_f64(), Unit::Pounds), fact("banks.card.minds_many", many as f64, Unit::Count)];
            blocks.push(Block::Links { term: Word::new("banks.card.town"), to: vec![(Thing::Town(self.town), None)] });
            blocks.push(Block::Story);
            return Card { of: Thing::Bank(me), blocks };
        }
        if let Some(w) = self.winding {
            blocks.push(Block::Heading(Word::new("banks.card.shut")));
            blocks.push(fact("banks.card.claims", w.claims.to_f64(), Unit::Pounds));
            blocks.push(fact("banks.card.paid_out", w.paid.to_f64(), Unit::Pounds));
            blocks.push(fact("banks.card.called", w.called.to_f64(), Unit::Pounds));
        }
        if self.door == Door::Open {
            blocks.push(fact("banks.card.notes", c.notes.to_f64(), Unit::Pounds));
            blocks.push(fact("banks.card.metal", self.purse.map_or(0.0, |p| look.books.metal(p).to_f64()), Unit::Pounds));
            blocks.push(fact("banks.card.passes", look.books.paper(me).map_or(0.0, |p| p.passes.len() as f64), Unit::Count));
            for (kind, term) in [(LoanKind::Safe, "banks.card.lends_safe"), (LoanKind::Venture, "banks.card.lends_venture")] {
                if self.lends[at(kind)] > 0.0 && self.lends[at(kind)] < 1.0 { blocks.push(fact(term, self.lends[at(kind)], Unit::Share)); }
            }
        }
        if !self.shut_in.is_empty() {
            blocks.push(fact("banks.card.shut_in", self.shut_in.iter().map(|s| s.owed).sum::<Coin>().to_f64(), Unit::Pounds));
            blocks.push(fact("banks.card.shut_in_good", c.shut_in.to_f64(), Unit::Pounds));
        }
        if c.all_doubt().is_some() { blocks.push(fact("banks.card.doubt", c.all_doubt().to_f64(), Unit::Pounds)); }
        // A house that is shut promises nothing any more, and nobody can come for anything.
        if self.door == Door::Open {
            let promised: Coin = self.loans.iter().filter(|(_, n)| n.project.is_some() && !n.minded).map(|(id, n)| match look.books.deal(*id).terms {
                Terms::Loan { lent, against, .. } => (n.most - lent - others_on(look, look.books.deal(*id).from, against, *id).1).at_least_none(),
                _ => Coin::NONE,
            }).sum();
            blocks.push(fact("banks.card.promised", promised.to_f64(), Unit::Pounds));
            blocks.push(fact("banks.card.asked_in_vain", c.claims.to_f64(), Unit::Pounds));
            blocks.push(fact("banks.card.may_be_asked", self.restless(), Unit::Pounds));
            blocks.push(fact("banks.card.patience", self.patience, Unit::ShareAYear));
            for (kind, term) in [(LoanKind::Safe, "banks.card.others_safe"), (LoanKind::Venture, "banks.card.others_venture")] {
                blocks.push(fact(term, look.board.first_lost(look.givens, self.town, board::LivesOn::Business, on(kind), told(look, kind), self.lived.risked(on(kind))), Unit::ShareAYear));
            }
            blocks.push(Block::Fact(Fact { term: Word::new("banks.card.savers_ask"), value: Value::Number(self.savers_ask(look), Unit::ShareAYear), parts: if self.savers_fear > 0.0005 { vec![(Word::new("banks.card.savers_wait"), look.given(&given::SAVERS_ASK)), (Word::new("banks.card.savers_fear"), self.savers_fear)] } else { Vec::new() }, measure: None }));
        }

        let mut owing: Vec<(Coin, Party, Coin)> = look.books.is_owed(who).into_iter().filter_map(|id| {
            let deal = look.books.deal(id);
            match deal.terms {
                Terms::Loan { owed, .. } if owed.is_some() => Some((owed, deal.from, self.loans.get(&id).map_or(owed, |n| n.good(owed)))),
                _ => None,
            }
        }).collect();
        // Whoever has borrowed eight times is one borrower.
        owing.sort_unstable_by_key(|o| o.1);
        owing.dedup_by(|b, a| { let same = a.1 == b.1; if same { (a.0, a.2) = (a.0 + b.0, a.2 + b.2); } same });
        owing.sort_unstable_by(|a, b| b.cmp(a));
        links(&mut blocks, "banks.card.borrowers", owing.into_iter().map(|(coin, p, good)| {
            let said = if good < coin { Said::new("banks.card.owes_and").with(Arg::Coin(coin)).with(Arg::Coin(good)) } else { Said::new("banks.card.owes").with(Arg::Coin(coin)) };
            (p, said)
        }));
        let owners = look.books.owners(who);
        let all: u32 = owners.iter().map(|o| o.3).sum();
        links(&mut blocks, "banks.card.owners", owners.into_iter().map(|o| {
            (o.1, Said::new("banks.card.part").with(Arg::Number(o.3 as f64 / all.max(1) as f64, Unit::Share)))
        }));
        blocks.push(Block::Links { term: Word::new("banks.card.town"), to: vec![(Thing::Town(self.town), None)] });
        blocks.push(Block::Story);
        Card { of: Thing::Bank(me), blocks }
    }
}

/// The first few that a player can go and look at.
fn links(blocks: &mut Vec<Block>, term: &'static str, who: impl Iterator<Item = (Party, Said)>) {
    let to: Vec<(Thing, Option<Said>)> = who.filter_map(|(p, said)| Some((thing(p)?, Some(said)))).take(8).collect();
    if !to.is_empty() {
        blocks.push(Block::Links { term: Word::new(term), to });
    }
}

fn thing(who: Party) -> Option<Thing> {
    match who {
        Party::Group(id) => Some(Thing::Group(id)),
        Party::Works(id) => Some(Thing::Works(id)),
        Party::Firm(id) => Some(Thing::Firm(id)),
        Party::Bank(id) => Some(Thing::Bank(id)),
        Party::Project(id) => Some(Thing::Project(id)),
        Party::Farms(town) | Party::Council(town) => Some(Thing::Town(town)),
        Party::State => Some(Thing::State),
        Party::Merchant(_) | Party::Nobody | Party::Hand => None,
    }
}

impl Bank {
    /// What it reckons with, for `iso-run follow` and `iso-run coin`: what it holds, how restless that is, and what the next tenth of the till would have to bring if it were lent.
    pub fn thinks(&self, look: &Look) -> Vec<(String, f64)> {
        if self.door != Door::Open { return Vec::new(); }
        let c = self.counted;
        let mut all: Vec<(String, f64)> = [("till", c.till), ("savers", c.savers), ("notes", c.notes), ("own", c.own()), ("lent", c.all_lent()), ("at_banks", c.to_banks), ("owners_wait", self.owners_wait)].into_iter().map(|(n, x)| (n.to_string(), x.to_f64())).collect();
        all.extend([("ready", self.ready()), ("restless", self.restless()), ("at_stake", self.at_stake(look)), ("one_name", cost::to_one_name(look, c.own())), ("pays", self.pays)].map(|(n, x)| (n.to_string(), x)));
        all.push(("most".to_string(), self.most_asked(look)));
        for (kind, name) in [(LoanKind::Safe, "safe"), (LoanKind::Venture, "venture")] {
            let much = c.free().to_f64() * 0.1;
            all.push((format!("{name}.lends"), self.lends[at(kind)]));
            all.push((format!("{name}.asks"), self.asks[at(kind)]));
            let Some(r) = self.rate(look, kind, much, much, 1.0) else { continue };
            all.extend([("savers", r.savers), ("owners", r.owners), ("losses", r.losses), ("clerks", r.clerks), ("empty_till", r.empty_till), ("dearer", r.dearer), ("at_least", r.at_least)].map(|(n, x)| (format!("{name}.{n}"), x)));
        }
        all
    }
}
