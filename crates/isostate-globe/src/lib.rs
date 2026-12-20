//! A globe of our own (docs/designs/globe.md at the tag v0.6.0): a small planet whose land is made
//! as Dwarf Fortress makes its world, by plates moved through the eras, so that
//! every place has a past and the rock can be laid down from it.
//!
//! Stage 1 made the ball and its grid (`grid`), the plates through the eras
//! (`plates`), and pictures of both (`picture`); stage 2 the climate, today's,
//! the glacial maximum's and each era's (`climate`), and the search for a
//! played area that crosses the most climates (`area`); stage 3 the rock,
//! a column for every cell laid era by era from its past, with its riches,
//! and chains of volcanic islands (`rock`); stage 4a the land worn at 500 m
//! by the rain, with its rivers and lakes (`wear`); stage 4b ice ages within
//! that wear, the ice flowing and carving and the sea falling and rising (`ice`);
//! stage 4c rivers that wander among their ways down, the ice read at 500 m,
//! and one climate run on the land as it stands through every phase; deep
//! time's part A the rivers wearing every era of the plates, the crust
//! rebounding as it is unloaded, so that the land's shape has a history (`deep`);
//! stage 5a the played area laid flat on the core's grid, as plain data the
//! core can take in (`flat`). It depends on no crate of ours,
//! so that the core can depend on it when an area of the globe is played.
//!
//! ```no_run
//! let planet = isostate_globe::make(7, &isostate_globe::Settings::default());
//! println!("{:.3} of it is land", planet.land_share());
//! ```
//!
//! The same seed and settings give the same planet to the bit, whatever the
//! number of threads: every parallel loop works out each cell's answer from
//! the state before it, and every sum is taken in one order.

pub mod area;
pub mod climate;
pub mod deep;
pub mod flat;
pub mod grid;
pub mod ice;
pub mod knobs;
pub mod lineage;
pub mod m;
pub mod noise;
pub mod picture;
pub mod plates;
pub mod progress;
pub mod rock;
pub mod wear;

use serde::{Deserialize, Serialize};

pub use grid::Grid;
pub use ice::Ice;
pub use knobs::{KNOBS, Knob};
pub use climate::{Biome, Climate, Glacial, Group, Koppen, Past, Sky};
pub use plates::{Boundary, Era, EraClimate, Kind, Planet, Turn, What, make};
pub use rock::{Columns, Fold, Layer, Rich, Rock, Strata};
pub use wear::{Lake, Routing, Wear, Worn, wear};

