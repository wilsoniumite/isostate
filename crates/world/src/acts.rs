//! Carrying out what was put on the trays.
//!
//! Who comes first is drawn afresh every day, by asker; what one asker wants is done in the
//! order in which they asked for it. Coin and goods, the ground and the ways are three
//! books that know nothing of one another, so they are written at the same time, each by
//! one hand, since what one entry leaves is what the next one finds.
//!
//! Of the entries on coin and goods two thirds are runs, and a run touches one store. Those in stores
//! in which nothing but runs happens today are written first, all stores at once ([`runs_first`]):
//! nobody can tell whether that was before or after what others did in other stores.
//!
//! While the books of coin and goods are written, note is taken of what moved: who was
//! paid by whom and why, and what was made, used and sent where. Everything on the screen
//! about flows comes from these notes and from the trades of the markets.

use crate::World;
use crate::ear::{Ear, Heard};
use crate::paid::{Crowd, Passed};
use crate::wares::{Figures, Flow};
use crate::weighed::{Digs, Lots, Scales, Weighed};
use base::*;
use board::{Board, Call, Done, Received, Tray, Who};
use books::{Batch, BookAct, BookDone, Books, Terms, Why};
use land::{GroundAct, GroundDone, Land, Refused};
use rayon::prelude::*;
use std::borrow::Cow;
use ways::WayAct;

/// Whose turn it is, and where on which tray their wish lies.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Turn { luck: u64, tray: u32, at: u32 }

fn in_turn<A: Sync>(trays: &[Tray], list: impl Fn(&Tray) -> &[(Party, u32, A)], chance: Chance, board: &Board, turns: &mut Vec<Turn>) {
    const AT_ONCE: usize = 2048;
    turns.clear();
    for (n, tray) in trays.iter().enumerate() {
        let some = |(k, some): (usize, &[(Party, u32, A)])| {
            // Most ask for several things in a row, and draw once for all of them.
            let mut last: Option<(Party, u64)> = None;
            let one = |(i, (who, ..)): (usize, &(Party, u32, A))| {
                let luck = match last {
                    Some((before, luck)) if before == *who => luck,
                    _ => chance.who(board.key_of(*who)).draw(),
                };
                last = Some((*who, luck));
                Turn { luck, tray: n as u32, at: (k * AT_ONCE + i) as u32 }
            };
            some.iter().enumerate().map(one).collect::<Vec<Turn>>()
        };
        let list = list(tray);
        if list.len() <= AT_ONCE { turns.extend(some((0, list))); } else { turns.par_extend(list.par_chunks(AT_ONCE).enumerate().flat_map_iter(some)); }
    }
    turns.par_sort_unstable();
}

/// Takes a wish off its tray and leaves an empty one there.
fn lift<A>(lists: &mut [&mut Vec<(Party, u32, A)>], turn: &Turn, empty: A) -> (Party, u32, A) {
    let (who, tag, act) = &mut lists[turn.tray as usize][turn.at as usize];
    (*who, *tag, std::mem::replace(act, empty))
}

/// Beside a sheaf of runs: what was made and used in which town, and where scrap lies now.
#[derive(Default)]
struct Slips { flows: Vec<(TownId, GoodId, Flow, i64)>, heaps: Vec<(TownId, GoodId, StoreId)>, scales: Lots }

