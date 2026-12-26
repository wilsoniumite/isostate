//! What things are made of, coarsely enough to be counted (`facts/nature/stuffs.toml`).
//!
//! **Matter stays.** It is neither made nor lost: whatever goes into a thing and does not come out with it
//! has to be somewhere. So everything that weighs has a make-up here, as so many tonnes of so many stuffs in
//! one measure of it, and every stuff holds so much of fourteen elements. A stuff can become another one, iron
//! rust and wood smoke; an element stays what it is.
//!
//! What this part does is chemistry for whoever counts: given what is left over when something was made, eaten,
//! burnt or worn out, it says what of it lies there, what goes up into the air and what goes into the soil.

pub use crate::raw::StuffKind;
use base::*;
use serde::{Deserialize, Serialize};

/// The elements that are watched, by the chemist's sign.
pub const WATCHED: [&str; 14] = ["Fe", "Cu", "Pb", "Zn", "Sn", "Ag", "Au", "Al", "C", "Ca", "Si", "S", "P", "N"];
/// And beside them all the rest: oxygen, hydrogen, and what nobody watches.
pub const ELEMENTS: usize = WATCHED.len() + 1;
pub const REST: usize = WATCHED.len();
/// Places in the list for carbon, sulphur and nitrogen, which the air takes and gives.
const C: usize = 8;
const S: usize = 11;
const N: usize = 13;
/// No more stuffs than so many. Whoever counts keeps them in rows of this length.
pub const MOST_STUFFS: usize = 48;

/// Tonnes of each stuff.
pub type Row = [f64; MOST_STUFFS];
pub const NOTHING: Row = [0.0; MOST_STUFFS];
/// Tonnes of each element, with the rest at the end.
pub type Bare = [f64; ELEMENTS];

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Stuff {
    pub key: Key,
    pub name: String,
    /// Shares by weight. They add up to 1.
    pub holds: Bare,
    pub kind: StuffKind,
    pub back: Option<GoodId>,
    pub smelts_mj: f64,
    pub whole: f64,
    pub holds_fast: f64,
    pub lies_years: f64,
    pub into: Option<StuffId>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Stuffs {
    pub all: Table<StuffId, Stuff>,
    /// Tonnes of each stuff in one measure of a good. Empty for what weighs nothing.
    pub of: Table<GoodId, Vec<(StuffId, f64)>>,
    /// Is a good always made of the same (`Some`), and may what lives be a part of it? A bar of iron is iron, however it
    /// was made. A pipe is what the plumber took, lead or elm: what a good holds of that kind is what went into those
    /// that lie there now, and only whoever has none to look at goes by `of`.
    pub same: Table<GoodId, bool>,
    pub lives: Table<GoodId, bool>,
    /// Those that loose elements are laid down as, in their turn.
    pub binds: Vec<StuffId>,
    /// For each element the one that holds nothing else that is watched. For carbon, sulphur, nitrogen and
    /// the rest that is what floats in the air.
    pub alone: Vec<StuffId>,
}

/// What happens to what is left over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum How {
    /// Through somebody's body: to the fields and out with the breath.
    Eaten,
    /// Through a fire: up the chimney, and ash.
    Burnt,
    /// Worn out, broken or lost: it lies there as it is.
    Worn,
    /// Left over when something was made: chips and shavings, or slag and smoke where one stuff became another.
    Made,
    /// Grown: all that is in it came out of the air and the soil. For what comes and not for what is left.
    Grown,
}

/// Where what is left over goes, in tonnes of each stuff.
#[derive(Clone, Debug)]
pub struct Falls {
    /// Onto the heap.
    pub here: Row,
    pub air: Row,
    pub soil: Row,
    /// Below nought: what came out of a thing and had never gone in, by the numbers of its recipe. A fault in
    /// the facts, and it has a place of its own so that nobody overlooks it.
    pub nowhere: Row,
}

/// What an ore is that no planet ever laid down.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Old {
    /// Pieces of its good that are still whole.
    Whole,
    /// Its good is picked out of a mixture, or smelted out of it: so many tonnes of these for a tonne of the good.
    Out(Vec<(StuffId, f64)>),
}

impl Stuffs {
    /// Adds so many measures of a good to a row.
    pub fn add(&self, row: &mut Row, good: GoodId, measures: f64) {
        for (s, t) in self.of.get(good).map_or(&[][..], |l| l) { row[s.index()] += t * measures; }
    }

    pub fn row_of(&self, goods: impl IntoIterator<Item = (GoodId, f64)>) -> Row {
        let mut row = NOTHING;
        for (g, n) in goods { self.add(&mut row, g, n); }
        row
    }

