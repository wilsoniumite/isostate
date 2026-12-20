//! Materials beyond the pure elements: their properties and the rows that make
//! them, read from data/materials.toml (and from a world's file, which may add a
//! material: mithril). Steel by carbon is a model here, not a list.
//!
//! Stated choices:
//! - Factors of safety by family where a material names none (the design codes'
//!   partial factors rounded, and the older handbooks' for cast iron and masonry):
//!   metals 1.67, masonry 3, ceramics and glass 3 in crushing and 6 in tension,
//!   concrete 2.5, timber 2, cords and fibres 3, plastics and rubbers 2.5.
//! - The hours to shape and build a tonne in place, by family, before dividing by
//!   the material's workability: metal 25 (cut, rivet or weld, erect), masonry 12
//!   (a bricklayer and his labourer), concrete 5 (formwork and placing), timber 30,
//!   ceramics and refractories 15, glass 20, fibres, leather, paper, rubber and
//!   plastics 20, semiconductors 50, magnets 30, binders 2 (they are mixed, not
//!   built).
//! - A pure metal's properties from data/elements.csv: its yield half its annealed
//!   tensile strength; its highest service temperature 0.4 of its melting point in
//!   kelvin (where creep begins); its resistance to corrosion 0.55 + 0.35 x its
//!   electrode potential in volts, clamped to 0.1..1, and 0.85 for the metals that
//!   cover themselves with a skin of oxide (aluminium, titanium, chromium, nickel);
//!   its workability 1 - hardness / 4,000 MPa, clamped to 0.1..1.

use serde::Deserialize;

use crate::capability::Req;
use crate::energy;
use crate::menu::{Good, Kind};
use crate::principles::{key, Ctx};

