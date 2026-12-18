//! Record a run as yearly snapshots and pack it for the viewer.
//!
//! The export is one binary container: a JSON header (names, events, firm
//! histories, array layout) followed by raw typed arrays. Map layers are stored
//! layer-major so consecutive years of the same layer sit next to each other and
//! compress well.

use isostate_globe::m;
use serde::{Serialize, Serializer, ser::SerializeMap};
use serde_json::{Value, json};

use crate::content::Content;
use crate::land::USE_WILD;
use crate::params::Params;
use crate::state::{Event, State};
use crate::world::World;

pub const LAYERS: [&str; 9] = ["use", "inten", "rent", "trans", "catch", "dist", "mix_a", "mix_b", "mix_s"];

/// towns: three more layers, kept by every run since the towns keep their
/// ground (an older file may have none of them). One byte per cell and year, as the nine above:
///
/// - `built`: the year the cell joined its town less `BUILT_YEAR0`, in steps
///   of `TownBytes::built_step` years, held to 1 to 255; 0 where the cell is
///   not town ground. The step is as long as the run needs, so that no year
///   it plays is past the byte's end (one year to 1900, two to 2155, three
///   to 2410, and so on);
/// - `res`: the cell's residents, in units of `TownBytes::res_unit` people (255
///   at the most);
/// - `works`: the share of the cell under works, 0 to 255, on every cell, town
///   ground included.
pub const TOWN_LAYERS: [&str; 3] = ["built", "res", "works"];
/// ground (docs/rules/ground.md): four more layers, kept only by a record past
/// 1900 (the second layout of `TownBytes`) whose run counts room by what is
/// built, so that the picture can build each lot of a town by
/// what the simulation says of its square. One byte a cell and year:
///
/// - `dens`: how densely the square is built (`GroundState::dens`), 1 plus
///   hundredths above 1 (`dens_byte`); 0 where the cell is not town ground;
/// - `value`: its land value (`ground::land_value`), on a scale of twentieths
///   of a doubling from a sixteenth (`value_byte`); 0 where it is not known
///   (not town ground, or a year before the rule took over);
/// - `fill` (since 21 November 2026): the share of the square's ground its
///   buildings stand on, counted by room against a square built whole at the
///   ceiling (`ground::built_share`), in 250ths, at least 1; 0 where the cell
///   is not town ground. A square a town filled whole when it took it
///   stands on all of it but its park; any other on as much
///   as its age has filled in (a fifth the year it joins, most of it after
///   thirty years). The works' share is apart, in `works`;
/// - `park`: the share of the square kept open as a park, in 250ths (0: none).
///   The park is the last of the square's ground to fill.
pub const GROUND_LAYERS: [&str; 4] = ["dens", "value", "fill", "park"];

/// The land hands' layer (`hands` in `run.bin`, since 4 December 2026): the
/// hands that work each square's land as the year ends (`State::cell_labor`:
/// the farms', the pastures', the woods' and the diggings' together), one
/// byte a square and year, on a scale of logarithms so that a colony's
/// thinnest worked square and a crowded farm both read to within a tenth.
///
/// - 0: no hands, or fewer than `HANDS_FLOOR`, a 1,024th of a hand (a square
///   with less than 0.00094, half a step below it, is written 0);
/// - 1 to 255: `HANDS_FLOOR` times 2 to the power of (byte - 1) /
///   `HANDS_STEPS`, so each step is a tenth of a doubling, 7.2 per cent, and
///   a figure is read back within half a step, 3.5 per cent of itself. 255 is
///   43,237 hands, and a square with more is written as 255.
///
/// On island 7 run to 2050 (4 December 2026) the squares held from 0.0005
/// hands (a few squares after 2000, which read as none) to 6,208 (the most
/// worked square, from landfall), and the colony's thinnest in its first years 0.0045.
/// A record made before the layer has no `hands` array: a reader takes the
/// hands there as not known, not as none.
pub const HANDS_FLOOR: f64 = 1.0 / 1024.0;
/// Steps of the `hands` byte to a doubling.
pub const HANDS_STEPS: f64 = 10.0;

/// The `hands` byte of a square worked by `h` hands.
pub fn hands_byte(h: f64) -> u8 {
    // below the floor by more than half a step is none
    if !(h.is_finite() && h >= HANDS_FLOOR * m::exp2(-0.5 / HANDS_STEPS)) {
        return 0;
    }
    to_u8((1.0 + (m::log2(h / HANDS_FLOOR) * HANDS_STEPS).round_ties_even()).clamp(1.0, 255.0))
}

/// The hands a `hands` byte stands for (0 for 0).
pub fn hands_of_byte(b: u8) -> f64 {
    if b == 0 { 0.0 } else { HANDS_FLOOR * m::exp2((b as f64 - 1.0) / HANDS_STEPS) }
}

/// The year's `hands` layer: one byte a square, 0 on the sea.
pub fn hands_layer(st: &State) -> Vec<u8> {
    (0..st.N).map(|c| if st.world.land[c] { hands_byte(st.cell_labor.get(c).copied().unwrap_or(0.0)) } else { 0 }).collect()
}

/// The `fill` byte of a square of town ground built on `share` of its ground.
pub fn fill_byte(share: f64) -> u8 {
    to_u8((share.clamp(0.0, 1.0) * 250.0).round_ties_even().max(1.0))
}

/// The `park` byte of a square kept `share` open.
pub fn park_byte(share: f64) -> u8 {
    to_u8((share.clamp(0.0, 1.0) * 250.0).round_ties_even())
}
/// `built` counts years from here, in steps of `TownBytes::built_step`.
pub const BUILT_YEAR0: i64 = 1645;

/// The `dens` byte of a town cell built up `d` times its room of 1900.
pub fn dens_byte(d: f64) -> u8 {
    to_u8((1.0 + (d - 1.0).max(0.0) * 100.0).round_ties_even().clamp(1.0, 255.0))
}

/// The `value` byte of a land value `v` (0 for none).
pub fn value_byte(v: f64) -> u8 {
    if v.is_finite() && v > 0.0 { to_u8((1.0 + ((m::log2(v) + 4.0) * 20.0).round_ties_even()).clamp(1.0, 255.0)) } else { 0 }
}
/// People to one step of `res` in a record of the first layout (to 1900).
pub const RES_UNIT: f64 = 8.0;

/// How a record packs the towns' layers and the rent into their bytes, by the
/// year its run ends (`meta.town_bytes` in `run.bin`; longrun,
/// docs/rules/longrun.md, "The record past 1900").
///
/// The first layout, for a run to 1900 (every game, and every record made
/// before the layout had a number): `built` in single years from
/// `BUILT_YEAR0`, which reach 1900; residents in eights, which reach 2,040;
/// the rent byte in 1750's money. The second, for a run past 1900: `built` in
/// steps of two years, which reach 2155; residents in sixteens, which reach
/// 4,080; and the rent byte on the rent over the year's anchor
/// (`longrun::anchor`), which the record keeps as `rent_scale` so that a
/// reader can give the rent in money.
///
/// A run past 2155 (since 10 December 2026) has the second layout with
/// `built` in longer steps (`step`): the fewest whole years with which 255
/// steps from `BUILT_YEAR0` reach its end year, three to 2410, five to 2920
/// (a run of a thousand years), so that a year the run plays never falls
/// past the byte's end. Until then a cell that joined its town after 2155
/// would have been written as 2155. The record says the step in its header
/// (`meta.built_step`) where it is not the layout's own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TownBytes {
    /// 1 or 2; 0 is read as 1.
    pub version: u8,
    /// Years to one step of `built` where they are not the layout's own (one
    /// in the first, two in the second); 0: the layout's own.
    pub step: u8,
}

impl TownBytes {
    pub const FIRST: TownBytes = TownBytes { version: 1, step: 0 };
    pub const SECOND: TownBytes = TownBytes { version: 2, step: 0 };

    /// The layout of a record that ends in `end_year`.
    pub fn of(end_year: i64) -> TownBytes {
        if end_year <= BUILT_YEAR0 + 255 {
            TownBytes::FIRST
        } else if end_year <= BUILT_YEAR0 + 2 * 255 {
            TownBytes::SECOND
        } else {
            // the fewest whole years a step with which 255 of them reach the end
            let step = (end_year - BUILT_YEAR0 + 254) / 255;
            TownBytes { version: 2, step: step.min(255) as u8 }
        }
    }

    pub fn second(self) -> bool {
        self.version >= 2
    }

    /// Years to one step of `built`.
    pub fn built_step(self) -> i64 {
        if self.step > 0 {
            self.step as i64
        } else if self.second() {
            2
        } else {
            1
        }
    }

    /// People to one step of `res`.
    pub fn res_unit(self) -> f64 {
        if self.second() { 2.0 * RES_UNIT } else { RES_UNIT }
    }

