//! Stage 2s: the crust from the planet. Deposits are laid from the game's own
//! planet (`isostate-globe`): its column of rock under every place, the riches
//! the globe lays in it era by era, the place's history (what the crust went
//! through in each era, and the climate it sat in), today's climate and the
//! rivers. Each of stage 1's 64 deposit types gets a rule here that says where
//! it lies, how deep, and how strongly (an intensity from 0 to 1); nothing is
//! placed by hand.
//!
//! Two kinds of rule:
//!
//! - **The globe's nine riches, turned into ores with compositions.** Copper in
//!   an arc's granite is porphyry copper (chalcopyrite and bornite, with
//!   molybdenite and a trace of gold); iron in the old shields' gneiss is banded
//!   iron (haematite, magnetite, quartz); coal in the coal measures is a seam
//!   whose rank follows its age and what has folded and baked it since, with
//!   ironstone between the seams where the globe laid iron there; salt is a
//!   marine evaporite (halite, gypsum, potash) or an inland salt flat; lead and
//!   zinc in limestone are galena with its silver and sphalerite with its
//!   cadmium; tin is lodes in the belt's granite and placers below them; gold
//!   is lodes and placers.
//! - **Rules of this stage's own** for what the globe does not lay: bauxite and
//!   nickel laterite where a hot wet climate weathers aluminous or
//!   ultramafic rock (the ophiolites: ocean floor now on land); chromite and
//!   magnesite in the same ophiolites; nickel sulfide, native copper and
//!   titaniferous magnetite in the basalts of rifts and hotspots on a continent;
//!   the platinum reef where such basalt fed the oldest shields; uranium at the
//!   old unconformities and in red sandstone; the rare earths in a rift's
//!   carbonatite and in granite's clay under a wet tropical sky; lithium in a
//!   belt's pegmatites and in a young salt flat under a dry sky; phosphorite on
//!   a warm shelf; nitrate under a hyper-arid coast; peat on cold wet lowland;
//!   and the bulk rocks (limestone, dolomite, sand, fireclay) from the rock at
//!   the surface. Each rule is written in `lay` in a line or two.
//!
//! **How much.** A rule gives an intensity x for a depth range of a layer. The
//! metal a deposit holds is x × the rock's volume over the cell × 2.7 t/m³ × a
//! constant k of the type, the metal in a tonne of fully enriched rock. k is
//! calibrated once on planets 1 to 8 (`calibrate`, written into
//! `data/crust.toml`), so that over those eight planets each type holds the
//! share of its element's crust that stage 1's `deposits.toml` gives it: the
//! eight planets on average are stage 1's generic world, and each planet and
//! each place differs from that by its geology. The other planets are out of
//! the sample.
//!
//! **Abundance changes grade, not tonnage** (a decision of this stage, against
//! stage 1's generic rule, which did the reverse). A deposit forms by
//! concentrating its element from the rock round it; if that rock holds k
//! times as much, the ore is k times as rich, in the same body of rock. So an
//! element's abundance factor multiplies the grade of every deposit of its
//! types (capped where the valuable minerals would pass nine tenths of the
//! ore), and the tonnage of ore is set by the geology alone. Plentiful
//! mithril is then rich ore, and cheap.

use std::collections::HashMap;

use isostate_globe::climate::{Group, Koppen};
use isostate_globe::grid::V3;
use isostate_globe::noise::fbm;
use isostate_globe::rock::{ERODED, Fold, Layer, Rich, Rock};
use isostate_globe::wear::{Strat, Worn};
use isostate_globe::{Era, Kind, Planet, What};
use rayon::prelude::*;
use serde::Deserialize;

use crate::deposits::{DepositType, Ore, DEPTHS, GRADES};
use crate::Data;

/// The rock's density, t/m³, as stage 1's endowment rule takes it.
pub const RHO: f64 = 2.7;
/// The deepest a rule lays a deposit, m (the foot of stage 1's deepest band).
pub const DEEPEST_M: f64 = 6000.0;

/// The game's lowland, "arcshore": the six settings the core's `globeland::ARCSHORE` lays on the globe's
/// default settings, on in the game since 14 December 2026 (`GlobeParams::game()`). Matter does not
/// depend on the core, so they are copied here, and `tests/deposits.rs` reads the core's file to hold
/// the two copies the same.
pub const ARCSHORE: [(&str, &str); 6] = [
    ("arc_yield_km", "0.8"),
    ("arc_bump_m", "0"),
    ("rock.arc_km", "0.4"),
    ("wear.delta", "true"),
    ("ice.river_fill", "true"),
    ("ice.sawtooth", "true"),
];

/// The globe's settings for the land the game plays: the default with the lowland laid on it. The
/// crust's planets (`examples/crust_planets.rs`) are made with these, so that the constants k are
/// calibrated, and the played areas kept, on the planets the game plays.
pub fn game_land() -> isostate_globe::Settings {
    let mut s = isostate_globe::Settings::default();
    for (name, v) in ARCSHORE {
        s.set(name, v).unwrap_or_else(|e| panic!("arcshore: {e}"));
    }
    s
}

/// One layer under a place: its top and foot, m below today's surface, and the layer.
#[derive(Clone, Copy, Debug)]
pub struct Bed {
    pub top: f32,
    pub bot: f32,
    pub l: Layer,
}

/// What a rule reads at a place.
#[derive(Clone, Debug)]
pub struct Ctx {
    /// The layers below today's surface, the top first (after the rivers' wear).
    pub beds: Vec<Bed>,
    pub kind: Kind,
    /// When the crust was made, Myr after the planet's record began (negative: before it).
    pub born_myr: f32,
    /// The place's eras, the first first (the plates' record).
    pub past: Vec<Era>,
    pub koppen: Koppen,
    pub t_ann_c: f32,
    pub rain_mm: f32,
    /// Rain against the water the warmth would take up (the globe's aridity).
    pub aridity: f32,
    pub height_m: f32,
    /// How far the sea is, km.
    pub sea_km: f32,
    /// The loose cover the rivers, the ice and the wind laid, m.
    pub laid_m: f32,
    pub ever_ice: bool,
    /// Three numbers of noise from 0 to 1, read where the place is, each its own.
    pub noise: [f64; 3],
    /// Gold and tin brought down from upstream, 0 to 1 (the placers' source).
    pub placer: [f64; 2],
    /// The cell's area, km².
    pub area_km2: f64,
}

