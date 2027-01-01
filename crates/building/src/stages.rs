//! The stages of one work, and what follows from how far each of them is.
//!
//! A region has tens of thousands of plans, and at the end of a year most of them stand still. Each looks every
//! day at what is sold today and adds up its bill once or twice a week, and what it needs in the next weeks is the
//! same until a stage goes forward or is drawn again. So that is worked out when it is first asked for and kept with the stages:
//! the bill is then one look at the prices and at the yard.
//!
//! Nobody has to remember to throw it away. A stage can be changed only through [`Stages::change`] and
//! [`Stages::anew`], and both forget what followed from it. Nothing of it is kept in a game.

use crate::bill::{self, Stage, UNIT, put};
use crate::buying::{Need, WEEKS_AHEAD};
use crate::in_hand;
use base::*;
use board::Look;
use facts::Ware;
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Stages {
    all: Vec<Stage>,
    #[serde(skip)]
    days: OnceLock<Days>,
    #[serde(skip)]
    ahead: Ahead,
}

/// When its goods are sold and its hands hired, in the town where it is built.
#[derive(Clone, Debug)]
struct Days {
    /// The weekdays on which hands of its trades are hired, and on which any of its goods is sold, a bit for each.
    hired: u8,
    sells: u8,
    sold: Vec<Sold>,
}

/// A good of one of its stages, by the weekday on which it is sold.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Sold { day: u8, stage: u16, wears: bool, at: u16 }

/// What it takes from now on, as far as anybody has asked.
#[derive(Clone, Debug, Default)]
struct Ahead {
    weeks_left: OnceLock<f64>,
    needs: OnceLock<Needs>,
    /// Goods and hours of the next so many weeks. Six different whiles are asked for, from a fortnight to the end.
    takes: [OnceLock<Box<Takes>>; 6],
}

/// What it needs of everything, one weekday after another, and where each of them begins.
#[derive(Clone, Debug)]
struct Needs { from: [u16; 8], all: Vec<Need> }

/// Goods to be laid and worn, and hours to be paid, in the next so many weeks.
#[derive(Clone, Debug)]
pub struct Takes { pub weeks: f64, pub goods: Vec<(GoodId, f64)>, pub hours: Vec<(TradeId, f64)> }

impl std::ops::Deref for Stages {
    type Target = [Stage];
    fn deref(&self) -> &[Stage] { &self.all }
}

impl<'a> IntoIterator for &'a Stages {
    type Item = &'a Stage;
    type IntoIter = std::slice::Iter<'a, Stage>;
    fn into_iter(self) -> Self::IntoIter { self.all.iter() }
}

impl From<Vec<Stage>> for Stages {
    fn from(all: Vec<Stage>) -> Stages { Stages { all, ..Stages::default() } }
}

impl Stages {
    /// To move them on, or to make them larger. Of which goods and trades they are stays as it was.
    pub fn change(&mut self) -> &mut [Stage] {
        self.ahead = Ahead::default();
        &mut self.all
    }
    /// To draw them anew, of other stuff.
    pub fn anew(&mut self) -> &mut [Stage] {
        self.elsewhere();
        &mut self.all
    }
    /// They are the same in another town, where each thing has another market day.
    pub fn elsewhere(&mut self) {
        self.days = OnceLock::new();
        self.ahead = Ahead::default();
    }

    /// The next free number of a place: as many of them as there are to go through.
    pub fn places(&self) -> usize { self.iter().map(|s| s.place as usize + 1).max().unwrap_or(1) }

    /// Weeks until all of it is done, if nothing is wanting.
    pub fn weeks_left(&self) -> f64 { *self.ahead.weeks_left.get_or_init(|| bill::weeks_left(&self.all)) }

    /// Which share of each stage falls into the next weeks, `left` saying for how many each place goes on.
    pub fn shares(&self, mut left: Vec<f64>) -> impl Iterator<Item = f64> {
        self.all.iter().map(move |s| {
            let left = &mut left[s.place as usize];
            let rest = (1.0 - s.done).max(0.0);
            if rest <= 0.0 || *left <= 0.0 { return 0.0; }
            let long = s.weeks * rest;
            let share = if long <= *left { rest } else { rest * *left / long };
            *left -= long;
            share
        })
    }

    /// Hours of each trade in the next so many weeks, at each place.
    pub fn hours_soon(&self, weeks: Vec<f64>) -> Vec<(TradeId, f64)> {
        let mut out = Vec::new();
        for (stage, share) in self.iter().zip(self.shares(weeks)) {
            if share > 0.0 { stage.hours_now().iter().for_each(|(t, h)| put(&mut out, *t, h * share)); }
        }
        out
    }

    /// What the work of the next so many weeks will take, kept for whoever asks for the same while again.
    pub fn takes<R>(&self, weeks: f64, look_at: impl FnOnce(&Takes) -> R) -> R {
        for kept in &self.ahead.takes {
            let kept = kept.get_or_init(|| Box::new(self.takes_in(weeks)));
            if kept.weeks == weeks { return look_at(kept); }
        }
        look_at(&self.takes_in(weeks))
    }
    /// The same, worked out for this once.
    pub fn takes_in(&self, weeks: f64) -> Takes {
        let mut goods: Vec<(GoodId, f64)> = Vec::new();
        for (stage, share) in self.iter().zip(self.shares(vec![weeks; self.places()])) {
            if share <= 0.0 { continue; }
            stage.goods.iter().for_each(|(g, n)| put(&mut goods, *g, n * share));
            stage.wear.iter().for_each(|(g, n)| put(&mut goods, *g, n * share * (1.0 - stage.lacks)));
        }
        Takes { weeks, goods, hours: self.hours_soon(vec![weeks; self.places()]) }
    }