/// Carries out the runs in all stores that see nothing else today. For each turn the answer, or None
/// for whatever is still to be done in its turn.
fn runs_first(books: &mut Books, figures: &mut Figures, heaps: &mut crate::leavings::Heaps, board: &Board, turns: &[Turn], lists: &[&mut Vec<(Party, u32, BookAct)>], scales: Scales, weighed: &mut Lots) -> Vec<Option<BookDone>> {
    const AT_ONCE: usize = 1024;
    let act = |n: u32| { let t = &turns[n as usize]; &lists[t.tray as usize][t.at as usize].2 };
    // Stores that see something else: goods go in or out, or they get another owner or come to
    // another town.
    #[derive(Default)]
    struct Found { runs: Vec<(StoreId, u32)>, stores: Vec<StoreId>, parties: Vec<Party> }
    let found: Vec<Found> = turns
        .par_chunks(AT_ONCE)
        .enumerate()
        .map(|(k, some)| {
            let mut f = Found::default();
            for n in (0..some.len()).map(|i| (k * AT_ONCE + i) as u32) {
                match act(n) {
                    BookAct::Run { store, .. } => f.runs.push((*store, n)),
                    BookAct::Move { from, to, .. } => f.stores.extend([*from, *to]),
                    BookAct::PassOn { from, to, .. } => f.parties.extend([*from, *to]),
                    BookAct::Close { owner } | BookAct::Rehome { owner, .. } => f.parties.push(*owner),
                    _ => {}
                }
            }
            f
        })
        .collect();
    let mut busy = vec![false; books.rows()[1]];
    for f in &found {
        let theirs = f.parties.iter().flat_map(|p| books.stores_of(*p));
        for s in f.stores.iter().copied().chain(theirs) { if let Some(b) = busy.get_mut(s.index()) { *b = true; } }
    }
    let by_itself = |r: &(StoreId, u32)| !busy.get(r.0.index()).is_none_or(|b| *b) && books.get_store(r.0).is_some_and(|s| !s.closed);
    let mut runs: Vec<(StoreId, u32)> = found.par_iter().flat_map_iter(|f| f.runs.iter().copied()).filter(by_itself).collect();
    runs.par_sort_unstable();

    let what = |n: u32, id: StoreId, store: &books::Store, slips: &mut Slips| {
        let BookAct::Run { takes, gives, why, .. } = act(n) else { return Batch { takes: &[], gives: Cow::Borrowed(&[]) } };
        let more = crate::leavings::beside(board, id, store, takes, gives, *why, &mut slips.heaps);
        Batch { takes, gives: more.map_or(Cow::Borrowed(gives.as_slice()), Cow::Owned) }
    };
    let saw = |n: u32, store: &books::Store, batch: &Batch, share: f64, slips: &mut Slips| {
        let BookAct::Run { why, rest, .. } = act(n) else { return };
        scales.run(store.owner, store.town, *why, rest, batch.takes, &batch.gives, share, &mut slips.scales);
        let [takes, gives] = Flow::of_run(*why);
        let much = |a: &Amount| (a.0.max(0) as f64 * share) as i64;
        slips.flows.extend(batch.takes.iter().map(|(g, a)| (store.town, *g, takes, much(a))));
        slips.flows.extend(batch.gives.iter().map(|(g, a)| (store.town, *g, gives, much(a))));
    };
    let (shares, slips) = books.run_together(&runs, what, saw);
    for s in slips {
        // Sums of whole numbers, and a list in its own order: it is the same whoever comes first.
        for (town, good, flow, much) in s.flows { figures.flow(town, good, flow, much); }
        heaps.extend(s.heaps);
        weighed.join(s.scales);
    }
    let mut answers = vec![None; turns.len()];
    for ((_, n), share) in runs.iter().zip(shares) { answers[*n as usize] = Some(share.map_or(BookDone::Refused, BookDone::Ran)); }
    answers
}

