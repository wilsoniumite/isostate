//! The till: counting it, writing notes beside it, paying savers and owners out of it, keeping clerks,
//! and sending what nobody here needs to a town where it is wanted.
//!
//! # A little coin, and a balance with a larger bank
//!
//! A country bank keeps in its till what may be asked for in a week. What else it has ready lies at the largest
//! bank it knows, in the town where most is bought and sold, and earns a little there. When more is asked for than lies in
//! the till it sends for some. That is cheap, and it ties the small house to the large one: when that one
//! shuts its doors, the coin of all the others is behind them. They have not lost it all, but they cannot fetch any of it, and what the
//! house that is shut cannot pay is lost to them from that week on. Everybody who has savings with them knows where they kept it (`cost::fear_for`).
//! In England from 1825 to 1827 nineteen in a hundred country houses failed whose agent in London stood, and thirty-one of those whose agent
//! fell (`comparison/reading/banks.md`).
//!
//! # What keeps the coin from sloshing
//!
//! The largest bank has nobody to keep its coin with. It looks once a month at a few banks it knows, and
//! moves half of what would make two tills equally full. It sends only where the till is
//! emptier than its own *and* savers are paid enough to be worth the trouble. The first
//! condition points one way between any two banks, so coin never runs in a ring, and it
//! vanishes as the tills draw level.
//!
//! # How much paper
//!
//! A bank means to have so many notes out that in a usual month it could pay whoever comes. Beyond that it
//! pays in coin. How much is asked for in a month it learns from what was fetched: savings that were drawn, and notes
//! that came back for coin.

use crate::found::nearness;
use crate::given;
use crate::memory::{Bank, Counted, Note, ShutIn, at, on, told};
use crate::papers::Goes;
use crate::worth::line;
use base::*;
use board::{Door, Look, Tray};
use books::{BookAct, Deal, Terms, Why};
use cost::roll::Roll;
use facts::Ware;
use judging::On;
use market::Bid;

/// Design page 7 names it.
const BANKING: &str = "banking_insurance";