#[derive(Clone, Debug, Default, Deserialize)]
pub struct RouteSpec {
    pub name: String,
    #[serde(default)]
    pub t_c: f64,
    #[serde(default)]
    pub heat_mj: f64,
    #[serde(default)]
    pub work_mj: f64,
    #[serde(default)]
    pub elec_mj: f64,
    #[serde(default)]
    pub ops: f64,
    /// hours of labour a kilogram of the material, written from a source where the ops' measure (a
    /// mechanised works of about 1900) does not stand for the work: none where nought
    #[serde(default)]
    pub hours_kg: f64,
    #[serde(default)]
    pub keys: Vec<String>,
    #[serde(default)]
    pub from: Vec<(String, String)>,
    #[serde(default)]
    pub extra: Vec<(String, f64)>,
    #[serde(default)]
    pub src: String,
    #[serde(default)]
    pub note: String,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct MatSpec {
    pub key: String,
    pub name: String,
    pub family: String,
    #[serde(default)]
    pub pure: Option<String>,
    #[serde(default)]
    pub density: Option<f64>,
    #[serde(default)]
    pub comp_mpa: Option<f64>,
    #[serde(default)]
    pub tens_mpa: Option<f64>,
    #[serde(default)]
    pub bend_mpa: Option<f64>,
    #[serde(default)]
    pub young_gpa: Option<f64>,
    #[serde(default)]
    pub resist: Option<f64>,
    #[serde(default)]
    pub cond: Option<f64>,
    #[serde(default)]
    pub t_max_c: Option<f64>,
    #[serde(default)]
    pub corrosion: Option<f64>,
    #[serde(default)]
    pub hv_mpa: Option<f64>,
    #[serde(default)]
    pub work: Option<f64>,
    #[serde(default)]
    pub sf_c: Option<f64>,
    #[serde(default)]
    pub sf_t: Option<f64>,
    #[serde(default)]
    pub fibre_mpa: f64,
    #[serde(default)]
    pub bh_kj_m3: f64,
    #[serde(default)]
    pub purity: f64,
    #[serde(default)]
    pub src: String,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub comp: Vec<(String, f64)>,
    #[serde(default)]
    pub mix: Vec<(String, f64)>,
    /// Making and placing one cubic metre of the mix, in worker-hours.
    pub mix_h_m3: Option<f64>,
    #[serde(default)]
    pub made: String,
    #[serde(default)]
    pub keys: Vec<String>,
    #[serde(default)]
    pub route: Vec<RouteSpec>,
}

#[derive(Deserialize)]
struct SteelSpec {
    carbon: Vec<f64>,
}

#[derive(Deserialize, Default)]
struct File {
    #[serde(default)]
    material: Vec<MatSpec>,
    #[serde(default)]
    steel: Vec<SteelSpec>,
}

/// A material: its good and its properties, all in SI but strengths in MPa.
#[derive(Clone, Debug)]
pub struct Mat {
    pub key: String,
    pub name: String,
    pub family: String,
    pub good: usize,
    /// kg/m3
    pub rho: f64,
    /// characteristic strengths, MPa: crushing, tension, bending
    pub comp: f64,
    pub tens: f64,
    pub bend: f64,
    /// GPa
    pub young: f64,
    /// ohm m (1e12 for an insulator)
    pub resist: f64,
    /// W/(m K)
    pub cond: f64,
    pub t_max: f64,
    pub corrosion: f64,
    /// MPa
    pub hv: f64,
    pub work: f64,
    pub sf_c: f64,
    pub sf_t: f64,
    pub fibre: f64,
    pub bh: f64,
    pub purity: f64,
    pub pure: Option<usize>,
    pub keys: Vec<&'static str>,
    pub src: String,
    pub spec: MatSpec,
}

impl Mat {
    /// Design strength in compression, Pa.
    pub fn sc(&self) -> f64 {
        self.comp / self.sf_c * 1e6
    }
    /// Design strength in tension, Pa.
    pub fn st(&self) -> f64 {
        self.tens / self.sf_t * 1e6
    }
    /// Design strength in bending, Pa: the lesser of its bending (or tensile) and crushing strengths.
    pub fn sb(&self) -> f64 {
        (self.bend / self.sf_t).min(self.comp / self.sf_c) * 1e6
    }
    /// E, Pa.
    pub fn e(&self) -> f64 {
        self.young * 1e9
    }
    /// A share of the design strength left at a temperature: 1 at the surface, falling as the square to
    /// nothing at the highest service temperature (stated: the shape of the metals handbook's curves of
    /// strength against temperature, without their detail).
    pub fn at_temp(&self, t_c: f64) -> f64 {
        if t_c >= self.t_max {
            return 0.0;
        }
        let x = ((t_c - 20.0) / (self.t_max - 20.0)).max(0.0);
        1.0 - x * x
    }
    /// Design strength of a member in compression, Pa: the crushing strength, or less where the member
    /// would buckle first. Members are proportioned, not prismatic sticks: a metal or timber member is a
    /// lattice or a box of slenderness 60 at most, a masonry or concrete one solid of slenderness 40 (a
    /// pier a twelfth as thick as it is tall), so Euler's stress pi^2 E / slenderness^2, with a further 1.5,
    /// bounds it. What is left of buckling is a ceiling on the stress, not an area that grows with height.
    pub fn sc_member(&self) -> f64 {
        let lam: f64 = if matches!(self.family.as_str(), "metal" | "wood") { 60.0 } else { 40.0 };
        let e = if self.family == "concrete" { 0.5 * self.e() } else { self.e() };
        self.sc().min(std::f64::consts::PI.powi(2) * e / (lam * lam * 1.5))
    }
    /// How many times a structure built for a century must renew this material: timber rots (softwood
    /// lasts 40 years in the weather, hardwood 80), everything else is taken to last the century kept up.
    pub fn renewals(&self) -> f64 {
        if self.family != "wood" {
            return 1.0;
        }
        (100.0_f64 / if self.rho < 600.0 { 40.0 } else { 80.0 }).max(1.0)
    }
    /// The largest stick of this timber to be had squared (data/timber.toml); None for a material that is not
    /// timber, or a timber the file does not list.
    pub fn stick(&self) -> Option<&'static Stick> {
        if self.family != "wood" {
            return None;
        }
        timber().stick.iter().find(|s| s.material == self.key)
    }
    /// The splices in a timber member `h` m tall: one wherever it is longer than one stick.
    pub fn splices(&self, h: f64) -> f64 {
        self.stick().map(|s| ((h / s.length_m).ceil() - 1.0).max(0.0)).unwrap_or(0.0)
    }
    /// What the splices of a timber member `h` m tall add for each kilogram of its timber: the timber the
    /// scarfs overlap (kg; each scarf `scarf_depths` depths of the stick long), and the iron of their straps and
    /// bolts (m3: the caller weighs it at the iron's density). Nothing for a member that needs no splice. A
    /// member is taken as made of the largest sticks, so a smaller member's splices are in proportion.
    pub fn splice_shares(&self, h: f64) -> (f64, f64) {
        let Some(s) = self.stick() else { return (0.0, 0.0) };
        let n = self.splices(h);
        if n <= 0.0 {
            return (0.0, 0.0);
        }
        let t = &timber().splice;
        let scarf = t.scarf_depths * s.side_m;
        let iron_m3 = t.straps * t.strap_thick_m * t.strap_wide_m * t.strap_scarfs * scarf + t.bolts * std::f64::consts::PI / 4.0 * t.bolt_dia_m.powi(2) * s.side_m;
        let stick_kg = self.rho * s.side_m * s.side_m * h;
        (n * scarf / h, n * iron_m3 / stick_kg)
    }
    /// The greatest pull, N, a splice of the largest stick passes: the share of the stick's design strength in
    /// tension its scarf passes, and its straps at the iron's design strength `iron_st` (Pa). A leg built of
    /// several sticks side by side passes its tension through one stick's splice: bolts across the sticks lose
    /// their hold as the timber shrinks (data/timber.toml). Infinite for a material that is not timber.
    pub fn splice_holds(&self, iron_st: f64) -> f64 {
        let Some(s) = self.stick() else { return f64::INFINITY };
        let t = &timber().splice;
        t.tension_share * self.st() * s.side_m * s.side_m + t.straps * t.strap_thick_m * t.strap_wide_m * iron_st
    }
    /// Whether a timber leg `h` m tall, pulled by `pull` N net of the load that holds it down, stands: a leg
    /// no longer than one stick has no splice and stands on the stick's own strength (the template sizes it);
    /// a longer one only while its splices hold.
    pub fn leg_stands(&self, h: f64, pull: f64, iron_st: f64) -> bool {
        self.splices(h) <= 0.0 || pull <= self.splice_holds(iron_st)
    }
    pub fn is_structural(&self) -> bool {
        matches!(self.family.as_str(), "metal" | "masonry" | "concrete" | "wood")
    }
    pub fn insulates(&self) -> bool {
        self.resist >= 1e8
    }
    /// The family's hours to shape and build a tonne in place (see the module's head).
    pub fn build_h_t(&self) -> f64 {
        match self.family.as_str() {
            "metal" => 25.0,
            "masonry" => 12.0,
            "concrete" => 5.0,
            "wood" => 30.0,
            "ceramic" | "refractory" => 15.0,
            "glass" => 20.0,
            "semiconductor" => 50.0,
            "magnet" => 30.0,
            "binder" => 2.0,
            _ => 20.0,
        }
    }
}

