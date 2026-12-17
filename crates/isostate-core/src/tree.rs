//! TREE: a deeper production tree, laid over the content's first stage by
//! name. See `docs/rules/tree.md`.
//!
//! The content is one file, `data/content.toml`, and every entry in it says its
//! stage. Stage 0 is the content as the Python model had it (sixteen goods,
//! sixteen methods); stages 1 and on are the game's tree, laid over stage 0: a
//! good, a need, a sector, a method or an invention whose name a lower stage
//! already has changes only the keys the entry writes, and a new name is added
//! after the old ones, so stage 0's goods and methods keep their places.
//! `P.tree.stage` is the ceiling: 0 lays nothing, and a run is played on
//! stage 0 alone (`params::every_rule_off` does); 1 is the building trades,
//! sawn timber, lime, beer, pottery, town gas, soap, glass and paper with their
//! works; 6 adds the content after 1900.
//!
//! One reader does both: `content_of` lays a file's stage 0 over nothing (what
//! `content::default_content` and `--content` read), and `lay` lays its stages
//! 1 and on over a content already read (what `content` does as a run begins).
//! Until 4 December 2026 stage 0 and the tree were two files, the second
//! `data/game.toml`; they were joined with nothing changed.
//!
//! What the engine had to learn for a seventeenth good is small and is here or
//! marked "tree" where it stands: decay and opening stock from the content
//! (`decay`, `stock0`), a width of the logit for each need (`widths`), goods that
//! are not carried between towns (`Content::traded`), the 1750 trades of the new
//! goods (`seed_plan`), a family trade for each new method (`group` in the file),
//! and the observer's shares taken from the content (`share_groups`).

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::content::{Content, Begins, DEFAULT_CONTENT_TOML, RawBegins, RawContent, RawGood, RawMeta, RawMethod, RawSector, RawServices, Threshold, content_from_raw};
use crate::mat::Mat;
use crate::params::Params;

/// The highest stage the overlay has that runs soundly (docs/rules/tree.md).
/// Stage 6 is the first content after 1900, electricity and electrical goods
/// ("After 1900: electricity"); the tree's own stages 2 to 5 have no entries
/// in the file yet, so 6 lays stage 1 and the content after 1900.
pub const GAME_STAGE: u32 = 6;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct TreeParams {
    /// How much of the game's tree is laid over the content: every entry of the
    /// overlay with a stage no greater than this. 0 is none of it.
    pub stage: u32,
    /// A file whose stages 1 and on are laid in place of those of the one
    /// built in (`data/content.toml`), for trying numbers without building
    /// again: a copy of that file, changed, will do (its stage 0 is not read
    /// from here). An entry in it that says no stage is of stage 1. Empty is
    /// the one built in.
    pub file: String,
    /// Open 1750 with the new goods' trades in place (the methods the overlay
    /// marks `seed = true`), as the port opens with its smiths and weavers.
    /// Without it they are founded during the warm-up decade, a works a year.
    pub seed_trades: bool,
    /// Plant waits: where a market is short, households and the works at work
    /// are served first and the orders for new plant and for the materials of
    /// railways and canals share what is left (`econ::step_month`). Under the
    /// port everyone is cut alike, which is harmless while nothing that plant
    /// is built of is also a works' daily input; with the tree bricks, sawn
    /// timber, lime and glass are both, and each spring's orders for plant
    /// stopped the builders. It acts only with a stage laid: at stage 0 a run
    /// is the run without the tree.
    pub plant_waits: bool,
    /// With a stage laid, the stone the canals' first survey waits for
    /// (`canals.discover_stone`) is this share of its number. That number was
    /// set on an island that heaps raw stone into walls; with builders the
    /// same houses take a third of the stone (0.34 of it dug by 1760, 0.35 by
    /// 1770), so a clock that counts stone dug runs at a third of the speed
    /// and the first canal came nine years late. 1 leaves the clock alone.
    pub canal_stone: f64,
    /// Goods, sectors, methods and inventions of the tree's stages 1 and on,
    /// by name, that are left out of the run as if they were of a stage not
    /// laid: whatever names a good left out (an input, a plant's line, a
    /// threshold, a row of the needs or of heat, a machine for tasks) is dropped
    /// without complaint, as for a good of a later stage, and a method that
    /// makes a good left out is left out with it. Another world's way of taking
    /// away what ours has (docs/worlds/README.md): electricity, say. A name that
    /// is not among the tree's stages 1 and on is refused. Left out of the
    /// params' file while empty.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub leave_out: Vec<String>,
    /// A file in the form of `data/content.toml` laid over the tree once the
    /// tree is laid, by the same rules: an entry whose name the tree has
    /// changes only the keys it writes, and a new name is added, a name
    /// `leave_out` took out of the tree too, which the world then lays whole.
    /// An entry that says no stage is of stage 1, and only stages up to `stage`
    /// are laid.
    /// Another world's way of changing and adding to ours, in a file of its
    /// differences alone (docs/worlds/README.md). Empty is none. Left out of
    /// the params' file while empty.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub world: String,
    /// Ideas found by their causes, not by the calendar: step 4's first stage
    /// (docs/rules/causes.md). No idea and no machine for tasks has a year
    /// before which it cannot be found (the overlay's `found_after` and the
    /// uses' are not laid); each machine for tasks waits on an idea of its own
    /// and on nothing else, its thresholds moved onto that idea; the canal is
    /// an idea of the content; one chance with a hard gate finds them all
    /// (`tech::chance`); and the table of years abroad is history's
    /// (`data/abroad_history.toml`), the world's year a cap on the island's own
    /// finding while ideas come by sea. Off, born off: nothing of it is laid
    /// or read. Left out of the params' file while off.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub causes: bool,
}

/// The tree's stage, its file, its seeded trades, what it leaves out, its
/// world and whether ideas come by their causes are laid over the content as
/// the run begins (`tree::content`), and are fixed then; its other numbers act
/// month by month and may be set.
impl crate::params::Rule for TreeParams {
    const AT_START: crate::params::AtStart = crate::params::AtStart::These(&["stage", "file", "seed_trades", "leave_out", "world", "causes"]);
}

impl Default for TreeParams {
    /// Off: the content's stage 0 as it is.
    fn default() -> TreeParams {
        TreeParams { stage: 0, file: String::new(), seed_trades: true, plant_waits: false, canal_stone: 1.0, leave_out: Vec::new(), world: String::new(), causes: false }
    }
}

impl TreeParams {
    /// The game's tree: the highest stage that works.
    pub fn game() -> TreeParams {
        TreeParams { stage: GAME_STAGE, plant_waits: true, canal_stone: 0.35, ..TreeParams::default() }
    }
}

// ---------------------------------------------------------------- the file

/// A file of content, in the form of `data/content.toml`: entries by name, each
/// with its stage. A file of the older form, an entry of each name written whole
/// and no stages, is the same form with everything at one stage.
#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Overlay {
    meta: OverMeta,
    services: OverServices,
    heat: BTreeMap<String, f64>,
    sector: Vec<OverSector>,
    method: Vec<OverMethod>,
    tech: Vec<OverMethod>,
    /// The land's machines and improvements (`machines::Improvement`): read
    /// with stage 0 (they say no stage), and kept by every stage laid over it.
    /// A world can replace a whole line by name after the last stage.
    improvement: Vec<crate::machines::RawImprovement>,
    /// The land machines' quality (`[land_machines]`): read with stage 0.
    land_machines: crate::machines::RawLandMachines,
    /// The news's shares: the content's own, read with its stage 0 (they say
    /// no stage) and kept as they are by every stage laid over it.
    news: crate::content::RawNews,
    /// The goods' sections and groups (`goods_groups.rs`): read with stage 0,
    /// as the news's are, and kept by every stage laid over it.
    goods_section: Vec<crate::goods_groups::SectionLine>,
    goods_group: Vec<crate::goods_groups::GroupLine>,
}

#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct OverMeta {
    /// The years of a run, read with stage 0.
    start_year: Option<i64>,
    end_year: Option<i64>,
    /// The stage a content written out was laid to (`RawMeta::stage`).
    stage: Option<u32>,
    goods: Vec<OverGood>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OverGood {
    name: String,
    label: Option<String>,
    weight: Option<f64>,
    price: Option<f64>,
    color: Option<String>,
    /// Tonnes a unit, or why there is none (`Content::unit_t`, docs/designs/units.md).
    unit_t: Option<f64>,
    no_mass: Option<String>,
    decay: Option<f64>,
    stock0: Option<f64>,
    traded: Option<bool>,
    stock_months: Option<f64>,
    opens_dear: Option<bool>,
    shop_when_known: Option<bool>,
    /// When it begins (`Content::good_begins`, docs/rules/goods.md).
    begins: Option<RawBegins>,
    stage: Option<u32>,
}

