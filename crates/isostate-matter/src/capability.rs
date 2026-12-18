//! Know-how and capability: a set of known keys and a few limits (the hottest
//! furnace, the steam engine's efficiency, the deepest shaft and well). A row the
//! rules write names the keys it needs, the heat it takes and how deep it works; a
//! capability keeps the rows it allows. Stage 3 writes history's dates; here
//! capabilities are swept.

use std::collections::BTreeSet;

/// Every key the rules know, with a word on what it stands for and the year it came in our
/// history. Stage 3's run reads the year: `history::capability` knows each key from its year on (stage 2's
/// steps are stand-ins, and read no year).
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
    ("spring_pole", "a well drilled by a bit on a spring pole, kicked down by a man's leg", 1806),
    ("cable_tool", "a well drilled by heavy tools dropped on a rope, lifted by an engine", 1859),
    ("rotary", "a well drilled by a turning bit, its cuttings washed up by mud", 1901),
    // matter-1860-mend's (docs/designs/matter-fuels-1860.md at v0.6.0): oil and gas used by their dated ways.
    // A liquid fuel is burnt in a furnace or under a boiler as a spray from an atomising burner (rules::furnace_rows). The year is
    // the first such burner in regular, lasting service: Lenz's slit-sprinkler "was first used in 1870" on the Caspian and lower
    // Volga steamers (Hodgetts, Liquid Fuel for Mechanical and Industrial Purposes, 1890, ch. IV), and Spakovski's first sprinkler
    // worked in 1870 on the steamship Ivan (ch. VI). Earlier ones were trials, patents or soon abandoned: Adams's locomotives in
    // America 1863 (ch. V), Aydon's at South Lambeth 1866 (ch. VI), Kamenski's at Baku 1869 (ch. II)
    ("oil_burner", "a liquid fuel sprayed into a furnace by an atomising burner", 1870),
    // A gas well's gas carried to its users under pressure and let down through regulators: George Westinghouse, US patent 301,191,
    // "System for conveying and utilizing gas under pressure", 1 July 1884 (gas at high pressure leaks unseen and is explosive mixed
    // with air); the Haymaker well near Pittsburgh, 1878, burnt for a year and a half "with no way to cap the well and no pipeline"
    // (AOGHS, Pennsylvania natural gas), and gas was piped into Pittsburgh about 1884; the EIA's US series (Schurr and Netschert)
    // has no natural gas before 1885. Gas was burnt for heat at its own well before: a salt-block in the Kanawha Valley in 1842 and
    // Rogers and Burchfield's rolling mill at Leechburg in 1874 (Popular Science Monthly 38, 1890-91, p. 598). Those are a works on
    // its own well; a well row of matter stands for a region's gas drawn for any user, so it waits for the main
    ("gas_main", "natural gas carried from its wells under pressure and let down to its users through regulators", 1884),
    // matter-draught's: an engine that moves on road and field (data/draught.toml)
    ("traction_engine", "the steam traction engine on road and field, and ploughing by steam with a cable", 1859),
    // matter-warmth's: the hearths of a home, each from the year data/warmth.toml reads for it in Britain (tests/warmth.rs
    // holds the two equal); written only under p.era.warmth
    ("hearth_grate", "an iron grate in a home's fire, which burns coal", 1678),
    ("hearth_rumford", "Rumford's fireplace: a narrowed throat and splayed sides", 1796),
    ("hearth_range", "a closed kitchen range", 1799),
    ("hearth_stove", "a closed cast-iron stove in a home", 1838),
    ("hearth_central", "central heating: a boiler and radiators", 1855),
    ("hearth_gas_cooker", "a gas cooker", 1880),
    ("hearth_gas_fire", "a radiant gas fire", 1881),
    ("hearth_electric_cooker", "an electric cooker", 1905),
    ("hearth_electric_fire", "an electric fire", 1913),
    ("hearth_condensing", "a boiler of today, condensing its flue gas", 2005),
    // matter-coal-prep's: coal's ways of preparation, each from the year data/coalprep.toml reads for it (tests/coalprep.rs
    // holds the two equal); written only under p.era.coalprep
    ("picking_belt", "coal sized on shaking screens and picked on travelling belts", 1890),
    ("coal_jig", "coal washed in piston jigs (the Luhrig system)", 1870),
    ("coal_washery", "coal washed in a jig washery with elevators and conveyors", 1894),
    ("dense_medium", "coal parted from stone in a heavy liquid", 1938),
    ("coal_flotation", "coal's fines cleaned by froth flotation", 1946),
];

