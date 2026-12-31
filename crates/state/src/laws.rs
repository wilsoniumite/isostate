//! The book of laws: which answer to each question is in force, since when, and what
//! follows from it.
//!
//! Laws are dated for now (Stella, 22 Dec 2026). An answer comes into force in its year, on
//! a day of its own drawn for this game, so that no New Year's morning changes ten things
//! at once. What the player sets stays set.

use crate::given::*;
use base::*;
use board::{Call, Change, Happening, LawLine, Look, Start, Thing, Tray, What};
use facts::{Catalogue, Effect};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Book {
    pub lines: Table<LawId, Standing>,
    /// No government stands. Then whatever orders it to pay or to take says nothing.
    pub nobody: bool,
    /// The player has every law hold, whoever is there to uphold it ([`LAWS_FORCED`]). Looked up anew each morning.
    #[serde(skip)]
    pub forced: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Standing {
    pub answer: u8,
    pub since: Day,
    pub by_hand: bool,
    pub would: Vec<[f32; crate::services::KINDS]>,
    /// For each answer the pounds a year that would have changed hands by it.
    pub moves: Vec<f32>,
    /// The judges who would uphold it are not there: things are as they are without it ([`crate::order`]).
    pub loose: bool,
}

/// What an effect of a law sets or multiplies, as the board has it.
pub(crate) fn change(e: &Effect) -> Option<(String, Option<String>, Change)> {
    let change = e.to.map(Change::To).or(e.times.map(Change::Times))?;
    Some((e.what.clone(), e.of.clone(), change))
}

/// What the laws together say about coin, as numbers. A law that is not in the facts says
/// nothing, and then these are nought.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct InForce {
    pub tax_pay: f64,
    pub tax_rent: f64,
    pub tax_sales: f64,
    pub tax_works: f64,
    /// Only in games that were begun before 0.18.26: there the rent of land went to everybody before anything else was paid.
    pub rent_to_all: f64,
    /// What is done with what taxes bring beyond what is needed: 0 they are lowered until there is none, 1 it goes to everybody by head, 2 it pays off debts, and once there are none the taxes are lowered.
    pub left_over: u8,
    /// 0 nobody, 1 the parish in a hungry year, 2 the workhouse, 3 everybody by head.
    pub relief_to: u8,
    pub relief: f64,
    pub pension_age: f64,
    pub pension: f64,
    pub care_paid: f64,
    pub school_to: f64,
    pub school_paid: f64,
    pub university_paid: f64,
    /// 0 nobody's, 1 toll companies', 2 the county's.
    pub roads: u8,
    pub force_sale: bool,
    pub work_from: f64,
    pub day_hours: Option<f64>,
    /// Days off that everybody has beside the Sundays.
    pub free_days: f64,
    /// A firm with no rival: 0 left alone, 1 its price set, 2 bought by the state.
    pub rival: u8,
}

/// What a law sets that nobody in the region goes by yet. Laws come in their years until
/// politics has a seat, and until then it does not matter who has a voice (design page 12).
const FOR_LATER: &str = "law.voice";

/// Does every answer to this question leave the region as it is, so far?
pub(crate) fn waits_for_politics(law: &facts::Law) -> bool {
    let mut effects = law.answers.iter().flat_map(|a| &a.effects).peekable();
    effects.peek().is_some() && effects.all(|e| e.what == FOR_LATER)
}

impl InForce {
    pub fn take(&mut self, e: &Effect) {
        let Some(to) = e.to else { return };
        match e.what.as_str() {
            "law.tax.pay" => self.tax_pay = to,
            "law.tax.rent" => self.tax_rent = to,
            "law.tax.sales" => self.tax_sales = to,
            "law.tax.works" => self.tax_works = to,
            "law.rent_to_all" => self.rent_to_all = to,
            "law.left_over" => self.left_over = to as u8,
            "law.relief.to" => self.relief_to = to as u8,
            "law.relief" => self.relief = to,
            "law.pension_age" => self.pension_age = to,
            "law.pension" => self.pension = to,
            "law.care_paid" => self.care_paid = to,
            "law.school_to_age" => self.school_to = to,
            "law.school_paid" => self.school_paid = to,
            "law.university_paid" => self.university_paid = to,
            "law.roads" => self.roads = to as u8,
            "law.force_sale" => self.force_sale = to > 0.0,
            "law.work_from_age" => self.work_from = to,
            "law.day_hours" => self.day_hours = Some(to),
            "law.free_days" => self.free_days = to,
            "law.rival" => self.rival = to as u8,
            _ => {}
        }
    }
}