/// The needs. Each list written replaces the content's; a row of `props` adds
/// to or changes the needs it names. `change` holds the same again for later
/// stages, applied in the order written (stage 0's lists are the table itself,
/// and the tree's are its changes).
#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct OverServices {
    names: Option<Vec<String>>,
    labels: Option<Vec<String>>,
    subsistence: Option<Vec<f64>>,
    shares: Option<Vec<f64>>,
    shares_rich: Option<Vec<f64>>,
    shares_lean: Option<Vec<f64>>,
    lord_shares: Option<Vec<f64>>,
    theta: Option<Vec<f64>>,
    /// wants (docs/rules/wants.md): each need's end, by its name
    ends: Option<BTreeMap<String, f64>>,
    /// wants: room's life and the goods that build it
    room: Option<crate::content::RawRoom>,
    stage: Option<u32>,
    change: Vec<OverServices>,
    props: BTreeMap<String, BTreeMap<String, f64>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OverSector {
    name: String,
    label: Option<String>,
    good: Option<String>,
    alpha: Option<f64>,
    #[serde(rename = "A")]
    a: Option<f64>,
    field: Option<String>,
    class: Option<String>,
    digs: Option<bool>,
    mine: Option<bool>,
    square: Option<String>,
    district: Option<String>,
    trade: Option<String>,
    /// Its list of outputs (`Content::sector_outputs`). A `good` written
    /// without it leaves the new good alone at a yield of 1.
    outputs: Option<BTreeMap<String, f64>>,
    stage: Option<u32>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OverMethod {
    name: String,
    label: Option<String>,
    output: Option<String>,
    /// Its list of outputs (`Content::method_outputs`). An `output` written
    /// without it leaves the new good alone at a yield of 1.
    outputs: Option<BTreeMap<String, f64>>,
    inputs: Option<BTreeMap<String, f64>>,
    heat: Option<f64>,
    labor: Option<f64>,
    capital: Option<BTreeMap<String, f64>>,
    #[serde(rename = "K0")]
    k0: Option<f64>,
    min_capacity: Option<f64>,
    known: Option<bool>,
    #[serde(rename = "A0")]
    a0: Option<f64>,
    #[serde(rename = "Q0")]
    q0: Option<f64>,
    b: Option<f64>,
    discover: Option<BTreeMap<String, Threshold>>,
    /// The label names many things (`RawMethod::plural`).
    plural: Option<bool>,
    headline: Option<String>,
    story: Option<String>,
    group: Option<String>,
    seed: Option<bool>,
    target: Option<i64>,
    /// The first year it may be found (`Content::tech_after`). Not laid under
    /// `tree.causes`.
    found_after: Option<i64>,
    /// Laid only under `tree.causes` (docs/rules/causes.md): an idea that
    /// stage brings, so that with the switch off the content is the content
    /// without it.
    causes: Option<bool>,
    /// Laid only under `tasks.rungs` (step 4's stage 3, docs/rules/tasks.md,
    /// "Rungs"): a rung of a machine for tasks, an idea that stage brings, so
    /// that with the switch off the content is the content without it, and
    /// `tree.causes` alone lays what stage 1 laid.
    rungs: Option<bool>,
    /// Its parents (`Content::tech_needs`): ideas that must be known on the
    /// island before its own chance may find it.
    needs: Option<Vec<String>>,
    /// Its thresholds are read a head: what the island has made of each good
    /// since the start over its people at the year's end
    /// (`Content::tech_per_head`).
    per_head: Option<bool>,
    /// An idea of medicine: how far it lowers the hazard of children, the
    /// working ages and the old (`Content::tech_medicine`). An entry that says
    /// it is laid only while the people are played (`lay_with`).
    medicine: Option<[f64; 3]>,
    /// Square metres a hand of plant, and history's number where the books
    /// keep the old one (`Content::m_ground`, `m_ground_history`).
    ground: Option<f64>,
    ground_history: Option<f64>,
    /// A site declaration is descriptive until a world requires it.
    site: Option<toml::Value>,
    require_site: Option<bool>,
    fixed_inputs: Option<bool>,
    stage: Option<u32>,
}

/// The stage of an entry: the one it says, or `bare` where it says none (0
/// for a file read as content, 1 for one laid as the tree: `content_of`, `lay`).
fn stage_of(s: Option<u32>, bare: u32) -> u32 {
    s.unwrap_or(bare)
}

// ---------------------------------------------------------------- laying it

/// The content written out again as a file would say it, by name: what the
/// overlay is laid over. `content_from_raw` of it gives the content back.
fn raw_of(C: &Content) -> RawContent {
    let line = |row: &[f64]| -> BTreeMap<String, f64> {
        (0..C.G).filter(|&g| row[g] != 0.0).map(|g| (C.good_name[g].clone(), row[g])).collect()
    };
    let item = |t: usize| -> RawMethod {
        let m = (t < C.M).then_some(t);
        RawMethod {
            name: C.tech_name[t].clone(),
            label: C.tech_label[t].clone(),
            output: m.map(|m| C.good_name[C.method_out[m]].clone()),
            outputs: m.map(|m| crate::content::outputs_card(C, &C.method_outputs[m])).unwrap_or_default(),
            inputs: m.map(|m| line(C.m_in.row(m))).unwrap_or_default(),
            heat: m.map(|m| C.m_heat[m]),
            labor: m.map(|m| C.m_labor[m]),
            capital: m.map(|m| line(C.m_cap.row(m))).unwrap_or_default(),
            k0: m.map(|m| C.m_K0[m]),
            min_capacity: m.and_then(|m| C.m_min_capacity.get(m)).copied().filter(|&v| v > 0.0),
            known: C.tech_known[t],
            a0: m.map(|m| C.m_A0[m]),
            q0: m.map(|m| C.m_Q0[m]),
            b: m.map(|m| C.m_b[m]),
            // a negative threshold is "N years of 1750's output", and is read back as it is
            discover: line(C.tech_disc.row(t)).into_iter().map(|(g, v)| (g, Threshold::Num(v))).collect(),
            plural: C.tech_plural.get(t).copied().unwrap_or(false),
            headline: C.tech_headline[t].clone(),
            story: C.tech_story[t].clone(),
            group: m.and_then(|m| C.method_group.get(m)).filter(|g| !g.is_empty()).cloned(),
            seed: m.and_then(|m| C.method_seed.get(m)).copied().unwrap_or(false),
            target: C.tech_target.get(t).copied().filter(|&y| y != 0),
            found_after: C.tech_after.get(t).copied().filter(|&y| y != 0),
            per_head: C.tech_per_head.get(t).copied().unwrap_or(false),
            needs: C.tech_needs.get(t).map(|ps| ps.iter().map(|&p| C.tech_name[p].clone()).collect()).unwrap_or_default(),
            medicine: C.tech_medicine.get(t).copied().filter(|m| m.iter().any(|&v| v != 0.0)),
            ground: m.and_then(|m| C.m_ground.get(m)).copied().filter(|&v| v != 0.0),
            ground_history: m.and_then(|m| C.m_ground_history.get(m)).copied().filter(|&v| v != 0.0),
            site: m.and_then(|m| C.m_water_kw.get(m)).filter(|&&kw| kw > 0.0)
                .map(|&kw| toml::toml! { field = "power"
                                          kw = kw }.into()),
            require_site: m.is_some_and(|m| C.m_water_kw.get(m).is_some_and(|&kw| kw > 0.0)),
            fixed_inputs: m.is_some_and(|m| C.m_fixed_inputs[m]),
        }
    };
    RawContent {
        meta: RawMeta {
            start_year: C.start_year,
            end_year: C.end_year,
            stage: (C.stage > 0).then_some(C.stage),
            goods: (0..C.G)
                .map(|g| RawGood {
                    name: C.good_name[g].clone(),
                    label: C.good_label[g].clone(),
                    weight: C.weight[g],
                    price: C.base_price[g],
                    color: C.good_color[g].clone(),
                    unit_t: C.unit_t.get(g).copied().flatten(),
                    no_mass: C.no_mass.get(g).filter(|s| !s.is_empty()).cloned(),
                    decay: C.decay.get(g).copied().flatten(),
                    stock0: C.stock0.get(g).copied().flatten(),
                    traded: C.traded.get(g).copied().filter(|&t| !t),
                    stock_months: C.stock_months.get(g).copied().flatten(),
                    opens_dear: C.opens_dear.get(g).copied().filter(|&d| d),
                    shop_when_known: C.shop_when_known.iter().any(|&(i, _)| i == g).then_some(true),
                    begins: match C.good_begins.get(g).copied().unwrap_or_default() {
                        Begins::Start => None,
                        Begins::Idea(t) => Some(RawBegins::Idea(C.tech_name[t].clone())),
                    },
                })
                .collect(),
        },
        services: RawServices {
            names: C.service_name.clone(),
            labels: C.service_label.clone(),
            subsistence: C.subsistence.clone(),
            shares: C.shares.clone(),
            lord_shares: Some(C.lord_shares.clone()),
            shares_rich: Some(C.shares_rich.clone()),
            // a lean that goes nowhere is left unwritten, so that an overlay that
            // adds needs and a richer set for them need not write it too
            shares_lean: (C.shares_lean != C.shares_rich).then(|| C.shares_lean.clone()),
            theta: (!C.theta.is_empty()).then(|| C.theta.clone()),
            props: (0..C.G)
                .filter_map(|g| {
                    let row: BTreeMap<String, f64> =
                        (0..C.S).filter(|&s| C.props[(g, s)] != 0.0).map(|s| (C.service_name[s].clone(), C.props[(g, s)])).collect();
                    (!row.is_empty()).then(|| (C.good_name[g].clone(), row))
                })
                .collect(),
            // wants (docs/rules/wants.md): the ends and room's table, where the content has them
            ends: C.ends.iter().any(|e| e.is_finite()).then(|| {
                (0..C.S).filter(|&s| C.ends[s].is_finite()).map(|s| (C.service_name[s].clone(), C.ends[s])).collect()
            }),
            room: (C.room_life > 0.0).then(|| crate::content::RawRoom {
                life: C.room_life,
                builds: C.room_builds.iter().map(|&(g, m2)| (C.good_name[g].clone(), m2)).collect(),
            }),
        },
        heat: (0..C.G).filter(|&g| C.heat[g] != 0.0).map(|g| (C.good_name[g].clone(), C.heat[g])).collect(),
        sector: (0..C.NS)
            .map(|s| RawSector {
                name: C.sector_name[s].clone(),
                label: C.sector_label[s].clone(),
                good: C.good_name[C.sector_good[s]].clone(),
                alpha: C.sector_alpha[s],
                a: C.sector_A[s],
                field: C.sector_field[s].clone(),
                class: crate::record::DISP[C.sector_class[s] as usize].to_string(),
                digs: C.sector_digs[s],
                mine: C.sector_mine[s],
                square: Some(C.sector_square[s].clone()),
                district: Some(C.sector_district[s].clone()),
                trade: Some(C.sector_trade[s].clone()).filter(|t| !t.is_empty()),
                outputs: crate::content::outputs_card(C, &C.sector_outputs[s]),
            })
            .collect(),
        method: (0..C.M).map(item).collect(),
        tech: (C.M..C.NT).map(item).collect(),
        news: crate::content::RawNews {
            group: C.news_groups.iter().map(|(n, k, m)| crate::content::RawNewsGroup { name: n.clone(), kind: k.clone(), members: m.clone() }).collect(),
            crossing: C.news_crossings.iter().map(|(g, m, t, x)| crate::content::RawCrossing { group: g.clone(), member: m.clone(), title: t.clone(), text: x.clone() }).collect(),
        },
        improvement: C.improvement_lines.clone(),
        land_machines: C.land_machines.clone(),
        goods_section: C.goods_sections.clone(),
        goods_group: C.goods_groups.clone(),
    }
}

/// The stages 1 to `stage` of `over` (a file in the form of
/// `data/content.toml`) laid over `base`; an entry that says no stage is of
/// stage 1. Stage 0 lays nothing.
pub fn lay(base: &Content, over: &str, stage: u32) -> Result<Content, String> {
    lay_with(base, over, stage, false)
}

/// As [`lay`], with the ideas of medicine (an entry with a `medicine` line,
/// docs/rules/medicine.md) laid too where `cures` says so: while the people
/// are kept by age (`people.enabled`). Without them the content is the content
/// without the ideas of medicine, so that with the game's people off nothing a
/// run makes reads them.
pub fn lay_with(base: &Content, over: &str, stage: u32, cures: bool) -> Result<Content, String> {
    lay_world(base, over, stage, cures, &[], None)
}

/// As [`lay_with`], for another world (docs/worlds/README.md): the entries
/// `leave` names are left out of the tree as if of a stage not laid
/// (`TreeParams::leave_out`), and the file `world`, if any, is laid over the
/// tree once it is laid (`TreeParams::world`).
pub fn lay_world(base: &Content, over: &str, stage: u32, cures: bool, leave: &[String], world: Option<&str>) -> Result<Content, String> {
    lay_all(base, over, stage, (cures, false, false), leave, world)
}

/// As [`lay_world`], with the ideas of medicine laid where the first of
/// `(cures, causes)` says so and step 4's first stage where the second does
/// (`TreeParams::causes`, docs/rules/causes.md): its own ideas laid, every
/// year before which an idea may not be found (`found_after`) left unlaid, and
/// the content marked so (`Content::causes`), so that the machines for tasks
/// are read in its form; and step 4's stage 3 where the third does
/// (`tasks.rungs`, docs/rules/tasks.md, "Rungs"): the rungs' ideas laid, an
/// idea whose parent (`needs`) the content lacks left out, and the content
/// marked so (`Content::rungs`), so that each machine for tasks reads its
/// ladder.
pub fn lay_all(base: &Content, over: &str, stage: u32, (cures, causes, rungs): (bool, bool, bool), leave: &[String], world: Option<&str>) -> Result<Content, String> {
    if stage == 0 {
        if let Some(name) = world_named(leave, world.is_some()) {
            return Err(format!("{name} does nothing while tree.stage is 0: a world is laid with the tree's stages, and none is laid"));
        }
        return Ok(base.clone());
    }
    let over: Overlay = toml::from_str(over).map_err(|e| format!("tree: {e}"))?;
    let mut raw = raw_of(base);
    // every name left out is an entry of the tree's stages 1 and on, so that a
    // name mistyped is not taken for a world without it
    let in_tree = |n: &str| {
        over.meta.goods.iter().filter(|o| stage_of(o.stage, 1) >= 1).any(|o| o.name == n)
            || over.sector.iter().filter(|o| stage_of(o.stage, 1) >= 1).any(|o| o.name == n)
            || over.method.iter().chain(&over.tech).filter(|o| stage_of(o.stage, 1) >= 1).any(|o| o.name == n)
    };
    if let Some(n) = leave.iter().find(|n| !in_tree(n)) {
        return Err(format!("tree.leave_out: {n:?} is not a good, sector, method or invention of the tree's stages 1 and on"));
    }
    let mut skip: BTreeSet<String> = leave.iter().cloned().collect();
    with_their_makers(&mut skip, &over);
    lay_raw(&mut raw, &over, (1, stage), 1, "tree", (cures, causes, rungs), &skip, &skip)?;
    let mut improvements = Vec::new();
    if let Some(text) = world {
        let world: Overlay = toml::from_str(text).map_err(|e| format!("world: {e}"))?;
        // the world's own entries are all laid, a name left out of the tree
        // too; a good the tree has and did not lay (left out, or of a later
        // stage) is as a later stage's to the world, unless the world lays it
        // itself: whatever names it is dropped
        let gone: BTreeSet<String> =
            skip.iter().cloned().chain(over.meta.goods.iter().filter(|g| !raw.meta.goods.iter().any(|r| r.name == g.name)).map(|g| g.name.clone())).collect();
        lay_raw(&mut raw, &world, (1, stage), 1, "world", (cures, causes, rungs), &BTreeSet::new(), &gone)?;
        improvements = world.improvement;
    }
    // an idea whose parent the content lacks (left out, or of a later stage) is
    // left out too, as a machine whose idea it lacks is; and so on down
    loop {
        let names: BTreeSet<String> = raw.method.iter().chain(&raw.tech).map(|r| r.name.clone()).collect();
        let before = raw.tech.len();
        raw.tech.retain(|r| r.needs.iter().all(|n| names.contains(n)));
        if raw.tech.len() == before {
            break;
        }
    }
    // causes: no idea has a year before which it may not be found, whoever wrote one
    if causes {
        for r in raw.method.iter_mut().chain(raw.tech.iter_mut()) {
            r.found_after = None;
        }
    }
    let mut C = content_from_raw(&raw).map_err(|e| format!("tree: {e}"))?;
    crate::machines::world_lines(&mut C, improvements)?;
    C.stage = stage;
    C.causes = causes;
    C.rungs = rungs;
    // and the years abroad are history's, every one with its source
    // (`data/abroad_history.toml`); a world's own table still wins (`files`)
    if causes {
        C.abroad = crate::abroad::history().clone();
    }
    // tasks (docs/rules/tasks.md): the game's table, laid again on the new
    // methods by name, where the content laid over had it
    if !base.tasks.is_empty() {
        crate::tasks::fill(&mut C);
    }
    Ok(C)
}

/// The content of a file in the form of `data/content.toml`: its stage 0 laid
/// over nothing. An entry that says no stage is of stage 0, so a file of the
/// older form (each entry whole, no stages) is read as it always was.
pub(crate) fn content_of(text: &str) -> Result<Content, String> {
    let over: Overlay = toml::from_str(text).map_err(|e| format!("content: {e}"))?;
    let (Some(start_year), Some(end_year)) = (over.meta.start_year, over.meta.end_year) else {
        return Err("content: [meta] must give start_year and end_year".to_string());
    };
    let mut raw = RawContent {
        meta: RawMeta { start_year, end_year, stage: over.meta.stage, goods: Vec::new() },
        services: RawServices {
            names: Vec::new(),
            labels: Vec::new(),
            subsistence: Vec::new(),
            shares: Vec::new(),
            lord_shares: None,
            shares_rich: None,
            shares_lean: None,
            theta: None,
            props: BTreeMap::new(),
            ends: None,
            room: None,
        },
        heat: BTreeMap::new(),
        sector: Vec::new(),
        method: Vec::new(),
        tech: Vec::new(),
        news: over.news.clone(),
        improvement: over.improvement.clone(),
        land_machines: over.land_machines.clone(),
        goods_section: over.goods_section.clone(),
        goods_group: over.goods_group.clone(),
    };
    lay_raw(&mut raw, &over, (0, 0), 0, "content", (false, false, false), &BTreeSet::new(), &BTreeSet::new())?;
    content_from_raw(&raw)
}

/// The entries of `over` whose stage is within `(lo, hi)` laid over `raw`, in
/// the order written; `bare` is the stage of an entry that says none. Errors
/// begin with `who`. An idea of medicine is laid only with `cures`, an entry
/// of step 4's first stage (`causes = true`) only with `causes`, and a rung of
/// its stage 3 (`rungs = true`) only with `rungs`.
/// A method that makes a good in `skip` joins it there: a world without the good
/// has no works that makes it.
fn with_their_makers(skip: &mut BTreeSet<String>, over: &Overlay) {
    let makers: Vec<String> = over.method.iter().filter(|o| o.output.as_ref().is_some_and(|g| skip.contains(g))).map(|o| o.name.clone()).collect();
    skip.extend(makers);
}

/// Lays `over`'s entries of stages `lo` to `hi` over `raw`. An entry whose name
/// is in `skip` is not laid (`TreeParams::leave_out`), and a good in `gone` is
/// as a good of a later stage to what names it: dropped without complaint. The
/// content's own lays and the tree's built in give both empty.
#[allow(clippy::too_many_arguments)]
fn lay_raw(raw: &mut RawContent, over: &Overlay, (lo, hi): (u32, u32), bare: u32, who: &str, (cures, causes, rungs): (bool, bool, bool), skip: &BTreeSet<String>, gone: &BTreeSet<String>) -> Result<(), String> {
    let laid = |s: Option<u32>| (lo..=hi).contains(&stage_of(s, bare));
    let missing = |what: &str, name: &str, key: &str| format!("{who}: the new {what} {name:?} has no {key}");

    // goods: a new one goes after the old ones; one of a later stage does not
    // exist yet, and whatever names it below is dropped without complaint
    let later: BTreeSet<&str> = over.meta.goods.iter().filter(|g| stage_of(g.stage, bare) > hi).map(|g| g.name.as_str()).chain(gone.iter().map(|s| s.as_str())).collect();
    for g in over.meta.goods.iter().filter(|g| laid(g.stage) && !skip.contains(&g.name)) {
        match raw.meta.goods.iter_mut().find(|r| r.name == g.name) {
            Some(r) => {
                r.label = g.label.clone().unwrap_or(std::mem::take(&mut r.label));
                r.color = g.color.clone().unwrap_or(std::mem::take(&mut r.color));
                r.weight = g.weight.unwrap_or(r.weight);
                r.price = g.price.unwrap_or(r.price);
                r.unit_t = g.unit_t.or(r.unit_t);
                r.no_mass = g.no_mass.clone().or(r.no_mass.take());
                r.decay = g.decay.or(r.decay);
                r.stock0 = g.stock0.or(r.stock0);
                r.traded = g.traded.or(r.traded);
                r.stock_months = g.stock_months.or(r.stock_months);
                r.opens_dear = g.opens_dear.or(r.opens_dear);
                r.shop_when_known = g.shop_when_known.or(r.shop_when_known);
                r.begins = g.begins.clone().or(r.begins.take());
            }
            None => raw.meta.goods.push(RawGood {
                name: g.name.clone(),
                label: g.label.clone().ok_or_else(|| missing("good", &g.name, "label"))?,
                weight: g.weight.ok_or_else(|| missing("good", &g.name, "weight"))?,
                price: g.price.ok_or_else(|| missing("good", &g.name, "price"))?,
                color: g.color.clone().ok_or_else(|| missing("good", &g.name, "color"))?,
                unit_t: g.unit_t,
                no_mass: g.no_mass.clone(),
                decay: g.decay,
                stock0: g.stock0,
                traded: g.traded,
                stock_months: g.stock_months,
                opens_dear: g.opens_dear,
                shop_when_known: g.shop_when_known,
                begins: g.begins.clone(),
            }),
        }
    }
    let goods: BTreeSet<String> = raw.meta.goods.iter().map(|g| g.name.clone()).collect();
    // a line of goods (inputs, plant, thresholds) without those of a later stage
    let known = |what: &str, g: &str| -> Result<bool, String> {
        if goods.contains(g) {
            Ok(true)
        } else if later.contains(g) {
            Ok(false)
        } else {
            Err(format!("{who}: {what} names a good {g:?} that neither the content nor the overlay has"))
        }
    };

    lay_needs(&mut raw.services, &over.services, &laid, &known, who)?;
    let S = raw.services.names.len();
    let s = &raw.services;
    // stage 0 is checked as the content always was, by `content_from_raw`
    for (what, n) in if lo == 0 { Vec::new() } else { vec![
        ("labels", s.labels.len()),
        ("subsistence", s.subsistence.len()),
        ("shares", s.shares.len()),
        ("shares_rich", s.shares_rich.as_ref().map_or(S, |v| v.len())),
        ("shares_lean", s.shares_lean.as_ref().map_or(S, |v| v.len())),
        ("lord_shares", s.lord_shares.as_ref().map_or(S, |v| v.len())),
        ("theta", s.theta.as_ref().map_or(S, |v| v.len())),
    ] } {
        if n != S {
            return Err(format!("{who}: there are {S} needs and {n} values in the needs' {what}"));
        }
    }
    if lo > 0 && s.theta.as_ref().is_some_and(|v| v.iter().any(|&t| !(t > 0.0))) {
        return Err(format!("{who}: every need's theta must be above nothing"));
    }

    // a row of heat is of its good's stage (the good's first entry in the same
    // file), or of `bare` for a good the file does not list
    let good_stage = |g: &str| over.meta.goods.iter().find(|o| o.name == g).map_or(bare, |o| stage_of(o.stage, bare));
    for (g, v) in &over.heat {
        if (lo..=hi).contains(&good_stage(g)) && known("[heat]", g)? {
            raw.heat.insert(g.clone(), *v);
        }
    }

    for o in over.sector.iter().filter(|o| laid(o.stage) && !skip.contains(&o.name)) {
        match raw.sector.iter_mut().find(|r| r.name == o.name) {
            Some(r) => {
                r.label = o.label.clone().unwrap_or(std::mem::take(&mut r.label));
                if o.good.is_some() {
                    r.outputs.clear();
                }
                r.good = o.good.clone().unwrap_or(std::mem::take(&mut r.good));
                if let Some(t) = &o.outputs {
                    r.outputs = t.clone();
                }
                r.field = o.field.clone().unwrap_or(std::mem::take(&mut r.field));
                r.alpha = o.alpha.unwrap_or(r.alpha);
                r.a = o.a.unwrap_or(r.a);
                r.class = o.class.clone().unwrap_or(std::mem::take(&mut r.class));
                r.digs = o.digs.unwrap_or(r.digs);
                r.mine = o.mine.unwrap_or(r.mine);
                r.square = o.square.clone().or(r.square.take());
                r.district = o.district.clone().or(r.district.take());
                r.trade = o.trade.clone().or(r.trade.take());
            }
            None => raw.sector.push(RawSector {
                name: o.name.clone(),
                label: o.label.clone().ok_or_else(|| missing("sector", &o.name, "label"))?,
                good: o.good.clone().ok_or_else(|| missing("sector", &o.name, "good"))?,
                alpha: o.alpha.ok_or_else(|| missing("sector", &o.name, "alpha"))?,
                a: o.a.ok_or_else(|| missing("sector", &o.name, "A"))?,
                field: o.field.clone().ok_or_else(|| missing("sector", &o.name, "field"))?,
                class: o.class.clone().ok_or_else(|| missing("sector", &o.name, "class"))?,
                digs: o.digs.unwrap_or(false),
                mine: o.mine.unwrap_or(false),
                square: o.square.clone(),
                district: o.district.clone(),
                trade: o.trade.clone(),
                outputs: o.outputs.clone().unwrap_or_default(),
            }),
        }
    }

    // methods and inventions: a table written (inputs, plant, thresholds)
    // replaces the content's whole; any other key changes that key alone
    let line = |what: &str, t: &BTreeMap<String, f64>| -> Result<BTreeMap<String, f64>, String> {
        let mut out = BTreeMap::new();
        for (g, v) in t {
            if known(what, g)? {
                out.insert(g.clone(), *v);
            }
        }
        Ok(out)
    };
    for (list, kind, over_list) in [(&mut raw.method, "method", &over.method), (&mut raw.tech, "invention", &over.tech)] {
        for o in over_list.iter().filter(|o| laid(o.stage) && !skip.contains(&o.name) && (cures || o.medicine.is_none()) && (causes || o.causes != Some(true)) && (rungs || o.rungs != Some(true))) {
            let what = format!("the {kind} {:?}", o.name);
            let r = match list.iter().position(|r| r.name == o.name) {
                Some(k) => &mut list[k],
                None => {
                    let label = o.label.clone().ok_or_else(|| missing(kind, &o.name, "label"))?;
                    list.push(RawMethod { name: o.name.clone(), label, ..RawMethod::default() });
                    list.last_mut().unwrap()
                }
            };
            if let Some(v) = &o.label {
                r.label = v.clone();
            }
            if let Some(v) = &o.output {
                r.output = Some(v.clone());
                r.outputs.clear();
            }
            if let Some(t) = &o.outputs {
                r.outputs = line(&what, t)?;
            }
            if let Some(t) = &o.inputs {
                r.inputs = line(&what, t)?;
            }
            if let Some(t) = &o.capital {
                r.capital = line(&what, t)?;
            }
            if let Some(t) = &o.discover {
                r.discover = BTreeMap::new();
                for (g, v) in t {
                    if known(&what, g)? {
                        r.discover.insert(g.clone(), v.clone());
                    }
                }
            }
            r.heat = o.heat.or(r.heat);
            r.labor = o.labor.or(r.labor);
            r.k0 = o.k0.or(r.k0);
            r.min_capacity = o.min_capacity.or(r.min_capacity);
            r.a0 = o.a0.or(r.a0);
            r.q0 = o.q0.or(r.q0);
            r.b = o.b.or(r.b);
            r.known = o.known.unwrap_or(r.known);
            r.plural = o.plural.unwrap_or(r.plural);
            r.seed = o.seed.unwrap_or(r.seed);
            r.group = o.group.clone().or(r.group.take());
            r.target = o.target.or(r.target);
            r.found_after = o.found_after.or(r.found_after);
            r.per_head = o.per_head.unwrap_or(r.per_head);
            if let Some(v) = &o.needs {
                r.needs = v.clone();
            }
            r.medicine = o.medicine.or(r.medicine);
            r.ground = o.ground.or(r.ground);
            r.ground_history = o.ground_history.or(r.ground_history);
            r.site = o.site.clone().or(r.site.take());
            r.require_site = o.require_site.unwrap_or(r.require_site);
            r.fixed_inputs = o.fixed_inputs.unwrap_or(r.fixed_inputs);
            if let Some(v) = &o.headline {
                r.headline = v.clone();
            }
            if let Some(v) = &o.story {
                r.story = v.clone();
            }
            if let Some(g) = r.group.as_deref() {
                if crate::families::Group::from_name(g).is_none() {
                    return Err(format!("{who}: {what} is of the family trade {g:?}, which is not one of the six"));
                }
            }
        }
    }

    Ok(())
}

/// The needs of the overlay laid over the content's: each list written
/// replaces the content's (the names may only grow), a row of props adds to or
/// changes the needs it names, and then the same for each later change.
fn lay_needs(s: &mut RawServices, o: &OverServices, laid: &dyn Fn(Option<u32>) -> bool, known: &dyn Fn(&str, &str) -> Result<bool, String>, who: &str) -> Result<(), String> {
    // a content laid already has the needs a later change added (care's, docs/rules/care.md):
    // laid again, the lists written for fewer needs are passed over, and the change lays its own
    let fewer = o.names.as_ref().is_some_and(|n| n.len() < s.names.len() && n[..] == s.names[..n.len()]);
    if laid(o.stage) && fewer {
        for (g, row) in &o.props {
            if !known("a row of [services.props]", g)? {
                continue;
            }
            let have = s.props.entry(g.clone()).or_default();
            for (need, v) in row {
                have.insert(need.clone(), *v);
            }
        }
    } else if laid(o.stage) {
        if let Some(names) = &o.names {
            if names.len() < s.names.len() || names[..s.names.len()] != s.names[..] {
                return Err(format!("{who}: the overlay's needs must begin with the content's own, in their order"));
            }
            s.names = names.clone();
        }
        if let Some(v) = &o.labels {
            s.labels = v.clone();
        }
        if let Some(v) = &o.subsistence {
            s.subsistence = v.clone();
        }
        if let Some(v) = &o.shares {
            s.shares = v.clone();
        }
        if let Some(v) = &o.shares_rich {
            s.shares_rich = Some(v.clone());
        }
        if let Some(v) = &o.shares_lean {
            s.shares_lean = Some(v.clone());
        }
        if let Some(v) = &o.lord_shares {
            s.lord_shares = Some(v.clone());
        }
        if let Some(v) = &o.theta {
            s.theta = Some(v.clone());
        }
        if let Some(v) = &o.ends {
            s.ends = Some(v.clone());
        }
        if let Some(r) = &o.room {
            // a good that builds and is not in the content is passed over, as a row of props is
            let mut room = crate::content::RawRoom { life: r.life, builds: BTreeMap::new() };
            for (g, &m2) in &r.builds {
                if known("a good of [services.room] builds", g)? {
                    room.builds.insert(g.clone(), m2);
                }
            }
            s.room = Some(room);
        }
        for (g, row) in &o.props {
            if !known("a row of [services.props]", g)? {
                continue;
            }
            let have = s.props.entry(g.clone()).or_default();
            for (need, v) in row {
                have.insert(need.clone(), *v);
            }
        }
    }
    for c in &o.change {
        lay_needs(s, c, laid, known, who)?;
    }
    Ok(())
}

/// The content a run under `P` is played on: the one given, with the tree's
/// stages of `data/content.toml` (or of `P.tree.file`) laid over it up to
/// `P.tree.stage`. Content that already carries that stage (or a later one) is
/// not laid again, and a world's changes to the tree (`tree.leave_out`,
/// `tree.world`) are then refused by name, since they would do nothing. Either
/// way the files of another world are laid last (`files`): the table of years
/// abroad and the machines for tasks.
pub fn content(P: &Params, C: Content) -> Result<Content, String> {
    if P.tree.stage <= C.stage {
        if P.tasks.rungs != C.rungs && C.stage > 0 {
            return Err(format!(
                "tasks.rungs does nothing here: the content given already carries the tree to stage {}, laid {} the rungs, and they are laid only with the tree",
                C.stage,
                if C.rungs { "with" } else { "without" }
            ));
        }
        if P.tree.causes != C.causes && C.stage > 0 {
            return Err(format!(
                "tree.causes does nothing here: the content given already carries the tree to stage {}, laid {} it, and the switch is laid only with the tree",
                C.stage,
                if C.causes { "with" } else { "without" }
            ));
        }
        if let Some(name) = world_named(&P.tree.leave_out, !P.tree.world.is_empty()) {
            return Err(if P.tree.stage == 0 {
                format!("{name} does nothing while tree.stage is 0: a world is laid with the tree's stages, and none is laid")
            } else {
                format!("{name} does nothing here: the content given already carries the tree to stage {}, and a world is laid only with the tree", C.stage)
            });
        }
        return files(P, C);
    }
    // the ideas of medicine only while the people are played (docs/rules/medicine.md)
    let cures = crate::ages::played(P);
    let read = |what: &str, path: &str| std::fs::read_to_string(path).map_err(|e| format!("{what}: {path}: {e}"));
    // Ship the same tables in the viewer, command-line game and replay.
    // A named world supplies its own tables, as do earlier stages in the compiler.
    let matter = P.tree.stage == GAME_STAGE && P.tree.file.is_empty() && P.tree.world.is_empty() && P.tree.leave_out.is_empty();
    let external = if P.tree.world.is_empty() { None } else { Some(read("tree.world", &P.tree.world)?) };
    let world = if matter { Some(include_str!("../../../data/matter/content.toml")) } else { external.as_deref() };
    let mut laid = if P.tree.file.is_empty() {
        lay_all(&C, DEFAULT_CONTENT_TOML, P.tree.stage, (cures, P.tree.causes, P.tasks.rungs), &P.tree.leave_out, world)?
    } else {
        lay_all(&C, &read("tree", &P.tree.file)?, P.tree.stage, (cures, P.tree.causes, P.tasks.rungs), &P.tree.leave_out, world)?
    };
    if matter {
        if P.tasks.file.is_empty() {
            let tasks = concat!(
                include_str!("../../../data/matter/tasks.toml"), "\n",
                include_str!("../../../data/matter/market_tasks.toml"),
            );
            laid.tasks = crate::tasks::table_from(&laid, tasks)?;
        }
        crate::goods_groups::lay_matter(&mut laid)?;
    }
    files(P, laid)
}

/// FOR THE TESTS: the content `params::test_params` is played on: the tree's
/// own stages of `data/content.toml` laid to the game's stage, without the
/// Matter world, made once and cloned. Given to `sim::start` with those
/// parameters it is used as it is, since it already carries the tree.
pub fn test_content() -> Content {
    static MADE: std::sync::OnceLock<Content> = std::sync::OnceLock::new();
    MADE.get_or_init(|| {
        let P = crate::params::test_params();
        let cures = crate::ages::played(&P);
        let laid = lay_all(&crate::content::default_content(), DEFAULT_CONTENT_TOML, P.tree.stage, (cures, P.tree.causes, P.tasks.rungs), &[], None)
            .expect("the tree lays on data/content.toml");
        files(&P, laid).expect("the small content needs no file")
    })
    .clone()
}

/// The first of a world's changes to the tree that is set, by its parameter's
/// name: what is refused where no tree is laid.
fn world_named(leave: &[String], world: bool) -> Option<&'static str> {
    if !leave.is_empty() {
        Some("tree.leave_out")
    } else if world {
        Some("tree.world")
    } else {
        None
    }
}

