//! Compounds and their thermochemistry: the free energy of formation as a
//! straight line in temperature (an Ellingham line), the elements' melting and
//! boiling put in as kinks, reactions balanced from formulas alone, and the
//! heat a reaction takes.
//!
//! Units: kJ/mol and J/(mol K); temperatures passed in kelvin unless a name ends
//! in `_c`.

use std::collections::HashMap;

use crate::csv::Table;
use crate::elements::Elements;
use crate::formula;

pub const K0: f64 = 273.15;

#[derive(Clone, Debug)]
pub struct Compound {
    pub name: String,
    pub formula: String,
    pub atoms: Vec<f64>,
    pub phase: char,
    pub dhf: f64,
    pub s: f64,
    pub canon: Vec<String>,
    /// The one element other than O, H, C, S, N and the halogens, if there is exactly one.
    pub metal: Option<usize>,
    pub molar_kg: f64,
    pub src: String,
    pub note: String,
}

/// The elements a compound's "metal" is not: the anions' and the fuels' elements.
pub fn is_anion_element(sym: &str) -> bool {
    matches!(sym, "O" | "H" | "C" | "S" | "N" | "F" | "Cl" | "Br" | "I")
}

#[derive(Clone, Debug)]
pub struct Compounds {
    pub list: Vec<Compound>,
    pub by_name: HashMap<String, usize>,
    /// (element index, role) -> compound: role is oxide, low, chloride, fluoride, sulfide, sulfate,
    /// carbonate, hydroxide or carbide.
    pub canon: HashMap<(usize, String), usize>,
}

impl Compounds {
    pub fn parse(text: &str, el: &Elements) -> Compounds {
        let t = Table::parse(text);
        let mut list = Vec::new();
        for r in &t.rows {
            let f = t.get(r, "formula").to_string();
            let atoms = formula::parse(&f, el).unwrap_or_else(|e| panic!("compounds.csv: {e}"));
            let others: Vec<usize> =
                atoms.iter().enumerate().filter(|(i, a)| **a > 0.0 && !is_anion_element(&el.list[*i].sym)).map(|(i, _)| i).collect();
            let metal = if others.len() == 1 { Some(others[0]) } else { None };
            list.push(Compound {
                name: t.get(r, "name").to_string(),
                molar_kg: el.mass_kg(&atoms),
                formula: f,
                atoms,
                phase: t.get(r, "phase").chars().next().unwrap_or('s'),
                dhf: t.num(r, "dhf").unwrap(),
                s: t.num(r, "s").unwrap(),
                canon: t.get(r, "canon").split_whitespace().map(|s| s.to_string()).collect(),
                metal,
                src: t.get(r, "src").to_string(),
                note: t.get(r, "note").to_string(),
            });
        }
        let by_name = list.iter().enumerate().map(|(i, c)| (c.name.clone(), i)).collect();
        let mut canon = HashMap::new();
        for (i, c) in list.iter().enumerate() {
            for role in &c.canon {
                let m = c.metal.unwrap_or_else(|| panic!("{} is canonical but has no one metal", c.name));
                let old = canon.insert((m, role.clone()), i);
                assert!(old.is_none(), "two canonical {role}s of {}", el.list[m].sym);
            }
        }
        Compounds { list, by_name, canon }
    }

    pub fn get(&self, name: &str) -> &Compound {
        &self.list[self.idx(name)]
    }
    pub fn idx(&self, name: &str) -> usize {
        *self.by_name.get(name).unwrap_or_else(|| panic!("no compound {name}"))
    }
    pub fn canonical(&self, metal: usize, role: &str) -> Option<usize> {
        self.canon.get(&(metal, role.to_string())).copied()
    }
    /// The compound whose formula is exactly these atoms, if one is listed.
    pub fn by_atoms(&self, atoms: &[f64]) -> Option<usize> {
        self.list.iter().position(|c| c.atoms.iter().zip(atoms).all(|(a, b)| (a - b).abs() < 1e-9))
    }
}

/// A species in a reaction: a listed compound or a pure element.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sp {
    C(usize),
    E(usize),
}

pub struct Thermo<'a> {
    pub el: &'a Elements,
    pub cp: &'a Compounds,
}