/// A deposit laid by a rule: a type of stage 1's (`Data::deposits`), a range of depth, m below the
/// surface, and an intensity from 0 to 1.
#[derive(Clone, Copy, Debug)]
pub struct Laid {
    pub ty: usize,
    pub top: f32,
    pub bot: f32,
    pub x: f64,
}

fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The deposit types by name, found once.
pub struct Types {
    pub by_name: HashMap<String, usize>,
}

impl Types {
    pub fn new(d: &Data) -> Types {
        Types { by_name: d.deposits.iter().enumerate().map(|(i, t)| (t.name.clone(), i)).collect() }
    }
    pub fn of(&self, name: &str) -> usize {
        *self.by_name.get(name).unwrap_or_else(|| panic!("no deposit type {name:?} in deposits.toml"))
    }
}

/// The surface's own thickness for deposits that lie on it (placers, laterites, peat, the salt
/// crusts), m: stated round numbers.
pub fn surface_thick_m(name: &str) -> Option<f32> {
    Some(match name {
        "gold placer" | "tin placer" => 5.0,
        "bauxite" => 8.0,
        "nickel laterite" => 15.0,
        "ion-adsorption clay" => 10.0,
        "peat bog" => 3.0,
        "nitrate caliche" => 3.0,
        "heavy mineral sands" => 10.0,
        "lithium brine" => 100.0,
        "borate lake beds" => 20.0,
        _ => return None,
    })
}