/// The tables a run may read from files of its own in place of those built in
/// (docs/worlds/README.md): the years abroad knows each idea (`abroad.file`)
/// and the machines for tasks (`tasks.file`), laid by name on the content as it
/// stands. With neither file the content is returned as it was given. The
/// machines are laid only on a content that has the tasks' table, as the one
/// built in is (`lay_with`); on one without it (a content read from a file
/// alone, `--content`) `tasks.file` would do nothing, and is refused.
pub fn files(P: &Params, mut C: Content) -> Result<Content, String> {
    if !P.abroad.file.is_empty() {
        C.abroad = crate::abroad::table_for(P)?;
    }
    if !P.tasks.file.is_empty() {
        if C.tasks.is_empty() {
            return Err(format!("tasks.file does nothing here: the content has no table of tasks to lay {} on (a content read from a file alone has none)", P.tasks.file));
        }
        let text = std::fs::read_to_string(&P.tasks.file).map_err(|e| format!("tasks: {}: {e}", P.tasks.file))?;
        C.tasks = crate::tasks::table_from(&C, &text).map_err(|e| format!("{e} (in {})", P.tasks.file))?;
    }
    // husbandry's line, only under its switch (docs/rules/machines.md)
    crate::machines::lay(P, &mut C)?;
    // a method or a sector that makes two goods waits for their market, and a
    // sector works a field the world makes; under joint (docs/rules/joint.md)
    // only a pit or a quarry that makes two goods waits
    if P.joint.enabled {
        crate::joint::check_content(&C)?;
    } else {
        crate::content::one_output_each(&C)?;
    }
    crate::world::fields_made(&C)?;
    crate::wants::check_drink(&C, P)?;
    Ok(C)
}