/// The splice that joins two sticks of timber end to end (data/timber.toml, each number with its source).
#[derive(Clone, Debug, Deserialize)]
pub struct Splice {
    /// the scarf's length in depths of the stick
    pub scarf_depths: f64,
    /// the share of a whole stick's strength in tension the scarf's timber passes
    pub tension_share: f64,
    pub straps: f64,
    pub strap_thick_m: f64,
    pub strap_wide_m: f64,
    /// a strap's length in scarfs
    pub strap_scarfs: f64,
    pub bolt_dia_m: f64,
    pub bolts: f64,
    /// the material key of the straps' and bolts' iron
    pub iron: String,
}

/// The largest stick of a timber to be had squared: its side and length, m.
#[derive(Clone, Debug, Deserialize)]
pub struct Stick {
    pub material: String,
    pub side_m: f64,
    pub length_m: f64,
}

/// What the file gives as a ruler, never as a limit: the tallest timber trestle built, m.
#[derive(Clone, Debug, Deserialize)]
pub struct TimberRuler {
    pub tallest_trestle_m: f64,
}

/// A timber member's limits, data/timber.toml.
#[derive(Clone, Debug, Deserialize)]
pub struct Timber {
    pub splice: Splice,
    pub stick: Vec<Stick>,
    pub ruler: TimberRuler,
}

