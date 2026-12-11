//! Minerals: name, formula (into atoms by the parser), class, role, density,
//! hardness and how a magnet takes them.

use std::collections::HashMap;

use crate::csv::Table;
use crate::elements::Elements;
use crate::formula;

#[derive(Clone, Debug)]
pub struct Mineral {
    pub name: String,
    pub formula: String,
    pub atoms: Vec<f64>,
    pub molar_kg: f64,
    pub class: String,
    pub role: String,
    pub density: f64,
    pub mohs: f64,
    /// 0 none, 1 weak (a strong field's), 2 strong (a hand magnet's)
    pub magnetic: u8,
    pub src: String,
    pub note: String,
}

impl Mineral {
    /// Sulfides and their kin: the classes flotation takes best and roasting opens.
    pub fn sulfidic(&self) -> bool {
        matches!(self.class.as_str(), "sulfide" | "sulfosalt" | "arsenide" | "telluride" | "selenide")
    }
    pub fn is_fuel(&self) -> bool {
        self.class == "organic" || (self.class == "gas" && self.role == "fuel")
    }
    pub fn soluble(&self) -> bool {
        matches!(self.class.as_str(), "dissolved" | "halide" | "nitrate" | "iodate" | "borate")
            || matches!(self.name.as_str(), "mirabilite" | "epsomite" | "kieserite" | "polyhalite" | "glauberite" | "chalcanthite" | "trona" | "natron")
    }
}

#[derive(Clone, Debug)]
pub struct Minerals {
    pub list: Vec<Mineral>,
    pub by_name: HashMap<String, usize>,
}

impl Minerals {
    pub fn parse(text: &str, el: &Elements) -> Minerals {
        let t = Table::parse(text);
        let mut m = Minerals { list: Vec::new(), by_name: HashMap::new() };
        for r in &t.rows {
            let f = t.get(r, "formula").to_string();
            let atoms = formula::parse(&f, el).unwrap_or_else(|e| panic!("minerals.csv: {e}"));
            m.push(Mineral {
                name: t.get(r, "name").to_string(),
                molar_kg: el.mass_kg(&atoms),
                formula: f,
                atoms,
                class: t.get(r, "class").to_string(),
                role: t.get(r, "role").to_string(),
                density: t.num(r, "density").unwrap_or(2.7),
                mohs: t.num(r, "mohs").unwrap_or(3.0),
                magnetic: match t.get(r, "magnetic") {
                    "strong" => 2,
                    "weak" => 1,
                    _ => 0,
                },
                src: t.get(r, "src").to_string(),
                note: t.get(r, "note").to_string(),
            });
        }
        m
    }

    pub fn push(&mut self, m: Mineral) -> usize {
        let i = self.list.len();
        assert!(self.by_name.insert(m.name.clone(), i).is_none(), "two minerals named {}", m.name);
        self.list.push(m);
        i
    }

    pub fn idx(&self, name: &str) -> usize {
        *self.by_name.get(name).unwrap_or_else(|| panic!("no mineral {name}"))
    }
}
