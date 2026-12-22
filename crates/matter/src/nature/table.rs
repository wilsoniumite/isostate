//! What chemistry has to be told and the files under `facts/` have no place for: under
//! which name a metal is sold, how much disorder a gas holds.
//!
//! These are lists of names and measured numbers and no rules. They belong in the facts,
//! where `raw::Good` would need a field for its formula.

/// The name under which an element comes to market, by the state in which a furnace
/// gives it.
pub(super) struct Metal {
    pub sign: &'static str,
    /// Run off as a clean liquid.
    pub clean: &'static str,
    /// Never melted: a lump, a sponge or a powder. None where nobody can use it so.
    pub solid: Option<&'static str>,
    /// With carbon dissolved in it. None where that spoils it. What only goes into steel
    /// may hold as much as it likes.
    pub carbon: Option<&'static str>,
    /// The same with hardly any phosphorus, where buyers tell the two apart: phosphorus
    /// makes steel snap in the cold, and an ordinary converter does not take it out.
    pub carbon_pure: Option<&'static str>,
    /// Kelvin at which it melts once it has taken up its fill of carbon, and that fill as
    /// a share of its weight.
    pub eutectic: Option<(f64, f64)>,
}

const fn plain(sign: &'static str, good: &'static str) -> Metal {
    Metal { sign, clean: good, solid: None, carbon: None, carbon_pure: None, eutectic: None }
}
const fn for_steel(sign: &'static str, good: &'static str, eutectic: Option<(f64, f64)>) -> Metal {
    Metal { sign, clean: good, solid: Some(good), carbon: Some(good), carbon_pure: None, eutectic }
}

/// Eutectics with carbon: Massalski, *Binary Alloy Phase Diagrams*, from memory.
pub(super) const METALS: &[Metal] = &[
    Metal {
        sign: "Fe",
        clean: "steel",
        solid: Some("wrought_iron"),
        carbon: Some("cast_iron"),
        carbon_pure: Some("cast_iron_clean"),
        eutectic: Some((1420.0, 0.043)),
    },
    plain("Cu", "copper"),
    plain("Sn", "tin"),
    plain("Pb", "lead"),
    plain("Zn", "zinc"),
    plain("Sb", "antimony"),
    plain("Hg", "mercury"),
    plain("Ag", "silver"),
    // Both are soft enough to be hammered together from grains without ever melting.
    Metal { sign: "Au", clean: "gold", solid: Some("gold"), carbon: None, carbon_pure: None, eutectic: None },
    Metal { sign: "Pt", clean: "platinum", solid: Some("platinum"), carbon: None, carbon_pure: None, eutectic: None },
    plain("Al", "aluminium"),
    plain("Ti", "titanium"),
    plain("Li", "lithium"),
    plain("In", "indium"),
    plain("Ga", "gallium"),
    for_steel("Mn", "manganese", Some((1500.0, 0.07))),
    for_steel("Ni", "nickel", Some((1600.0, 0.022))),
    for_steel("Co", "cobalt", Some((1593.0, 0.026))),
    for_steel("Cr", "chromium", Some((1807.0, 0.035))),
    for_steel("W", "tungsten", None),
    // Sold together, since hardly anything tells them apart.
    plain("Ce", "rare_earths"),
    plain("La", "rare_earths"),
    plain("Nd", "rare_earths"),
    plain("Pr", "rare_earths"),
    plain("Y", "rare_earths"),
];

/// Metals that no fire tarnishes. The facts name no oxides of theirs.
pub(super) const NOBLE: &[&str] = &["Au", "Pt", "Pd", "Rh", "Ir", "Os", "Ru"];

/// Goods that are plain compounds, by formula. For any other, a mineral or compound in the
/// facts that has the same key as a good is that good.
pub(super) const COMPOUNDS: &[(&str, &str)] = &[
    ("CaO", "lime"),
    ("S", "sulphur"),
    ("H2SO4", "sulphuric_acid"),
    ("Cl2", "chlorine_bleach"),
    ("H2", "hydrogen"),
    ("Na2CO3", "soda_potash"),
    ("K2CO3", "soda_potash"),
    ("NaCl", "salt"),
    ("SiO2", "quartz_sand"),
    ("CaCO3", "limestone"),
];

/// A fuel as a furnace meets it, by the kilogram. The numbers stand with the good (`burns`).
#[derive(Clone, Copy)]
pub(super) struct Fuel<'a> {
    pub good: &'a str,
    /// Megajoules in a kilogram.
    pub mj: f64,
    /// Carbon that is still there when the fuel reaches the ore, as a share.
    pub carbon: f64,
    pub ash: f64,
    pub sulphur: f64,
    /// The hottest that a good blast of cold air brings a charge with it.
    pub hot_c: f64,
}