    /// The `built` byte of a cell that joined its town in `year`: a year that
    /// falls between two steps is written as the step before it.
    pub fn built_byte(self, year: i64) -> u8 {
        (year - BUILT_YEAR0).div_euclid(self.built_step()).clamp(1, 255) as u8
    }

    /// The year a `built` byte stands for (None for 0, not town ground).
    pub fn built_year(self, b: u8) -> Option<i64> {
        (b > 0).then(|| BUILT_YEAR0 + self.built_step() * b as i64)
    }

    /// The `res` byte of a cell with `people` on it.
    pub fn res_byte(self, people: f64) -> u8 {
        to_u8((people / self.res_unit()).round_ties_even().clamp(0.0, 255.0))
    }
}

/// Display classes for the map. Each cell is drawn as a patchwork of its two
/// largest classes, so mixed land shows as mixed land instead of one colour.
/// A sector's card in the content names its class (`Content::sector_class`),
/// and the record writes it beside the sector's name; sea, industry, urban and
/// derelict are the map's own.
pub const DISP: [&str; 12] =
    ["sea", "farm", "pasture", "wood", "heath", "quarry", "claypit", "ironmine", "coalmine", "industry", "urban", "derelict"];

/// Top two display classes per cell and the share of the first.
///
/// Quarries and mines (the sectors whose card says `digs`) take land in the
/// model, but most of it is rough ground around the workings, so only part of
/// their share is drawn as diggings. Wild land shows as wood or heath
/// depending on its tree cover.
pub fn display_mix(st: &State, C: &Content) -> (Vec<u8>, Vec<u8>, Vec<u8>) {
    let (N, NS) = (st.N, C.NS);
    let nd = DISP.len();
    let mut a_out = vec![0u8; N];
    let mut b_out = vec![0u8; N];
    let mut s_out = vec![0u8; N];
    let mut D = vec![0.0f64; nd];
    // mines: under the mechanism a working's share is all pit head and spoil
    let (dig, rough) = crate::mines::display_split(st);
    for c in 0..N {
        D.iter_mut().for_each(|v| *v = 0.0);
        let ks = st.cell_K_share[c].clamp(0.0, 1.0);
        let mut tot = 0.0;
        for r in 0..=NS {
            tot += st.lam[(r, c)];
        }
        let scale = if tot > 0.0 { (1.0 - ks) / tot.max(1e-12) } else { 0.0 };
        for s in 0..NS {
            let share = st.lam[(s, c)] * scale;
            let class = C.sector_class[s] as usize;
            if C.sector_digs[s] {
                D[class] += dig * share;
                D[4] += rough * share;
            } else {
                D[class] += share;
            }
        }
        let pot = st.world.forest_pot[c].max(1e-6);
        let woody = ((st.cover[c] / pot - 0.3) / 0.4).clamp(0.0, 1.0);
        let wild = st.lam[(NS, c)] * scale + if tot > 0.0 { 0.0 } else { 1.0 - ks };
        D[3] += wild * woody;
        D[4] += wild * (1.0 - woody);
        D[9] += ks;
        let urban = st.urban[c];
        let der = st.derelict_timer[c] > 0;
        if urban {
            D.iter_mut().for_each(|v| *v = 0.0);
            D[10] = 1.0;
        }
        if der && !urban {
            D.iter_mut().for_each(|v| *v = 0.0);
            D[11] = 1.0;
        }
        if !st.world.land[c] {
            D.iter_mut().for_each(|v| *v = 0.0);
            D[0] = 1.0;
        }
        // the two largest classes, ties to the lower index (a stable descending sort)
        let mut a = 0;
        for k in 1..nd {
            if D[k] > D[a] {
                a = k;
            }
        }
        let mut b = if a == 0 { 1 } else { 0 };
        for k in 0..nd {
            if k != a && D[k] > D[b] {
                b = k;
            }
        }
        let (da, db) = (D[a], D[b]);
        let sh = if db > 0.02 { da / (da + db).max(1e-12) } else { 1.0 };
        let b = if db > 0.02 { b } else { a };
        a_out[c] = a as u8;
        b_out[c] = b as u8;
        s_out[c] = (sh * 255.0).round_ties_even() as u8;
    }
    (a_out, b_out, s_out)
}

/// One project's progress in a yearly snapshot.
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct ProjectSnap {
    pub a: usize,
    pub b: usize,
    pub done: f64,
}

/// Yearly snapshots (`rec` in Python). Layers are `[year * N + cell]` in `LAYERS` order.
#[derive(Clone, Debug, Default)]
pub struct Record {
    pub n_years: usize,
    pub N: usize,
    pub T: usize,
    pub layers: Vec<Vec<u8>>,
    pub town_active: Vec<u8>,
    pub town_pop: Vec<f32>,
    pub town_urban: Vec<f32>,
    pub town_wage: Vec<f32>,
    pub town_y: Vec<f32>,
    // (each town's prices are the books', `acct_goods`'s `price`, with the year's low and high:
    // until 18 December 2026 the record kept them again here, a float for every town's place,
    // good and year, `town_price`; docs/designs/map-views.md, "What must be kept")
    /// `[(year * T + town) * NT + tech]`
    pub town_know: Vec<u8>,
    /// Per year: the firms alive and their capacity.
    pub firm_K: Vec<(Vec<usize>, Vec<f32>)>,
    pub projects: Vec<Vec<ProjectSnap>>,
    /// harvest: each town's harvest against an average year, `[year * T + town]`,
    /// and the country's, `[year]`. Empty unless the mechanism is on.
    pub town_harvest: Vec<f32>,
    pub harvest: Vec<f32>,
    /// towns: the `TOWN_LAYERS`, laid out as `layers` is (empty while no town ground is kept).
    pub town_layers: Vec<Vec<u8>>,
    /// mines: every working there is or has been, year by year. Empty unless the
    /// mechanism is on.
    pub workings: Vec<Vec<crate::mines::Working>>,
    /// How the towns' layers and the rent are packed (by the run's end year).
    pub town_bytes: TownBytes,
    /// Under the second layout: each year's anchor, which that year's rent
    /// byte was taken over (empty under the first).
    pub rent_scale: Vec<f32>,
    /// ground: the `GROUND_LAYERS`, laid out as `layers` is (empty unless
    /// `ground_kept`).
    pub ground_layers: Vec<Vec<u8>>,
    /// traffic (docs/rules/traffic.md): `way_goods`, a byte a link `[year][cell][4]`,
    /// and `way_mode`, a byte a square `[year][cell]` (empty unless `traffic.enabled`).
    pub way_goods: Vec<u8>,
    pub way_mode: Vec<u8>,
    /// squares (docs/rules/squares.md, "In the record"): the log of the
    /// squares, each year's changes in order of `Change::at`; year k's are
    /// `squares[squares_first[k] .. squares_first[k + 1]]` (both empty unless
    /// the run keeps its squares).
    pub squares: Vec<crate::squares::Change>,
    pub squares_first: Vec<u32>,
    /// squares, layout 3: the holdings' log, each year's bytes
    /// (`squares::encode_holds`), year k's `sq_hold[sq_hold_first[k] .. sq_hold_first[k + 1]]`.
    pub sq_hold: Vec<u8>,
    pub sq_hold_first: Vec<u32>,
    /// courses (docs/rules/courses.md): the ways' log, each year's bytes
    /// (`courses::encode_year`), laid out as the holdings' (both empty unless
    /// the run keeps its courses).
    pub way_log: Vec<u8>,
    pub way_first: Vec<u32>,
    /// the railway's course (docs/rules/railways.md): the rail log, each
    /// year's bytes in the ways' log's layout, laid out as the ways' log (both
    /// empty unless the roads' courses are kept).
    pub rail_log: Vec<u8>,
    pub rail_first: Vec<u32>,
    /// The land hands on every square, `hands_byte`, laid out as `layers` is.
    pub hands: Vec<u8>,
    /// births' watchers by town (docs/rules/births.md, "How it works"), `[year *
    /// T + town]`, read by no rule: the year's births; house rent a head in
    /// baskets, the year's mean; and the women of 15 to 44's mean living over
    /// the living they grew up in, `y / raised` (not a number where there
    /// were none). Empty unless the people are kept by age. A record made
    /// before 4 December 2026 has none of the three arrays.
    pub town_births: Vec<f32>,
    pub town_rent: Vec<f32>,
    pub town_y_raised: Vec<f32>,
    /// The machines for tasks (docs/rules/tasks.md), by year, town and use
    /// (`[(year * T + town) * U + use]`, U the uses of the content's table;
    /// empty while the rule is off), as the year's end leaves them, which is
    /// what the next year's months read (`use_known`): the rungs of the
    /// use's ladder the town knows, and the use's quality there (not a number
    /// where it knows none). Read by no rule. Since 10 December 2026, for the
    /// stages of step 4 ("knowledge and the clock"), which give each use a
    /// ladder of rungs and each town its own quality; until then a use has one
    /// rung, itself, known in every town once the island has found it, and
    /// one quality for the island.
    pub use_rungs: Vec<u8>,
    pub use_quality: Vec<f32>,
    /// routes (routes.rs; docs/rules/traffic.md, "Routes"): the paths the year's goods took,
    /// each year's steps of the towns' trees that are new or changed (`RouteBook::log`), year
    /// k's `route_log[route_first[k] .. route_first[k + 1]]` (both empty unless the traffic is
    /// kept). A record made before 18 December 2026 has neither.
    pub route_log: Vec<u8>,
    pub route_first: Vec<u32>,
    /// migration (docs/rules/people.md, "Migration"): each year's people who moved from one
    /// town to another, the `MOVE_MOST` largest pairs of at least `MOVE_FLOOR`, the settlers
    /// who came by ship to each port, from `FROM_SEA` (docs/rules/immigration.md), and all who
    /// moved from town to town, from `FROM_SEA` to `FROM_SEA`, as (from, to, people); year k's
    /// `moves[moves_first[k] .. moves_first[k + 1]]`. A record made before 18 December 2026
    /// has neither.
    pub moves: Vec<(u16, u16, f32)>,
    pub moves_first: Vec<u32>,
    /// owners (docs/rules/owners.md): each year's squares whose great family changed, as
    /// (square, family or -1 for none), laid out as `moves` (both empty in a game with no great
    /// families); and every square's family as the log last told it, to find the next year's
    /// changes.
    pub owner_log: Vec<(u32, i16)>,
    pub owner_first: Vec<u32>,
    pub owner_told: Vec<i16>,
}

