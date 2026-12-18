//! A district's people by age, with what each age carries: one value, and
//! every way people come, go, age and die as a method on it
//! (`docs/rules/people.md`, "How it works").
//!
//! A `Cohorts` holds a width of group (5 for the watched rows of today, which
//! keep five-year groups; 1 for single years of age), the people in each group
//! from nought to 79, with one open group of 80 and over, and for each group
//! what its people carry (`Carried`): two columns, their mean years of school
//! and the living they grew up in (`raised`, docs/rules/births.md). A third
//! column later is one more field of `Carried` and one more line in each of its
//! three sums; no flow and no reader changes.
//!
//! Nothing outside this file touches the counts or the carried column: the
//! fields are private here, so the compiler refuses it.
//!
//! ```compile_fail
//! let c = isostate_core::ages::Cohorts::empty(5);
//! let n = c.people[0]; // private: read the ages through `row()` or `people()`
//! ```
//!
//! A reader sees the ages in fifths, whatever the width, through `row()`.
//!
//! Where the flows of the watched rows did the same thing with slightly
//! different arithmetic (an arrival re-weighs every group or only those that
//! gain; a removal floors at nothing or not; a share is scaled before or after
//! it is divided), each is kept as it was, so that the rows run through this
//! type at width 5 bit for bit as they ran before it.

use std::ops::Range;

use super::GROUPS;

/// The first age of the open last group: 80 and over.
const OPEN: usize = 80;

/// The age a cohort takes its schooling at. Below it the carried column is
/// nought: children carry nothing yet.
pub const SCHOOLED_AT: usize = 15;

/// What the people of one group carry, as a mean over them.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Carried {
    /// Mean years of school.
    pub school: f64,
    /// The living the cohort grew up in: its town's running mean of baskets a
    /// head (`ybar`, a tenth of the way to each year's, so mostly its childhood
    /// years) in the year it turned fifteen, which its births are read against
    /// for life (docs/rules/births.md).
    pub raised: f64,
}

impl Carried {
    /// Each column times `w` people: what they hold between them.
    fn times(self, w: f64) -> Carried {
        Carried { school: self.school * w, raised: self.raised * w }
    }

    fn plus(self, o: Carried) -> Carried {
        Carried { school: self.school + o.school, raised: self.raised + o.raised }
    }

    /// What `n` people hold between them, as a mean again.
    fn over(self, n: f64) -> Carried {
        Carried { school: self.school / n, raised: self.raised / n }
    }
}

/// A district's people by group of age, and what each group carries.
#[derive(Clone, Debug, PartialEq)]
pub struct Cohorts {
    /// Years of age in a group: 5 or 1.
    width: usize,
    /// People in each group; the last is open (80 and over).
    people: Vec<f64>,
    /// What each group's people carry.
    carried: Vec<Carried>,
}

/// `m` people drawn from counts `r`, weight `w(g)` on group `g`; never more of
/// a group than it has. What the weighted groups cannot give comes from the
/// rest in proportion.
fn draw_by(r: &[f64], m: f64, w: &dyn Fn(usize) -> f64) -> Vec<f64> {
    let all: f64 = r.iter().sum();
    if m <= 0.0 || all <= 0.0 {
        return vec![0.0; r.len()];
    }
    if m >= all {
        return r.to_vec();
    }
    let tot: f64 = (0..r.len()).map(|a| w(a) * r[a].max(0.0)).sum();
    let mut took = vec![0.0; r.len()];
    let mut got = 0.0;
    for a in 0..r.len() {
        took[a] = (m * w(a) * r[a].max(0.0) / tot).min(r[a].max(0.0));
        got += took[a];
    }
    let rest = m - got;
    if rest > 0.0 && all - got > 0.0 {
        for a in 0..r.len() {
            took[a] += rest * (r[a].max(0.0) - took[a]) / (all - got);
        }
    }
    took
}

