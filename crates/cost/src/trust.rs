//! Who lets whom have goods today and be paid in some months (design page 11, "On trust").
//!
//! A tanner does not read papers. He has seen the shoemaker pay for hides before, he knows how long the shop has stood
//! there, he hears at the inn who is waiting for whose money, and he can see through the window how much leather is worked up.
//! Out of that he makes up his mind how much he would let stand out with him ([`Buyer::trusted_by`]). One rule for
//! everybody who sells, asked before each market by whoever holds it: each seller and each buyer is looked up once for all of a day's stalls. How much a house can let stand out in all, how long it
//! waits and what it asks for that is its own affair, and it says so on the board (`board::TrustLine`).
//!
//! * **By trade.** Nobody needs more on trust than he works up or sells on in the time that he is given. Somebody new
//!   gets a part of that, and more with every promise that he keeps.
//! * **By what he has.** All that he has from others is a claim on it already, as far as it is talked about.
//! * **On the slate.** A family that is short of coin has bread of the baker who knows it until pay day, or until the corn is in, and is good
//!   for as much as it earns by then.
//! * **By his word.** Whoever could not pay on some day gets nothing from anybody until that is paid, and is a new man for years.
use std::collections::BTreeMap;

use crate::given::*;
use base::*;
use board::{Block, Fact, Look, Thing, TrustLine, Value};
use books::Terms;
use judging::{On, Risked};

/// Somebody who would have goods on trust, as others see him.
#[derive(Clone, Debug)]
pub struct Buyer {
    pub who: Party,
    line: TrustLine,
    /// Whom he owes for goods, how much, and all of it together.
    owes: Vec<(Party, f64)>,
    all: f64,
    /// Years for which he has stood where he is, and months of his usual trade that he has paid for on the day, and that he has not, with anybody.
    years: f64,
    kept: f64,
    late: f64,
    /// The last day on which he could not pay. Elsewhere they hear of it later.
    failed_on: Option<Day>,
}

/// What one seller would let one buyer have.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OnTrust {
    pub most: Coin,
    /// For each pound, for the wait and for the risk.
    pub adds: f64,
    pub days: i32,
}

/// How a house stands in trade, as it wrote it on the board.
pub fn in_trade<'a>(look: &Look<'a>, who: Party) -> Option<&'a TrustLine> {
    let page = &look.board.trust;
    page.binary_search_by_key(&who, |l| l.0).ok().map(|n| &page[n].1)
}

/// None of somebody whom nobody trusts: he has no trade that anybody could see, or he is behind with somebody.
pub fn buyer(look: &Look, who: Party) -> Option<Buyer> {
    let line = *in_trade(look, who)?;
    let a_month = line.a_month.to_f64().0;
    if a_month <= 0.0 { return None; }
    let (mut owes, mut all): (Vec<(Party, f64)>, f64) = (Vec::new(), 0.0);
    for id in look.books.on_trust(who)[0] {
        let deal = look.books.deal(*id);
        let Terms::Trust { owed, .. } = deal.terms else { continue };
        // Word of that gets round, also when he was given time.
        if deal.missed > 0 { return None; }
        all += owed.to_f64();
        match owes.iter_mut().find(|o| o.0 == deal.to) {
            Some(o) => o.1 += owed.to_f64(),
            None => owes.push((deal.to, owed.to_f64())),
        }
    }
    let name = look.books.name(who).copied().unwrap_or_default();
    Some(Buyer { who, line, owes, all, years: look.day.years_since(line.since).max(0.0), kept: name.kept.to_f64() / a_month, late: name.late.to_f64() / a_month, failed_on: name.failed_on })
}

impl Buyer {
    /// How far a seller believes him, from nought to 1.
    pub fn believed_by(&self, look: &Look, seller: Party) -> f64 {
        let known = look.books.known(seller, self.who).copied().unwrap_or_default();
        self.believed(look, known, in_trade(look, seller), [look.given(&TALKED_OF), look.given(&NEW_FACE)])
    }
    /// The same for a seller who stands so in trade and has seen so much of him.
    fn believed(&self, look: &Look, known: books::Known, seller: Option<&TrustLine>, [talk, new_face]: [f64; 2]) -> f64 {
        let good = known.kept as f64 + talk * (self.kept + self.years);
        // A bad name goes as far as one is known, and no faster than other news.
        let told = |on: Day| seller.is_none_or(|s| look.board.has_heard(s.town, board::LivesOn::Business, self.line.town, on));
        let bad = known.late as f64 + if self.failed_on.is_none_or(told) { talk * self.late } else { 0.0 };
        good / (good + new_face * (1.0 + bad))
    }

