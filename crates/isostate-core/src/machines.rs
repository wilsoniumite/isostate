//! Machines: bought where they pay, better with every ton of steel poured, and
//! new methods that start from what the trade already knows.
//! `docs/rules/machines.md` is the longer account.
//!
//! The port gives the land three kinds of machine: pumps and wagonways in the
//! mines, and late in the century machinery on the farms. Each is bought per
//! unit of output whatever it costs, each adds a fixed amount for ever, and
//! quarries and clay pits get none. Three things follow, and this module answers
//! each of them:
//!
//! 1. *A machinery famine.* When farm machinery is found every farm buys it at
//!    once and at any price. Here a machine is taken by the share of farms
//!    where it earns more than it costs at today's prices ([`uses`]), so
//!    adoption follows the price of machinery instead of driving it. And a
//!    machine stands for years ([`end_month`]): what it adds follows what was
//!    bought over those years, not what the market could deliver last month.
//! 2. *Nothing gets better after 1800.* Here machines have a learning curve of
//!    their own, on all the steel the island has poured ([`quality`]), in the
//!    same form as the methods' curves. A better machine adds more in the mine
//!    and on the farm, and in time is good enough to pay in a quarry or a clay
//!    pit. Steel matters because of it: a converter that triples the steel
//!    poured brings the better machine sooner.
//! 3. *A converter nobody builds.* A new way of making a good the island
//!    already makes starts from part of the skill of the old way
//!    ([`inherit_skill`]). The rest of that story is content: what a converter
//!    costs to build and what a steel rail is worth (`content::machines_content`).
//!
//! Switched off, none of these functions does anything and the state they keep
//! stays empty.

use isostate_globe::m;
use serde::{Deserialize, Serialize};

use crate::content::Content;
use crate::mat::Mat;
use crate::params::Params;
use crate::state::State;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct MachineParams {
    /// Machines are bought where they pay, improve with the steel poured, and a
    /// new method inherits part of its predecessor's skill.
    pub enabled: bool,
    /// How far farms and pits differ. A machine is taken on no output where it
    /// only earns its cost, on all of it where it earns its cost
    /// `1 + adopt_span` times over, and in proportion between.
    pub adopt_span: f64,
    /// Pumps in the mines are bought by the same rule. False: as the port buys
    /// them, per unit of output whatever they cost. Measured both ways; see
    /// docs/rules/machines.md for why they are left as they were.
    pub adopt_pumps: bool,
    /// Wagonways in the mines likewise. On, the real wage of 1800 is a tenth
    /// lower and the steel rail mill is never found: the rails that teach the
    /// island to roll rails are the ones the collieries lay at a loss.
    pub adopt_wagonways: bool,
    /// A district changing market keeps the old town's share of land
    /// equipped, including when that share is zero.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub donor_stock: bool,
    /// Months a machine stands. The machines at work move towards what is being
    /// bought by one part in this many each month.
    pub life_months: f64,
    /// The machines' own learning curve: quality = (1 + Q / quality_Q0)^quality_b,
    /// where Q is all the steel made so far, by any method.
    pub quality_Q0: f64,
    pub quality_b: f64,
    /// Quality stops here (as the methods stop at `learn_cap`).
    pub quality_cap: f64,
    /// What a machine of quality q adds to a quarry's or a clay pit's output:
    /// `quarry_reach * (q - 1)`. The engines of 1750 (q = 1) add nothing there.
    pub quarry_reach: f64,
    /// Machinery a quarry or clay pit buys per unit of output worked by machine.
    pub quarry_input: f64,
    /// A learned method starts from this share of the skill of an earlier
    /// learned method of making the same good (0 = from its own A0 only).
    pub inherit: f64,
    /// A STAND-IN (docs/rules/machines.md, "The ceiling's ramp"): from 1901
    /// the ceiling on quality rises by this much a year over `quality_cap`, to
    /// `ramp_top`, standing for the generations of farm and pit machinery the
    /// content does not have. 0 is no ramp; it never acts before `ramp_from`.
    pub ramp: f64,
    pub ramp_top: f64,
    /// The first year the ramp acts in (1901: the played century stood as it was).
    pub ramp_from: i64,
    /// Step 4, stage 6 (docs/rules/machines.md, "Husbandry bought where it
    /// pays"): improved husbandry is an improvement of the ground bought where
    /// it pays, from its line in the content (`Content::improvements`), in
    /// place of `husbandry_boost`'s free lift. Off by default, and left out of
    /// params.json while off. Refused while the machines are off, and while
    /// its line has no lift read from a source (docs/designs/husbandry.md).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub husbandry_bought: bool,
    /// Step 4, stage 4 (docs/rules/machines.md, "The land's rungs"): the
    /// land machines' ceiling is a ladder of rungs written in the content
    /// (`[land_machines]`), each eased in by a town's know of its idea, in
    /// place of `quality_cap` and the ramp, which are not read. Off by
    /// default, and left out of params.json while off. Refused while the
    /// machines are off, and while `longrun.standin_growth` is on.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub rungs: bool,
}

