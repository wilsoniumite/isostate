//! The Markets panel's Goods half by goods group (docs/designs/goods-ui.md at v0.6.0,
//! piece 1): sections, their groups, and the groups' goods, each with its
//! Price (the change over ten years of its price index), its Output (£, the
//! books' value of what was made in the year) and its Unmet (the share of
//! demand's value that sellers did not fill). The figures are the core's
//! (`isostate_core::goods_groups`): a recording's are read once as it loads,
//! and a game's come with each year from the game's thread. Nothing here is
//! worked out from the simulation's state.
//!
//! `ISOSTATE_GOODS_FIXTURE=PATH` lays a made-up list of about 300 goods over
//! a recorded game (`tests/fixtures/goods300.toml`), each made-up good
//! borrowing the figures of one of today's, so that the list can be seen and
//! tested at the size matter is taking the goods to. The list's head says
//! "Made-up goods" while it is on. Nothing outside the viewer reads it.

// Bevy 0.20 deprecates Interaction (ui.rs says why it is kept)
#![allow(deprecated)]

use std::sync::{Arc, Mutex};

use bevy::prelude::*;
use bevy::ui::FocusPolicy;
use isostate_core::goods_groups::{self as gg, Figures, GroupLine, Index, Key, SectionLine, Towns, Year};

use serde::Deserialize;

use crate::replay::{self, Good, Replay};
use crate::tips::{row, Tip, TipBody};
use crate::ui::{text, RowHover, INK, MUTED, PAPER_2, RULE};
use crate::spark::{Line as Spot, Of, Spark, Src};
use crate::words::{self, Link, Piece};

// ------------------------------------------------------------------ what the list reads

/// A made-up good's stand-in: the good of the run it borrows its figures
/// from, its price over that good's, the scale of its output and demand, and
/// its first year of output (none: no output by 2049).
#[derive(Clone, Debug, PartialEq)]
pub struct Fake {
    pub like: usize,
    pub factor: f64,
    pub scale: f64,
    pub from: Option<i32>,
    pub seed: u64,
}

/// The goods the list shows, their key and each year's figures.
#[derive(Clone, Default, Debug)]
pub struct Book {
    pub record: Option<Arc<crate::goods_card::Record>>,
    pub key: Key,
    pub names: Vec<String>,
    pub labels: Vec<String>,
    /// each good's place among the run's goods; None for a made-up good
    pub real: Vec<Option<usize>>,
    /// a made-up good's stand-in
    pub fake: Vec<Option<Fake>>,
    /// each year's figures, where the run kept books (`[year]`)
    pub years: Vec<Option<Year>>,
    /// the made-up goods are on (`ISOSTATE_GOODS_FIXTURE`)
    pub made_up: bool,
    /// the price index, worked out when the list is first drawn after a year comes
    index: Arc<Mutex<Option<(usize, Arc<Prices>)>>>,
}

impl PartialEq for Book {
    fn eq(&self, o: &Book) -> bool {
        self.key == o.key && self.names == o.names && self.real == o.real && self.years == o.years && self.made_up == o.made_up
    }
}

/// The game's own key, as the core's content has it, for a record made
/// before the header carried one.
fn game_lines() -> &'static (Vec<SectionLine>, Vec<GroupLine>) {
    static LINES: std::sync::OnceLock<(Vec<SectionLine>, Vec<GroupLine>)> = std::sync::OnceLock::new();
    LINES.get_or_init(|| {
        let c = isostate_core::content::default_content();
        (c.goods_sections, c.goods_groups)
    })
}

/// Whether `name` is a goods group's or a section's name or label, of the
/// game's key or of the made-up goods' where they are on (a `--view`'s
/// `open:GROUP` and `open:SECTION`).
pub fn known_group(name: &str) -> bool {
    let is = |n: &str, l: &str| n.eq_ignore_ascii_case(name) || l.eq_ignore_ascii_case(name);
    let (sections, groups) = game_lines();
    groups.iter().any(|g| is(&g.name, &g.label))
        || sections.iter().any(|s| is(&s.name, &s.label))
        || fixture_path().and_then(|p| std::fs::read_to_string(p).ok()).and_then(|t| toml::from_str::<FixtureFile>(&t).ok()).is_some_and(|f| f.group.iter().any(|g| is(&g.name, &g.label)) || f.section.iter().any(|s| is(&s.name, &s.label)))
}

/// A unit's mass in kilograms by the good's name, as the game's content says it.
pub fn unit_kg(name: &str) -> Option<f64> {
    static UNITS: std::sync::OnceLock<Vec<(String, Option<f64>)>> = std::sync::OnceLock::new();
    let units = UNITS.get_or_init(|| {
        let c = isostate_core::tree::game_content_at(isostate_core::tree::GAME_STAGE);
        (0..c.G).map(|g| (c.good_name[g].clone(), c.unit_t[g])).collect()
    });
    units.iter().find(|u| u.0 == name).and_then(|u| u.1).map(|t| t * 1000.0)
}

impl Book {
    /// The run's own goods under the key its header carries, or, for a record
    /// made before one was, the game's key by the goods' names.
    pub fn of_goods(goods: &[Good], sections: &[SectionLine], groups: &[GroupLine], ny: usize) -> Book {
        let names: Vec<String> = goods.iter().map(|g| g.name.clone()).collect();
        let labels: Vec<String> = goods.iter().map(|g| g.label.clone()).collect();
        let key = if groups.is_empty() {
            let (s, g) = game_lines();
            Key::over(&names, &labels, s, g)
        } else {
            Key::over(&names, &labels, sections, groups)
        };
        let n = names.len();
        Book { key, names, labels, real: (0..n).map(Some).collect(), fake: vec![None; n], years: vec![None; ny], ..Default::default() }
    }

    /// Year `k`'s figures as a game hands them over (`live::goods_year`).
    pub fn take_year(&mut self, k: usize, ny: usize, year: Option<&Year>) {
        if self.years.len() < ny {
            self.years.resize(ny, None);
        }
        if let (Some(slot), Some(y)) = (self.years.get_mut(k), year) {
            *slot = Some(y.clone());
        }
    }

    /// The newest year no later than `k` that has figures.
    pub fn year_by(&self, k: usize) -> Option<(usize, &Year)> {
        (0..=k.min(self.years.len().saturating_sub(1))).rev().find_map(|j| self.years.get(j).and_then(|y| y.as_ref()).map(|y| (j, y)))
    }

    /// The good's place in the list by the run's good, if the list has it.
    pub fn of_real(&self, gi: usize) -> Option<usize> {
        self.real.iter().position(|r| *r == Some(gi))
    }

    /// What the replay keeps of the figures, in bytes.
    pub fn bytes(&self) -> usize {
        self.years.iter().map(|y| y.as_ref().map_or(0, |y| y.bytes())).sum::<usize>() + self.years.len() * std::mem::size_of::<Option<Year>>()
    }
}

/// The figures of a recorded run's books, read as it loads: the books' tables
/// of goods, methods and land, and the uses, year by year (`goods_groups::year`).
/// Nothing is kept of the tables themselves.
#[allow(clippy::too_many_arguments)]
pub fn read_years(book: &mut Book, ny: usize, first: usize, method_out: &[usize], sector_good: &[usize], shapes: (usize, usize), goods: &[f32], methods: &[f32], land: &[f32], use_off: &[i32], use_key: &[i32], use_val: &[f32]) {
    let (n, towns) = shapes;
    let (ng, nm, ns) = (book.names.len(), method_out.len(), sector_good.len());
    let (kg, km, kl) = (isostate_core::accounts::KG, isostate_core::accounts::KM, isostate_core::accounts::KL);
    if goods.len() != n * towns * ng * kg || methods.len() != n * towns * nm * km || land.len() != n * towns * ns * kl || use_off.len() != n + 1 {
        return;
    }
    let makers = gg::Makers { method_out, sector_good };
    book.years.resize(ny, None);
    for j in 0..n {
        let (a, b) = (use_off[j].max(0) as usize, use_off[j + 1].max(0) as usize);
        let uses: Vec<(u32, u32, u32, f32, f32)> = (a..b.min(use_key.len() / 3).min(use_val.len() / 3)).map(|u| (use_key[3 * u] as u32, use_key[3 * u + 1] as u32, use_key[3 * u + 2] as u32, use_val[3 * u], use_val[3 * u + 1])).collect();
        let books = gg::Books {
            towns,
            goods: &goods[j * towns * ng * kg..(j + 1) * towns * ng * kg],
            methods: &methods[j * towns * nm * km..(j + 1) * towns * nm * km],
            land: &land[j * towns * ns * kl..(j + 1) * towns * ns * kl],
            uses: &uses,
        };
        if let Some(slot) = book.years.get_mut(first + j) {
            *slot = Some(gg::year(&book.key, &makers, &books));
        }
    }
}