/// What the laws of a year set something to, by the years in which their answers come into force.
pub fn set_by(all: &Catalogue, givens: &Givens, what: &str, year: i32) -> Option<f64> {
    all.laws.rows().iter().filter_map(|l| answer_in(l, givens, |a| a.year.is_some_and(|y| y <= year))).flat_map(|a| &a.effects).filter(|e| e.what == what).filter_map(|e| e.to).next_back()
}

/// The first year in which an answer comes into force that sets something above nothing.
pub(crate) fn set_since(all: &Catalogue, what: &str) -> i32 {
    all.laws.rows().iter().flat_map(|l| &l.answers).filter(|a| a.effects.iter().any(|e| e.what == what && e.to.is_some_and(|to| to > 0.0))).filter_map(|a| a.year).min().unwrap_or(calendar::FIRST_YEAR)
}

/// What the laws of the day change, for whoever makes plans before this part has opened. On new land there is
/// nobody yet to uphold any, and no page of a town yet that could say so.
pub fn laws_of(look: &Look, start: Start) -> Vec<(String, Option<String>, Change)> {
    let mut book = Book::open(look);
    if start == Start::NewLand { book.loosen_all(look.facts); }
    book.posted(look.facts)
}

/// The last answer that has come into force, or the first of all.
fn answer_in<'a>(law: &'a facts::Law, givens: &Givens, came: impl Fn(&facts::LawAnswer) -> bool) -> Option<&'a facts::LawAnswer> {
    let moves = givens.get(&LAWS_MOVE) >= 0.5;
    law.answers.iter().filter(|a| moves && came(a)).max_by_key(|a| a.year).or(law.answers.first())
}

impl Book {
    /// The laws as they stand when the game opens: of each question the last answer whose day has come.
    pub fn open(look: &Look) -> Book {
        let mut book = Book::default();
        book.follow(look);
        book
    }

    /// One line for each question in the facts, also for those that are newer than the game: the last answer whose day has come.
    fn follow(&mut self, look: &Look) {
        for n in self.lines.len()..look.facts.laws.len() {
            let law = LawId(n as u32);
            // What nobody has changed is as old as the calendar.
            let mut line = Standing { since: look.day.min(Day::of(calendar::FIRST_YEAR, Month(0), 1) - 1), ..Standing::default() };
            if look.given(&LAWS_MOVE) >= 0.5 {
                let came = (0..look.facts.laws[law].answers.len()).filter_map(|a| Some((Self::day_of(look, law, a)?, a))).filter(|c| c.0 <= look.day).max();
                if let Some((since, answer)) = came { (line.answer, line.since) = (answer as u8, since); }
            }
            self.lines.add(line);
        }
    }

    /// The day on which an answer comes into force by itself.
    fn day_of(look: &Look, law: LawId, answer: usize) -> Option<Day> {
        let l = &look.facts.laws[law];
        let year = l.answers.get(answer)?.year?;
        let drawn = look.chance.who(l.key).why("comes into force").nth(answer as i64).below(calendar::DAYS_IN_YEAR as u64);
        Some(Day::of(year, Month(0), 1) + drawn as i32)
    }

    pub fn today(&mut self, look: &Look, tray: &mut Tray) {
        self.follow(look);
        if look.given(&LAWS_MOVE) < 0.5 { return; }
        for law in look.facts.laws.ids() {
            if self.lines[law].by_hand { continue; }
            let comes = (0..look.facts.laws[law].answers.len()).find(|a| Self::day_of(look, law, *a) == Some(look.day));
            if let Some(answer) = comes { self.set(look, tray, law, answer as u8, false); }
        }
    }