impl crate::params::Rule for MachineParams {
    const SWITCH: Option<&'static str> = Some("enabled");
    // what a farm's lift is made of, from the first month
    // and the ladder its machines climb (`rungs`)
    const AT_START: crate::params::AtStart = crate::params::AtStart::These(&["husbandry_bought", "rungs"]);
}

impl Default for MachineParams {
    /// Off: what the port runs with.
    fn default() -> MachineParams {
        MachineParams {
            enabled: false,
            adopt_span: 6.0,
            adopt_pumps: false,
            adopt_wagonways: false,
            donor_stock: false,
            life_months: 96.0,
            quality_Q0: 1_000_000.0,
            quality_b: 0.6,
            quality_cap: 4.0,
            quarry_reach: 1.0,
            quarry_input: 0.001,
            inherit: 0.5,
            ramp: 0.0,
            ramp_top: 9.0,
            ramp_from: RAMP_FROM,
            husbandry_bought: false,
            rungs: false,
        }
    }
}

/// The first year the ceiling's ramp acts in unless `ramp_from` says
/// otherwise: the played century stands as it was.
pub const RAMP_FROM: i64 = 1901;

/// The ceiling's ramp at the turn into `next` (`sim::end_year`): what it adds
/// to `quality_cap` in that year, `ramp` a year from `ramp_from` (so `ramp`
/// in 1901 itself), up to `ramp_top` in all. Nothing while the ramp or the
/// machines are off, and nothing before `ramp_from`.
/// Under `rungs` the ramp is not read, and nothing is written.
pub fn close_year(st: &mut State, P: &Params, next: i64) {
    let M = &P.machines;
    if !M.enabled || M.ramp <= 0.0 || M.rungs {
        return;
    }
    let years = (next - M.ramp_from + 1).max(0) as f64;
    st.machine_cap_lift = (M.ramp * years).min((M.ramp_top - M.quality_cap).max(0.0));
}

impl MachineParams {
    /// The game's machines, with the ceiling's ramp (a stand-in): a tenth a
    /// year from 1901, to 9 in 1950.
    pub fn game() -> MachineParams {
        MachineParams { enabled: true, ramp: 0.1, donor_stock: true, ..MachineParams::default() }
    }
}

/// A method that starts clumsy (A0 below 1) and climbs a learning curve.
fn learned(C: &Content, m: usize) -> bool {
    C.m_b[m] > 0.0 && C.m_A0[m] < 1.0
}

/// The learned methods of making the same good that were found before method
/// `m` was (two found in the same year take the content's order). Empty until
/// `m` itself is found, and for a method that was the first of its kind.
fn predecessors<'a>(st: &'a State, C: &'a Content, m: usize) -> impl Iterator<Item = usize> + 'a {
    let found = learned(C, m) && st.tech_year[m] >= 0;
    (0..C.M).filter(move |&m2| {
        found && m2 != m && learned(C, m2) && C.method_out[m2] == C.method_out[m] && st.tech_year[m2] >= 0 && (st.tech_year[m2], m2) < (st.tech_year[m], m)
    })
}

/// How good machines are now, 1 being the machines of 1750.
///
/// Learning by doing, embodied in the machines. The experience counted is all
/// the steel the island has made: each ton teaches the engine builders
/// something about boilers, shafts and cutting edges, as each unit a method
/// makes teaches the method. Counting only the converter's steel was tried and
/// dropped: the converter is found by a draw that can come thirty years late,
/// and in such a seed nothing got better at all.
///
/// The good the curve learns on is the content's (`[land_machines]`'s
/// `learns_on`, steel in the game's), and the curve is held under the
/// ceiling of `town` ([`ceiling`]), which is the whole island's except under
/// `machines.rungs`.
pub fn quality(st: &State, C: &Content, P: &Params, town: usize) -> f64 {
    let M = &P.machines;
    if !M.enabled || M.quality_b <= 0.0 {
        return 1.0;
    }
    let Some(&learns) = C.good_index.get(&C.land_learns_on) else { return 1.0 };
    // what each method has made of it: its runs times its yield of the good
    let Q: f64 = (0..C.M).filter_map(|m| C.method_outputs[m].iter().find(|o| o.0 == learns).map(|&(_, y)| y * st.method_Q[m])).sum();
    m::powf(1.0 + Q / M.quality_Q0.max(1e-9), M.quality_b).min(ceiling(st, C, P, town).max(1.0))
}

/// The land machines' ceiling in `town`. Under `machines.rungs` it is the
/// content's ladder (`Content::land_rungs`), each rung eased in by the town's
/// know of its idea (`ladder::ceiling`); otherwise it is `quality_cap` (the
/// stand-in's 64 under `longrun.standin_growth`) with the ramp over it from
/// 1901 (`close_year`), the same in every town.
pub fn ceiling(st: &State, C: &Content, P: &Params, town: usize) -> f64 {
    let M = &P.machines;
    if M.rungs {
        return crate::ladder::ceiling(&C.land_rungs, |i| st.know[(town, i)]);
    }
    crate::longrun::quality_cap(P) + if M.ramp > 0.0 { st.machine_cap_lift } else { 0.0 }
}