/// data/timber.toml, read once.
pub fn timber() -> &'static Timber {
    static T: std::sync::OnceLock<Timber> = std::sync::OnceLock::new();
    T.get_or_init(|| toml::from_str(include_str!("../data/timber.toml")).unwrap_or_else(|e| panic!("timber.toml: {e}")))
}

fn family_sf(f: &str) -> (f64, f64) {
    match f {
        "metal" => (1.67, 1.67),
        "masonry" => (3.0, 3.0),
        "ceramic" | "glass" | "refractory" | "semiconductor" | "magnet" => (3.0, 6.0),
        "concrete" => (2.5, 2.5),
        "wood" => (2.0, 2.0),
        "fibre" | "leather" | "paper" => (3.0, 3.0),
        _ => (2.5, 2.5),
    }
}

/// Steel by carbon, the model (data/materials.toml's head): yield and hardness rise with carbon,
/// workability falls. c is per cent by mass.
pub fn steel_by_carbon(c: f64) -> MatSpec {
    let key = format!("steel_{:03.0}", c * 100.0);
    let mut s = MatSpec {
        key: key.clone(),
        name: format!("steel, {c}% carbon"),
        family: "metal".into(),
        density: Some(7850.0),
        comp_mpa: Some(180.0 + 420.0 * c),
        tens_mpa: Some(180.0 + 420.0 * c),
        young_gpa: Some(210.0),
        resist: Some(1.4e-7 + 1.5e-7 * c),
        cond: Some(55.0 - 15.0 * c),
        t_max_c: Some(450.0),
        corrosion: Some(0.3),
        hv_mpa: Some(1000.0 + 2200.0 * c),
        work: Some((0.85 - 0.45 * c).max(0.2)),
        src: "H;~".into(),
        note: "the model of steel by carbon (materials.rs)".into(),
        comp: vec![("Fe".into(), 1.0 - c / 100.0), ("C".into(), c / 100.0)],
        ..Default::default()
    };
    let r = |name: &str, t_c: f64, heat: f64, elec: f64, ops: f64, keys: &[&str], from: &[(&str, &str)], extra: &[(&str, f64)]| RouteSpec {
        name: name.into(),
        t_c,
        heat_mj: heat,
        elec_mj: elec,
        ops,
        keys: keys.iter().map(|k| k.to_string()).collect(),
        from: from.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect(),
        extra: extra.iter().map(|(a, b)| (a.to_string(), *b)).collect(),
        src: "Q;B".into(),
        ..Default::default()
    };
    s.route = vec![
        // cementation alone: bars of wrought iron packed in charcoal at 1000 C for a week, never melted
        // (blister and shear steel, the tool steel before the crucible); about two tonnes of coal a tonne
        r("cementation (blister steel)", 1000.0, 60.0, 0.0, 20.0, &[], &[("mat:wrought_iron", "Fe"), ("el:C", "C")], &[]),
        // cementation then the crucible: bars of wrought iron baked in charcoal for a week, then melted;
        // about three tonnes of coke a tonne of steel
        r("cementation and crucible", 1600.0, 80.0, 0.0, 16.0, &["crucible"], &[("mat:wrought_iron", "Fe"), ("el:C", "C")], &[]),
        // the Bessemer converter: air through molten pig iron, no fuel; the blast's work counted as work
        r("Bessemer converter", 1600.0, 0.0, 0.0, 3.0, &["converter"], &[("mat:cast_iron", "Fe")], &[("air", 0.35), ("work", 0.15)]),
        // the open hearth: pig and scrap melted with regenerated gas
        r("open hearth", 1700.0, 4.0, 0.0, 4.0, &["open_hearth"], &[("mat:cast_iron", "Fe")], &[("air", 0.35)]),
        // the basic oxygen furnace: pure oxygen blown through pig, no fuel
        r("basic oxygen furnace", 1650.0, 0.0, 0.0, 2.0, &["bof", "cryogenics"], &[("mat:cast_iron", "Fe")], &[("el:O", 0.07)]),
        // the electric arc on iron (scrap stands in as the element) and carbon: 450 kWh a tonne
        r("electric arc", 1600.0, 0.0, 1.6, 3.0, &["arc_steel", "electricity"], &[("el:Fe", "Fe"), ("el:C", "C")], &[]),
    ];
    s
}