    /// How much a seller would let him have today, beside what he has had already. None: not for anything.
    ///
    /// Nobody waits longer for the price of a thing than the thing itself lasts ([`waits_at_most`]): a drover has his money at the next fair,
    /// and a tanner in the summer. `pays` is what the buyer said of coin and trust ([`market::Bid::days`]).
    ///
    /// Asked some hundred thousand times a day of a grown region, and answered with no by the first thing that says so: what he owes is
    /// more than he has, or as much as anybody would let him have who believed him wholly.
    pub fn trusted_by(&self, look: &Look, seller: &Seller, lasts: i32, pays: i32) -> Option<OnTrust> {
        if seller.who == self.who { return None; }
        let gives = seller.gives;
        // Stuff for a bench is paid when what is made of it is sold, bread for the table on pay day.
        let to_live = self.line.slate > 0 && pays == market::COIN_FIRST;
        let days = if to_live { self.line.slate } else { gives.days.min(lasts) };
        let has = self.owes.iter().find(|o| o.0 == seller.who).map_or(0.0, |o| o.1);
        let talk = seller.talk;
        let others = talk * (self.all - has);
        // What he owes is off his worth already, and what he bought with it is on it. All of it stands behind his word where a
        // judge makes him hand it over, and less where none sits. Then people sell on trust to those whom they know.
        let by_worth = self.line.worth.to_f64() * seller.court - has - others;
        if by_worth <= 0.0 { return None; }
        let whole = self.line.a_month.over(days as f64);
        if whole * seller.first.max(1.0) * (1.0 + 1e-9) - has - others <= 0.0 { return None; }
        let known = seller.knows.binary_search_by_key(&self.who, |k| k.0).map_or(books::Known::default(), |at| seller.knows[at].1);
        let believed = self.believed(look, known, Some(gives), [talk, seller.new_face]);
        let by_trade = whole * maths::lerp(seller.first, 1.0, believed) - has - others;
        let most = by_trade.min(by_worth).min(gives.lets.to_f64());
        if most <= 0.0 { return None; }
        let adds = gives.asks as f64 * days as f64 / rate::YEAR + seller.loses(look, self.who) * (1.5 - believed);
        Some(OnTrust { most: Coin::from_f64(most), adds, days })
    }
}

/// Somebody who lets others have goods, as he stands on one morning: looked up once for all who come to him on that day, since at every
/// stall the same forty shops are asked of the same forty buyers.
pub struct Seller<'a> {
    pub who: Party,
    gives: &'a TrustLine,
    /// What he has seen of each buyer himself, in the order of their names.
    knows: &'a [(Party, books::Known)],
    /// Of a pound, what he reckons never to see again, by what kind of people the buyer is.
    risks: Vec<(std::mem::Discriminant<Party>, f64)>,
    talk: f64,
    new_face: f64,
    first: f64,
    /// How much of a debt a judge gets back for him ([`crate::by_court`]).
    court: f64,
}

/// None of somebody who lets nobody wait. `buyers` has one of each kind that comes today.
pub fn seller<'a>(look: &Look<'a>, who: Party, buyers: &[Party]) -> Option<Seller<'a>> {
    let gives = in_trade(look, who).filter(|l| l.lets.is_some())?;
    let risks = buyers.iter().map(|b| (std::mem::discriminant(b), risk(look, who, *b, gives))).collect();
    Some(Seller { who, gives, knows: look.books.knows(who), risks, talk: look.given(&TALKED_OF), new_face: look.given(&NEW_FACE), first: look.given(&FIRST_TRUST), court: crate::by_court(look) })
}

impl Seller<'_> {
    fn loses(&self, look: &Look, buyer: Party) -> f64 {
        let kind = std::mem::discriminant(&buyer);
        self.risks.iter().find(|r| r.0 == kind).map_or_else(|| risk(look, self.who, buyer, self.gives), |r| r.1)
    }
}

/// How long a house lets people wait: it has kept to that since anybody can remember.
fn custom(look: &Look, key: Key) -> i32 { (look.given(&TRUST_DAYS) * look.chance.who(key).why("how long it lets people wait").between(0.5, 1.5)) as i32 }

