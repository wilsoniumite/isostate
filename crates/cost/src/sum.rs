//! A cost and the seven things it comes apart into; and what somebody's waiting costs.

use base::*;
use board::CostParts;
use std::ops::AddAssign;

/// What cannot be had costs this. It never leaves the crate: whoever asks from outside
/// gets None.
pub(crate) const NEVER: f64 = f64::INFINITY;

/// [`CostParts`] with more figures behind the point, for adding up.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Sum {
    pub goods: f64,
    pub fuel: f64,
    pub wages: f64,
    pub ground: f64,
    pub wear: f64,
    pub waiting: f64,
    pub carriage: f64,
}

impl Sum {
    pub fn total(&self) -> f64 {
        self.goods + self.fuel + self.wages + self.ground + self.wear + self.waiting + self.carriage
    }

    /// Everything but the waiting: what has to be paid out.
    pub fn paid(&self) -> f64 {
        self.total() - self.waiting
    }

    pub fn times(&self, n: f64) -> Sum {
        Sum {
            goods: self.goods * n,
            fuel: self.fuel * n,
            wages: self.wages * n,
            ground: self.ground * n,
            wear: self.wear * n,
            waiting: self.waiting * n,
            carriage: self.carriage * n,
        }
    }

    pub fn parts(&self) -> CostParts {
        CostParts {
            goods: self.goods as f32,
            fuel: self.fuel as f32,
            wages: self.wages as f32,
            ground: self.ground as f32,
            wear: self.wear as f32,
            waiting: self.waiting as f32,
            carriage: self.carriage as f32,
        }
    }
}

impl AddAssign for Sum {
    fn add_assign(&mut self, o: Sum) {
        self.goods += o.goods;
        self.fuel += o.fuel;
        self.wages += o.wages;
        self.ground += o.ground;
        self.wear += o.wear;
        self.waiting += o.waiting;
        self.carriage += o.carriage;
    }
}

/// What a measure of a good costs to have in a place, and how much of that is the way
/// from another town.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Had {
    pub each: f64,
    pub way: f64,
}

impl Had {
    pub const NEVER: Had = Had { each: NEVER, way: 0.0 };
    pub fn here(each: f64) -> Had { Had { each, way: 0.0 } }
    pub fn can(&self) -> bool { self.each.is_finite() }
}

/// What somebody asks for a year's waiting.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Patience {
    pub rate: f64,
    ln: f64,
}

impl Patience {
    pub fn new(rate: f64) -> Patience {
        let rate = if rate.is_finite() { rate.max(0.0) } else { 0.0 };
        Patience { rate, ln: maths::ln(1.0 + rate) }
    }

    /// What a thing has to bring back in each of its years for every pound it cost: its
    /// wear, and what the money in it would have earned.
    pub fn a_year(&self, years: f64) -> f64 {
        let years = years.max(0.05);
        if self.rate < 1e-9 { 1.0 / years } else { self.rate / (1.0 - maths::exp(-self.ln * years)) }
    }

    /// The part of [`Patience::a_year`] that is waiting and not wear.
    pub fn waits(&self, years: f64) -> f64 {
        (self.a_year(years) - 1.0 / years.max(0.05)).max(0.0)
    }
}

/// How much of each kind of part a build of some size has, beside one of size 1. The same
/// as `Grows::at`, worked out once for all parts.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Size {
    pub one: f64,
    pub skin: f64,
    pub edge: f64,
}

impl Size {
    pub fn new(size: f64) -> Size {
        let size = if size.is_finite() && size > 0.0 { size } else { 1.0 };
        let edge = if size == 1.0 { 1.0 } else { maths::cbrt(size) };
        Size { one: size, skin: edge * edge, edge }
    }

    pub fn at(&self, grows: facts::Grows) -> f64 {
        match grows {
            facts::Grows::Volume => self.one,
            facts::Grows::Skin => self.skin,
            facts::Grows::Edge => self.edge,
            facts::Grows::Once => 1.0,
        }
    }
}

/// Puts a list in the order of its ids, with one line for each.
pub(crate) fn gather<I: Id>(list: &mut Vec<(I, f64)>) {
    list.sort_by_key(|l| l.0);
    list.dedup_by(|later, first| {
        let same = later.0 == first.0;
        if same {
            first.1 += later.1;
        }
        same
    });
    list.retain(|l| l.1 > 0.0);
}
