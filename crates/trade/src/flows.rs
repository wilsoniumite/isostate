//! What goes from town to town, by good, for the board; and what passes on every way.

use base::*;
use board::{Flow, Look};
use serde::{Deserialize, Serialize};
use ways::WayAct;

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
struct Row {
    good: GoodId,
    from: TownId,
    to: TownId,
    /// In the last thirty days, gliding.
    a_month: f64,
    coin: f64,
}
impl Row {
    fn key(&self) -> (GoodId, TownId, TownId) { (self.good, self.from, self.to) }
}

/// Sorted by good, from and to.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Flows {
    rows: Vec<Row>,
    /// Sent today, in the order in which it was heard of.
    new: Vec<Row>,
}

impl Flows {
    pub fn add(&mut self, good: GoodId, from: TownId, to: TownId, amount: Amount, coin: Coin) {
        self.new.push(Row { good, from, to, a_month: amount.to_f64(), coin: coin.to_f64() });
    }

    /// Each evening: a day out of thirty is forgotten and today's is put in.
    pub fn turn(&mut self) {
        let stays = 1.0 - 1.0 / rate::MONTH;
        for r in &mut self.rows {
            r.a_month *= stays;
            r.coin *= stays;
        }
        // What has shrunk to a few grams is no trade any more.
        self.rows.retain(|r| r.a_month >= 1e-5);
        if self.new.is_empty() {
            return;
        }
        let mut new = std::mem::take(&mut self.new);
        // A stable sort, so equal rows add up in the order they came.
        new.sort_by_key(Row::key);
        let mut both: Vec<Row> = Vec::with_capacity(self.rows.len() + new.len());
        let mut old = std::mem::take(&mut self.rows).into_iter().peekable();
        for n in new {
            while let Some(o) = old.next_if(|o| o.key() <= n.key()) {
                both.push(o);
            }
            match both.last_mut() {
                Some(last) if last.key() == n.key() => {
                    last.a_month += n.a_month;
                    last.coin += n.coin;
                }
                _ => both.push(n),
            }
        }
        both.extend(old);
        self.rows = both;
    }

    pub fn page(&self) -> Vec<Flow> {
        self.rows
            .iter()
            .map(|r| Flow { good: r.good, from: r.from, to: r.to, a_month: ByMonth::of(r.a_month).kept(), coin: ByMonth::of(r.coin).kept() })
            .collect()
    }

    /// Everything that left or reached somewhere this month, of one good: measures, pounds.
    pub fn of(&self, good: GoodId) -> (f64, f64) {
        let from = self.rows.partition_point(|r| r.good < good);
        self.rows[from..].iter().take_while(|r| r.good == good).fold((0.0, 0.0), |s, r| (s.0 + r.a_month, s.1 + r.coin))
    }
}

/// What passed today, link by link: tonnes and people, each way. `near` says of all of it that it
/// went no further than its own market.
#[derive(Clone, Debug, Default)]
pub(crate) struct Passing {
    pub near: bool,
    by_link: Vec<[f32; 4]>,
    touched: Vec<LinkId>,
}

impl Passing {
    pub fn pass(&mut self, link: LinkId, forth: bool, tonnes: f64, people: f64) {
        // Where nobody goes nothing is noted. Else whoever comes after them would be told of once for every time that nobody went there before him.
        if tonnes <= 0.0 && people <= 0.0 { return; }
        if link.index() >= self.by_link.len() {
            self.by_link.resize(link.index() + 1, [0.0; 4]);
        }
        let p = &mut self.by_link[link.index()];
        if p.iter().all(|x| *x == 0.0) {
            self.touched.push(link);
        }
        let back = if forth { 0 } else { 1 };
        p[back] += tonnes as f32;
        p[2 + back] += people as f32;
    }

    /// One act for each way that was used, and each direction.
    pub fn tell(mut self, look: &Look, mut act: impl FnMut(WayAct)) {
        self.touched.sort();
        for link in self.touched {
            if look.ways.links.get(link).is_none_or(|l| l.closed.is_some()) {
                continue;
            }
            let p = self.by_link[link.index()];
            for (back, forth) in [(0, true), (1, false)] {
                let (tonnes, people) = (p[back], p[2 + back]);
                if tonnes > 0.0 || people > 0.0 {
                    act(WayAct::Pass { link, forth, tonnes, people, near: self.near });
                }
            }
        }
    }
}
