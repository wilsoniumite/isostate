//! How banks begin and end.
//!
//! # Before there were banks
//!
//! In every town sits an attorney who knows who has coin to spare and who wants some. He brings the two
//! together, writes the papers, minds them, and takes a few shillings for it. The coin goes straight from one neighbour to
//! the other, for years, and whoever lent it cannot have it back tomorrow (`people`, lends). Nobody makes a pound out
//! of nothing in this way. On the first day only the largest town of a region has a bank, and here or
//! there another one: in 1750 there were a dozen outside London.
//!
//! # How an attorney becomes a banker
//!
//! Once a year he looks at what he minds. How much is lent here and at what, and how much more would be taken? If somebody stood
//! between the two, paid savers a little for coin they can have back any day, and lent it out, what would be
//! left when a clerk is paid? If that is more than people ask who risk their own money, he looks for partners
//! (`TREATIES.md`, 20): coin that can be lost before a saver's is. Each group of
//! people decides for itself. When half of what he wanted has come he opens his door as a bank, and otherwise everybody
//! gets theirs back. So banks come where much is lent, and as many as that feeds, and no rule says how many.
//!
//! A bank that has lost much asks for coin of its own in the same way. After people have had their time, the bank of
//! another town puts in some of what is still lacking, if it has coin lying idle.
//!
//! When a bank has shut its doors (`fail`), another attorney sets up beside it.

use crate::given;
use crate::memory::{Bank, told};
use crate::till::promise;
use crate::Banks;
use base::*;
use crate::worth::line;
use board::{Call, Door, Happening, Look, Opening, Thing, Tray, What};
use books::{BookAct, BookDone, Terms, Why};
use facts::Ware;
use judging::Temper;

/// Tag of a founder's payment: this, and the number of the new bank.
pub(crate) const FOUNDS: u32 = 1 << 24;

/// How well a bank in one town is known in another: 1 next door, half as well at some distance,
/// and None where no road leads.
pub(crate) fn nearness(look: &Look, from: TownId, to: TownId) -> Option<f64> {
    let near = look.given(&cost::given::NEAR_KM);
    let km = look.board.routes.get(from)?.loads.get(to)?.as_ref()?.km as f64;
    Some(near / (near + km.max(0.0)))
}

/// An attorney sets up. Whoever he is, he would be this patient as a banker.
fn new_house(look: &Look, key: Key, town: TownId) -> Bank {
    let luck = look.chance.who(key).why("who runs the bank");
    let patience = Temper::draw(look.givens, luck, look.given(&cost::WAITING)).patience();
    let loses = Ware::LOANS.map(|kind| look.board.first_lost(look.givens, town, board::LivesOn::Business, crate::memory::on(kind), told(look, kind), Default::default()));
    Bank::new(key, town, look.day, patience, look.given(&given::UNREST), loses)
}

impl Banks {
    pub(crate) fn open_all(look: &Look, opening: &Opening, tray: &mut Tray) -> Banks {
        let mut banks = Banks::default();
        let people = |t: &board::FirstTown| (t.people + t.country_people) as f64;
        let largest = opening.towns.iter().enumerate().max_by(|a, b| people(a.1).total_cmp(&people(b.1)).then(b.0.cmp(&a.0))).map(|t| t.0);
        // How far the years have come from the time when one country bank served half a million people to that when there was one in every town.
        let on = ((opening.beginning.year - calendar::FIRST_YEAR) as f64 / (look.given(&given::BANKS_BY) - calendar::FIRST_YEAR as f64).max(1.0)).clamp(0.0, 1.0);
        let to_a_bank = look.given(&given::FIRST_BANKS).max(1.0) * maths::pow(look.given(&given::LATER_BANKS).max(1.0) / look.given(&given::FIRST_BANKS).max(1.0), on);
        for (i, first) in opening.towns.iter().enumerate() {
            // `towns` numbers the first towns in the order in which they were planned.
            let town = TownId::new(i);
            let key = key_of(&first.name).and(key_of("bank").0);
            let mut bank = new_house(look, key, town);
            // Nobody lands with a bank. The first in the American colonies opened in 1781, a hundred years after Philadelphia was laid out (from
            // memory). With one on the first day the farms borrowed fifteen thousand pounds in a year to dig canals among four thousand people.
            let has_one = opening.beginning.start != board::Start::NewLand && (Some(i) == largest || look.chance.who(key).why("is there a bank already").happens(people(first) / to_a_bank));
            if has_one {
                bank.door = Door::Open;
                bank.wants = Coin::from_f64(look.given(&given::FIRST_OWN));
                bank.to_come = bank.wants;
            }
            let id = banks.banks.add(bank);
            tray.book(Party::Bank(id), 0, BookAct::Open { owner: Party::Bank(id), town });
        }
        banks
    }