/// The machines' quality for the island as a whole, for the examples that
/// trace it: while the ceiling is the same in every town, the quality
/// itself; under `machines.rungs`, the towns' mean, each weighted by what its
/// land makes, valued at its prices (`land_weights`).
pub fn island_quality(st: &State, C: &Content, P: &Params) -> f64 {
    if !P.machines.rungs {
        return quality(st, C, P, 0);
    }
    weighted(&land_weights(st, C), |t| quality(st, C, P, t))
}

/// The towns' mean ceiling, weighted as [`island_quality`] weights (the
/// fact `land_machine_ceiling_Y`, under `machines.rungs`).
pub fn island_ceiling(st: &State, C: &Content, P: &Params) -> f64 {
    weighted(&land_weights(st, C), |t| ceiling(st, C, P, t))
}

/// What each town's land made last month, valued at its prices: the weights
/// of the island's means. Every town at one where none has made anything.
pub fn land_weights(st: &State, C: &Content) -> Vec<f64> {
    let mut w = vec![0.0; st.T_max];
    if st.price.rows < st.T_max {
        return w;
    }
    for u in 0..st.ex_sector.len().min(st.ex_out.len()).min(st.ex_town.len()) {
        let t = st.ex_town[u];
        if t < w.len() {
            w[t] += st.ex_out[u] * crate::econ::sector_revenue(C, st.ex_sector[u], t, &st.price);
        }
    }
    w
}

/// The mean of `f` over the towns, weighted by `w`; the plain mean over
/// every town where the weights add to nothing.
fn weighted(w: &[f64], f: impl Fn(usize) -> f64) -> f64 {
    let total: f64 = w.iter().sum();
    if total > 0.0 {
        w.iter().enumerate().filter(|&(_, &x)| x > 0.0).map(|(t, &x)| x * f(t)).sum::<f64>() / total
    } else if w.is_empty() {
        f(0)
    } else {
        (0..w.len()).map(&f).sum::<f64>() / w.len() as f64
    }
}

/// One way a land sector can use machines in one town, at given prices: a
/// line of the content (`Content::improvements`) on one sector.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Use<'c> {
    /// Its line's name: "pump", "wagonway", "farm machinery", "quarry
    /// machinery", "nitrogen", "breeding" or "husbandry" in the game's content.
    pub kind: &'c str,
    /// Its column among the sector's uses in `State::machine_stock` (0 to 3).
    pub slot: usize,
    /// The first good its line buys, and how much of it for a unit of output.
    pub good: usize,
    /// What the machine adds to the output of those who have it, as a share.
    pub boost: f64,
    /// An improvement of the ground (nitrogen, breeding, husbandry): its
    /// boost multiplies the output the farm makes with its machines,
    /// `1 + boost` times, where a machine's adds to the others' ("Nitrogen
    /// and breeding" in docs/rules/machines.md). The line's `adds` says which.
    pub improves: bool,
    /// Units of `good` bought per unit of their own output by those who keep
    /// it up.
    pub input: f64,
    /// Share of the sector worked by people who know how. Shares of a sector
    /// are shares of its farms or pits, each counted by what it makes with no
    /// machine at all.
    pub know: f64,
    /// A unit of output's gain from the machine and the cost of the input for
    /// it, in money; zero for a use that is not bought by this rule.
    pub gain: f64,
    pub cost: f64,
    /// Share of those who know how that keep the machine up at these prices
    /// (1 for a use bought the port's way).
    pub share: f64,
    /// Bought by the rule (true) or the port's way, per unit of output whatever it costs.
    pub priced: bool,
    /// Its line: its place in `Content::improvements`. It buys every good of
    /// the line's `buys` (`good` and `input` are the first of them).
    pub line: usize,
}

/// At most this many machines per land sector: the farm's machinery,
/// nitrogen, breeding and, under `husbandry_bought`, husbandry. (Three until
/// stage 6; the fourth column stays empty while the switch is off.)
pub const SLOTS: usize = 4;

/// A line of the land's machines and improvements, read from the content
/// (`[[improvement]]` in data/content.toml; docs/rules/machines.md, "The
/// land's machines on the content's lines"): known as a town comes to know
/// an idea, lifting the sectors it names, and buying its goods for each
/// unit of their output. Since step 4's stage 4 every machine and
/// improvement of the land is such a line: pumps, wagonways, farm and quarry
/// machinery, nitrogen, breeding, and husbandry (read only under its switch).
#[derive(Clone, Debug, PartialEq)]
pub struct Improvement {
    /// Its name in the content ("husbandry"), and the kind it is:
    /// "husbandry", "machine" (it adds) or "improvement" (it multiplies).
    pub name: String,
    pub kind: &'static str,
    /// The idea a town knows it by (an index into `tech_name`).
    pub known_by: usize,
    /// (sector, lift): what it adds to each sector's output (a machine) or
    /// multiplies it by, `1 + lift` (an improvement of the ground).
    pub lift: Vec<(usize, Amount)>,
    /// (good, amount): what a farm or pit that keeps it up buys for each unit
    /// of its output, good by good.
    pub buys: Vec<(usize, Amount)>,
    /// A machine: its lift adds to the other machines' (the line's `adds`).
    pub adds: bool,
    /// How its lift rides on the machines' quality q ([`quality`]).
    pub rides: Rides,
    /// Bought by the rule where it pays, or the port's way, per unit of
    /// output whatever it costs (the line's `priced`).
    pub priced: Priced,
}