/// Every rule, for one place. `t` names the types.
pub fn lay(c: &Ctx, t: &Types) -> Vec<Laid> {
    let mut out: Vec<Laid> = Vec::new();
    let e = c.past.len();
    let [n0, n1, n2] = c.noise;
    let grp = c.koppen.group();
    let dry_now = grp == Group::B;
    let hot_wet = |c: &Ctx| -> f64 {
        // a laterite's climate: hot and wet, or humid subtropical and very wet
        let warm = smooth(18.0, 25.0, c.t_ann_c as f64);
        let wet = smooth(1100.0, 2200.0, c.rain_mm as f64);
        if matches!(grp, Group::A) || (grp == Group::C && c.t_ann_c > 16.0) { warm * wet } else { 0.0 }
    };
    let mut put = |name: &str, top: f32, bot: f32, x: f64| {
        if x > 1e-6 && bot > top {
            out.push(Laid { ty: t.of(name), top: top.max(0.0), bot, x: x.min(1.0) });
        }
    };
    let era_of = |l: &Layer| -> Option<&Era> { if l.era >= 1 { c.past.get(l.era as usize - 1) } else { None } };
    let any_rich = |r: Rich| c.beds.iter().any(|b| b.l.holds(r) > 0);
    let has_rock = |r: Rock| c.beds.iter().any(|b| b.l.rock == r);
    let old_shield = c.kind == Kind::Continent && c.born_myr < -1200.0;
    // collisions that baked the column after a layer was laid: the most crust one added, km
    let baked_after = |era: u8| -> f64 {
        c.past.iter().enumerate().filter(|(k, r)| *k + 1 > era as usize && r.what == What::Collision).map(|(_, r)| r.gain_qkm as f64 / 4.0).fold(0.0, f64::max)
    };
    let ophiolite = c.kind == Kind::Ocean && c.height_m > 0.0;
    for (i, b) in c.beds.iter().enumerate() {
        if b.top as f64 > DEEPEST_M {
            break;
        }
        let l = &b.l;
        let a = |r: Rich| l.holds(r) as f64 / 255.0;
        let above = if i > 0 { Some(c.beds[i - 1].l.rock) } else { None };
        let below = c.beds.get(i + 1).map(|x| x.l.rock);
        let (top, bot) = (b.top, b.bot.min(DEEPEST_M as f32));
        let era = era_of(l);
        let what = era.map(|r| r.what);
        // oil and gas, in whatever holds them
        put("oil field", top, bot, a(Rich::Oil));
        put("natural gas field", top, bot, a(Rich::Gas));
        match l.rock {
            Rock::Granite => {
                let (cu, au, sn) = (a(Rich::Copper), a(Rich::Gold), a(Rich::Tin));
                // an arc's granite with copper: porphyry copper with molybdenite and gold; on a
                // continent, far from the trench, the molybdenum porphyries and silver veins too
                put("porphyry copper", top, bot, cu);
                if c.kind == Kind::Continent {
                    put("molybdenum porphyry", top, bot, 0.3 * cu);
                    if n0 > 0.6 {
                        put("silver vein", top, bot, 0.4 * cu.max(au));
                    }
                }
                // gold in granite: orogenic lodes
                put("orogenic gold", top, bot, au);
                // a belt's tin granite: lodes of cassiterite, wolframite veins beside them, and
                // where the belt was thickened most, pegmatites of lithium, tantalum and beryl
                put("lode tin", top, bot, sn);
                put("tungsten vein", top, bot, 0.4 * sn);
                put("fluorspar vein", top, bot, 0.3 * sn);
                let gain = era.map_or(0.0, |r| r.gain_qkm as f64 / 4.0);
                if sn > 0.0 && gain >= 6.0 {
                    put("rare-metal pegmatite", top, bot, 0.4 * sn);
                    if n2 > 0.95 {
                        put("cryolite pegmatite", top, bot, 0.2 * sn);
                    }
                    if n1 > 0.93 {
                        put("thortveitite pegmatite", top, bot, 0.2 * sn);
                    }
                }
                // granite against limestone or marble: a skarn of scheelite
                let carbonate = |r: Option<Rock>| matches!(r, Some(Rock::Limestone | Rock::Marble | Rock::Chalk));
                if carbonate(above) || carbonate(below) {
                    let x = if sn > 0.0 { 0.5 * sn } else if n1 > 0.6 { 0.25 } else { 0.0 };
                    put("tungsten skarn", top, (top + 300.0).min(bot), x);
                }
                // a belt's granite cutting the old shield's gneiss: the arsenide veins of cobalt,
                // nickel and silver
                if what == Some(What::Collision) && old_shield && n2 > 0.8 {
                    put("cobalt, nickel, arsenide and silver veins", top, (top + 1000.0).min(bot), 0.4);
                }
                // granite at the surface under a hot wet sky: its clay holds the rare earths;
                // under any wet sky it weathers to kaolin
                if top < 30.0 {
                    let hw = hot_wet(c);
                    put("ion-adsorption clay", 0.0, surface_thick_m("ion-adsorption clay").unwrap(), 0.8 * hw);
                    if c.rain_mm > 800.0 {
                        put("fireclay and kaolin", 0.0, 30.0, 0.3 * smooth(800.0, 1600.0, c.rain_mm as f64));
                    }
                }
            }
            Rock::Andesite => {
                let (cu, au) = (a(Rich::Copper), a(Rich::Gold));
                // an arc's volcanic pile: massive sulfides of copper and zinc from its sea-floor
                // vents, epithermal gold and silver from its hot springs
                put("volcanogenic massive sulfide", top, bot, cu);
                put("epithermal gold and silver", top, bot, au.max(if n0 > 0.7 { 0.3 * cu } else { 0.0 }));
                // the young arcs' hot springs: cinnabar; a young arc's ash in a dry basin: beryllium
                let young = l.era as usize + 3 > e;
                if young && n1 > 0.8 {
                    put("mercury", top, (top + 500.0).min(bot), 0.5);
                }
                if young && dry_now && n2 > 0.85 {
                    put("beryllium tuff", top, (top + 300.0).min(bot), 0.5);
                }
                // the oxidised cap of a sulfide body near the surface, in a dry or hot climate
                if top < 60.0 && cu > 0.0 && (dry_now || grp == Group::A) {
                    put("oxidised copper", top, 60.0, 0.5 * cu);
                }
            }
            Rock::Basalt => {
                if ophiolite {
                    // ocean floor thrust onto land: its mantle rock holds chromite and magnesite,
                    // and weathers to nickel laterite under a hot wet sky
                    if n0 > 0.6 {
                        put("podiform chromite", top, (top + 1500.0).min(bot), 0.5);
                    }
                    if n1 > 0.6 {
                        put("magnesite", top, (top + 300.0).min(bot), 0.3);
                    }
                    if top < 20.0 {
                        put("nickel laterite", 0.0, surface_thick_m("nickel laterite").unwrap(), 0.8 * hot_wet(c));
                    }
                } else if matches!(what, Some(What::Rift | What::Hotspot)) && c.kind.floats() {
                    // basalt poured on a continent: its feeders hold nickel sulfide, its flows
                    // native copper, its intrusions titaniferous magnetite; where it fed through
                    // the oldest shield, a layered intrusion's chromite and platinum reef
                    if n0 > 0.85 {
                        put("native copper in basalt", top, bot, 0.5);
                    }
                    if n1 > 0.85 {
                        put("magmatic nickel sulfide", top, bot, 0.6);
                    }
                    if n2 > 0.8 {
                        put("titaniferous magnetite", top, bot, 0.5);
                    }
                    if old_shield && n2 > 0.9 {
                        put("layered intrusion chromite and platinum reef", top, bot, 0.6);
                    }
                    if what == Some(What::Rift) && c.kind == Kind::Continent && n0 > 0.88 {
                        put("carbonatite", top, (top + 1500.0).min(bot), 0.5);
                    }
                }
            }
            Rock::Gneiss => {
                put("banded iron formation", top, bot, a(Rich::Iron));
                if n0 > 0.85 {
                    put("flake graphite", top, (top + 300.0).min(bot), 0.4);
                }
                // an unconformity: sandstone laid straight on the worn old basement
                if l.marks & ERODED != 0 && matches!(above, Some(Rock::Sandstone | Rock::RedBeds | Rock::Quartzite)) && c.kind == Kind::Continent && n1 > 0.7 {
                    put("unconformity uranium", top, (top + 200.0).min(bot), 0.6);
                }
                // a rift through the old shield: carbonatite
                if c.kind == Kind::Continent && c.past.iter().any(|r| r.what == What::Rift) && n0 > 0.9 {
                    put("carbonatite", top, (top + 1500.0).min(bot), 0.4);
                }
            }
            Rock::Schist | Rock::Slate => {
                if baked_after(0) >= 3.0 && n0 > 0.85 {
                    put("antimony vein", top, (top + 800.0).min(bot), 0.5);
                }
                if l.rock == Rock::Schist && n1 > 0.8 {
                    put("flake graphite", top, (top + 300.0).min(bot), 0.3);
                }
            }
            Rock::Limestone | Rock::Chalk => {
                let pz = a(Rich::LeadZinc);
                put("lead and zinc in limestone", top, bot, pz);
                put("fluorspar vein", top, bot, 0.3 * pz);
                if top < 100.0 && dry_now {
                    put("zinc oxide ore", top, 100.0, 0.4 * pz);
                }
                if top < 100.0 {
                    put("limestone", top, bot.min(100.0), if l.rock == Rock::Chalk { 0.8 } else { 1.0 });
                }
                if matches!(above, Some(Rock::Evaporite)) || matches!(below, Some(Rock::Evaporite)) {
                    put("dolomite rock", top, bot.min(top + 200.0), 0.8);
                }
                if let Some(r) = era {
                    let lat = (r.lat as f64).abs();
                    if r.what == What::Shelf && (10.0..=35.0).contains(&lat) && n2 > 0.75 {
                        put("phosphorite", top, bot.min(top + 100.0), 0.6);
                    }
                }
            }
            Rock::Marble => {
                let pz = a(Rich::LeadZinc);
                // lead and zinc in baked carbonate: the sedimentary exhalative bodies, with barite
                put("sedimentary exhalative lead, zinc and silver", top, bot, pz);
                put("bedded barite", top, bot, 0.5 * pz);
                if top < 100.0 {
                    put("limestone", top, bot.min(100.0), 0.8);
                }
            }
            Rock::Shale => {
                put("oolitic ironstone", top, bot, a(Rich::Iron));
                if let Some(r) = era {
                    let lat = (r.lat as f64).abs();
                    if r.what == What::Shelf && (10.0..=35.0).contains(&lat) && n2 > 0.75 {
                        put("phosphorite", top, bot.min(top + 100.0), 0.5);
                    }
                }
                // black shale near the surface over oil: oil shale
                if top < 400.0 && (any_rich(Rich::Oil) || any_rich(Rich::Gas)) && n0 > 0.5 {
                    put("oil shale", top, bot.min(400.0), 0.5);
                }
                if what == Some(What::Rift) && n2 > 0.9 {
                    put("bedded barite", top, bot, 0.4);
                }
                // shale over red sandstone in an old rift: the copper shales, with cobalt in the oldest
                if matches!(below, Some(Rock::RedBeds | Rock::Sandstone)) && c.past.iter().any(|r| r.what == What::Rift) && n1 > 0.75 {
                    put("sediment-hosted copper", top, bot, 0.6);
                    if c.kind == Kind::Continent && (l.era as usize) * 3 <= e && n2 > 0.6 {
                        put("copper belt cobalt and copper", top, bot, 0.5);
                    }
                }
            }
            Rock::CoalMeasures => {
                let coal = a(Rich::Coal);
                if coal > 0.0 {
                    // rank: burial, time and baking; the eras since the seam was laid
                    let age = e.saturating_sub(l.era as usize);
                    let baked = baked_after(l.era) >= 3.0;
                    let ty = if baked || (l.fold == Fold::Folded && age >= 4) {
                        "anthracite field"
                    } else if age >= 3 || bot > 1500.0 {
                        "bituminous coal field"
                    } else if age >= 1 {
                        "sub-bituminous coal field"
                    } else {
                        "lignite field"
                    };
                    put(ty, top, bot, coal);
                }
                put("ironstone of the coal measures", top, bot, a(Rich::Iron));
                if top < 300.0 {
                    put("fireclay and kaolin", top, bot.min(300.0), 0.6);
                }
            }
            Rock::Evaporite => {
                let salt = a(Rich::Salt);
                let marine = era.is_some_and(|r| r.height_hm <= 0) || matches!(below, Some(Rock::Limestone));
                put("gypsum bed", top, bot, 0.5 * salt);
                if marine {
                    put("marine evaporite", top, bot, salt);
                    if n0 > 0.85 {
                        put("celestine bed", top, bot, 0.3 * salt);
                    }
                    // a salt dome's cap rock over oil: native sulfur
                    if bot > 500.0 && (any_rich(Rich::Oil) || any_rich(Rich::Gas)) {
                        put("native sulfur in salt domes", top, bot, 0.4 * salt);
                    }
                } else if dry_now && l.era as usize + 2 >= e {
                    // a young salt flat under a dry sky: lithium brine, and borates where an arc
                    // is near
                    put("lithium brine", 0.0, surface_thick_m("lithium brine").unwrap(), 0.6 * salt.max(0.3));
                    // (borates come from volcanic springs: any lava in the column or an arc's crust)
                    if has_rock(Rock::Andesite) || has_rock(Rock::Basalt) || c.kind == Kind::Arc {
                        put("borate lake beds", 0.0, surface_thick_m("borate lake beds").unwrap(), 0.5);
                    }
                }
            }
            Rock::Sandstone | Rock::RedBeds | Rock::Quartzite => {
                if top < 50.0 && l.rock != Rock::RedBeds {
                    put("silica sand", top, bot.min(50.0), 0.7);
                }
                // red sandstone laid under a dry sky, with granite to leach uranium from
                let dry_then = era.is_some_and(|r| r.climate.group() == Some(Group::B));
                if l.rock != Rock::Quartzite && dry_then && (has_rock(Rock::Granite) || old_shield) && n0 > 0.75 {
                    put("sandstone uranium", top, bot.min(top + 300.0), 0.5);
                }
            }
            _ => {}
        }
    }
    // on the surface itself
    let surface = c.beds.first().map(|b| b.l.rock);
    let aluminous = matches!(surface, Some(Rock::Granite | Rock::Gneiss | Rock::Basalt | Rock::Andesite | Rock::Shale | Rock::Slate | Rock::Schist));
    if aluminous && c.laid_m < 2.0 && c.height_m > 0.0 && c.height_m < 1200.0 {
        // bauxite: aluminous rock weathered under a hot wet sky, today's or the last era's
        let last_wet = c.past.last().is_some_and(|r| r.climate.wet_tropical() && r.height_hm > 0);
        let x = (0.9 * hot_wet(c)).max(if last_wet { 0.4 } else { 0.0 });
        put("bauxite", 0.0, surface_thick_m("bauxite").unwrap(), x);
    }
    if c.laid_m > 1.0 && c.height_m < 500.0 && matches!(grp, Group::C | Group::D | Group::E) && c.rain_mm > 600.0 && (c.ever_ice || n0 > 0.4) {
        put("peat bog", 0.0, surface_thick_m("peat bog").unwrap(), 0.6 * smooth(600.0, 1200.0, c.rain_mm as f64));
    }
    // nitrate: a hyper-arid coast that is not frozen (the Atacama's, not a polar desert's)
    if c.aridity < 0.05 && c.t_ann_c > 5.0 && c.sea_km < 80.0 && c.height_m > 0.0 && c.height_m < 1500.0 {
        put("nitrate caliche", 0.0, surface_thick_m("nitrate caliche").unwrap(), 0.7);
    }
    if c.laid_m > 1.0 {
        put("gold placer", 0.0, surface_thick_m("gold placer").unwrap().min(c.laid_m.max(1.0)), c.placer[0]);
        put("tin placer", 0.0, surface_thick_m("tin placer").unwrap().min(c.laid_m.max(1.0)), c.placer[1]);
        if c.sea_km < 4.0 && c.height_m < 30.0 && n2 > 0.55 {
            put("heavy mineral sands", 0.0, surface_thick_m("heavy mineral sands").unwrap(), 0.5);
        }
        if c.sea_km < 4.0 && n1 > 0.5 {
            put("silica sand", 0.0, c.laid_m.min(20.0), 0.5);
        }
    }
    out
}