    /// The house in a town that people go to: its bank, or its attorney. Not one that has shut its doors.
    pub(crate) fn house_of(&self, town: TownId) -> Option<BankId> {
        self.banks.iter().find(|(_, b)| b.town == town && b.gone.is_none() && b.door != Door::Shut).map(|b| b.0)
    }

    /// In a town that has nobody who writes papers an attorney hangs out his plate, for those on the land as well: in a new town, where
    /// the only house has shut its doors, and where it went over to another by somebody's hand.
    pub(crate) fn fill_places(&mut self, look: &Look, tray: &mut Tray) {
        let without: Vec<(TownId, Key)> = look.board.towns_alive().filter(|(town, _)| self.house_of(*town).is_none()).map(|(town, t)| (town, t.key.and(key_of("bank").0))).collect();
        for (town, key) in without {
            // The one who comes after a bank that failed is another man.
            let before = self.banks.iter().filter(|(_, b)| b.town == town).count() as u64;
            let id = self.banks.add(new_house(look, if before > 0 { key.and(before) } else { key }, town));
            tray.book(Party::Bank(id), 0, BookAct::Open { owner: Party::Bank(id), town });
        }
    }

    /// Once a year an attorney asks himself whether he should be a banker: what would a pound of partners' money bring?
    fn as_a_bank(&self, look: &Look, id: BankId) -> Option<(Coin, f64)> {
        let b = &self.banks[id];
        let clerk = look.facts.trade("clerk")?;
        let part = [look.given(&given::AT_RISK_SAFE), look.given(&given::AT_RISK_VENTURE)];
        let (mut lent, mut own, mut earns) = (0.0, 0.0, 0.0);
        for (i, kind) in Ware::LOANS.iter().enumerate() {
            // What neighbours lend one another here, as far as he minds it.
            let minded: f64 = b.loans.iter().filter(|(_, n)| n.minded).map(|(d, _)| look.books.deal(*d)).map(|d| match d.terms {
                Terms::Loan { kind: k, owed, .. } if k == *kind && d.ended.is_none() => owed.to_f64(),
                _ => 0.0,
            }).sum();
            let Some(l) = line(look, b.town, look.facts.ware(Ware::Loan(*kind))) else { continue };
            // And what was asked for in vain, at one market: whoever goes home without asks for the same pounds again at the next.
            let much = minded + l.lacking().a_week().0;
            let rate = l.going.or(l.price).or(l.slow).or(l.turned_away).map_or(0.0, Price::to_f64);
            let rate = cost::interest_most(look).map_or(rate, |most| rate.min(most));
            lent += much;
            own += much * part[i];
            // They mean what their coin buys, and a loan is written in coin.
            earns += much * (rate - cost::dearer(look) - b.loses[i]);
        }
        let own = own.max(1.0);
        // A part of what he lends would be his own paper, on which nobody asks interest. How much of it people take he
        // sees from the banks he knows of, or has read of.
        let (notes, savers) = look.board.banks.iter().filter(|(_, b)| b.serves()).fold((0.0, 0.0), |s, (_, b)| (s.0 + b.notes.to_f64(), s.1 + b.owes_savers.to_f64()));
        let paper = if notes + savers > 0.0 { notes / (notes + savers) } else { look.given(&given::IN_NOTES) };
        let savers_ask = judging::asks(look.given(&given::SAVERS_ASK), crate::till::savers_fear(look, b.town));
        let costs = savers_ask * (lent - own).max(0.0) * (1.0 - paper) + cost::year_hours(look, b.town).0 * cost::wage(look, b.town, clerk);
        Some((Coin::from_f64(own), (earns - costs) / own))
    }