// ------------------------------------------------------------------ the made-up goods

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FixtureFile {
    section: Vec<SectionLine>,
    group: Vec<FixtureGroup>,
    good: Vec<FixtureGood>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FixtureGroup {
    name: String,
    label: String,
    section: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FixtureGood {
    name: String,
    label: String,
    group: String,
    like: String,
    scale: f64,
    /// its first year of output; 0 for none by 2049
    from: i32,
}

/// `ISOSTATE_GOODS_FIXTURE`: the file of made-up goods to lay over a recorded game, if named.
pub fn fixture_path() -> Option<String> {
    std::env::var("ISOSTATE_GOODS_FIXTURE").ok().filter(|p| !p.is_empty())
}

fn hash(s: &str) -> u64 {
    // FNV-1a: the same on every machine and every run
    s.bytes().fold(0xcbf29ce484222325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3))
}

impl Fake {
    /// Its price over its stand-in's in year `y` (a fraction of a year for a month): the
    /// fixed factor, and a small drift of its own, a few per cent, slow.
    pub fn price_over(&self, y: f64) -> f64 {
        let a = (self.seed % 1000) as f64 / 1000.0 * std::f64::consts::TAU;
        let b = (self.seed / 1000 % 1000) as f64 / 1000.0 * std::f64::consts::TAU;
        let (p1, p2) = (9.0 + (self.seed % 11) as f64, 23.0 + (self.seed / 7 % 13) as f64);
        self.factor * (1.0 + 0.04 * (y / p1 * std::f64::consts::TAU + a).sin() + 0.03 * (y / p2 * std::f64::consts::TAU + b).sin())
    }

    pub(crate) fn made_in(&self, year: i32) -> bool {
        self.from.is_some_and(|f| f <= year)
    }
}

/// The key of a file of made-up goods, and each good's first year of output
/// (none: no output by 2049), in the file's order of goods (the tests' reading).
#[cfg_attr(not(test), allow(dead_code))]
pub fn fixture_key(text: &str) -> Result<(Key, Vec<Option<i32>>), String> {
    let f: FixtureFile = toml::from_str(text).map_err(|e| format!("goods fixture: {e}"))?;
    let names: Vec<String> = f.good.iter().map(|g| g.name.clone()).collect();
    let labels: Vec<String> = f.good.iter().map(|g| g.label.clone()).collect();
    let groups: Vec<GroupLine> = f.group.iter().map(|gr| GroupLine { name: gr.name.clone(), label: gr.label.clone(), section: gr.section.clone(), members: f.good.iter().filter(|g| g.group == gr.name).map(|g| g.name.clone()).collect() }).collect();
    Ok((Key::over(&names, &labels, &f.section, &groups), f.good.iter().map(|g| (g.from > 0).then_some(g.from)).collect()))
}

/// The made-up goods of `text` laid over the run's book: the file's key, today's
/// goods under their own names, and each made-up good with the figures of the
/// good it is like, scaled.
pub fn made_up(r: &Replay, text: &str) -> Result<Book, String> {
    let f: FixtureFile = toml::from_str(text).map_err(|e| format!("goods fixture: {e}"))?;
    let base = &r.goods;
    let mut book = Book { record: base.record.clone(), made_up: true, years: vec![None; base.years.len()], ..Default::default() };
    for g in &f.good {
        let real = r.header.goods.iter().position(|x| x.name == g.name);
        let fake = match real {
            Some(_) => None,
            None => {
                let like = r.header.goods.iter().position(|x| x.name == g.like).ok_or_else(|| format!("goods fixture: {} is like {}, which the run does not have", g.name, g.like))?;
                let seed = hash(&g.name);
                // a price of its own: between a third and three times its stand-in's
                let factor = (3.0f64).powf((seed % 2001) as f64 / 1000.0 - 1.0);
                Some(Fake { like, factor, scale: g.scale, from: (g.from > 0).then_some(g.from), seed })
            }
        };
        book.names.push(g.name.clone());
        book.labels.push(g.label.clone());
        book.real.push(real);
        book.fake.push(fake);
    }
    let groups: Vec<GroupLine> = f.group.iter().map(|gr| GroupLine { name: gr.name.clone(), label: gr.label.clone(), section: gr.section.clone(), members: f.good.iter().filter(|g| g.group == gr.name).map(|g| g.name.clone()).collect() }).collect();
    book.key = Key::over(&book.names, &book.labels, &f.section, &groups);
    // each year's figures: today's goods as the run has them, a made-up good its stand-in's scaled
    for (k, slot) in book.years.iter_mut().enumerate() {
        let Some(Some(y)) = base.years.get(k) else { continue };
        let year = r.y0 + k as i32;
        let n = book.names.len();
        let mut goods = vec![Figures::default(); n];
        let mut towns: Vec<Towns> = vec![[(u16::MAX, 0.0); 3]; n];
        for g in 0..n {
            let (src, scale) = match (&book.real[g], &book.fake[g]) {
                (Some(i), _) => (base.of_real(*i), 1.0),
                (None, Some(fk)) if fk.made_in(year) => (base.of_real(fk.like), fk.scale),
                _ => (None, 0.0),
            };
            let Some(s) = src else { continue };
            let (Some(f), Some(t)) = (y.goods.get(s), y.good_towns.get(s)) else { continue };
            // a made-up good's price is its own, so its money figures go by its price over its stand-in's
            let p = book.fake[g].as_ref().map_or(1.0, |fk| fk.price_over(year as f64));
            let m = scale * p;
            goods[g] = Figures { output: f.output * m, cleared: f.cleared * m, demand: f.demand * m, unmet: f.unmet * m, own_use: f.own_use * m };
            towns[g] = t.map(|(town, v)| (town, v * m as f32));
        }
        *slot = Some(sum_up(&book.key, goods, towns));
    }
    Ok(book)
}

/// A year's figures by group and section summed from its goods', the towns
/// of each group and section from its goods' most unmet towns.
fn sum_up(key: &Key, goods: Vec<Figures>, towns: Vec<Towns>) -> Year {
    let mut y = Year { groups: vec![Figures::default(); key.groups.len()], sections: vec![Figures::default(); key.sections.len()], ..Default::default() };
    let top = |members: &mut dyn Iterator<Item = usize>| -> Towns {
        let mut by: Vec<(u16, f32)> = Vec::new();
        for g in members {
            for &(t, v) in &towns[g] {
                if t == u16::MAX {
                    continue;
                }
                match by.iter_mut().find(|x| x.0 == t) {
                    Some(x) => x.1 += v,
                    None => by.push((t, v)),
                }
            }
        }
        by.sort_by(|a, b| b.1.total_cmp(&a.1));
        let mut out = [(u16::MAX, 0.0); 3];
        for (i, x) in by.into_iter().take(3).enumerate() {
            out[i] = x;
        }
        out
    };
    for (gr, group) in key.groups.iter().enumerate() {
        for &g in &group.goods {
            y.groups[gr].add(&goods[g]);
            y.sections[group.section].add(&goods[g]);
        }
        y.group_towns.push(top(&mut group.goods.iter().copied()));
    }
    for s in &key.sections {
        y.section_towns.push(top(&mut s.groups.iter().flat_map(|&gr| key.groups[gr].goods.iter().copied())));
    }
    y.goods = goods;
    y.good_towns = towns;
    y
}

/// The year's figures with the goods that have no output yet, or have not
/// begun, left out of their group's and section's sums: they are the foot's,
/// not their group's (a good not begun can be asked for, as electrical goods
/// are by 1760, and would read as a group's unmet). Where nothing is left
/// out, the books' own sums and towns stand.
pub fn listed_sums(key: &Key, y: &Year, listed: &[Listed]) -> Year {
    if listed.iter().all(|&l| l == Listed::Yes) {
        return y.clone();
    }
    let goods: Vec<Figures> = (0..y.goods.len()).map(|g| if listed.get(g) == Some(&Listed::Yes) { y.goods[g] } else { Figures::default() }).collect();
    let towns: Vec<Towns> = (0..y.goods.len()).map(|g| if listed.get(g) == Some(&Listed::Yes) { y.good_towns[g] } else { [(u16::MAX, 0.0); 3] }).collect();
    let mut out = sum_up(key, goods, towns);
    // a group or section with every good listed keeps the books' own towns, counted town by town
    for (gr, group) in key.groups.iter().enumerate() {
        if group.goods.iter().all(|&g| listed[g] == Listed::Yes) {
            out.group_towns[gr] = y.group_towns[gr];
        }
    }
    for (s, sec) in key.sections.iter().enumerate() {
        if sec.groups.iter().all(|&gr| key.groups[gr].goods.iter().all(|&g| listed[g] == Listed::Yes)) {
            out.section_towns[s] = y.section_towns[s];
        }
    }
    out
}

// ------------------------------------------------------------------ prices and the index

/// A good's island price in month `t` of the run (`price_X`); a made-up good's
/// from its stand-in's.
pub fn price_month(book: &Book, r: &Replay, g: usize, t: usize) -> Option<f32> {
    match (&book.real[g], &book.fake[g]) {
        (Some(i), _) => replay::month(r, &format!("price_{}", r.header.goods[*i].name), t),
        (None, Some(fk)) => replay::month(r, &format!("price_{}", r.header.goods[fk.like].name), t).map(|p| p * fk.price_over(r.y0 as f64 + t as f64 / 12.0) as f32),
        _ => None,
    }
}

/// Each good's yearly price and output (the means of the year's months), for
/// the index: `[good][year]`, NaN where not known, and a made-up good's output
/// nothing before its first year.
fn yearly_series(book: &Book, r: &Replay) -> (Vec<Vec<f64>>, Vec<Vec<f64>>) {
    let years = r.ny;
    let row = |name: &str| -> Vec<f64> { replay::yearly(r, name).into_iter().map(|v| v as f64).chain(std::iter::repeat(f64::NAN)).take(years).collect() };
    let mut price = Vec::new();
    let mut out = Vec::new();
    for g in 0..book.names.len() {
        match (&book.real[g], &book.fake[g]) {
            (Some(i), _) => {
                let name = &r.header.goods[*i].name;
                price.push(row(&format!("price_{name}")));
                out.push(row(&format!("out_{name}")));
            }
            (None, Some(fk)) => {
                let name = &r.header.goods[fk.like].name;
                let (p, q) = (row(&format!("price_{name}")), row(&format!("out_{name}")));
                price.push(p.iter().enumerate().map(|(k, v)| v * fk.price_over((r.y0 + k as i32) as f64)).collect());
                out.push(q.iter().enumerate().map(|(k, v)| if fk.made_in(r.y0 + k as i32) { v * fk.scale } else { 0.0 }).collect());
            }
            _ => {
                price.push(vec![f64::NAN; years]);
                out.push(vec![0.0; years]);
            }
        }
    }
    (price, out)
}

/// Each good's yearly price and output, and the index of every good, group
/// and section on them.
#[derive(Debug, Default)]
pub struct Prices {
    pub ix: Index,
    /// `[good][year]`
    pub price: Vec<Vec<f64>>,
    pub out: Vec<Vec<f64>>,
}

/// The price index of every good, group and section, linked as the game's
/// measure is (`linked.rs`: a link every five years, a basket of the five years
/// before), kept until the run has another year.
pub fn prices(book: &Book, r: &Replay) -> Arc<Prices> {
    let mut cache = book.index.lock().unwrap();
    if let Some((filled, ix)) = cache.as_ref() {
        if *filled == r.filled {
            return ix.clone();
        }
    }
    let (price, out) = yearly_series(book, r);
    let p = isostate_core::linked::LinkedParams::game();
    // (a year still being played has a part of its months: the index stops at the last whole one)
    let years = r.filled.min(r.ny);
    let ix = gg::index(&book.key, &price, &out, years, p.link as usize, p.window as usize);
    let all = Arc::new(Prices { ix, price, out });
    *cache = Some((r.filled, all.clone()));
    all
}

// ------------------------------------------------------------------ the list's lines

/// What becomes of a good in the list in a year.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Listed {
    /// not begun: not listed (docs/rules/tree.md)
    No,
    /// begun, and never made: listed, greyed
    NoOutput,
    /// Has had output by this date, even if idle in the year shown.
    Yes,
}