#[derive(Clone, Debug)]
pub struct Capability {
    pub name: String,
    /// the hottest a furnace may be, C: it stands for the best lining and the craft of the time
    pub hottest_c: f64,
    /// the steam engine's efficiency from heat to work (0 without `steam_engine`)
    pub engine_eff: f64,
    pub keys: BTreeSet<String>,
    /// the deepest a shaft may be worked, m, and the deepest a well may be drilled, m: infinite
    /// unless `p.era.reach` asks `reach.rs` for the era's (docs/designs/matter-era.md at v0.6.0)
    pub deepest_m: f64,
    pub deepest_well_m: f64,
    /// the deepest an open pit may be dug, m: infinite unless `p.era.reach` asks `reach.rs` (a pit is dug
    /// by earth-moving, not sunk, so its reach is its own: docs/designs/matter-depth.md at v0.6.0)
    pub deepest_pit_m: f64,
}

impl Capability {
    /// Everything known: every key, furnaces to 3000 C, a modern turbine's efficiency.
    pub fn all() -> Capability {
        Capability { name: "all".into(), hottest_c: 3000.0, engine_eff: 0.38, keys: KEYS.iter().map(|k| k.0.to_string()).collect(), deepest_m: f64::INFINITY,
            deepest_well_m: f64::INFINITY, deepest_pit_m: f64::INFINITY }
    }

    /// Nothing but charcoal, a bellows and the oldest crafts, at a given hottest furnace.
    pub fn ancient(hottest_c: f64) -> Capability {
        let keys = ["bellows", "fire_refining", "cupellation", "amalgamation"].iter().map(|s| s.to_string()).collect();
        Capability { name: format!("ancient {hottest_c:.0} C"), hottest_c, engine_eff: 0.0, keys, deepest_m: f64::INFINITY, deepest_well_m: f64::INFINITY,
            deepest_pit_m: f64::INFINITY }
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
            && req.depth_m <= self.deepest(req.dug) + 1e-9
    }

    /// The deepest a row dug in this way may work, m.
    pub fn deepest(&self, dug: Dug) -> f64 {
        match dug {
            Dug::Well => self.deepest_well_m,
            Dug::Pit => self.deepest_pit_m,
            Dug::Surface | Dug::Shaft => self.deepest_m,
        }
    }
}

/// How a row reaches its depth. A well is drilled and a shaft is sunk, and the era limits each to a
/// depth of its own (`Capability::deepest_m` and `deepest_well_m`), so `Req.depth_m` alone cannot tell
/// them apart: this is the least more that can. A pit has a reach of its own (`Capability::deepest_pit_m`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Dug {
    /// not dug: every row but a mine's (its depth is nought)
    #[default]
    Surface,
    /// sunk: underground mines
    Shaft,
    /// dug open: open pits, quarries, placers and bogs
    Pit,
    /// drilled or bored: oil and gas wells and brines
    Well,
}

impl Dug {
    /// How a deposit worked by a method of `data/deposits.toml` is reached.
    pub fn of_method(method: &str) -> Dug {
        match method {
            "underground" => Dug::Shaft,
            "open_pit" | "quarry" | "placer" | "bog" => Dug::Pit,
            "well" | "brine" => Dug::Well,
            _ => Dug::Surface,
        }
    }
}

/// What a row needs: heat at a temperature, keys known, (for an engine's row) an engine at least this
/// efficient, and (for a mine's row) the depth it works at and how it reaches it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Req {
    pub t_c: f64,
    pub keys: Vec<&'static str>,
    pub engine: f64,
    /// the depth the row works at, m: nought at the surface
    pub depth_m: f64,
    pub dug: Dug,
}

impl Req {
    pub fn new(t_c: f64, keys: &[&'static str]) -> Req {
        Req { t_c, keys: keys.to_vec(), engine: 0.0, depth_m: 0.0, dug: Dug::Surface }
    }
}