impl World {
    /// Carries out every act on these trays, and adds the answers, and what the world has to
    /// call because of them, to `done`. Asks, bids, calls and tells stay where they are.
    pub(crate) fn carry_out(&mut self, trays: &mut [Tray], done: &mut Done) {
        let day = self.day;
        // Looked up while it still stands.
        let walls = crate::weighed::comes_down(self, trays);
        let mut weighed = Lots::default();
        let luck = Chance::new(self.seed).on(day).why("who comes first");
        let turns = watch!("carrying out/who comes first");
        let [book, ground, ways] = &mut self.bench.turns;
        in_turn(trays, |t| t.book.as_slice(), luck, &self.board, book);
        in_turn(trays, |t| t.ground.as_slice(), luck, &self.board, ground);
        in_turn(trays, |t| t.ways.as_slice(), luck, &self.board, ways);
        drop(turns);

        let (mut books, mut grounds, mut roads) = (Vec::with_capacity(trays.len()), Vec::with_capacity(trays.len()), Vec::with_capacity(trays.len()));
        for t in trays.iter_mut() {
            books.push(&mut t.book);
            grounds.push(&mut t.ground);
            roads.push(&mut t.ways);
        }
        // Whoever listens wants to hear everything in the order of the day.
        let early = if self.bench.ear.is_none() {
            let _step = watch!("carrying out/runs in many stores");
            runs_first(&mut self.books, &mut self.figures, &mut self.heaps, &self.board, book, &books, Scales::of(&self.facts, &self.board, &self.ledger), &mut weighed)
        } else {
            Vec::new()
        };
        let mut clerk = Clerk {
            books: &mut self.books,
            figures: &mut self.figures,
            coin: &mut self.coin,
            crowd: &self.bench.crowd,
            received: &mut self.bench.received,
            calls: Vec::new(),
            ended: Vec::new(),
            facts: &self.facts,
            board: &self.board,
            heaps: &mut self.heaps,
            list: Vec::new(),
            scales: Scales::of(&self.facts, &self.board, &self.ledger),
            weighed: Lots::default(),
            day,
            ear: self.bench.ear.as_ref(),
            heard: &mut self.bench.heard,
        };
        clerk.heard.acts.clear();
        clerk.heard.runs.clear();
        let (land, net) = (&mut self.land, &mut self.ways);
        let nothing = || BookAct::Close { owner: Party::Nobody };
        let (mut on_book, (on_ground, on_ways)) = rayon::join(
            || {
                let _step = watch!("carrying out/coin and goods");
                let answers: Vec<(Party, u32, BookDone)> = book
                    .iter()
                    .enumerate()
                    .map(|(n, turn)| {
                        if let Some(Some(done)) = early.get(n) {
                            let (who, tag, _) = &books[turn.tray as usize][turn.at as usize];
                            return (*who, *tag, done.clone());
                        }
                        let (who, tag, act) = lift(&mut books, turn, nothing());
                        let copy = clerk.ear.filter(|e| e.to(who) || matches!(act, BookAct::Run { .. } | BookAct::WriteOff { .. })).map(|_| act.clone());
                        let done = clerk.enter(who, act);
                        if let Some(act) = copy {
                            clerk.heard.sum(who, &act, &done);
                            if clerk.ear.is_some_and(|e| e.to(who)) { clerk.heard.note(who, act, &done); }
                        }
                        (who, tag, done)
                    })
                    .collect();
                (answers, std::mem::take(&mut clerk.calls), std::mem::take(&mut clerk.weighed), std::mem::take(&mut clerk.ended))
            },
            || {
                rayon::join(
                    || {
                        let _step = watch!("carrying out/the ground");
                        survey(land, ground, &mut grounds, day)
                    },
                    || {
                        let _step = watch!("carrying out/the ways");
                        ways.iter()
                            .map(|turn| {
                                let (who, tag, act) = lift(&mut roads, turn, WayAct::Weather { days: 0 });
                                (who, tag, net.act(act, day))
                            })
                            .collect::<Vec<_>>()
                    },
                )
            },
        );
        done.book.append(&mut on_book.0);
        done.calls.append(&mut on_book.1);
        done.ended.append(&mut on_book.3);
        done.ground.extend(on_ground.0);
        done.calls.extend(on_ground.1);
        weighed.join(on_book.2);
        let digs = on_ground.2;
        done.ways.extend(on_ways);
        trays.par_iter_mut().for_each(|t| {
            t.book.clear();
            t.ground.clear();
            t.ways.clear();
        });
        let _step = watch!("carrying out/what is left over");
        self.weigh_walls(walls);
        self.note_homes(std::mem::take(&mut weighed.homes));
        let slip = Scales::of(&self.facts, &self.board, &self.ledger).weigh(&weighed);
        self.settle_slip(slip);
        self.weigh_digs(digs);
    }