/// Each good's place in the list at month `t` of the run.
pub fn listed(book: &Book, r: &Replay, t: usize) -> Vec<Listed> {
    (0..book.names.len())
        .map(|g| match (&book.real[g], &book.fake[g]) {
            (Some(i), _) if !replay::begun(r, *i, t) => Listed::No,
            (Some(i), _) if !replay::made_by(r, &r.header.goods[*i].name, t) => Listed::NoOutput,
            (Some(_), _) => Listed::Yes,
            (None, Some(fk)) if fk.made_in(r.y0 + (t / 12) as i32) => Listed::Yes,
            _ => Listed::NoOutput,
        })
        .collect()
}

/// Past this many lines with every section open, the sections start shut
/// (counted, never measured against the window).
pub const FOLD_AT: usize = 40;

/// How the list is laid out: by the key's sections and groups, or by how many steps of making
/// stand between a good and the land (`stages`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum By {
    #[default]
    Kind,
    Chain,
}

/// Which sections and groups the player has opened and shut, and how the list is laid out.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Folds {
    /// sections shut by a click, while the list is short enough to start open
    pub shut: Vec<usize>,
    /// the section opened last, while the list starts shut
    pub last: Option<usize>,
    /// groups opened to their goods
    pub groups: Vec<usize>,
    /// by the key, or by the chain of making
    pub by: By,
    /// the same as `shut` and `last`, for the chain's steps
    pub steps_shut: Vec<usize>,
    pub step_last: Option<usize>,
}

impl Folds {
    /// A click on a section's line.
    pub fn section(&mut self, s: usize, long: bool) {
        fold(&mut self.shut, &mut self.last, s, long);
    }

    /// A click on a step's line, in the list by the chain.
    pub fn step(&mut self, s: usize, long: bool) {
        fold(&mut self.steps_shut, &mut self.step_last, s, long);
    }

    /// A click on the index: that section (or step) alone open, or with none, as the list began.
    pub fn jump(&mut self, to: Option<usize>, long: bool, all: usize) {
        let (shut, last) = match self.by {
            By::Kind => (&mut self.shut, &mut self.last),
            By::Chain => (&mut self.steps_shut, &mut self.step_last),
        };
        *last = to;
        shut.clear();
        if let (Some(s), false) = (to, long) {
            shut.extend((0..all).filter(|&x| x != s));
        }
    }

    /// The section (or step) the index shows as chosen: the one open alone.
    pub fn jumped(&self, long: bool, all: usize) -> Option<usize> {
        let (shut, last) = match self.by {
            By::Kind => (&self.shut, self.last),
            By::Chain => (&self.steps_shut, self.step_last),
        };
        if long {
            last
        } else if shut.len() + 1 == all {
            (0..all).find(|x| !shut.contains(x))
        } else {
            None
        }
    }

    /// A click on a group's row.
    pub fn group(&mut self, gr: usize) {
        match self.groups.iter().position(|&x| x == gr) {
            Some(i) => {
                self.groups.remove(i);
            }
            None => self.groups.push(gr),
        }
    }

    /// Open a group and its section, as a link to it does.
    pub fn show(&mut self, key: &Key, gr: usize) {
        let s = key.groups[gr].section;
        self.by = By::Kind;
        self.shut.retain(|&x| x != s);
        self.last = Some(s);
        if !self.groups.contains(&gr) {
            self.groups.push(gr);
        }
    }
}

fn fold(shut: &mut Vec<usize>, last: &mut Option<usize>, s: usize, long: bool) {
    if long {
        *last = if *last == Some(s) { None } else { Some(s) };
    } else if let Some(i) = shut.iter().position(|&x| x == s) {
        shut.remove(i);
    } else {
        shut.push(s);
    }
}

/// A line of the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Line {
    Section(usize),
    /// a group of more than one good and the number of its goods known in the run
    Group(usize, usize),
    /// a good: of a group of one, of a step or of a search (depth 1), or inside an open group (depth 2)
    Good(usize, u8),
    /// a step of the chain (`stages`)
    Step(usize),
    /// the head of a search's answers, and how many
    Found(usize),
}

/// Whether the list by the key is long: more than `FOLD_AT` lines with every section open and
/// its groups shut, counted over the whole key and not the goods known so far, so that the list
/// does not fold of itself while a run goes on.
pub fn long_by_kind(key: &Key) -> bool {
    let groups = |s: &gg::Section| s.groups.iter().filter(|&&gr| !key.groups[gr].goods.is_empty()).count();
    key.sections.iter().map(groups).filter(|&n| n > 0).map(|n| 1 + n).sum::<usize>() > FOLD_AT
}

/// Whether the list by the chain is long: every good and its step's line.
pub fn long_by_chain(key: &Key) -> bool {
    key.group_of.len() + STEPS.len() > FOLD_AT
}

/// The list's lines, and whether it is long (`long_by_kind`), from each good's place
/// (`listed`). Every good the run knows of has its line, greyed while it is not made
/// (`draw`), so that a line keeps its place while goods come into use and go out of it: only a
/// good newly known (its idea found and its first made) adds a line.
pub fn lines(key: &Key, listed: &[Listed], folds: &Folds) -> (Vec<Line>, bool) {
    let known = |g: usize| listed[g] != Listed::No;
    let has = |gr: usize| key.groups[gr].goods.iter().any(|&g| known(g));
    let long = long_by_kind(key);
    let mut out = Vec::new();
    for (s, sec) in key.sections.iter().enumerate() {
        let groups: Vec<usize> = sec.groups.iter().copied().filter(|&gr| has(gr)).collect();
        if groups.is_empty() {
            continue;
        }
        out.push(Line::Section(s));
        let open = if long { folds.last == Some(s) } else { !folds.shut.contains(&s) };
        if !open {
            continue;
        }
        for gr in groups {
            let goods = &key.groups[gr].goods;
            if goods.len() == 1 {
                out.push(Line::Good(goods[0], 1));
                continue;
            }
            let rows = goods.iter().copied().filter(|&g| known(g));
            out.push(Line::Group(gr, rows.clone().count()));
            if folds.groups.contains(&gr) {
                out.extend(rows.map(|g| Line::Good(g, 2)));
            }
        }
    }
    (out, long)
}

/// The goods in the key's order: by section, by group, as the list shows them.
pub fn key_order(key: &Key) -> Vec<usize> {
    key.sections.iter().flat_map(|s| s.groups.iter().flat_map(|&gr| key.groups[gr].goods.iter().copied())).collect()
}

/// The steps of the chain, as the list by the chain names them: a good no works makes (the
/// farms', the woods', the pits'), one made from those, and so on.
pub const STEPS: [&str; 4] = ["From the land", "One step made", "Two steps made", "Three or more"];