/// The same for one good, for whoever writes down the old debts of a country.
pub fn waits(look: &Look, key: Key, good: GoodId) -> i32 { custom(look, key).min(waits_at_most(look, good)) }

/// Days for which a thing is worth waiting for: half of it has spoiled by then, or it has eaten its head off. A week at the least,
/// since nobody comes to market sooner.
pub fn waits_at_most(look: &Look, good: GoodId) -> i32 {
    let Some(g) = look.facts.goods.get(good) else { return 7 };
    let spoils = if g.spoils_a_day > 0.0 { maths::ln(2.0) / g.spoils_a_day } else { f64::INFINITY };
    let eats = if g.travels == facts::Travels::OnFoot { look.given(&BEASTS_WAIT) } else { f64::INFINITY };
    spoils.min(eats).clamp(7.0, 3650.0) as i32
}

/// Of a pound that somebody lets others have, what he reckons never to see again. He begins with what those say who do the same, in his
/// town and in those of which he hears, and every pound that he gave to such people himself weighs beside that: to families, to shops, to
/// merchants.
fn risk(look: &Look, seller: Party, buyer: Party, line: &TrustLine) -> f64 {
    let [gave, lost] = look.books.with_such(seller, buyer);
    let [gave, lost] = [gave.to_f64(), lost.to_f64()];
    // What he weighs beside it himself is taken out of what the town says.
    let first = look.board.first_lost(look.givens, line.town, board::LivesOn::Business, On::Trust, look.given(&BAD_DEBTS), Risked::of(look.day, gave, lost));
    let lost = judging::expects_to_lose(first, a_years_trade(look, line), gave, lost);
    // Most debts are paid, court or none. Of the few that are not a judge gets back the greater part, and without him more
    // of each is gone. So he reckons with as many bad debts as before, and with so much more lost by each.
    let back = look.given(&GOT_BACK);
    (lost * (1.0 - back * crate::by_court(look)) / (1.0 - back).max(1e-6)).min(1.0)
}

/// What weighs as much as all that others say: so many pounds of his own trade.
fn a_years_trade(look: &Look, line: &TrustLine) -> f64 { line.a_month.a_year().0 * look.given(&LEARNT_IN) }

/// What somebody has let others have on trust in the last years and has not seen again, for whoever hears him; and by how many
/// pounds it is to be measured, in the way in which other losses are measured by what somebody owns ([`judging::Told`]).
pub fn let_have(look: &Look, seller: Party) -> Option<(Risked, f64)> {
    let line = in_trade(look, seller)?;
    let [gave, lost] = look.books.let_have(seller);
    let had = a_years_trade(look, line) / look.given(&judging::REMEMBERS);
    (gave.is_some() || lost.is_some()).then_some((Risked::of(look.day, gave.to_f64(), lost.to_f64()), had))
}

/// Would somebody take a promise that others have made, in place of coin? Says what he takes off for a year of waiting. He does when he
/// believes whoever has to pay it, or one of those who are good for it, and none of them is behind.
pub fn takes_word(look: &Look, taker: Party, deal: DealId) -> Option<f64> { takes_word_of(look, taker, deal, &mut Names::default()) }

/// What everybody can see of those who are good for some promises, looked up once: whoever pays with what others owe him asks of hundreds of promises in turn, for each of his
/// own debts, and of the same few men.
#[derive(Default)]
struct Names(BTreeMap<Party, Option<Buyer>>);

impl Names {
    fn of(&mut self, look: &Look, who: Party) -> Option<&Buyer> { self.0.entry(who).or_insert_with(|| buyer(look, who)).as_ref() }
}