    /// Attorneys who would be bankers, and what became of those who asked for partners.
    pub(crate) fn become_banks(&mut self, look: &Look, tray: &mut Tray) {
        let attorneys: Vec<BankId> = self.banks.iter().filter(|(_, b)| b.gone.is_none() && b.door == Door::Notary && b.purse.is_some()).map(|b| b.0).collect();
        for id in attorneys {
            let b = &self.banks[id];
            let who = Party::Bank(id);
            let Some(purse) = b.purse else { continue };
            if let Some(until) = b.asks_until {
                // Whoever joined has paid by the day after the list closed.
                if look.day <= until + 2 { continue; }
                let enough = b.put_in.to_f64() >= b.wants.to_f64() * look.given(&given::OPENS_WITH);
                if enough { self.opens(look, id, tray); } else { self.gives_back(look, id, purse, tray); }
                self.banks[id].asks_until = None;
                continue;
            }
            if !look.turn(b.key, 365, "thinks of a bank") { continue; }
            let Some((own, earns)) = self.as_a_bank(look, id) else { continue };
            if earns <= b.patience { continue; }
            let (town, until) = (b.town, look.day + look.given(&given::ASKS_DAYS) as i32);
            let why = Said::new("banks.stake.begins").with(Arg::Town(town));
            tray.call(Call::Stake { by: who, purse, town, coin: own, earns, parts: 1000, until, why, gains: None, whose: None });
            let b = &mut self.banks[id];
            (b.wants, b.put_in, b.good_for, b.asks_until) = (own, Coin::NONE, Coin::NONE, Some(until));
        }
    }

    fn opens(&mut self, look: &Look, id: BankId, tray: &mut Tray) {
        let b = &mut self.banks[id];
        b.door = Door::Open;
        b.since = look.day;
        b.wants = b.put_in;
        b.owners_got = b.patience;
        b.earned = 0.0;
        b.paid_on = look.day;
        tray.tell(Happening {
            day: look.day,
            what: What::FirmFounded,
            of: vec![Thing::Bank(id), Thing::Town(b.town)],
            at: look.board.towns.get(b.town).map(|t| t.middle),
            said: Said::new("banks.opens").with(Arg::Town(b.town)).with(Arg::Coin(b.put_in)),
            because: Some(Said::new("banks.opens.much_is_lent")),
            weight: 3.0,
        });
    }

    /// Too few joined. Each gets back what he put in.
    fn gives_back(&mut self, look: &Look, id: BankId, purse: PurseId, tray: &mut Tray) {
        let who = Party::Bank(id);
        let b = &mut self.banks[id];
        let owners = look.books.owners(who);
        let came = std::mem::take(&mut b.put_in).min(look.books.coin(purse));
        let shares = share_out(came.0, &owners.iter().map(|o| o.3 as f64).collect::<Vec<_>>());
        for ((deal, _, to, _), share) in owners.into_iter().zip(shares) {
            if share > 0 { tray.book(who, 0, BookAct::Pay { from: purse, to, most: Coin(share), why: Why::Founded }); }
            tray.book(who, 0, BookAct::End { deal });
        }
        b.wants = Coin::NONE;
    }