impl Cohorts {
    /// Nobody, at `width` years a group (1 or 5).
    pub fn empty(width: usize) -> Cohorts {
        assert!(width == 1 || width == 5, "a group of ages is one year or five, not {width}");
        let n = OPEN / width + 1;
        Cohorts { width, people: vec![0.0; n], carried: vec![Carried::default(); n] }
    }

    /// People given in fifths, each fifth spread evenly over its years at
    /// `width`, each carrying its fifth's column.
    pub fn from_fifths(width: usize, people: &[f64; GROUPS], carried: &[Carried; GROUPS]) -> Cohorts {
        let mut c = Cohorts::empty(width);
        for g in 0..c.groups() {
            let f = c.fifth(g);
            c.people[g] = people[f] / c.in_fifth(f) as f64;
            c.carried[g] = carried[f];
        }
        c
    }

    /// People given group by group at `width` (81 single years, or the
    /// seventeen fifths), each group carrying its column.
    pub fn from_groups(width: usize, people: Vec<f64>, carried: Vec<Carried>) -> Cohorts {
        let c = Cohorts::empty(width);
        assert!(people.len() == c.groups() && carried.len() == c.groups(), "{} groups at width {width}, not {}", c.groups(), people.len());
        Cohorts { width, people, carried }
    }

    /// Years of age in a group.
    pub fn width(&self) -> usize {
        self.width
    }

    fn groups(&self) -> usize {
        self.people.len()
    }

    /// The first year of age of group `g`.
    fn age(&self, g: usize) -> usize {
        g * self.width
    }

    /// The fifth (five-year group of a row) group `g` falls in.
    fn fifth(&self, g: usize) -> usize {
        (self.age(g) / 5).min(GROUPS - 1)
    }

    /// How many groups fifth `f` holds.
    fn in_fifth(&self, f: usize) -> usize {
        if f + 1 == GROUPS { 1 } else { 5 / self.width }
    }