/// The layers under a point of a worn planet, m below today's surface, the top first.
pub fn beds_at(st: &isostate_globe::wear::Stack, worn_m: f32) -> Vec<Bed> {
    let mut out = Vec::new();
    for k in 0..st.len {
        let top = st.top[k] - worn_m;
        let bot = if k + 1 < st.len { st.top[k + 1] } else { st.top[k] + st.layer[k].thick_m as f32 } - worn_m;
        if bot <= 0.0 {
            continue;
        }
        out.push(Bed { top: top.max(0.0), bot, l: st.layer[k] });
    }
    out
}

/// Noise from 0 to 1 at a point, as the globe reads its own (0.5 + 0.9 × fbm, clamped): three
/// numbers, each its own, features some 25 km across.
pub fn noise3(p: V3, radius_km: f64, seed: u64) -> [f64; 3] {
    let f = |s: u64| (0.5 + 0.9 * fbm(p, radius_km, 25.0, seed ^ s, 3, 0.5)).clamp(0.0, 1.0);
    [f(0xC0FFEE_0001), f(0xC0FFEE_0002), f(0xC0FFEE_0003)]
}

// ---------------------------------------------------------------- the calibration

#[derive(Deserialize, Default)]
struct CrustFile {
    #[serde(default)]
    k: Vec<KRow>,
}

