//! Know-how and capability: a set of known keys and a few limits (the hottest
//! furnace, the steam engine's efficiency). A row the rules write names the keys
//! it needs and the heat it takes; a capability keeps the rows it allows. Stage 3
//! writes history's dates; here capabilities are swept.

use std::collections::BTreeSet;

/// Every key the rules know, with a word on what it stands for and the year it came in our
/// history (for the reader only: nothing reads the year).
pub const KEYS: &[(&str, &str, i32)] = &[
    ("bellows", "a forced draught of cold air", -3000),
    ("fire_refining", "oxidising the base metals out of a molten metal", -3000),
    ("cupellation", "separating silver and gold from lead on a bone-ash hearth", -2500),
    ("amalgamation", "gathering gold and silver in mercury", -500),
    ("acids", "sulfuric, nitric and hydrochloric acids made and handled", 1300),
    ("coking", "coal baked to coke", 1709),
    ("steam_engine", "heat into work", 1712),
    ("condenser", "a closed retort and condenser for a metal that boils off", 1740),
    ("alkali", "soda made from salt (the Leblanc process)", 1791),
    ("hot_blast", "the air blown into a furnace heated first", 1828),
    ("fractional_crystallisation", "separating like salts by crystallising them over and again", 1840),
    ("parkes", "silver taken from lead with zinc", 1850),
    ("metallothermy", "one metal freed from its salt by a more reactive one", 1854),
    ("refinery", "crude oil distilled into its fractions", 1859),
    ("pgm_refining", "the platinum metals separated from one another", 1803),
    ("solvay", "soda made from salt with ammonia", 1864),
    ("converter", "air blown through molten iron or matte", 1856),
    ("magnetic_separation", "magnets that pull a mineral from its gangue", 1880),
    ("electricity", "generators, and electrolysis on a works' scale", 1870),
    ("turbine", "the steam turbine and the water turbine", 1884),
    ("cyanide", "gold and silver leached with cyanide", 1887),
    ("bayer", "pure alumina from bauxite (the Bayer process)", 1888),
    ("cryogenics", "air liquefied and separated", 1895),
    ("contact_acid", "sulfuric acid by the contact process", 1875),
    ("chlorination", "oxides turned to chlorides with chlorine and carbon", 1900),
    ("hydrogen_reduction", "metals reduced from oxides with hydrogen", 1900),
    ("flotation", "froth flotation of finely ground ore", 1905),
    ("haber", "ammonia from nitrogen and hydrogen (Haber and Bosch)", 1913),
    ("kroll", "reactive metals reduced under argon (the Kroll process)", 1940),
    ("solvent_extraction", "like metals separated between two liquids in many stages", 1950),
];

#[derive(Clone, Debug)]
pub struct Capability {
    pub name: String,
    /// the hottest a furnace may be, C: it stands for the best lining and the craft of the time
    pub hottest_c: f64,
    /// the steam engine's efficiency from heat to work (0 without `steam_engine`)
    pub engine_eff: f64,
    pub keys: BTreeSet<String>,
}

impl Capability {
    /// Everything known: every key, furnaces to 3000 C, a modern turbine's efficiency.
    pub fn all() -> Capability {
        Capability { name: "all".into(), hottest_c: 3000.0, engine_eff: 0.38, keys: KEYS.iter().map(|k| k.0.to_string()).collect() }
    }

    /// Nothing but charcoal, a bellows and the oldest crafts, at a given hottest furnace.
    pub fn ancient(hottest_c: f64) -> Capability {
        let keys = ["bellows", "fire_refining", "cupellation", "amalgamation"].iter().map(|s| s.to_string()).collect();
        Capability { name: format!("ancient {hottest_c:.0} C"), hottest_c, engine_eff: 0.0, keys }
    }

    pub fn has(&self, k: &str) -> bool {
        self.keys.contains(k)
    }

    pub fn with(mut self, k: &str) -> Capability {
        assert!(KEYS.iter().any(|x| x.0 == k), "no key {k}");
        self.keys.insert(k.to_string());
        if k == "steam_engine" && self.engine_eff == 0.0 {
            self.engine_eff = 0.03;
        }
        self
    }

    pub fn without(mut self, k: &str) -> Capability {
        self.keys.remove(k);
        if k == "steam_engine" {
            self.engine_eff = 0.0;
        }
        self
    }

    pub fn named(mut self, n: &str) -> Capability {
        self.name = n.to_string();
        self
    }

    /// A row's requirements met?
    pub fn allows(&self, req: &Req) -> bool {
        req.t_c <= self.hottest_c + 1e-9 && req.keys.iter().all(|k| self.has(k)) && (req.engine == 0.0 || self.engine_eff + 1e-12 >= req.engine)
    }
}

/// What a row needs: heat at a temperature, keys known, and (for an engine's row) an engine
/// at least this efficient.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Req {
    pub t_c: f64,
    pub keys: Vec<&'static str>,
    pub engine: f64,
}

impl Req {
    pub fn new(t_c: f64, keys: &[&'static str]) -> Req {
        Req { t_c, keys: keys.to_vec(), engine: 0.0 }
    }
}