/// The list's lines by the chain: each step that has a good known, and under an open one its
/// goods in the key's order.
pub fn chain_lines(key: &Key, listed: &[Listed], steps: &[u8], folds: &Folds) -> (Vec<Line>, bool) {
    let long = long_by_chain(key);
    let order = key_order(key);
    let mut out = Vec::new();
    for s in 0..STEPS.len() {
        let goods: Vec<usize> = order.iter().copied().filter(|&g| listed[g] != Listed::No && steps.get(g).map_or(0, |&x| (x as usize).min(STEPS.len() - 1)) == s).collect();
        if goods.is_empty() {
            continue;
        }
        out.push(Line::Step(s));
        let open = if long { folds.step_last == Some(s) } else { !folds.steps_shut.contains(&s) };
        if open {
            out.extend(goods.into_iter().map(|g| Line::Good(g, 1)));
        }
    }
    (out, long)
}

/// The list's lines for a search: the goods known in the run whose name or group the words
/// begin (`search::matches`), in the key's order, under a line that counts them.
pub fn found_lines(book: &Book, listed: &[Listed], words: &str) -> Vec<Line> {
    let key = &book.key;
    let hits: Vec<usize> = key_order(key).into_iter().filter(|&g| listed[g] != Listed::No && (crate::search::matches(words, &book.labels[g]) || crate::search::matches(words, &book.names[g]) || crate::search::matches(words, &key.groups[key.group_of[g]].label))).collect();
    std::iter::once(Line::Found(hits.len())).chain(hits.into_iter().map(|g| Line::Good(g, 1))).collect()
}

/// Each good of the list's book by its step of the chain: 0 for a good no method of the run
/// makes, else one more than the deepest input of the shallowest method that makes it (a good
/// made from nothing but hands and heat is the land's). A made-up good stands at its stand-in's.
pub fn stages(book: &Book, r: &Replay) -> Vec<u8> {
    let real = real_stages(r);
    (0..book.names.len()).map(|g| book.real[g].or(book.fake[g].as_ref().map(|f| f.like)).and_then(|i| real.get(i).copied()).unwrap_or(0)).collect()
}

/// `stages` over the run's own goods.
pub fn real_stages(r: &Replay) -> Vec<u8> {
    let n = r.header.goods.len();
    let mut st = vec![u8::MAX; n];
    for (g, s) in st.iter_mut().enumerate() {
        if !r.header.methods.iter().any(|m| m.out == g) {
            *s = 0;
        }
    }
    // the shallowest way to each, settled by passes (a loop of goods, each made from another, ends at the cap)
    for _ in 0..n.max(1) {
        let mut moved = false;
        for m in &r.header.methods {
            let ins = m.inputs.as_deref().unwrap_or(&[]);
            let deepest = ins.iter().map(|&(g, _)| st.get(g).copied().unwrap_or(0)).max();
            let v = match deepest {
                None => 0,
                Some(u8::MAX) => continue,
                Some(d) => d.saturating_add(1).min(9),
            };
            if m.out < n && v < st[m.out] {
                st[m.out] = v;
                moved = true;
            }
        }
        if !moved {
            break;
        }
    }
    st.iter().map(|&s| if s == u8::MAX { 1 } else { s }).collect()
}

/// What good `g` of the list's book is made from and what it goes into, by the run's methods: the
/// goods of the book, each once, in the key's order. A made-up good's are its stand-in's, as far
/// as the book has them.
pub fn chain_of(book: &Book, r: &Replay, g: usize) -> (Vec<usize>, Vec<usize>) {
    let Some(i) = book.real[g].or(book.fake[g].as_ref().map(|f| f.like)) else { return (Vec::new(), Vec::new()) };
    let mut from = Vec::new();
    let mut into = Vec::new();
    for m in &r.header.methods {
        let ins = m.inputs.as_deref().unwrap_or(&[]);
        if m.out == i {
            from.extend(ins.iter().map(|x| x.0));
        }
        if ins.iter().any(|x| x.0 == i) {
            into.push(m.out);
        }
    }
    let order = key_order(&book.key);
    let place = |v: Vec<usize>| -> Vec<usize> {
        let mut out: Vec<usize> = v.into_iter().filter(|&x| x != i).filter_map(|x| book.of_real(x)).collect();
        out.sort_by_key(|b| order.iter().position(|o| o == b));
        out.dedup();
        out
    };
    (place(from), place(into))
}

// ------------------------------------------------------------------ words and figures

/// A change as the list shows it: up or down and a whole per cent, steady
/// within 3% (`up` for ▲, which the type lacks and is drawn: `None` for steady).
pub fn change(c: f64) -> Option<(Option<bool>, String)> {
    if !c.is_finite() {
        return None;
    }
    if c.abs() < 0.03 {
        return Some((None, "steady".into()));
    }
    Some((Some(c > 0.0), format!("{:.0}%", c.abs() * 100.0)))
}

/// A change in words, for a tooltip's line (the type has no triangles): "+6%",
/// "−38%", "steady".
pub fn change_words(c: f64) -> String {
    match change(c) {
        None => "\u{2013}".into(),
        Some((None, s)) => s,
        Some((Some(true), s)) => format!("+{s}"),
        Some((Some(false), s)) => format!("\u{2212}{s}"),
    }
}

/// Money in the few characters a column has: £9.57M, £15.8M, £142M, £854k, £88k, £430.
pub fn money_short(v: f64) -> String {
    let a = v.abs();
    let s = if a >= 999.5e6 {
        format!("{:.2}bn", a / 1e9)
    } else if a >= 99.95e6 {
        format!("{:.0}M", a / 1e6)
    } else if a >= 9.995e6 {
        format!("{:.1}M", a / 1e6)
    } else if a >= 999.5e3 {
        format!("{:.2}M", a / 1e6)
    } else if a >= 999.5 {
        format!("{:.0}k", a / 1e3)
    } else {
        format!("{a:.0}")
    };
    if v < 0.0 && a >= 0.5 { format!("\u{2212}\u{a3}{s}") } else { format!("\u{a3}{s}") }
}

/// Unmet as the list shows it: to one decimal, blank under 0.05% (rounding, not a threshold).
pub fn unmet_words(share: f64) -> String {
    if share >= 0.0005 { format!("{:.1}%", share * 100.0) } else { String::new() }
}

/// The colour of a group: its section's hue, lighter and darker in turn by its
/// order in the section, so that neighbours differ. Piece 3's Making chart
/// draws with it; the list's sections' swatches are the section's own hue.
#[cfg_attr(not(test), allow(dead_code))]
pub fn group_colour(key: &Key, gr: usize) -> Color {
    let s = &key.sections[key.groups[gr].section];
    let base = hex(&s.hue).unwrap_or(Color::srgb(0.55, 0.55, 0.55));
    let i = key.order_in_section(gr);
    // 0, +1, -1, +2, -2 ... steps of a ninth toward white or black
    let step = ((i + 1) / 2) as f32 * if i % 2 == 1 { 1.0 } else { -1.0 } / 9.0;
    let c = base.to_srgba();
    let mix = |x: f32| if step >= 0.0 { x + (1.0 - x) * step } else { x * (1.0 + step) };
    Color::srgb(mix(c.red), mix(c.green), mix(c.blue))
}

/// A section's own hue.
pub fn section_colour(key: &Key, s: usize) -> Color {
    hex(&key.sections[s].hue).unwrap_or(Color::srgb(0.55, 0.55, 0.55))
}

fn hex(s: &str) -> Option<Color> {
    let v = u32::from_str_radix(s.strip_prefix('#')?, 16).ok()?;
    Some(Color::srgb_u8((v >> 16) as u8, (v >> 8) as u8, v as u8))
}

// ------------------------------------------------------------------ drawing

/// The columns, and the indent of each level. They come to the side panel's
/// list (`ui::GOODS_W`): the name has 171 px, and a good's name inside a group
/// inside a section 155 px, which holds a name of 24 letters at the list's
/// type (150 px); the tests measure it with the font.
pub const PRICE_W: f32 = 52.0;
pub const OUTPUT_W: f32 = 56.0;
pub const UNMET_W: f32 = 44.0;
pub const GAP: f32 = 4.0;
pub const PAD: f32 = 6.0;
pub const INDENT: f32 = 8.0;
pub const NAME_W: f32 = crate::ui::GOODS_W - 2.0 * PAD - PRICE_W - OUTPUT_W - UNMET_W - 3.0 * GAP;
/// The type of a section's and a group's name, and of a good's inside a group.
pub const NAME_SIZE: f32 = 14.0;
pub const DEEP_SIZE: f32 = 14.0;
pub const FIGURE_SIZE: f32 = 13.0;
/// The triangles of change and of opening, drawn (the type has none).
pub const MARK: f32 = 10.0;

/// A section's line: click to fold or open it.
#[derive(Component)]
pub struct SectionRow(pub usize);
/// A group's row: click to open its goods or shut them.
#[derive(Component)]
pub struct GroupRow(pub usize);

/// What the Goods half draws with.
pub struct Ctx<'a> {
    pub f: &'a Handle<Font>,
    pub icons: Option<&'a crate::icons::Icons>,
    pub r: &'a Replay,
    pub book: &'a Book,
    /// the year the figures are of (the last closed), and the year the clock stands in
    pub k: usize,
    /// the marked month, going by the month
    pub by_month: Option<usize>,
    pub prices: &'a Prices,
    /// the interface's accent, for the chips over the list (`ui::accent`)
    pub accent: Color,
}

