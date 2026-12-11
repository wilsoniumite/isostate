//! The elements: one line of `data/elements.csv` each, read into a list whose
//! index is the atomic number less one (a world may add elements after
//! uranium: mithril is the first).

use std::collections::HashMap;

use crate::csv::Table;

#[derive(Clone, Debug)]
pub struct Element {
    pub z: usize,
    pub sym: String,
    pub name: String,
    pub group: String,
    /// g/mol
    pub mass: f64,
    /// at 25 C: 's', 'l' or 'g'
    pub phase: char,
    /// g/cm3
    pub density: f64,
    pub melt_c: Option<f64>,
    pub boil_c: Option<f64>,
    /// kJ/mol
    pub h_fus: f64,
    pub h_vap: f64,
    /// J/(mol K) per mole of atoms
    pub s298: f64,
    /// parts per million by mass in the upper continental crust
    pub crust_ppm: f64,
    pub sea_mg_l: Option<f64>,
    pub air_ppmv: Option<f64>,
    /// nano-ohm metres
    pub resistivity: Option<f64>,
    /// W/(m K)
    pub conductivity: Option<f64>,
    pub ox: Vec<i32>,
    pub young_gpa: Option<f64>,
    pub uts_mpa: Option<f64>,
    pub vickers_mpa: Option<f64>,
    pub mohs: Option<f64>,
    pub src: String,
    pub note: String,
}

impl Element {
    pub fn is_metal(&self) -> bool {
        !matches!(self.group.as_str(), "nonmetal" | "halogen" | "noble_gas")
    }
    pub fn is_halogen(&self) -> bool {
        self.group == "halogen"
    }
    /// The diatomic gases and the halogens, which are molecules in their standard state.
    pub fn diatomic(&self) -> bool {
        matches!(self.sym.as_str(), "H" | "N" | "O" | "F" | "Cl" | "Br" | "I")
    }
    pub fn rare_earth(&self) -> bool {
        matches!(self.group.as_str(), "lanthanide" | "rare_earth")
    }
    /// Found in nature in amounts that matter (technetium, promethium and the
    /// short-lived daughters are not).
    pub fn natural(&self) -> bool {
        self.crust_ppm > 1e-8 || self.sea_mg_l.unwrap_or(0.0) > 0.0 || self.air_ppmv.unwrap_or(0.0) > 0.0
    }
}

#[derive(Clone, Debug)]
pub struct Elements {
    pub list: Vec<Element>,
    pub by_sym: HashMap<String, usize>,
}

impl Elements {
    pub fn parse(text: &str) -> Elements {
        let t = Table::parse(text);
        let mut list = Vec::new();
        for r in &t.rows {
            let ox = t.get(r, "ox").split_whitespace().map(|s| s.parse().expect("an oxidation state")).collect();
            list.push(Element {
                z: t.num(r, "z").unwrap() as usize,
                sym: t.get(r, "sym").to_string(),
                name: t.get(r, "name").to_string(),
                group: t.get(r, "group").to_string(),
                mass: t.num(r, "mass").unwrap(),
                phase: t.get(r, "phase").chars().next().unwrap_or('s'),
                density: t.num(r, "density").unwrap_or(0.0),
                melt_c: t.num(r, "melt_c"),
                boil_c: t.num(r, "boil_c"),
                h_fus: t.num(r, "h_fus").unwrap_or(0.0),
                h_vap: t.num(r, "h_vap").unwrap_or(0.0),
                s298: t.num(r, "s298").unwrap_or(0.0),
                crust_ppm: t.num(r, "crust_ppm").unwrap_or(0.0),
                sea_mg_l: t.num(r, "sea_mg_l"),
                air_ppmv: t.num(r, "air_ppmv"),
                resistivity: t.num(r, "rho_nohm_m"),
                conductivity: t.num(r, "k_w_mk"),
                ox,
                young_gpa: t.num(r, "young_gpa"),
                uts_mpa: t.num(r, "uts_mpa"),
                vickers_mpa: t.num(r, "vickers_mpa"),
                mohs: t.num(r, "mohs"),
                src: t.get(r, "src").to_string(),
                note: t.get(r, "note").to_string(),
            });
        }
        for (i, e) in list.iter().enumerate() {
            assert_eq!(e.z, i + 1, "elements out of order at {}", e.sym);
        }
        let by_sym = list.iter().enumerate().map(|(i, e)| (e.sym.clone(), i)).collect();
        Elements { list, by_sym }
    }

    pub fn n(&self) -> usize {
        self.list.len()
    }

    pub fn idx(&self, sym: &str) -> usize {
        *self.by_sym.get(sym).unwrap_or_else(|| panic!("no element {sym}"))
    }

    pub fn get(&self, sym: &str) -> &Element {
        &self.list[self.idx(sym)]
    }

    /// Add an element after the table's own (a world's invention, such as mithril).
    pub fn push(&mut self, mut e: Element) -> usize {
        e.z = self.list.len() + 1;
        let i = self.list.len();
        self.by_sym.insert(e.sym.clone(), i);
        self.list.push(e);
        i
    }

    /// The mass of a vector of moles, kg per mole of formula (moles times g/mol / 1000).
    pub fn mass_kg(&self, atoms: &[f64]) -> f64 {
        atoms.iter().zip(&self.list).map(|(n, e)| n * e.mass).sum::<f64>() / 1000.0
    }
}