/// A number on a line of the content: written there, or read from a
/// setting the line names, so that a sweep's `--set` still reaches it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Amount {
    Is(f64),
    /// A place in [`SETTINGS`].
    Setting(usize),
}

impl Amount {
    /// Its value under these params.
    pub fn of(self, P: &Params) -> f64 {
        match self {
            Amount::Is(x) => x,
            Amount::Setting(i) => (SETTINGS[i].1)(P),
        }
    }
}

/// How a line's lift rides on the machines' quality q: not at all (an
/// improvement of the ground has its own fixed ceiling), times q (a pump, a
/// wagonway, farm machinery: `rides = "q"`), or times q − 1, so that the
/// engines of 1750 add nothing (the quarries' machinery: `rides = "q - 1"`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Rides {
    No,
    Q,
    QLessOne,
}

/// Whether a line is bought by the rule where it pays: always (the
/// default), never (the port's way), or as a switch the line names says.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Priced {
    Always,
    Never,
    /// A place in [`SWITCHES`].
    Switch(usize),
}

/// The settings a line of the content may read a number from, by the names
/// `--set` gives them: the four machines' boosts and inputs, which sweeps set
/// and params.json carries, stay settings, and each line names the ones it
/// reads.
pub const SETTINGS: [(&str, fn(&Params) -> f64); 8] = [
    ("pump_boost", |P| P.pump_boost),
    ("pump_input", |P| P.pump_input),
    ("wagon_boost", |P| P.wagon_boost),
    ("wagon_input", |P| P.wagon_input),
    ("farm_mach_boost", |P| P.farm_mach_boost),
    ("farm_mach_input", |P| P.farm_mach_input),
    ("machines.quarry_reach", |P| P.machines.quarry_reach),
    ("machines.quarry_input", |P| P.machines.quarry_input),
];

/// The switches a line's `priced` may name.
pub const SWITCHES: [(&str, fn(&Params) -> bool); 2] = [("machines.adopt_pumps", |P| P.machines.adopt_pumps), ("machines.adopt_wagonways", |P| P.machines.adopt_wagonways)];

impl Improvement {
    /// What it lifts sector `sec` by under these params, with machines of
    /// quality `q`; None where it does not reach the sector.
    pub fn lift_on(&self, sec: usize, P: &Params, q: f64) -> Option<f64> {
        let &(_, x) = self.lift.iter().find(|l| l.0 == sec)?;
        let x = x.of(P);
        Some(match self.rides {
            Rides::No => x,
            Rides::Q => x * q,
            Rides::QLessOne => x * (q - 1.0),
        })
    }

    /// Whether it is bought by the rule where it pays, under these params.
    pub fn priced(&self, P: &Params) -> bool {
        match self.priced {
            Priced::Always => true,
            Priced::Never => false,
            Priced::Switch(i) => (SWITCHES[i].1)(P),
        }
    }

    /// Whether it names sector `sec` among those it lifts, whatever its
    /// number: what gives it a column there.
    pub fn reaches(&self, sec: usize) -> bool {
        self.lift.iter().any(|l| l.0 == sec)
    }
}

/// A number as a line writes it: a number, or a setting's name.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(untagged)]
pub(crate) enum RawAmount {
    Is(f64),
    Setting(String),
}

/// `priced` as a line writes it: true or false, or a switch's name.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(untagged)]
pub(crate) enum RawPriced {
    Is(bool),
    Switch(String),
}

/// An improvement's line as the content writes it. The fields after `buys`
/// were added for the land's machines (step 4, stage 4) and each may be left
/// out: an improvement of the ground, bought where it pays, riding on no
/// quality.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub(crate) struct RawImprovement {
    name: String,
    known_by: String,
    #[serde(default)]
    lift: std::collections::BTreeMap<String, RawAmount>,
    #[serde(default)]
    buys: std::collections::BTreeMap<String, RawAmount>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    adds: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    rides: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    priced: Option<RawPriced>,
}

/// `[land_machines]` as the content writes it: the good the machines'
/// quality learns on, and the ladder of its ceiling (`ladder::RawRung`),
/// read only under `machines.rungs`.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub(crate) struct RawLandMachines {
    #[serde(default)]
    pub(crate) learns_on: String,
    #[serde(default)]
    pub(crate) rungs: Vec<crate::ladder::RawRung>,
}

/// The content's text, only its improvements' lines; every other table is
/// left to the content's own reader.
#[derive(Deserialize)]
struct ImprovementLines {
    #[serde(default)]
    improvement: Vec<RawImprovement>,
}

/// The improvements written in a content's text, resolved against `C`. A
/// line whose idea or good is not in `C` is refused.
pub fn improvements_from(C: &Content, text: &str) -> Result<Vec<Improvement>, String> {
    let lines: ImprovementLines = toml::from_str(text).map_err(|e| format!("content: improvements: {e}"))?;
    let mut out = Vec::new();
    for r in &lines.improvement {
        out.push(resolve(C, r)?.map_err(|e| format!("content: {e}"))?);
    }
    Ok(out)
}

