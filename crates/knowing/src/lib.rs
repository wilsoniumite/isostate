//! What is known, and where: ideas, and what lies in the ground (design pages 13 and 14).
//!
//! Knows: which town knows which idea and how well; which beds of ore have been found.
//! Does not know: whether any works or farm will use it. That is theirs to say (`cost::pace`), and a
//! town in which one man knows a thing is a long way from one that lives by it.
//! An idea comes by chance once its year has come, far more rarely while its forerunners are not known
//! or its goods not in use; it begins in one town, is learnt by doing, and travels with trade and with
//! people.
//! Wants: boreholes (projects), scholars' hours.
//! Writes: `known`, `hearing`, `lodes`, and its share of `effects` and `uses`.
//!
//! What stands where:
//!
//! * `coming`: how an idea is had for the first time, and in which town.
//! * `past`: what came to be known in the years before a game that opens later than 1750.
//! * `skill`: how well a town can do it: learning by doing, and forgetting.
//! * `hearing`: who hears whom, how much and how late: the page of the board by which everything is
//!   told from town to town.
//! * `spread`: how ideas go by it. `telling`: what people have been through and tell others, and what is heard of that.
//! * `gain`: what an idea would bring a town, so that it comes sooner to where it pays.
//! * `using`: how many go by what is known: what people have before their eyes, and how far a cure
//!   or a way of keeping books has got about. Works, farms and hands at home say for themselves
//!   what they go by (`Board::uses`).
//! * `effects`: what ideas change that is no way of making something.
//! * `seen`: what is made where and who studies, looked at once a month.
//! * `below`: which beds are known. `search`: who bores for more.
//!
//! Nobody in the region is told a year. Works, farms and builders see only whether a town
//! knows an idea, and how well.

mod below;
mod cards;
mod coming;
mod effects;
mod gain;
mod given;
mod hearing;
mod past;
mod search;
mod seen;
mod skill;
mod spread;
mod telling;
mod using;

pub use given::{GIVENS, GOES_EVERYWHERE};
pub use past::Years;

use base::keep::Unreadable;
use base::*;
use board::{Call, Card, Done, EditWhat, EffectLines, Happening, KnowingPages, Known, Look, Night, Opening, Part, ProjectWhat, Thing, Tray, What};
use serde::{Deserialize, Serialize};
use skill::Heard;

/// All that this part remembers. Its insides are its own.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Knowing {
    pub(crate) ideas: Table<IdeaId, Lore>,
    pub(crate) known: Cross<TownId, IdeaId, Known>,
    /// When something was last made by an idea in a town.
    pub(crate) done: Cross<TownId, IdeaId, Day>,
    /// When a town's row was last changed, so that only those are written out at night.
    pub(crate) fresh: Table<TownId, Day>,
    pub(crate) seen: seen::Seen,
    /// Of what everybody has about them and no works or farm decides on: the share of a town's
    /// people who go by it.
    pub(crate) used: Cross<TownId, IdeaId, f32>,
    /// The lines on that for the board, and the day they were written.
    pub(crate) lines: Table<TownId, (Day, Vec<board::UseLine>)>,
    /// Who came to each town within about a year, and from where.
    pub(crate) came: Table<TownId, Vec<(TownId, f32)>>,
    /// The lines on who hears whom that were written today.
    pub(crate) hears: Vec<(TownId, board::HearLine)>,
    /// What went from town to town in a month before the first day, by the plan of it: from, to, what and how much. Emptied when
    /// the first month is over and what goes there has been counted.
    pub(crate) went: Vec<(TownId, TownId, GoodId, f32)>,
    /// Days until the first in a town have news from each other town, if nobody between them told it.
    pub(crate) edges: Table<TownId, Vec<f32>>,
    /// What the market of each town lacked, good by good, in the order of the goods; and what was told and heard today.
    pub(crate) lacked: Table<TownId, Vec<(judging::Of, judging::Short)>>,
    pub(crate) tells: Vec<(TownId, board::Telling, board::HasHeard)>,
    pub(crate) said: effects::Posted,
    pub(crate) below: below::Below,
}

/// One idea in the whole region.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Lore {
    /// The earliest year. The player can move it.
    pub year: i32,
    /// Held back by the player.
    pub held: bool,
    /// How many towns know it now.
    pub towns: u32,
    /// When and where it was first had here. None for what was old on the first day.
    pub first: Option<(Day, TownId)>,
}