impl<'a> Thermo<'a> {
    pub fn atoms(&self, s: Sp) -> Vec<f64> {
        match s {
            Sp::C(i) => self.cp.list[i].atoms.clone(),
            Sp::E(i) => {
                let mut v = vec![0.0; self.el.n()];
                v[i] = 1.0;
                v
            }
        }
    }

    pub fn name(&self, s: Sp) -> String {
        match s {
            Sp::C(i) => self.cp.list[i].name.clone(),
            Sp::E(i) => self.el.list[i].sym.clone(),
        }
    }

    /// The fall in an element's free energy below its standard (25 C) phase's
    /// straight line once it has melted or boiled: dH (T/T_change - 1) for each
    /// change passed, kJ per mole of atoms. Gases and the diatomic elements carry none.
    pub fn phase_gain(&self, i: usize, t: f64) -> f64 {
        let e = &self.el.list[i];
        if e.phase == 'g' || e.diatomic() {
            return 0.0;
        }
        let mut g = 0.0;
        let tm = e.melt_c.map(|c| c + K0);
        let tb = e.boil_c.map(|c| c + K0);
        let sublimes = matches!((tm, tb), (Some(m), Some(b)) if b <= m);
        if let (Some(tm), false, 's') = (tm, sublimes, e.phase) {
            if t > tm {
                g += e.h_fus * (t / tm - 1.0);
            }
        }
        if let Some(tb) = tb {
            if t > tb {
                g += e.h_vap * (t / tb - 1.0);
            }
        }
        g
    }

    /// The heat taken by an element's changes of phase between 25 C and T, kJ/mol.
    pub fn phase_heat(&self, i: usize, t: f64) -> f64 {
        let e = &self.el.list[i];
        if e.phase == 'g' || e.diatomic() {
            return 0.0;
        }
        let mut h = 0.0;
        let tm = e.melt_c.map(|c| c + K0);
        let tb = e.boil_c.map(|c| c + K0);
        let sublimes = matches!((tm, tb), (Some(m), Some(b)) if b <= m);
        if let (Some(tm), false, 's') = (tm, sublimes, e.phase) {
            if t > tm {
                h += e.h_fus;
            }
        }
        if let Some(tb) = tb {
            if t > tb {
                h += e.h_vap;
            }
        }
        h
    }

    /// The free energy of a species at T relative to its elements' standard lines, kJ/mol: for a
    /// compound its straight-line free energy of formation, for an element minus its phase gain.
    pub fn g(&self, s: Sp, t: f64) -> f64 {
        match s {
            Sp::C(i) => {
                let c = &self.cp.list[i];
                let s_el: f64 = c.atoms.iter().zip(&self.el.list).map(|(n, e)| n * e.s298).sum();
                c.dhf - t * (c.s - s_el) / 1000.0
            }
            Sp::E(i) => -self.phase_gain(i, t),
        }
    }

    /// The enthalpy of a species at T on the same footing (phase heats of free elements put in;
    /// the compounds' and elements' sensible heat is left to the rules' own allowance).
    pub fn h(&self, s: Sp, t: f64) -> f64 {
        match s {
            Sp::C(i) => self.cp.list[i].dhf,
            Sp::E(i) => self.phase_heat(i, t),
        }
    }

    /// The free energy of a reaction, kJ, its coefficients negative for what goes in.
    pub fn dg(&self, r: &[(Sp, f64)], t: f64) -> f64 {
        r.iter().map(|(s, n)| n * self.g(*s, t)).sum()
    }

    pub fn dh(&self, r: &[(Sp, f64)], t: f64) -> f64 {
        r.iter().map(|(s, n)| n * self.h(*s, t)).sum()
    }

    /// The lowest temperature (K) at which a reaction's free energy falls below zero, searched
    /// from 298 K to `t_max` in steps of 5 K; None if it never does. The kinks make it piecewise
    /// straight, so a search is simplest.
    pub fn onset(&self, r: &[(Sp, f64)], t_max: f64) -> Option<f64> {
        let mut t = 298.15;
        while t <= t_max {
            if self.dg(r, t) < 0.0 {
                return Some(t);
            }
            t += 5.0;
        }
        None
    }