/// The lines a content carries as written (`Content::improvement_lines`),
/// resolved against it (`content::content_from_raw`): a line whose idea or
/// one of whose goods the content does not have (yet: a later stage of the
/// tree brings them) is left out, as nitrogen and breeding were before the
/// tree's stage 6. A setting, a switch, a sector or a way of riding that is
/// not known is refused.
pub(crate) fn lines_of(C: &Content, raw: &[RawImprovement]) -> Result<Vec<Improvement>, String> {
    let mut out = Vec::new();
    for r in raw {
        if let Ok(line) = resolve(C, r)? {
            out.push(line);
        }
    }
    Ok(out)
}

/// A world may replace a complete line by name, or add one of its own.
/// Resolve against the world's finished tree: it may have brought the idea
/// or the good with it. An explicit line must not disappear as an inherited
/// one may when a world leaves out a good.
pub(crate) fn world_lines(C: &mut Content, lines: Vec<RawImprovement>) -> Result<(), String> {
    if lines.is_empty() {
        return Ok(());
    }
    let mut seen = std::collections::BTreeSet::new();
    for line in lines {
        let name = &line.name;
        if name.trim().is_empty() || !seen.insert(name.clone()) {
            return Err(format!("world: empty or repeated improvement name {name:?}"));
        }
        if line.lift.is_empty() {
            return Err(format!("world: improvement {name:?} has no sector in its lift"));
        }
        for (field, amounts) in [("lift", &line.lift), ("buys", &line.buys)] {
            for (key, x) in amounts {
                if matches!(x, RawAmount::Is(v) if !v.is_finite() || *v < 0.0) {
                    return Err(format!("world: improvement {name:?} needs a finite, non-negative amount for {field}.{key}"));
                }
            }
        }
        resolve(C, &line)?.map_err(|why| format!("world: {why}"))?;
        match C.improvement_lines.iter_mut().find(|r| r.name == *name) {
            Some(old) => *old = line,
            None => C.improvement_lines.push(line),
        }
    }
    C.improvements = lines_of(C, &C.improvement_lines)?;
    C.land_goods = machine_goods(&C.improvements);
    check_columns(C)
}

/// One line resolved: Err outside for what is refused in any content, Err
/// inside for an idea or a good this content does not have.
fn resolve(C: &Content, r: &RawImprovement) -> Result<Result<Improvement, String>, String> {
    let name = &r.name;
    let amount = |x: &RawAmount| -> Result<Amount, String> {
        match x {
            RawAmount::Is(v) => Ok(Amount::Is(*v)),
            RawAmount::Setting(s) => SETTINGS.iter().position(|(n, _)| n == s).map(Amount::Setting).ok_or_else(|| format!("content: the improvement {name:?} reads {s:?}, which is no setting a line may read")),
        }
    };
    let mut lift = Vec::new();
    for (sec, x) in &r.lift {
        let s = C.sector_name.iter().position(|n| n == sec).ok_or_else(|| format!("content: the improvement {name:?} lifts {sec:?}, which is no sector of the content"))?;
        lift.push((s, amount(x)?));
    }
    let rides = match r.rides.as_deref() {
        None => Rides::No,
        Some("q") => Rides::Q,
        Some("q - 1") => Rides::QLessOne,
        Some(o) => return Err(format!("content: the improvement {name:?} rides {o:?}; a line rides \"q\" or \"q - 1\"")),
    };
    let priced = match &r.priced {
        None | Some(RawPriced::Is(true)) => Priced::Always,
        Some(RawPriced::Is(false)) => Priced::Never,
        Some(RawPriced::Switch(s)) => Priced::Switch(SWITCHES.iter().position(|(n, _)| n == s).ok_or_else(|| format!("content: the improvement {name:?} is priced by {s:?}, which is no switch a line may name"))?),
    };
    let mut buys = Vec::new();
    for (good, x) in &r.buys {
        let x = amount(x)?;
        let Some(&g) = C.good_index.get(good) else {
            return Ok(Err(format!("the improvement {name:?} buys {good:?}, which is no good of the content")));
        };
        buys.push((g, x));
    }
    let Some(known_by) = C.tech_name.iter().position(|n| n == &r.known_by) else {
        return Ok(Err(format!("the improvement {name:?} is known by {:?}, which is no idea of the content", r.known_by)));
    };
    let kind = if name == "husbandry" {
        "husbandry"
    } else if r.adds {
        "machine"
    } else {
        "improvement"
    };
    Ok(Ok(Improvement { name: name.clone(), kind, known_by, lift, buys, adds: r.adds, rides, priced }))
}

/// The goods the land's machines buy (the lines that add), each once, in
/// the lines' order: machinery and rails in the game's content. They are
/// asked for in one line of the month's ledger, a column each, unit by unit
/// (`econ::month_ledger`); what an improvement of the ground buys of other
/// goods is asked for apart (`bought_more`).
pub(crate) fn machine_goods(lines: &[Improvement]) -> Vec<usize> {
    let mut out: Vec<usize> = Vec::new();
    for l in lines.iter().filter(|l| l.adds) {
        for &(g, _) in &l.buys {
            if !out.contains(&g) {
                out.push(g);
            }
        }
    }
    out
}