#[derive(Deserialize)]
struct KRow {
    name: String,
    k: f64,
}

/// The metal in a tonne of fully enriched rock, for each deposit type (`data/crust.toml`, written
/// by `calibrate`); a type with none takes `K_UNCALIBRATED`.
pub fn ks(d: &Data) -> Vec<f64> {
    let f: CrustFile = toml::from_str(include_str!("../data/crust.toml")).expect("crust.toml");
    let by: HashMap<String, f64> = f.k.into_iter().map(|r| (r.name, r.k)).collect();
    d.deposits.iter().map(|t| by.get(&t.name).copied().unwrap_or(K_UNCALIBRATED)).collect()
}

/// For a type no calibration reached: a part in a hundred thousand of the rock is its metal.
pub const K_UNCALIBRATED: f64 = 1e-5;

/// The metal stage 1's rule gives a type on a land of `land_km2`: the crust of its depth range
/// (to `DEEPEST_M`) × the element's abundance × the type's share, t.
pub fn target_metal_t(d: &Data, ty: &DepositType, land_km2: f64) -> f64 {
    let e = d.el.idx(&ty.element);
    let (d0, d1) = (ty.depth_m[0], ty.depth_m[1].min(DEEPEST_M));
    let thick = if d1 > d0 { d1 - d0 } else { 100.0 };
    land_km2 * 1e6 * thick * RHO * d.el.list[e].crust_ppm * 1e-6 * ty.share
}

// ---------------------------------------------------------------- ores

/// The mass fraction of each element in a type's valuable minerals, per kg of the type's own element
/// in them (the books' ratios: what a tonne of the type's metal brings with it).
pub fn by_products(d: &Data, ty: &DepositType) -> Vec<f64> {
    let n = d.el.n();
    let mut v = vec![0.0; n];
    for (name, f) in &ty.minerals {
        let m = &d.mins.list[d.mins.idx(name)];
        for e in 0..n {
            v[e] += f * m.atoms[e] * d.el.list[e].mass / 1000.0 / m.molar_kg;
        }
    }
    let main = v[d.el.idx(&ty.element)];
    if main > 0.0 {
        for x in v.iter_mut() {
            *x /= main;
        }
    }
    v
}

/// One ore of a type at a grade's multiple, the element's abundance factor raising every grade
/// (capped where the valuable minerals would pass nine tenths of the rock), as stage 1's `ores`
/// lays one out: (minerals, how many are valuable, the type element's mass fraction).
pub fn ore_mix(d: &Data, ty: &DepositType, gmul: f64) -> (Vec<(usize, f64)>, usize, f64) {
    let ei = d.el.idx(&ty.element);
    let val0: f64 = ty.minerals.iter().map(|m| m.1).sum();
    let k = (gmul * d.world.abundance_factor(&ty.element)).min(0.9 / val0.max(1e-12));
    let val: Vec<(usize, f64)> = ty.minerals.iter().map(|(n, f)| (d.mins.idx(n), f * k)).collect();
    let vsum: f64 = val.iter().map(|v| v.1).sum();
    let gsum: f64 = ty.gangue.iter().map(|g| g.1).sum();
    let mut list = val.clone();
    for (n, f) in &ty.gangue {
        list.push((d.mins.idx(n), f / gsum.max(1e-12) * (1.0 - vsum)));
    }
    let grade: f64 = list.iter().map(|&(m, f)| {
        let mm = &d.mins.list[m];
        f * mm.atoms[ei] * d.el.list[ei].mass / 1000.0 / mm.molar_kg
    }).sum();
    (list, val.len(), grade)
}

/// A deposit's metal (t of its type's element) at a depth, cut into stage 1's three grades as stage 1
/// cuts its own (metal in the ratio 0.5 : 1 : 2.5, rich, typical, lean): the ores, named.
pub fn ores_of(d: &Data, ty_i: usize, metal_t: f64, depth_m: f64, label: &str) -> Vec<Ore> {
    let ty = &d.deposits[ty_i];
    let mut out = Vec::new();
    for &(gname, gmul, gshare) in GRADES.iter() {
        let (minerals, nv, grade) = ore_mix(d, ty, gmul);
        if grade <= 0.0 {
            continue;
        }
        let tonnes = metal_t * gshare / grade;
        out.push(Ore {
            deposit: ty_i,
            name: format!("{label}{} ore, {gname}, {depth_m:.0} m", ty.name),
            grade: gname,
            depth_m,
            minerals,
            n_valuable: nv,
            tonnes: Some(tonnes),
            grade_frac: grade,
        });
    }
    out
}

/// The band of stage 1's depths a depth falls in, by its index.
pub fn band_of(depth: f64) -> usize {
    DEPTHS.iter().position(|&(a, b)| depth >= a && depth < b).unwrap_or(DEPTHS.len() - 1)
}

/// A laid deposit's rock volume within each of stage 1's bands of depth, clipped to the type's
/// range: (band, the middle of the overlap, m, thickness, m).
pub fn in_bands(ty: &DepositType, top: f32, bot: f32) -> Vec<(usize, f64, f64)> {
    let (t0, t1) = (ty.depth_m[0], if ty.depth_m[1] > ty.depth_m[0] { ty.depth_m[1] } else { DEEPEST_M });
    let lo = (top as f64).max(t0).max(0.0);
    let hi = (bot as f64).min(t1).min(DEEPEST_M);
    // a surface deposit (a placer, a laterite) keeps its own thickness even where the type's range is
    // a single depth
    let (lo, hi) = if hi <= lo && (top as f64) < t1.max(1.0) { (top as f64, bot as f64) } else { (lo, hi) };
    let mut out = Vec::new();
    for (k, &(a, b)) in DEPTHS.iter().enumerate() {
        let (x0, x1) = (lo.max(a), hi.min(b));
        if x1 > x0 {
            out.push((k, (x0 + x1) / 2.0, x1 - x0));
        }
    }
    out
}

// ---------------------------------------------------------------- the whole planet

