//! Formulas into atoms, so that no composition is typed twice.
//!
//! The grammar: a formula is a run of groups, each an element's symbol or a
//! bracketed formula, followed by an optional count (whole or decimal, so that a
//! solid solution is written with fixed proportions: `(Fe0.5Mn0.5)WO4`). A
//! hydrate or an adduct follows a middle dot or an asterisk, with an optional
//! count before it: `CaSO4·2H2O`, `TiO2·0.1Fe2O3`. Charges need not balance.

use crate::elements::Elements;

/// Moles of each element in one mole of the formula, indexed as the element list.
pub fn parse(formula: &str, el: &Elements) -> Result<Vec<f64>, String> {
    let mut out = vec![0.0; el.n()];
    for (i, part) in formula.split(|c| c == '·' || c == '*').enumerate() {
        let chars: Vec<char> = part.chars().collect();
        let mut pos = 0;
        let mult = if i > 0 { number(&chars, &mut pos).unwrap_or(1.0) } else { 1.0 };
        let atoms = group_seq(&chars, &mut pos, el, formula)?;
        if pos != chars.len() {
            return Err(format!("{formula}: unexpected '{}'", chars[pos]));
        }
        for (o, a) in out.iter_mut().zip(atoms) {
            *o += mult * a;
        }
    }
    if out.iter().all(|&a| a == 0.0) {
        return Err(format!("{formula}: no atoms"));
    }
    Ok(out)
}

fn group_seq(c: &[char], pos: &mut usize, el: &Elements, f: &str) -> Result<Vec<f64>, String> {
    let mut out = vec![0.0; el.n()];
    while *pos < c.len() {
        let ch = c[*pos];
        let atoms = if ch == '(' || ch == '[' {
            *pos += 1;
            let inner = group_seq(c, pos, el, f)?;
            if *pos >= c.len() || (c[*pos] != ')' && c[*pos] != ']') {
                return Err(format!("{f}: an unclosed bracket"));
            }
            *pos += 1;
            inner
        } else if ch.is_ascii_uppercase() {
            let mut sym = ch.to_string();
            *pos += 1;
            while *pos < c.len() && c[*pos].is_ascii_lowercase() {
                sym.push(c[*pos]);
                *pos += 1;
            }
            let i = *el.by_sym.get(&sym).ok_or_else(|| format!("{f}: no element {sym}"))?;
            let mut v = vec![0.0; el.n()];
            v[i] = 1.0;
            v
        } else if ch == ')' || ch == ']' {
            break;
        } else {
            return Err(format!("{f}: unexpected '{ch}'"));
        };
        let k = number(c, pos).unwrap_or(1.0);
        for (o, a) in out.iter_mut().zip(atoms) {
            *o += k * a;
        }
    }
    Ok(out)
}

fn number(c: &[char], pos: &mut usize) -> Option<f64> {
    let start = *pos;
    while *pos < c.len() && (c[*pos].is_ascii_digit() || c[*pos] == '.') {
        *pos += 1;
    }
    if *pos == start { None } else { c[start..*pos].iter().collect::<String>().parse().ok() }
}

/// The molar mass of a formula, kg/mol.
pub fn molar_kg(atoms: &[f64], el: &Elements) -> f64 {
    el.mass_kg(atoms)
}

/// A vector of atoms written back as a formula, the elements in the table's order
/// and counts rounded to four places (for names and reports).
pub fn write(atoms: &[f64], el: &Elements) -> String {
    let mut s = String::new();
    for (i, &a) in atoms.iter().enumerate() {
        if a.abs() > 1e-12 {
            s.push_str(&el.list[i].sym);
            if (a - 1.0).abs() > 1e-9 {
                let r = (a * 1e4).round() / 1e4;
                if r == r.trunc() { s.push_str(&format!("{}", r as i64)) } else { s.push_str(&format!("{r}")) }
            }
        }
    }
    s
}