    /// Takes over purses that have been opened, and puts in the coin the old country begins
    /// with.
    pub(crate) fn move_in(&mut self, look: &Look, tray: &mut Tray) {
        for (id, bank) in self.banks.iter_mut() {
            if bank.gone.is_some() || bank.purse.is_some() {
                continue;
            }
            let who = Party::Bank(id);
            let Some(purse) = look.books.purses_of(who).first().copied() else { continue };
            bank.purse = Some(purse);
            if bank.to_come.is_some() {
                tray.book(who, 0, BookAct::Coin { purse, coin: bank.to_come });
                bank.put_in = std::mem::take(&mut bank.to_come);
                bank.good_for = bank.put_in;
            }
        }
    }

    /// Banks that own less than they want to begin with ask for it, once a month each and not
    /// while people are still thinking it over.
    pub(crate) fn find_founders(&mut self, look: &Look, tray: &mut Tray) {
        // What was put in and is lost counts no more. Without this a bank that had lost nearly all would still seem to have
        // what it began with, would ask nobody, and would lend to nobody for as long as it stood.
        for b in self.banks.rows_mut() {
            // Not before its first coin has been counted.
            if b.gone.is_some() || b.door != Door::Open || b.counted.day <= b.since + 7 { continue; }
            let own = b.counted.own().at_least_none();
            if own.to_f64() < b.put_in.to_f64() * look.given(&given::LOST_MUCH) { b.put_in = own; }
            // It has all that it asked for. When it needs some again people are asked first again, and other banks after them.
            if b.put_in >= b.wants { b.asks_until = None; }
        }
        let seeking: Vec<BankId> = self
            .banks
            .iter()
            .filter(|(_, b)| b.gone.is_none() && b.door == Door::Open && b.purse.is_some() && b.put_in < b.wants)
            .filter(|(_, b)| b.asks_until.is_none_or(|until| look.day >= until) && look.turn(b.key, 30, "looks for a founder"))
            .map(|b| b.0)
            .collect();
        for child in seeking {
            let b = &self.banks[child];
            let (town, key, asked) = (b.town, b.key, b.asks_until.is_some());
            let Some(purse) = b.purse else { continue };
            let mut lacks = b.wants - b.put_in;
            let who = Party::Bank(child);
            let there: u32 = look.books.owners(who).iter().map(|o| o.3).sum();
            // New coin gets as large a part of the bank as it is beside what its owners have in
            // it already. Where those have lost all of it, that is nearly the whole.
            let (own, wants) = (b.counted.own().to_f64().max(1.0), b.wants.to_f64());
            let parts = |coin: Coin| {
                let all = if there > 0 { there as f64 * coin.to_f64() / own } else { 1000.0 * coin.to_f64() / wants };
                limit::hold("banks: parts of a bank for one founder", all, 1.0, 1e6) as u32
            };

            if asked
                && let Some((parent, from_purse, can)) = self.with_coin_to_spare(look, child, lacks)
            {
                let from = Party::Bank(parent);
                tray.book(from, FOUNDS + child.0, BookAct::Pay { from: from_purse, to: purse, most: can, why: Why::Founded });
                let terms = Terms::Owned { of: who, parts: parts(can) };
                tray.book(from, 0, BookAct::Agree(promise(key.and(parent.0 as u64), who, purse, from, from_purse, terms, look.day, 30)));
                lacks -= can;
            }
            if lacks.is_some() {
                let until = look.day + look.given(&given::ASKS_DAYS) as i32;
                let why = Said::new("banks.stake.own").with(Arg::Town(town));
                tray.call(Call::Stake { by: who, purse, town, coin: lacks, earns: self.owners_get(look, child), parts: parts(lacks), until, why, gains: None, whose: None });
                self.banks[child].asks_until = Some(until);
            }
        }
    }