/// The Price of a chain: the change over ten years in year `k` (or over twelve
/// months to month `m`), from the chain's beginning where it begins later;
/// and the years it is over.
pub(crate) fn price_change(cx: &Ctx, chain: &gg::Chain) -> Option<f64> {
    let begins = chain.begins()?;
    match cx.by_month {
        Some(m) => {
            let back = m.saturating_sub(12).max(begins * 12);
            let at = |t: usize| chain.at(t / 12, |g| price_month(cx.book, cx.r, g, t).map_or(f64::NAN, |p| p as f64));
            let (now, then) = (at(m), at(back));
            (now.is_finite() && then.is_finite() && then > 0.0 && back < m).then(|| now / then - 1.0)
        }
        None => {
            let price = &cx.prices.price;
            let back = cx.k.saturating_sub(10).max(begins);
            let at = |k: usize| chain.at(k, |g| price[g].get(k).copied().unwrap_or(f64::NAN));
            let (now, then) = (at(cx.k), at(back));
            (now.is_finite() && then.is_finite() && then > 0.0 && back < cx.k).then(|| now / then - 1.0)
        }
    }
}

pub(crate) fn mark(p: &mut ChildSpawnerCommands, cx: &Ctx, up: Option<bool>, size: f32, colour: Color) {
    let Some(icons) = cx.icons else { return };
    let h = match up {
        Some(true) => &icons.up,
        Some(false) => &icons.down,
        None => &icons.right,
    };
    p.spawn(crate::icons::icon(h, size, colour));
}

/// The Price, Output and Unmet of a line, each with its tooltip, named for a
/// script by the line's label and the column ("Clay wares unmet").
#[allow(clippy::too_many_arguments)]
pub(crate) fn figures(p: &mut ChildSpawnerCommands, cx: &Ctx, line: &str, chain: Option<&gg::Chain>, fig: Option<(&Figures, &Towns)>, tips: (Option<TipBody>, Option<TipBody>, Option<TipBody>), colour: Color) {
    let (price_tip, out_tip, unmet_tip) = tips;
    let ch = chain.and_then(|c| price_change(cx, c));
    let cell = |p: &mut ChildSpawnerCommands, w: f32, tip: Option<TipBody>, label: &str, body: &dyn Fn(&mut ChildSpawnerCommands)| {
        let mut e = p.spawn((Node { width: Val::Px(w), flex_shrink: 0.0, justify_content: JustifyContent::FlexEnd, align_items: AlignItems::Center, column_gap: Val::Px(2.0), ..default() }, Interaction::default()));
        if let Some(t) = tip {
            e.insert(Tip::new(format!("{line} {label}"), t));
        }
        e.with_children(|c| body(c));
    };
    cell(p, PRICE_W, price_tip, "price", &|c| {
        if let Some((up, s)) = ch.and_then(change) {
            if up.is_some() {
                mark(c, cx, up, MARK, colour);
            }
            c.spawn((text(cx.f, &s, FIGURE_SIZE, colour), TextLayout::default().with_no_wrap()));
        }
    });
    let (out, unmet) = match fig {
        Some((f, _)) => (money_short(f.output), unmet_words(f.unmet_share())),
        None => (String::new(), String::new()),
    };
    cell(p, OUTPUT_W, out_tip, "output", &|c| {
        c.spawn((text(cx.f, &out, FIGURE_SIZE, colour), TextLayout::default().with_no_wrap()));
    });
    cell(p, UNMET_W, unmet_tip, "unmet", &|c| {
        c.spawn((text(cx.f, &unmet, FIGURE_SIZE, colour), TextLayout::default().with_no_wrap()));
    });
}

fn row_node(depth: u8) -> Node {
    Node { align_items: AlignItems::Center, column_gap: Val::Px(GAP), padding: UiRect::new(Val::Px(PAD), Val::Px(PAD), Val::Px(2.0), Val::Px(2.0)), border_radius: BorderRadius::all(Val::Px(8.0)), margin: UiRect::top(Val::Px(if depth == 0 { 3.0 } else { 0.0 })), ..default() }
}

/// A name in its column, indented by its depth, with a mark before it (none,
/// or the open or shut triangle) and a count after it.
#[allow(clippy::too_many_arguments)]
fn name(p: &mut ChildSpawnerCommands, cx: &Ctx, label: &str, depth: u8, opened: Option<bool>, count: Option<usize>, swatch: Option<Color>, tip: Option<TipBody>, ink: Color) {
    let size = if depth >= 2 { DEEP_SIZE } else { NAME_SIZE };
    let mut e = p.spawn((Node { width: Val::Px(NAME_W), flex_shrink: 0.0, overflow: Overflow::clip_x(), align_items: AlignItems::Center, column_gap: Val::Px(4.0), padding: UiRect::left(Val::Px(INDENT * depth as f32)), ..default() }, Interaction::default()));
    if let Some(t) = tip {
        e.insert(Tip::new(label.to_string(), t));
    }
    e.with_children(|col| {
        if let Some(c) = swatch {
            col.spawn((Node { width: Val::Px(8.0), height: Val::Px(8.0), flex_shrink: 0.0, border_radius: BorderRadius::all(Val::Px(2.0)), ..default() }, BackgroundColor(c)));
        }
        if let Some(open) = opened {
            mark(col, cx, if open { Some(false) } else { None }, MARK, MUTED);
        }
        col.spawn((text(cx.f, label, size, ink), TextLayout::default().with_no_wrap()));
        if let Some(n) = count {
            col.spawn(Node { flex_grow: 1.0, ..default() });
            col.spawn((text(cx.f, &n.to_string(), 12.0, MUTED), TextLayout::default().with_no_wrap(), Node { flex_shrink: 0.0, ..default() }));
        }
    });
}

fn year_label(cx: &Ctx, kf: usize) -> i32 {
    cx.r.y0 + kf as i32
}

/// The tooltips of a line's figures: Price (the basket), Output (own use,
/// net, the change at constant prices) and Unmet (demand, not filled, the
/// most unmet good and towns).
#[allow(clippy::too_many_arguments)]
pub(crate) fn tips_of(cx: &Ctx, label: &str, line: Option<Spot>, chain: Option<&gg::Chain>, goods: &[usize], fig: Option<(&Figures, &Towns)>, y: Option<&Year>, kf: usize) -> (Option<TipBody>, Option<TipBody>, Option<TipBody>) {
    let (price, output, unmet) = tips_bare(cx, label, chain, goods, fig, y, kf);
    // each figure with its history (spark.rs): the good's price in £ (month by month where the
    // list goes so), a group's or a section's index, the books' output and unmet share by year
    let spark = |of: Of| line.map(|l| Spark::one(Src::Goods(l, of)).by_month(if matches!(l, Spot::Good(_)) { cx.by_month } else { None }));
    let with = |t: Option<TipBody>, of: Of| t.map(|t| match spark(of) {
        Some(sp) => t.with_spark(sp),
        None => t,
    });
    (with(price, Of::Price), with(output, Of::Output), with(unmet, Of::Unmet))
}

#[allow(clippy::too_many_arguments)]
fn tips_bare(cx: &Ctx, label: &str, chain: Option<&gg::Chain>, goods: &[usize], fig: Option<(&Figures, &Towns)>, y: Option<&Year>, kf: usize) -> (Option<TipBody>, Option<TipBody>, Option<TipBody>) {
    let g = words::glossary();
    let span = if cx.by_month.is_some() { "in 12 months" } else { "in 10 yr" };
    let ch = chain.and_then(|c| price_change(cx, c));
    let price = chain.and_then(|c| {
        let ch = ch?;
        let link = c.link(cx.by_month.map_or(cx.k, |m| m / 12))?;
        let den: f64 = link.goods.iter().map(|&(_, q, p)| q * p).sum();
        let mut rows = Vec::new();
        if link.goods.len() > 1 {
            let (a, b) = (link.from.saturating_sub(5), link.from.saturating_sub(1));
            rows.push(row("Basket", format!("output {} to {}", cx.r.y0 + a as i32, cx.r.y0 + b.max(a) as i32)));
            let mut parts: Vec<(usize, f64)> = link.goods.iter().map(|&(gd, q, p)| (gd, q * p / den)).collect();
            parts.sort_by(|a, b| b.1.total_cmp(&a.1));
            for (gd, share) in parts.iter().take(8) {
                let own = &cx.prices.ix.goods[*gd];
                let c = price_change(cx, own).map_or("\u{2013}".into(), change_words);
                rows.push(row(cx.book.labels[*gd].clone(), format!("{:.0}% \u{b7} {c}", share * 100.0)));
            }
            if parts.len() > 8 {
                rows.push(row(format!("and {} more", parts.len() - 8), ""));
            }
        }
        Some(TipBody::term(g, "price_index", Some(format!("{} {span}", change_words(ch))), rows))
    });
    let output = fig.map(|(f, _)| {
        let mut rows = vec![row("Used by its own firms", money_short(f.own_use)), row("Net", money_short(f.net()))];
        if let Some(c) = chain {
            let out = &cx.prices.out;
            let back = kf.saturating_sub(10).max(c.begins().unwrap_or(kf));
            let at = |k: usize| c.constant(k, |gd| out[gd].get(k).copied().unwrap_or(f64::NAN));
            let (now, then) = (at(kf), at(back));
            if now.is_finite() && then.is_finite() && then > 0.0 && back < kf {
                rows.push(row("At constant prices", format!("{} in {} yr", change_words(now / then - 1.0), kf - back)));
            }
        }
        let mut t = TipBody::term(g, "output", Some(money_short(f.output)), rows);
        t.term = format!("Output in {}", year_label(cx, kf));
        // (the glossary's output is a firm's, in units: this is a value)
        t.says = g.pieces(&format!("The value of what the firms and farms made in {}, at their towns' prices.", year_label(cx, kf)), Some("output"));
        // (its links are the list's: the glossary's output leads to a firm's capacity and revenue)
        t.links.clear();
        for key in ["own_use", "constant_prices"] {
            if let Some(x) = g.get(key) {
                t.links.push((Link::Term(key.into()), x.name.clone()));
            }
        }
        t
    });
    let unmet = fig.filter(|(f, _)| f.demand > 0.0).map(|(f, towns)| {
        let mut rows = vec![row("Demand", money_short(f.demand)), row("Not filled", money_short(f.unmet))];
        if goods.len() > 1 {
            if let Some(y) = y {
                let worst = goods.iter().copied().filter(|&gd| y.goods[gd].unmet > 0.0).max_by(|&a, &b| y.goods[a].unmet_share().total_cmp(&y.goods[b].unmet_share()));
                if let Some(w) = worst {
                    rows.push(row("Most unmet good", format!("{} {}", cx.book.labels[w], unmet_words(y.goods[w].unmet_share()))));
                }
            }
        }
        let names: Vec<String> = towns.iter().filter(|t| t.0 != u16::MAX && t.1 > 0.0).filter_map(|&(t, v)| cx.r.header.towns.get(t as usize).map(|town| format!("{} {}", town.name, money_short(v as f64)))).collect();
        if !names.is_empty() {
            rows.push(row("Most unmet towns", names.join(" \u{b7} ")));
        }
        let share = unmet_words(f.unmet_share());
        TipBody::term(g, "unmet_demand", Some(if share.is_empty() { "under 0.05%".into() } else { share }), rows)
    });
    let _ = label;
    (price, output, unmet)
}