/// The game's content at a stage of the tree: `default_content()` with the
/// tree's stages of the file built in laid over it.
pub fn game_content_at(stage: u32) -> Content {
    lay(&crate::content::default_content(), DEFAULT_CONTENT_TOML, stage).expect("embedded data/content.toml is valid")
}

// ---------------------------------------------------------------- what the engine reads

/// Monthly loss of stock of each good: what its card in the content says, and
/// nothing for a good whose card does not say. Until 10 December 2026 the port's
/// sixteen goods had theirs in a table of their own (`P.decay`); their cards now
/// carry the same numbers.
pub fn decay(C: &Content) -> Vec<f64> {
    (0..C.G).map(|g| decay_of(C, g)).collect()
}

/// Good `g`'s monthly loss of stock, as [`decay`] gives it.
fn decay_of(C: &Content, g: usize) -> f64 {
    C.decay.get(g).copied().flatten().unwrap_or(0.0)
}

/// What is lost of each good's stock left at a month's end, once the month's
/// sales are taken out of it: its decay, and all of it for a good that does
/// not keep (`stock_months = 0`, electricity), whose month's make is what the
/// next month sells and no more. `econ::step_month` and the books
/// (`accounts::note_month`) both read this, so the books count the loss as
/// spoiled. With no such good it is `decay`, to the bit.
pub fn month_loss(C: &Content, P: &Params) -> Vec<f64> {
    let mut d = decay(C);
    for (g, v) in d.iter_mut().enumerate() {
        // under `prices.spoils_unkept` a good that spoils is not kept either
        if !keeps(C, g) || crate::prices::unkept(&P.prices, *v) {
            *v = 1.0;
        }
    }
    d
}

