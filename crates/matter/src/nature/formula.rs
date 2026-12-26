//! Reads what a chemist writes, "CaMg(CO3)2", "Al2O3·3H2O", "(Fe,Mn)WO4", and says how
//! many atoms of each element stand in it.

use std::collections::BTreeMap;

/// So many atoms of each element, by the chemist's sign, in the smallest piece of a stuff.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Atoms(BTreeMap<String, f64>);

impl Atoms {
    /// None when it cannot be read to its end.
    pub fn read(formula: &str) -> Option<Atoms> {
        let mut reader = Reader { signs: tidy(formula).chars().collect(), at: 0 };
        let atoms = reader.whole()?;
        (reader.at == reader.signs.len() && !atoms.0.is_empty()).then_some(atoms)
    }

    pub fn one(sign: &str) -> Atoms {
        Atoms(BTreeMap::from([(sign.to_string(), 1.0)]))
    }

    pub fn of(&self, sign: &str) -> f64 {
        self.0.get(sign).copied().unwrap_or(0.0)
    }

    pub fn has(&self, sign: &str) -> bool {
        self.of(sign) > 0.0
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, f64)> {
        self.0.iter().map(|(sign, n)| (sign.as_str(), *n))
    }

    pub fn count(&self) -> f64 {
        self.0.values().sum()
    }

    /// The other element, if this is one element and `with`: the metal of an oxide.
    pub fn partner(&self, with: &str) -> Option<&str> {
        if self.0.len() != 2 || !self.has(with) {
            return None;
        }
        self.0.keys().map(String::as_str).find(|sign| *sign != with)
    }

    /// Grams a mole. None when an element in it is not among the facts.
    pub fn weight(&self, weights: &BTreeMap<String, f64>) -> Option<f64> {
        self.iter().map(|(sign, n)| weights.get(sign).map(|w| w * n)).sum()
    }

    fn add(&mut self, other: &Atoms, times: f64) {
        for (sign, n) in other.iter() {
            *self.0.entry(sign.to_string()).or_default() += n * times;
        }
    }
}

/// Small raised and lowered figures, square brackets, blanks and the several dots in use
/// are brought to one way of writing.
fn tidy(formula: &str) -> String {
    let mut plain = String::with_capacity(formula.len());
    for c in formula.chars() {
        match c {
            '₀'..='₉' => plain.push(char::from(b'0' + (c as u32 - '₀' as u32) as u8)),
            '•' | '*' | '∙' | '⋅' => plain.push('·'),
            '[' | '{' => plain.push('('),
            ']' | '}' => plain.push(')'),
            c if c.is_whitespace() => {}
            c => plain.push(c),
        }
    }
    // In "CaSO4.2H2O" the full stop parts a salt from its water. It is no decimal point.
    let before_water = plain.match_indices('.').map(|(at, _)| at).find(|&at| {
        plain[at + 1..].trim_start_matches(|c: char| c.is_ascii_digit() || c == '.').starts_with("H2O")
    });
    if let Some(at) = before_water {
        plain.replace_range(at..at + 1, "·");
    }
    plain
}

struct Reader {
    signs: Vec<char>,
    at: usize,
}

impl Reader {
    fn here(&self) -> Option<char> {
        self.signs.get(self.at).copied()
    }

    fn number(&mut self) -> Option<f64> {
        let from = self.at;
        while self.here().is_some_and(|c| c.is_ascii_digit() || c == '.') {
            self.at += 1;
        }
        let written: String = self.signs[from..self.at].iter().collect();
        written.parse().ok()
    }

    /// Parts joined by dots: a salt and its water.
    fn whole(&mut self) -> Option<Atoms> {
        let mut all = Atoms::default();
        loop {
            let times = self.number().unwrap_or(1.0);
            let part = self.groups()?;
            all.add(&part, times);
            if self.here() != Some('·') {
                return Some(all);
            }
            self.at += 1;
        }
    }

    /// Elements and brackets in a row, each with its number.
    fn groups(&mut self) -> Option<Atoms> {
        let mut all = Atoms::default();
        let from = self.at;
        while let Some(c) = self.here() {
            let one = if c.is_ascii_uppercase() {
                self.at += 1;
                let mut sign = c.to_string();
                while let Some(small) = self.here().filter(|c| c.is_ascii_lowercase()) {
                    sign.push(small);
                    self.at += 1;
                }
                Atoms::one(&sign)
            } else if c == '(' {
                self.at += 1;
                let inner = self.either()?;
                if self.here() != Some(')') {
                    return None;
                }
                self.at += 1;
                inner
            } else {
                break;
            };
            let times = self.number().unwrap_or(1.0);
            all.add(&one, times);
        }
        (self.at > from).then_some(all)
    }

    /// Inside a bracket: one thing, or several that take the same place in the crystal,
    /// "(Fe,Mn)". Those share the place evenly unless their shares are written.
    fn either(&mut self) -> Option<Atoms> {
        let mut parts = vec![self.groups()?];
        while self.here() == Some(',') {
            self.at += 1;
            parts.push(self.groups()?);
        }
        let written: f64 = parts.iter().map(Atoms::count).sum();
        let share = if parts.len() == 1 || (written - 1.0).abs() < 0.05 { 1.0 } else { 1.0 / parts.len() as f64 };
        let mut all = Atoms::default();
        for part in &parts {
            all.add(part, share);
        }
        Some(all)
    }
}