/// The planet's settings. Lengths are in kilometres, times in millions of
/// years (Myr), speeds in kilometres an era.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    /// The planet's radius: 350 km, so that one area of 240 km crosses about
    /// 40 degrees of latitude.
    pub radius_km: f64,
    /// Cells along a face's side of the grid the plates move on. The plates'
    /// work is smooth, so it is coarser than the 500 m the land will be held at;
    /// every field is read at any resolution with `Grid::sample`.
    pub n: usize,
    /// Plates at the start.
    pub plates: usize,
    /// Eras, the last being today.
    pub eras: usize,
    /// The length of an era: only to give the crust its age.
    pub era_myr: f64,
    /// Steps of motion in an era.
    pub steps: usize,
    /// Share of the surface that is continental crust at the start.
    pub continental_share: f64,
    /// Share of the surface that is land today: the sea's level is set to it,
    /// and in each era of the past to the same share.
    pub land_share: f64,
    /// Supercontinents at the start, 1 or 2; 0 lets the seed choose (one, three
    /// times in five).
    pub supercontinents: usize,
    /// Hotspots held still under the moving plates.
    pub hotspots: usize,
    /// The slowest and fastest a plate moves at its fastest point, km an era.
    pub speed_min_km: f64,
    pub speed_max_km: f64,
    /// How strongly gathered continents push the plates apart at the start of
    /// each era: the share of a plate's new heading that points away from the
    /// continents' middle is this times their gathering (1 when all in one
    /// place, near 0 when spread round the ball). A toy of the supercontinent
    /// cycle: a gathered land warms the mantle beneath it, which rises and
    /// breaks it up.
    pub disperse: f64,
    /// Chance that the plate with the most continent splits at the start of an
    /// era (the first era always splits it: the supercontinent breaks).
    pub split_chance: f64,
    /// A collision belt's half-width: crust thickened by a collision is spread
    /// over a bell this wide on both sides of the suture.
    pub belt_km: f64,
    /// Share of the continental crust pushed into a collision that thickens the
    /// belt; the rest goes down with the plate beneath or is worn away. The
    /// belt's crust is held to 65 km.
    pub belt_keep: f64,
    /// How far behind the trench the arc of volcanoes stands, and its half-width.
    pub arc_km: f64,
    pub arc_width_km: f64,
    /// Crust added to the arc for each km² of ocean floor that goes down, km.
    pub arc_yield_km: f64,
    /// The arcs' magma spread behind the whole trench (docs/designs/globe.md at the tag v0.6.0,
    /// "The fold's second try"): each trench's yield (its pair of plates, the
    /// riding and the going down) pooled and laid over the arc's bell behind
    /// the whole trench, each cell by its distance from the trench's nearest
    /// cell. Off, each trench cell's yield is laid on the cells nearest it
    /// alone; a trench is several cells deep in a step and the cells behind it
    /// are all nearest its back row, so the front rows' magma is laid on the
    /// trench's own edge, not under the volcanoes. Off as the game comes, and
    /// then written into no planet's settings.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub arc_whole: bool,
    /// A height given to the arcs of volcanoes active in an era, m at the
    /// middle of the arc's bell, on top of what their crust holds up: 1,200
    /// as the game comes. It is not isostatic, and it goes when the arc moves
    /// on, so 0 lets the arcs stand on their crust alone. Written into a
    /// planet's settings only when it is not 1,200 (`today`), so that a kept
    /// planet's name is the same as before it was a setting.
    #[serde(skip_serializing_if = "today::arc_bump")]
    pub arc_bump_m: f64,
    /// A riding continent shortens over its trench (docs/designs/globe.md at the tag v0.6.0,
    /// "The high mountains by their cause"): where ocean goes down under
    /// floating crust and the riding plate moves toward the trench in the
    /// plates' own frame (each plate's `spin`, the frame the hotspots stand
    /// still in), the margin behind the arc is folded and thickened, as the
    /// central Andes are. Off as the game comes, and then written into no
    /// planet's settings, so that every kept planet keeps its name and land.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub shorten: bool,
    /// With `shorten`: the margin's shortening as a share of the riding
    /// plate's motion toward the trench, 0.14 (the central Andes' back-arc
    /// shortening against South America's motion in the hotspot frame,
    /// Heuret and Lallemand 2005, Table 1). The volume folded at a trench
    /// cell is this, times that motion over the convergence, times the floor
    /// going down there, times the riding crust's thickness: the collision
    /// belt's arithmetic. Written only when not 0.14.
    #[serde(skip_serializing_if = "today::shorten_share")]
    pub shorten_share: f64,
    /// With `shorten`: how far behind the trench the folded belt's middle
    /// stands, and its half-width, km: 108 and 11. The belt's place is set
    /// by depth, as the arc's is, and scales with this planet's arc: the
    /// central Andes' thick crust begins 260 km behind the trench, their arc
    /// 290 (here `arc_km` 110, so 99 km). Its width is the shortening's,
    /// which the plates' motion carries, and scales with the radius (1/18.2,
    /// as the plates' speeds and the collision belts do): their band thicker
    /// than 60 km, 340 km wide, is 19 km here, and their half-width of 205 km
    /// is 11. (The first try, 165 and 80, scaled both by the arc, and spread
    /// a seventh of the Andes' thickening over whole sides of continents.)
    /// The folded crust is held to 70 km, as the arcs' is on floating crust.
    /// Written only when not 108 and 11.
    #[serde(skip_serializing_if = "today::shorten_km")]
    pub shorten_km: f64,
    #[serde(skip_serializing_if = "today::shorten_width_km")]
    pub shorten_width_km: f64,
    /// Continental crust stretched in a rift thins by e for each this many km of
    /// opening; below 22 km it gives way to new ocean floor.
    pub rift_km: f64,
    /// Two plates are welded into one when this much continent has met in
    /// collision between them, km² (a front of 250 km pushed 100 km), counting
    /// only steps in which at least `weld_step_km2` met: the corners of plates
    /// sliding past each other do not weld them.
    pub weld_km2: f64,
    pub weld_step_km2: f64,
    /// Thickened crust settles back towards its usual thickness with this
    /// e-folding time: old belts wear low.
    pub relax_myr: f64,
    /// How far the mantle's swells and basins lift and lower the ground, m
    /// (about; noise some 300 km across, held still under the plates).
    pub swell_m: f64,
    /// How rough the heights are made after the smoothing, m (about; noise
    /// some 90 km across with finer octaves to about 6 km, moving with the
    /// crust): 350 as the game comes, 0 for none. Written only when not 350.
    #[serde(skip_serializing_if = "today::rough")]
    pub rough_m: f64,
    /// How much the continents' first crust differs from its 34 km, km
    /// (about; noise some 250 km across): 5 as the game comes, which is about
    /// 750 m of height either way; 0 gives every continent 34 km. Written
    /// only when not 5.
    #[serde(skip_serializing_if = "today::crust_noise")]
    pub crust_noise_km: f64,
    /// Crust a hotspot adds at its middle, km an era, and its half-width.
    pub hotspot_km_per_era: f64,
    pub hotspot_width_km: f64,
    /// How much of a volcanic pile's peaks on the ocean floor (hotspot chains
    /// and island arcs) stand above the smoothing of the heights, at its most
    /// (twice this where the noise that clumps them is highest): 0 lets the
    /// smoothing take them, as stages 1 and 2 had it, and few reached the
    /// surface.
    pub volcano: f64,
    /// The climate's settings (`climate::Sky`).
    pub climate: Sky,
    /// The rock's settings (`rock::Strata`).
    pub rock: Strata,
    /// The wear's settings (`wear::Wear`): `wear::wear` reads them, `make` does not.
    pub wear: Wear,
    /// The ice's settings (`ice::Ice`, stage 4b), read by `wear::wear`.
    pub ice: Ice,
    /// Deep time (`deep::Deep`, part A): the rivers wear every era.
    pub deep: deep::Deep,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            radius_km: 350.0,
            n: 256,
            plates: 7,
            eras: 10,
            era_myr: 50.0,
            steps: 8,
            continental_share: 0.36,
            land_share: 0.30,
            supercontinents: 0,
            hotspots: 4,
            speed_min_km: 50.0,
            speed_max_km: 140.0,
            split_chance: 0.5,
            disperse: 3.0,
            belt_km: 40.0,
            belt_keep: 0.5,
            arc_km: 110.0,
            arc_width_km: 30.0,
            arc_yield_km: 4.0,
            arc_whole: false,
            arc_bump_m: today::ARC_BUMP_M,
            shorten: false,
            shorten_share: today::SHORTEN_SHARE,
            shorten_km: today::SHORTEN_KM,
            shorten_width_km: today::SHORTEN_WIDTH_KM,
            rift_km: 40.0,
            weld_km2: 25_000.0,
            weld_step_km2: 400.0,
            relax_myr: 250.0,
            swell_m: 500.0,
            rough_m: today::ROUGH_M,
            crust_noise_km: today::CRUST_NOISE_KM,
            hotspot_km_per_era: 30.0,
            hotspot_width_km: 20.0,
            volcano: 1.0,
            climate: Sky::default(),
            rock: Strata::default(),
            wear: Wear::default(),
            ice: Ice::default(),
            deep: deep::Deep::default(),
        }
    }
}