/// False for a good that does not keep from one month to the next
/// (`stock_months = 0` in the content: electricity).
pub fn keeps(C: &Content, g: usize) -> bool {
    C.stock_months.get(g).copied().flatten() != Some(0.0)
}

/// The gap the month's price of good `g` in a town moves on (`econ::step_month`,
/// read as the port's rule reads it: above nothing while the market wants more).
/// For a good that keeps, how far the merchants' stock `stock` is below the
/// months of sales they mean to hold (`stock_months`, or the island's
/// `price_target_months`) times the smoothed sales `outflow`, as a share of the
/// larger. For a good that does not keep, the month's asking against its
/// making, `(asked - made) / max(asked, made)`, and nothing where neither.
pub fn price_gap(C: &Content, P: &Params, g: usize, stock: f64, outflow: f64, asked: f64, made: f64) -> f64 {
    // under `prices.spoils_unkept` a good that spoils is read as one that does not keep
    let months = C.stock_months.get(g).copied().flatten();
    let months = if P.prices.spoils_unkept && crate::prices::unkept(&P.prices, decay_of(C, g)) { Some(0.0) } else { months };
    match months {
        Some(m) if m == 0.0 => {
            let big = asked.max(made);
            if big > 1e-12 { (asked - made) / big } else { 0.0 }
        }
        Some(m) => {
            let target = m * outflow;
            (target - stock) / target.max(stock).max(1e-9)
        }
        None => {
            let target = P.price_target_months * outflow;
            (target - stock) / target.max(stock).max(1e-9)
        }
    }
}