/// The crust of a whole planet, laid on the plates' grid.
pub struct PlanetCrust {
    pub seed: u64,
    pub land_km2: f64,
    /// For each type: Σ x × rock volume over the planet, t of rock (the calibration's sum), the metal
    /// laid, t, and the cells holding some.
    pub xvol_t: Vec<f64>,
    pub metal_t: Vec<f64>,
    pub cells: Vec<usize>,
    /// Each element's tonnes in the deposits' valuable minerals (the books).
    pub element_t: Vec<f64>,
    /// For the map: each plate cell's latitude and longitude (radians), whether land, and its
    /// richest type by the metal's worth in hours at a stated rough price (`map_weight`), if any.
    pub map: Vec<(f32, f32, bool, Option<u16>)>,
    pub secs: f64,
}

/// A rough weight for each type on the map: its metal's tonnes over the type's tonnes of metal on an
/// average planet, so that each type shows where it is richest against itself.
fn map_weight(metal: f64, k_avg: f64) -> f64 {
    metal / k_avg.max(1e-30)
}

/// What a planet's cell reads: its context, if land.
#[allow(clippy::too_many_arguments)]
pub fn ctx_at(p: &Planet, w: &Worn, strat: &Strat, pc: usize, point: V3, sea_km: f32, placer: [f64; 2], area_km2: f64, clim: Option<(Koppen, f32, f32)>) -> Option<Ctx> {
    let wc = w.grid.cell_of(point);
    let h = w.height_m[wc];
    if h <= 0.0 || w.sea[wc] {
        return None;
    }
    let st = strat.stack(point);
    let beds = beds_at(&st, w.worn_m[wc]);
    let cc = w.climate.grid.cell_of(point);
    let (koppen, t_ann, rain) = clim.unwrap_or((w.climate.koppen[cc], w.climate.t_ann[cc], w.climate.rain_ann[cc]));
    let e = p.settings.eras;
    let total = e as f64 * p.settings.era_myr;
    Some(Ctx {
        beds,
        kind: p.kind[pc],
        born_myr: (total - p.age_myr[pc] as f64) as f32,
        past: p.past[pc * e..(pc + 1) * e].to_vec(),
        koppen,
        t_ann_c: t_ann,
        rain_mm: rain,
        aridity: w.climate.aridity[cc],
        height_m: h,
        sea_km,
        laid_m: w.laid_m[wc].max(0.0),
        ever_ice: w.ever_ice.get(wc).copied().unwrap_or(false),
        noise: noise3(point, p.grid.radius_km, p.seed),
        placer,
        area_km2,
    })
}

/// Distance to the sea over a grid's cells, km: a breadth-first spread from every sea cell, each
/// step its true length (near enough: the first arrival is kept).
pub fn sea_distance(p: &Planet, w: &Worn) -> Vec<f32> {
    let g = &p.grid;
    let n = g.cells();
    let mut dist = vec![f32::INFINITY; n];
    let mut heap = std::collections::BinaryHeap::new();
    for c in 0..n {
        let wc = w.grid.cell_of(g.centre(c));
        if w.sea[wc] || w.height_m[wc] <= 0.0 {
            dist[c] = 0.0;
            heap.push(std::cmp::Reverse((0u64, c)));
        }
    }
    while let Some(std::cmp::Reverse((dk, c))) = heap.pop() {
        let d = dk as f32 / 1000.0;
        if d > dist[c] {
            continue;
        }
        for &nb in g.neighbours(c).all() {
            let nb = nb as usize;
            let nd = d + g.distance_km(c, nb) as f32;
            if nd < dist[nb] {
                dist[nb] = nd;
                heap.push(std::cmp::Reverse(((nd * 1000.0) as u64, nb)));
            }
        }
    }
    dist
}

/// Lay every rule over a whole planet, on the plates' grid. Placers are read from the gold and tin
/// within 300 m of the surface in the cell and its neighbours (the planet's grid is about 2 km: the
/// area's pass follows the rivers instead).
pub fn planet(d: &Data, p: &Planet, w: &Worn, ks: &[f64]) -> PlanetCrust {
    let t0 = std::time::Instant::now();
    let types = Types::new(d);
    let strat = Strat::new(p);
    let g = &p.grid;
    let n = g.cells();
    let sea = sea_distance(p, w);
    // gold and tin within reach of each cell
    let reach: Vec<[f64; 2]> = (0..n)
        .into_par_iter()
        .map(|c| {
            let point = g.centre(c);
            let wc = w.grid.cell_of(point);
            if w.sea[wc] {
                return [0.0; 2];
            }
            let st = strat.stack(point);
            let beds = beds_at(&st, w.worn_m[wc]);
            let mut v = [0.0f64; 2];
            for b in beds.iter().take_while(|b| b.top < 300.0) {
                v[0] = v[0].max(b.l.holds(Rich::Gold) as f64 / 255.0);
                v[1] = v[1].max(b.l.holds(Rich::Tin) as f64 / 255.0);
            }
            v
        })
        .collect();
    let bp: Vec<Vec<f64>> = d.deposits.iter().map(|t| by_products(d, t)).collect();
    let per: Vec<(Vec<Laid>, f64, bool, f32, f32)> = (0..n)
        .into_par_iter()
        .map(|c| {
            let point = g.centre(c);
            let (la, lo) = g.lat_lon(c);
            let mut pl = [0.0f64; 2];
            for &nb in g.neighbours(c).all() {
                for k in 0..2 {
                    pl[k] = pl[k].max(0.6 * reach[nb as usize][k]);
                }
            }
            for k in 0..2 {
                pl[k] = pl[k].max(0.6 * reach[c][k]);
            }
            let area = g.area_km2(c);
            match ctx_at(p, w, &strat, c, point, sea[c], pl, area, None) {
                Some(ctx) => (lay(&ctx, &types), area, true, la as f32, lo as f32),
                None => (Vec::new(), area, false, la as f32, lo as f32),
            }
        })
        .collect();
    let nt = d.deposits.len();
    let mut xvol = vec![0.0; nt];
    let mut metal = vec![0.0; nt];
    let mut cells = vec![0usize; nt];
    let mut element_t = vec![0.0; d.el.n()];
    let mut land = 0.0;
    let mut map = Vec::with_capacity(n);
    // the eight planets' mean metal of each type (for the map's weights): the target on a planet of
    // 460,000 km² of land
    let avg: Vec<f64> = d.deposits.iter().map(|t| target_metal_t(d, t, 4.6e5).max(1.0)).collect();
    for (laid, area, is_land, la, lo) in per {
        if is_land {
            land += area;
        }
        let mut best: Option<(f64, u16)> = None;
        let mut seen = vec![false; nt];
        for x in &laid {
            let ty = &d.deposits[x.ty];
            let vol: f64 = in_bands(ty, x.top, x.bot).iter().map(|b| b.2).sum::<f64>() * area * 1e6 * RHO;
            let xv = x.x * vol;
            xvol[x.ty] += xv;
            let m = xv * ks[x.ty] * d.world.abundance_factor(&ty.element);
            metal[x.ty] += m;
            if !seen[x.ty] {
                cells[x.ty] += 1;
                seen[x.ty] = true;
            }
            for (e, r) in bp[x.ty].iter().enumerate() {
                if *r > 0.0 {
                    element_t[e] += m * r;
                }
            }
            let wgt = map_weight(m, avg[x.ty]);
            if wgt > 0.0 && best.is_none_or(|b| wgt > b.0) {
                best = Some((wgt, x.ty as u16));
            }
        }
        map.push((la, lo, is_land, best.map(|b| b.1)));
    }
    PlanetCrust { seed: p.seed, land_km2: land, xvol_t: xvol, metal_t: metal, cells, element_t, map, secs: t0.elapsed().as_secs_f64() }
}