/// The column of sector `sec`'s machines standing that line `i` of the
/// content takes, if it reaches that sector: the lines take the columns in
/// their order in the content, a sector's first line the first.
pub fn improvement_column(C: &Content, sec: usize, i: usize) -> Option<usize> {
    if i >= C.improvements.len() || !C.improvements[i].reaches(sec) {
        return None;
    }
    Some((0..i).filter(|&j| C.improvements[j].reaches(sec)).count())
}

/// The column of sector `sec` that the line named `name` takes, if the
/// content has such a line and it reaches the sector (the facts read the
/// farm's nitrogen and breeding by it).
pub fn column_named(C: &Content, sec: usize, name: &str) -> Option<usize> {
    C.improvements.iter().position(|l| l.name == name).and_then(|i| improvement_column(C, sec, i))
}

/// The switches' refusals, as params are read (`Params::check`): husbandry is
/// bought by the machines' rule, and its line must carry a lift read from a
/// source; the land's rungs are the machines' ceiling, and the stand-in's
/// would hide them.
pub fn check(P: &Params) -> Result<(), String> {
    if P.machines.rungs {
        if !P.machines.enabled {
            return Err("machines.rungs does nothing while machines.enabled is off: the rungs are the ceiling of the land machines' quality, and with the machines off there is none".to_string());
        }
        if P.longrun.standin_growth {
            return Err("machines.rungs is refused while longrun.standin_growth is on: the stand-in lifts the land machines' ceiling to 64 and would hide the rungs".to_string());
        }
    }
    if !P.machines.husbandry_bought {
        return Ok(());
    }
    if !P.machines.enabled {
        return Err("machines.husbandry_bought does nothing while machines.enabled is off: husbandry is bought by the machines' rule, and the game does not run without its lift".to_string());
    }
    unlifted(&crate::content::default_content().improvements)
}

/// Refused while the content's husbandry has no lift on any sector: its
/// numbers are to be read from history first, never stood in for.
fn unlifted(lines: &[Improvement]) -> Result<(), String> {
    match lines.iter().find(|i| i.kind == "husbandry") {
        None => Err("machines.husbandry_bought: the content has no line for husbandry (an [[improvement]] named \"husbandry\")".to_string()),
        Some(i) if !i.lift.iter().any(|&(_, x)| match x { Amount::Is(v) => v > 0.0, Amount::Setting(_) => true }) => Err("machines.husbandry_bought: husbandry's line in the content has no lift read from a source yet (docs/designs/husbandry.md, \"What is still to read\")".to_string()),
        Some(_) => Ok(()),
    }
}

/// Husbandry's line for a run (`tree::files`): read only under
/// `husbandry_bought`, and refused as `check` refuses. Every other line of
/// the content is laid with it (`content::content_from_raw`), and a test may
/// put a line of its own in its place.
pub fn lay(P: &Params, C: &mut Content) -> Result<(), String> {
    if !P.machines.husbandry_bought {
        return Ok(());
    }
    if !P.machines.enabled {
        return check(P);
    }
    unlifted(&C.improvements)?;
    check_columns(C)
}

fn check_columns(C: &Content) -> Result<(), String> {
    for sec in 0..C.NS {
        for i in 0..C.improvements.len() {
            if improvement_column(C, sec, i).is_some_and(|c| c >= SLOTS) {
                return Err(format!("content: the improvement {:?} would be the sector {:?}'s use number {} of at most {SLOTS}", C.improvements[i].name, C.sector_name[sec], SLOTS + 1));
            }
        }
    }
    Ok(())
}

impl Use<'_> {
    /// Share of the sector that keeps the machine up.
    pub fn kept(&self) -> f64 {
        self.know * self.share
    }
}

/// The machines and improvements sector `sec` can use in `town`, from the
/// content's lines, and how far each is taken at these prices.
///
/// A machine's gain on a unit of output is the output's price times the share
/// of that output the machine is owed, `boost / (1 + all boosts)`; its cost is
/// the input for that unit. Farms and pits differ (the size of a field, the
/// depth of a seam), so they do not all cross from "does not pay" to "pays" at
/// once: the share that takes the machine rises from none where gain equals
/// cost to all where gain is `1 + adopt_span` times cost.
pub fn uses<'c>(st: &State, C: &'c Content, P: &Params, sec: usize, town: usize, price: &Mat) -> Vec<Use<'c>> {
    let M = &P.machines;
    let k = &st.know;
    let q = quality(st, C, P, town);
    let mut out: Vec<Use> = Vec::with_capacity(SLOTS);
    // each line on the sectors it reaches, in the content's order, which is
    // the order of the columns; husbandry's only under its switch
    for (i, line) in C.improvements.iter().enumerate() {
        if line.kind == "husbandry" && !M.husbandry_bought {
            continue;
        }
        let (Some(slot), Some(boost)) = (improvement_column(C, sec, i), line.lift_on(sec, P, q)) else { continue };
        let know = k[(town, line.known_by)];
        let (good, input) = line.buys.first().map_or((C.sector_good[sec], 0.0), |&(g, x)| (g, x.of(P)));
        if know > 0.05 && boost > 0.0 {
            out.push(Use { kind: &line.name, slot, good, boost, improves: !line.adds, input, know, gain: 0.0, cost: 0.0, share: 1.0, priced: line.priced(P), line: i });
        }
    }
    // a pit or farm with every machine it knows: what each one is owed of its
    // output; an improvement of the ground is owed what it multiplies
    let all = 1.0 + out.iter().filter(|u| !u.improves).map(|u| u.boost).sum::<f64>();
    let p_out = crate::econ::sector_revenue(C, sec, town, price);
    for u in out.iter_mut().filter(|u| u.priced) {
        u.gain = if u.improves { p_out * u.boost / (1.0 + u.boost) } else { p_out * u.boost / all };
        u.cost = C.improvements[u.line].buys.iter().map(|&(g, x)| x.of(P) * price[(town, g)]).sum();
        u.share = if u.cost > 0.0 { ((u.gain / u.cost - 1.0) / M.adopt_span.max(1e-9)).clamp(0.0, 1.0) } else { 1.0 };
    }
    out
}