impl Bank {
    /// Counts the till and goes through the ledgers, once a week. Whether a house where it kept coin of its own has shut since.
    pub fn count(&mut self, look: &Look, me: BankId) -> bool {
        let who = Party::Bank(me);
        let Some(purse) = self.purse else { return false };
        let before = self.counted;
        let days = (look.day - before.day).max(0) as f64;
        self.lost_month *= 1.0 - (days / rate::MONTH).min(1.0);
        // Notes that were brought for coin since then, and those for which there was none.
        let paper = look.books.paper(me);
        let (cashed, refused) = paper.map_or((Coin::NONE, Coin::NONE), |p| (p.cashed, p.refused));
        let fetched = cashed - std::mem::replace(&mut self.cashed, cashed);
        let in_vain = refused - std::mem::replace(&mut self.refused_notes, refused);
        // The ledgers that others kept this week.
        self.bought += (std::mem::take(&mut self.today) - self.bought) / 4.0;
        self.went_under(look, who);
        let mut now = Counted { day: look.day, till: look.books.coin(purse), notes: paper.map_or(Coin::NONE, |p| p.out), claims: in_vain, ..Counted::default() };
        let (mut stakes, mut shut_in, mut lies_open) = (Vec::new(), Vec::new(), Vec::new());
        for id in look.books.is_owed(who) {
            let deal = look.books.deal(id);
            match deal.terms {
                Terms::Loan { kind, owed, rate, .. } => {
                    now.lent[at(kind)] += owed;
                    now.loans[at(kind)] += 1;
                    let note = self.loans.entry(id).or_default();
                    if note.key != deal.key {
                        // Not lent by this bank: it came with another that has gone. Its papers
                        // were read long ago.
                        let project = if let Party::Project(p) = deal.from { Some(p) } else { None };
                        *note = Note { key: deal.key, agreed: rate, read: true, most: owed, project, looked: look.day, ..Note::default() };
                    }
                    now.doubt[at(kind)] += owed - note.good(owed);
                    if note.counts.is_none() { now.brings += owed.to_f64() * rate.to_f64(); }
                    // Interest counts as earned while a borrower keeps up, on a debt that the bank
                    // expects to see again. On a plant that is still rising it is added to the
                    // debt, and nobody can be paid with it yet.
                    if deal.missed == 0 && deal.until.is_some() && !note.waits && note.counts.is_none() {
                        self.earned += owed.to_f64() * rate.to_f64() * days / rate::YEAR;
                    }
                }
                Terms::Trust { owed, .. } => {
                    now.lent[0] += owed;
                    now.loans[0] += 1;
                    let asks = Price::from_f64(self.asks[0]);
                    let note = self.loans.entry(id).or_default();
                    // One that came back to it with another name on it, or with a bank that has gone.
                    if note.key != deal.key { *note = Note { key: deal.key, agreed: asks, read: true, most: owed, looked: look.day, ..Note::default() }; }
                    now.doubt[0] += owed - note.good(owed);
                    if note.counts.is_none() {
                        now.brings += owed.to_f64() * note.agreed.to_f64();
                        // What was taken off when it was bought is earned day by day until it is paid.
                        if deal.missed == 0 { self.earned += owed.to_f64() * note.agreed.to_f64() * days / rate::YEAR; }
                    }
                }
                // Behind doors that are shut lies so much as that house can still pay by its own count, and none of it can be fetched.
                Terms::Savings { owed } if matches!(deal.from, Party::Bank(b) if look.books.is_shut(b)) => {
                    let pays = if let Party::Bank(b) = deal.from { would_pay(look, b) } else { 1.0 };
                    shut_in.push(ShutIn { deal: id, key: deal.key, owed, good: owed.share(pays) });
                    now.shut_in += owed.share(pays);
                    now.to_banks += owed.share(pays);
                }
                // What it earns there is counted when it is paid.
                Terms::Savings { owed } => {
                    lies_open.push((id, deal.key));
                    now.to_banks += owed;
                }
                Terms::Owned { of: Party::Bank(child), .. } => stakes.push(child),
                _ => {}
            }
        }
        // A loan that is paid, or was passed on, leaves the ledger.
        self.loans.retain(|id, note| {
            let deal = look.books.deal(*id);
            deal.ended.is_none() && (note.minded || deal.to == who) && deal.key == note.key
        });
        // What is new on the list was good until the doors were shut, if it was this bank's own: it lay there at the last count, or was brought there since,
        // or it is paper of that house out of its till. A claim that came with the ledger of a house that is gone was lost by that one, and this one
        // never counted on it.
        let own = |n: &&ShutIn| !self.shut_in.iter().any(|w| w.deal == n.deal && w.key == n.key) && (self.lies_open.contains(&(n.deal, n.key)) || look.books.deal(n.deal).since >= before.day);
        let new: Vec<f64> = shut_in.iter().filter(own).map(|n| (n.owed - n.good).to_f64()).collect();
        let shut_since = !new.is_empty();
        let lost = new.into_iter().sum::<f64>() + self.lost_behind_doors(look, &shut_in);
        self.lost_month = (self.lost_month + lost).max(0.0);
        self.lost_there += lost;
        (self.shut_in, self.lies_open) = (shut_in, lies_open);
        // Coin put into a young bank counts as long as its shares do, and is lost with them.
        let lost: Coin = self.stakes.iter().filter(|s| !stakes.contains(&s.0)).map(|s| s.1).sum();
        self.lost_month += lost.to_f64();
        self.lost_there += lost.to_f64();
        self.stakes.retain(|s| stakes.contains(&s.0));
        now.to_banks += self.stakes.iter().map(|s| s.1).sum::<Coin>();
        now.away = self.away(look, me);
        now.to_banks += now.away;

        for id in look.books.owes(who) {
            let deal = look.books.deal(id);
            match deal.terms {
                Terms::Savings { owed } => {
                    now.savers += owed;
                    now.claims += deal.behind;
                    now.heads += match deal.to {
                        Party::Group(g) => look.board.groups.get(g).map_or(1.0, |g| (g.women + g.men) as f64),
                        _ => 1.0,
                    };
                }
                Terms::Job { .. } => now.wages += deal.a_year().0,
                _ => {}
            }
        }
        now.soon = before.soon;
        // How restless savings are is learnt from what went, over half a year. What comes in
        // frightens nobody, or the first savers of a young bank would scare it for a decade.
        // Coming and going being alike, twice what the goings say is the whole of it.
        if days > 0.0 && before.on_demand().is_some() {
            let went = ((before.savers - now.savers).at_least_none() + fetched).to_f64() / before.on_demand().to_f64();
            let week = days / 7.0;
            self.unrest += (2.0 * went * went / week - self.unrest) * (week / 26.0).min(1.0);
        }
        self.counted = now;
        self.clerks = Roll::of(look.books, who);
        shut_since
    }