fn takes_word_of(look: &Look, taker: Party, deal: DealId, names: &mut Names) -> Option<f64> {
    let d = look.books.get_deal(deal).filter(|d| d.ended.is_none() && d.behind.is_none())?;
    let Terms::Trust { backs, .. } = &d.terms else { return None };
    if d.to == taker { return None; }
    let mut good = |who: Party| names.of(look, who).map(|b| b.believed_by(look, taker));
    let his = good(d.from)?;
    // Whoever has it now puts his name on it too.
    let best = backs.iter().copied().chain([d.to]).filter(|w| *w != taker).filter_map(good).fold(his, f64::max);
    if d.from != taker && best < look.given(&KNOWN_HOUSE) { return None; }
    // Who is in no trade himself, a bank or a neighbour, goes by what is said of such debts where the payer has his house.
    let said = |town: TownId| look.board.first_lost(look.givens, town, board::LivesOn::Business, On::Trust, look.given(&BAD_DEBTS), Risked::default());
    let (asks, lost) = match in_trade(look, taker) {
        Some(l) => (l.asks as f64, risk(look, taker, d.from, l)),
        None => (look.given(&WAITING), in_trade(look, d.from).map_or(look.given(&BAD_DEBTS), |l| said(l.town))),
    };
    let year = (d.until.map_or(30, |u| (u - look.day).max(1)) as f64 / rate::YEAR).max(1.0 / rate::YEAR);
    Some(if d.from == taker { 0.0 } else { asks + lost * (1.5 - best) / year })
}

/// A month, for what is due soon.
const SOON: i32 = 30;

/// What somebody owes on trust and is owed: all of each, and what of it comes within a month. What is behind may never come, and
/// nobody counts on it. With `purse` only what is paid out of that one, or into it.
pub fn both_ways(look: &Look, who: Party, purse: Option<PurseId>) -> [f64; 4] {
    let mut sums = [0.0; 4];
    let soon = |d: &books::Deal| d.behind.is_some() || d.until.is_some_and(|u| u - look.day <= SOON);
    let [his, theirs] = look.books.on_trust(who);
    for id in his {
        let d = look.books.deal(*id);
        if let Terms::Trust { owed, .. } = d.terms
            && purse.is_none_or(|p| p == d.from_purse)
        {
            sums[0] += owed.to_f64();
            if soon(d) { sums[2] += owed.to_f64(); }
        }
    }
    for id in theirs {
        let d = look.books.deal(*id);
        if let Terms::Trust { owed, .. } = d.terms
            && d.behind.is_none()
            && purse.is_none_or(|p| p == d.to_purse)
        {
            sums[1] += owed.to_f64();
            if soon(d) { sums[3] += owed.to_f64(); }
        }
    }
    sums
}

/// What somebody in trade finds when he looks into his purse and at his shelves, in pounds.
#[derive(Clone, Copy, Debug)]
pub struct InHand {
    pub key: Key,
    pub since: Day,
    pub town: TownId,
    /// Coin that is his to lay out, and what lies on the shelves.
    pub coin: f64,
    pub stock: f64,
    /// What else he has that everybody can see, as far as it would bring anything: benches, tools, a herd.
    pub plant: f64,
    /// What goods he usually buys.
    pub a_month: ByMonth<f64>,
    /// What he likes to have in the purse beside what he has promised to pay within the month.
    pub keeps: f64,
    pub patience: f64,
    /// Of a family: in how many days it can pay what it had on the slate. Nought for a trade.
    pub slate: i32,
}

/// Since when a shop or a house has stood that is there on the evening on which an old country is laid out, in whatever year.
pub fn stood_since(look: &Look, key: Key) -> Day { look.day - (look.chance.who(key).why("how long it has stood").between(0.0, 30.0) * rate::YEAR) as i32 }

/// How somebody stands in trade, once a week: what he says on the board, and what he owes and is owed ([`both_ways`]). One sum for
/// all who sell on trust.
///
/// He lets about half of what he owns stand out with his customers, as houses of his time did, and less while he is short
/// of coin for hands, landlords and those whom he owes himself: then he sells to whoever pays today.
pub fn stand(look: &Look, who: Party, has: InHand) -> (TrustLine, [f64; 4]) {
    let ways = both_ways(look, who, None);
    let [owes, owed, soon, comes] = ways;
    let (mut debts, mut month, mut late) = (0.0, 0.0, Coin::NONE);
    for id in look.books.owes(who) {
        let deal = look.books.deal(id);
        match deal.terms {
            Terms::Trust { owed, .. } => if deal.missed > 0 { late += owed },
            Terms::Savings { .. } | Terms::Owned { .. } => {}
            Terms::Loan { owed, .. } => {
                debts += owed.to_f64();
                month += deal.behind.to_f64() + deal.a_year().a_month().0;
            }
            _ => {
                debts += deal.behind.to_f64();
                month += deal.behind.to_f64() + deal.a_year().a_month().0;
            }
        }
    }
    let needs = month + (soon - comes).max(0.0) + has.keeps;
    let spares = if needs > 0.0 { (has.coin / needs).clamp(0.0, 1.0) } else { 1.0 };
    let all = has.coin + has.stock + owed;
    let days = custom(look, has.key);
    let line = TrustLine {
        since: has.since,
        town: has.town,
        owes: Coin::from_f64(owes),
        late,
        owed: Coin::from_f64(owed),
        a_month: has.a_month.at_least_none().kept(),
        worth: Coin::from_f64((all + has.plant - owes - debts).max(0.0)),
        slate: has.slate,
        days,
        asks: has.patience.max(0.0) as f32,
        lets: Coin::from_f64((all * look.given(&STANDS_OUT) * spares - owed).max(0.0)),
    };
    (line, ways)
}