/// Settings added after planets were kept by name (the core names a kept
/// planet by its settings written out), each at the value the game had
/// before it was a setting. A setting at that value is left out when the
/// settings are written, so that every planet kept before keeps its name; one
/// turned away from it is written, and names a new planet.
mod today {
    pub const ARC_BUMP_M: f64 = 1200.0;
    pub const ROUGH_M: f64 = 350.0;
    pub const CRUST_NOISE_KM: f64 = 5.0;
    pub const SHORTEN_SHARE: f64 = 0.14;
    pub const SHORTEN_KM: f64 = 108.0;
    pub const SHORTEN_WIDTH_KM: f64 = 11.0;

    pub fn arc_bump(v: &f64) -> bool {
        *v == ARC_BUMP_M
    }
    pub fn rough(v: &f64) -> bool {
        *v == ROUGH_M
    }
    pub fn crust_noise(v: &f64) -> bool {
        *v == CRUST_NOISE_KM
    }
    pub fn shorten_share(v: &f64) -> bool {
        *v == SHORTEN_SHARE
    }
    pub fn shorten_km(v: &f64) -> bool {
        *v == SHORTEN_KM
    }
    pub fn shorten_width_km(v: &f64) -> bool {
        *v == SHORTEN_WIDTH_KM
    }
}