    /// Balance a reaction from its species alone: `ins` and `outs`, with the coefficient of
    /// `fix` (an index into ins then outs) set to one. Returns the coefficients, negative for
    /// what goes in, or an error if the atoms fix no unique positive balance.
    pub fn balance(&self, ins: &[Sp], outs: &[Sp], fix: usize) -> Result<Vec<(Sp, f64)>, String> {
        let sp: Vec<Sp> = ins.iter().chain(outs).copied().collect();
        let sign: Vec<f64> = ins.iter().map(|_| -1.0).chain(outs.iter().map(|_| 1.0)).collect();
        let n = sp.len();
        let cols: Vec<Vec<f64>> = sp.iter().zip(&sign).map(|(s, g)| self.atoms(*s).into_iter().map(|a| a * g).collect()).collect();
        let rows: Vec<usize> = (0..self.el.n()).filter(|&e| cols.iter().any(|c| c[e] != 0.0)).collect();
        let unknown: Vec<usize> = (0..n).filter(|&j| j != fix).collect();
        let k = unknown.len();
        // the system: sum over unknowns of cols[j][e] x_j = -cols[fix][e], for every element e
        let mut a: Vec<Vec<f64>> = rows.iter().map(|&e| {
            let mut r: Vec<f64> = unknown.iter().map(|&j| cols[j][e]).collect();
            r.push(-cols[fix][e]);
            r
        }).collect();
        let m = a.len();
        let mut piv_cols = Vec::new();
        let mut row = 0;
        for col in 0..k {
            let (best, val) = (row..m).map(|r| (r, a[r][col].abs())).fold((row, 0.0), |b, x| if x.1 > b.1 { x } else { b });
            if val < 1e-12 {
                continue;
            }
            a.swap(row, best);
            let p = a[row][col];
            for c in 0..=k {
                a[row][c] /= p;
            }
            for r in 0..m {
                if r != row && a[r][col] != 0.0 {
                    let f = a[r][col];
                    for c in 0..=k {
                        a[r][c] -= f * a[row][c];
                    }
                }
            }
            piv_cols.push(col);
            row += 1;
            if row == m {
                break;
            }
        }
        if piv_cols.len() < k {
            return Err(format!("not unique: {} unknowns, rank {}", k, piv_cols.len()));
        }
        for r in row..m {
            if a[r][k].abs() > 1e-9 {
                return Err("the atoms do not balance".into());
            }
        }
        let mut x = vec![0.0; n];
        x[fix] = 1.0;
        for (r, &col) in piv_cols.iter().enumerate() {
            x[unknown[col]] = a[r][k];
        }
        if x.iter().any(|v| *v <= 1e-12) {
            return Err(format!("a coefficient is not positive: {:?}", x));
        }
        Ok(sp.into_iter().zip(x.iter().zip(&sign)).map(|(s, (v, g))| (s, v * g)).collect())
    }

    /// The Ellingham line of an element's lowest oxide: the free energy of forming it from the
    /// element and one mole of O2 at T, kJ.
    pub fn ellingham(&self, metal: usize, t: f64) -> Option<f64> {
        let ox = self.cp.canonical(metal, "low")?;
        let o2 = self.el.idx("O");
        // balanced to one oxygen atom; an O2 molecule is two
        let r = self.balance(&[Sp::E(metal), Sp::E(o2)], &[Sp::C(ox)], 1).ok()?;
        Some(2.0 * self.dg(&r, t))
    }

    /// Carbon's two lines: 2C + O2 = 2CO and C + O2 = CO2, kJ per mole of O2.
    pub fn carbon_lines(&self, t: f64) -> (f64, f64) {
        let co = Sp::C(self.cp.idx("CO"));
        let co2 = Sp::C(self.cp.idx("CO2"));
        (2.0 * self.g(co, t), self.g(co2, t))
    }
}

/// The heat a reaction takes (positive) or gives (negative), MJ per kg of `per` coefficient mass.
pub fn per_kg(kj: f64, kg: f64) -> f64 {
    kj / 1000.0 / kg
}
