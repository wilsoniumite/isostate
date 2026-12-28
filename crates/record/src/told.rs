//! Everything that has happened, in the order of its days, and quick to find by what it
//! concerns.

use crate::scale::{self, Country, NEWS};
use base::*;
use board::{Happening, Thing, What};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::Arc;

#[derive(Clone, Default, Serialize, Deserialize)]
pub(crate) struct Told {
    all: Arc<Vec<Happening>>,
    /// The years that are over, each with a list of its own.
    years: Vec<Arc<YearOf>>,
    /// What there was for the first time, and which happening tells of it: [`OF_OLD`] where it was
    /// there before anything was told.
    firsts: Arc<BTreeMap<First, u32>>,
    /// How large the country was at the end of each month, which is what its news is held against.
    countries: Vec<Arc<Country>>,
    #[serde(skip)]
    spare: Spare,
}

/// Stands for a happening that nobody told, because it lies before the first day.
const OF_OLD: u32 = u32::MAX;

/// A kind of happening and what makes it one of a kind: the first railway, the first school.
pub(crate) type First = (What, u64);

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct YearOf {
    from: u32,
    to: u32,
    /// Everything concerned and the happenings that name it, sorted.
    by: Vec<(Thing, u32)>,
    /// The largest pieces of news of that year, the largest first.
    top: Vec<(f32, u32)>,
}

/// How many of the largest are remembered of each year: enough to fill the news of ten
/// years even if they all fell into one.
pub(crate) const TOP: usize = 40;

/// The list as it was one and two months ago.
///
/// The list of happenings goes on growing, and it is shown to others as it stands every
/// month. To write on while somebody still reads would mean to copy it all, every month.
/// So there are three that take turns: one is written on, one is being read, and one was
/// read until just now. The next to be written on is the one nobody holds any more, and it
/// only has to catch up with what it has missed. A copy of the record is only read, and
/// needs none of this.
#[derive(Default)]
struct Spare(Vec<Arc<Vec<Happening>>>);
const SPARES: usize = 2;

impl Clone for Spare {
    fn clone(&self) -> Self { Spare::default() }
}

impl Told {
    pub fn all(&self) -> &[Happening] { &self.all }

    /// After one day and up to another.
    pub fn between(&self, from: Day, to: Day) -> &[Happening] {
        let a = self.all.partition_point(|h| h.day <= from);
        let b = self.all.partition_point(|h| h.day <= to);
        &self.all[a..b.max(a)]
    }

    pub fn add(&mut self, mut new: Vec<Happening>) {
        new.retain(|h| !self.is_stale(h));
        if new.is_empty() { return; }
        new.sort_by_key(|h| h.day);
        if self.all.last().is_some_and(|l| new[0].day < l.day) {
            // Out of its order. Everything is put right from there on.
            let from = self.all.partition_point(|h| h.day <= new[0].day);
            let mut rest: Vec<Happening> = self.all[from..].to_vec();
            rest.extend(new);
            rest.sort_by_key(|h| h.day);
            self.cut(from);
            return self.add(rest);
        }
        let from = self.all.len();
        self.make_own();
        let all = Arc::make_mut(&mut self.all);
        all.extend(new);
        for i in from..self.all.len() {
            if let Some(first) = first_of_what(&self.all[i])
                && !self.firsts.contains_key(&first)
            {
                Arc::make_mut(&mut self.firsts).insert(first, i as u32);
            }
        }
        self.close_years();
    }

    /// An old country has had these for as long as anybody remembers, and the next one is no first.
    pub fn of_old(&mut self, had: impl IntoIterator<Item = First>) {
        let firsts = Arc::make_mut(&mut self.firsts);
        for first in had { firsts.insert(first, OF_OLD); }
        // What was told in the first days is gone through once more.
        let all = self.all.to_vec();
        self.cut(0);
        self.add(all);
    }

    /// Is somebody proud of being the first to make what everybody has made for ever?
    fn is_stale(&self, h: &Happening) -> bool { h.what == What::GoodFirst && first_of_what(h).is_some_and(|f| self.firsts.get(&f) == Some(&OF_OLD)) }

    /// Gives what was told after a day another size, where whoever asks knows better than the one who
    /// told it. Only in the year that is not over: the largest of the others are chosen already.
    pub fn weigh(&mut self, after: Day, how: impl Fn(&Happening) -> Option<f32>) {
        let from = self.place_after(after).max(self.open());
        let new: Vec<(usize, f32)> = (from..self.all.len()).filter_map(|i| how(&self.all[i]).map(|w| (i, w))).collect();
        if new.is_empty() { return; }
        self.make_own();
        let all = Arc::make_mut(&mut self.all);
        for (i, weight) in new { all[i].weight = weight; }
        // The lists read until now have the old sizes.
        self.spare = Spare::default();
    }