    /// False where there is no such question or no such answer to it.
    pub fn set(&mut self, look: &Look, tray: &mut Tray, law: LawId, answer: u8, by_hand: bool) -> bool {
        let (Some(line), Some(l)) = (self.lines.get_mut(law), look.facts.laws.get(law)) else { return false };
        let Some(to) = l.answers.get(answer as usize) else { return false };
        line.by_hand |= by_hand;
        if line.answer == answer { return true; }
        line.answer = answer;
        line.since = look.day;
        tray.call(Call::LawChanged { law, answer });
        let words = Word::from(format!("law.{}.{}", l.name, to.name));
        tray.tell(Happening {
            day: look.day,
            what: if by_hand { What::ByHand } else { What::LawChanged },
            of: vec![Thing::Law(law)],
            at: None,
            said: Said::new("state.law.changed").with(Arg::Law(law)).with(Arg::Phrase(words)),
            because: Some(Said::new(if by_hand { "state.because.hand" } else { "state.because.its_year" })),
            weight: 2.0,
        });
        true
    }

    fn effects<'a>(&'a self, all: &'a Catalogue, instead: Option<(LawId, usize)>) -> impl Iterator<Item = &'a Effect> + 'a {
        all.laws.iter().flat_map(move |(id, law)| {
            let line = self.lines.get(id);
            let effects: &'a [Effect] = match (instead, law.upheld_by) {
                (Some((l, a)), _) if l == id => law.answers.get(a).map_or(&[], |a| &a.effects),
                // Paid for by nobody. Whoever asks what another answer would come to means one that is paid for.
                (None, None) if self.nobody && !self.forced => &[],
                (_, Some(_)) if !self.forced && line.is_some_and(|l| l.loose) => &law.without,
                _ => law.answers.get(line.map_or(0, |l| l.answer as usize)).map_or(&[], |a| &a.effects),
            };
            effects.iter()
        })
    }

    pub fn in_force(&self, all: &Catalogue) -> InForce { self.if_were(all, None) }
    /// What the laws would have a government take and pay, whether or not there is one: for whoever thinks of founding it.
    pub fn if_somebody_governed(&self, all: &Catalogue) -> InForce { Book { nobody: false, lines: self.lines.clone(), forced: self.forced }.in_force(all) }
    /// The laws of today, but for one of them.
    pub fn if_were(&self, all: &Catalogue, instead: Option<(LawId, usize)>) -> InForce {
        let mut out = InForce::default();
        self.effects(all, instead).for_each(|e| out.take(e));
        out
    }

    /// For the board: what laws change, under names that begin with `law.`.
    pub fn posted(&self, all: &Catalogue) -> Vec<(String, Option<String>, Change)> {
        self.effects(all, None).filter_map(change).collect()
    }

    pub fn is_loose(&self, law: LawId) -> bool { self.lines.get(law).is_some_and(|l| l.loose) }
    pub fn loosen(&mut self, law: LawId, loose: bool) { if let Some(l) = self.lines.get_mut(law) { l.loose = loose; } }
    /// Nobody governs and nobody judges.
    pub fn loosen_all(&mut self, all: &Catalogue) {
        self.nobody = true;
        for (id, l) in all.laws.iter() { self.loosen(id, l.upheld_by.is_some()); }
    }
    /// Is anything otherwise under the answer in force than it is where nobody upholds the law?
    pub fn differs(&self, all: &Catalogue, law: LawId) -> bool {
        let (Some(l), Some(line)) = (all.laws.get(law), self.lines.get(law)) else { return false };
        // What sets nothing and what sets it to nought are the same to whoever asks. Only of the part of a house that
        // is paid on the day it is all of it that says nothing.
        let nothing = |what: &str| if what == "law.home_down" { 1.0 } else { 0.0 };
        let sets = |list: &[Effect], what: &str| list.iter().filter(|e| e.what == what).filter_map(|e| e.to).next_back().unwrap_or(nothing(what));
        l.answers.get(line.answer as usize).is_some_and(|a| l.without.iter().chain(&a.effects).any(|e| sets(&a.effects, &e.what) != sets(&l.without, &e.what)))
    }

    /// `kept` says of each law among which part of the people it is kept, and in which towns it is not.
    pub fn lines(&self, kept: impl Fn(LawId) -> (f32, Vec<TownId>)) -> Table<LawId, LawLine> {
        let line = |(id, s): (LawId, &Standing)| {
            let (kept, loose) = kept(id);
            LawLine { answer: s.answer, since: s.since, by_hand: s.by_hand, would: s.would.iter().map(|w| w.map(ByYear::of)).collect(), moves: s.moves.iter().copied().map(ByYear::of).collect(), kept, loose }
        };
        Table::from_vec(self.lines.iter().map(line).collect())
    }
}