    /// Pounds that it has lost since the last count of what lay behind shut doors then; below nothing where more came of it than it had counted on.
    fn lost_behind_doors(&self, look: &Look, now: &[ShutIn]) -> f64 {
        let known = self.shut_in.iter().map(|w| {
            let stands = now.iter().find(|n| n.deal == w.deal && n.key == w.key);
            let deal = look.books.get_deal(w.deal).filter(|d| d.key == w.key);
            let owed = match deal.map(|d| &d.terms) { Some(Terms::Savings { owed }) => *owed, _ => Coin::NONE };
            // Nobody brings coin to a house that is shut. If more is owed, the claim of a house that is gone was joined to it, and only
            // the old part of it was ever this bank's.
            let old = if owed > w.owed { w.owed.to_f64() / owed.to_f64() } else { 1.0 };
            // It was paid as much as is no longer owed. Where the house is open again all is good, and where it was wound up nothing more comes.
            let good = stands.map_or(if deal.is_some_and(|d| d.ended.is_none()) { owed } else { Coin::NONE }, |n| n.good);
            (w.good - (w.owed - owed).at_least_none()).to_f64() - good.to_f64() * old
        });
        known.sum()
    }

    /// Loans that ended with something still owed on them: the borrower was wound up, and a
    /// claim on an empty purse is worth nothing. What is written off while a borrower goes on
    /// is heard on the day itself (`fail`). Of either only that is lost now which the bank had
    /// still counted on. And of one that ended paid, though it had been marked down, the bank has back what it had not counted on.
    fn went_under(&mut self, look: &Look, who: Party) {
        let mut lost = Vec::new();
        for (id, note) in &self.loans {
            let deal = look.books.deal(*id);
            if let Some((kind, owed)) = crate::ledger::lent_as(deal)
                && deal.key == note.key
                && deal.to == who
                && deal.ended.is_some()
            {
                lost.push((kind, (note.good(owed) - note.comes_back(owed)).to_f64()));
            }
        }
        for (kind, coin) in lost { self.loses_on(kind, coin); }
    }

    /// Of all that can be asked for on demand, what may well be asked for in a month, as a share.
    pub fn month_share(&self) -> f64 { maths::sqrt(self.unrest * rate::WEEKS_IN_MONTH) }

    /// And in pounds.
    pub fn restless(&self) -> f64 { self.counted.on_demand().to_f64() * self.month_share() }