/// migration: the town a settler's arc comes from where they came by ship.
pub const FROM_SEA: u16 = u16::MAX;
/// migration: the fewest people a year from one town to another the record keeps, and the
/// most pairs of towns a year, the largest: the map draws no more arcs than these, and every
/// pair of towns moves a few, so that all of them would weigh many times the rest of the
/// migration in a save (on planet 7 to 1900, a fortieth of the largest pair still let 150
/// pairs a year through, 0.18 MB). All who moved are kept as one row.
pub const MOVE_FLOOR: f64 = 1.0;
pub const MOVE_MOST: usize = 60;

/// Whether a record keeps the `GROUND_LAYERS`: one past 1900 of a run whose
/// towns keep their ground and count their room by what is built.
pub fn ground_kept(P: &Params, tb: TownBytes) -> bool {
    tb.second() && P.ground.enabled
}

impl Record {
    pub fn layer(&self, name: &str) -> &[u8] {
        &self.layers[LAYERS.iter().position(|&l| l == name).unwrap()]
    }

    /// One of the `TOWN_LAYERS`, if the run kept them.
    pub fn town_layer(&self, name: &str) -> Option<&[u8]> {
        let k = TOWN_LAYERS.iter().position(|&l| l == name)?;
        self.town_layers.get(k).map(|l| &l[..])
    }
}

pub fn init(st: &State, C: &Content, P: &Params, n_years: usize) -> Record {
    let (N, T) = (st.N, st.T_max);
    Record {
        n_years,
        N,
        T,
        town_layers: (0..TOWN_LAYERS.len()).map(|_| vec![0u8; n_years * N]).collect(),
        layers: (0..LAYERS.len()).map(|_| vec![0u8; n_years * N]).collect(),
        town_active: vec![0; n_years * T],
        town_pop: vec![0.0; n_years * T],
        town_urban: vec![0.0; n_years * T],
        town_wage: vec![0.0; n_years * T],
        town_y: vec![0.0; n_years * T],
        town_know: vec![0; n_years * T * C.NT],
        firm_K: Vec::new(),
        projects: Vec::new(),
        town_harvest: Vec::new(),
        harvest: Vec::new(),
        workings: Vec::new(),
        town_bytes: TownBytes::of(C.end_year),
        rent_scale: if TownBytes::of(C.end_year).second() { vec![1.0; n_years] } else { Vec::new() },
        ground_layers: if ground_kept(P, TownBytes::of(C.end_year)) { (0..GROUND_LAYERS.len()).map(|_| vec![0u8; n_years * N]).collect() } else { Vec::new() },
        way_goods: if P.traffic.enabled { vec![0u8; n_years * N * 4] } else { Vec::new() },
        way_mode: if P.traffic.enabled { vec![0u8; n_years * N] } else { Vec::new() },
        squares: Vec::new(),
        squares_first: if P.squares.enabled { vec![0; n_years + 1] } else { Vec::new() },
        sq_hold: Vec::new(),
        sq_hold_first: if P.squares.enabled { vec![0; n_years + 1] } else { Vec::new() },
        way_log: Vec::new(),
        way_first: if crate::courses::active(st, P) { vec![0; n_years + 1] } else { Vec::new() },
        rail_log: Vec::new(),
        rail_first: if crate::courses::active(st, P) { vec![0; n_years + 1] } else { Vec::new() },
        hands: vec![0u8; n_years * N],
        town_births: vec![0.0; n_years * T],
        town_rent: vec![f32::NAN; n_years * T],
        town_y_raised: vec![f32::NAN; n_years * T],
        use_rungs: vec![0; n_years * T * kept_uses(C)],
        use_quality: vec![f32::NAN; n_years * T * kept_uses(C)],
        route_log: Vec::new(),
        route_first: if P.traffic.enabled { vec![0; n_years + 1] } else { Vec::new() },
        moves: Vec::new(),
        moves_first: vec![0; n_years + 1],
        owner_log: Vec::new(),
        owner_first: if P.n_families > 0 { vec![0; n_years + 1] } else { Vec::new() },
        owner_told: Vec::new(),
    }
}

/// The uses of the machines for tasks the record keeps, by town and year
/// (`use_rungs`, `use_quality`): every use of the content's table.
pub fn kept_uses(C: &Content) -> usize {
    C.tasks.uses.len()
}

/// Use `u` in town `t` as the year's end leaves it: the rungs of its ladder
/// the town knows, and its quality there (not a number where it knows none).
/// A use is known in a town that stands once the island has found the use
/// (as `tasks` prices it there). Off, a use is one
/// rung, itself, at the island's one quality (`TasksState::quality`, before
/// `tasks.dial` and the use's `scale`). Under `tasks.rungs` (docs/rules/tasks.md,
/// "Rungs") it is the rungs whose idea the town knows past `ladder::USE`
/// (`ladder::known`), at the town's own quality (`TasksState::town_quality`).
pub fn use_known(st: &State, C: &Content, P: &Params, t: usize, u: usize) -> (u8, f32) {
    let known = st.town_active.get(t).copied().unwrap_or(false)
        && st.tasks.found.get(u).is_some_and(|&y| y >= 0)
        && u < C.tasks.uses.len();
    if P.tasks.rungs {
        return match C.tasks.uses.get(u) {
            Some(us) if known => (crate::ladder::known(&us.rungs, |i| st.know[(t, i)]) as u8, crate::tasks::quality_in(st, P, t, u) as f32),
            _ => (0, f32::NAN),
        };
    }
    match st.tasks.quality.get(u) {
        Some(&q) if known => (1, q as f32),
        _ => (0, f32::NAN),
    }
}

/// squares: year k's changes into the log (`SquareBook::changes`, those of
/// the year's end just past). A year written again replaces what it had, and
/// the years after it are left with none until they come.
pub fn squares_snapshot(rec: &mut Record, st: &State, k: usize) {
    if rec.squares_first.len() < k + 2 || !st.sq.kept() {
        return;
    }
    let from = rec.squares_first[k] as usize;
    rec.squares.truncate(from);
    rec.squares.extend_from_slice(&st.sq.changes);
    let to = rec.squares.len() as u32;
    rec.squares_first[k + 1..].iter_mut().for_each(|f| *f = to);
    bytes_snapshot(&mut rec.sq_hold, &mut rec.sq_hold_first, &st.sq.holds, k);
}

/// A year's bytes of a log kept as one array and where each year begins
/// (`sq_hold`, `way_log`): year k's replace what it had, and the years after
/// it are left with none until they come.
fn bytes_snapshot(log: &mut Vec<u8>, first: &mut [u32], year: &[u8], k: usize) {
    if first.len() < k + 2 {
        return;
    }
    log.truncate(first[k] as usize);
    log.extend_from_slice(year);
    let to = log.len() as u32;
    first[k + 1..].iter_mut().for_each(|f| *f = to);
}

/// A year's rows of a log kept as one list and where each year begins (`moves`, `owner_log`):
/// year k's replace what it had, and the years after it are left with none until they come.
fn rows_snapshot<T: Clone>(log: &mut Vec<T>, first: &mut [u32], year: &[T], k: usize) {
    if first.len() < k + 2 {
        return;
    }
    log.truncate(first[k] as usize);
    log.extend_from_slice(year);
    let to = log.len() as u32;
    first[k + 1..].iter_mut().for_each(|f| *f = to);
}