/// A town's row of a wide table; empty for a town that is not in it yet.
pub(crate) fn row<C: Id, T: Clone + Default>(table: &Cross<TownId, C, T>, t: TownId) -> &[T] {
    if t.index() < table.rows() { table.row(t) } else { &[] }
}

impl Knowing {
    /// As it stands when the old country is laid out. Purses, stores and sites are asked
    /// for on the tray like everything else.
    pub fn open(look: &Look, opening: &Opening, _tray: &mut Tray) -> Self {
        let mut k = Knowing::default();
        k.learn_the_list(look);
        k.make_room(look, opening.towns.len());
        // What is old everybody knows. What was new in their fathers' time has got to some towns and
        // not to others, and settlers bring it to new land in the same way. For a later year the ideas
        // since are gone through one by one (`past`).
        let old = if opening.beginning.is_later() { calendar::FIRST_YEAR } else { look.day.year() };
        for (id, idea) in look.facts.ideas.iter().filter(|(_, i)| i.year <= old) {
            for t in (0..opening.towns.len()).map(TownId::new) {
                let Some(years) = cost::had_for(look, id, t) else { continue };
                let skill = skill::of_old(look.givens, years) as f32;
                let since = look.day - (years * rate::YEAR) as i32;
                k.set(look.day, t, id, Known { skill, since, ..Known::default() });
                k.used[(t, id)] = cost::share_after(look.givens, cost::first_pace(look, idea), years) as f32;
            }
        }
        if opening.beginning.is_later() { k.as_it_spread(look, opening); }
        for (to, year) in opening.year.iter().enumerate() { k.went.extend(year.comes.iter().map(|(good, from, much)| (*from, TownId::new(to), *good, much.a_month().0 as f32))); }
        below::first_day(&mut k, look, opening);
        effects::region(&mut k, look, true);
        for t in (0..opening.towns.len()).map(TownId::new) { effects::town(&mut k, look, t); }
        k
    }

    fn learn_the_list(&mut self, look: &Look) {
        for (id, idea) in look.facts.ideas.iter() {
            if self.ideas.get(id).is_none() { self.ideas.add(Lore { year: idea.year, ..Lore::default() }); }
        }
    }

    /// Rows for so many towns.
    fn make_room(&mut self, look: &Look, towns: usize) {
        let ideas = look.facts.ideas.len();
        if self.known.columns() != ideas {
            self.known = Cross::new(0, ideas);
            self.done = Cross::new(0, ideas);
            self.used = Cross::new(0, ideas);
            self.ideas.rows_mut().iter_mut().for_each(|lore| lore.towns = 0);
        }
        self.known.grow_to(towns);
        self.done.grow_to(towns);
        self.used.grow_to(towns);
        self.lines.grow_to(towns, (look.day, Vec::new()));
        self.fresh.grow_to(towns, look.day);
        self.came.grow_to(towns, Vec::new());
        self.said.grow(towns, ideas, look.day);
    }

    pub(crate) fn skill(&self, t: TownId, idea: IdeaId) -> f32 {
        row(&self.known, t).get(idea.index()).map_or(0.0, |k| k.skill)
    }

    /// The one place where what a town knows is changed, so that the count of towns holds.
    pub(crate) fn set(&mut self, day: Day, t: TownId, idea: IdeaId, to: Known) {
        let was = std::mem::replace(&mut self.known[(t, idea)], to);
        let lore = &mut self.ideas[idea];
        match (was.skill > 0.0, to.skill > 0.0) {
            (false, true) => lore.towns += 1,
            (true, false) => lore.towns = lore.towns.saturating_sub(1),
            _ => {}
        }
        self.fresh[t] = day;
    }

    /// A town founded since yesterday knows most of what the nearest one knew: its people
    /// came from there.
    fn new_towns(&mut self, look: &Look) {
        let had = self.known.rows();
        let towns = look.board.towns.len();
        if towns <= had && self.known.columns() == look.facts.ideas.len() { return; }
        self.make_room(look, towns);
        for t in (had..towns).map(TownId::new) {
            let at = look.board.towns[t].middle;
            let home = look.board.nearest_town(at, |o| o.index() < had);
            let Some(home) = home else { continue };
            for id in look.facts.ideas.ids() {
                let of_home = self.known[(home, id)];
                if of_home.skill <= 0.0 || self.skill(t, id) > 0.0 { continue; }
                let skill = (of_home.skill as f64 * look.given(&given::SETTLERS_KEEP)) as f32;
                self.set(look.day, t, id, Known { skill, since: look.day, from: Some(home), ..of_home });
                self.used[(t, id)] = self.used[(home, id)];
                self.done[(t, id)] = look.day;
            }
            effects::town(self, look, t);
        }
    }