    /// Enters among the notes what was paid this morning by itself.
    pub(crate) fn note_kept(&mut self, kept: &[books::Kept]) {
        for k in kept.iter().filter(|k| k.paid.is_some()) {
            // What has ended this morning can still be looked up.
            let deal = self.books.deal(k.deal);
            let (from, to, why) = (deal.from, self.books.get_purse(k.into).map_or(deal.to, |p| p.owner), deal.terms.why());
            self.coin.add(self.bench.crowd.who(from), self.bench.crowd.who(to), paid_for(&self.facts, &self.board, deal), k.paid);
            self.bench.received.push(Received { to, purse: k.into, from, why, coin: k.paid });
        }
    }
}

/// What a payment on a promise was for, in the sums of the month. Whoever adds up what families spend finds the rent of their rooms beside the
/// bread, and apart from what a farmer pays for a field.
fn paid_for(facts: &facts::Catalogue, board: &board::Board, deal: &books::Deal) -> Why {
    match (deal.from, &deal.terms) {
        (Party::Group(_), Terms::Lease { what: books::Leased::Rooms { street, .. }, .. }) => Why::Bought(facts.ware(facts::Ware::Room(board.rooms_of(*street)))),
        _ => deal.terms.why(),
    }
}

type OnGround = Vec<(Party, u32, Result<GroundDone, Refused>)>;

/// Everything on the ground, and what everybody has to hear about it.
fn survey(land: &mut Land, turns: &[Turn], lists: &mut [&mut Vec<(Party, u32, GroundAct)>], day: Day) -> (OnGround, Vec<Call>, Digs) {
    let mut calls = Vec::new();
    let mut digs: Digs = Vec::new();
    let answers = turns
        .iter()
        .map(|turn| {
            let (who, tag, act) = lift(lists, turn, GroundAct::Hand { site: SiteId(0), to: Party::Nobody });
            let bed = if let GroundAct::Dig { bed, .. } = &act { Some(*bed) } else { None };
            let answer = land.act(act, day);
            if let (Some(bed), Ok(GroundDone::Tonnes(out))) = (bed, &answer) { digs.push((bed, *out)); }
            if let Ok(GroundDone::Split(into)) = &answer
                && let Some(tract) = into.first().and_then(|child| land.tracts.get(*child)).and_then(|child| child.from)
            {
                // The piece that was cut is not always the one that was named: that one may
                // have been cut before, earlier today.
                calls.push(Call::Split { tract, into: into.clone() });
            }
            (who, tag, answer)
        })
        .collect();
    (answers, calls, digs)
}

/// Whoever enters coin and goods, and takes notes.
struct Clerk<'w> {
    books: &'w mut Books,
    figures: &'w mut Figures,
    coin: &'w mut Passed,
    crowd: &'w Crowd,
    received: &'w mut Vec<Received>,
    calls: Vec<Call>,
    ended: Vec<books::Kept>,
    facts: &'w facts::Catalogue,
    board: &'w board::Board,
    heaps: &'w mut crate::leavings::Heaps,
    /// What a run takes, below nought, and gives.
    list: Vec<(GoodId, i64)>,
    scales: Scales<'w>,
    weighed: Lots,
    day: Day,
    ear: Option<&'w Ear>,
    heard: &'w mut Heard,
}

/// What to look for in the answer to an act. Written down before it is carried out, because
/// afterwards the purse may be somebody else's.
///
/// Whoever asks may name a purse, a store or a deal that never was. The books refuse it, and
/// here it must stop nobody either (`TREATIES.md`, 28): there is then nothing to look for.
enum Watch {
    Nothing,
    Opens(Party),
    /// What the answer says was paid went from the one to the other, into this purse.
    Pays { from: Party, to: Party, purse: PurseId, why: Why },
    /// Something is paid on a deal, or by ending it. Who pays whom stands in the deal, which
    /// can be read afterwards, ended or not: once the books have paid on it, it is there.
    PaysOn { deal: DealId, asked: Option<Coin> },
    /// Coin from nowhere, or back there.
    Mints { by: Party, owner: Party, purse: PurseId },
    /// Savings paid in with a new agreement: the answer does not say how much.
    PaysIn { saver: Party, bank: Party, till: PurseId, purse: PurseId, had: Coin },
    PassesOn { from: Party, to: Party, home: TownId, coin: Coin },
    Runs(TownId, [Flow; 2]),
    Ships { from: TownId, to: TownId, good: GoodId },
}

