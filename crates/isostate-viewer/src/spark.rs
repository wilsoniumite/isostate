//! A history in a tooltip: one rule for every number on screen whose past the
//! game keeps (Stella, 20 December 2026: "You hover over something, and then
//! you can see how that thing has moved over time"). A tooltip's body carries a
//! `Spark`, which names the series and nothing more; the series is read from
//! the run when the tooltip opens and painted by `chart.rs`, the same paper and
//! ink as the panels' charts, small. So a list of three hundred goods carries
//! three hundred names, not three hundred histories, and the picture is
//! painted only for the one tooltip the pointer rests on.
//!
//! What a spark can name: a series of the run by its name (the region's
//! people, a good's price), a good's price and making as the goods list has
//! them (a made-up good's from its stand-in), a line of the goods list's
//! figures by year (a group's price index, its output, its unmet share), and a
//! town's people and wage. A new kind of history is a new `Src`.

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use isostate_core::goods_groups::Chain;

use crate::replay::{self, Replay};

/// How a figure of a spark is written at the ends of its scale.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fig {
    /// a price: £0.42, £3.6, £1,204
    Coin,
    /// money in a few characters: £9.57M
    Money,
    /// people, works: 1,204, 412k, 1.2m
    Count,
    /// a quantity that may be small: 0.42, 3.6, 412k
    Qty,
    /// a share: 12%
    Share,
    /// an index on 100
    Index,
    /// so many times: 3.10×
    Times,
}

impl Fig {
    pub fn write(self, v: f32) -> String {
        match self {
            Fig::Coin => crate::overlay::coin(v),
            Fig::Money => crate::goods_list::money_short(v as f64),
            Fig::Count => count(v),
            Fig::Qty => {
                if v >= 99.95 {
                    count(v)
                } else if v >= 9.995 {
                    format!("{v:.1}")
                } else {
                    format!("{v:.2}")
                }
            }
            Fig::Share => {
                if v.abs() < 0.0995 && v != 0.0 {
                    format!("{:.1}%", v * 100.0)
                } else {
                    format!("{:.0}%", v * 100.0)
                }
            }
            Fig::Index => format!("{v:.0}"),
            Fig::Times => format!("{v:.2}\u{00d7}"),
        }
    }
}

fn count(v: f32) -> String {
    if v >= 999_500.0 {
        format!("{:.1}m", v / 1e6)
    } else if v >= 9_999.5 {
        format!("{:.0}k", v / 1e3)
    } else {
        crate::ui::thousands(v)
    }
}

/// A line of the goods list (goods_list.rs): a good, a goods group or a section, by its place in
/// the list's book.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Line {
    Good(usize),
    Group(usize),
    Section(usize),
}

/// Which of a goods line's figures.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Of {
    /// its price: a good's in £, a group's or a section's index on its first year's 100
    Price,
    /// the value of what was made in the year (the books')
    Output,
    /// the share of demand's value that sellers did not fill
    Unmet,
}

/// Which of a town's figures.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TownOf {
    /// everyone who buys and sells at its market
    People,
    /// those who live on its built ground
    Dwellers,
    /// its mean wage
    Wage,
    /// its real income
    Living,
}

/// What a spark draws a line of.
#[derive(Clone, Debug, PartialEq)]
pub enum Src {
    /// a series of the run by its name (`replay::yearly`), written as `Fig` says
    Series(String, Fig),
    /// a line of the goods list's figures
    Goods(Line, Of),
    /// how much of a good was made a month (the list's good: a made-up one's from its stand-in)
    Made(usize),
    /// a town's figure
    Town(usize, TownOf),
}

/// A tooltip's history: one line, and a second on a scale of its own in the accent's colour.
/// `month`: the marked month where the panel it came from goes month by month, so that the
/// history is the last five years' months (the series of the run have them; the books' figures
/// are a year's, and stay yearly).
#[derive(Clone, Debug, PartialEq)]
pub struct Spark {
    pub line: Src,
    pub second: Option<Src>,
    pub month: Option<usize>,
}

impl Spark {
    pub fn one(line: Src) -> Spark {
        Spark { line, second: None, month: None }
    }

    pub fn two(line: Src, second: Src) -> Spark {
        Spark { line, second: Some(second), month: None }
    }

    pub fn by_month(mut self, month: Option<usize>) -> Spark {
        self.month = month;
        self
    }

