//! Energy: fuels and their heating values, the flame each reaches by its blast,
//! the furnace's reach bounded by its lining, heat as goods at a temperature, and
//! work and electricity from engines, falling water and wind.
//!
//! Stated choices (each a round number, with the reason):
//! - Heat comes in bands of temperature, `BANDS` (C). A process at T takes heat
//!   from the first band at or above T; heat of a band may serve the band below.
//! - A furnace's flame: the adiabatic flame temperature of the fuel burnt with its
//!   blast, from the fuel's atoms, with mean heat capacities of the gases from 25 C
//!   to 2000 C (CO2 56, H2O 44, N2 34, O2 36, SO2 54, Ar 21 J/(mol K)), dissociation
//!   left out and so the flame capped at 3000 C; a furnace reaches 0.8 of the
//!   flame's rise above the surface (walls and openings), and no more than its
//!   lining stands.
//! - Of the heat a fuel gives, a furnace held at T delivers the share
//!   0.6 (T_reach - T) / (T_reach - T_ambient): the gas leaving at T carries the
//!   rest, so heat near a furnace's reach is dear, and past it impossible.
//! - Heating values: a listed compound or element's from its heat of combustion
//!   (to CO2, steam and SO2, the lower value); a coal's, a wood's or an oil's from
//!   Dulong's formula on its atoms, HHV = 33.8 C + 144.2 (H - O/8) + 9.4 S MJ/kg
//!   (mass fractions), less 2.442 MJ for each kg of water the burning leaves.

use crate::thermo::{Sp, Thermo, K0};
use crate::Data;

pub const BANDS: [u32; 13] = [200, 400, 600, 800, 1000, 1200, 1400, 1600, 1800, 2000, 2200, 2500, 3000];

/// The first band at or above a temperature, C; None past the last.
pub fn band_for(t_c: f64) -> Option<u32> {
    BANDS.iter().copied().find(|&b| b as f64 >= t_c - 1e-9)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Blast {
    /// a natural draught: half again the air the fuel needs
    Natural,
    /// bellows or blowing engines: 15 per cent more air than it needs
    Cold,
    /// the air heated to 800 C first by the furnace's own gas
    Hot,
    /// pure oxygen, 5 per cent more than it needs
    Oxygen,
}

impl Blast {
    pub const ALL: [Blast; 4] = [Blast::Natural, Blast::Cold, Blast::Hot, Blast::Oxygen];
    pub fn excess(self) -> f64 {
        match self {
            Blast::Natural => 1.6,
            Blast::Cold => 1.15,
            Blast::Hot => 1.1,
            Blast::Oxygen => 1.05,
        }
    }
    pub fn key(self) -> Option<&'static str> {
        match self {
            Blast::Natural => None,
            Blast::Cold => Some("bellows"),
            Blast::Hot => Some("hot_blast"),
            Blast::Oxygen => Some("cryogenics"),
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Blast::Natural => "natural draught",
            Blast::Cold => "cold blast",
            Blast::Hot => "hot blast",
            Blast::Oxygen => "oxygen",
        }
    }
}

/// Linings: (name, the hottest it stands in service, C, the key it needs). The service limit is
/// the refractory's melting point less a margin of 150 C (CRC: mullite of fireclay melts near
/// 1810 C, though fireclay brick softens under load from about 1600 C; magnesia 2852; graphite
/// does not melt and holds in a reducing arc to well past 2500).
pub const LININGS: [(&str, f64, Option<&str>); 3] =
    [("fireclay", 1600.0, None), ("magnesia and dolomite (basic)", 2000.0, Some("converter")), ("carbon and magnesia of the arc", 2800.0, Some("electricity"))];

/// A fuel's burning: per kg, the lower heating value (MJ), the moles of O2 it needs, and the moles
/// of each flue gas.
#[derive(Clone, Debug)]
pub struct Burn {
    pub lhv: f64,
    pub o2: f64,
    pub co2: f64,
    pub h2o: f64,
    pub so2: f64,
    pub n2: f64,
}