/// migration: the year's largest moves from town to town (`MOVE_FLOOR`, `MOVE_MOST`), the
/// settlers who came by ship to each port, from `FROM_SEA`, and all who
/// moved from town to town, from `FROM_SEA` to `FROM_SEA`.
pub fn year_moves(st: &State, P: &Params, year: i64) -> Vec<(u16, u16, f32)> {
    let mut out = Vec::new();
    if let Some(act) = crate::chronicle::movers(st, year) {
        let flow = &st.migration_flow;
        let mut all = 0.0f64;
        let mut pairs = Vec::new();
        for (i, &a) in act.iter().enumerate() {
            for (j, &b) in act.iter().enumerate() {
                let f = flow[(i, j)];
                if i != j {
                    all += f;
                }
                if i != j && f >= MOVE_FLOOR {
                    pairs.push((a as u16, b as u16, f));
                }
            }
        }
        // the largest, and of two alike the first town's (a stable sort keeps the towns' order)
        pairs.sort_by(|x, y| y.2.total_cmp(&x.2));
        pairs.truncate(MOVE_MOST);
        pairs.sort_by_key(|p| (p.0, p.1));
        out.extend(pairs.into_iter().map(|(a, b, f)| (a, b, f as f32)));
        if all > 0.0 {
            out.push((FROM_SEA, FROM_SEA, all as f32));
        }
    }
    if P.immigration.enabled && st.immigration.years.last().is_some_and(|y| y.0 == year) {
        for (t, &n) in st.immigration.came.iter().enumerate() {
            if n > 0.0 {
                out.push((FROM_SEA, t as u16, n as f32));
            }
        }
    }
    out
}

/// courses: year k's changes into the ways' log (`CourseBook::log`).
pub fn courses_snapshot(rec: &mut Record, st: &State, k: usize) {
    if !st.wc.kept() {
        return;
    }
    bytes_snapshot(&mut rec.way_log, &mut rec.way_first, &st.wc.log, k);
    // the railway's course: the points and courses of lines promoted this year
    if st.rc.kept() {
        bytes_snapshot(&mut rec.rail_log, &mut rec.rail_first, &st.rc.log, k);
    }
}

fn to_u8(x: f64) -> u8 {
    x as u8
}

/// The nine map layers of the current year, one byte per cell each, in `LAYERS`
/// order (what `snapshot` records for the year). The rent byte is taken on
/// the rent over `rent_scale`, which is 1 in a record of the first layout.
pub fn layers(st: &State, C: &Content, rent_scale: f64) -> Vec<Vec<u8>> {
    let N = st.N;
    let mut inten: Vec<f64> = st.cell_labor.iter().map(|&l| (l / 45.0).clamp(0.0, 1.0)).collect();
    for c in 0..N {
        let u = st.land_use[c];
        if u == st.uses.industry {
            inten[c] = st.cell_K_share[c].clamp(0.05, 1.0);
        }
        if u == st.uses.urban {
            inten[c] = (st.urban_res[c] / st.urban_density.max(1.0)).clamp(0.05, 1.0);
        }
        if u == USE_WILD {
            inten[c] = st.cover[c];
        }
    }
    let (mix_a, mix_b, mix_s) = display_mix(st, C);
    let mut trans: Vec<u8> = (0..N).map(|c| st.road[c].min(3) + if st.rail[c] > 0 { 4 } else { 0 }).collect();
    // canals (docs/rules/canals.md): 16 marks a cell with a canal open and 32 one
    // being dug (the layer is empty while they are off); 8 stays a railway building
    for (t, &c) in trans.iter_mut().zip(&st.canal) {
        if c > 0 {
            *t |= 16;
        }
    }
    // highways (docs/rules/highways.md): 64 marks a trunk road, 128 a bypass
    crate::highways::mark(st, &mut trans);
    for pr in &st.projects {
        // a road works (a bridge's or the state's) is not a railway building
        if pr.way == crate::ways::ROAD {
            continue;
        }
        let bit = if pr.way == crate::ways::CANAL { 32 } else { 8 };
        for &c in &pr.new {
            trans[c] |= bit;
        }
    }
    let mut out: Vec<Vec<u8>> = (0..LAYERS.len()).map(|_| vec![0u8; N]).collect();
    for c in 0..N {
        let rent = st.cell_rent[c] / rent_scale;
        let lr = m::log10(rent.max(1e-3));
        let rent_byte = if rent > 1e-3 { to_u8((((lr + 3.0) / 6.0).clamp(0.0, 1.0) * 255.0).round_ties_even()) } else { 0 };
        let d = if st.dcatch[c].is_finite() { st.dcatch[c] } else { 63.75 };
        let values = [
            st.land_use[c],
            to_u8((inten[c] * 255.0).round_ties_even()),
            rent_byte,
            trans[c],
            (st.catch[c] + 1) as u8,
            to_u8((d * 4.0).clamp(0.0, 255.0).round_ties_even()),
            mix_a[c],
            mix_b[c],
            mix_s[c],
        ];
        for (layer, v) in out.iter_mut().zip(values) {
            layer[c] = v;
        }
    }
    out
}

/// towns: the three `TOWN_LAYERS` of the current year, packed as `tb` says, or
/// None in a run whose towns do not keep their ground.
pub fn town_layers(st: &State, tb: TownBytes) -> Option<Vec<Vec<u8>>> {
    if !crate::towns::kept(st) {
        return None;
    }
    let N = st.N;
    let built = (0..N).map(|c| if st.urban[c] { tb.built_byte(st.town_built[c]) } else { 0 }).collect();
    let res = (0..N).map(|c| tb.res_byte(st.urban_res[c])).collect();
    let works = (0..N).map(|c| to_u8((st.cell_K_share[c].clamp(0.0, 1.0) * 255.0).round_ties_even())).collect();
    Some(vec![built, res, works])
}

/// ground: the four `GROUND_LAYERS` of the current year (`year`, whose yearly
/// step has just run), or None where the
/// record does not keep them (`ground_kept`).
pub fn ground_layers(st: &State, C: &Content, P: &Params, tb: TownBytes, year: i64) -> Option<Vec<Vec<u8>>> {
    if !ground_kept(P, tb) || !crate::towns::kept(st) {
        return None;
    }
    let N = st.N;
    let value = crate::ground::land_value(st, P);
    let dens = (0..N).map(|c| if st.urban[c] { dens_byte(st.ground.dens.get(c).copied().unwrap_or(1.0)) } else { 0 }).collect();
    let value = (0..N).map(|c| if st.urban[c] { value_byte(value[c]) } else { 0 }).collect();
    let fill = (0..N).map(|c| if st.urban[c] { fill_byte(crate::ground::built_share(st, C, P, year, c)) } else { 0 }).collect();
    let park = (0..N).map(|c| if st.urban[c] { park_byte(crate::ground::park_of(st, P, c)) } else { 0 }).collect();
    Some(vec![dens, value, fill, park])
}

/// Knowledge as recorded: 0 to 255.
pub fn know_byte(x: f64) -> u8 {
    to_u8((x.clamp(0.0, 1.0) * 255.0).round_ties_even())
}