    /// What it draws, in words, for a script's print and the tests.
    pub fn said(&self) -> String {
        let one = |s: &Src| match s {
            Src::Series(n, _) => n.clone(),
            Src::Goods(l, o) => format!("{o:?} of {l:?}").to_lowercase(),
            Src::Made(g) => format!("made of good({g})"),
            Src::Town(t, o) => format!("{o:?} of town {t}").to_lowercase(),
        };
        let mut s = one(&self.line);
        if let Some(b) = &self.second {
            s.push_str(&format!(" and {}", one(b)));
        }
        if self.month.is_some() {
            s.push_str(" by month");
        }
        s
    }
}

/// A spark read from the run: its figures, along what span, and how they are written.
#[derive(Debug, Clone)]
pub struct Read {
    pub line: Vec<f32>,
    pub second: Option<Vec<f32>>,
    pub fig: Fig,
    pub fig2: Fig,
    pub first_year: i32,
    /// the figure on the clock, counted from the first
    pub mark: usize,
    pub months: bool,
}

/// Each year's figure of a goods chain (a group's or a section's index), on 100 in the year
/// its making begins; NaN before it.
fn chain_index(chain: &Chain, price: &[Vec<f64>], years: usize) -> Vec<f32> {
    (0..years).map(|k| (100.0 * chain.at(k, |g| price[g].get(k).copied().unwrap_or(f64::NAN))) as f32).collect()
}

/// A good's yearly price in the list's book, with the years before any of it was made left out:
/// they are quotes nothing was sold at.
fn good_price(r: &Replay, g: usize) -> Vec<f32> {
    let book = &r.goods;
    let prices = crate::goods_list::prices(book, r);
    let mut p: Vec<f32> = prices.price.get(g).map_or(Vec::new(), |v| v.iter().map(|&x| x as f32).collect());
    p.truncate(r.filled.min(r.ny));
    let made: Vec<f32> = prices.out.get(g).map_or(Vec::new(), |v| v.iter().map(|&x| x as f32).collect());
    crate::ui::unsold_until_made(&mut p, &made);
    p
}

/// One source's figures, yearly or over the span of months, and how they are written.
fn read_one(src: &Src, r: &Replay, span: Option<&crate::ui::MonthSpan>) -> Option<(Vec<f32>, Fig, bool)> {
    let book = &r.goods;
    let years = r.filled.min(r.ny);
    let name_of = |g: usize| book.real.get(g).copied().flatten().map(|i| r.header.goods[i].name.clone());
    Some(match src {
        Src::Series(name, fig) => match span {
            Some(sp) => (sp.values(r, name), *fig, true),
            None => (replay::yearly(r, name), *fig, false),
        },
        Src::Made(g) => match (span, name_of(*g)) {
            (Some(sp), Some(n)) => (sp.values(r, &format!("out_{n}")), Fig::Qty, true),
            _ => {
                let prices = crate::goods_list::prices(book, r);
                (prices.out.get(*g)?.iter().take(years).map(|&x| x as f32).collect(), Fig::Qty, false)
            }
        },
        Src::Goods(Line::Good(g), Of::Price) => match span {
            Some(sp) => ((sp.first..sp.first + sp.n).map(|t| crate::goods_list::price_month(book, r, *g, t).unwrap_or(f32::NAN)).collect(), Fig::Coin, true),
            None => (good_price(r, *g), Fig::Coin, false),
        },
        Src::Goods(line, Of::Price) => {
            let prices = crate::goods_list::prices(book, r);
            let chain = match line {
                Line::Group(gr) => prices.ix.groups.get(*gr)?,
                Line::Section(s) => prices.ix.sections.get(*s)?,
                Line::Good(_) => unreachable!(),
            };
            (chain_index(chain, &prices.price, years), Fig::Index, false)
        }
        Src::Goods(line, of) => {
            let figures = |y: &isostate_core::goods_groups::Year| match line {
                Line::Good(g) => y.goods.get(*g).copied(),
                Line::Group(gr) => y.groups.get(*gr).copied(),
                Line::Section(s) => y.sections.get(*s).copied(),
            };
            let v = (0..years)
                .map(|k| {
                    let f = book.years.get(k).and_then(|y| y.as_ref()).and_then(figures);
                    match (f, of) {
                        (Some(f), Of::Output) => f.output as f32,
                        (Some(f), Of::Unmet) if f.demand > 0.0 => f.unmet_share() as f32,
                        _ => f32::NAN,
                    }
                })
                .collect();
            (v, if *of == Of::Output { Fig::Money } else { Fig::Share }, false)
        }
        Src::Town(t, of) => {
            let (table, fig) = match of {
                TownOf::People => (&r.town_pop, Fig::Count),
                TownOf::Dwellers => (&r.town_urban, Fig::Count),
                TownOf::Wage => (&r.town_wage, Fig::Coin),
                TownOf::Living => (&r.town_living, Fig::Times),
            };
            if *t >= r.n_towns || table.is_empty() {
                return None;
            }
            // (a town before it was founded has nobody: no line there)
            let v = (0..years).map(|k| table.get(k * r.n_towns + t).copied().filter(|v| v.is_finite() && *v > 0.0).unwrap_or(f32::NAN)).collect();
            (v, fig, false)
        }
    })
}