/// What the land's sector `sec` in `town` buys of its machines' goods, a
/// unit of the whole sector's output: a column for each of
/// `Content::land_goods`, and their cost at these prices.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bill {
    pub units: Vec<f64>,
    pub cost: f64,
}

/// `econ::sector_tfp` with the machines switched on: `mult` is the sector's
/// multiplier before any machine (tools, husbandry).
///
/// A new town's district belonged to a market last month. Copy that
/// market's equipped shares before redrawing the boundaries and judging
/// the first land bids. A share describes the land served, so the former
/// market keeps the same share on the land remaining to it.
pub fn new_towns(st: &mut State, P: &Params, founded: &[usize]) {
    if !P.machines.enabled || !P.machines.donor_stock || st.machine_stock.rows == 0 {
        return;
    }
    let cols = st.machine_stock.cols;
    for &new in founded {
        let old = st.catch[st.town_node[new]];
        if old < 0 || old as usize == new {
            continue;
        }
        let start = old as usize * cols;
        st.machine_stock.data.copy_within(start..start + cols, new * cols);
    }
}

/// What the machines add comes from the machines standing (`State::machine_stock`);
/// what is bought comes from who keeps theirs up at these prices.
///
/// Returns what `sector_tfp` returns: the multiplier, and the bill (the
/// machines' goods per unit, and every good's cost per unit), each "per
/// unit" being a unit of the whole sector's output.
pub fn sector_tfp(st: &State, C: &Content, P: &Params, sec: usize, town: usize, price: &Mat, mult: f64) -> (f64, Bill) {
    let (m, bill, _) = sector_buys(st, C, P, sec, town, price, mult);
    (m, bill)
}

/// What the land's sector `sec` in `town` buys a unit of its output beside
/// its machines' goods (the chemicals of nitrogen and breeding), good by
/// good; empty where it buys nothing else (`econ::step_month` buys it with
/// the machines' goods).
pub fn bought_more(st: &State, C: &Content, P: &Params, sec: usize, town: usize, price: &Mat) -> Vec<(usize, f64)> {
    sector_buys(st, C, P, sec, town, price, 1.0).2
}

/// `sector_tfp`, with what is bought of goods other than the machines'.
fn sector_buys(st: &State, C: &Content, P: &Params, sec: usize, town: usize, price: &Mat, mult: f64) -> (f64, Bill, Vec<(usize, f64)>) {
    let us = uses(st, C, P, sec, town, price);
    let improved = us.iter().any(|u| u.improves);
    // the machines add to each other; an improvement of the ground multiplies
    // (`lift`, and `lift_all` with every one of them it knows)
    let (mut boost, mut lift, mut lift_all) = (0.0, 1.0, 1.0);
    for u in &us {
        // before the first month has been counted, and in a town not yet
        // founded (marked below zero): the machines they would keep
        let stock = if st.machine_stock.rows > 0 { st.machine_stock[(town, sec * SLOTS + u.slot)] } else { -1.0 };
        let standing = if stock >= 0.0 { stock } else { u.kept() };
        if u.improves {
            lift *= 1.0 + u.boost * standing;
            lift_all *= 1.0 + u.boost;
        } else {
            boost += u.boost * standing;
        }
    }
    // A farm that keeps its machines up buys for its own output, which is that
    // of a farm with every machine it knows (the `all` its gain was reckoned
    // on in `uses`), not that of the town's average farm (1 + boost): for each
    // unit the sector makes, a farm that buys makes `own`. That is also what
    // `end_month` does to the machines standing, counted in machines: if an
    // equipped farm's machines are `input * life_months` for each unit it
    // makes a month, then replacing what wears out and adding what is new
    // comes to `input` a unit for every farm that keeps them up, whether its
    // machines stand yet or not. A use the port charges in full is charged on
    // every unit, whatever the know-how.
    let mut own = (1.0 + us.iter().filter(|u| !u.improves).map(|u| u.boost).sum::<f64>()) / (1.0 + boost);
    if improved {
        own *= lift_all / lift;
    }
    let mut units = vec![0.0; C.land_goods.len()];
    let mut more: Vec<(usize, f64)> = Vec::new();
    for u in &us {
        // each use buys every good of its line
        for &(good, x) in &C.improvements[u.line].buys {
            let input = x.of(P);
            let asked = if u.priced { input * u.kept() * own } else { input };
            match C.land_goods.iter().position(|&g| g == good) {
                Some(c) => units[c] += asked,
                None => match more.iter_mut().find(|m| m.0 == good) {
                    Some(m) => m.1 += asked,
                    None => more.push((good, asked)),
                },
            }
        }
    }
    let mut cost = 0.0;
    for (c, &g) in C.land_goods.iter().enumerate() {
        cost += units[c] * price[(town, g)];
    }
    for &(g, x) in &more {
        cost += x * price[(town, g)];
    }
    let m = mult * (1.0 + boost);
    (if improved { m * lift } else { m }, Bill { units, cost }, more)
}