    /// What becomes a part of a good out of what goes into a run. What burns, is washed out or only feeds the work
    /// does not.
    pub fn stays(&self, good: GoodId, id: StuffId) -> bool {
        let s = &self.all[id];
        match s.kind {
            StuffKind::Fuel => s.name == "wood",
            StuffKind::Solid | StuffKind::Cloth => true,
            StuffKind::Living => self.lives.get(good).copied().unwrap_or(false),
            StuffKind::Air | StuffKind::Washes | StuffKind::Shut => false,
        }
    }

    /// What so many tonnes of a good are made of that came out of a run, and takes that off what went in. More
    /// of a thing may come out than went into it only where the facts say that it always is the same.
    pub fn becomes(&self, left: &mut Row, good: GoodId, measures: f64) -> Row {
        let mut row = NOTHING;
        self.add(&mut row, good, measures);
        if !self.same.get(good).copied().unwrap_or(true) {
            let tonnes: f64 = row.iter().sum();
            let mut into = NOTHING;
            for (n, x) in left.iter().enumerate().take(self.all.len()) { if *x > 0.0 && self.stays(good, StuffId::new(n)) { into[n] = *x; } }
            let all: f64 = into.iter().sum();
            if all > 0.0 && tonnes > 0.0 {
                let part = (tonnes / all).min(1.0);
                into.iter_mut().for_each(|x| *x *= part);
                // Water makes up its weight, and the air.
                into[self.alone[REST].index()] += tonnes - all * part;
                row = into;
            }
        }
        for (l, r) in left.iter_mut().zip(&row) { *l -= r; }
        row
    }

    /// Is more of some element gone from it than there was? What the air gives does not count.
    pub fn lacks(&self, left: &Row) -> bool {
        let bare = self.bare(left);
        let all: f64 = left.iter().map(|x| x.abs()).sum();
        bare.iter().enumerate().any(|(e, x)| ![C, S, N, REST].contains(&e) && *x < -1e-6 * all.max(1e-9))
    }

    /// Is a good stone, brick, glass or earth of some kind, and no metal and no ore of one?
    pub fn is_earth(&self, good: GoodId) -> bool {
        const EARTHS: [usize; 3] = [7, 9, 10];
        let list = self.of.get(good).map_or(&[][..], |l| l);
        list.iter().max_by(|a, b| a.1.total_cmp(&b.1)).is_some_and(|(s, _)| {
            let h = &self.all[*s].holds;
            EARTHS.iter().map(|e| h[*e]).sum::<f64>() > 0.05 && h.iter().enumerate().all(|(e, x)| EARTHS.contains(&e) || e >= C || *x <= 0.05)
        })
    }

    /// As [`Stuffs::becomes`] for a good that is always the same, where too little of that goes in: as much of it as there is, and the rest
    /// of what does go in.
    pub fn becomes_mixed(&self, left: &mut Row, good: GoodId, measures: f64) -> Row {
        let mut same = NOTHING;
        self.add(&mut same, good, measures);
        let (needs, has) = (self.bare(&same), self.bare(left));
        let part = needs.iter().zip(&has).enumerate().filter(|(e, (n, _))| ![C, S, N, REST].contains(e) && **n > 0.0).map(|(_, (n, h))| (h.max(0.0) / n).min(1.0)).fold(1.0, f64::min);
        let tonnes: f64 = same.iter().sum();
        for (l, s) in left.iter_mut().zip(&same) { *l -= s * part; }
        // Some of it went in as another stuff than it comes out: what is left is reckoned anew from its elements.
        let mut falls = Falls { here: NOTHING, air: NOTHING, soil: NOTHING, nowhere: NOTHING };
        self.laid_down(self.bare(left), &mut falls);
        for (n, l) in left.iter_mut().enumerate() { *l = falls.here[n] + falls.air[n] + falls.nowhere[n]; }
        let mut rest = NOTHING;
        for (n, x) in left.iter().enumerate().take(self.all.len()) { if *x > 0.0 && self.all[StuffId::new(n)].kind == StuffKind::Solid { rest[n] = *x; } }
        let there: f64 = rest.iter().sum();
        let much = (tonnes * (1.0 - part)).min(there);
        if there > 0.0 { rest.iter_mut().for_each(|x| *x *= much / there); }
        rest[self.alone[REST].index()] += tonnes * (1.0 - part) - if there > 0.0 { much } else { 0.0 };
        for (l, r) in left.iter_mut().zip(&rest) { *l -= r; }
        for (r, s) in rest.iter_mut().zip(&same) { *r += s * part; }
        rest
    }

    /// The elements in a row of stuffs.
    pub fn bare(&self, row: &Row) -> Bare {
        let mut out = [0.0; ELEMENTS];
        for (s, t) in self.all.rows().iter().zip(row).filter(|x| *x.1 != 0.0) {
            for (o, h) in out.iter_mut().zip(&s.holds) { *o += t * h; }
        }
        out
    }