fn read_file(text: &str) -> File {
    toml::from_str(text).unwrap_or_else(|e| panic!("materials: {e}"))
}

/// Every material's good, with its atoms and properties; no rows yet (write_routes and the code that
/// grows things write them).
pub fn write(c: &mut Ctx) {
    let d = c.d();
    let mut specs: Vec<MatSpec> = Vec::new();
    let base = read_file(include_str!("../data/materials.toml"));
    for st in &base.steel {
        for &cc in &st.carbon {
            specs.push(steel_by_carbon(cc));
        }
    }
    specs.extend(base.material);
    for f in &d.world.extras {
        let text = std::fs::read_to_string(f).unwrap_or_else(|e| panic!("{f}: {e}"));
        specs.extend(read_file(&text).material);
    }
    for s in specs {
        add_material(c, s);
    }
}

/// Add one material from its spec (its good and its properties).
pub fn add_material(c: &mut Ctx, s: MatSpec) -> Option<usize> {
    let d = c.d();
    let el = &d.el;
    let (sf_c, sf_t) = family_sf(&s.family);
    let pure = s.pure.as_ref().and_then(|sym| el.by_sym.get(sym).copied());
    if s.pure.is_some() && pure.is_none() {
        return None;
    }
    // atoms a kilogram
    let mut atoms = vec![0.0; el.n()];
    let good;
    if let Some(e) = pure {
        good = c.b.element(e);
        atoms[e] = 1000.0 / el.list[e].mass;
    } else {
        if !s.comp.is_empty() {
            for (f, w) in &s.comp {
                let a = crate::formula::parse(f, el).unwrap_or_else(|e| panic!("material {}: {e}", s.key));
                let mk = crate::formula::molar_kg(&a, el);
                for (x, y) in atoms.iter_mut().zip(&a) {
                    *x += w / mk * y;
                }
            }
        } else {
            for (gk, kg) in &s.mix {
                let Some(g) = c.good(gk) else {
                    c.p.failed.push(format!("material {}: no good {gk}", s.key));
                    return None;
                };
                for (x, y) in atoms.iter_mut().zip(&c.b.m.goods[g].atoms) {
                    *x += kg * y;
                }
            }
        }
        let (g, _) = c.b.m.add_good(format!("mat:{}", s.key), Good { name: s.name.clone(), kind: Kind::Mix(vec![]), atoms: atoms.clone() });
        good = g;
    }
    // properties: given, else the pure element's, else nothing
    let ee = pure.map(|e| &el.list[e]);
    let rho = s.density.or(ee.map(|e| e.density * 1000.0)).unwrap_or(1000.0);
    let tens = s.tens_mpa.or(ee.and_then(|e| e.uts_mpa).map(|u| 0.5 * u)).unwrap_or(0.0);
    let comp = s.comp_mpa.unwrap_or(if pure.is_some() { tens } else { 0.0 });
    let hv = s.hv_mpa.or(ee.and_then(|e| e.vickers_mpa.or(e.mohs.map(|m| 32.0 * m * m * m)))).unwrap_or(500.0);
    let resist = s.resist.or(ee.and_then(|e| e.resistivity).map(|r| r * 1e-9)).unwrap_or(1e12);
    let t_max = s.t_max_c.or(ee.and_then(|e| e.melt_c).map(|m| 0.4 * (m + 273.15) - 273.15)).unwrap_or(100.0);
    let corrosion = s.corrosion.unwrap_or_else(|| match ee {
        Some(e) if ["Al", "Ti", "Cr", "Ni"].contains(&e.sym.as_str()) => 0.85,
        Some(e) => (0.55 + 0.35 * d.e0.get(&el.idx(&e.sym)).copied().unwrap_or(0.0)).clamp(0.1, 1.0),
        None => 0.5,
    });
    let work = s.work.unwrap_or(if pure.is_some() { (1.0 - hv / 4000.0).clamp(0.1, 1.0) } else { 0.5 });
    let m = Mat {
        key: s.key.clone(),
        name: s.name.clone(),
        family: s.family.clone(),
        good,
        rho,
        comp,
        tens,
        bend: s.bend_mpa.unwrap_or(tens),
        young: s.young_gpa.or(ee.and_then(|e| e.young_gpa)).unwrap_or(1.0),
        resist,
        cond: s.cond.or(ee.and_then(|e| e.conductivity)).unwrap_or(1.0),
        t_max,
        corrosion,
        hv,
        work,
        sf_c: s.sf_c.unwrap_or(sf_c),
        sf_t: s.sf_t.unwrap_or(sf_t),
        fibre: s.fibre_mpa,
        bh: s.bh_kj_m3,
        purity: s.purity,
        pure,
        keys: s.keys.iter().map(|k| key(k)).collect(),
        src: s.src.clone(),
        spec: s,
    };
    let i = c.p.mats.len();
    c.p.mat_index.insert(m.key.clone(), i);
    c.p.mat_of_good.insert(good, i);
    c.p.mats.push(m);
    Some(i)
}