    /// Its people have gone elsewhere, and take along what they could do.
    fn town_ends(&mut self, look: &Look, tray: &mut Tray, t: TownId, into: Option<TownId>) {
        if t.index() >= self.known.rows() { return; }
        for id in look.facts.ideas.ids() {
            let was = self.known[(t, id)];
            if was.skill <= 0.0 { continue; }
            if let Some(into) = into.filter(|i| *i != t && self.skill(*i, id) <= 0.0) {
                let because = Some(Said::new("knowing.because.movers").with(Arg::Town(t)).with(Arg::Town(into)));
                skill::learn(self, look, tray, into, id, Heard { from: Some(t), because, by_hand: false });
            }
            self.set(look.day, t, id, Known::default());
            self.used[(t, id)] = 0.0;
        }
        self.seen.town_ends(t);
        self.came[t].clear();
        if let Some(lacked) = self.lacked.get_mut(t) { lacked.clear(); }
        effects::town(self, look, t);
    }
}

impl Knowing {
    /// Its pages of the board. So many towns stood on it last night: of those that begin tonight it hears tomorrow.
    pub fn post<'p>(&'p self, night: &Night, mine: &mut KnowingPages<'p>, effects: EffectLines, towns: usize) {
        let (rows, wide) = (self.known.rows(), self.known.columns());
        let anew = mine.known.columns() != wide;
        if anew { *mine.known = Cross::new(rows, wide); }
        let had = if anew { 0 } else { mine.known.rows() };
        mine.known.grow_to(rows);
        for t in (0..rows).map(TownId::new) {
            if t.index() >= had || self.fresh[t] >= night.day - 1i32 { mine.known.row_mut(t).copy_from_slice(self.known.row(t)); }
        }
        mine.hearing.towns.grow_to(rows, board::HearLine::default());
        mine.hearing.own_kind = night.givens.get(&given::OWN_KIND) as f32;
        for (t, line) in &self.hears { mine.hearing.towns[*t] = line.clone(); }
        mine.look_who_hears(towns);
        telling::post(self, night.day, mine.hearing, towns);
        for (t, (day, lines)) in self.lines.iter() {
            if *day >= night.day - 1i32 { mine.uses.push((t, lines)); }
        }
        self.said.post(night, effects);
        self.below.post(night.land, mine.lodes);
    }
}

