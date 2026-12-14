//! A world's settings: Earth's by default, each changeable by name from any
//! example's command line (`--set g=4.9`, `--set abundance.Cu=10`), and a world
//! may add elements, compounds, minerals and deposits from a file of its own
//! (`--world data/worlds/mithril.toml`).

use std::collections::BTreeMap;

#[derive(Clone, Debug)]
pub struct World {
    /// gravity at the surface, m/s2
    pub g: f64,
    /// the air's density at the surface, kg/m3
    pub air_density: f64,
    /// the share of oxygen in the air by volume
    pub oxygen: f64,
    /// the world's land, km2
    pub land_km2: f64,
    /// the years a deposit's endowment is spread over when the solvers ask for a year's capacity
    pub deposit_years: f64,
    /// each element's crustal abundance as a multiple of Earth's (absent is 1)
    pub abundance: BTreeMap<String, f64>,
    /// a mean wind speed at a mill's hub, m/s
    pub wind_m_s: f64,
    /// the surface temperature, C: the cold end of every engine and the start of every heating
    pub ambient_c: f64,
    /// the geothermal gradient, K a km: how fast the rock warms with depth, which a deep tunnel must cool (cover.rs)
    pub geothermal_k_km: f64,
    /// files of elements, compounds, minerals and deposits the world adds
    pub extras: Vec<String>,
}

impl Default for World {
    fn default() -> World {
        World {
            g: 9.81,
            air_density: 1.225,
            oxygen: 0.2095,
            land_km2: 1.49e8,
            deposit_years: 100.0,
            abundance: BTreeMap::new(),
            wind_m_s: 6.0,
            ambient_c: 15.0,
            geothermal_k_km: crate::cover::fig("gradient_k_km"),
            extras: Vec::new(),
        }
    }
}

impl World {
    pub fn abundance_factor(&self, sym: &str) -> f64 {
        *self.abundance.get(sym).unwrap_or(&1.0)
    }

    /// Set one setting by name: g, air_density, oxygen, land_km2, deposit_years, wind_m_s,
    /// ambient_c, or abundance.<symbol>.
    pub fn set(&mut self, name: &str, value: &str) -> Result<(), String> {
        let v: f64 = value.parse().map_err(|_| format!("{name}: {value} is not a number"))?;
        match name {
            "g" => self.g = v,
            "air_density" | "air" => self.air_density = v,
            "oxygen" => self.oxygen = v,
            "land_km2" => self.land_km2 = v,
            "deposit_years" => self.deposit_years = v,
            "wind_m_s" => self.wind_m_s = v,
            "ambient_c" => self.ambient_c = v,
            "geothermal_k_km" => self.geothermal_k_km = v,
            _ => {
                if let Some(sym) = name.strip_prefix("abundance.") {
                    self.abundance.insert(sym.to_string(), v);
                } else {
                    return Err(format!("no world setting {name}"));
                }
            }
        }
        Ok(())
    }

    /// Read `--set name=value` (any number of them) and `--world FILE` from a command line,
    /// returning the world and the arguments left over.
    pub fn from_args(args: &[String]) -> (World, Vec<String>) {
        let mut w = World::default();
        let mut rest = Vec::new();
        let mut i = 0;
        while i < args.len() {
            if args[i] == "--set" && i + 1 < args.len() {
                let (k, v) = args[i + 1].split_once('=').unwrap_or_else(|| panic!("--set wants name=value, not {}", args[i + 1]));
                w.set(k, v).unwrap_or_else(|e| panic!("{e}"));
                i += 2;
            } else if args[i] == "--world" && i + 1 < args.len() {
                w.extras.push(args[i + 1].clone());
                i += 2;
            } else {
                rest.push(args[i].clone());
                i += 1;
            }
        }
        (w, rest)
    }

    /// A line naming every setting that differs from Earth's.
    pub fn describe(&self) -> String {
        let e = World::default();
        let mut s = Vec::new();
        if self.g != e.g {
            s.push(format!("g={}", self.g));
        }
        if self.air_density != e.air_density {
            s.push(format!("air_density={}", self.air_density));
        }
        if self.oxygen != e.oxygen {
            s.push(format!("oxygen={}", self.oxygen));
        }
        for (k, v) in &self.abundance {
            s.push(format!("abundance.{k}={v}"));
        }
        for x in &self.extras {
            s.push(format!("world {x}"));
        }
        if s.is_empty() { "Earth".into() } else { s.join(" ") }
    }
}