/// What a land sector buys and how much it is lifted with the machines
/// switched off (`econ::sector_tfp`'s path for the port's rules, which only
/// the port's rules and tests reach): the content's machines (the lines that
/// add) at the quality of 1750, each bought the port's way by every farm or
/// pit where it is known, whatever it costs, and lifting by its boost times
/// the know and the share of its goods the market filled; no improvement of
/// the ground. Returns the multiplier over `mult` and the bill.
pub fn port_tfp(st: &State, C: &Content, P: &Params, sec: usize, town: usize, price: &Mat, fill: &Mat, mult: f64) -> (f64, Bill) {
    let k = &st.know;
    let mut lift = 1.0;
    let mut units = vec![0.0; C.land_goods.len()];
    for line in C.improvements.iter().filter(|l| l.adds) {
        let Some(boost) = line.lift_on(sec, P, 1.0) else { continue };
        let know = k[(town, line.known_by)];
        if know <= 0.05 || boost <= 0.0 {
            continue;
        }
        let filled = line.buys.iter().map(|&(g, _)| fill[(town, g)]).reduce(f64::min).unwrap_or(1.0);
        lift += boost * know * filled;
        for &(g, x) in &line.buys {
            if let Some(c) = C.land_goods.iter().position(|&h| h == g) {
                units[c] += x.of(P);
            }
        }
    }
    let mut cost = 0.0;
    for (c, &g) in C.land_goods.iter().enumerate() {
        cost += units[c] * price[(town, g)];
    }
    (mult * lift, Bill { units, cost })
}

/// The machines standing, moved a month on: in every town and land sector the
/// share worked by machine goes one part in `life_months` of the way to the
/// share that keeps its machines up at the prices now expected and was
/// supplied this month (`st.fill`). A month the engine works cannot deliver does not flood the pits;
/// years of it do. A town not yet founded has none and is marked -1, so that
/// its first month starts from what its settlers keep up: they bring their
/// engines with them. With `donor_stock` the district starts from its
/// previous market's share instead where there was one. Called at the
/// end of `econ::step_month`.
pub fn end_month(st: &mut State, C: &Content, P: &Params) {
    let M = &P.machines;
    if !M.enabled {
        return;
    }
    let (T, NS) = (st.T_max, C.NS);
    let first = st.machine_stock.rows != T || st.machine_stock.cols != NS * SLOTS;
    if first {
        st.machine_stock = Mat::zeros(T, NS * SLOTS);
    }
    let step = 1.0 / M.life_months.max(1.0);
    for town in 0..T {
        for sec in 0..NS {
            if !st.town_active[town] {
                for slot in 0..SLOTS {
                    st.machine_stock[(town, sec * SLOTS + slot)] = -1.0;
                }
                continue;
            }
            let now = uses(st, C, P, sec, town, &st.pexp);
            for slot in 0..SLOTS {
                // a line that buys several goods stands as far as the least
                // supplied of them allows
                let fill = |u: &Use| C.improvements[u.line].buys.iter().map(|&(g, _)| st.fill[(town, g)]).reduce(f64::min).unwrap_or(1.0);
                let target = now.iter().find(|u| u.slot == slot).map_or(0.0, |u| u.kept() * fill(u));
                let s = &mut st.machine_stock[(town, sec * SLOTS + slot)];
                *s = if first || *s < 0.0 { target } else { *s + step * (target - *s) };
            }
        }
    }
}

/// A learned method starts from part of the skill of the learned methods of the
/// same good that were found before it: the first converters are run by people
/// who have poured crucible steel for two generations. `A` is each method's own
/// learning, as `firms::learning` gives it, and is raised in place.
pub fn inherit_skill(st: &State, C: &Content, P: &Params, A: &mut [f64]) {
    // at most all of it: the heir never starts above the method it learned from
    let share = P.machines.inherit.min(1.0);
    if !P.machines.enabled || share <= 0.0 {
        return;
    }
    let own = A.to_vec();
    for m in 0..C.M {
        for m2 in predecessors(st, C, m) {
            A[m] = A[m].max(share * own[m2]);
        }
    }
}
