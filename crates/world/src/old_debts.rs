//! Whom an old country owes, and who owes it, on its first morning (design page 11, "On trust").
//!
//! In a country that has traded for centuries most of what was sold in the last months has still to be paid for. The
//! smith owes the ironmonger for what he fetched in October, and the farmer owes the smith until the corn is sold. If the
//! first day opened without that, every seller would stand there for four months without the coin that he lives on, while his
//! customers had what they bought and the price of it too.
//!
//! So on the evening on which a country is laid out everybody in trade says what he buys in a usual month, and what he
//! sells ([`board::Part::engage`]), and for each month of the time that people wait one bill is written: what was had
//! then, as much of it as was not paid on the table, from one of those who sell it there. Nobody owes more than he has in the
//! purse, and nobody has let out more beside his own coin than such houses do. They have known one another for some years.

use crate::World;
use crate::paid::key_of;
use base::*;
use board::Tray;
use books::{BookAct, Deal, Terms};
use facts::Ware;
use std::collections::BTreeMap;

/// Somebody who buys or sells a good in a town, and for how many pounds in a month.
struct Side { who: Party, purse: PurseId, a_month: f64 }

impl World {
    pub(crate) fn old_debts(&mut self, trays: &[Tray]) {
        let mut stalls: BTreeMap<(TownId, GoodId), [Vec<Side>; 2]> = BTreeMap::new();
        let good_of = |ware: WareId| if let Some(Ware::Good(good)) = self.facts.wares.get(ware) { Some(*good) } else { None };
        for (town, ware, bid) in trays.iter().flat_map(|t| &t.bids) {
            let Some(good) = good_of(*ware) else { continue };
            let a_month = bid.steps.iter().map(|s| s.0.of(s.1).to_f64()).sum();
            stalls.entry((*town, good)).or_default()[0].push(Side { who: bid.who, purse: bid.purse, a_month });
        }
        for (town, ware, ask) in trays.iter().flat_map(|t| &t.asks) {
            let Some(good) = good_of(*ware) else { continue };
            stalls.entry((*town, good)).or_default()[1].push(Side { who: ask.who, purse: ask.purse, a_month: ask.least.of(ask.amount).to_f64() });
        }
        let bills = {
            let look = look!(self);
            let on_trust = look.given(&crate::given::NOT_PAID_YET);
            let out = look.given(&cost::STANDS_OUT);
            let mut owes: BTreeMap<Party, f64> = BTreeMap::new();
            let mut gave: BTreeMap<Party, f64> = BTreeMap::new();
            let mut bills: Vec<(Deal, u16)> = Vec::new();
            for ((_, good), [buyers, sellers]) in &stalls {
                let weights: Vec<f64> = sellers.iter().map(|s| s.a_month).collect();
                for b in buyers {
                    let key = key_of(&self.board, b.who).and(self.facts.ware_key(self.facts.find.good_ware[*good]).0);
                    let luck = look.chance.who(key).why("whom he owes since when");
                    for month in 0..12 {
                        // From one house in one month, and mostly from the same in the next.
                        let Some(n) = luck.nth(month / 3).pick(&weights) else { break };
                        let s = &sellers[n];
                        if s.who == b.who { continue; }
                        let days = cost::waits(&look, key_of(&self.board, s.who), *good);
                        let since = month as i32 * 30 + luck.why("fetched").nth(month).below(30) as i32;
                        if since >= days { break; }
                        let has = |p: PurseId| self.books.coin(p).to_f64();
                        let (had, given) = (owes.entry(b.who).or_default(), gave.entry(s.who).or_default());
                        let owed = (b.a_month * on_trust).min(has(b.purse) - *had).min(has(s.purse) * out / (1.0 - out) - *given);
                        // Nobody opens a page for a penny.
                        if owed < 0.01 { continue; }
                        (*had, *given) = (*had + owed, *given + owed);
                        bills.push((
                            Deal {
                                key: key.and(key_of(&self.board, s.who).0).and(month as u64),
                                from: b.who,
                                from_purse: b.purse,
                                to: s.who,
                                to_purse: s.purse,
                                terms: Terms::Trust { owed: Coin::from_f64(owed), good: *good, backs: Vec::new() },
                                since: self.day - since,
                                until: Some(self.day - since + days),
                                every: 30,
                                behind: Coin::NONE,
                                missed: 0,
                                ended: None,
                            },
                            luck.why("how often he has paid").below(12) as u16,
                        ));
                    }
                }
            }
            bills
        };
        for (deal, kept) in bills {
            let (seller, buyer, owed) = (deal.to, deal.from, if let Terms::Trust { owed, .. } = deal.terms { owed } else { Coin::NONE });
            let since = deal.since;
            self.books.act(BookAct::Agree(deal), self.day);
            self.books.old_custom(seller, buyer, kept, owed, since);
        }
    }
}