    /// How large the country is at the end of this month, or in the middle of it.
    pub fn stands(&mut self, now: Country) {
        self.countries.retain(|c| c.day < now.day && c.day.is_month_end());
        self.countries.push(Arc::new(now));
    }
    /// The country at the end of the month a day lies in, or as it was last known.
    fn country(&self, day: Day) -> Option<&Country> { self.countries.get(self.countries.partition_point(|c| c.day < day)).or(self.countries.last()).map(|c| &**c) }

    /// How large a piece of news one of them is.
    pub fn size(&self, i: usize) -> f32 { self.size_of(&self.all[i], self.is_first(i)) }
    pub fn size_of(&self, h: &Happening, first: bool) -> f32 { self.country(h.day).map_or(0.0, |c| scale::size(h, first, c)) }
    /// What it touches, and how much that is of the whole country.
    pub fn touches(&self, h: &Happening) -> Option<(scale::Touches, f64)> { let c = self.country(h.day)?; scale::touches(h, c).map(|t| (t, scale::share_of(t, c))) }

    /// Those in a part of the list that are worth a headline, with their size. What goes on is one piece of news and not eighty: a hunger that is told of
    /// again each month, or a bank with a queue at its door every week, stands there once for as long as it lasts, and again when it has grown to more than twice as much.
    pub fn headlines(&self, from: usize, to: usize) -> Vec<(u32, f32)> {
        /// So long after it was last told of a thing is over, and begins anew.
        const OVER: i32 = calendar::DAYS_IN_YEAR + 35;
        /// Two and a half times as much of the country.
        const GROWN: f32 = 0.3;
        if from >= to { return Vec::new(); }
        let mut before: BTreeMap<(&str, Thing, Option<&str>), Vec<(Day, f32)>> = BTreeMap::new();
        let mut out = Vec::new();
        for i in self.place_after(self.all[from].day - OVER - 1).min(from)..to {
            let (h, size) = (&self.all[i], self.size(i));
            if size < NEWS { continue; }
            let goes_on = scale::thread(h).is_some_and(|t| {
                let told = before.entry(t).or_default();
                let goes_on = told.iter().any(|(day, was)| h.day - *day <= OVER && *was > size - GROWN);
                told.push((h.day, size));
                goes_on
            });
            if i >= from && !goes_on { out.push((i as u32, size)); }
        }
        out
    }

    /// Puts something else in the place of all that was told after a day: what is said of a month once it is over.
    pub fn put_after(&mut self, day: Day, how: impl FnOnce(Vec<Happening>) -> Vec<Happening>) {
        let from = self.place_after(day).max(self.open());
        if from >= self.all.len() { return; }
        self.make_own();
        let tail = Arc::make_mut(&mut self.all).split_off(from);
        // One of the lists read until now may go further than what stays.
        self.spare.0.retain(|s| s.len() <= from);
        if self.firsts.values().any(|i| *i != OF_OLD && *i as usize >= from) { Arc::make_mut(&mut self.firsts).retain(|_, i| *i == OF_OLD || (*i as usize) < from); }
        self.add(how(tail));
    }

    /// Makes sure that nobody else reads the list that is written on.
    fn make_own(&mut self) {
        if Arc::get_mut(&mut self.all).is_some() { return; }
        let n = self.all.len();
        let free = self.spare.0.iter().position(|s| Arc::strong_count(s) == 1);
        // An older state of this very list, which only ever grows, so what it has is right.
        let mut own = match free.map(|i| Arc::try_unwrap(self.spare.0.remove(i))) {
            Some(Ok(list)) if list.len() <= n => list,
            _ => Vec::with_capacity(n + n / 4 + 64),
        };
        own.extend_from_slice(&self.all[own.len()..]);
        self.spare.0.push(std::mem::replace(&mut self.all, Arc::new(own)));
        if self.spare.0.len() > SPARES { self.spare.0.remove(0); }
    }

    /// Forgets everything from a place in the list on.
    fn cut(&mut self, n: usize) {
        self.all = Arc::new(self.all[..n].to_vec());
        self.spare = Spare::default();
        self.years.retain(|y| y.to as usize <= n);
        if self.firsts.values().any(|i| *i != OF_OLD && *i as usize >= n) { Arc::make_mut(&mut self.firsts).retain(|_, i| *i == OF_OLD || (*i as usize) < n); }
    }