/// A step's line of the list by the chain: click to fold or open it.
#[derive(Component)]
pub struct StepRow(pub usize);
/// The chips over the list: by the key or by the chain.
#[derive(Component, Clone, Copy)]
pub struct ByChip(pub By);
/// The index over the list: a section (or a step) alone, or None for every one.
#[derive(Component, Clone, Copy)]
pub struct IndexChip(pub Option<usize>);

/// Whether a good is made in the year shown: listed, and with output where the run kept books.
fn made_now(listed: &[Listed], y: Option<&Year>, gd: usize) -> bool {
    listed[gd] == Listed::Yes && y.is_none_or(|y| y.goods.get(gd).is_none_or(|f| f.output > 0.0))
}

/// The Goods half's list: its head, its search and index, and its lines. Whether the list is past
/// its fold (`lines`, `chain_lines`). Every good known in the run has its line from the year it
/// is known, greyed in a year it is not made; the head and the index are each one line or a few
/// that do not change while the clock runs, so nothing below them jumps.
pub fn draw(p: &mut ChildSpawnerCommands, cx: &Ctx, folds: &Folds, open: Option<usize>, search: &crate::search::Search) -> bool {
    let book = cx.book;
    let key = &book.key;
    let month_now = cx.by_month.unwrap_or(cx.k * 12 + 11);
    let listed = listed(book, cx.r, month_now);
    let figs = book.year_by(cx.k);
    let kf = figs.map_or(cx.k, |f| f.0);
    let sums = figs.map(|f| listed_sums(key, f.1, &listed));
    let y = sums.as_ref();
    let words = search.of(crate::search::GOODS).trim().to_string();
    // the head: what the list is, and of when
    let when = match cx.by_month {
        Some(m) => crate::ui::MonthSpan::of(cx.r, m).marked(),
        None => year_label(cx, cx.k).to_string(),
    };
    p.spawn(Node { column_gap: Val::Px(8.0), align_items: AlignItems::Baseline, ..default() }).with_children(|row| {
        row.spawn(text(cx.f, &format!("Goods in {when}"), 15.0, INK));
        if book.made_up {
            // (so that no picture of it can pass for the game)
            row.spawn((Node { padding: UiRect::axes(Val::Px(6.0), Val::Px(1.0)), margin: UiRect::left(Val::Px(6.0)), border_radius: BorderRadius::all(Val::Px(6.0)), ..default() }, BackgroundColor(PAPER_2))).with_children(|c| {
                c.spawn(text(cx.f, "Made-up goods", 13.0, INK));
            });
        }
    });
    // one line under the head, whatever the year: it never pushes the list down as the books come
    let note = match (cx.by_month, y.is_some()) {
        (_, false) => "Price is the change over 10 yr. No books have closed yet.".to_string(),
        (Some(_), true) => format!("Price is the change over 12 months. Output and unmet are {}'s.", year_label(cx, kf)),
        (None, true) if kf != cx.k => format!("Price is the change over 10 yr. Output and unmet are {}'s.", year_label(cx, kf)),
        (None, true) => "Price is the change over 10 yr. Grey: not made this year.".to_string(),
    };
    p.spawn((text(cx.f, &note, 12.5, MUTED), TextLayout::default().with_no_wrap()));
    // the search, and the chips for how the list is laid out
    let accent = cx.accent;
    p.spawn(Node { column_gap: Val::Px(5.0), align_items: AlignItems::Center, margin: UiRect::top(Val::Px(4.0)), ..default() }).with_children(|row| {
        crate::search::field(row, cx.f, crate::search::GOODS, 190.0, "Find a good", search);
        crate::ui::chip_button(row, cx.f, "By kind", folds.by == By::Kind && words.is_empty(), accent, ByChip(By::Kind));
        crate::ui::chip_button(row, cx.f, "By chain", folds.by == By::Chain && words.is_empty(), accent, ByChip(By::Chain));
    });
    let stages = (folds.by == By::Chain).then(|| stages(book, cx.r));
    let (lines, long) = if !words.is_empty() {
        (found_lines(book, &listed, &words), false)
    } else {
        match &stages {
            Some(st) => chain_lines(key, &listed, st, folds),
            None => lines(key, &listed, folds),
        }
    };
    // the index: every section (or step) with a good known, each a chip that opens it alone
    if words.is_empty() {
        let (all, names): (usize, Vec<(usize, String, Option<Color>)>) = match &stages {
            Some(_) => (STEPS.len(), lines.iter().filter_map(|l| if let Line::Step(s) = l { Some((*s, STEPS[*s].to_string(), None)) } else { None }).collect()),
            None => (key.sections.len(), lines.iter().filter_map(|l| if let Line::Section(s) = l { Some((*s, key.sections[*s].label.clone(), Some(section_colour(key, *s)))) } else { None }).collect()),
        };
        let chosen = folds.jumped(long, all);
        p.spawn(Node { column_gap: Val::Px(4.0), row_gap: Val::Px(3.0), flex_wrap: FlexWrap::Wrap, width: Val::Px(crate::ui::GOODS_W), margin: UiRect::top(Val::Px(3.0)), ..default() }).with_children(|row| {
            crate::ui::chip_button(row, cx.f, "All", chosen.is_none(), accent, IndexChip(None));
            for (s, label, _) in names {
                crate::ui::chip_button(row, cx.f, &label, chosen == Some(s), accent, IndexChip(Some(s)));
            }
        });
    }
    // the columns' heads
    p.spawn(Node { column_gap: Val::Px(GAP), padding: UiRect::new(Val::Px(PAD), Val::Px(PAD), Val::Px(4.0), Val::Px(0.0)), border: UiRect::bottom(Val::Px(1.0)), ..default() }).insert(BorderColor::all(RULE)).with_children(|row| {
        for (label, w) in [("Listed", NAME_W), ("Price", PRICE_W), ("Output", OUTPUT_W), ("Unmet", UNMET_W)] {
            row.spawn(Node { width: Val::Px(w), flex_shrink: 0.0, justify_content: JustifyContent::FlexEnd, ..default() }).with_children(|c| {
                c.spawn((text(cx.f, label, 12.0, MUTED), TextLayout::default().with_no_wrap()));
            });
        }
    });
    let g = words::glossary();
    p.spawn(Node { flex_direction: FlexDirection::Column, flex_shrink: 0.0, row_gap: Val::Px(1.0), ..default() }).with_children(|p| {
        for line in lines {
            match line {
                Line::Section(s) => {
                    let open = if long { folds.last == Some(s) } else { !folds.shut.contains(&s) };
                    let sec = &key.sections[s];
                    let groups: Vec<_> = sec.groups.iter().map(|&gr| &key.groups[gr]).filter(|gr| gr.goods.iter().any(|&gd| listed[gd] == Listed::Yes)).collect();
                    let goods: Vec<usize> = groups.iter().flat_map(|gr| gr.goods.iter().copied()).filter(|&gd| listed[gd] == Listed::Yes).collect();
                    let sums = groups.len() >= 2;
                    let fig = y.filter(|_| sums).map(|y| (&y.sections[s], &y.section_towns[s]));
                    let chain = sums.then(|| &cx.prices.ix.sections[s]);
                    let tips = tips_of(cx, &sec.label, Some(Spot::Section(s)), chain, &goods, fig, y, kf);
                    let mut tip = TipBody::term(g, "section", Some(sec.label.clone()), vec![row("Goods groups", groups.iter().map(|gr| gr.label.as_str()).collect::<Vec<_>>().join(" \u{b7} "))]);
                    tip.term = sec.label.clone();
                    let ink = if goods.is_empty() { MUTED } else { INK };
                    p.spawn((row_node(0), Interaction::default(), FocusPolicy::Block, crate::tips::Beside, RowHover { open: false }, SectionRow(s))).with_children(|r| {
                        name(r, cx, &sec.label, 0, Some(open), None, Some(section_colour(key, s)), Some(tip), ink);
                        figures(r, cx, &sec.label, chain, fig, tips, ink);
                    });
                }
                Line::Step(s) => {
                    let open = if long { folds.step_last == Some(s) } else { !folds.steps_shut.contains(&s) };
                    let st = stages.as_deref().unwrap_or(&[]);
                    let n = (0..book.names.len()).filter(|&gd| listed[gd] != Listed::No && st.get(gd).map_or(0, |&x| (x as usize).min(STEPS.len() - 1)) == s).count();
                    let tip = TipBody {
                        term: STEPS[s].into(),
                        says: words::plain("A good no firm makes is the land's: the farms', the woods' and the pits'. One step made is made from those, and so on, by the shortest way the run knows."),
                        ..default()
                    };
                    p.spawn((row_node(0), Interaction::default(), FocusPolicy::Block, crate::tips::Beside, RowHover { open: false }, StepRow(s))).with_children(|r| {
                        name(r, cx, STEPS[s], 0, Some(open), Some(n), None, Some(tip), INK);
                    });
                }
                Line::Found(n) => {
                    let says = match n {
                        0 => "No good known by those words.".to_string(),
                        1 => "1 good. Enter opens its card.".to_string(),
                        n => format!("{n} goods. Enter opens the first's card."),
                    };
                    p.spawn(Node { padding: UiRect::new(Val::Px(PAD), Val::Px(PAD), Val::Px(4.0), Val::Px(2.0)), ..default() }).with_children(|r| {
                        r.spawn(text(cx.f, &says, 12.5, MUTED));
                    });
                }
                Line::Group(gr, n) => {
                    let group = &key.groups[gr];
                    let opened = folds.groups.contains(&gr);
                    let fig = y.map(|y| (&y.groups[gr], &y.group_towns[gr]));
                    let chain = Some(&cx.prices.ix.groups[gr]);
                    let tips = tips_of(cx, &group.label, Some(Spot::Group(gr)), chain, &group.goods, fig, y, kf);
                    let ink = if group.goods.iter().any(|&gd| made_now(&listed, y, gd)) { INK } else { MUTED };
                    p.spawn((row_node(1), BackgroundColor(if opened { PAPER_2 } else { Color::NONE }), Interaction::default(), FocusPolicy::Block, crate::tips::Beside, RowHover { open: opened }, GroupRow(gr))).with_children(|r| {
                        name(r, cx, &group.label, 1, Some(opened), Some(n), None, Some(group_tip(book, gr, &listed)), ink);
                        figures(r, cx, &group.label, chain, fig, tips, ink);
                    });
                    if opened {
                        p.spawn(Node { justify_content: JustifyContent::FlexEnd, ..default() }).with_children(|row| {
                            crate::ui::small_button(row, cx.f, "Card", crate::goods_card::Action::Open(gg::Set::Group(gr)));
                        });
                    }
                }
                Line::Good(gd, depth) => {
                    let gr = key.group_of[gd];
                    // a group of one shows as its good, by the group's label (a step's or a search's goods by their own)
                    let alone = depth == 1 && key.groups[gr].goods.len() == 1 && stages.is_none() && words.is_empty();
                    let label = if alone { key.groups[gr].label.clone() } else { book.labels[gd].clone() };
                    let is_open = open == Some(gd);
                    let made = made_now(&listed, y, gd);
                    let fig = y.filter(|_| listed[gd] == Listed::Yes).map(|y| (&y.goods[gd], &y.good_towns[gd]));
                    let chain = Some(&cx.prices.ix.goods[gd]);
                    let tips = tips_of(cx, &label, Some(Spot::Good(gd)), chain, &[gd], fig, y, kf);
                    let ink = if made { INK } else { MUTED };
                    let tip = good_tip(cx, gd, &label, &listed, made);
                    p.spawn((row_node(depth), BackgroundColor(if is_open { PAPER_2 } else { Color::NONE }), Interaction::default(), FocusPolicy::Block, crate::tips::Beside, RowHover { open: is_open }, crate::ui::GoodRow(gd))).with_children(|r| {
                        name(r, cx, &label, depth, None, None, None, Some(tip), ink);
                        figures(r, cx, &label, chain, fig, tips, ink);
                    });
                }
            }
        }
    });
    long
}