/// The rows that make each material, from its routes (and the mixing row of a mixed material).
pub fn write_routes(c: &mut Ctx) {
    let n = c.p.mats.len();
    for mi in 0..n {
        let m = c.p.mats[mi].clone();
        if m.pure.is_some() || m.spec.made == "code" {
            continue;
        }
        if !m.spec.mix.is_empty() {
            let mut ins = Vec::new();
            for (gk, kg) in &m.spec.mix {
                let Some(g) = c.good(gk) else { continue };
                ins.push((g, *kg));
            }
            let (mut l, p) = crate::rules::Builder::hours(1.0, 1.0);
            // Mix rows make a kilogram. A mason's return by volume says nothing about plant hours.
            if let Some(hours) = m.spec.mix_h_m3 {
                l = hours / m.rho;
                assert!(l.is_finite() && l > 0.0, "{}: check mix_h_m3 and density", m.key);
            }
            c.make("material", format!("mix {}", m.name), ins, vec![(m.good, 1.0)], (l, p), vec![], Req { t_c: 0.0, keys: m.keys.clone(), engine: 0.0, ..Req::default() }, Some(mi));
            continue;
        }
        for r in m.spec.route.clone() {
            write_route(c, mi, &r);
        }
    }
}

/// The inputs that supply a want of atoms (moles) from goods each named with the element it supplies,
/// in order: each good is taken in the amount that supplies what is still wanted of its element, and
/// what it brings beyond is the row's waste. Err names the elements nothing supplies.
pub fn supply(c: &Ctx, want: &[f64], from: &[(usize, usize)]) -> Result<Vec<(usize, f64)>, String> {
    let mut need = want.to_vec();
    let mut ins: Vec<(usize, f64)> = Vec::new();
    for &(g, e) in from {
        let per = c.b.m.goods[g].atoms.get(e).copied().unwrap_or(0.0);
        if per <= 0.0 {
            return Err(format!("{} holds no {}", c.b.m.goods[g].name, c.d().el.list[e].sym));
        }
        let kg = need[e].max(0.0) / per;
        if kg <= 0.0 {
            continue;
        }
        for (x, y) in need.iter_mut().zip(&c.b.m.goods[g].atoms) {
            *x -= kg * y;
        }
        ins.push((g, kg));
    }
    let short: Vec<String> = need.iter().enumerate().filter(|(e, x)| **x > 1e-9 * want[*e].abs().max(1.0)).map(|(e, _)| c.d().el.list[e].sym.clone()).collect();
    if short.is_empty() { Ok(ins) } else { Err(format!("nothing supplies {}", short.join(" "))) }
}