/// How a kilogram of a good with these atoms burns (C, H, O, N, S; anything else is ash).
pub fn burn(d: &Data, atoms: &[f64], lhv_from_thermo: Option<f64>) -> Burn {
    let i = |s: &str| d.el.idx(s);
    let (c, h, o, n, s) = (atoms[i("C")], atoms[i("H")], atoms[i("O")], atoms[i("N")], atoms[i("S")]);
    let o2 = (c + h / 4.0 + s - o / 2.0).max(0.0);
    let lhv = lhv_from_thermo.unwrap_or_else(|| {
        let w = |n: f64, sym: &str| n * d.el.get(sym).mass / 1000.0;
        let hhv = 33.8 * w(c, "C") + 144.2 * (w(h, "H") - w(o, "O") / 8.0) + 9.4 * w(s, "S");
        hhv - 2.442 * (h / 2.0) * 0.018015
    });
    Burn { lhv, o2, co2: c, h2o: h / 2.0, so2: s, n2: n / 2.0 }
}

/// The lower heating value of a compound or an element from its heat of combustion, MJ/kg.
pub fn lhv_thermo(d: &Data, sp: Sp) -> Option<f64> {
    let th = Thermo { el: &d.el, cp: &d.cp };
    let atoms = th.atoms(sp);
    let i = |s: &str| d.el.idx(s);
    if atoms.iter().enumerate().any(|(k, a)| *a > 0.0 && !["C", "H", "O", "N", "S"].contains(&d.el.list[k].sym.as_str())) {
        return None;
    }
    let h_in = th.h(sp, 298.15);
    let h_out = atoms[i("C")] * d.cp.get("CO2").dhf + atoms[i("H")] / 2.0 * d.cp.get("H2O").dhf + atoms[i("S")] * d.cp.get("SO2").dhf;
    let kg = d.el.mass_kg(&atoms);
    let v = (h_in - h_out) / 1000.0 / kg;
    if v > 0.0 { Some(v) } else { None }
}

/// The hottest a furnace burning this fuel with this blast reaches, C, before its lining's limit.
pub fn flame_reach(d: &Data, b: &Burn, blast: Blast) -> f64 {
    let w = &d.world;
    let o2 = b.o2 * blast.excess();
    let (n2_air, ar_air) = if blast == Blast::Oxygen { (0.0, 0.0) } else { (o2 * (1.0 - w.oxygen - 0.0093) / w.oxygen, o2 * 0.0093 / w.oxygen) };
    let excess = o2 - b.o2;
    let cp = b.co2 * 56.0 + b.h2o * 44.0 + b.so2 * 54.0 + (b.n2 + n2_air) * 34.0 + excess * 36.0 + ar_air * 21.0;
    let preheat = if blast == Blast::Hot { (o2 + n2_air + ar_air) * 31.0 * 785.0 / 1e6 } else { 0.0 };
    if cp <= 0.0 || b.lhv <= 0.0 {
        return w.ambient_c;
    }
    let t_ad = (w.ambient_c + (b.lhv + preheat) * 1e6 / cp).min(3000.0);
    w.ambient_c + 0.8 * (t_ad - w.ambient_c)
}

/// The share of a fuel's heat a furnace that reaches `reach` delivers at `t`, C.
pub fn furnace_eff(reach: f64, t: f64, ambient: f64) -> f64 {
    if t >= reach { 0.0 } else { 0.6 * (reach - t) / (reach - ambient) }
}

/// Engines from heat to work: (efficiency, name, keys). A capability's `engine_eff` says which
/// it has (rows need an engine at least as good as theirs).
pub const ENGINES: [(f64, &str, &[&str]); 6] = [
    (0.01, "atmospheric engine", &["steam_engine"]),
    (0.03, "condensing engine", &["steam_engine"]),
    (0.08, "compound engine", &["steam_engine"]),
    (0.15, "triple-expansion engine", &["steam_engine"]),
    (0.25, "steam turbine", &["steam_engine", "turbine"]),
    (0.38, "modern steam turbine", &["steam_engine", "turbine"]),
];

/// Work from a tonne of water falling one metre, MJ: g x 1000 kg x 1 m / 1e6.
pub fn hydro_mj_per_unit(d: &Data) -> f64 {
    d.world.g * 1e-3
}

/// Work from a square metre swept by a mill's sails for a year, MJ: half the air's density times
/// the wind's speed cubed, times the share a rotor takes (stated per row), over a year.
pub fn wind_mj_per_m2_year(d: &Data) -> f64 {
    0.5 * d.world.air_density * d.world.wind_m_s.powi(3) * 3.156e7 / 1e6
}

/// The kelvin of a band.
pub fn band_k(b: u32) -> f64 {
    b as f64 + K0
}