/// The constants k from planets laid with any k (their `xvol_t` and land): for each type, the eight
/// planets' target metal over their Σ x × volume. None for a type no planet laid.
pub fn calibrate(d: &Data, planets: &[PlanetCrust]) -> Vec<Option<f64>> {
    d.deposits
        .iter()
        .enumerate()
        .map(|(i, t)| {
            let target: f64 = planets.iter().map(|p| target_metal_t(d, t, p.land_km2)).sum();
            let xv: f64 = planets.iter().map(|p| p.xvol_t[i]).sum();
            if xv > 0.0 && target > 0.0 && t.share > 0.0 { Some(target / xv) } else { None }
        })
        .collect()
}

// ---------------------------------------------------------------- the maps' families

/// The families the maps colour deposits by: (name, colour).
pub const FAMILIES: [(&str, [u8; 3]); 13] = [
    ("coal and peat", [25, 25, 25]),
    ("iron", [168, 64, 32]),
    ("copper", [235, 125, 30]),
    ("lead and zinc", [80, 110, 170]),
    ("tin and tungsten", [150, 90, 200]),
    ("gold and silver", [245, 210, 40]),
    ("salt, potash, borates, lithium", [250, 250, 250]),
    ("oil and gas", [20, 110, 70]),
    ("aluminium", [230, 80, 150]),
    ("nickel, chromium, platinum", [60, 200, 120]),
    ("uranium, rare earths, rare metals", [220, 30, 220]),
    ("phosphate, nitrate, sulfur", [170, 220, 90]),
    ("stone, sand and clay", [200, 185, 150]),
];

/// The family a deposit type is drawn in, by its index in `FAMILIES`.
pub fn family(ty: &DepositType) -> usize {
    match ty.name.as_str() {
        "oil field" | "natural gas field" | "oil shale" => 7,
        "peat bog" | "lignite field" | "sub-bituminous coal field" | "bituminous coal field" | "anthracite field" => 0,
        "limestone" | "dolomite rock" | "silica sand" | "fireclay and kaolin" | "gypsum bed" | "flake graphite" | "magnesite" | "bedded barite" | "fluorspar vein" | "celestine bed" => 12,
        _ => match ty.element.as_str() {
            "Fe" | "V" => 1,
            "Cu" | "Mo" => 2,
            "Pb" | "Zn" => 3,
            "Sn" | "W" | "Sb" | "Hg" => 4,
            "Au" | "Ag" => 5,
            "K" | "Li" | "B" | "Na" | "Mg" => 6,
            "Al" => 8,
            "Ni" | "Cr" | "Pt" | "Co" => 9,
            "P" | "N" | "S" => 11,
            _ => 10,
        },
    }
}

// ---------------------------------------------------------------- the played region, node by node

/// The deposit types as `data/deposits.toml` holds them, read once: what the region's laying needs
/// without the rest of matter's tables (`Data`), so that the game can lay a region's deposits when it
/// is handed over.
pub fn deposit_types() -> &'static [DepositType] {
    static TYPES: std::sync::OnceLock<Vec<DepositType>> = std::sync::OnceLock::new();
    TYPES.get_or_init(|| {
        let f: crate::deposits::DepositFile = toml::from_str(include_str!("../data/deposits.toml")).expect("deposits.toml");
        f.deposit
    })
}

/// The grounds the game digs (`DepositType::ground`), each once, in the order of the types' first.
pub fn grounds() -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for t in deposit_types() {
        if !out.contains(&t.ground) {
            out.push(t.ground.clone());
        }
    }
    out
}

/// How deep a working of a type reaches below the ground, m: a well's reach for the types got by wells
/// (oil, gas, the sulfur of the salt domes), a mine's for every other. They are the globe's own
/// (`isostate_globe::rock::NEAR_M`, `DRILL_M`), by which it reads its riches, so that coal and iron
/// read here as they read there.
pub fn reach_m(ty: &DepositType) -> f32 {
    (if ty.method == "well" { isostate_globe::rock::DRILL_M } else { isostate_globe::rock::NEAR_M }) as f32
}

/// One deposit type under a node of the played region (goods.md, piece 4).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NodeDeposit {
    /// The type, by its place in `deposit_types`.
    pub ty: u8,
    /// Its intensity within a working's reach (`reach_m`), 0 to 1: at each of the node's points the
    /// greatest of the type's bodies whose top lies within reach of the ground, and the mean over the
    /// points, as the globe reads its riches (`isostate_globe::flat::hand_over`).
    pub x: f32,
    /// The depth below the ground to the top of its first body within reach, m, the least over the
    /// points holding any; nought for a deposit that lies in the loose cover itself (a placer, a laterite).
    pub top_m: f32,
    /// The part of `x` read at points where it shows: the body's top at the worn rock surface under the
    /// globe's `SHOW_M` of loose cover or less, or the deposit in the cover itself.
    pub shown: f32,
}

/// The deposits under every node of a played region: the types laid (`lay`) at each node's points
/// on the worn planet, kept node by node, row-major, `fw` across.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RegionCrust {
    pub fw: usize,
    pub fh: usize,
    /// Node k's deposits are `list[first[k]..first[k + 1]]`, by type.
    pub first: Vec<u32>,
    pub list: Vec<NodeDeposit>,
    /// Seconds it took.
    pub secs: f64,
}

impl RegionCrust {
    /// Node k's deposits.
    pub fn at(&self, k: usize) -> &[NodeDeposit] {
        &self.list[self.first[k] as usize..self.first[k + 1] as usize]
    }
}