    fn days(&self, look: &Look, town: TownId) -> &Days {
        self.days.get_or_init(|| {
            let hired = |t: TradeId| 1u8 << look.market_day(town, look.facts.ware(Ware::Hours(t)));
            let hired = self.iter().flat_map(|s| s.hours.iter().chain(&s.by_hand)).fold(0, |days, (t, _)| days | hired(*t));
            let mut sold = Vec::new();
            for (stage, s) in self.iter().enumerate() {
                for (wears, list) in [(false, &s.goods), (true, &s.wear)] {
                    let day = |g: GoodId| look.market_day(town, look.facts.ware(Ware::Good(g))) as u8;
                    sold.extend(list.iter().enumerate().map(|(at, (g, _))| Sold { day: day(*g), stage: stage as u16, wears, at: at as u16 }));
                }
            }
            sold.sort_unstable();
            let kit = look.facts.find.kit.filter(|_| hired != 0).map_or(0, |kit| 1 << look.market_day(town, look.facts.ware(Ware::Good(kit))));
            Days { hired, sells: sold.iter().fold(kit, |days, s: &Sold| days | 1 << s.day), sold }
        })
    }

    /// Does anybody come to be hired today whom the work could use?
    pub fn hires_today(&self, look: &Look, town: TownId) -> bool { self.days(look, town).hired & (1 << look.day.of_week()) != 0 }

    /// The weekdays on which any of its goods is sold, a bit for each, however late it is wanted.
    pub fn sold_on(&self, look: &Look, town: TownId) -> u8 { self.days(look, town).sells }

    /// The weekdays on which it could buy or hire anything, a bit for each, and perhaps some more.
    pub fn market_days(&self, look: &Look, town: TownId) -> u8 {
        let days = self.days(look, town);
        days.hired | self.ahead.needs.get().map_or(days.sells, |n| (0..7).filter(|d| n.from[*d] < n.from[d + 1]).fold(0, |days, d| days | 1 << d))
    }

    /// Everything the work asks for in the next weeks, what is laid and what the machines use up.
    pub fn needs(&self, look: &Look, town: TownId) -> &[Need] { &self.by_day(look, town).all }
    /// The same of what is sold today, which is about a seventh of it.
    pub fn needs_today(&self, look: &Look, town: TownId) -> &[Need] {
        let (needs, today) = (self.by_day(look, town), look.day.of_week() as usize);
        &needs.all[needs.from[today] as usize..needs.from[today + 1] as usize]
    }
    fn by_day(&self, look: &Look, town: TownId) -> &Needs {
        self.ahead.needs.get_or_init(|| {
            let sold = &self.days(look, town).sold;
            let mut shares = vec![[0.0; 4]; self.len()];
            for (soon, weeks) in WEEKS_AHEAD.into_iter().enumerate() {
                for (stage, share) in shares.iter_mut().zip(self.shares(vec![weeks; self.places()])) { stage[soon] = share; }
            }
            // What the hands use up of spades and trowels goes by the hours of the same weeks.
            let hours = WEEKS_AHEAD.map(|weeks| self.hours_soon(vec![weeks; self.places()]));
            let kit = in_hand::needs(look, hours.each_ref().map(Vec::as_slice)).map(|n| (look.market_day(town, look.facts.ware(Ware::Good(n.good))) as u8, n));
            let (mut all, mut from) = (Vec::new(), [0; 8]);
            for day in 0..7 {
                let at = |day: u8| sold.partition_point(|s| s.day < day);
                let mut today = Vec::new();
                self.needs_of(&sold[at(day)..at(day + 1)], &shares, &mut today);
                if let Some((_, n)) = kit.filter(|k| k.0 == day) { in_hand::beside(&mut today, n); }
                all.append(&mut today);
                from[day as usize + 1] = all.len() as u16;
            }
            Needs { from, all }
        })
    }

    /// Of the goods of one day, in the order of the stages. `shares` says which part of each stage is done within two
    /// weeks, four, eight and sixteen.
    fn needs_of(&self, goods: &[Sold], shares: &[[f64; 4]], out: &mut Vec<Need>) {
        let from = out.len();
        let of = |s: &Sold| { let stage = &self.all[s.stage as usize]; if s.wears { stage.wear[s.at as usize] } else { stage.goods[s.at as usize] } };
        // Whichever stage asks for a good soonest says how much of the work hangs on it.
        for soon in 0..WEEKS_AHEAD.len() {
            for s in goods.iter().filter(|s| shares[s.stage as usize].iter().position(|x| *x > 0.0) == Some(soon)) {
                let (g, n) = of(s);
                if out[from..].iter().any(|o| o.good == g) { continue; }
                out.push(Need { good: g, soon: [0.0; 4], whole: n, weeks_each: self.all[s.stage as usize].weeks / n.max(UNIT), holds_up: !s.wears });
            }
        }
        for s in goods {
            let (shares, (g, n)) = (&shares[s.stage as usize], of(s));
            if !shares.iter().any(|x| *x > 0.0) { continue; }
            let Some(need) = out[from..].iter_mut().find(|o| o.good == g) else { continue };
            for (soon, share) in need.soon.iter_mut().zip(shares) { if *share > 0.0 { *soon += n * share; } }
            need.whole = need.whole.min(n);
            need.holds_up |= !s.wears;
        }
    }
}