/// One route of one material: the goods that supply its elements in order, the extras, heat at its
/// band (and the furnace's lining above 1000 C), work and electricity, hours, keys.
pub fn write_route(c: &mut Ctx, mi: usize, r: &RouteSpec) -> Option<usize> {
    let m = c.p.mats[mi].clone();
    let want = c.b.m.goods[m.good].atoms.clone();
    let mut from = Vec::new();
    for (gk, sym) in &r.from {
        let Some(g) = c.good(gk) else {
            c.p.failed.push(format!("material {} by {}: no good {gk}", m.key, r.name));
            return None;
        };
        let Some(&e) = c.d().el.by_sym.get(sym) else {
            c.p.failed.push(format!("material {} by {}: no element {sym}", m.key, r.name));
            return None;
        };
        from.push((g, e));
    }
    let mut ins = match supply(c, &want, &from) {
        Ok(v) => v,
        Err(e) => {
            c.p.failed.push(format!("material {} by {}: {e}", m.key, r.name));
            return None;
        }
    };
    for (gk, kg) in &r.extra {
        let Some(g) = c.good(gk) else {
            c.p.failed.push(format!("material {} by {}: no good {gk}", m.key, r.name));
            return None;
        };
        ins.push((g, *kg));
    }
    let charge: f64 = ins.iter().filter(|x| !c.b.m.goods[x.0].atoms.is_empty()).map(|x| x.1).sum::<f64>().max(1.0);
    if r.heat_mj > 0.0 {
        let band = energy::band_for(r.t_c.max(200.0))?;
        let h = c.b.heat(band);
        ins.push((h, r.heat_mj));
    }
    if r.t_c > 1000.0 {
        if let Some(f) = crate::machines::furnace_good(c, r.t_c) {
            ins.push((f, charge / 1000.0));
        }
    }
    if r.work_mj > 0.0 {
        let w = c.b.work();
        ins.push((w, r.work_mj));
    }
    if r.elec_mj > 0.0 {
        let e = c.b.elec();
        ins.push((e, r.elec_mj));
    }
    let (l, p) = crate::rules::Builder::hours(r.ops, charge);
    let l = if r.hours_kg > 0.0 { r.hours_kg } else { l };
    let mut keys: Vec<&'static str> = r.keys.iter().map(|k| key(k)).collect();
    keys.extend(m.keys.iter().copied());
    keys.sort();
    keys.dedup();
    c.make("material", format!("{} by {}", m.name, r.name), ins, vec![(m.good, 1.0)], (l, p), vec![], Req { t_c: r.t_c, keys, engine: 0.0, ..Req::default() }, Some(mi))
}