impl Clerk<'_> {
    fn enter(&mut self, who: Party, mut act: BookAct) -> BookDone {
        crate::leavings::left(self.board, self.books, &mut act, self.heaps);
        crate::leavings::thrown_down(self.books, &act, self.heaps);
        let watch = self.watch(who, &act);
        let heir = if let BookAct::PassOn { from, to, .. } = &act { (from != to).then_some(*to) } else { None };
        let run = Weighed::of(self.books, &act);
        let done = self.books.act(act, self.day);
        if let (Some(run), BookDone::Ran(share)) = (run, &done) { run.on(&self.scales, *share, &mut self.weighed); }
        if let Some(to) = heir { crate::leavings::passed_on(self.facts, self.books, to, self.heaps); }
        self.saw(watch, &done);
        done
    }

    fn owner(&self, purse: PurseId) -> Option<Party> { self.books.get_purse(purse).map(|p| p.owner) }
    fn town(&self, store: StoreId) -> Option<TownId> { self.books.get_store(store).map(|s| s.town) }

    fn watch(&mut self, who: Party, act: &BookAct) -> Watch {
        match act {
            BookAct::Open { owner, .. } => Watch::Opens(*owner),
            BookAct::Pay { from, to, why, .. } => match (self.owner(*from), self.owner(*to)) {
                (Some(payer), Some(paid)) => Watch::Pays { from: payer, to: paid, purse: *to, why: *why },
                _ => Watch::Nothing,
            },
            BookAct::Move { from, to, good, .. } => match (self.town(*from), self.town(*to)) {
                (Some(a), Some(b)) if a != b => Watch::Ships { from: a, to: b, good: *good },
                _ => Watch::Nothing,
            },
            BookAct::Run { store, takes, gives, why, .. } => {
                let Some(town) = self.town(*store) else { return Watch::Nothing };
                self.list.clear();
                self.list.extend(takes.iter().map(|(g, a)| (*g, -a.0.max(0))));
                self.list.extend(gives.iter().map(|(g, a)| (*g, a.0.max(0))));
                Watch::Runs(town, Flow::of_run(*why))
            }
            BookAct::Agree(deal) => match deal.terms {
                Terms::Savings { owed } if owed.is_some() && self.owner(deal.from_purse).is_some() => {
                    // By what is gone from the purse: notes that come home to their bank add nothing to its till.
                    Watch::PaysIn { saver: deal.to, bank: deal.from, till: deal.from_purse, purse: deal.to_purse, had: self.books.coin(deal.to_purse) }
                }
                _ => Watch::Nothing,
            },
            BookAct::Settle { deal, coin } => Watch::PaysOn { deal: *deal, asked: Some(*coin) },
            BookAct::End { deal } | BookAct::PayOut { deal, .. } => Watch::PaysOn { deal: *deal, asked: None },
            BookAct::PassOn { from, to, home } if from != to => {
                let coin: Coin = self.books.purses_of(*from).into_iter().map(|p| self.books.coin(p)).sum();
                Watch::PassesOn { from: *from, to: *to, home: *home, coin }
            }
            BookAct::Coin { purse, .. } => match self.owner(*purse) {
                Some(owner) => Watch::Mints { by: who, owner, purse: *purse },
                None => Watch::Nothing,
            },
            BookAct::PassOn { .. } | BookAct::Close { .. } | BookAct::Rehome { .. } | BookAct::Alter { .. } | BookAct::Fields { .. } | BookAct::LetAnew(_) | BookAct::TakeOver { .. } | BookAct::Bequeath { .. } | BookAct::WriteOff { .. } | BookAct::HandOn { .. } | BookAct::PayWith { .. } | BookAct::GoesBack { .. } | BookAct::Anew { .. } | BookAct::Cede { .. } => Watch::Nothing,
            // Notes for coin, and doors that open and shut: nobody is richer or poorer for it.
            BookAct::Paper { .. } | BookAct::Cash { .. } | BookAct::Shut { .. } | BookAct::Unshut { .. } | BookAct::WoundUp { .. } => Watch::Nothing,
        }
    }

    fn saw(&mut self, watch: Watch, done: &BookDone) {
        match (watch, done) {
            (Watch::Opens(owner), BookDone::Opened(purse, store)) => self.calls.push(Call::Opened { owner, purse: *purse, store: *store }),
            (Watch::Pays { from, to, purse, why }, BookDone::Paid(coin)) => self.note(from, to, purse, why, *coin),
            (Watch::PaysOn { deal: id, asked }, BookDone::Paid(coin)) => {
                let deal = self.books.deal(id);
                if asked.is_none() && matches!(deal.terms, Terms::Job { .. } | Terms::Lease { .. } | Terms::Dues { .. }) { self.ended.push(books::Kept { deal: id, due: *coin + deal.behind, paid: *coin, into: deal.to_purse }); }
                let forth = (deal.from, deal.to, deal.to_purse, [deal.terms.why(), paid_for(self.facts, self.board, deal)]);
                let back = |why| (deal.to, deal.from, deal.from_purse, [why; 2]);
                let (from, to, purse, [why, sums]) = match (&deal.terms, asked) {
                    // A lender who pays out more, a saver who pays in.
                    (Terms::Loan { .. }, Some(asked)) if asked.0 < 0 => back(Why::Lent),
                    (Terms::Savings { .. }, Some(asked)) if asked.0 >= 0 => back(Why::Saved),
                    _ => forth,
                };
                self.note_both(from, to, purse, [why, sums], *coin);
            }
            (Watch::Mints { by, owner, purse }, BookDone::Paid(coin)) => {
                let (hand, why) = if by == Party::Hand { (Party::Hand, Why::ByHand) } else { (Party::Nobody, Why::Founded) };
                if coin.0 < 0 {
                    self.coin.add(self.crowd.who(owner), self.crowd.who(hand), why, -*coin);
                } else {
                    self.note(hand, owner, purse, why, *coin);
                }
            }
            (Watch::PaysIn { saver, bank, till, purse, had }, BookDone::Agreed(_)) => {
                let coin = had - self.books.coin(purse);
                self.note(saver, bank, till, Why::Saved, coin);
            }
            (Watch::PassesOn { from, to, home, coin }, BookDone::Done) => {
                let why = if matches!(from, Party::Group(_)) { Why::Inherited } else { Why::WoundUp };
                if let Some(purse) = self.books.purse_at(to, home).or_else(|| self.books.purses_of(to).first().copied()) {
                    self.note(from, to, purse, why, coin);
                }
            }
            (Watch::Runs(town, [takes, gives]), BookDone::Ran(share)) => {
                for (good, amount) in &self.list {
                    let much = (*amount as f64 * share) as i64;
                    let (what, much) = if much < 0 { (takes, -much) } else { (gives, much) };
                    self.figures.flow(town, *good, what, much);
                }
            }
            (Watch::Ships { from, to, good }, BookDone::Moved(amount)) => {
                self.figures.flow(from, good, Flow::Went, amount.0);
                self.figures.flow(to, good, Flow::Came, amount.0);
            }
            _ => {}
        }
    }

    fn note(&mut self, from: Party, to: Party, purse: PurseId, why: Why, coin: Coin) { self.note_both(from, to, purse, [why; 2], coin) }

    /// With the reason that whoever was paid hears, and the one in the sums of the month ([`paid_for`]).
    fn note_both(&mut self, from: Party, to: Party, purse: PurseId, [why, sums]: [Why; 2], coin: Coin) {
        if !coin.is_some() {
            return;
        }
        let (payer, paid): (Who, Who) = (self.crowd.who(from), self.crowd.who(to));
        self.coin.add(payer, paid, sums, coin);
        self.received.push(Received { to, purse, from, why, coin });
    }
}
