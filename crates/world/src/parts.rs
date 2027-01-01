//! Doing something with all nine parts. Nobody else in this crate names one.
//!
//! The order of the list is the order in which their trays are read and their answers
//! joined. It gives nobody an advantage, because acts are shuffled by asker; it only has to
//! be the same every time.

use crate::Parts;
use base::keep::Unreadable;
use base::watch::Step;
use board::{Board, Call, Card, Custom, Done, EditWhat, Look, Night, Opening, Part, Thing, Tray};
use rayon::prelude::*;

pub(crate) const MANY: usize = 9;

/// What each part does in a day, for the stopwatch, in the order of the list.
macro_rules! steps {
    ($what:literal) => {
        [
            Step::new(concat!($what, "/people")),
            Step::new(concat!($what, "/works")),
            Step::new(concat!($what, "/fields")),
            Step::new(concat!($what, "/trade")),
            Step::new(concat!($what, "/building")),
            Step::new(concat!($what, "/towns")),
            Step::new(concat!($what, "/banks")),
            Step::new(concat!($what, "/state")),
            Step::new(concat!($what, "/knowing")),
        ]
    };
}
static OPEN: [Step; MANY] = steps!("laying out/parts opened");
static ACT: [Step; MANY] = steps!("act");
static HEAR: [Step; MANY] = steps!("hear");
static POST: [Step; MANY] = steps!("night/post");
static CHECK: [Step; MANY] = steps!("the month's check/parts");
static KEEP: [Step; MANY] = steps!("a year kept/parts");

/// The places in the list, for whoever has to say which part a thing belongs to.
pub(crate) const PEOPLE: usize = 0;
pub(crate) const WORKS: usize = 1;
pub(crate) const FIELDS: usize = 2;
pub(crate) const TRADE: usize = 3;
pub(crate) const BUILDING: usize = 4;
pub(crate) const TOWNS: usize = 5;
pub(crate) const BANKS: usize = 6;
pub(crate) const STATE: usize = 7;
pub(crate) const KNOWING: usize = 8;

/// One part laid out for the first day, and what it asks for.
fn laid<T>(at: usize, open: impl FnOnce(&mut Tray) -> T) -> (T, Tray) {
    let _step = OPEN[at].begin();
    let mut tray = Tray::new();
    let part = open(&mut tray);
    (part, tray)
}

/// One part writes, and the stopwatch runs.
fn step(at: usize, write: impl FnOnce()) {
    let _step = POST[at].begin();
    write();
}

/// Two things at once, or one after the other where each is measured by itself.
fn side_by_side(one: impl FnOnce() + Send, other: impl FnOnce() + Send) {
    if base::watch::apart() { one(); other(); } else { rayon::join(one, other); }
}

impl Parts {
    pub(crate) fn all(&self) -> [&dyn Part; MANY] {
        [&self.people, &self.works, &self.fields, &self.trade, &self.building, &self.towns, &self.banks, &self.state, &self.knowing]
    }

    fn each(&mut self) -> [&mut dyn Part; MANY] {
        [
            &mut self.people,
            &mut self.works,
            &mut self.fields,
            &mut self.trade,
            &mut self.building,
            &mut self.towns,
            &mut self.banks,
            &mut self.state,
            &mut self.knowing,
        ]
    }