pub fn snapshot(rec: &mut Record, st: &State, C: &Content, P: &Params, k: usize) {
    let (N, T, NT) = (st.N, st.T_max, C.NT);
    let base = k * N;
    // longrun: a record past 1900 takes the rent over the year's anchor
    let scale = rent_scale(rec.town_bytes, st, P);
    if let Some(v) = rec.rent_scale.get_mut(k) {
        *v = scale as f32;
    }
    for (dst, src) in rec.layers.iter_mut().zip(layers(st, C, scale)) {
        dst[base..base + N].copy_from_slice(&src);
    }
    // the hands that work each square's land
    if rec.hands.len() >= base + N {
        rec.hands[base..base + N].copy_from_slice(&hands_layer(st));
    }
    // towns: when each cell joined its town, its residents, and the works' share of it
    if !rec.town_layers.is_empty() {
        for (dst, src) in rec.town_layers.iter_mut().zip(town_layers(st, rec.town_bytes).unwrap_or_default()) {
            dst[base..base + N].copy_from_slice(&src);
        }
    }
    // ground: how densely each square is built, and its land value
    if !rec.ground_layers.is_empty() {
        for (dst, src) in rec.ground_layers.iter_mut().zip(ground_layers(st, C, P, rec.town_bytes, C.start_year + k as i64).unwrap_or_default()) {
            dst[base..base + N].copy_from_slice(&src);
        }
    }
    // traffic: what each link carried, and how
    if !rec.way_goods.is_empty() {
        if let Some((goods, mode)) = crate::traffic::layers(st, P) {
            rec.way_goods[base * 4..(base + N) * 4].copy_from_slice(&goods);
            rec.way_mode[base..base + N].copy_from_slice(&mode);
        }
    }
    // routes: the steps of the towns' trees the year's goods went by that are new or changed
    if st.tf.routes.kept() {
        bytes_snapshot(&mut rec.route_log, &mut rec.route_first, &st.tf.routes.log, k);
    }
    // migration: who moved from town to town, and who came by sea
    let moves = year_moves(st, P, C.start_year + k as i64);
    rows_snapshot(&mut rec.moves, &mut rec.moves_first, &moves, k);
    // owners: the squares whose great family changed
    if !rec.owner_first.is_empty() && st.cell_owner.len() == N {
        rec.owner_told.resize(N, -1);
        let changed: Vec<(u32, i16)> = (0..N).filter(|&c| st.cell_owner[c] as i16 != rec.owner_told[c]).map(|c| (c as u32, st.cell_owner[c] as i16)).collect();
        for &(c, o) in &changed {
            rec.owner_told[c as usize] = o;
        }
        rows_snapshot(&mut rec.owner_log, &mut rec.owner_first, &changed, k);
    }
    // squares: what the year's end changed of them
    squares_snapshot(rec, st, k);
    // courses: the places, courses and drawn links the year's end changed
    courses_snapshot(rec, st, k);
    for t in 0..T {
        let act = st.town_active[t];
        rec.town_active[k * T + t] = act as u8;
        rec.town_pop[k * T + t] = st.pop[t] as f32;
        rec.town_urban[k * T + t] = (if act { st.urban_pop[t] } else { 0.0 }) as f32;
        rec.town_wage[k * T + t] = st.wbar[t] as f32;
        rec.town_y[k * T + t] = st.y_ratio[t] as f32;
        for j in 0..NT {
            rec.town_know[(k * T + t) * NT + j] = know_byte(st.know[(t, j)]);
        }
        // births' watchers by town, as the year's step left them
        if rec.town_births.len() >= (k + 1) * T {
            let a = &st.ages;
            rec.town_births[k * T + t] = a.town_births.get(t).copied().unwrap_or(0.0) as f32;
            rec.town_rent[k * T + t] = a.town_rent.get(t).copied().unwrap_or(f64::NAN) as f32;
            rec.town_y_raised[k * T + t] = a.town_y_raised.get(t).copied().unwrap_or(f64::NAN) as f32;
        }
        // the machines for tasks: each use's rungs known and quality in the town
        let nu = kept_uses(C);
        if rec.use_rungs.len() >= (k * T + t + 1) * nu {
            for u in 0..nu {
                let (r, q) = use_known(st, C, P, t, u);
                rec.use_rungs[(k * T + t) * nu + u] = r;
                rec.use_quality[(k * T + t) * nu + u] = q;
            }
        }
    }
    let alive: Vec<usize> = (0..st.F_count).filter(|&f| st.f_alive[f]).collect();
    let K: Vec<f32> = alive.iter().map(|&f| st.f_K[f] as f32).collect();
    rec.firm_K.push((alive, K));
    rec.projects.push(
        st.projects
            .iter()
            // canals: a canal being dug is not on the list of railways building;
            // nor is a road works (a bridge's or the state's)
            .filter(|pr| pr.way != crate::ways::CANAL && pr.way != crate::ways::ROAD)
            .map(|pr| {
                let order: f64 = C.sum_goods_of(&pr.order);
                let need: f64 = C.sum_goods_of(&pr.need);
                ProjectSnap { a: pr.a, b: pr.b, done: 1.0 - order / need.max(1e-9) }
            })
            .collect(),
    );
}

/// What the rent byte is taken over in a record of layout `tb`: 1 under the
/// first, the year's anchor (`longrun::anchor`) under the second.
pub fn rent_scale(tb: TownBytes, st: &State, P: &Params) -> f64 {
    if tb.second() { crate::longrun::anchor(st, P) } else { 1.0 }
}

/// Python's `_clean`: floats rounded to 5 decimals, non-finite floats as null.
pub fn clean(v: &mut Value) {
    match v {
        Value::Array(a) => a.iter_mut().for_each(clean),
        Value::Object(o) => o.values_mut().for_each(clean),
        Value::Number(n) if n.is_f64() => {
            let x = n.as_f64().unwrap();
            *v = if x.is_finite() { json!(crate::util::round_dp(x, 5)) } else { Value::Null };
        }
        _ => {}
    }
}

/// JSON text with every non-ASCII character escaped, like Python's `json.dumps` default.
pub fn ensure_ascii(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        if ch.is_ascii() {
            out.push(ch);
        } else {
            let mut buf = [0u16; 2];
            for unit in ch.encode_utf16(&mut buf) {
                out.push_str(&format!("\\u{:04x}", unit));
            }
        }
    }
    out
}

/// The events as Python's `_clean(events)` would leave them.
pub fn events_value(events: &[Event]) -> Value {
    let mut v = serde_json::to_value(events).expect("events serialise");
    clean(&mut v);
    v
}

/// One JSON value at a time, cleaned just as it was when we built the entire
/// array first. At 300 goods the gauges alone have 27 million input shares.
struct Rows<I>(I);

impl<I: Iterator<Item = Value> + Clone> Serialize for Rows<I> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_seq(self.0.clone().map(|mut row| {
            clean(&mut row);
            row
        }))
    }
}

/// Keep the header's field order, filling in the two large arrays as we go.
/// The returned bytes still need the length and padding of the container.
fn header_bytes(mut header: Value, firms: impl Iterator<Item = Value> + Clone, years: &[crate::gauges::GaugeYear]) -> Vec<u8> {
    #[derive(Serialize)]
    struct Gauges<'a, Y> {
        #[serde(flatten)]
        fields: &'a Value,
        years: Y,
    }

    clean(&mut header);
    let fields = header.as_object().expect("record header");
    let mut bytes = Vec::new();
    let mut serializer = serde_json::Serializer::new(&mut bytes);
    let mut map = serializer.serialize_map(Some(fields.len())).unwrap();
    let firms = Rows(firms);
    for (name, value) in fields {
        match name.as_str() {
            "firms" => map.serialize_entry(name, &firms),
            "gauges" => {
                let years = Rows(years.iter().map(|y| serde_json::to_value(y).expect("the gauges serialise")));
                map.serialize_entry(name, &Gauges { fields: value, years })
            }
            _ => map.serialize_entry(name, value),
        }
        .unwrap();
    }
    map.end().unwrap();
    ensure_ascii(std::str::from_utf8(&bytes).unwrap()).into_bytes()
}

/// One typed array of the container.
struct Array {
    name: String,
    dtype: &'static str,
    shape: Vec<usize>,
    bytes: Vec<u8>,
}

fn u8_array(name: &str, shape: Vec<usize>, data: Vec<u8>) -> Array {
    Array { name: name.to_string(), dtype: "uint8", shape, bytes: data }
}

fn i32_array(name: &str, shape: Vec<usize>, data: &[i32]) -> Array {
    Array { name: name.to_string(), dtype: "int32", shape, bytes: data.iter().flat_map(|v| v.to_le_bytes()).collect() }
}

fn f32_array(name: &str, shape: Vec<usize>, data: &[f32]) -> Array {
    Array { name: name.to_string(), dtype: "float32", shape, bytes: data.iter().flat_map(|v| v.to_le_bytes()).collect() }
}

/// Today's date as YYYY-MM-DD (UTC), for the header's `generated` field.
pub(crate) fn today() -> String {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let days = (secs / 86_400) as i64;
    // civil date from days since 1970-01-01 (Howard Hinnant's algorithm)
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    format!("{y:04}-{m:02}-{d:02}")
}

/// The resource fields stored once per run, 0 to 255 per cell.
pub const STATIC_FIELDS: [&str; 7] = ["fertility", "ore", "coal", "rock", "clay", "pasture", "forest_pot"];

/// The fields a record keeps: `STATIC_FIELDS` ("ore" is iron), then every
/// other ground the region holds (`World::ores`), by its name.
pub fn field_names(world: &World) -> Vec<String> {
    let mut out: Vec<String> = STATIC_FIELDS.iter().map(|f| f.to_string()).collect();
    for o in &world.ores {
        if o.ground != "coal" && o.ground != crate::world::IRON {
            out.push(o.ground.clone());
        }
    }
    out
}

/// A field of the world as 0 to 255 per cell, nought everywhere for a ground
/// the region holds none of.
pub fn field_bytes_of(world: &World, name: &str) -> Vec<u8> {
    world.field(name).map_or_else(|| vec![0; world.W * world.H], field_bytes)
}

/// Height, 0 to 255 per cell.
pub fn elev_bytes(world: &World) -> Vec<u8> {
    world.h.iter().map(|&h| to_u8((h * 255.0).round_ties_even())).collect()
}

/// River size per cell: 0 for none, else 1 plus 20 times log2 of the upstream area.
pub fn river_bytes(world: &World) -> Vec<u8> {
    (0..world.h.len())
        .map(|c| if world.river[c] { to_u8(1.0 + (m::log2(world.acc[c].max(1.0)) * 20.0).clamp(0.0, 253.0)) } else { 0 })
        .collect()
}