/// The stock the merchants mean to hold of good `g` against smoothed sales of
/// `outflow`, as [`price_gap`] reads it: `stock_months` (or the island's
/// `price_target_months`) of them. None for a good that is not stocked (one
/// that does not keep, and under `prices.spoils_unkept` one that spoils).
/// `prices.flow_stock` reads whether it is some (docs/rules/prices.md, "A
/// stock sold down is not a shortage").
pub fn stock_target(C: &Content, P: &Params, g: usize, outflow: f64) -> Option<f64> {
    let months = C.stock_months.get(g).copied().flatten();
    let months = if P.prices.spoils_unkept && crate::prices::unkept(&P.prices, decay_of(C, g)) { Some(0.0) } else { months };
    match months {
        Some(m) if m == 0.0 => None,
        Some(m) => Some(m * outflow),
        None => Some(P.price_target_months * outflow),
    }
}

/// The price a good opens at in every town: its base price, or its ceiling for
/// a good the overlay marks `opens_dear`. Such a good is had nowhere in 1750
/// and cannot be made for a century, and at its base price it would be bought
/// as if it could: electricity is then the cheapest fuel on the island, and
/// every works would put most of its heat on a fuel it could not get (a works
/// makes what its scarcest input allows); electrical goods the cheapest of the
/// household goods. The price rule would carry either to its ceiling anyway,
/// where nobody makes it (the stock's gap, or the asking's, is 1 while it is
/// asked for and not had), but only after some forty months of hunger for it.
pub fn opening_price(st: &crate::state::State, C: &Content, P: &Params, g: usize) -> f64 {
    if C.opens_dear.get(g).copied().unwrap_or(false) { crate::longrun::ceiling(st, P, C, g) } else { C.base_price[g] }
}

/// Opening stock a head of good `g`: what its card in the content says, and
/// nothing for a good whose card does not say. Until 10 December 2026 the port's
/// sixteen goods had theirs in a table in `sim::start`.
pub fn stock0(C: &Content, g: usize) -> f64 {
    C.stock0.get(g).copied().flatten().unwrap_or(0.0)
}

/// The logit's width within each need: the content's, or the port's one
/// number for all of them.
pub fn widths(C: &Content, P: &Params) -> Vec<f64> {
    if C.theta.len() == C.S { C.theta.clone() } else { vec![P.logit_theta; C.S] }
}

/// The goods carried between towns, in their order: all of them in the port.
pub fn traded_goods(C: &Content) -> Vec<usize> {
    (0..C.G).filter(|&g| C.traded.get(g).copied().unwrap_or(true)).collect()
}

/// The goods whose delivered price at a cell anybody reads: those some method
/// takes as an input, and the fuels. Under the port all are marked, and the
/// yearly pass is the port's.
pub fn delivered_goods(C: &Content) -> Vec<bool> {
    (0..C.G).map(|g| C.stage == 0 || C.heat[g] > 0.0 || (0..C.M).any(|m| C.m_in[(m, g)] > 0.0)).collect()
}

/// Plant waits, in one market: `have` is the stock, `first` what households and
/// the works at work asked for, `all` that and the orders for new plant and for
/// the materials of railways and canals. The day's trade is served first and
/// the orders share what is left. Returns the share of what it asked for that
/// each is given: the day's trade, then the orders. Nobody is given more than
/// the market has.
pub fn served_first(have: f64, first: f64, all: f64) -> (f64, f64) {
    let fill = if first > 1e-12 { (have / first).min(1.0) } else { 1.0 };
    let left = (have - fill * first).max(0.0);
    let asked = all - first;
    let fill_plant = if asked > 1e-12 { (left / asked).min(1.0) } else { 1.0 };
    (fill, fill_plant)
}

/// Plant waits in every town's market (`econ::step_month`): `inv` is the stock,
/// `first` and `all` the requests as in `served_first`. `fill` becomes the
/// day's trade's and the orders' is returned.
pub fn plant_waits(inv: &Mat, first: &Mat, all: &Mat, fill: &mut Mat) -> Mat {
    let mut fill_plant = Mat::zeros(fill.rows, fill.cols);
    for k in 0..fill.data.len() {
        (fill.data[k], fill_plant.data[k]) = served_first(inv.data[k], first.data[k], all.data[k]);
    }
    fill_plant
}

/// What the canals' clock asks of `good` before a first survey
/// (`canals::knowledge`), as a share of the canals' own number: all of it,
/// but for stone with a stage laid (`TreeParams::canal_stone`).
pub fn canal_clock(C: &Content, P: &Params, good: &str) -> f64 {
    if C.stage > 0 && good == "stone" { P.tree.canal_stone } else { 1.0 }
}