    /// Everybody as they stand when the old country is laid out, and a tray from each.
    pub(crate) fn open(look: &Look, opening: &Opening) -> (Parts, Vec<Tray>) {
        let ((people, works), ((fields, towns), (trade, building, banks, state, knowing))) = rayon::join(
            || rayon::join(|| laid(PEOPLE, |t| people::People::open(look, opening, t)), || laid(WORKS, |t| works::Works::open(look, opening, t))),
            || {
                rayon::join(
                    || rayon::join(|| laid(FIELDS, |t| fields::Fields::open(look, opening, t)), || laid(TOWNS, |t| towns::Towns::open(look, opening, t))),
                    || {
                        (
                            laid(TRADE, |t| trade::Trade::open(look, opening, t)),
                            laid(BUILDING, |t| building::Building::open(look, opening, t)),
                            laid(BANKS, |t| banks::Banks::open(look, opening, t)),
                            laid(STATE, |t| state::State::open(look, opening, t)),
                            laid(KNOWING, |t| knowing::Knowing::open(look, opening, t)),
                        )
                    },
                )
            },
        );
        let trays = vec![people.1, works.1, fields.1, trade.1, building.1, towns.1, banks.1, state.1, knowing.1];
        let parts = Parts {
            people: people.0,
            works: works.0,
            fields: fields.0,
            trade: trade.0,
            building: building.0,
            towns: towns.0,
            banks: banks.0,
            state: state.0,
            knowing: knowing.0,
        };
        (parts, trays)
    }

    /// All at once, each on a tray of its own. There have to be [`MANY`] trays.
    pub(crate) fn act(&mut self, look: &Look, trays: &mut [Tray]) {
        let one = |((part, tray), step): ((&mut dyn Part, &mut Tray), &'static Step)| {
            let _step = step.begin();
            part.act(look, tray);
        };
        if base::watch::apart() { return self.each().into_iter().zip(trays.iter_mut()).zip(&ACT).for_each(one); }
        self.each().into_par_iter().zip(trays.par_iter_mut()).zip(&ACT).with_max_len(1).for_each(one);
    }

    pub(crate) fn hear(&mut self, look: &Look, done: &Done, trays: &mut [Tray]) {
        let one = |((part, tray), step): ((&mut dyn Part, &mut Tray), &'static Step)| {
            let _step = step.begin();
            part.hear(look, done, tray);
        };
        if base::watch::apart() { return self.each().into_iter().zip(trays.iter_mut()).zip(&HEAR).for_each(one); }
        self.each().into_par_iter().zip(trays.par_iter_mut()).zip(&HEAR).with_max_len(1).for_each(one);
    }

    /// Whom everybody has in his pay when an old country is laid out, and who goes out to work.
    pub(crate) fn engage(&mut self, look: &Look, opening: &Opening, trays: &mut [Tray]) {
        self.each().into_par_iter().zip(trays.par_iter_mut()).with_max_len(1).for_each(|(part, tray)| part.engage(look, opening, tray));
    }

    /// And whose rooms are whose, when it is known who works for whom.
    pub(crate) fn house(&mut self, look: &Look, opening: &Opening, trays: &mut [Tray]) {
        self.each().into_par_iter().zip(trays.par_iter_mut()).with_max_len(1).for_each(|(part, tray)| part.house(look, opening, tray));
    }

    /// Everybody's pages. Each is lent his own and no other, and beside them those of others that he reads. The compiler sees that nobody reads a page while it is written; of
    /// which night it is he does not see, and this is where it is settled:
    ///
    /// | who writes | what he reads of tonight | and of last night, since it is written after him |
    /// |---|---|---|
    /// | `state` | | the towns and how people live there: who keeps the laws, and how long a day of work is |
    /// | `knowing` | the laws, among which it writes its ideas | how many towns there are |
    /// | `towns` | the seat of the government | who lives where (`people`) |
    /// | `people` | | who holds which fields (`fields`) |
    /// | `works`, `building`, `fields` | how long a day of work is, which follows from the towns, from how people live there and from the laws | |
    /// | `trade` | the towns, what comes off the land, and who hears of whom | |
    /// | `banks` | | |
    ///
    /// What the markets said was written before all of them. So first come the laws, then whoever needs no more than those, `people` behind `towns`, and then the rest.
    /// Who is done sooner changes nothing.
    pub(crate) fn post(&self, night: &Night, board: &mut Board) {
        let mut b = board.taken_apart();
        let stood = b.towns.towns.len();
        step(STATE, || self.state.post(night, &mut b.state, b.effects.of_laws(), b.towns.towns, b.people.living));
        side_by_side(
            || {
                step(TOWNS, || self.towns.post(night, &mut b.towns, b.people.groups, b.state.treasury.seat));
                step(PEOPLE, || self.people.post(night, &mut b.people, b.fields.holdings));
            },
            || {
                step(KNOWING, || self.knowing.post(night, &mut b.knowing, b.effects.of_ideas(), stood));
                step(FIELDS, || self.fields.post_off_land(night, b.off_land, &b.trade.wares));
                step(BANKS, || self.banks.post(night, &mut b.banks));
            },
        );
        let hours = &cost::DayHours::on(night.givens, Custom { towns: b.towns.towns, living: b.people.living, effects: &b.effects });
        let hears = b.knowing.hears(b.towns.towns.len());
        side_by_side(
            || side_by_side(|| step(FIELDS, || self.fields.post(night, &mut b.fields, hours)), || step(WORKS, || self.works.post(night, &mut b.works, hours))),
            || side_by_side(|| step(TRADE, || self.trade.post(night, &mut b.trade, b.towns.towns, b.off_land, hears)), || step(BUILDING, || self.building.post(night, &mut b.building, hours))),
        );
        b.put_together();
    }

