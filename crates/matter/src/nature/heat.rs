//! What each stuff holds of heat and of order, and so at which heat one takes the oxygen
//! from another. This is Ellingham's drawing of 1944 done with sums: every reaction is a
//! straight line of free energy over temperature, bent where something melts or boils.
//!
//! **How order (entropy) is come by.** The facts give the heat of forming of each mineral
//! and its density, and no entropy. For solids it follows closely from the room that one
//! mole takes: S = 1360 V + 15 joules a mole and degree for salts and minerals, 1579 V + 6
//! where water is bound in them, V in cubic nanometres (Jenkins and Glasser, *Inorganic
//! Chemistry* 42, 2003). The rule gives 84 for hematite (measured 87), 98 for calcite (92),
//! 48 for zinc oxide (44), and for plain metals too: 31 for copper (33), 56 for lead (65).
//! Gases decide nearly every one of these reactions, being some 200 a mole, so for the few
//! gases of a fire the measured values stand in `table.rs`, with those of the oxides that
//! a facts file may leave out. Melting adds 9.2 for each mole of atoms (Richards's rule)
//! and boiling 88 (Trouton's).
//!
//! What is left out: that heat capacities differ between the two sides, and that a gas
//! may be thinner than one air. Against measured lines this puts reductions within about
//! 100 degrees, which is finer than one furnace differs from the next.

use super::formula::Atoms;

/// Joules a mole and degree gained in melting, for each mole of atoms.
const MELTING: f64 = 9.2;
/// The same in boiling, for each mole.
const BOILING: f64 = 88.0;
/// Joules to warm a mole of atoms in a solid by a degree (Dulong and Petit, Kopp).
const WARMING: f64 = 24.9;

#[derive(Clone, Debug)]
pub(super) struct Stuff {
    pub formula: String,
    pub atoms: Atoms,
    /// Grams a mole, which is tonnes for a thousand kilomoles.
    pub weight: f64,
    /// Kilojoules a mole given off when it forms from its elements.
    pub forms: f64,
    /// Joules a mole and degree at room warmth.
    pub entropy: f64,
    /// Kelvin; infinite when not known or when it is a gas already.
    pub melts: f64,
    pub boils: f64,
    /// Kilograms a cubic metre; nought when the facts do not say.
    pub density: f64,
    pub gas: bool,
}

impl Stuff {
    /// Kilojoules a mole to bring it from room warmth to `kelvin`, melting and boiling on
    /// the way.
    pub fn warmed(&self, kelvin: f64) -> f64 {
        let mut heat = WARMING * self.atoms.count() * (kelvin - super::balance::COLD).max(0.0);
        for (at, step) in self.turns() {
            if kelvin > at {
                heat += at * step;
            }
        }
        heat / 1000.0
    }

    /// Free energy in kilojoules a mole, counted from the plain elements at room warmth.
    /// The warming of both sides of a reaction is taken to cancel.
    pub fn free(&self, kelvin: f64) -> f64 {
        let mut heat = -self.forms * 1000.0;
        let mut order = self.entropy;
        for (at, step) in self.turns() {
            if kelvin > at {
                heat += at * step;
                order += step;
            }
        }
        (heat - kelvin * order) / 1000.0
    }

    /// How hard it presses to be a vapour, in airs (Clausius and Clapeyron, with
    /// Trouton's rule for the heat of boiling). One at its boiling point.
    pub fn fumes(&self, kelvin: f64) -> f64 {
        const GAS: f64 = 8.314;
        if self.boils.is_finite() { base::maths::exp(BOILING / GAS * (1.0 - self.boils / kelvin)) } else { 0.0 }
    }

    /// Atoms begin to move about in a solid at about half its melting point, and only
    /// then does it react through and through (Tammann's rule).
    pub fn stirs(&self) -> f64 {
        if self.melts.is_finite() { 0.52 * self.melts } else { super::balance::COLD }
    }

    fn turns(&self) -> [(f64, f64); 2] {
        [(self.melts, MELTING * self.atoms.count()), (self.boils, BOILING)]
    }
}

/// Entropy from the room a mole takes. `weight` in grams a mole, `density` in kilograms a
/// cubic metre.
pub(super) fn entropy_of(atoms: &Atoms, weight: f64, density: f64, watery: bool) -> f64 {
    if density <= 0.0 {
        // Without a density: the middle of the common oxides, for each atom.
        return 20.0 * atoms.count();
    }
    let cubic_nm = weight / (density / 1000.0) / 602.2;
    if watery { 1579.0 * cubic_nm + 6.0 } else { 1360.0 * cubic_nm + 15.0 }
}