/// The 1750 trades of the goods the port does not have. `need` is what each
/// town's households want of every good a month (and, for the port's goods,
/// what its own plan adds); this adds what the seeded works will themselves
/// buy of the new goods, and returns the goods to found works for, in the
/// order they are to be founded (a good before the goods it is made of).
pub fn seed_plan(C: &Content, P: &Params, need: &mut Mat) -> Vec<usize> {
    if C.stage == 0 || !P.tree.seed_trades {
        return Vec::new();
    }
    let mut plan: Vec<usize> = Vec::new();
    for m in (0..C.M).filter(|&m| C.method_seed[m] && C.tech_known[m]) {
        if !plan.contains(&C.method_out[m]) {
            plan.push(C.method_out[m]);
        }
    }
    // a good that feeds another on the list comes after it: its need then
    // counts what the first one's works will buy
    let feeds = |a: usize, b: usize| (0..C.M).any(|m| C.method_seed[m] && C.method_makes(m, b) && C.m_in[(m, a)] > 0.0);
    let mut order: Vec<usize> = Vec::new();
    while !plan.is_empty() {
        let k = plan.iter().position(|&g| !plan.iter().any(|&h| h != g && feeds(g, h))).unwrap_or(0);
        order.push(plan.remove(k));
    }
    for &g in &order {
        // the first seeded method of g stands for its trade
        for m in (0..C.M).filter(|&m| C.method_seed[m] && C.tech_known[m] && C.method_makes(m, g)) {
            for t in 0..need.rows {
                for h in 0..C.G {
                    if order.contains(&h) && h != g {
                        need[(t, h)] += C.m_in[(m, h)] * need[(t, g)];
                    }
                }
            }
            break;
        }
    }
    order
}

/// A group of shares the observer keeps: its name, its kind ("method",
/// "service" or "heat") and its members.
pub type ShareGroup = (String, String, Vec<String>);

/// The port's groups as far as the content has them: a method group's
/// methods, a need's goods (and the need itself) and the heat's fuels that the
/// content names, and no group left with fewer than two members, as
/// `merge_group` adds none. A world with other goods keeps the groups it can
/// tell; the game has every name, and its groups are the port's whole.
pub fn port_groups(C: &Content) -> Vec<ShareGroup> {
    let has = |kind: &str, group: &str, m: &str| match kind {
        "method" => C.method_name.iter().any(|n| n == m),
        "service" => C.service_name.iter().any(|n| n == group) && C.good_index.contains_key(m),
        _ => C.good_index.get(m).is_some_and(|g| C.fuel_goods.contains(g)),
    };
    C.news_groups
        .iter()
        .map(|(n, k, mem)| (n.clone(), k.clone(), mem.iter().filter(|m| has(k, n, m)).cloned().collect::<Vec<_>>()))
        .filter(|(_, _, mem)| mem.len() > 1)
        .collect()
}

/// The observer's groups with the tree laid: the port's own, each with any
/// further good that now serves its need or method that now makes its good,
/// then a group for every need and every good that has more than one member
/// and no group yet. Under the port (`C.stage == 0`) the list is the port's.
pub fn share_groups(C: &Content) -> Vec<ShareGroup> {
    let mut groups = port_groups(C);
    if C.stage == 0 {
        return groups;
    }
    for (s, need) in C.service_name.iter().enumerate() {
        let serve: Vec<String> = (0..C.G).filter(|&g| C.props[(g, s)] > 0.0).map(|g| C.good_name[g].clone()).collect();
        merge_group(&mut groups, need, "service", serve);
    }
    for (g, good) in C.good_name.iter().enumerate() {
        let makers: Vec<String> = (0..C.M).filter(|&m| C.method_makes(m, g)).map(|m| C.method_name[m].clone()).collect();
        merge_group(&mut groups, good, "method", makers);
    }
    // the works' heat, with any fuel the overlay adds (electricity, from stage 6;
    // stage 1 adds none, and the group is the port's)
    let fuels: Vec<String> = C.fuel_goods.iter().map(|&g| C.good_name[g].clone()).collect();
    merge_group(&mut groups, "heat", "heat", fuels);
    groups
}

/// Facts of the content after 1900 (docs/rules/tree.md, "After 1900:
/// electricity"), for the sweep's table under "Work and wages": nothing for a
/// content without electricity. In 1890 and at the marks from 1900:
///
/// - `electricity_warmth_share_Y`: of the fuel and light households and
///   landlords bought, in units of warmth, the share electricity gave (the
///   observer's `share_warmth_electricity`);
/// - `electricity_heat_share_Y`: of the works' heat, the share electricity gave;
/// - `stations_towns_Y`: towns with a coal power station standing at the year's end;
/// - `electricity_lost_Y`: of the electricity made in the year, the share lost
///   at the months' ends (the books' `spoiled` over `made`);
/// - `electricity_over_coal_heat_Y`: electricity's price over coal's for a unit
///   of heat, each the year's mean price in the towns that bought electricity,
///   weighted by what they bought of it;
/// - `electricals_to_households_Y` and `electricals_to_plant_Y`: of the
///   electrical goods bought in the year, the shares households (with landlords
///   and families) and plant (works being built, the land's machines, railways
///   and canals) took.
///
/// And `found_year_coal_power_station`, `found_year_electrical_works`.
pub fn facts(r: &crate::sim::RunResult) -> Vec<(String, crate::facts::Kind, f64)> {
    use crate::facts::Kind;
    use crate::accounts::{GOODS_FIELDS, KG};
    let (st, C) = (&r.state, &r.content);
    let mut out = Vec::new();
    let (Some(&ge), Some(&gx), Some(&gc)) = (C.good_index.get("electricity"), C.good_index.get("electricals"), C.good_index.get("coal")) else {
        return out;
    };
    let y0 = C.start_year;
    let y1 = y0 + r.rec.n_years as i64 - 1;
    let mut years: Vec<i64> = crate::facts::marks(y0, y1).into_iter().filter(|&y| y >= 1900).collect();
    if (y0..=y1).contains(&1890) {
        years.insert(0, 1890);
    }
    let at = |name: &str, y: i64| st.series.index.get(name).map_or(f64::NAN, |&k| crate::observer::annual(&st.series.data[k], y0, y));
    let ratio = |a: f64, b: f64| if b > 0.0 { a / b } else { f64::NAN };
    let station = C.method_name.iter().position(|n| n == "coal_power_station");
    let col = |name: &str| GOODS_FIELDS.iter().position(|&n| n == name).expect("a goods column");
    let (c_made, c_spoiled, c_price) = (col("made"), col("spoiled"), col("price"));
    let c_hh = [col("households"), col("landlords"), col("families")];
    let c_plant = [col("building"), col("land"), col("projects")];
    let c_use = [col("works_inputs"), col("works_fuel")];
    let (T, G) = (st.T_max, C.G);
    let heat = |g: usize| C.heat[g];
    for &y in &years {
        out.push((format!("electricity_warmth_share_{y}"), Kind::Share, at("share_warmth_electricity", y)));
        out.push((format!("electricity_heat_share_{y}"), Kind::Share, at("share_heat_electricity", y)));
        let towns: std::collections::BTreeSet<usize> = (0..st.F_count)
            .filter(|&f| Some(st.f_method[f]) == station && st.f_born[f] <= y && (st.f_alive[f] || st.f_died[f] > y))
            .map(|f| st.f_town[f])
            .collect();
        out.push((format!("stations_towns_{y}"), Kind::Count, if station.is_some() { towns.len() as f64 } else { f64::NAN }));
        // the books of the year, where they were kept
        let book = st.acct.years.iter().position(|b| b.year == y).and_then(|k| st.acct.year(k));
        let (mut made, mut lost, mut bought_e, mut pe, mut pc) = (0.0, 0.0, 0.0, 0.0, 0.0);
        let (mut x_hh, mut x_plant, mut x_all) = (0.0, 0.0, 0.0);
        if let Some(b) = &book {
            let v = |t: usize, g: usize, c: usize| b.goods[(t * G + g) * KG + c] as f64;
            for t in 0..T {
                made += v(t, ge, c_made);
                lost += v(t, ge, c_spoiled);
                let e: f64 = c_hh.iter().chain(&c_plant).chain(&c_use).map(|&c| v(t, ge, c)).sum();
                bought_e += e;
                pe += e * v(t, ge, c_price);
                pc += e * v(t, gc, c_price);
                let hh: f64 = c_hh.iter().map(|&c| v(t, gx, c)).sum();
                let plant: f64 = c_plant.iter().map(|&c| v(t, gx, c)).sum();
                x_hh += hh;
                x_plant += plant;
                x_all += hh + plant + c_use.iter().map(|&c| v(t, gx, c)).sum::<f64>();
            }
        }
        let (n, kn) = (book.is_some(), f64::NAN);
        out.push((format!("electricity_lost_{y}"), Kind::Share, if n { ratio(lost, made) } else { kn }));
        let per_heat = ratio(ratio(pe, bought_e) / heat(ge), ratio(pc, bought_e) / heat(gc));
        out.push((format!("electricity_over_coal_heat_{y}"), Kind::Ratio, if n { per_heat } else { kn }));
        out.push((format!("electricals_to_households_{y}"), Kind::Share, if n { ratio(x_hh, x_all) } else { kn }));
        out.push((format!("electricals_to_plant_{y}"), Kind::Share, if n { ratio(x_plant, x_all) } else { kn }));
    }
    for name in ["coal_power_station", "electrical_works"] {
        let found = C.tech_name.iter().position(|n| n == name).map(|t| st.tech_year[t]).filter(|&y| y >= y0);
        out.push((format!("found_year_{name}"), Kind::Year, found.map_or(f64::NAN, |y| y as f64)));
    }
    out
}