    /// Says how much of its paper there may be, and where it is taken: in its own town, and in those near by that
    /// have no bank and deal with this one.
    pub fn write_notes(&self, look: &Look, me: BankId, tray: &mut Tray) {
        let Some(purse) = self.purse else { return };
        let sound = self.counted.own().is_some() && cost::fear_for(look, me) <= 0.0;
        let most = if sound { (self.ready() / self.month_share().max(1e-3) - self.counted.savers.to_f64()).max(0.0) } else { 0.0 };
        let serves = |t: TownId| look.board.banks.iter().filter(move |(_, b)| b.town == t && b.serves()).map(|b| b.0).next();
        let mut passes = vec![self.town];
        for (t, _) in look.board.towns_alive() {
            let near = |bank: TownId| nearness(look, t, bank).filter(|n| *n >= 0.5);
            if t == self.town || near(self.town).is_none() || serves(t).is_some() { continue; }
            let best = look.board.banks.iter().filter(|(_, b)| b.serves()).filter_map(|(id, b)| Some((near(b.town)?, id))).max_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1)));
            if best.is_some_and(|b| b.1 == me) { passes.push(t); }
        }
        passes.sort_unstable();
        tray.book(Party::Bank(me), 0, BookAct::Paper { bank: me, till: purse, most: Coin::from_f64(most), passes });
    }

    /// Closes the month: the ledger is gone through, savers and owners are paid, and the bank
    /// learns from its losses. Where builders are paid on the same morning (`goes`) that is out of the till already.
    pub fn close_month(&mut self, look: &Look, me: BankId, goes: &Goes, tray: &mut Tray) {
        let who = Party::Bank(me);
        let Some(purse) = self.purse else { return };
        self.look_through(look, me, tray);
        let days = (look.day - self.paid_on).max(1) as f64;
        let (savers, own) = (self.counted.savers.to_f64(), self.counted.own().to_f64().max(0.0));

        // What borrowers paid, less the clerks. Savers and owners share it in the measure of
        // what each asks for waiting, because the owners' coin is lost first.
        let left = (self.earned - self.counted.wages * days / rate::YEAR - std::mem::take(&mut self.work)).max(0.0);
        // What its notes earned belongs to the owners alone: whoever has a note asks no interest on it, and they
        // stand behind it.
        self.savers_fear = savers_fear(look, self.town);
        let weight = own * self.patience / self.savers_ask(look).max(1e-6);
        let by_savings = left * (savers + own) / (savers + own + self.counted.notes.to_f64()).max(1e-9);
        let part = if savers > 0.0 { by_savings * savers / (savers + weight) } else { 0.0 };
        // What a pound would have been paid is known where nobody has saved any yet, and by that people decide whether to bring one.
        if savers + weight > 0.0 {
            let rate = by_savings / (savers + weight) * rate::YEAR / days;
            self.pays += (rate - self.pays) / 3.0;
        }
        if savers > 0.0 {
            let each = part / savers;
            for id in look.books.owes(who) {
                let deal = look.books.deal(id);
                let Terms::Savings { owed } = deal.terms else { continue };
                let most = owed.times(each);
                if most.is_some() {
                    tray.book(who, 0, BookAct::Pay { from: purse, to: deal.to_purse, most, why: Why::Interest });
                }
            }
        }
        self.earned = 0.0;
        self.paid_on = look.day;
        if own > 0.0 {
            let got = (left - part - self.lost[0] - self.lost[1] - self.lost_there) / own * rate::YEAR / days;
            self.owners_got += (got - self.owners_got) * (days / rate::YEAR).min(1.0);
        }
        let had = self.had(look.givens, look.day);
        let lost_there = std::mem::take(&mut self.lost_there);

        // What other bankers told him when he began counts for as much as his own money lent out for as long as he
        // remembers anything. Every pound lent since for a month weighs beside that, and so does every pound lost: a
        // bad month on three loans teaches him little, and ten bad years on a thousand all there is to know.
        for kind in Ware::LOANS {
            let k = at(kind);
            let lost = std::mem::take(&mut self.lost[k]);
            let out = (self.counted.lent[k] - self.counted.doubt[k]).to_f64() + lost.max(0.0);
            self.lived.risks(look.givens, look.day, on(kind), out.max(0.0) * days / rate::YEAR, lost);
            // And what other bankers say is what they and their like have been through, there and in the towns of which one hears.
            let said = look.board.first_lost(look.givens, self.town, board::LivesOn::Business, on(kind), told(look, kind), self.lived.risked(on(kind)));
            self.loses[k] = self.lived.loses(look.givens, look.day, on(kind), said, had);
        }

        // The same of what it keeps with other houses.
        self.lived.risks(look.givens, look.day, On::Bank, (self.counted.to_banks - self.counted.away).to_f64().max(0.0) * days / rate::YEAR, lost_there);

        self.pay_owners(look, me, purse, part + goes.out.to_f64(), tray);
        self.send(look, me, purse, goes, tray);
    }

    /// An attorney lives on what borrowers pay him for the papers. It goes to people of the town who live by such work.
    pub fn live_on_fees(&mut self, look: &Look, me: BankId, tray: &mut Tray) {
        let Some(purse) = self.purse else { return };
        self.earned = 0.0;
        // While partners are being looked for what lies here is theirs.
        if self.asks_until.is_some() { return; }
        let coin = look.books.coin(purse);
        if coin < Coin(ONE) { return; }
        use board::LivesOn::{Business, Office, Property};
        for lives in [Office, Business, Property] {
            let (mut people, mut weights) = (Vec::new(), Vec::new());
            for (id, g) in look.board.groups_in(self.town).filter(|(_, g)| g.lives_on == lives && g.women + g.men > 0) {
                people.push(id);
                weights.push((g.women + g.men) as f64);
            }
            // The same family for as long as it lives there: the office is theirs.
            if let Some(at) = look.chance.who(self.key).why("whose office it is").pick(&weights)
                && let Some(to) = look.books.purses_of(Party::Group(people[at])).first().copied()
            {
                tray.book(Party::Bank(me), 0, BookAct::Pay { from: purse, to, most: coin, why: Why::Share });
                return;
            }
        }
    }

    /// Owners leave in the bank what they put in and what its loans ask for. A twelfth of
    /// what lies there beyond that goes to them each month.
    fn pay_owners(&mut self, look: &Look, me: BankId, purse: PurseId, paid: f64, tray: &mut Tray) {
        let who = Party::Bank(me);
        let owners = look.books.owners(who);
        if owners.is_empty() {
            // A young bank that nobody has put anything into yet is nobody's. Whoever puts
            // coin in later writes down their share themselves.
            if self.put_in.is_some() { self.first_owners(look, me, purse, tray); }
            return;
        }
        // And they hold profits back until a good part of all that the house has is theirs. As long as every pound went home that the loans did not ask for, a bank whose loans had
        // been paid back had nothing of its own to lend on, and lent less every year.
        let of_all = look.given(&given::PARTNERS_OWN) * (self.counted.savers + self.counted.own().at_least_none()).to_f64();
        let keeps = self.at_stake(look).max(self.put_in.to_f64()).max(of_all);
        let over = ((self.counted.own().to_f64() - keeps) / 12.0).max(0.0);
        // It is theirs from this day on. If it is not there today it is put by as borrowers pay, and lent to
        // nobody (`lend`). A bank that lent out every pound it earned would grow for ever and never pay anybody.
        self.owners_wait = Coin::from_f64(over);
        let over = over.min((look.books.can_pay(purse) - self.counted.claims - self.counted.soon).to_f64() - paid);
        if over <= 0.0 || self.counted.claims.is_some() {
            return;
        }
        self.owners_wait -= Coin::from_f64(over);
        let shares = share_out(Coin::from_f64(over).0, &owners.iter().map(|o| o.3 as f64).collect::<Vec<_>>());
        for (owner, share) in owners.iter().zip(shares) {
            if share > 0 {
                tray.book(who, 0, BookAct::Settle { deal: owner.0, coin: Coin(share) });
            }
        }
    }

    /// In the old country nobody remembers who began it: the landlords of the place hold it,
    /// by what they have.
    fn first_owners(&self, look: &Look, me: BankId, purse: PurseId, tray: &mut Tray) {
        use board::LivesOn::{Business, Property};
        let here = |lives: board::LivesOn| -> Vec<(GroupId, f64)> {
            look.board.groups_in(self.town)
                .filter(|(_, g)| g.lives_on == lives && g.women + g.men > 0)
                .map(|(id, g)| (id, 1.0 + g.coin.to_f64().max(0.0)))
                .collect()
        };
        let mut landlords = here(Property);
        if landlords.is_empty() { landlords = here(Business); }
        let parts = share_out(1000, &landlords.iter().map(|l| l.1).collect::<Vec<_>>());
        for ((group, _), parts) in landlords.iter().zip(parts) {
            if parts > 0 { self.give_shares(look, me, purse, Party::Group(*group), parts as u32, tray); }
        }
    }

    pub fn give_shares(&self, look: &Look, me: BankId, purse: PurseId, to: Party, parts: u32, tray: &mut Tray) {
        let who = Party::Bank(me);
        let Some(to_purse) = look.books.purses_of(to).first().copied() else { return };
        let terms = Terms::Owned { of: who, parts };
        tray.book(who, 0, BookAct::Agree(promise(self.key.and(books::key_of_party(to).0), who, purse, to, to_purse, terms, look.day, 30)));
    }

    // ------------------------------------------------------------ other banks

    /// Lets idle coin go where it is wanted, and calls it back when it is wanted here.
    fn send(&mut self, look: &Look, me: BankId, purse: PurseId, goes: &Goes, tray: &mut Tray) {
        let who = Party::Bank(me);
        let all = |till: Coin, savers: Coin, own: Coin| (till.to_f64(), (savers + own.at_least_none()).to_f64().max(1.0));
        let (till, held) = all(self.counted.till, self.counted.savers, self.counted.own());
        // What somebody else's till costs it: the coach, and what is lost by such houses as far as it has heard and seen.
        let cost = look.given(&given::SENDING) + self.fears_for_what_lies_there(look);

        // From a house of which people begin to talk another bank fetches its coin like any saver.
        let mut fled = false;
        for id in look.books.is_owed(who) {
            let deal = look.books.deal(id);
            let (Terms::Savings { owed }, Party::Bank(there)) = (&deal.terms, deal.from) else { continue };
            if owed.is_some() && look.luck(self.key, "is it safe there").who(books::key_of_party(deal.from)).happens(cost::fear_for(look, there)) {
                tray.book(who, 0, BookAct::Settle { deal: id, coin: -*owed });
                fled = true;
            }
        }
        if fled { return; }

        if let Some((there, to)) = self.keeps_with(look, me) {
            // A week's asking stays in the till, twice over; the rest is safer and of more use there.
            let week = self.counted.on_demand().to_f64() * maths::sqrt(self.unrest);
            let metal = self.metal_left(look, goes).to_f64() - self.counted.claims.to_f64() - self.counted.soon.to_f64() - self.owners_wait.to_f64();
            self.elsewhere = (look.board.banks[there].pays as f64 - cost).max(0.0);
            if metal > 3.0 * week {
                self.put_with(look, me, purse, there, to, Coin::from_f64(metal - 2.0 * week), tray);
            } else if metal < week {
                self.fetch(look, me, Coin::from_f64(2.0 * week - metal), goes, tray);
            }
            return;
        }

        self.elsewhere = 0.0;
        let mut known: Vec<(BankId, PurseId, f64)> = Vec::new();
        let mut weights: Vec<f64> = Vec::new();
        for (there, l) in look.board.banks.iter() {
            if there == me || !l.serves() || cost::fear_for(look, there) > 0.0 {
                continue;
            }
            let Some(nearness) = nearness(look, self.town, l.town) else { continue };
            let gains = l.pays as f64 - cost;
            if gains <= 0.0 {
                continue;
            }
            self.elsewhere = self.elsewhere.max(gains * nearness);
            let (their_till, their_held) = all(l.till, l.owes_savers, l.own);
            let gap = till / held - their_till / their_held;
            if gap <= 0.0 {
                continue;
            }
            let Some(to) = look.books.purses_of(Party::Bank(there)).first().copied() else { continue };
            // So much would make both tills equally full.
            let level = (till * their_held - their_till * held) / (held + their_held);
            known.push((there, to, level / 2.0));
            weights.push(gains * nearness * gap);
        }

        // Builders of the town are paid in notes as long as there are any, and only what is left of silver goes to another bank.
        let goes_out = look.books.metal(purse) - self.metal_left(look, goes);
        let idle = (self.counted.free() - goes_out).to_f64() - 2.0 * self.restless() - self.lent_there(look).0;
        if idle > 0.0
            && let Some(at) = look.luck(self.key, "whom to send coin").pick(&weights)
        {
            let (there, to, much) = known[at];
            self.put_with(look, me, purse, there, to, Coin::from_f64(much.min(idle)), tray);
            return;
        }
        // Whoever is emptier than those it has lent to fetches some of it home again.
        for id in look.books.is_owed(who) {
            let deal = look.books.deal(id);
            let (Terms::Savings { owed }, Party::Bank(there)) = (&deal.terms, deal.from) else { continue };
            let Some(l) = look.board.banks.get(there) else { continue };
            let (their_till, their_held) = all(l.till, l.owes_savers, l.own);
            let level = (their_till * held - till * their_held) / (held + their_held);
            if level > 0.0 {
                let back = Coin::from_f64(level / 2.0).min(*owed);
                tray.book(who, 0, BookAct::Settle { deal: id, coin: -back });
            }
        }
    }

    /// Of a pound that lies with another bank for a year, what it reckons to lose.
    fn fears_for_what_lies_there(&self, look: &Look) -> f64 {
        let said = look.board.first_lost(look.givens, self.town, board::LivesOn::Business, On::Bank, 0.0, self.lived.risked(On::Bank));
        self.lived.loses(look.givens, look.day, On::Bank, said, self.had(look.givens, look.day))
    }

    /// The bank with which it keeps its balance: the largest that it knows and trusts, if that is larger than itself.
    fn keeps_with(&self, look: &Look, me: BankId) -> Option<(BankId, PurseId)> {
        let size = |l: &board::BankLine| l.owes_savers + l.notes + l.own;
        let mine = self.counted.on_demand() + self.counted.own();
        look.board
            .banks
            .iter()
            .filter(|(id, l)| *id != me && l.serves() && size(l) > mine && nearness(look, self.town, l.town).is_some() && cost::fear_for(look, *id) <= 0.0)
            .max_by(|a, b| size(a.1).cmp(&size(b.1)).then(b.0.cmp(&a.0)))
            .and_then(|(id, _)| Some((id, look.books.purses_of(Party::Bank(id)).first().copied()?)))
    }

    /// Sends for coin that lies at other banks, at the one that has most of it first. Before that whoever is out with some to lend
    /// comes home with it.
    fn fetch(&self, look: &Look, me: BankId, mut lacks: Coin, goes: &Goes, tray: &mut Tray) {
        for (purse, _) in self.purses_away(look, me) {
            let coin = lacks.min(look.books.coin(purse) - goes.there.get(&purse).copied().unwrap_or_default());
            if let (true, Some(till)) = (coin.is_some(), self.purse) {
                tray.book(Party::Bank(me), 0, BookAct::Pay { from: purse, to: till, most: coin, why: Why::Moved });
                lacks -= coin;
            }
        }
        // Whoever knocks at doors that are shut comes home with nothing.
        let mut there: Vec<(Coin, DealId)> = look.books.is_owed(Party::Bank(me)).into_iter().filter_map(|id| match &look.books.deal(id) {
            Deal { terms: Terms::Savings { owed }, from, .. } if owed.is_some() && !matches!(from, Party::Bank(b) if look.books.is_shut(*b)) => Some((*owed, id)),
            _ => None,
        }).collect();
        there.sort_unstable_by(|a, b| b.cmp(a));
        for (owed, id) in there {
            if !lacks.is_some() { break; }
            let coin = lacks.min(owed);
            tray.book(Party::Bank(me), 0, BookAct::Settle { deal: id, coin: -coin });
            lacks -= coin;
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn put_with(&self, look: &Look, me: BankId, purse: PurseId, there: BankId, to: PurseId, coin: Coin, tray: &mut Tray) {
        if !coin.is_some() {
            return;
        }
        let who = Party::Bank(me);
        // Coin of theirs that lies here goes back first: two banks do not both owe each other.
        if let Some(theirs) = look.books.owes(who).into_iter().find(|d| {
            let deal = look.books.deal(*d);
            deal.to == Party::Bank(there) && matches!(deal.terms, Terms::Savings { owed } if owed.is_some())
        }) {
            tray.book(who, 0, BookAct::Settle { deal: theirs, coin: -coin });
            return;
        }
        let terms = Terms::Savings { owed: coin };
        tray.book(who, 0, BookAct::Agree(promise(self.key.and(there.0 as u64), Party::Bank(there), to, who, purse, terms, look.day, 30)));
    }

    /// When savers or builders stand waiting and the till is empty, or people bring notes and there is no coin,
    /// what other banks owe is asked for at once. A house that is shut asks for all of it.
    pub fn call_home(&self, look: &Look, me: BankId, goes: &Goes, tray: &mut Tray) {
        let c = &self.counted;
        // The paper of other houses that has come in goes home to them, for coin.
        if let Some(purse) = self.purse {
            let paper: Coin = look.books.get_purse(purse).map_or(Coin::NONE, |p| p.paper.iter().map(|n| n.1).sum());
            if paper.is_some() { tray.book(Party::Bank(me), 0, BookAct::Cash { purse, of: None, most: paper }); }
        }
        if self.door == Door::Shut { return self.fetch(look, me, c.to_banks, goes, tray); }
        // Silver for a week of savers; and where some has to go to another town, for which no note will do, as much as stays at home before any of it is sent
        // (`keep_promises`).
        let silver = if goes.to_send.is_some() { Coin::from_f64(self.restless()) + goes.to_send } else { Coin::from_f64(c.on_demand().to_f64() * maths::sqrt(self.unrest)) };
        let has = self.purse.map_or(Coin::NONE, |p| look.books.can_pay(p)) - goes.out;
        let lacks = (c.claims + c.soon - has).max(c.claims + silver - self.metal_left(look, goes));
        if lacks.is_some() { self.fetch(look, me, lacks, goes, tray); }
    }

    /// Silver in the till when today's builders are paid, those of the town in notes as long as there are any.
    pub fn metal_left(&self, look: &Look, goes: &Goes) -> Coin { self.purse.map_or(Coin::NONE, |p| (look.books.metal(p) - goes.sent).min(look.books.can_pay(p) - goes.out)) }

    /// Pounds of loans agreed in this town.
    fn lent_there(&self, look: &Look) -> ByMonth<f64> {
        Ware::LOANS.iter().filter_map(|kind| line(look, self.town, look.facts.ware(Ware::Loan(*kind)))).map(|l| l.sold.to_f64()).sum()
    }

    // ------------------------------------------------------------ clerks

    /// Hours of ledgers in a year: a clerk at the counter all the year however little there is to do, since the banker himself
    /// is paid by what is left over, and so many for each saver and each loan.
    fn ledgers(&self, look: &Look) -> f64 {
        let c = &self.counted;
        (cost::year_hours(look, self.town).0
            + c.heads * look.given(&given::HOURS_A_SAVER)
            + c.loans[0] as f64 * look.given(&given::HOURS_SAFE)
            + c.loans[1] as f64 * look.given(&given::HOURS_VENTURE))
            * look.board.effects.times(Some(self.town), "office.hours", None)
    }

    /// The most that an hour in its counting house is worth to it: what its loans bring in a year, or while it is young what
    /// its partners hope to get for their money, shared over all the hours that its ledgers ask for. A till is full of
    /// other people's coin, and nobody who looks only at that sees that he pays his clerk more than the clerk's loans bring in.
    fn an_hour_is_worth(&self, look: &Look) -> Price {
        let brings = self.counted.brings.max(self.counted.own().to_f64() * self.patience);
        Price::from_f64(brings / self.ledgers(look).max(1.0))
    }

    /// What it would give for so many hours, the dearest first, and never more than they are worth to it.
    fn bids_for(&self, worth: Price, most: Price, hours: f64) -> [(Price, Amount); 4] {
        market::steps(worth, Amount::from_f64(hours), 0.5).map(|(price, much)| (price.min(most), much))
    }

    /// A bank is a till and its promises. Its counting house can be somebody else's: whoever
    /// keeps a parlour or a house with a counter and ten desks for such work sells hours of it
    /// in the town (design page 7, "Banking and insurance"), and the bank buys there what its own
    /// clerks do not do.
    pub fn buy_work(&self, look: &Look, me: BankId, tray: &mut Tray) {
        // Its own store, and not that of a house in another town that it took over.
        let (Some(purse), Some(store), Some(good), Some(clerk)) = (self.purse, look.books.store_at(Party::Bank(me), self.town), look.facts.good(BANKING), look.facts.trade("clerk")) else { return };
        let ware = look.facts.ware(Ware::Good(good));
        if !look.meets(self.town, ware) { return; }
        let c = &self.counted;
        let week = self.ledgers(look) / rate::WEEKS_IN_YEAR - self.clerks_give() * cost::WORK_DAYS / rate::WEEKS_IN_YEAR;
        if week < 0.5 { return; }
        // An hour of somebody who has the desk and the ledgers is worth no less than a clerk's.
        let worth = line(look, self.town, ware).and_then(|l| l.price.or(l.slow)).unwrap_or_else(|| Price::from_f64(cost::wage(look, self.town, clerk)));
        let spend = (worth.to_f64() * 2.0 * week).min(c.till.to_f64() / rate::WEEKS_IN_YEAR);
        tray.bid(self.town, ware, Bid {
            who: Party::Bank(me),
            purse,
            store: Some(store),
            steps: self.bids_for(worth, self.an_hour_is_worth(look), week),
            spend: Coin::from_f64(spend),
            days: 0,
            pledge: None,
        });
    }

    /// Hours a working day that its clerks give it, in whole millionths as the books have them.
    fn clerks_give(&self) -> f64 { Amount::from_f64(self.clerks.hours()).to_f64() }

    /// Hires a clerk where the ledgers have grown, on the day clerks are hired in this town.
    pub fn hire(&self, look: &Look, me: BankId, tray: &mut Tray) {
        let (Some(purse), Some(clerk)) = (self.purse, look.facts.trade("clerk")) else { return };
        let ware = look.facts.ware(Ware::Hours(clerk));
        if !look.meets(self.town, ware) {
            return;
        }
        let c = &self.counted;
        let gap = (self.ledgers(look) - self.bought * rate::WEEKS_IN_YEAR) / cost::WORK_DAYS - self.clerks_give();
        // Less than a morning a week the banker does alone.
        if gap < 0.5 {
            return;
        }
        let lacks = cost::hiring::Lacks { trade: clerk, hours: gap, worth: self.an_hour_is_worth(look).to_f64() };
        let (most, usual) = cost::hiring::names(look, self.town, &lacks, cost::hiring::Names::List);
        // Nobody is hired whose first month cannot be paid.
        let spend = (usual * 2.0 * gap).min(c.till.to_f64() * 12.0 / cost::WORK_DAYS);
        let days = look.given(&given::JOB_DAYS) * look.luck(self.key, "how long a clerk stays").between(0.5, 1.5);
        tray.bid(self.town, ware, Bid {
            who: Party::Bank(me),
            purse,
            store: None,
            steps: self.bids_for(Price::from_f64(usual), Price::from_f64(most), gap),
            spend: Coin::from_f64(spend),
            days: days as i32,
            pledge: None,
        });
    }
}

/// Of a pound that lies with a bank for a year, what those of a town reckon to lose who have coin, a mean by what each has.
pub(crate) fn savers_fear(look: &Look, town: TownId) -> f64 {
    let here = look.board.groups_in(town).filter(|(_, g)| g.coin.is_some());
    let (fear, coin) = here.fold((0.0, 0.0), |s, (_, g)| (s.0 + g.coin.to_f64() * g.loses[On::Bank as usize] as f64, s.1 + g.coin.to_f64()));
    if coin > 0.0 { fear / coin } else { 0.0 }
}

/// The part of what a house that is shut owes to savers and to whoever had its notes that it could pay if all went as it counts today.
fn would_pay(look: &Look, bank: BankId) -> f64 {
    let Some(b) = look.board.banks.get(bank) else { return 0.0 };
    let owes = (b.owes_savers + b.notes).to_f64();
    if owes > 0.0 { (1.0 + b.own.to_f64() / owes).clamp(0.0, 1.0) } else { 1.0 }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn promise(key: Key, from: Party, from_purse: PurseId, to: Party, to_purse: PurseId, terms: Terms, since: Day, every: i32) -> Deal {
    Deal { key: key.and(since.0 as i64 as u64), from, from_purse, to, to_purse, terms, since, until: None, every, behind: Coin::NONE, missed: 0, ended: None }
}