impl Part for Knowing {
    fn name(&self) -> &'static str { "knowing" }
    fn givens(&self) -> &'static [&'static Given] { GIVENS }

    fn act(&mut self, look: &Look, tray: &mut Tray) {
        base::timed!("act/knowing/learn the list", self.learn_the_list(look));
        base::timed!("act/knowing/new towns", self.new_towns(look));
        self.seen.count(look);
        let today: Vec<TownId> = look
            .board
            .towns_alive()
            .filter(|(_, l)| look.turn(l.key, seen::ROUND, "what is known here"))
            .map(|(t, _)| t)
            .collect();
        for t in &today { self.seen.town(look, *t); }
        base::timed!("act/knowing/skill practise", skill::practise(self, look, tray));
        base::timed!("act/knowing/coming today", coming::today(self, look, tray));
        base::timed!("act/knowing/skill month", for t in &today { skill::month(self, look, tray, *t); });
        for t in &today {
            using::month(self, look, *t);
            gain::month(self, look, *t);
        }
        base::timed!("act/knowing/hearing today", hearing::today(self, look, tray, &today));
        base::timed!("act/knowing/spread today", spread::today(self, look, tray, &today));
        base::timed!("act/knowing/telling today", telling::today(self, look));
        base::timed!("act/knowing/effects region", effects::region(self, look, false));
        base::timed!("act/knowing/effects town", for t in &today { effects::town(self, look, *t); });
        base::timed!("act/knowing/below today", below::today(self, look, tray));
        base::timed!("act/knowing/search today", search::today(self, look, tray));
    }

    fn hear(&mut self, look: &Look, done: &Done, tray: &mut Tray) {
        for call in &done.calls {
            match call {
                Call::Came { from: Some(from), to, people, .. } if from != to => {
                    let Some(came) = self.came.get_mut(*to) else { continue };
                    match came.iter_mut().find(|c| c.0 == *from) {
                        Some(c) => c.1 += *people as f32,
                        None => came.push((*from, *people as f32)),
                    }
                }
                Call::TownGone { town, into } => self.town_ends(look, tray, *town, *into),
                Call::Built { what, town, link, .. } => below::built(self, look, tray, what, *town, *link),
                // A hole that will not be bored tells nothing, and stands in nobody's way.
                Call::GivenUp { what: ProjectWhat::Bore { at, .. }, .. } => self.below.boring.retain(|b| b.at != *at),
                _ => {}
            }
        }
    }

    fn edit(&mut self, look: &Look, edit: &EditWhat, tray: &mut Tray) -> bool {
        match edit {
            EditWhat::Teach { town, idea } | EditWhat::Unteach { town, idea } => {
                let stands = look.board.towns.get(*town).is_some_and(|t| t.gone.is_none());
                if !stands || self.ideas.get(*idea).is_none() || town.index() >= self.known.rows() {
                    tray.tell(by_hand(look, *idea, Said::new("knowing.hand.nobody_there").with(Arg::Idea(*idea))));
                } else if matches!(edit, EditWhat::Teach { .. }) {
                    skill::learn(self, look, tray, *town, *idea, Heard { from: None, because: None, by_hand: true });
                } else {
                    skill::forget(self, look, tray, *town, *idea, true);
                }
                true
            }
            EditWhat::HoldIdea { idea, hold } => {
                let Some(lore) = self.ideas.get_mut(*idea) else { return false };
                lore.held = *hold;
                let word = if *hold { "knowing.hand.held" } else { "knowing.hand.let_go" };
                tray.tell(by_hand(look, *idea, Said::new(word).with(Arg::Idea(*idea))));
                true
            }
            EditWhat::IdeaYear { idea, year } => {
                let Some(lore) = self.ideas.get_mut(*idea) else { return false };
                lore.year = *year;
                tray.tell(by_hand(look, *idea, Said::new("knowing.hand.year").with(Arg::Idea(*idea)).with(Arg::Year(*year))));
                true
            }
            _ => false,
        }
    }

    fn card(&self, look: &Look, thing: Thing) -> Option<Card> {
        match thing {
            Thing::Idea(id) => cards::idea(self, look, id),
            Thing::Bed(id) => cards::bed(self, look, id),
            Thing::Tract(id) => cards::tract(self, look, id),
            _ => None,
        }
    }

    fn check(&self, look: &Look) -> Vec<String> {
        let mut out = self.below.check();
        for (id, lore) in self.ideas.iter() {
            if id.index() >= self.known.columns() { continue; }
            let towns = (0..self.known.rows()).filter(|t| self.skill(TownId::new(*t), id) > 0.0).count();
            if towns != lore.towns as usize {
                out.push(format!("{} is known in {} towns and counted in {}", look.facts.ideas[id].name, towns, lore.towns));
            }
        }
        for t in (0..self.known.rows()).map(TownId::new) {
            for (i, k) in self.known.row(t).iter().enumerate() {
                if !(0.0..=1.0).contains(&self.used[(t, IdeaId::new(i))]) { out.push(format!("in town {} a share of {} goes by idea {}", t.0, self.used[(t, IdeaId::new(i))], i)); }
                if !(0.0..=1.0).contains(&k.skill) { out.push(format!("town {} has a skill of {} in idea {}", t.0, k.skill, i)); }
            }
        }
        out
    }

    fn names(&self, each: &mut dyn FnMut(&base::leaves::Place, Name)) { base::leaves::names(self, each) }
    fn remembers(&self) -> &'static [(&'static str, &'static str)] {
        &[
            ("below.beds.rows.by", "from which town a bed was found"),
            ("below.boring.holder", "who had the ground on the day on which a hole was begun: nobody asks for him again"),
            ("came", "who came to a town within the last year, and from where"),
            ("ideas.rows.first", "where it was first had"),
            ("known.cells.from", "from which town it was learnt"),
        ]
    }
    fn keep(&self) -> Vec<u8> { base::keep::to_bytes(self) }
    fn fetch(&mut self, bytes: &[u8]) -> Result<(), Unreadable> { *self = base::keep::from_bytes(bytes)?; Ok(()) }
}

fn by_hand(look: &Look, idea: IdeaId, said: Said) -> Happening {
    Happening { day: look.day, what: What::ByHand, of: vec![Thing::Idea(idea)], at: None, said, because: None, weight: 0.5 }
}