    /// The bank from which most can be had for a new one, the near before the far, and how much.
    /// Nobody puts more into another house than a quarter of what lies idle in their own.
    fn with_coin_to_spare(&self, look: &Look, child: BankId, lacks: Coin) -> Option<(BankId, PurseId, Coin)> {
        let town = self.banks[child].town;
        self.banks
            .iter()
            .filter(|(id, b)| *id != child && b.gone.is_none() && b.door == Door::Open)
            .filter_map(|(id, b)| {
                let can = Coin(b.counted.free().min(b.counted.own()).0 / 4).min(lacks);
                Some((nearness(look, town, b.town)? * can.to_f64(), id, b.purse?, can))
            })
            .filter(|b| b.3.is_some())
            .max_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1)))
            .map(|b| (b.1, b.2, b.3))
    }

    /// What a pound of their own has brought the owners of banks in a year, by those that are
    /// known in a town, the nearest most. Where there is none, what whoever runs this one asks
    /// for a pound of theirs.
    fn owners_get(&self, look: &Look, child: BankId) -> f64 {
        let me = &self.banks[child];
        let (mut sum, mut weight) = (0.0, 0.0);
        for (id, b) in self.banks.iter() {
            if id == child || b.gone.is_some() || b.door != Door::Open || !b.counted.own().is_some() {
                continue;
            }
            let Some(near) = nearness(look, me.town, b.town) else { continue };
            sum += b.owners_got * near;
            weight += near;
        }
        if weight > 0.0 { sum / weight } else { me.patience }
    }

    /// What a bank really paid for its share in another.
    pub(crate) fn founded(&mut self, parent: BankId, tag: u32, done: &BookDone) {
        let child = BankId(tag - FOUNDS);
        if let BookDone::Paid(coin) = done
            && coin.is_some()
            && self.banks.get(child).is_some()
            && let Some(bank) = self.banks.get_mut(parent)
        {
            bank.stakes.push((child, *coin));
        }
    }

    /// A bank whose town is gone, or that the player closes, goes to another with everything
    /// it holds and owes.
    pub(crate) fn merge(&mut self, look: &Look, from: BankId, into: Option<TownId>, tray: &mut Tray) -> bool {
        let Some(b) = self.banks.get_mut(from).filter(|b| b.gone.is_none()) else { return false };
        // One that has failed already is being wound up, and does not open again after this either.
        if b.door == Door::Shut { return b.failed.take().is_some(); }
        let door = b.door;
        let here = look.board.towns.get(self.banks[from].town).map(|t| t.middle);
        let far = |b: &Bank| match (here, look.board.towns.get(b.town)) {
            (Some(a), Some(t)) => a.far(t.middle),
            _ => f64::MAX,
        };
        let to = self
            .banks
            .iter()
            .filter(|(id, b)| *id != from && b.gone.is_none() && b.purse.is_some() && if door == Door::Notary { b.door != Door::Shut } else { b.door == Door::Open })
            .min_by(|a, b| {
                let (x, y) = (Some(a.1.town) != into, Some(b.1.town) != into);
                x.cmp(&y).then(far(a.1).total_cmp(&far(b.1))).then(a.0.cmp(&b.0))
            })
            .map(|b| b.0);
        // The only bank of a region has nobody to go to. It shuts its doors, and what it is owed is called in. An
        // attorney who has nobody to hand his papers to goes on minding them.
        let Some(to) = to else {
            if door != Door::Open { return false; }
            let why = Said::new(if into.is_some() || look.board.towns.get(self.banks[from].town).is_none_or(|t| t.gone.is_some()) { "banks.shut.town_gone" } else { "banks.shut.by_hand" });
            self.banks[from].shuts(look, from, why, tray);
            self.banks[from].failed = None;
            return true;
        };
        if door == Door::Notary {
            // Coin that partners have brought him for a bank is theirs, and there will be none.
            if let (Some(_), Some(purse)) = (self.banks[from].asks_until.take(), self.banks[from].purse) { self.gives_back(look, from, purse, tray); }
            // Whoever minded the papers of a town that is gone hands them to the next, and his few shillings with them.
            tray.book(Party::Bank(from), 0, BookAct::PassOn { from: Party::Bank(from), to: Party::Bank(to), home: self.banks[to].town });
            let b = &mut self.banks[from];
            b.gone = Some(look.day);
            b.into = Some(to);
            return true;
        }
        let (old, new) = (Party::Bank(from), Party::Bank(to));
        let own = |b: &Bank| b.counted.own().to_f64().max(0.0);
        let (theirs, ours) = (own(&self.banks[from]), own(&self.banks[to]));
        if let Some(purse) = self.banks[to].purse
            && theirs > 0.0
        {
            // Its owners get shares in the other, by what each house brings into it.
            let there: u32 = look.books.owners(new).iter().map(|o| o.3).sum();
            let all = if ours > 0.0 { there.max(1000) as f64 * theirs / ours } else { 1000.0 };
            let owners = look.books.owners(old);
            let parts = share_out(all as i64, &owners.iter().map(|o| o.3 as f64).collect::<Vec<_>>());
            for ((_, owner, to_purse, _), parts) in owners.into_iter().zip(parts) {
                if parts > 0 && owner != new {
                    let terms = Terms::Owned { of: new, parts: parts as u32 };
                    let key = self.banks[to].key.and(books::key_of_party(owner).0);
                    tray.book(new, 0, BookAct::Agree(promise(key, new, purse, owner, to_purse, terms, look.day, 30)));
                }
            }
        }
        tray.book(old, 0, BookAct::PassOn { from: old, to: new, home: self.banks[to].town });
        let b = &mut self.banks[from];
        b.gone = Some(look.day);
        b.into = Some(to);
        true
    }

    /// The ledger of a bank that is gone follows what it was about, as soon as that has been
    /// passed on and not before, or the heir would strike out loans that are not yet its own:
    /// what was noted of each loan, and the part it had in younger banks. Whoever had a part in
    /// it has one in its heir now.
    ///
    /// What it minded for others was never its own: the papers of neighbours, and whoever is still called on for a firm that failed. That goes to
    /// the house that sees to the debts of its town from now on, whether or not anybody took over its ledger.
    pub(crate) fn hand_over(&mut self, look: &Look, gone: BankId) {
        let heir = self.heir(gone);
        let minds = self.house_of(crate::on_trust::judged_in(look, self.banks[gone].town)).or(heir);
        let b = &mut self.banks[gone];
        let (loans, stakes, called) = (std::mem::take(&mut b.loans), std::mem::take(&mut b.stakes), std::mem::take(&mut b.called));
        // Whom it had last turned away is of no use to anybody any more, and would stand there when he is long dead.
        b.refused = None;
        let (minded, own): (Vec<_>, Vec<_>) = loans.into_iter().partition(|(_, note)| note.minded);
        if let Some(to) = minds {
            self.banks[to].loans.extend(minded);
            self.banks[to].called.extend(called);
        }
        let Some(to) = heir else { return };
        self.banks[to].loans.extend(own);
        self.banks[to].stakes.extend(stakes);
        for (id, bank) in self.banks.iter_mut() {
            for stake in bank.stakes.iter_mut().filter(|s| s.0 == gone) {
                stake.0 = to;
            }
            // Nobody has a part in themselves.
            bank.stakes.retain(|s| s.0 != id);
        }
    }

    /// What a bank that is gone had noted of each loan goes after its books, on the second morning. What still comes to it, and its
    /// purse, are seen to like those of everybody who is no more (`world::over`).
    pub(crate) fn follow_gone(&mut self, look: &Look) {
        let gone: Vec<BankId> = self.banks.iter().filter(|(_, b)| b.purse.is_some() && b.gone.is_some_and(|d| d < look.day - 1)).map(|b| b.0).collect();
        for id in gone {
            self.hand_over(look, id);
            self.banks[id].purse = None;
        }
    }

    /// Whoever holds today what a bank held that is gone. A bank only ever goes to one that
    /// still stood, so the way ends. By its own books, and not by [`board::now`], since the board has a bank that went this morning as it was last night. By the evening
    /// both say the same ([`board::Part::goes_by`]).
    pub(crate) fn heir(&self, mut id: BankId) -> Option<BankId> {
        while self.banks[id].gone.is_some() {
            id = self.banks[id].into?;
        }
        Some(id)
    }
}