/// What one point reads: each type laid within reach, as (type, x, top, shows).
fn read_point(p: &Planet, w: &Worn, strat: &Strat, sea_km: &[f32], types: &Types, wc: usize) -> Vec<(u8, f32, f32, bool)> {
    if w.sea[wc] {
        return Vec::new();
    }
    let point = w.grid.centre(wc);
    let pc = p.grid.cell_of(point);
    let Some(ctx) = ctx_at(p, w, strat, pc, point, sea_km[pc], [0.0; 2], 0.0, None) else { return Vec::new() };
    let all = deposit_types();
    let laid = ctx.laid_m;
    let mut out: Vec<(u8, f32, f32, bool)> = Vec::new();
    for l in lay(&ctx, types) {
        let ty = &all[l.ty];
        let (top, shows) = if surface_thick_m(&ty.name).is_some() { (0.0, true) } else { (laid + l.top, l.top <= 0.0 && laid <= isostate_globe::flat::SHOW_M) };
        if top >= reach_m(ty) {
            continue;
        }
        let x = l.x as f32;
        match out.iter_mut().find(|o| o.0 as usize == l.ty) {
            Some(o) => {
                o.1 = o.1.max(x);
                o.2 = o.2.min(top);
                o.3 |= shows;
            }
            None => out.push((l.ty as u8, x, top, shows)),
        }
    }
    out
}

/// Lay every rule under every node of the region `f` handed over from the worn planet `w`.
///
/// Each node is read at the sixteen points its riches are read at (`Flat::read_points`), each point
/// the column of the worn planet's cell under it (about 500 m), worn to that cell's own depth and
/// under its own loose cover: so a node holds what lies under it, and a deposit's edge, its depth and
/// its outcrop follow the strata and the wear at the nodes' own scale, as the globe's coal and iron do.
/// The placers are laid on the nodes themselves: the gold and tin within reach of the nodes upstream,
/// carried down the region's rivers (nine tenths kept at each node), where a metre of loose cover lies
/// (sites_land's rule, node by node).
pub fn region(p: &Planet, w: &Worn, f: &isostate_globe::flat::Flat) -> RegionCrust {
    use isostate_globe::flat::READ_SIDE;
    let t0 = std::time::Instant::now();
    let all = deposit_types();
    let types = Types { by_name: all.iter().enumerate().map(|(i, t)| (t.name.clone(), i)).collect() };
    let strat = Strat::new(p);
    let sea_km = sea_distance(p, w);
    let n = f.fw * f.fh;
    const S2: usize = READ_SIDE * READ_SIDE;
    let cells: Vec<[u32; S2]> = (0..n).into_par_iter().map(|k| f.read_points(k).map(|q| w.grid.cell_of(q) as u32)).collect();
    let mut read: Vec<u32> = cells.iter().flat_map(|s| s.iter().copied()).collect();
    read.par_sort_unstable();
    read.dedup();
    let readings: Vec<Vec<(u8, f32, f32, bool)>> = read.par_iter().map(|&c| read_point(p, w, &strat, &sea_km, &types, c as usize)).collect();
    // the sea at the shore: every dry node beside the sea has the sea's water at hand, which pans along
    // the shore boil or dry for salt (most coasts made their own salt so in the 1700s), however far the
    // planet's rules lay rock salt or a brine
    let sea_water = all.iter().position(|t| t.name == "sea water").map(|i| i as u8);
    let shore = |k: usize| {
        let (x, y) = (k % f.fw, k / f.fw);
        !f.sea[k] && [(-1i64, 0i64), (1, 0), (0, -1), (0, 1)].iter().any(|&(dx, dy)| {
            let (nx, ny) = (x as i64 + dx, y as i64 + dy);
            nx >= 0 && ny >= 0 && (nx as usize) < f.fw && (ny as usize) < f.fh && f.sea[ny as usize * f.fw + nx as usize]
        })
    };
    // the placers' source, node by node
    let gi = Rich::ALL.iter().position(|&r| r == Rich::Gold).unwrap();
    let ti = Rich::ALL.iter().position(|&r| r == Rich::Tin).unwrap();
    let mut up: Vec<[f64; 2]> = f.riches.iter().map(|r| [r[gi] as f64 / 255.0, r[ti] as f64 / 255.0]).collect();
    for &k in f.order.iter().rev() {
        let r = f.rcv[k as usize];
        if r != isostate_globe::wear::NONE {
            let v = up[k as usize];
            let t = &mut up[r as usize];
            t[0] += 0.9 * v[0];
            t[1] += 0.9 * v[1];
        }
    }
    let placers = [(types.of("gold placer"), 0usize), (types.of("tin placer"), 1usize)];
    let per: Vec<Vec<NodeDeposit>> = (0..n)
        .into_par_iter()
        .map(|k| {
            let mut acc: Vec<NodeDeposit> = Vec::new();
            for &c in &cells[k] {
                let r = &readings[read.binary_search(&c).unwrap()];
                for &(ty, x, top, shows) in r {
                    let sx = if shows { x } else { 0.0 };
                    match acc.iter_mut().find(|a| a.ty == ty) {
                        Some(a) => {
                            a.x += x;
                            a.top_m = a.top_m.min(top);
                            a.shown += sx;
                        }
                        None => acc.push(NodeDeposit { ty, x, top_m: top, shown: sx }),
                    }
                }
            }
            for a in acc.iter_mut() {
                a.x /= S2 as f32;
                a.shown /= S2 as f32;
            }
            if !f.sea[k] && f.laid_m[k] > 1.0 {
                for &(ty, i) in &placers {
                    let x = (up[k][i] / 3.0).min(1.0) as f32;
                    if x > 1e-6 {
                        acc.push(NodeDeposit { ty: ty as u8, x, top_m: 0.0, shown: x });
                    }
                }
            }
            if let Some(ty) = sea_water.filter(|_| shore(k)) {
                acc.push(NodeDeposit { ty, x: 1.0, top_m: 0.0, shown: 1.0 });
            }
            acc.sort_by_key(|a| a.ty);
            acc
        })
        .collect();
    let mut first = Vec::with_capacity(n + 1);
    let mut list = Vec::new();
    first.push(0u32);
    for v in per {
        list.extend(v);
        first.push(list.len() as u32);
    }
    RegionCrust { fw: f.fw, fh: f.fh, first, list, secs: t0.elapsed().as_secs_f64() }
}