/// Whoever could not pay on the day pays as soon as he has the coin, and does not wait to be asked again: of so many pounds
/// that he can spare, first what has been waited for longest. And what falls due in the next two weeks and is not in his purse he pays
/// with what others have promised him, if whoever is to take that believes them.
pub fn pays_late(look: &Look, who: Party, mut spares: f64) -> Vec<books::BookAct> {
    let mut due: Vec<(bool, Day, DealId, f64)> = look.books.on_trust(who)[0].iter().filter_map(|&id| {
        let d = look.books.deal(id);
        match d.terms {
            Terms::Trust { owed, .. } if owed.is_some() && (d.missed > 0 || d.until.is_some_and(|u| u - look.day <= 14)) => Some((d.missed == 0, d.since, id, owed.to_f64())),
            _ => None,
        }
    }).collect();
    if due.is_empty() { return Vec::new(); }
    due.sort_unstable_by_key(|l| (l.0, l.1, l.2));
    let mut acts = Vec::new();
    let (mut has, mut names): (Option<Vec<(Day, DealId, f64)>>, Names) = (None, Names::default());
    for (in_time, _, deal, owed) in due {
        // What is not due yet waits in the purse until it is.
        let coin = owed.min(spares.max(0.0));
        if !in_time && coin >= 0.01 { acts.push(books::BookAct::Settle { deal, coin: Coin::from_f64(coin + 1e-6) }); }
        spares -= owed;
        let mut lacks = owed - coin;
        if lacks < 0.01 { continue; }
        let to = look.books.deal(deal).to;
        let has = has.get_or_insert_with(|| {
            let mut all: Vec<(Day, DealId, f64)> = look.books.on_trust(who)[1].iter().filter_map(|&id| {
                let d = look.books.deal(id);
                match d.terms {
                    Terms::Trust { owed, .. } if d.behind.is_none() && owed.is_some() => Some((d.until?, id, owed.to_f64())),
                    _ => None,
                }
            }).collect();
            all.sort_unstable_by_key(|p| (p.0, p.1));
            all
        });
        for p in has.iter_mut().filter(|p| p.2 > 0.0) {
            if lacks < 0.01 { break; }
            let Some(asks) = takes_word_of(look, to, p.1, &mut names) else { continue };
            let worth = (1.0 - asks * (p.0 - look.day).max(0) as f64 / rate::YEAR).clamp(0.0, 1.0);
            acts.push(books::BookAct::PayWith { debt: deal, with: p.1, worth: Price::from_f64(worth) });
            let takes = p.2.min(lacks / worth.max(1e-6));
            p.2 -= takes;
            lacks -= takes * worth;
        }
    }
    acts
}

/// Somebody lacks so many pounds today, and others have promised him some in a month or three. Which of those promises would the bank or
/// the attorney of the town give him coin for? The largest that is not more than he can use: whose promise, how many pounds of coin he would ask on it.
pub fn turns_to_coin(look: &Look, who: Party, town: TownId, purse: PurseId, lacks: f64) -> Option<(DealId, f64)> {
    let bank = look.board.banks.iter().find(|(_, b)| b.town == town && b.serves());
    let lender = bank.map_or(Party::Nobody, |b| Party::Bank(b.0));
    let asks = bank.map_or(look.given(&WAITING), |(_, b)| b.asks[0] as f64);
    if bank.is_some() && asks <= 0.0 { return None; }
    let least = crate::least_loan(look, town, facts::LoanKind::Safe);
    let mut names = Names::default();
    look.books.on_trust(who)[1]
        .iter()
        .filter_map(|&id| {
            let d = look.books.deal(id);
            let (Terms::Trust { owed, .. }, Some(until)) = (&d.terms, d.until) else { return None };
            // What is paid next week is not worth the walk.
            if d.to_purse != purse || d.behind.is_some() || until - look.day < 14 { return None; }
            takes_word_of(look, lender, id, &mut names)?;
            let brings = owed.to_f64() * (1.0 - asks * (until - look.day) as f64 / rate::YEAR);
            (brings >= least).then_some((id, brings.min(lacks.max(least))))
        })
        .max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0)))
}