fn merge_group(groups: &mut Vec<ShareGroup>, name: &str, kind: &str, members: Vec<String>) {
    match groups.iter_mut().find(|(n, k, _)| n == name && k == kind) {
        Some((_, _, have)) => {
            for m in members {
                if !have.contains(&m) {
                    have.push(m);
                }
            }
        }
        None if members.len() > 1 => groups.push((name.to_string(), kind.to_string(), members)),
        None => {}
    }
}

/// News of a new way of making a good overtaking the old, for the methods the
/// port has no words for: (group, member, title, text), as the observer's own.
pub fn crossings(C: &Content, groups: &[ShareGroup]) -> Vec<(String, String, String, String)> {
    // the port's own, for the groups and members the content has (`port_groups`)
    let kept = |g: &str, m: &str| groups.iter().any(|(n, _, mem)| n == g && mem.iter().any(|x| x == m));
    let mut out: Vec<(String, String, String, String)> =
        C.news_crossings.iter().filter(|(g, m, _, _)| kept(g, m)).cloned().collect();
    if C.stage == 0 {
        return out;
    }
    for (name, _, members) in groups.iter().filter(|(_, k, _)| k == "method") {
        for mem in members {
            let Some(m) = C.method_name.iter().position(|n| n == mem) else { continue };
            if C.tech_known[m] || out.iter().any(|(g, x, _, _)| g == name && x == mem) {
                continue;
            }
            let good = C.good_label[C.method_out[m]].to_lowercase();
            out.push((
                name.clone(),
                mem.clone(),
                format!("{}: now most of the {good}", C.method_label[m]),
                format!("{{share}} of the region's {good} is now made the new way. The older works are paid less each year for the same work."),
            ));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::default_content;

    #[test]
    fn written_out_and_read_back_the_content_is_itself() {
        for mut C in [default_content(), default_content()] {
            let mut back = content_from_raw(&raw_of(&C)).unwrap();
            // the classes of task come from a file of their own, laid again by name
            if !C.tasks.is_empty() {
                crate::tasks::fill(&mut back);
            }
            // the one table with no order of its own
            C.good_index.clear();
            back.good_index.clear();
            assert_eq!(format!("{C:?}"), format!("{back:?}"));
        }
    }

    #[test]
    fn the_days_trade_is_served_before_the_orders_for_plant() {
        // plenty: everyone has what was asked
        assert_eq!(served_first(100.0, 30.0, 50.0), (1.0, 1.0));
        // enough for the day's trade and half of the orders
        assert_eq!(served_first(40.0, 30.0, 50.0), (1.0, 0.5));
        // short of the day's trade: it shares what there is and the orders wait
        assert_eq!(served_first(15.0, 30.0, 50.0), (0.5, 0.0));
        // an empty market, and one nobody asks anything of
        assert_eq!(served_first(0.0, 30.0, 50.0), (0.0, 0.0));
        assert_eq!(served_first(0.0, 0.0, 20.0), (1.0, 0.0));
        assert_eq!(served_first(7.0, 0.0, 0.0), (1.0, 1.0));
        // only orders: they share the stock as the port would share it
        assert_eq!(served_first(5.0, 0.0, 20.0), (1.0, 0.25));
        // whatever is asked, no more leaves the market than it has
        for have in [0.0, 1e-9, 0.3, 7.0, 1e6] {
            for first in [0.0, 1e-13, 0.2, 9.0] {
                for plant in [0.0, 1e-13, 0.5, 40.0] {
                    let (a, b) = served_first(have, first, first + plant);
                    assert!((0.0..=1.0).contains(&a) && (0.0..=1.0).contains(&b));
                    assert!(a * first + b * plant <= have + 1e-9, "{have} {first} {plant}");
                    // and the orders are given nothing (a rounding aside) while the day's trade goes short
                    assert!(a == 1.0 || b < 1e-9 || plant <= 1e-12, "{have} {first} {plant}");
                }
            }
        }
    }

    /// The one file cut in two as it was until 4 December 2026: its stage 0 as
    /// a content file of the older form (each entry whole, no stages), and its
    /// tree as an overlay.
    fn cut(text: &str) -> (String, String) {
        use toml::{Table, Value};
        let all: Table = toml::from_str(text).unwrap();
        let first = |v: &Value| v.get("stage").and_then(|s| s.as_integer()) == Some(0);
        let unstaged = |v: &Value| {
            let mut t = v.as_table().unwrap().clone();
            t.remove("stage");
            Value::Table(t)
        };
        let (mut zero, mut tree) = (Table::new(), Table::new());
        // the goods, and the years with stage 0
        let mut meta = all["meta"].as_table().unwrap().clone();
        let goods = meta.remove("goods").unwrap();
        let goods = goods.as_array().unwrap();
        let named: Vec<String> = goods.iter().filter(|g| first(g)).map(|g| g["name"].as_str().unwrap().to_string()).collect();
        meta.insert("goods".into(), Value::Array(goods.iter().filter(|g| first(g)).map(unstaged).collect()));
        zero.insert("meta".into(), Value::Table(meta));
        let mut over = Table::new();
        over.insert("goods".into(), Value::Array(goods.iter().filter(|g| !first(g)).cloned().collect()));
        tree.insert("meta".into(), Value::Table(over));
        // the needs: the table is stage 0, its changes the tree's
        let mut needs = unstaged(&all["services"]).as_table().unwrap().clone();
        let mut changes = Table::new();
        changes.insert("change".into(), needs.remove("change").unwrap());
        zero.insert("services".into(), Value::Table(needs));
        tree.insert("services".into(), Value::Table(changes));
        // heat by its good's stage
        let (h0, h1): (Table, Table) = all["heat"].as_table().unwrap().clone().into_iter().partition(|(g, _)| named.contains(g));
        zero.insert("heat".into(), Value::Table(h0));
        tree.insert("heat".into(), Value::Table(h1));
        for list in ["sector", "method", "tech"] {
            let entries = all[list].as_array().unwrap();
            zero.insert(list.into(), Value::Array(entries.iter().filter(|e| first(e)).map(unstaged).collect()));
            tree.insert(list.into(), Value::Array(entries.iter().filter(|e| !first(e)).cloned().collect()));
        }
        // the news's shares, the land's lines, its machines' ladder and the
        // goods' groups are stage 0's (they say no stage)
        for key in ["news", "improvement", "land_machines", "goods_section", "goods_group"] {
            if let Some(v) = all.get(key) {
                zero.insert(key.into(), v.clone());
            }
        }
        (toml::to_string(&zero).unwrap(), toml::to_string(&tree).unwrap())
    }

    #[test]
    fn the_one_file_lays_as_the_two_it_was_made_of() {
        // every entry says its stage, so the file reads the same as content and as a tree
        let all: toml::Table = toml::from_str(DEFAULT_CONTENT_TOML).unwrap();
        let says = |v: &toml::Value| v.get("stage").and_then(|s| s.as_integer()).is_some();
        let entries = all["meta"]["goods"].as_array().unwrap().iter().chain(["sector", "method", "tech"].iter().flat_map(|l| all[*l].as_array().unwrap()));
        for e in entries.chain([&all["services"]]).chain(all["services"]["change"].as_array().unwrap()) {
            assert!(says(e), "an entry with no stage: {:?}", e.get("name"));
        }
        let printed = |C: &Content| {
            let mut C = C.clone();
            C.good_index.clear();
            format!("{C:?}")
        };
        let (zero, tree) = cut(DEFAULT_CONTENT_TOML);
        // stage 0, read by the reader of the older form, is the one file's stage 0
        let raw: RawContent = toml::from_str(&zero).unwrap();
        assert_eq!(printed(&content_from_raw(&raw).unwrap()), printed(&crate::content::content_from_str(DEFAULT_CONTENT_TOML).unwrap()));
        assert_eq!(printed(&crate::content::content_from_str(&zero).unwrap()), printed(&content_from_raw(&raw).unwrap()));
        // and the tree, laid alone over it, is the one file's at every stage
        for stage in 0..=GAME_STAGE + 1 {
            assert_eq!(printed(&lay(&default_content(), &tree, stage).unwrap()), printed(&game_content_at(stage)), "stage {stage}");
        }
    }

    #[test]
    fn stage_nothing_lays_nothing() {
        let mut C = default_content();
        let mut same = lay(&C, DEFAULT_CONTENT_TOML, 0).unwrap();
        C.good_index.clear();
        same.good_index.clear();
        assert_eq!(format!("{C:?}"), format!("{same:?}"));
    }
}