/// A 0 to 1 field as 0 to 255 per cell.
pub fn field_bytes(field: &[f64]) -> Vec<u8> {
    field.iter().map(|&v| to_u8((v.clamp(0.0, 1.0) * 255.0).round_ties_even())).collect()
}

/// squares: the log as the record writes it, each year's changes in bytes
/// (`squares::encode_year`), and where each year's begin (n_years + 1 of
/// them); None for a run that keeps no squares.
pub fn squares_log(rec: &Record, start_year: i64) -> Option<(Vec<i32>, Vec<u8>)> {
    if rec.squares_first.len() != rec.n_years + 1 {
        return None;
    }
    let mut first = vec![0i32; rec.n_years + 1];
    let mut log = Vec::new();
    for k in 0..rec.n_years {
        let (a, b) = (rec.squares_first[k] as usize, rec.squares_first[k + 1] as usize);
        log.extend(crate::squares::encode_year(&rec.squares[a..b], start_year + k as i64));
        first[k + 1] = log.len() as i32;
    }
    Some((first, log))
}

/// Binary container for one run: JSON header + aligned typed arrays.
///
/// lite=true keeps series, events and town data but drops map layers and
/// firm histories; used for a comparison scenario shown in charts only.
#[allow(clippy::too_many_arguments)]
pub fn pack(st: &State, C: &Content, P: &Params, events: &[Event], rec: &Record, label: &str, lite: bool) -> Vec<u8> {
    let world = &st.world;
    let (H, W, N) = (world.H, world.W, st.N);
    let y0 = C.start_year;
    let n_years = rec.n_years;
    let F = if lite { 0 } else { st.F_count };
    let mut arrays: Vec<Array> = Vec::new();

    arrays.push(u8_array("elev", vec![H, W], elev_bytes(world)));
    arrays.push(u8_array("terrain", vec![H, W], world.terrain.clone()));
    arrays.push(u8_array("river", vec![H, W], river_bytes(world)));
    arrays.push(u8_array("nav", vec![H, W], world.navigable.iter().map(|&n| n as u8).collect()));
    let down: Vec<i32> = world.down.iter().map(|&d| d as i32).collect();
    arrays.push(i32_array("down", vec![N], &down));
    for f in field_names(world) {
        arrays.push(u8_array(&f, vec![H, W], field_bytes_of(world, &f)));
    }
    if !lite {
        for (name, layer) in LAYERS.iter().zip(&rec.layers) {
            arrays.push(u8_array(name, vec![n_years, N], layer.clone()));
        }
        // towns: three more, only in a run that kept them
        for (name, layer) in TOWN_LAYERS.iter().zip(&rec.town_layers) {
            arrays.push(u8_array(name, vec![n_years, N], layer.clone()));
        }
        // ground: four more, only in a record past 1900 of a run that builds by them
        for (name, layer) in GROUND_LAYERS.iter().zip(&rec.ground_layers) {
            arrays.push(u8_array(name, vec![n_years, N], layer.clone()));
        }
        // the land hands on every square (`hands_byte`), in every record since 4 December 2026
        if rec.hands.len() == n_years * N {
            arrays.push(u8_array("hands", vec![n_years, N], rec.hands.clone()));
        }
        // longrun: what each year's rent byte was taken over, in a record past 1900
        if !rec.rent_scale.is_empty() {
            arrays.push(f32_array("rent_scale", vec![n_years], &rec.rent_scale));
        }
        // traffic (docs/rules/traffic.md): two more, only in a run that keeps them
        if !rec.way_goods.is_empty() {
            arrays.push(u8_array("way_goods", vec![n_years, N, 4], rec.way_goods.clone()));
            arrays.push(u8_array("way_mode", vec![n_years, N], rec.way_mode.clone()));
        }
        // squares (docs/rules/squares.md, "In the record"): the log of the squares, only
        // in a run that keeps them, each year's changes in bytes (`squares::encode_year`);
        // year k's are bytes sq_first[k] .. sq_first[k + 1] of sq_log
        if let Some((first, log)) = squares_log(rec, y0) {
            arrays.push(i32_array("sq_first", vec![n_years + 1], &first));
            let n = log.len();
            arrays.push(u8_array("sq_log", vec![n], log));
            // layout 3: the holdings' log beside it, laid out the same way
            let first: Vec<i32> = rec.sq_hold_first.iter().map(|&f| f as i32).collect();
            arrays.push(i32_array("sq_hold_first", vec![n_years + 1], &first));
            arrays.push(u8_array("sq_hold", vec![rec.sq_hold.len()], rec.sq_hold.clone()));
        }
        // courses (docs/rules/courses.md): the ways' log, only in a run that keeps it;
        // year k's are bytes way_first[k] .. way_first[k + 1] of way_log
        if rec.way_first.len() == n_years + 1 {
            let first: Vec<i32> = rec.way_first.iter().map(|&f| f as i32).collect();
            arrays.push(i32_array("way_first", vec![n_years + 1], &first));
            arrays.push(u8_array("way_log", vec![rec.way_log.len()], rec.way_log.clone()));
        }
        // migration: who moved from town to town and who came by sea, year k's rows
        // move_first[k] .. move_first[k + 1] of move_key (from, to) and move_val (people)
        if rec.moves_first.len() == n_years + 1 {
            let first: Vec<i32> = rec.moves_first.iter().map(|&f| f as i32).collect();
            let key: Vec<i32> = rec.moves.iter().flat_map(|m| [m.0 as i32, m.1 as i32]).collect();
            let val: Vec<f32> = rec.moves.iter().map(|m| m.2).collect();
            arrays.push(i32_array("move_first", vec![n_years + 1], &first));
            arrays.push(i32_array("move_key", vec![rec.moves.len(), 2], &key));
            arrays.push(f32_array("move_val", vec![rec.moves.len()], &val));
        }
        // owners: the squares whose great family changed, year k's rows owner_first[k] ..
        // owner_first[k + 1] of owner_key (square, family or -1)
        if rec.owner_first.len() == n_years + 1 {
            let first: Vec<i32> = rec.owner_first.iter().map(|&f| f as i32).collect();
            let key: Vec<i32> = rec.owner_log.iter().flat_map(|m| [m.0 as i32, m.1 as i32]).collect();
            arrays.push(i32_array("owner_first", vec![n_years + 1], &first));
            arrays.push(i32_array("owner_key", vec![rec.owner_log.len(), 2], &key));
        }
        // routes (routes.rs): the steps of the towns' trees the goods went by, laid out as the
        // ways' log; only in a run that keeps its traffic
        if rec.route_first.len() == n_years + 1 {
            let first: Vec<i32> = rec.route_first.iter().map(|&f| f as i32).collect();
            arrays.push(i32_array("route_first", vec![n_years + 1], &first));
            arrays.push(u8_array("route_log", vec![rec.route_log.len()], rec.route_log.clone()));
        }
        // the railway's course (docs/rules/railways.md): the rail log, laid out as the
        // ways' log, and its tables of quantities, structures and lines promoted; only in a
        // run that keeps it
        if rec.rail_first.len() == n_years + 1 {
            let first: Vec<i32> = rec.rail_first.iter().map(|&f| f as i32).collect();
            arrays.push(i32_array("rail_first", vec![n_years + 1], &first));
            arrays.push(u8_array("rail_log", vec![rec.rail_log.len()], rec.rail_log.clone()));
            let (quant, works) = crate::rail_course::quant_table(&st.rc);
            let lines = crate::rail_course::lines_table(&st.rc);
            let q = crate::rail_course::QUANT.len();
            arrays.push(f32_array("rail_quant", vec![quant.len() / q, q], &quant));
            arrays.push(f32_array("rail_works", vec![works.len() / 5, 5], &works));
            arrays.push(f32_array("rail_lines", vec![lines.len() / 4, 4], &lines));
        }
    }
    let T = rec.T;
    arrays.push(u8_array("town_active", vec![n_years, T], rec.town_active.clone()));
    arrays.push(f32_array("town_pop", vec![n_years, T], &rec.town_pop));
    arrays.push(f32_array("town_urban", vec![n_years, T], &rec.town_urban));
    arrays.push(f32_array("town_wage", vec![n_years, T], &rec.town_wage));
    arrays.push(f32_array("town_y", vec![n_years, T], &rec.town_y));
    arrays.push(u8_array("town_know", vec![n_years, T, C.NT], rec.town_know.clone()));
    // births' watchers by town (docs/rules/births.md), where the people are kept by age
    if rec.town_births.len() == n_years * T {
        arrays.push(f32_array("town_births", vec![n_years, T], &rec.town_births));
        arrays.push(f32_array("town_rent", vec![n_years, T], &rec.town_rent));
        arrays.push(f32_array("town_y_raised", vec![n_years, T], &rec.town_y_raised));
    }
    // the machines for tasks, by year, town and use (`Record::use_rungs`), where the rule is on
    let nu = kept_uses(C);
    if nu > 0 && rec.use_rungs.len() == n_years * T * nu {
        arrays.push(u8_array("use_rungs", vec![n_years, T, nu], rec.use_rungs.clone()));
        arrays.push(f32_array("use_quality", vec![n_years, T, nu], &rec.use_quality));
    }
    // the reckoning (docs/rules/reckoning.md): each year's reckoned price of each good in
    // each town (NaN for none), its four parts as shares 0 to 255, and where it comes from
    // (`reckoning::Source::code`), laid over the record's years
    let rk = &st.reckoning;
    if !lite && rk.on && rk.years() > 0 && rk.towns == T && rk.goods == C.G {
        let G = C.G;
        let (mut price, mut shares, mut from) = (vec![f32::NAN; n_years * T * G], vec![0u8; n_years * T * G * 4], vec![0i32; n_years * T * G]);
        for k in 0..rk.years() {
            let Ok(at) = usize::try_from(rk.first + k as i64 - y0) else { continue };
            if at >= n_years {
                continue;
            }
            let (a, b) = (k * T * G, at * T * G);
            price[b..b + T * G].copy_from_slice(&rk.prices[a..a + T * G]);
            shares[b * 4..(b + T * G) * 4].copy_from_slice(&rk.shares[a * 4..(a + T * G) * 4]);
            for i in 0..T * G {
                from[b + i] = rk.from[a + i] as i32;
            }
        }
        arrays.push(f32_array("reckoned", vec![n_years, T, G], &price));
        arrays.push(u8_array("reckoned_parts", vec![n_years, T, G, 4], shares));
        arrays.push(i32_array("reckoned_from", vec![n_years, T, G], &from));
    }
    // how each idea came (`tech::WAYS`, the names in `meta.tech_ways`), in every record since 10 December 2026
    if st.tech_way.len() == C.NT {
        arrays.push(u8_array("tech_way", vec![C.NT], st.tech_way.clone()));
    }

    // store each firm's capacity only over the years it existed
    let mut fk = vec![0.0f32; F * n_years];
    if !lite {
        for (k, (ids, K)) in rec.firm_K.iter().enumerate() {
            for (&f, &v) in ids.iter().zip(K) {
                if f < F {
                    fk[f * n_years + k] = v;
                }
            }
        }
    }
    let mut first = vec![n_years as i32; F];
    let mut lens = vec![0i32; F];
    let mut offs = vec![0i32; F];
    let mut vals: Vec<f32> = Vec::new();
    let mut acc = 0i32;
    for f in 0..F {
        let row = &fk[f * n_years..(f + 1) * n_years];
        let lo = row.iter().position(|&v| v > 0.0);
        let hi = row.iter().rposition(|&v| v > 0.0);
        offs[f] = acc;
        if let (Some(lo), Some(hi)) = (lo, hi) {
            first[f] = lo as i32;
            lens[f] = (hi - lo + 1) as i32;
            vals.extend_from_slice(&row[lo..=hi]);
            acc += lens[f];
        }
    }
    drop(fk);
    arrays.push(i32_array("firm_first", vec![F], &first));
    arrays.push(i32_array("firm_len", vec![F], &lens));
    arrays.push(i32_array("firm_off", vec![F], &offs));
    arrays.push(f32_array("firm_Kvals", vec![vals.len()], &vals));
    let names = &st.series.names;
    let n_months = st.series.data.first().map_or(0, |d| d.len());
    let ser: Vec<f32> = st.series.data.iter().flat_map(|d| d.iter().map(|&v| v as f32)).collect();
    arrays.push(f32_array("series", vec![names.len(), n_months], &ser));
    drop(ser);
    // harvest: only a run with the mechanism on has these two
    if !rec.town_harvest.is_empty() {
        arrays.push(f32_array("town_harvest", vec![n_years, T], &rec.town_harvest));
        arrays.push(f32_array("harvest", vec![n_years], &rec.harvest));
    }
    // mines: only a run with the mechanism on has these (docs/rules/mines.md).
    // Year k's workings are rows mine_first[k] .. mine_first[k + 1] of the rest.
    if !lite && !rec.workings.is_empty() {
        let mut first = vec![0i32; n_years + 1];
        for k in 0..n_years {
            first[k + 1] = first[k] + rec.workings.get(k).map_or(0, |w| w.len()) as i32;
        }
        let all: Vec<&crate::mines::Working> = rec.workings.iter().flatten().collect();
        let n = all.len();
        let ints = |f: &dyn Fn(&crate::mines::Working) -> i32| all.iter().map(|w| f(w)).collect::<Vec<i32>>();
        let reals = |f: &dyn Fn(&crate::mines::Working) -> f32| all.iter().map(|w| f(w)).collect::<Vec<f32>>();
        arrays.push(i32_array("mine_first", vec![n_years + 1], &first));
        arrays.push(i32_array("mine_cell", vec![n], &ints(&|w| w.cell as i32)));
        arrays.push(u8_array("mine_sector", vec![n], all.iter().map(|w| w.sector as u8).collect()));
        arrays.push(i32_array("mine_opened", vec![n], &ints(&|w| w.opened)));
        arrays.push(i32_array("mine_left", vec![n], &ints(&|w| w.left)));
        arrays.push(f32_array("mine_hands", vec![n], &reals(&|w| w.hands)));
        arrays.push(f32_array("mine_out", vec![n], &reals(&|w| w.out)));
        arrays.push(f32_array("mine_heap", vec![n], &reals(&|w| w.heap)));
        arrays.push(i32_array("mine_cells", vec![n], &ints(&|w| w.cells as i32)));
        arrays.push(f32_array("mine_surface", vec![n], &reals(&|w| w.surface)));
        arrays.push(f32_array("mine_royalty", vec![n], &reals(&|w| w.royalty)));
    }
    // land: the fine grid, the rivers' lines and the water's cell fields, only
    // for an island the mechanism made (`landcells::static_arrays` lists them)
    if let (Some(lf), false) = (&world.landform, lite) {
        for (name, dtype, shape, bytes) in crate::landcells::static_arrays(lf, W, H) {
            arrays.push(Array { name, dtype, shape, bytes });
        }
    }
    // accounts: only a run that kept books has these (docs/rules/accounts.md has their shapes)
    for table in crate::accounts::tables(st, lite) {
        arrays.push(match table {
            crate::accounts::Table::F32(name, shape, data) => f32_array(&name, shape, &data),
            crate::accounts::Table::I32(name, shape, data) => i32_array(&name, shape, &data),
        });
    }

    let towns: Vec<Value> = (0..st.town_name.len())
        .map(|i| json!({"name": st.town_name[i], "node": st.town_node[i], "founded": st.town_founded[i]}))
        .collect();
    let firms = (0..F).map(|f| {
        json!({
            "name": st.f_name[f], "method": st.method(f), "cell": st.f_cell[f], "town": st.f_town[f],
            "born": st.f_born[f], "died": if st.f_alive[f] { -1 } else { st.f_died[f] },
            "parent": st.f_parent[f], "reason": st.f_reason[f],
        })
    });
    let goods: Vec<Value> = (0..C.G)
        .map(|g| {
            let mut v = json!({"name": C.good_name[g], "label": C.good_label[g], "color": C.good_color[g], "weight": C.weight[g], "price": C.base_price[g]});
            // goods (docs/rules/tree.md): when a later good begins, the
            // idea's name, so that the viewer lists it from then; nothing is
            // written for the goods of the start, so a record of them is as it was
            match C.good_begins.get(g).copied().unwrap_or_default() {
                crate::content::Begins::Start => {}
                crate::content::Begins::Idea(t) => v["begins"] = json!(C.tech_name[t]),
            }
            v
        })
        .collect();
    let methods: Vec<Value> = (0..C.M)
        .map(|m| {
            let inputs: Vec<Value> = (0..C.G).filter(|&g| C.m_in[(m, g)] != 0.0).map(|g| json!([g, C.m_in[(m, g)]])).collect();
            // (each good's starting price above and, here, what
            // a unit of monthly capacity costs to build at those prices. With the inputs, the
            // heat and the labour they are the method's process, from which the viewer lays
            // a works out, so that a trade its art has never heard of gets a plan of its own)
            let capital: f64 = (0..C.G).map(|g| C.base_price[g] * C.m_cap[(m, g)]).sum();
            json!({"name": C.method_name[m], "label": C.method_label[m], "out": C.method_out[m], "inputs": inputs,
                   "heat": C.m_heat[m], "labor": C.m_labor[m], "K0": C.m_K0[m], "capital": capital})
        })
        .collect();
    let techs: Vec<Value> = (0..C.NT)
        .map(|t| {
            json!({"name": C.tech_name[t], "label": C.tech_label[t], "kind": C.tech_kind[t], "known": C.tech_known[t],
                   "year": st.tech_year[t], "town": st.tech_town[t]})
        })
        .collect();
    // each sector with its display class, a place in `disp`, and whether it digs
    // (written from 10 December 2026; the viewer reads a record without them by
    // the seven sectors' old order)
    let sectors: Vec<Value> = (0..C.NS)
        .map(|s| {
            json!({"name": C.sector_name[s], "label": C.sector_label[s], "good": C.sector_good[s],
                   "class": C.sector_class[s], "digs": C.sector_digs[s], "field": C.sector_field[s]})
        })
        .collect();
    let mut series_meta = serde_json::Map::new();
    for (n, m) in names.iter().zip(&st.series.meta) {
        series_meta.insert(n.clone(), serde_json::to_value(m).unwrap());
    }
    let mut share_groups = serde_json::Map::new();
    for (gname, kind, members) in crate::observer::port_groups(C) {
        share_groups.insert(gname, json!({"kind": kind, "members": members}));
    }
    // the goods' sections and groups as this run's content has them (goods_groups.rs), so that a
    // recording of another content reads its own; written from 15 December 2026
    let (goods_sections, goods_groups) = crate::goods_groups::Key::of(C).lines(&C.good_name);
    let mut table: Vec<Value> = Vec::new();
    let mut offset = 0usize;
    for a in &arrays {
        let nbytes = a.bytes.len();
        table.push(json!({"name": a.name, "dtype": a.dtype, "shape": a.shape, "offset": offset, "nbytes": nbytes}));
        offset += nbytes + (8 - nbytes % 8) % 8;
    }
    let mut header = json!({
        "meta": {
            "label": label, "lite": lite, "seed": P.seed, "W": W, "H": H, "start_year": y0,
            "end_year": C.end_year, "n_years": n_years, "rent_regime": P.rent_regime.as_str(),
            "generated": today(), "freight": P.freight, "km_per_cell": 2.0,
            // the hands' layer's scale: byte b > 0 is 2^((b - 1) / steps) / floor_inverse hands
            "hands": {"floor_inverse": 1.0 / HANDS_FLOOR, "steps": HANDS_STEPS},
        },
        "goods": goods,
        "methods": methods,
        "techs": techs,
        "sectors": sectors,
        "uses": st.uses.names,
        "disp": DISP,
        "towns": towns,
        "firms": [], // header_bytes writes the firms here
        "events": serde_json::to_value(events).unwrap(),
        "rail_opened": serde_json::to_value(&st.rail_opened).unwrap(),
        "projects": serde_json::to_value(&rec.projects).unwrap(),
        "series": {"names": names, "meta": series_meta, "start_year": y0},
        "share_groups": share_groups,
        "goods_sections": goods_sections,
        "goods_groups": goods_groups,
        "arrays": table,
    });
    // canals (docs/rules/canals.md): the network as links from cell to cell, each with
    // the year its canal was begun and the moment it opened (null if still digging)
    if P.canals.enabled {
        // what the graph used: history's (docs/rules/modes.md)
        let carry = crate::carting::carry(P);
        header["canals"] = json!({
            "cost": carry.canal,
            "wharf": carry.wharf,
            "links": serde_json::to_value(crate::canals::links_out(st)).unwrap(),
        });
    }
    // state (docs/rules/state.md, "The university"): the seat and the universities
    if let Some(u) = crate::university::header(st, P) {
        header["university"] = u;
    }
    // the island's settings (island.rs): those that are not as the island comes,
    // written only where there is one, so that a run at the defaults is the file it was
    let island = crate::island::Island::read(P);
    if !island.plain() {
        header["meta"]["island"] = serde_json::to_value(island).unwrap();
    }
    // land: the lakes, the sea outlets and the fine grid's size
    if let Some(lf) = &world.landform {
        header["land"] = crate::landcells::static_header(lf);
    }
    // crossings (docs/rules/crossings.md): every link whose way crosses water,
    // with the year its bridge was built (null where it is forded or ferried)
    if crate::crossings::active(st, P) {
        header["crossings"] = serde_json::to_value(crate::crossings::links_out(st)).unwrap();
    }
    // ports (docs/rules/ports.md): every berth that stands, with the year it was built
    header["ports"] = serde_json::to_value(crate::ports::ports_out(st)).unwrap();
    // accounts: the tables' columns and the island's account of every year
    // towns (and longrun): how the towns' layers and the rent are packed, written
    // only for the second layout, so that a run to 1900 is the same file it was;
    // a reader takes a record without it for the first
    if rec.town_bytes.second() {
        header["meta"]["town_bytes"] = json!(rec.town_bytes.version);
    }
    // and the step of `built` where it is not the layout's own (a run past 2155)
    if rec.town_bytes.step > 0 {
        header["meta"]["built_step"] = json!(rec.town_bytes.step);
    }
    // what each byte of `tech_way` means
    if st.tech_way.len() == C.NT {
        header["meta"]["tech_ways"] = json!(crate::tech::WAYS);
    }
    // the machines for tasks: the uses by name, in the order of `use_rungs` and `use_quality`
    if kept_uses(C) > 0 {
        header["task_uses"] = json!(C.tasks.uses.iter().map(|u| u.name.as_str()).collect::<Vec<_>>());
    }
    if let Some(books) = crate::accounts::header(st) {
        header["accounts"] = books;
    }
    // gauges: every year's, read off the books
    if let Some(gauges) = crate::gauges::header_fields(st) {
        header["gauges"] = gauges;
    }
    // squares: how the log in sq_log is laid out, written only where there is one
    if !lite && rec.squares_first.len() == n_years + 1 {
        header["squares"] = json!({
            "layout": crate::squares::LOG_LAYOUT, "side": crate::squares::SIDE, "metres": crate::squares::METRES,
            "kinds": crate::squares::KINDS, "floor": crate::squares::FLOOR_USES,
        });
    }
    // courses: how the ways' log is laid out, written only where there is one
    if !lite && rec.way_first.len() == n_years + 1 {
        header["ways"] = json!({
            "layout": crate::courses::LOG_LAYOUT, "unit": crate::courses::UNIT, "slots": crate::traffic::SLOTS, "kinds": crate::courses::KINDS,
        });
    }
    // routes: how the routes' log is laid out, written only where there is one
    if !lite && rec.route_first.len() == n_years + 1 {
        header["routes"] = json!({ "layout": crate::routes::LOG_LAYOUT });
    }
    // the railway's course: how the rail log and its tables are laid out, written only where there is one
    if !lite && rec.rail_first.len() == n_years + 1 {
        header["rails"] = json!({
            "layout": crate::courses::LOG_LAYOUT, "unit": crate::courses::UNIT, "slots": crate::traffic::SLOTS, "kinds": ["railway"],
            "quant": crate::rail_course::QUANT, "works": ["link", "kind", "from_m", "length_m", "height_m"], "structures": crate::rail_course::STRUCTURES,
            "lines": ["year", "new_cells", "paid", "links"],
        });
    }
    let hjson = header_bytes(header, firms, &st.gauges.years);
    let pad = (8 - (4 + hjson.len()) % 8) % 8;
    let mut blob = Vec::with_capacity(4 + hjson.len() + pad + offset);
    blob.extend_from_slice(&((hjson.len() + pad) as u32).to_le_bytes());
    blob.extend_from_slice(&hjson);
    blob.extend(std::iter::repeat_n(b' ', pad));
    for a in &arrays {
        blob.extend_from_slice(&a.bytes);
        blob.extend(std::iter::repeat_n(0u8, (8 - a.bytes.len() % 8) % 8));
    }
    blob
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn streamed_rows_keep_the_headers_bytes() {
        use crate::gauges::{GaugeYear, GoodCost};

        let years = [
            GaugeYear {
                year: 1750,
                work_gross: 0.12345678,
                goods: vec![GoodCost {
                    name: "Kärl 🏺".into(),
                    inputs: vec![f64::NAN, f64::INFINITY, -0.0, -0.000006],
                    ..GoodCost::default()
                }],
                ..GaugeYear::default()
            },
            GaugeYear { year: 1751, work_gross: -0.0000001, ..GaugeYear::default() },
        ];
        let firms = [json!({"name": "Ås \"Mill\"\n", "cell": 1}), json!({"name": "二", "cell": 2})];
        for rich in [true, false] {
            for gauges in [true, false] {
                let rows = firms.iter().take(if rich { 2 } else { 0 }).cloned();
                let mut fields = json!({"meta": {"lite": !rich}, "firms": [], "events": [0.123456]});
                if gauges {
                    fields["gauges"] = json!({"presence": [["shop", 0.123456]]});
                }
                fields["tail"] = json!("ø");
                // The previous writer constructed the whole tree and cleaned it in one pass.
                let mut old = fields.clone();
                old["firms"] = Value::Array(rows.clone().collect());
                if gauges {
                    old["gauges"]["years"] = serde_json::to_value(&years).unwrap();
                }
                clean(&mut old);
                let expected = ensure_ascii(&serde_json::to_string(&old).unwrap());
                assert_eq!(header_bytes(fields, rows, &years), expected.as_bytes());
            }
        }
    }
}
