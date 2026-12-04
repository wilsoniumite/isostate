//! A small source for the gauge of elegance's test (tests/elegance.rs): it is
//! read as text and never compiled. Each line says what the gauge should make
//! of it.

const BONUS: f64 = 0.08; // the default of a setting: counted as the setting

pub enum Regime {
    Landlords,
    Commons,
}

pub struct Params {
    pub seed: u64, // a number in settings
    pub rate: f64, // one
    pub bands: [f64; 3], // three
    pub decay: Vec<f64>, // a list: one
    pub end_year: Option<i64>, // one
    pub regime: Regime, // a choice: listed, not counted
    pub name: String, // words
    pub canals: crate::canals::CanalParams, // a struct of settings: walked
    pub bonus: f64, // one
}

impl Default for Params {
    fn default() -> Params {
        Params { seed: 7, rate: 0.25, bands: [0.1, 0.2, 0.3], decay: vec![0.9], end_year: None, regime: Regime::Landlords, name: String::new(), canals: Default::default(), bonus: BONUS }
    }
}