fn member_labels(book: &Book, gr: usize, listed: &[Listed], which: Listed) -> String {
    book.key.groups[gr].goods.iter().filter(|&&gd| listed[gd] == which).map(|&gd| book.labels[gd].as_str()).collect::<Vec<_>>().join(" \u{b7} ")
}

/// Name the goods with output by now apart from those with none yet. A good
/// waiting for its idea belongs in neither place, even in a tooltip.
fn group_tip(book: &Book, gr: usize, listed: &[Listed]) -> TipBody {
    let key = &book.key;
    let group = &key.groups[gr];
    let g = words::glossary();
    let mut rows = vec![row("Section", key.sections[group.section].label.clone()), row("Listed", member_labels(book, gr, listed, Listed::Yes))];
    let rest = member_labels(book, gr, listed, Listed::NoOutput);
    if !rest.is_empty() {
        rows.push(row("No output yet", rest));
    }
    let mut t = TipBody::term(g, "goods_group", None, rows);
    t.term = group.label.clone();
    t.value = Some("Goods group".into());
    t
}

/// A good's tooltip on its name in the list, where its line once opened under it: its price in
/// £ with the history of its price and of how much was made (spark.rs), its unit's mass, and the
/// cheapest and dearest towns in the year (as `firm_card::good_tip`).
fn good_tip(cx: &Ctx, gd: usize, label: &str, listed: &[Listed], made: bool) -> TipBody {
    let r = cx.r;
    let mut rows = Vec::new();
    let price = match cx.by_month {
        Some(m) => price_month(cx.book, r, gd, m),
        None => cx.prices.price[gd].get(cx.k).copied().filter(|v| v.is_finite()).map(|v| v as f32),
    };
    let key = &cx.book.key;
    let gr = key.group_of[gd];
    if key.groups[gr].goods.len() > 1 || key.groups[gr].label != label {
        rows.push(row("Goods group", key.groups[gr].label.clone()));
    }
    match &cx.book.real[gd] {
        Some(i) => {
            let name = &r.header.goods[*i].name;
            if let Some(kg) = unit_kg(name) {
                rows.push(row("Unit", format!("{kg:.0} kg")));
            }
            let ng = r.header.goods.len();
            let mut seen: Vec<(f32, usize)> = (0..r.n_towns).filter_map(|t| r.holds.price(cx.k, t, *i, ng).map(|p| (p, t))).collect();
            seen.sort_by(|a, b| a.0.total_cmp(&b.0));
            let town = |t: usize| r.header.towns.get(t).map_or(String::new(), |x| x.name.clone());
            if let (Some(lo), Some(hi)) = (seen.first(), seen.last()) {
                if lo.1 != hi.1 {
                    rows.push(row("Lowest", format!("{} \u{b7} {}", crate::overlay::coin(lo.0), town(lo.1))));
                    rows.push(row("Highest", format!("{} \u{b7} {}", crate::overlay::coin(hi.0), town(hi.1))));
                }
            }
        }
        None => {
            if let Some(fk) = &cx.book.fake[gd] {
                rows.push(row("Made up", format!("like {}", r.header.goods[fk.like].label.to_lowercase())));
            }
        }
    }
    if !made {
        let year = cx.r.y0 + cx.k as i32;
        rows.push(row("This year", if listed[gd] == Listed::Yes { format!("none made in {year}") } else { "no output yet".into() }));
    }
    TipBody {
        term: label.to_string(),
        value: price.map(crate::overlay::coin),
        says: words::plain("Its price in ink, how much was made a month in brown. A click opens its card."),
        rows,
        spark: Some(Spark::two(Src::Goods(Spot::Good(gd), Of::Price), Src::Made(gd)).by_month(cx.by_month)),
        ..default()
    }
}