/// How many names a card gives of each side.
const TOLD: usize = 5;

/// What a card says of goods had on trust: whom somebody owes, who owes him, when it is due, and how long he lets people wait. Nothing
/// where there is nothing to say.
pub fn card_on_trust(look: &Look, who: Party) -> Vec<Block> {
    let mut out = Vec::new();
    let number = |term: &'static str, n: f64, unit: Unit, parts: Vec<(Word, f64)>| Block::Fact(Fact { term: Word::new(term), value: Value::Number(n, unit), parts, measure: None });
    for (ids, whole, links, of) in [(look.books.owes(who), "trust.owes", "trust.owes_whom", false), (look.books.is_owed(who), "trust.owed", "trust.owed_by", true)] {
        // One line for each of them, with the first day on which something is due.
        let mut by: Vec<(Party, f64, Day, GoodId)> = Vec::new();
        let (mut all, mut late, mut soon, mut second) = (0.0, 0.0, 0.0, 0.0);
        for id in ids {
            let d = look.books.deal(id);
            let (Terms::Trust { owed, good, backs }, Some(until)) = (&d.terms, d.until) else { continue };
            let owed = owed.to_f64();
            all += owed;
            if d.missed > 0 { late += owed; } else if until - look.day <= SOON { soon += owed; }
            if !backs.is_empty() { second += owed; }
            let other = if of { d.from } else { d.to };
            match by.iter_mut().find(|b| b.0 == other) {
                Some(b) => {
                    b.1 += owed;
                    if until < b.2 { (b.2, b.3) = (until, *good); }
                }
                None => by.push((other, owed, until, *good)),
            }
        }
        if all < 0.005 { continue; }
        let parts = [("trust.late", late), ("trust.soon", soon), ("trust.later", all - late - soon), ("trust.passed_on", second)];
        out.push(number(whole, all, Unit::Pounds, parts.into_iter().filter(|p| p.1 >= 0.005).map(|(w, x)| (Word::new(w), x)).collect()));
        by.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        let to = by.into_iter().take(TOLD).map(|(other, owed, until, good)| {
            let word = if matches!(other, Party::Merchant(_)) { "trust.with_a_merchant" } else if matches!(other, Party::Farms(_)) { "trust.with_the_farms" } else if until < look.day { "trust.with_late" } else { "trust.with" };
            (thing_of(look, other), Some(Said::new(word).with(Arg::Coin(Coin::from_f64(owed))).with(Arg::Good(good)).with(Arg::Day(until))))
        });
        out.push(Block::Links { term: Word::new(links), to: to.collect() });
    }
    if let Some(line) = in_trade(look, who).filter(|l| l.lets.is_some() || l.owed.is_some()) {
        out.push(number("trust.waits", line.days as f64 / 7.0, Unit::Weeks, Vec::new()));
        out.push(number("trust.lets", line.lets.to_f64(), Unit::Pounds, Vec::new()));
    }
    if let Some(name) = look.books.name(who).filter(|n| (n.kept + n.late).is_some()) {
        out.push(number("trust.name", name.kept.to_f64() / (name.kept + name.late).to_f64().max(1e-9), Unit::Share, Vec::new()));
    }
    if !out.is_empty() { out.insert(0, Block::Heading(Word::new("trust.card"))); }
    out
}

/// Whose card tells more of somebody. Merchants and farms have none, and stand for their town.
fn thing_of(look: &Look, who: Party) -> Thing {
    match who {
        Party::Works(id) => Thing::Works(id),
        Party::Firm(id) => Thing::Firm(id),
        Party::Group(id) => Thing::Group(id),
        Party::Bank(id) => Thing::Bank(id),
        Party::Project(id) => Thing::Project(id),
        Party::Farms(town) | Party::Council(town) => Thing::Town(town),
        _ => look.books.purses_of(who).first().map_or(Thing::Region, |p| Thing::Town(look.books.purse(*p).home)),
    }
}
