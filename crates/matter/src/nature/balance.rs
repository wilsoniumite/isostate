//! Reactions: what goes in comes out, atom for atom, and the heat and the drive that
//! follow from it.

use super::formula::Atoms;
use super::heat::Stuff;

/// Smaller than this, a sum of atoms is nought.
const NOTHING: f64 = 1e-7;

/// So much of each stuff goes in and so much of each comes out, in moles. Taken by the
/// kilomole, one kilojoule a mole becomes one megajoule, which is how recipes count.
#[derive(Clone, Debug, Default)]
pub(super) struct Reaction {
    pub takes: Vec<(Stuff, f64)>,
    pub gives: Vec<(Stuff, f64)>,
}

impl Reaction {
    /// Finds how much of each is needed for one of the first. A stuff that turns out to
    /// be needed on the other side is put there: some ores take air when they are
    /// roasted, others give it off. None when the atoms cannot be made to agree, or
    /// leave more than one answer.
    pub fn of_one(takes: &[&Stuff], gives: &[&Stuff]) -> Option<Reaction> {
        let left: Vec<&Atoms> = takes.iter().map(|s| &s.atoms).collect();
        let right: Vec<&Atoms> = gives.iter().map(|s| &s.atoms).collect();
        let moles = balance(&left, &right)?;
        let mut whole = Reaction::default();
        for (at, stuff) in takes.iter().chain(gives).enumerate() {
            let goes_in = (at < takes.len()) == (moles[at] > 0.0);
            let n = moles[at].abs();
            if n > NOTHING {
                if goes_in { whole.take(stuff, n) } else { whole.give(stuff, n) }
            }
        }
        Some(whole)
    }

    pub fn take(&mut self, stuff: &Stuff, moles: f64) {
        put(&mut self.takes, stuff, moles);
    }

    pub fn give(&mut self, stuff: &Stuff, moles: f64) {
        put(&mut self.gives, stuff, moles);
    }

    pub fn taken(&self, formula: &str) -> f64 {
        amount(&self.takes, formula)
    }

    pub fn given(&self, formula: &str) -> f64 {
        amount(&self.gives, formula)
    }

    /// Kilojoules it asks for, everything going in cold and what is solid or liquid coming
    /// out as hot as `out_k`. Below nought it gives heat. The gases are let go cold: what
    /// they carry up the chimney is counted with all else that a furnace loses.
    pub fn heat(&self, out_k: f64) -> f64 {
        let warmth = |s: &Stuff| if s.gas { 0.0 } else { s.warmed(out_k) };
        let out: f64 = self.gives.iter().map(|(s, n)| n * (warmth(s) - s.forms)).sum();
        let put_in: f64 = self.takes.iter().map(|(s, n)| n * -s.forms).sum();
        out - put_in
    }

    /// Its free energy in kilojoules. Below nought it runs by itself.
    pub fn free(&self, kelvin: f64) -> f64 {
        let out: f64 = self.gives.iter().map(|(s, n)| n * s.free(kelvin)).sum();
        let put_in: f64 = self.takes.iter().map(|(s, n)| n * s.free(kelvin)).sum();
        out - put_in
    }

    /// The least heat, in kelvin, at which it runs by itself. None if it never does below
    /// the heat of an electric arc.
    pub fn runs_from(&self) -> Option<f64> {
        const STEP: f64 = 20.0;
        let mut at = COLD;
        while self.free(at) > 0.0 {
            at += STEP;
            if at > HOTTEST {
                return None;
            }
        }
        if at == COLD {
            return Some(COLD);
        }
        let (mut no, mut yes) = (at - STEP, at);
        for _ in 0..20 {
            let middle = 0.5 * (no + yes);
            if self.free(middle) > 0.0 { no = middle } else { yes = middle }
        }
        Some(yes)
    }

    /// The largest share by which the atoms of any element fail to agree. Nought but for
    /// rounding; whatever is not makes no recipe.
    pub fn uneven(&self) -> f64 {
        let mut signs: Vec<&str> =
            self.takes.iter().chain(&self.gives).flat_map(|(s, _)| s.atoms.iter().map(|(sign, _)| sign)).collect();
        signs.sort_unstable();
        signs.dedup();
        let count = |side: &[(Stuff, f64)], sign: &str| -> f64 { side.iter().map(|(s, n)| n * s.atoms.of(sign)).sum() };
        signs
            .into_iter()
            .map(|sign| {
                let (a, b) = (count(&self.takes, sign), count(&self.gives, sign));
                (a - b).abs() / a.max(b).max(NOTHING)
            })
            .fold(0.0, f64::max)
    }
}

/// Room warmth, 25 °C, at which the handbooks give heats of forming.
pub(super) const COLD: f64 = 298.15;
/// An electric arc, kelvin.
const HOTTEST: f64 = 4000.0;

fn put(side: &mut Vec<(Stuff, f64)>, stuff: &Stuff, moles: f64) {
    if moles <= NOTHING {
        return;
    }
    match side.iter_mut().find(|(s, _)| s.formula == stuff.formula) {
        Some((_, n)) => *n += moles,
        None => side.push((stuff.clone(), moles)),
    }
}

fn amount(side: &[(Stuff, f64)], formula: &str) -> f64 {
    side.iter().filter(|(s, _)| s.formula == formula).map(|(_, n)| n).sum()
}

/// One equation for each element, solved for how much of every stuff goes with one of
/// the first on the left.
fn balance(left: &[&Atoms], right: &[&Atoms]) -> Option<Vec<f64>> {
    let all: Vec<(&Atoms, f64)> =
        left.iter().map(|a| (*a, 1.0)).chain(right.iter().map(|a| (*a, -1.0))).collect();
    let (first, others) = all.split_first()?;
    let unknown = others.len();
    let mut signs: Vec<&str> = all.iter().flat_map(|(a, _)| a.iter().map(|(sign, _)| sign)).collect();
    signs.sort_unstable();
    signs.dedup();
    // What the others bring of an element has to make up for what the first one brings.
    let mut rows: Vec<Vec<f64>> = signs
        .iter()
        .map(|sign| {
            let mut row: Vec<f64> = others.iter().map(|(a, side)| side * a.of(sign)).collect();
            row.push(-first.0.of(sign));
            row
        })
        .collect();
    for column in 0..unknown {
        let best = (column..rows.len())
            .max_by(|&a, &b| rows[a][column].abs().total_cmp(&rows[b][column].abs()))?;
        if rows[best][column].abs() < NOTHING {
            return None;
        }
        rows.swap(column, best);
        let head = rows[column].clone();
        for (at, row) in rows.iter_mut().enumerate() {
            if at != column {
                let times = row[column] / head[column];
                for (cell, above) in row.iter_mut().zip(&head) {
                    *cell -= times * above;
                }
            }
        }
    }
    if rows[unknown..].iter().any(|row| row[unknown].abs() > NOTHING) {
        return None;
    }
    let mut moles = vec![1.0];
    moles.extend((0..unknown).map(|c| rows[c][unknown] / rows[c][c]));
    Some(moles)
}