/// Carbon and nothing else, which nobody sells: for asking what any fire could do.
pub(super) const PURE: Fuel<'static> = Fuel { good: "", mj: 32.8, carbon: 1.0, ash: 0.0, sulphur: 0.0, hot_c: 1900.0 };

/// Gases of a fire and a cell: formula, heat of forming (kJ a mole), entropy (J a mole and
/// degree). CRC Handbook of Chemistry and Physics, from memory.
pub(super) const GASES: &[(&str, f64, f64)] = &[
    ("O2", 0.0, 205.2),
    ("H2", 0.0, 130.7),
    ("N2", 0.0, 191.6),
    ("Cl2", 0.0, 223.1),
    ("F2", 0.0, 202.8),
    ("H2O", 241.8, 188.8),
    ("CO", 110.5, 197.7),
    ("CO2", 393.5, 213.8),
    ("SO2", 296.8, 248.2),
    ("SO3", 395.7, 256.8),
    ("HCl", 92.3, 186.9),
    ("HF", 273.3, 173.8),
];

/// Solids that a facts file may lack: formula, heat of forming, entropy, melting point in
/// °C. An entropy of nought is reckoned from the count of atoms. Graphite is here because
/// it holds far less disorder than the room it takes would say. Carbides decide what a
/// metal does with the carbon that freed it. CRC Handbook, from memory.
pub(super) const SOLIDS: &[(&str, f64, f64, f64)] = &[
    ("C", 0.0, 5.7, 3642.0),
    ("Na2O", 414.2, 75.1, 1132.0),
    ("K2O", 361.5, 102.0, 740.0),
    ("Li2O", 597.9, 37.6, 1438.0),
    ("Ag2O", 31.1, 121.3, 280.0),
    ("CaO", 634.9, 38.1, 2613.0),
    ("MgO", 601.6, 27.0, 2852.0),
    ("BaO", 548.0, 72.1, 1973.0),
    ("Al2O3", 1675.7, 50.9, 2054.0),
    ("SiO2", 910.7, 41.5, 1713.0),
    ("TiO2", 944.0, 50.6, 1843.0),
    ("Cr2O3", 1139.7, 81.2, 2435.0),
    ("MnO", 385.2, 59.7, 1840.0),
    ("Mn3O4", 1387.8, 155.6, 1567.0),
    ("FeO", 272.0, 60.8, 1377.0),
    ("Fe3O4", 1118.4, 146.4, 1597.0),
    ("Fe2O3", 824.2, 87.4, 1539.0),
    ("CoO", 237.9, 53.0, 1830.0),
    ("NiO", 239.7, 38.0, 1957.0),
    ("Cu2O", 168.6, 93.1, 1244.0),
    ("CuO", 157.3, 42.6, 1227.0),
    ("ZnO", 350.5, 43.7, 1974.0),
    ("SnO2", 577.6, 49.0, 1630.0),
    ("PbO", 217.3, 68.7, 888.0),
    ("Sb2O3", 708.8, 123.0, 656.0),
    ("As2O3", 656.9, 107.4, 312.0),
    ("Bi2O3", 573.9, 151.5, 817.0),
    ("WO3", 842.9, 75.9, 1473.0),
    ("CdO", 258.4, 54.8, 1559.0),
    ("P2O5", 1492.0, 114.4, 562.0),
    ("CaSiO3", 1634.9, 81.9, 1540.0),
    ("Fe2SiO4", 1479.9, 145.2, 1217.0),
    ("CaS", 482.4, 56.5, 2525.0),
    ("FeS", 101.0, 60.3, 1194.0),
    ("Ni3S2", 216.0, 133.9, 787.0),
    ("Cr2S3", 380.0, 0.0, 1350.0),
    ("MnS", 214.2, 78.2, 1610.0),
    ("CoS", 82.8, 0.0, 1180.0),
    ("CaCO3", 1207.6, 91.7, 900.0),
    ("Na2CO3", 1130.7, 135.0, 858.0),
    ("NaOH", 425.8, 64.4, 323.0),
    ("KOH", 424.6, 81.2, 406.0),
    ("Al4C3", 208.8, 89.0, 2150.0),
    ("SiC", 65.3, 16.6, 2730.0),
    ("TiC", 184.5, 24.2, 3067.0),
    ("Cr3C2", 80.8, 85.4, 1895.0),
    ("Mn3C", 4.6, 98.7, 1520.0),
    ("WC", 40.5, 32.4, 2785.0),
    ("Fe3C", -25.1, 104.6, 1227.0),
    ("CaC2", 59.8, 70.0, 2160.0),
    ("NbC", 138.9, 35.4, 3608.0),
    ("TaC", 144.1, 42.3, 3880.0),
    ("VC", 100.8, 28.3, 2810.0),
    ("ZrC", 196.6, 33.3, 3532.0),
];