/// The spark's figures, read from the run as it stands with the clock at year `k`. None when
/// there is nothing to draw: no figure at all, as for a good never made.
pub fn read(s: &Spark, r: &Replay, k: usize) -> Option<Read> {
    let span = s.month.map(|m| crate::ui::MonthSpan::of(r, m));
    let (line, fig, months) = read_one(&s.line, r, span.as_ref())?;
    let second = s.second.as_ref().and_then(|b| read_one(b, r, span.as_ref()));
    // a source that could not go by the month (the books' figures) puts the spark back on years
    let months = months && second.as_ref().is_none_or(|b| b.2);
    let (line, second) = if months || span.is_none() {
        (line, second)
    } else {
        // read again, by the year, so that both lines lie on one span
        let (l, _, _) = read_one(&s.line, r, None)?;
        (l, s.second.as_ref().and_then(|b| read_one(b, r, None)))
    };
    let first_year = match &span {
        Some(sp) if months => sp.first_year,
        _ => r.y0,
    };
    if !line.iter().any(|v| v.is_finite()) && second.as_ref().is_none_or(|b| !b.0.iter().any(|v| v.is_finite())) {
        return None;
    }
    let mark = match &span {
        Some(sp) if months => sp.mark,
        _ => (k as i32 + r.y0 - first_year).max(0) as usize,
    };
    let (second, fig2) = match second {
        Some((v, f, _)) => (Some(v), f),
        None => (None, fig),
    };
    Some(Read { line, second, fig, fig2, first_year, mark, months })
}

/// The width a spark is drawn to in a tooltip of width `card`: the card less its padding and border.
pub fn width_in(card: f32) -> f32 {
    card - 2.0 * 14.0 - 2.0 * crate::tips::BORDER_W
}

/// The height of a spark's plot.
pub const HEIGHT: f32 = 48.0;

/// The accent of a spark's second line: the goods list's, the colour of a good's making.
pub const SECOND: [u8; 3] = [121, 71, 29];

/// Paint a spark into a tooltip: its plot, the ends of its scales and its years.
pub fn spawn(p: &mut ChildSpawnerCommands, f: &Handle<Font>, images: &mut Assets<Image>, rd: &Read, width: f32) {
    let years = rd.line.len().max(rd.second.as_ref().map_or(0, Vec::len));
    let c = crate::chart::Chart { width, height: HEIGHT, line: &rd.line, second: rd.second.as_deref(), accent: SECOND, mark: rd.mark, years, first_year: rd.first_year, months: rd.months };
    let (a, b) = (rd.fig, rd.fig2);
    crate::chart::spawn(p, f, images, &c, &move |v| a.write(v), &move |v| b.write(v));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn figures_are_written_short() {
        assert_eq!(Fig::Count.write(412_000.0), "412k");
        assert_eq!(Fig::Count.write(1_204.0), "1,204");
        assert_eq!(Fig::Share.write(0.021), "2.1%");
        assert_eq!(Fig::Share.write(0.25), "25%");
        assert_eq!(Fig::Qty.write(0.42), "0.42");
        assert_eq!(Fig::Index.write(104.4), "104");
    }

    #[test]
    fn a_towns_history_is_read_from_its_column_and_a_series_by_its_name() {
        let mut r = replay::made_up(1, 2, 2, vec![0; 4], vec![0; 4], vec![0; 4], vec![-1; 4], &[0, 1], None);
        r.ny = 3;
        r.filled = 3;
        r.n_towns = 2;
        // [year, town]: the second town is founded in the second year
        r.town_pop = vec![100.0, 0.0, 120.0, 40.0, 150.0, 60.0];
        let s = Spark::one(Src::Town(1, TownOf::People));
        let rd = read(&s, &r, 2).unwrap();
        assert!(rd.line[0].is_nan());
        assert_eq!(&rd.line[1..], &[40.0, 60.0]);
        assert_eq!((rd.mark, rd.first_year, rd.fig), (2, r.y0, Fig::Count));
        // a series the run does not keep draws nothing
        assert!(read(&Spark::one(Src::Series("nothing".into(), Fig::Count)), &r, 0).is_none());
        assert_eq!(s.said(), "people of town 1");
    }
}