impl Settings {
    /// One setting by its name as the struct spells it, the sky's with
    /// `climate.` before it (`climate.tilt_deg`) and the rock's with `rock.`,
    /// its value read from text: for
    /// trying settings without building again. Nothing is clamped; the
    /// players' knobs (`knobs`) are the safe way in.
    pub fn set(&mut self, name: &str, value: &str) -> Result<(), String> {
        fn num<T: std::str::FromStr>(name: &str, v: &str) -> Result<T, String> {
            v.trim().parse().map_err(|_| format!("{name}: {v} is not a number of the right kind"))
        }
        macro_rules! fields {
            ($($key:literal => $($f:ident).+),* $(,)?) => {
                match name {
                    $($key => self.$($f).+ = num(name, value)?,)*
                    _ => return Err(format!("no setting {name}")),
                }
            };
        }
        fields!(
            "radius_km" => radius_km,
            "n" => n,
            "plates" => plates,
            "eras" => eras,
            "era_myr" => era_myr,
            "steps" => steps,
            "continental_share" => continental_share,
            "land_share" => land_share,
            "supercontinents" => supercontinents,
            "hotspots" => hotspots,
            "speed_min_km" => speed_min_km,
            "speed_max_km" => speed_max_km,
            "disperse" => disperse,
            "split_chance" => split_chance,
            "belt_km" => belt_km,
            "belt_keep" => belt_keep,
            "arc_km" => arc_km,
            "arc_width_km" => arc_width_km,
            "arc_yield_km" => arc_yield_km,
            "arc_whole" => arc_whole,
            "arc_bump_m" => arc_bump_m,
            "shorten" => shorten,
            "shorten_share" => shorten_share,
            "shorten_km" => shorten_km,
            "shorten_width_km" => shorten_width_km,
            "rift_km" => rift_km,
            "weld_km2" => weld_km2,
            "weld_step_km2" => weld_step_km2,
            "relax_myr" => relax_myr,
            "swell_m" => swell_m,
            "rough_m" => rough_m,
            "crust_noise_km" => crust_noise_km,
            "hotspot_km_per_era" => hotspot_km_per_era,
            "hotspot_width_km" => hotspot_width_km,
            "volcano" => volcano,
            "climate.n" => climate.n,
            "climate.era_n" => climate.era_n,
            "climate.tilt_deg" => climate.tilt_deg,
            "climate.squeeze" => climate.squeeze,
            "climate.moisture_km" => climate.moisture_km,
            "climate.pickup_km" => climate.pickup_km,
            "climate.inland_km" => climate.inland_km,
            "climate.monsoon_km" => climate.monsoon_km,
            "climate.itcz_sea_deg" => climate.itcz_sea_deg,
            "climate.itcz_land_deg" => climate.itcz_land_deg,
            "climate.belts_swing_deg" => climate.belts_swing_deg,
            "climate.monsoon" => climate.monsoon,
            "climate.maritime_c" => climate.maritime_c,
            "climate.recycle" => climate.recycle,
            "climate.lapse_c_km" => climate.lapse_c_km,
            "climate.lift" => climate.lift,
            "climate.lift_dry_m" => climate.lift_dry_m,
            "climate.lee" => climate.lee,
            "climate.cold_current_c" => climate.cold_current_c,
            "climate.warm_current_c" => climate.warm_current_c,
            "climate.current_km" => climate.current_km,
            "climate.ice_c" => climate.ice_c,
            "climate.ice_snow_mm" => climate.ice_snow_mm,
            "climate.glacial_c" => climate.glacial_c,
            "climate.glacial_sea_m" => climate.glacial_sea_m,
            "climate.ice_spread_c" => climate.ice_spread_c,
            "climate.ice_spread_km" => climate.ice_spread_km,
            "climate.ice_keep_c" => climate.ice_keep_c,
            "climate.hothouse_c" => climate.hothouse_c,
            "climate.icehouse_c" => climate.icehouse_c,
            "climate.warmth_c" => climate.warmth_c,
            "climate.rain" => climate.rain,
            "rock.shelf_m" => rock.shelf_m,
            "rock.basin_m" => rock.basin_m,
            "rock.rift_m" => rock.rift_m,
            "rock.foreland_m" => rock.foreland_m,
            "rock.low_m" => rock.low_m,
            "rock.low_top_m" => rock.low_top_m,
            "rock.basin_deep_m" => rock.basin_deep_m,
            "rock.pelagic_m" => rock.pelagic_m,
            "rock.wear" => rock.wear,
            "rock.wear_above_m" => rock.wear_above_m,
            "rock.fold_km" => rock.fold_km,
            "rock.slate_km" => rock.slate_km,
            "rock.bake_km" => rock.bake_km,
            "rock.arc_km" => rock.arc_km,
            "rock.lava_m_per_km" => rock.lava_m_per_km,
            "rock.shut_in" => rock.shut_in,
            "rock.muddy" => rock.muddy,
            "rock.warm_sea_c" => rock.warm_sea_c,
            "rock.chalk_c" => rock.chalk_c,
            "rock.merge_m" => rock.merge_m,
            "rock.coal" => rock.coal,
            "rock.riches" => rock.riches,
            "rock.oil" => rock.oil,
            "rock.strip" => rock.strip,
            "wear.n_mid" => wear.n_mid,
            "wear.n_fine" => wear.n_fine,
            "wear.steps_coarse" => wear.steps_coarse,
            "wear.steps_mid" => wear.steps_mid,
            "wear.steps_fine" => wear.steps_fine,
            "wear.myr_coarse" => wear.myr_coarse,
            "wear.myr_mid" => wear.myr_mid,
            "wear.myr_fine" => wear.myr_fine,
            "wear.k" => wear.k,
            "wear.m" => wear.m,
            "wear.uplift" => wear.uplift,
            "wear.uplift_max" => wear.uplift_max,
            "wear.subside" => wear.subside,
            "wear.lift_myr" => wear.lift_myr,
            "wear.deposit" => wear.deposit,
            "wear.creep" => wear.creep,
            "wear.max_slope" => wear.max_slope,
            "wear.rough" => wear.rough,
            "wear.lake_min_m" => wear.lake_min_m,
            "wear.river_q" => wear.river_q,
            "wear.width_a" => wear.width_a,
            "wear.width_b" => wear.width_b,
            "wear.depth_c" => wear.depth_c,
            "wear.depth_f" => wear.depth_f,
            "wear.wander" => wear.wander,
            "wear.delta" => wear.delta,
            "wear.front_deg" => wear.front_deg,
            "ice.on" => ice.on,
            "ice.cycles" => ice.cycles,
            "ice.glacial_share" => ice.glacial_share,
            "ice.melt_mm" => ice.melt_mm,
            "ice.days_c" => ice.days_c,
            "ice.snow_c" => ice.snow_c,
            "ice.glen" => ice.glen,
            "ice.rounds" => ice.rounds,
            "ice.max_m" => ice.max_m,
            "ice.min_m" => ice.min_m,
            "ice.carve" => ice.carve,
            "ice.slide" => ice.slide,
            "ice.floor_m" => ice.floor_m,
            "ice.deepest_m" => ice.deepest_m,
            "ice.till" => ice.till,
            "ice.till_max_m" => ice.till_max_m,
            "ice.fill_m" => ice.fill_m,
            "ice.river_fill" => ice.river_fill,
            "ice.sawtooth" => ice.sawtooth,
            "ice.wave_km" => ice.wave_km,
            "ice.moraine_m" => ice.moraine_m,
            "ice.loess_m" => ice.loess_m,
            "ice.loess_km" => ice.loess_km,
            "ice.fine" => ice.fine,
            "ice.channel" => ice.channel,
            "ice.wave_base_m" => ice.wave_base_m,
            "ice.one_climate" => ice.one_climate,
            "deep.on" => deep.on,
            "deep.time" => deep.time,
            "deep.stretches" => deep.stretches,
            "deep.steps" => deep.steps,
            "deep.soft" => deep.soft,
            "deep.rebound" => deep.rebound,
            "deep.flex_km" => deep.flex_km,
            "deep.flex_sea_km" => deep.flex_sea_km,
            "deep.shelf_km" => deep.shelf_km,
            "deep.shelf_top_m" => deep.shelf_top_m,
            "deep.delta" => deep.delta,
            "deep.pit_m" => deep.pit_m,
            "deep.leave_fine" => deep.leave_fine,
            "deep.fine_rebound" => deep.fine_rebound,
            "deep.one_climate" => deep.one_climate,
            "deep.hand_km" => deep.hand_km,
            "deep.hand_sea" => deep.hand_sea,
            "deep.rise" => deep.rise,
            "deep.young" => deep.young,
            "deep.spill" => deep.spill,
            "deep.water" => deep.water,
            "deep.rock" => deep.rock,
            "deep.ocean" => deep.ocean,
            "deep.foreland_km" => deep.foreland_km,
            "deep.cover" => deep.cover,
        );
        Ok(())
    }
}