    pub fn until(&self, day: Day) -> Told {
        let n = self.all.partition_point(|h| h.day <= day);
        let mut out = self.clone();
        if n < self.all.len() { out.cut(n); }
        out.countries.retain(|c| c.day <= day);
        out
    }

    /// Where the year begins that is still going on.
    fn open(&self) -> usize { self.years.last().map_or(0, |y| y.to as usize) }

    fn close_years(&mut self) {
        let Some(now) = self.all.last().map(|h| h.day.year()) else { return };
        loop {
            let from = self.open();
            let year = self.all[from].day.year();
            if year >= now { return; }
            let to = from + self.all[from..].partition_point(|h| h.day.year() <= year);
            let mut by: Vec<(Thing, u32)> = (from..to).flat_map(|i| self.all[i].of.iter().map(move |t| (*t, i as u32))).collect();
            by.sort_unstable();
            by.dedup();
            let top = self.top(from, to);
            self.years.push(Arc::new(YearOf { from: from as u32, to: to as u32, by, top }));
        }
    }

    /// The largest pieces of news in a part of the list.
    fn top(&self, from: usize, to: usize) -> Vec<(f32, u32)> {
        let mut top: Vec<(f32, u32)> = self.headlines(from, to).into_iter().map(|(i, size)| (size, i)).collect();
        top.sort_unstable_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        top.truncate(TOP);
        top
    }

    /// The largest pieces of news of every year from one to another.
    pub fn tops(&self, from: i32, to: i32) -> Vec<(f32, u32)> {
        let mut out = Vec::new();
        for y in &self.years {
            if (from..=to).contains(&self.all[y.from as usize].day.year()) { out.extend_from_slice(&y.top); }
        }
        let open = self.open();
        if self.all.get(open).is_some_and(|h| (from..=to).contains(&h.day.year())) { out.extend(self.top(open, self.all.len())); }
        out
    }

    pub fn is_first(&self, i: usize) -> bool { first_of_what(&self.all[i]).is_some_and(|f| self.firsts.get(&f) == Some(&(i as u32))) }
    /// Has there been one of this kind already?
    pub fn has(&self, first: First) -> bool { self.firsts.contains_key(&first) }
    /// The place in the list of the first happening between two days.
    pub fn place_after(&self, day: Day) -> usize { self.all.partition_point(|h| h.day <= day) }

    pub fn about(&self, thing: Thing) -> Vec<&Happening> {
        let mut out = Vec::new();
        for y in &self.years {
            let from = y.by.partition_point(|b| b.0 < thing);
            out.extend(y.by[from..].iter().take_while(|b| b.0 == thing).map(|b| &self.all[b.1 as usize]));
        }
        out.extend(self.all[self.open()..].iter().filter(|h| h.of.contains(&thing)));
        out
    }
}

/// What makes a happening one of a kind. None where being the first is nothing to speak of.
fn first_of_what(h: &Happening) -> Option<First> {
    let one = match h.what {
        What::WayOpened | What::WayBettered => h.said.args.iter().find_map(|a| if let Arg::WayKind(k) = a { Some(k.0 as u64) } else { None })?,
        What::PublicOpened => h.said.args.iter().find_map(|a| if let Arg::Build(b) = a { Some(b.0 as u64) } else { None })?,
        What::GoodFirst | What::MineSunk | What::GoodGone => h.of.iter().find_map(|t| if let Thing::Good(g) = t { Some(g.0 as u64) } else { None })?,
        What::IdeaFirst => h.of.iter().find_map(|t| if let Thing::Idea(i) = t { Some(i.0 as u64) } else { None })?,
        What::BankFailed | What::Settlers | What::Graduates | What::OnTheRoad => 0,
        // What the record itself noticed: the mark that was passed, and by whom.
        What::PriceRan | What::TownOvertook => mark(&h.said)?,
        _ => return None,
    };
    // A better road counts as a road of its kind.
    Some((if h.what == What::WayBettered { What::WayOpened } else { h.what }, one))
}

/// A number for a mark that can be passed once only. None if the phrase is of no such mark.
pub(crate) fn mark(said: &Said) -> Option<u64> {
    if !said.word.0.starts_with("record.once.") { return None; }
    Some(said.args.iter().fold(key_of(&said.word.0), |k, a| match a {
        Arg::Town(t) => k.and(t.0 as u64),
        Arg::Good(g) => k.and((1u64 << 32) | g.0 as u64),
        Arg::Number(n, _) => k.and(n.to_bits()),
        _ => k,
    }).0)
}