    /// The groups whose first age is in `ages`.
    fn groups_aged(&self, ages: Range<usize>) -> impl Iterator<Item = usize> + Clone + '_ {
        (0..self.groups()).filter(move |&g| ages.contains(&self.age(g)))
    }

    /// All the people.
    pub fn people(&self) -> f64 {
        self.people.iter().sum()
    }

    /// Any count by group (a flow of these people, as `deaths` gives) summed
    /// into fifths; at width 5 it is the count itself.
    pub fn in_fifths(&self, v: &[f64]) -> [f64; GROUPS] {
        let mut r = [0.0; GROUPS];
        for g in 0..self.groups() {
            let f = self.fifth(g);
            if self.age(g) == 5 * f {
                r[f] = v[g];
            } else {
                r[f] += v[g];
            }
        }
        r
    }

    /// The people in fifths: 0 to 4, 5 to 9, ..., 75 to 79, and 80 and over.
    /// The one way a reader sees the ages, whatever the width.
    pub fn row(&self) -> [f64; GROUPS] {
        self.in_fifths(&self.people)
    }

    /// The years of school the people of each fifth hold between them.
    pub fn schooled(&self) -> [f64; GROUPS] {
        let v: Vec<f64> = (0..self.groups()).map(|g| self.people[g] * self.carried[g].school).collect();
        self.in_fifths(&v)
    }

    /// The group that holds year of age `age` (below the open group): its
    /// people and its years, so that one year's people are the one over the
    /// other (the year's own at width 1).
    pub fn group_at(&self, age: usize) -> (f64, f64) {
        let g = (age / self.width).min(self.groups() - 1);
        (self.people[g], self.width as f64)
    }

    /// Each group as `(its first year of age, its years, its people, what
    /// they carry)`, youngest first: the read a rule over ages takes (births
    /// from the women of 15 to 44 and their schooling, say). The open group
    /// says one year.
    pub fn each(&self) -> impl Iterator<Item = (usize, usize, f64, Carried)> + '_ {
        (0..self.groups()).map(move |g| (self.age(g), if g + 1 == self.groups() { 1 } else { self.width }, self.people[g], self.carried[g]))
    }

    /// The mean years of school of those whose group begins in `ages`; not a
    /// number if there is nobody.
    pub fn school_of(&self, ages: Range<usize>) -> f64 {
        let gs = self.groups_aged(ages);
        let n: f64 = gs.clone().map(|g| self.people[g]).sum();
        let ns: f64 = gs.map(|g| self.people[g] * self.carried[g].school).sum();
        if n > 0.0 { ns / n } else { f64::NAN }
    }

    /// The same people, carrying the same, with counts `people`.
    fn with(&self, people: Vec<f64>) -> Cohorts {
        Cohorts { width: self.width, people, carried: self.carried.clone() }
    }

    /// Every group times `k`.
    pub fn times(&self, k: f64) -> Cohorts {
        self.with(self.people.iter().map(|v| v * k).collect())
    }

    /// The same shape held to `n` people (nobody if there is nobody to shape it).
    pub fn held_to(&self, n: f64) -> Cohorts {
        let all = self.people();
        self.with(if all > 0.0 { self.people.iter().map(|v| v * n / all).collect() } else { vec![0.0; self.groups()] })
    }

    /// `m` people drawn from these, `heavy` times as heavily from the groups
    /// whose first age `at` picks as from the rest; never more of a group than
    /// it has. They carry what their groups carry.
    pub fn draw(&self, m: f64, heavy: f64, at: impl Fn(usize) -> bool) -> Cohorts {
        let w = |g: usize| if at(self.age(g)) { heavy } else { 1.0 };
        self.with(draw_by(&self.people, m, &w))
    }

    /// `n` people of the groups beginning in `ages` (all from the one group
    /// if the ages are one group; in proportion to the groups if more), never
    /// more than they hold.
    pub fn draw_ages(&self, ages: Range<usize>, n: f64) -> Cohorts {
        let gs: Vec<usize> = self.groups_aged(ages).collect();
        let mut took = vec![0.0; self.groups()];
        if let [g] = *gs.as_slice() {
            took[g] = n.min(self.people[g]).max(0.0);
        } else {
            let all: f64 = gs.iter().map(|&g| self.people[g].max(0.0)).sum();
            let take = n.min(all).max(0.0);
            if all > 0.0 {
                for &g in &gs {
                    took[g] = take * self.people[g].max(0.0) / all;
                }
            }
        }
        self.with(took)
    }

    /// People who took ship: `m` drawn as `draw` draws, and taken out with no
    /// floor, as the year has always taken them (a group can be left a
    /// rounding below nothing, which the deaths' floor then clears).
    pub fn sail(&mut self, m: f64, heavy: f64, at: impl Fn(usize) -> bool) {
        let took = self.draw(m, heavy, at);
        for g in 0..self.groups() {
            self.people[g] -= took.people[g];
        }
    }

    /// People who went, taken out; no group falls below nothing.
    pub fn remove(&mut self, gone: &Cohorts) {
        debug_assert_eq!(self.width, gone.width);
        for g in 0..self.groups() {
            self.people[g] = (self.people[g] - gone.people[g]).max(0.0);
        }
    }

    /// People who came, put in, each group's column the weighted mean of what
    /// it had and what they bring. Every group is weighed again, one that
    /// gains nobody too.
    pub fn put(&mut self, came: &Cohorts) {
        debug_assert_eq!(self.width, came.width);
        for g in 0..self.groups() {
            let n = self.people[g] + came.people[g];
            if n > 0.0 {
                self.carried[g] = self.carried[g].times(self.people[g]).plus(came.carried[g].times(came.people[g])).over(n);
            }
            self.people[g] = n;
        }
    }

    /// `m` settlers from abroad, spread over the fifths by `shares` (evenly
    /// over a fifth's years); those of `SCHOOLED_AT` and over carry `adults`,
    /// the children nothing. A group that gains nobody is left as it is.
    pub fn settle(&mut self, m: f64, shares: &[f64; GROUPS], adults: Carried) {
        for g in 0..self.groups() {
            let f = self.fifth(g);
            let x = m * shares[f] / self.in_fifth(f) as f64;
            if x > 0.0 {
                let brings = if self.age(g) >= SCHOOLED_AT { adults } else { Carried::default() };
                self.carried[g] = self.carried[g].times(self.people[g]).plus(brings.times(x)).over(self.people[g] + x);
                self.people[g] += x;
            }
        }
    }

    /// The year's deaths in each group at the yearly hazards `h` of the fifths;
    /// never more than a group has, never less than nothing.
    pub fn deaths(&self, h: &[f64; GROUPS]) -> Vec<f64> {
        (0..self.groups()).map(|g| (h[self.fifth(g)] * self.people[g]).min(self.people[g]).max(0.0)).collect()
    }

    /// `m` more deaths among those that `dead` left, `heavy` times as heavily
    /// in the groups whose first age `at` picks.
    pub fn more_deaths(&self, dead: &[f64], m: f64, heavy: f64, at: impl Fn(usize) -> bool) -> Vec<f64> {
        let rest: Vec<f64> = (0..self.groups()).map(|g| self.people[g] - dead[g]).collect();
        let w = |g: usize| if at(self.age(g)) { heavy } else { 1.0 };
        draw_by(&rest, m, &w)
    }

    /// These people as counts added into a count by group (`deaths`'s kind).
    pub fn add_into(&self, v: &mut [f64]) {
        for g in 0..self.groups() {
            v[g] += self.people[g];
        }
    }

    /// A year on: the deaths `dead` gone, and of those who stay one year's
    /// worth of each group up to the next (a fifth of a five-year group, all
    /// of a single year), the last group open. Those turning `SCHOOLED_AT`
    /// carry `fifteen`; everyone else carries what they carried.
    pub fn aged(&self, dead: &[f64], fifteen: Carried) -> Cohorts {
        let n = self.groups();
        let (mut new, mut held) = (vec![0.0; n], vec![Carried::default(); n]);
        for g in 0..n {
            let stay = (self.people[g] - dead[g]).max(0.0);
            let up = if g + 1 < n { stay / self.width as f64 } else { 0.0 };
            new[g] += stay - up;
            held[g] = held[g].plus(self.carried[g].times(stay - up));
            if g + 1 < n {
                new[g + 1] += up;
                let brings = if self.age(g + 1) == SCHOOLED_AT { fifteen } else { self.carried[g] };
                held[g + 1] = held[g + 1].plus(brings.times(up));
            }
        }
        let carried = (0..n).map(|g| if new[g] > 0.0 { held[g].over(new[g]) } else { self.carried[g] }).collect();
        Cohorts { width: self.width, people: new, carried }
    }

    /// `b` born into the first group, which carries nothing yet.
    pub fn born(&mut self, b: f64) {
        self.people[0] += b;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use isostate_globe::m;

    const MOVING: Range<usize> = 15..35;

    fn flat(width: usize, each: f64) -> Cohorts {
        Cohorts::from_fifths(width, &[each; GROUPS], &[Carried::default(); GROUPS])
    }

    /// A row of fifths that is not flat, with schooling from fifteen.
    fn uneven() -> ([f64; GROUPS], [Carried; GROUPS]) {
        let p = std::array::from_fn(|f| 1000.0 * (1.0 + 0.3 * m::sin(f as f64 * 1.7)) * m::powi(0.96f64, f as i32));
        let c = std::array::from_fn(|f| Carried { school: if 5 * f >= SCHOOLED_AT { 2.0 + 0.1 * f as f64 } else { 0.0 }, raised: 0.0 });
        (p, c)
    }

    fn hazards() -> [f64; GROUPS] {
        std::array::from_fn(|f| [0.08, 0.01, 0.005, 0.006, 0.007, 0.008, 0.009, 0.01, 0.012, 0.016, 0.02, 0.03, 0.04, 0.06, 0.09, 0.14, 0.25][f])
    }

    fn close(a: &[f64; GROUPS], b: &[f64; GROUPS], tol: f64) -> bool {
        a.iter().zip(b).all(|(x, y)| (x - y).abs() <= tol * x.abs().max(y.abs()).max(1.0))
    }

    #[test]
    fn movers_are_drawn_heavily_from_fifteen_to_thirty_four_and_never_more_than_there_are() {
        let r = flat(5, 10.0);
        let d = r.draw(17.0, 3.0, |a| MOVING.contains(&a));
        assert!((d.people() - 17.0).abs() < 1e-12);
        assert!((d.people[4] / d.people[0] - 3.0).abs() < 1e-12);
        // more than the heavy groups can give at three times: they give all, the rest the remainder
        let d = r.draw(150.0, 3.0, |a| MOVING.contains(&a));
        assert!((d.people() - 150.0).abs() < 1e-9 && d.people.iter().zip(&r.people).all(|(a, b)| *a <= *b + 1e-12), "{d:?}");
        assert_eq!(r.draw(500.0, 3.0, |a| MOVING.contains(&a)), r);
    }

    #[test]
    fn the_fifths_of_single_years_are_their_sums_and_of_fifths_themselves() {
        let (p, c) = uneven();
        let five = Cohorts::from_fifths(5, &p, &c);
        let one = Cohorts::from_fifths(1, &p, &c);
        assert_eq!(five.groups(), GROUPS);
        assert_eq!(one.groups(), 81);
        assert_eq!(five.row(), p, "at width 5 the row is the counts, bit for bit");
        assert!(close(&one.row(), &p, 1e-14));
        assert!(close(&one.schooled(), &five.schooled(), 1e-14));
        assert!((one.school_of(15..65) - five.school_of(15..65)).abs() < 1e-12);
    }

    #[test]
    fn single_years_aged_five_years_read_as_fifths_match_fifths_where_the_arithmetic_allows() {
        // 1. One year on from a row spread evenly within its fifths, under any
        //    hazards: the same in fifths, since moving a fifth of a group up is
        //    exact when its years hold the same.
        let (p, c) = uneven();
        let h = hazards();
        let (mut five, mut one) = (Cohorts::from_fifths(5, &p, &c), Cohorts::from_fifths(1, &p, &c));
        let sch = Carried { school: 4.0, raised: 0.0 };
        five = five.aged(&five.deaths(&h), sch);
        one = one.aged(&one.deaths(&h), sch);
        assert!(close(&one.row(), &five.row(), 1e-12), "{:?}\n{:?}", one.row(), five.row());
        assert!(close(&one.schooled(), &five.schooled(), 1e-12));
        // 2. A people with as many in every year of age, no deaths, and one
        //    year's worth born each year stays as it is at both widths, so the
        //    two agree after five years (and for ever).
        let none = [0.0; GROUPS];
        let (mut five, mut one) = (flat(5, 50.0), flat(1, 50.0));
        for _ in 0..5 {
            five = five.aged(&five.deaths(&none), sch);
            five.born(10.0);
            one = one.aged(&one.deaths(&none), sch);
            one.born(10.0);
        }
        // (the open group gains its year's worth at both widths alike)
        assert!(close(&one.row(), &five.row(), 1e-12), "{:?}\n{:?}", one.row(), five.row());
        // 3. Where they cannot agree: after the first year a fifth's years no
        //    longer hold the same, and moving a fifth up each year smears a
        //    cohort. One year's births, aged five years with no deaths, are
        //    all aged 5 to 9 in single years; in fifths (4/5)^5, a third of
        //    them, are still counted under five. People are kept alike.
        let mut five = Cohorts::empty(5);
        let mut one = Cohorts::empty(1);
        five.born(100.0);
        one.born(100.0);
        for _ in 0..5 {
            five = five.aged(&five.deaths(&none), sch);
            one = one.aged(&one.deaths(&none), sch);
        }
        assert!((one.row()[1] - 100.0).abs() < 1e-12 && one.row()[0] == 0.0);
        assert!((five.row()[0] - 100.0 * m::powi(0.8f64, 5)).abs() < 1e-9, "{:?}", five.row());
        assert!((five.people() - one.people()).abs() < 1e-12);
        // and five years on from the uneven row under the hazards, with a
        // year's worth born each year, the fifths differ, by up to a quarter,
        // while the people as a whole barely do
        let (mut five, mut one) = (Cohorts::from_fifths(5, &p, &c), Cohorts::from_fifths(1, &p, &c));
        for _ in 0..5 {
            five = five.aged(&five.deaths(&h), sch);
            five.born(p[0] / 5.0);
            one = one.aged(&one.deaths(&h), sch);
            one.born(p[0] / 5.0);
        }
        let (a, b) = (one.row(), five.row());
        let worst = (0..GROUPS).map(|f| (a[f] / b[f] - 1.0).abs()).fold(0.0, f64::max);
        // (0.226 in the worst fifth here; the people 0.005 per cent)
        assert!(worst > 1e-6 && worst < 0.25, "{worst}\n{a:?}\n{b:?}");
        assert!((one.people() / five.people() - 1.0).abs() < 0.01, "{} {}", one.people(), five.people());
    }

    #[test]
    fn a_put_keeps_the_carried_columns_weighted_mean() {
        for width in [5, 1] {
            let (p, c) = uneven();
            let mut here = Cohorts::from_fifths(width, &p, &c);
            let (q, d) = uneven();
            let there = Cohorts::from_fifths(width, &q.map(|v| 0.3 * v), &d.map(|x| Carried { school: x.school + 3.0, raised: 0.0 }));
            let movers = there.draw(400.0, 3.0, |a| MOVING.contains(&a));
            let before: f64 = here.schooled().iter().sum::<f64>() + movers.schooled().iter().sum::<f64>();
            let (n_here, n_movers) = (here.people(), movers.people());
            let (h0, m0) = (here.clone(), movers.clone());
            here.put(&movers);
            let after: f64 = here.schooled().iter().sum();
            assert!((after - before).abs() < 1e-9 * before, "width {width}: {before} {after}");
            assert!((here.people() - n_here - n_movers).abs() < 1e-9);
            for g in 0..here.groups() {
                let n = h0.people[g] + m0.people[g];
                let want = (h0.people[g] * h0.carried[g].school + m0.people[g] * m0.carried[g].school) / n;
                assert!((here.carried[g].school - want).abs() < 1e-12, "width {width}, group {g}");
            }
            // and the settlers bring theirs from fifteen, the children nothing
            let mut s = Cohorts::empty(width);
            s.settle(100.0, &[1.0 / GROUPS as f64; GROUPS], Carried { school: 5.0, raised: 0.0 });
            assert!((s.people() - 100.0).abs() < 1e-12);
            assert!((s.school_of(15..200) - 5.0).abs() < 1e-12 && s.school_of(0..15) == 0.0);
        }
    }

    #[test]
    fn those_turning_fifteen_take_their_schooling_and_the_rest_keep_theirs() {
        for width in [5, 1] {
            let mut c = Cohorts::empty(width);
            c.born(100.0);
            let none = [0.0; GROUPS];
            for _ in 0..20 {
                c = c.aged(&c.deaths(&none), Carried { school: 6.0, raised: 0.0 });
            }
            assert!((c.school_of(15..200) - 6.0).abs() < 1e-12, "width {width}: {}", c.school_of(15..200));
            // (at width 1 nobody is under fifteen any more, and their mean is not a number)
            assert!(!(c.school_of(0..15) > 0.0));
        }
    }
}

// kept in a saved game (state_file.rs)
crate::state_file::keep!(Cohorts { width, people, carried });

// kept in a saved game (state_file.rs)
crate::state_file::keep!(Carried { school, raised });
