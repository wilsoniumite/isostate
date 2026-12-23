//! Names and phrases for the terminal, and a line for whatever is being waited for.

use crate::pace::now;
use base::*;
use board::Board;
use facts::{Catalogue, Ware};
use std::sync::Mutex;
use std::time::Instant;
use ui::{Named, Words};

/// Things by the name they have in the facts, which is also how a command asks for them.
/// Towns and works by the name they have in the region.
#[derive(Clone, Copy)]
pub(crate) struct Plain<'a> { pub words: &'a Words, pub facts: &'a Catalogue, pub board: Option<&'a Board> }

impl Named for Plain<'_> {
    fn name(&self, arg: &Arg) -> Option<String> {
        let f = self.facts;
        Some(match arg {
            Arg::Good(g) => f.goods.get(*g)?.name.clone(),
            Arg::Recipe(r) => f.recipes.get(*r)?.name.clone(),
            Arg::Build(b) => f.builds.get(*b)?.name.clone(),
            Arg::Trade(t) => f.trades.get(*t)?.name.clone(),
            Arg::Want(w) => f.wants.get(*w)?.name.clone(),
            Arg::Idea(i) => f.ideas.get(*i)?.name.clone(),
            Arg::Law(l) => f.laws.get(*l)?.name.clone(),
            Arg::Ore(o) => f.ores.get(*o)?.name.clone(),
            Arg::WayKind(k) => f.way_kinds.get(*k)?.name.clone(),
            Arg::Ware(w) => ware_name(f, *w),
            Arg::Town(t) => self.board?.towns.get(*t)?.name.clone(),
            Arg::Village(v) => self.board?.villages.get(*v)?.name.clone(),
            Arg::Works(w) => self.board?.works.get(*w)?.name.clone(),
            Arg::Firm(x) => self.board?.firms.get(*x)?.name.clone(),
            Arg::Bank(b) => format!("the bank of {}", self.name(&Arg::Town(self.board?.banks.get(*b)?.town))?),
            Arg::Coin(c) => self.words.number(c.to_f64(), Unit::Pounds),
            Arg::Price(p) => self.words.number(p.to_f64(), Unit::PoundsEach),
            Arg::Amount(g, n) => format!("{:.1} {}", n.to_f64(), f.goods.get(*g)?.name),
            Arg::Number(n, unit) => self.words.number(*n, *unit),
            Arg::Day(d) => written(*d),
            Arg::Year(y) => y.to_string(),
            Arg::Phrase(w) => self.words.get(&w.0).to_string(),
            Arg::Name(n) => n.clone(),
            // By its number, which is how the rest of the program knows it too.
            other => format!("{other:?}"),
        })
    }
}

impl Plain<'_> {
    pub fn say(&self, said: &Said) -> String { self.words.say(said, self) }
}

pub(crate) fn ware_name(facts: &Catalogue, ware: WareId) -> String {
    match facts.wares.get(ware) {
        Some(Ware::Good(g)) => facts.goods[*g].name.clone(),
        Some(Ware::Hours(t)) => facts.trades[*t].name.clone(),
        Some(other) => format!("{other:?}").to_lowercase().replace('(', "_").replace(')', ""),
        None => format!("{ware:?}"),
    }
}

/// A ware by its name: "wheat", "labourer", "room_home", "ground_town", "loan_safe".
pub(crate) fn ware(facts: &Catalogue, name: &str) -> Result<WareId, String> {
    facts.wares.ids().find(|w| ware_name(facts, *w) == name).ok_or_else(|| unknown("ware", name, facts.wares.ids().map(|w| ware_name(facts, w))))
}

/// "There is no good "wheet". Did you mean wheat?"
pub(crate) fn unknown(kind: &str, name: &str, all: impl Iterator<Item = String>) -> String {
    let mut near: Vec<(usize, String)> = all.map(|n| (apart(name, &n), n)).collect();
    near.sort();
    let near: Vec<String> = near.into_iter().take(3).map(|n| n.1).collect();
    format!("there is no {kind} \"{name}\". Near it: {}", near.join(", "))
}

/// Letters to change, add or leave out until one word is the other. A word that holds the
/// other whole is near it.
fn apart(a: &str, b: &str) -> usize {
    if !a.is_empty() && b.contains(a) { return 1; }
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.iter().enumerate() {
        let mut before = row[0];
        row[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let change = before + usize::from(x != y);
            before = row[j + 1];
            row[j + 1] = change.min(row[j] + 1).min(before + 1);
        }
    }
    row[b.len()]
}

/// 1860-03-01.
pub(crate) fn written(day: Day) -> String {
    let d = day.date();
    format!("{}-{:02}-{:02}", d.year, d.month.0 + 1, d.day)
}

/// "1860", "1860-03" or "1860-03-01": the first day of what is said.
pub(crate) fn day(text: &str) -> Result<Day, String> {
    let wrong = || format!("\"{text}\" is no date; write 1860, 1860-03 or 1860-03-01");
    let mut parts = text.split('-').map(|p| p.parse::<i32>());
    let mut next = |usual: i32| parts.next().map_or(Ok(usual), |p| p.map_err(|_| wrong()));
    let (year, month, day) = (next(i32::MIN)?, next(1)?, next(1)?);
    if year == i32::MIN || !(1..=12).contains(&month) { return Err(wrong()); }
    let month = Month(month as u8 - 1);
    if !(1..=month.days()).contains(&day) { return Err(wrong()); }
    Ok(Day::of(year, month, day as u8))
}

/// Says each stage once, with the seconds since the beginning.
pub(crate) struct Telling<'a> { names: Plain<'a>, begun: Instant, last: Mutex<String> }

impl<'a> Telling<'a> {
    pub fn new(names: Plain<'a>) -> Telling<'a> { Telling { names, begun: now(), last: Mutex::new(String::new()) } }
    fn tell(&self, said: &Said, share: f32) {
        let text = self.names.say(said);
        let mut last = self.last.lock().unwrap_or_else(|e| e.into_inner());
        if *last == text { return; }
        eprintln!("{:7.1} s {:3.0}%  {text}", self.begun.elapsed().as_secs_f64(), share * 100.0);
        *last = text;
    }
}

impl planet::Watch for Telling<'_> {
    fn stage(&self, said: Said, share: f32) { self.tell(&said, share); }
    fn look(&self, _: std::sync::Arc<planet::Glimpse>) {}
}
impl world::Waiting for Telling<'_> {
    fn stage(&self, said: Said, share: f32) { self.tell(&said, share); }
}