/// The pieces of a link to a group, as a card writes it.
pub fn group_link(book: &Book, gr: usize) -> Vec<Piece> {
    vec![Piece::Link(Link::Group(gr), book.key.groups[gr].label.clone())]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn goods(names: &[&str]) -> Vec<Good> {
        names.iter().map(|n| Good { name: n.to_string(), label: n.to_string(), weight: None, price: None, begins: None }).collect()
    }

    #[test]
    fn a_record_without_a_key_takes_the_games_by_name() {
        let book = Book::of_goods(&goods(&["grain", "coal", "nothing_known"]), &[], &[], 3);
        let k = &book.key;
        assert_eq!(k.groups[k.group_of[0]].name, "grain");
        assert_eq!(k.groups[k.group_of[1]].name, "coal_charcoal");
        assert_eq!(k.sections[k.section_of(2)].name, gg::OTHER);
        assert_eq!(book.years.len(), 3);
    }

    #[test]
    fn a_good_known_keeps_its_line_whether_made_or_not_and_a_future_good_has_none() {
        let mut r = replay::made_up(1, 2, 2, vec![0; 4], vec![0; 4], vec![0; 4], vec![-1; 4], &[0], None);
        r.ny = 2;
        r.header.meta.n_years = r.ny;
        r.header.goods = goods(&["iron_ore", "iron", "steel", "rails"]);
        r.header.goods[3].begins = Some(replay::Begins::Idea("railways".into()));
        r.series_names = r.header.goods.iter().map(|g| format!("out_{}", g.name)).collect();
        r.series_len = 12 * r.ny;
        r.series = vec![0.0; 4 * r.series_len];
        r.series[12] = 4.0; // ore this year
        r.series[24] = 1.0; // iron only last year
        r.series[2 * 24 + 14] = 2.0; // steel in March
        r.series[3 * 24 + 15] = 3.0; // rails first become visible in April
        let book = Book::of_goods(&r.header.goods, &[], &[], r.ny);
        let key = &book.key;
        let gr = key.group_of[0];
        let mut folds = Folds::default();
        let feb = listed(&book, &r, 13);
        assert_eq!(feb, [Listed::Yes, Listed::Yes, Listed::NoOutput, Listed::No]);
        // steel, begun and never made, has its line (greyed when drawn); rails, not begun, none
        assert!(lines(key, &feb, &folds).0.contains(&Line::Group(gr, 3)));
        folds.show(key, gr);
        let shown = lines(key, &feb, &folds).0;
        assert_eq!(shown, [Line::Section(key.section_of(0)), Line::Group(gr, 3), Line::Good(0, 2), Line::Good(1, 2), Line::Good(2, 2)]);
        let tip = group_tip(&book, gr, &feb);
        assert_eq!(tip.rows[1], row("Listed", "iron_ore \u{b7} iron"));
        assert_eq!(tip.rows[2], row("No output yet", "steel"));
        // March: steel made, and every line where it was
        assert_eq!(lines(key, &listed(&book, &r, 14), &folds).0, shown);
        // April: rails come, after the others, which keep their places
        let april = lines(key, &listed(&book, &r, 15), &folds).0;
        assert_eq!(&april[..2], &[Line::Section(key.section_of(0)), Line::Group(gr, 4)]);
        assert_eq!(&april[2..], &[Line::Good(0, 2), Line::Good(1, 2), Line::Good(2, 2), Line::Good(3, 2)]);
        // by the chain, with no methods: every good is the land's
        let st = vec![0; 4];
        let (by_chain, _) = chain_lines(key, &feb, &st, &Folds { by: By::Chain, ..default() });
        assert_eq!(by_chain, [Line::Step(0), Line::Good(0, 1), Line::Good(1, 1), Line::Good(2, 1)]);
        // a search: by the good's name or its group's, never a good not begun
        assert_eq!(found_lines(&book, &feb, "ore"), [Line::Found(1), Line::Good(0, 1)]);
        assert_eq!(found_lines(&book, &feb, "iron and"), [Line::Found(3), Line::Good(0, 1), Line::Good(1, 1), Line::Good(2, 1)]);
        assert_eq!(found_lines(&book, &feb, "rails"), [Line::Found(0)]);
    }

    #[test]
    fn the_large_lists_grain_count_matches_the_rows_that_open() {
        let fixture = include_str!("../tests/fixtures/goods300.toml");
        let (key, from) = fixture_key(fixture).unwrap();
        let gr = key.groups.iter().position(|g| g.name == "grain").unwrap();
        let listed: Vec<_> = from.iter().map(|f| if f.is_some_and(|y| y <= 1760) { Listed::Yes } else { Listed::NoOutput }).collect();
        let mut folds = Folds::default();
        folds.show(&key, gr);
        let (rows, long) = lines(&key, &listed, &folds);
        assert!(long);
        // every grain known has its row, made or not
        assert!(rows.contains(&Line::Group(gr, 12)));
        assert_eq!(rows.iter().filter(|l| matches!(l, Line::Good(g, 2) if key.group_of[*g] == gr)).count(), 12);
    }

    #[test]
    fn the_index_opens_one_section_alone_and_all_shuts_it_again() {
        let mut f = Folds::default();
        f.jump(Some(2), false, 5);
        assert_eq!((f.shut.clone(), f.jumped(false, 5)), (vec![0, 1, 3, 4], Some(2)));
        f.jump(None, false, 5);
        assert!(f.shut.is_empty() && f.jumped(false, 5).is_none());
        f.jump(Some(3), true, 5);
        assert_eq!((f.last, f.jumped(true, 5)), (Some(3), Some(3)));
        f.by = By::Chain;
        f.jump(Some(1), true, 4);
        assert_eq!((f.step_last, f.last), (Some(1), Some(3)));
    }

    #[test]
    fn a_goods_step_is_one_more_than_its_deepest_input_by_its_shallowest_method() {
        let mut r = replay::made_up(1, 2, 2, vec![0; 4], vec![0; 4], vec![0; 4], vec![-1; 4], &[0], None);
        r.header.goods = goods(&["ore", "coal", "iron", "steel", "rails", "tool"]);
        let m = |out: usize, inputs: Vec<(usize, f32)>| replay::Method { name: String::new(), label: String::new(), out, k0: 1.0, inputs: Some(inputs), heat: None, labor: None, capital: None, hands: None };
        // iron from ore and coal; steel from iron; rails from steel, or (a short way) from iron;
        // tools from rails and from tools (a loop of their own)
        r.header.methods = vec![m(2, vec![(0, 1.0), (1, 1.0)]), m(3, vec![(2, 1.0)]), m(4, vec![(3, 1.0)]), m(4, vec![(2, 1.0)]), m(5, vec![(5, 1.0)])];
        assert_eq!(real_stages(&r), [0, 0, 1, 2, 2, 1]);
        let book = Book::of_goods(&r.header.goods, &[], &[], 1);
        let (mut from, mut into) = chain_of(&book, &r, 2);
        from.sort();
        into.sort();
        assert_eq!((from, into), (vec![0, 1], vec![3, 4]));
    }

    #[test]
    fn the_figures_read_as_the_list_shows_them() {
        assert_eq!(money_short(9_570_000.0), "\u{a3}9.57M");
        assert_eq!(money_short(15_800_000.0), "\u{a3}15.8M");
        assert_eq!(money_short(142_000_000.0), "\u{a3}142M");
        assert_eq!(money_short(854_000.0), "\u{a3}854k");
        assert_eq!(money_short(88_400.0), "\u{a3}88k");
        assert_eq!(money_short(0.0), "\u{a3}0");
        assert_eq!(unmet_words(0.021), "2.1%");
        assert_eq!(unmet_words(0.0004), "");
        assert_eq!(change(-0.38), Some((Some(false), "38%".into())));
        assert_eq!(change(0.02), Some((None, "steady".into())));
        assert_eq!(change_words(0.06), "+6%");
    }

    #[test]
    fn neighbouring_groups_differ_in_colour() {
        let book = Book::of_goods(&goods(&["stone", "lime", "clay", "bricks", "glass"]), &[], &[], 1);
        let k = &book.key;
        let cs: Vec<[f32; 4]> = (0..k.groups.len()).map(|gr| group_colour(k, gr).to_srgba().to_f32_array()).collect();
        for w in cs.windows(2) {
            assert_ne!(w[0], w[1]);
        }
    }

    /// Every line the list can draw, drawn: at 30 goods and at the made-up
    /// 300, every section and group open and each good opened in turn, so a
    /// node that Bevy refuses (a component twice) fails here and not on screen.
    #[test]
    fn every_line_of_the_list_draws() {
        let c = isostate_core::tree::game_content_at(isostate_core::tree::GAME_STAGE);
        let mut r = replay::made_up(1, 2, 2, vec![0; 4], vec![0; 4], vec![0; 4], vec![-1; 4], &[0], None);
        r.header.goods = c.good_name.iter().zip(&c.good_label).map(|(n, l)| Good { name: n.clone(), label: l.clone(), weight: None, price: None, begins: None }).collect();
        r.goods = Book::of_goods(&r.header.goods, &[], &[], r.ny);
        let fixture = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/goods300.toml")).unwrap();
        let three_hundred = made_up(&r, &fixture).unwrap();
        for book in [&r.goods, &three_hundred] {
            let prices = prices(book, &r);
            let f = Handle::<Font>::default();
            let cx = Ctx { f: &f, icons: None, r: &r, book, k: 0, by_month: None, prices: &prices, accent: Color::BLACK };
            let key = &book.key;
            for s in 0..key.sections.len() {
                for by in [By::Kind, By::Chain] {
                let folds = Folds { last: Some(s), step_last: Some(s.min(STEPS.len() - 1)), groups: (0..key.groups.len()).collect(), by, ..default() };
                for (open, words) in std::iter::once((None, "")).chain((0..book.names.len()).filter(|&g| key.section_of(g) == s).map(|g| (Some(g), ""))).chain([(None, "c")]) {
                    let mut search = crate::search::Search::default();
                    search.set(crate::search::GOODS, words);
                    let mut world = World::new();
                    world.commands().spawn(Node::default()).with_children(|p| {
                        draw(p, &cx, &folds, open, &search);
                    });
                    world.flush();
                    assert!(world.entities().len() > 10, "{} goods, section {s}: nothing drawn", book.names.len());
                }
                }
            }
        }
    }
}