    /// Shows a change to every part. True if it was somebody's to make.
    pub(crate) fn edit(&mut self, look: &Look, what: &EditWhat, tray: &mut Tray) -> bool {
        let mut made = false;
        for part in self.each() {
            made |= part.edit(look, what, tray);
        }
        made
    }

    /// What the parts have to say of a thing, the one named first before the others.
    pub(crate) fn cards(&self, look: &Look, of: Thing, first: usize) -> Vec<Card> {
        let all = self.all();
        std::iter::once(first).chain((0..MANY).filter(|n| *n != first)).filter_map(|n| all[n].card(look, of)).collect()
    }

    /// What does not add up in anybody's memory, with the name of the part before it.
    pub(crate) fn check(&self, look: &Look) -> Vec<String> {
        let told: Vec<Vec<String>> = self
            .all()
            .into_par_iter()
            .zip(&CHECK)
            .with_max_len(1)
            .map(|(part, step)| {
                let _step = step.begin();
                let name = part.name();
                part.check(look).into_iter().map(|what| if what.starts_with(name) { what } else { format!("{name}: {what}") }).collect()
            })
            .collect();
        told.into_iter().flatten().collect()
    }

    pub(crate) fn keep(&self) -> Vec<Vec<u8>> {
        let keep = |(part, step): (&dyn Part, &'static Step)| {
            let _step = step.begin();
            part.keep()
        };
        self.all().into_par_iter().zip(&KEEP).with_max_len(1).map(keep).collect()
    }

    pub(crate) fn fetch(kept: &[Vec<u8>]) -> Result<Parts, Unreadable> {
        if kept.len() != MANY {
            return Err(Unreadable(format!("{} parts were kept and there are {MANY}", kept.len())));
        }
        let mut parts = Parts::default();
        let read: Vec<Result<(), Unreadable>> = parts.each().into_par_iter().zip(kept.par_iter()).with_max_len(1).map(|(part, bytes)| part.fetch(bytes)).collect();
        read.into_iter().collect::<Result<(), Unreadable>>()?;
        Ok(parts)
    }

    /// Makes everybody forget what they have worked out from the facts and the givens, after
    /// a player has changed one. A part says what it remembers when it is kept, and what it
    /// works out again is not in that; so each is kept and fetched. A game that was put away
    /// after the change and taken up again then goes on as this one does.
    pub(crate) fn think_afresh(&mut self) {
        let kept = self.keep();
        if let Ok(parts) = Parts::fetch(&kept) {
            *self = parts;
        }
    }
}

/// Moves the calls of some trays behind those that are there, tray by tray.
pub(crate) fn take_calls(trays: &mut [Tray], calls: &mut Vec<Call>) {
    for tray in trays {
        calls.append(&mut tray.calls);
    }
}