    /// Lays loose elements down as stuffs: ash and slag as far as they will go, then each by itself. What floats
    /// may be below nought, for the air also gives.
    pub fn laid_down(&self, mut loose: Bare, falls: &mut Falls) {
        for id in &self.binds {
            let s = &self.all[*id];
            let much = s.holds.iter().zip(&loose).enumerate().filter(|(e, (h, _))| **h > 0.0 && ![C, N, REST].contains(e)).map(|(_, (h, l))| l / h).fold(f64::INFINITY, f64::min);
            if !much.is_finite() || much <= 0.0 { continue; }
            falls.here[id.index()] += much;
            for (l, h) in loose.iter_mut().zip(&s.holds) { *l -= much * h; }
        }
        for (e, l) in loose.iter().enumerate() {
            if *l == 0.0 || e == REST { continue; }
            let id = self.alone[e];
            let into = if [C, S, N].contains(&e) { &mut falls.air } else if *l < 0.0 { &mut falls.nowhere } else { &mut falls.here };
            let much = l / self.all[id].holds[e];
            into[id.index()] += much;
            // What else is in it came out of the rest.
            loose_rest(&mut falls.air, self.alone[REST], -much * self.all[id].holds[REST]);
        }
        falls.air[self.alone[REST].index()] += loose[REST];
    }

    /// Says where what is left over goes. All of it goes somewhere: the four rows hold the same elements as `row`.
    pub fn falls(&self, row: &Row, how: How) -> Falls {
        let mut out = Falls { here: NOTHING, air: NOTHING, soil: NOTHING, nowhere: NOTHING };
        // Through fire or water, and nothing is left of what it was.
        let mut loose = [0.0; ELEMENTS];
        let mut eaten = [0.0; ELEMENTS];
        let melted = how == How::Made && self.all.iter().any(|(id, s)| row[id.index()] < -1e-15 && s.kind != StuffKind::Air);
        for (id, s) in self.all.iter() {
            let t = row[id.index()];
            if t == 0.0 { continue; }
            let to = match (how, s.kind) {
                (_, StuffKind::Air) => {
                    out.air[id.index()] += t;
                    continue;
                }
                (_, StuffKind::Shut) if self.is_spent(id) => {
                    out.here[id.index()] += t;
                    continue;
                }
                // Used up into the air and the ground, by weight alone.
                (_, StuffKind::Shut) => {
                    out.air[self.alone[REST].index()] += t;
                    continue;
                }
                (How::Eaten | How::Grown, _) => &mut eaten,
                (How::Burnt, _) => &mut loose,
                (How::Made, _) if melted => &mut loose,
                (How::Made, StuffKind::Fuel) => &mut loose,
                (How::Made, StuffKind::Living) => &mut eaten,
                (How::Worn, _) if t < 0.0 => &mut loose,
                _ => {
                    out.here[id.index()] += t;
                    continue;
                }
            };
            for (o, h) in to.iter_mut().zip(&s.holds) { *o += t * h; }
        }
        if loose.iter().any(|x| *x != 0.0) { self.laid_down(loose, &mut out); }
        if eaten.iter().any(|x| *x != 0.0) {
            for (e, l) in eaten.iter().enumerate().filter(|(e, l)| *e != REST && **l != 0.0) {
                let id = self.alone[e];
                let much = l / self.all[id].holds[e];
                // Breath takes the carbon; what a field wants stays with the fields.
                if e == C || e == S { out.air[id.index()] += much } else { out.soil[id.index()] += much }
                loose_rest(&mut out.air, self.alone[REST], -much * self.all[id].holds[REST]);
            }
            out.air[self.alone[REST].index()] += eaten[REST];
        }
        out
    }

    /// Lies there for good, and is nobody's lode.
    pub fn is_spent(&self, id: StuffId) -> bool { self.all[id].name == "spent_fuel" }

    /// Of a hundred pieces of a good in walls that are taken down with care, the share that is as good as new
    /// if they were not worn. A door is wood and glass and iron, and comes out as well as these do on the mean.
    pub fn whole(&self, good: GoodId) -> f64 {
        let list = self.of.get(good).map_or(&[][..], |l| l);
        let all: f64 = list.iter().map(|x| x.1).sum();
        if all <= 0.0 { return 0.0; }
        list.iter().map(|(s, t)| self.all[*s].whole * t).sum::<f64>() / all
    }

    /// Years until half of a good that lies in a ruin is no longer whole: as its quickest stuff goes that makes
    /// up a tenth of it.
    pub fn lies_years(&self, good: GoodId) -> f64 {
        let list = self.of.get(good).map_or(&[][..], |l| l);
        let all: f64 = list.iter().map(|x| x.1).sum();
        list.iter().filter(|x| x.1 > 0.1 * all).map(|(s, _)| self.all[*s].lies_years).filter(|y| *y > 0.0).fold(f64::INFINITY, f64::min)
    }
}

fn loose_rest(air: &mut Row, rest: StuffId, much: f64) { air[rest.index()] += much; }
