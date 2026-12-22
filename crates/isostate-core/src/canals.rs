//! Canals: a canal age before the railways
//! (`docs/rules/canals.md`).
//!
//! A canal is dug where the carting it would save pays for it: from a coalfield
//! or a quarry district to its town or to a navigable river, or between two
//! towns the sea does not join. Nothing says when. The promoters are those of
//! `ways.rs`, who price a canal over the whole map as they price a railway, and
//! the canal differs from the railway only in what this file tells them:
//!
//! - **It floats.** A canal is a layer of its own over the cells
//!   (`transport::Graph::boat`). A load is on the road or on the water and pays
//!   a wharf's charge to change, so a canal carries what goes far and a cart
//!   that crosses one pays nothing. A cell of water costs `cost` to pass: less
//!   than half a turnpike or a navigable river, nearly twice a railway.
//! - **It is joined link by link.** Two canals in neighbouring cells are not one
//!   canal. The links are kept (`CanalState::links`) and given to the viewer.
//! - **It keeps to low ground.** The route is cheap along rivers and lowland,
//!   every unit of height is locks (which take stone, bricks and timber of their
//!   own), and nothing is dug over mountains.
//! - **It is mostly labour.** Stone, bricks, timber and clay, and twice their
//!   price again in wages; the navvies are hands taken from the town that
//!   supplies the works for as long as it is dug.
//! - **It may start anywhere there is water or a market**: at a town, on a
//!   navigable river, or on a canal already there.
//! - **It has to be found out, and then seen working.** Nobody on the island
//!   has cut a canal in 1750. Somebody surveys one once enough coal and stone
//!   have been dug, by the rule every invention is found by. The know-how then
//!   spreads from town to town along the trade routes as every invention does,
//!   but mostly from towns that have a canal working: a town that has only
//!   heard of one passes it on at a fifth of the rate (`hearsay`). So the canal
//!   age moves across the island at the pace canals are dug. The know-how is
//!   kept here and not in the content's list of inventions, so that the canals
//!   are the same canals at every stage of the content, and so that
//!   switching them on or off leaves the dates of every other invention where
//!   they were.
//!
//! Railways supersede canals through the same cost graph: a cell of track costs
//! half a cell of water to pass and has no wharf. Nothing closes a canal.

use isostate_globe::m;
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::content::Content;
use crate::mat::Mat;
use crate::params::Params;
use crate::rng::{Rng, choice_index, choice_p, random};
use crate::state::{Event, Project, State};
use crate::transport as tr;
use crate::ways::{self, BuildCost, Way, WayBook, Words};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct CanalParams {
    /// Promoters may dig canals.
    pub enabled: bool,
    /// Path cost of a cell of canal (a railway is 0.07, a navigable river or a
    /// turnpike on lowland 0.3, a made road 0.45). The carting takes history's
    /// (docs/rules/modes.md); this is read only for a journey's time on the water.
    pub cost: f64,
    /// The charge for getting a load on to a boat, and again for getting it
    /// off, in the same units (a quay on the sea is 0.6). Read as `cost` is.
    pub wharf: f64,
    /// Stone, bricks, timber and clay for a cell of canal (2 km).
    pub stone: f64,
    pub bricks: f64,
    pub timber: f64,
    pub clay: f64,
    /// Locks: for every unit of height climbed (the map's heights run from 0 to
    /// 1, the lowland ends at 0.24), this many cells' worth of stone, bricks
    /// and timber. The route search charges the same.
    pub lock_cells: f64,
    /// Wages paid on every shilling of materials: a canal is mostly digging.
    pub wages: f64,
    /// Months a canal takes if the market fills every order.
    pub build_months: f64,
    /// The yearly return on cost a canal must promise, on the carting it saves
    /// at today's traffic. (It had a second dial, `induced`, a multiple of the
    /// saving for the traffic a canal would draw, at 1; stage 5 of the pass
    /// over the rules folded it in here, docs/rules/canals.md.)
    pub hurdle: f64,
    /// The first canal can be thought of once this much coal and this much
    /// stone have been dug since the run began (as the content's `discover`
    /// for a method: the chance in a year is `discovery_rate * p^4 / (1 + p^4)`,
    /// p the lesser of the two against its threshold).
    pub discover_coal: f64,
    pub discover_stone: f64,
    /// How well a town must know canals before its promoters dig one (the
    /// town of the first canal starts at 0.25, as with any invention).
    pub know: f64,
    /// What a town with no canal working counts for when the know-how
    /// spreads, against a town that has one (1 would be the content's rule
    /// for every other invention).
    pub hearsay: f64,
}

impl crate::params::Rule for CanalParams {
    const SWITCH: Option<&'static str> = Some("enabled");
}

impl Default for CanalParams {
    /// Off: the game without this rule. The other numbers are the game's, so that
    /// `--set canals.enabled=true` measures the mechanism as it is played.
    fn default() -> CanalParams {
        CanalParams {
            enabled: false,
            cost: 0.13,
            wharf: 0.4,
            stone: 150.0,
            bricks: 80.0,
            timber: 60.0,
            clay: 200.0,
            lock_cells: 218.0,
            wages: 2.0,
            build_months: 36.0,
            hurdle: 0.1,
            discover_coal: 3.0e6,
            discover_stone: 3.0e6,
            know: 0.25,
            hearsay: 0.2,
        }
    }
}

impl CanalParams {
    /// The game's canals.
    pub fn game() -> CanalParams {
        CanalParams { enabled: true, ..CanalParams::default() }
    }
}

// Numbers that were settings until stage 5 of the pass over the rules
// (docs/designs/rules-pass.md at v0.6.0, section 4.5): the sweeps of
// docs/probes/sens-ways.md at v0.6.0 found that none of them moved anything across the
// range they tried, so each is a constant with the value it had.

/// At most this share of a town's hands can be digging (the navvies are at
/// most some 1,300 people on an island of 200,000).
pub const NAVVY_MAX_SHARE: f64 = 0.2;
/// Each month a town's navvies move this much of the way to the number last
/// month's wage bill pays for (1 would be all at once; the carters' `adjust`
/// is a quarter too, and farms and works take on hands at 0.15 and 0.35 of
/// the way a month).
pub const NAVVY_ADJUST: f64 = 0.25;
/// Canals that may be digging at once: a backstop, which binds for a year on
/// a few islands.
pub const MAX_PROJECTS: usize = 12;
/// Districts looked at each year: those with the largest carting bill.
pub const DISTRICTS: usize = 6;
/// A district is looked at only this many cells or more from a canal, a town
/// or a navigable river...
pub const BRANCH_GAP: f64 = 3.0;
/// ...and this far from the other districts looked at that year.
pub const DISTRICT_SPACING: f64 = 6.0;
/// Years a refused branch is left alone.
pub const COOL_YEARS: i64 = 5;

/// One link of canal between two neighbouring cells.
#[derive(Clone, Debug, PartialEq)]
pub struct Link {
    pub a: usize,
    pub b: usize,
    /// The year the canal it belongs to was promoted, and the moment it opened.
    pub begun: i64,
    pub opened: f64,
}

/// A link as the record and the live view give it: `opened` is absent while the
/// canal is still being dug.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct LinkOut {
    pub a: usize,
    pub b: usize,
    pub begun: i64,
    pub opened: Option<f64>,
    /// Its course from `a`'s point to `b`'s, in `courses::UNIT`s, and the
    /// water's level at each point of `courses::spaced` of it, decimetres:
    /// a lock wherever it steps. Empty where the run digs no courses.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub pts: Vec<[u16; 2]>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub levels: Vec<i16>,
}

/// What the canals carried in one year.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CanalYear {
    pub year: i64,
    /// Weight put on a boat, and weight times cells of canal passed.
    pub boarded: f64,
    pub ton_cells: f64,
    /// Of `ton_cells`: the towns' trade with each other, by good (length G)...
    pub trade: Vec<f64>,
    /// ...the land's produce on its way to market, by land sector (length NS)...
    pub land: Vec<f64>,
    /// ...and what the works move beyond that, inputs and output.
    pub works: f64,
    /// Cells of canal that carried anything, and cells open.
    pub busy_cells: usize,
    pub cells: usize,
    /// Navvies at work, the mean of the year's months.
    pub navvies: f64,
}

/// What the canals keep between years. Empty while the mechanism is off.
#[derive(Clone, Debug, Default)]
pub struct CanalState {
    /// What the promoters remember.
    pub book: WayBook,
    /// Every link opened, in the order dug.
    pub links: Vec<Link>,
    /// The weight that passed each cell by boat last year.
    pub traffic: Vec<f64>,
    /// (T, T): cells of canal on the cheapest path from one town to another,
    /// on this year's paths.
    pub pair_cells: Mat,
    /// The year's trade on the water so far, by good: weight times cells.
    pub trade_acc: Vec<f64>,
    pub years: Vec<CanalYear>,
    /// Navvies at work this month, by town, and the sum over the year's months so far.
    pub navvies: Vec<f64>,
    pub navvy_acc: f64,
    /// How well each town knows how to cut a canal, 0 to 1.
    pub know: Vec<f64>,
    /// The year the first canal was thought of and the town it was, once it is.
    pub found: Option<(i64, usize)>,
    /// Stream 9: when and where that is, and who does it.
    pub rng: Option<Rng>,
    /// By cell (on the new land): the canal's point there, where its links
    /// meet, in `courses::UNIT`s, chosen the year the first canal reaches it.
    pub points: BTreeMap<u32, [u16; 2]>,
    /// By link (`c * 4 + slot`, as the roads' courses): its course, taut, and
    /// its water's level in decimetres at each point of `courses::spaced` of it
    /// (`promoted`). `kind` is 0.
    pub courses: BTreeMap<u32, crate::courses::Course>,
}

fn canal_layer(st: &State) -> &[u8] {
    &st.canal
}

fn canal_layer_mut(st: &mut State) -> &mut Vec<u8> {
    &mut st.canal
}

fn canal_book_mut(st: &mut State) -> &mut WayBook {
    &mut st.cn.book
}

fn canal_knows(st: &State, t: usize) -> f64 {
    st.cn.know.get(t).copied().unwrap_or(0.0)
}

/// The name of the canal's idea in the content under step 4's first stage
/// (`tree.causes`, docs/rules/tree.md), where the canal is found as every
/// idea is and not by a survey of its own.
pub const IDEA: &str = "canal";

/// Whether idea `t` of the content is the canal's.
pub fn is_idea(C: &Content, t: usize) -> bool {
    C.tech_name.get(t).is_some_and(|n| n == IDEA)
}

/// Whether the canal's idea is sought: while canals may be dug.
pub fn sought(P: &Params) -> bool {
    P.canals.enabled
}

/// The know-how: found once, where most coal and stone are dug, and spread
/// between towns afterwards. Both rules are `tech.rs`'s, for one invention that
/// is not in the content: the chance of the discovery from the goods handled so
/// far, the town by what it digs of them, the spread by `tech::diffusion`'s sum.
/// One thing is the canal's own: a town teaches by its canal. What a town knows
/// counts in full, for itself and for its neighbours, once a canal it subscribed
/// to is open, and for `hearsay` of that until then.
fn knowledge(st: &mut State, C: &Content, P: &Params, year: i64, events: &mut Vec<Event>) {
    let T = st.T_max;
    if st.cn.know.len() != T {
        st.cn.know = vec![0.0; T];
    }
    let act: Vec<usize> = (0..T).filter(|&t| st.town_active[t]).collect();
    // step 4's first stage (docs/rules/tree.md): the canal is an idea of the
    // content, found by the one chance on its thresholds
    // (`tech::discovery`), and its year and town are read
    // here; the survey below is not made, and its numbers are not read. What
    // a town knows of it still spreads by the canal's own rule, below.
    if st.cn.found.is_none() && C.causes {
        if let Some(t) = (0..C.NT).find(|&t| is_idea(C, t)) {
            let (y, i) = (st.tech_year[t], st.tech_town[t]);
            if y >= 0 && y <= year && i >= 0 && (i as usize) < T {
                let i = i as usize;
                st.cn.know[i] = st.cn.know[i].max(0.25);
                st.cn.found = Some((y, i));
            }
        }
    } else if st.cn.found.is_none() {
        let req: Vec<(usize, f64)> = [("coal", P.canals.discover_coal), ("stone", P.canals.discover_stone)]
            .into_iter()
            // tree (docs/rules/tree.md): with builders
            // the island digs a third of the stone, and the stone asked for is cut to match
            .filter_map(|(name, x)| C.good_index.get(name).map(|&g| (g, (x * crate::tree::canal_clock(C, P, name)).max(1e-9))))
            .collect();
        let progress = req.iter().map(|&(g, x)| st.cumprod[g] / x).fold(f64::INFINITY, f64::min).max(0.0);
        let hz = crate::tech::chance(P, progress);
        let rng = st.cn.rng.get_or_insert_with(|| crate::rng::canal_stream(P.seed));
        if !act.is_empty() && random(rng) < hz {
            let w: Vec<f64> = act
                .iter()
                .map(|&i| {
                    let score: f64 = req.iter().map(|&(g, x)| st.town_prod_year[(i, g)] / x).sum();
                    let v = score + 1e-9 * st.pop[i];
                    v * v
                })
                .collect();
            let total: f64 = w.iter().sum();
            let p: Vec<f64> = w.iter().map(|&x| x / total).collect();
            let i = act[choice_p(rng, &p)];
            let who = format!("{} {}", crate::tech::FIRST_NAMES[choice_index(rng, crate::tech::FIRST_NAMES.len())], crate::names::surname(rng));
            st.cn.know[i] = st.cn.know[i].max(0.25);
            st.cn.found = Some((year, i));
            let town = st.town_name[i].clone();
            let mut ev = Event::new(
                year as f64 + 0.5,
                "discovery",
                0.9,
                format!("A canal is surveyed at {town}"),
                format!(
                    "{who} levels a line across the fields at {town} and shows that a cut lined with puddled clay will hold its water. One horse on a towpath draws what sixty draw on the road. Coal owners begin to count what their carting costs them."
                ),
            );
            ev.town = Some(i);
            ev.cell = Some(st.town_node[i]);
            events.push(ev);
        }
    }
    if st.cn.found.is_none() {
        return;
    }
    // tech::diffusion, for this one invention, each town counted by whether it has a canal
    let shown: Vec<f64> = (0..T).map(|t| if st.cn.book.lines.iter().any(|l| l.a == t || l.b == t) { 1.0 } else { P.canals.hearsay }).collect();
    let k = st.cn.know.clone();
    for &i in &act {
        let row: Vec<f64> = (0..T).map(|j| if i != j && st.town_active[j] && st.town_cost[(i, j)].is_finite() { m::exp(-st.town_cost[(i, j)] / P.diffusion_dist) } else { 0.0 }).collect();
        let rs: f64 = row.iter().sum();
        let contact: f64 = if rs > 0.0 { (0..T).map(|j| row[j] / rs * rs.min(1.0) * shown[j] * k[j]).sum() } else { 0.0 };
        let dk = P.diffusion_rate * (1.0 - k[i]) * (shown[i] * k[i] + 0.7 * contact);
        st.cn.know[i] = (k[i] + dk).clamp(0.0, 1.0);
    }
}

/// Where a canal may start besides a canal: the towns and the navigable rivers.
fn canal_heads(st: &State) -> Vec<usize> {
    let mut heads: Vec<usize> = (0..st.N).filter(|&c| st.world.navigable[c]).collect();
    for t in 0..st.T_max {
        if st.town_active[t] && !heads.contains(&st.town_node[t]) {
            heads.push(st.town_node[t]);
        }
    }
    heads
}

fn has_link(links: &[Link], a: usize, b: usize) -> bool {
    links.iter().any(|l| (l.a == a && l.b == b) || (l.a == b && l.b == a))
}

/// A canal opens: its links are kept. Only its own: where its route runs along
/// a canal already open, those links are there.
fn canal_opened(st: &mut State, pr: &Project, when: f64) {
    for p in pr.cells.windows(2) {
        if !has_link(&st.cn.links, p[0], p[1]) {
            st.cn.links.push(Link { a: p[0], b: p[1], begun: pr.start, opened: when });
        }
    }
}

/// The railways being laid, put on the canal promoters' copy of the cost graph:
/// a canal is not dug for carting that a line already building will take.
fn railways_building(st: &State, _P: &Params, g: &mut tr::Graph) {
    // (a road works, a bridge's or the state's, is not a line being laid)
    let new: Vec<usize> = st.projects.iter().filter(|pr| pr.way != ways::CANAL && pr.way != ways::ROAD).flat_map(|pr| pr.new.iter().copied()).collect();
    if new.is_empty() {
        return;
    }
    let mut laid: Vec<bool> = st.rail.iter().map(|&r| r > 0).collect();
    for &c in &new {
        laid[c] = true;
    }
    ways::lay(g, &st.world, &laid, &new, tr::RAIL_COST);
}

/// And the other way about (`railways::way` hands this to its promoters): the
/// canals being dug, put on the railway promoters' copy of the cost graph, so
/// that no line is promoted on carting a canal will have taken by the time it
/// opens. With no canal digging the graph is not touched.
pub fn digging(st: &State, P: &Params, g: &mut tr::Graph) {
    if !P.canals.enabled {
        return;
    }
    let W = st.world.W;
    for pr in st.projects.iter().filter(|pr| pr.way == ways::CANAL) {
        g.wharf = crate::carting::carry(P).wharf;
        for p in pr.cells.windows(2) {
            let step = m::hypot((p[0] / W) as f64 - (p[1] / W) as f64, (p[0] % W) as f64 - (p[1] % W) as f64);
            g.link_boats(p[0], p[1], crate::carting::carry(P).canal * step);
        }
    }
}

/// The canal as the promoters of `ways.rs` see it.
pub fn way(_st: &State, C: &Content, P: &Params) -> Way {
    let K = &P.canals;
    let build = build_cost(K);
    let mut materials = vec![0.0; C.G];
    let mut rise = vec![0.0; C.G];
    for (name, per_cell, lock) in [("stone", K.stone, true), ("bricks", K.bricks, true), ("timber", K.timber, true), ("clay", K.clay, false)] {
        if let Some(&g) = C.good_index.get(name) {
            materials[g] = per_cell;
            if lock {
                // (the locks cost what the route search charges for them)
                rise[g] = build.slope * per_cell;
            }
        }
    }
    Way {
        id: ways::CANAL,
        // the first canal is news of the first weight; the rest are told modestly
        words: Words { kind: "canal", plan_kind: "canal_plan", noun: "canal", Noun: "Canal", track: "canal", branch: "branch canal", line: "canal", weight: 0.3, branches_weight: 0.25 },
        run_cost: crate::carting::carry(P).canal,
        materials,
        rise,
        wages: K.wages.max(1e-9),
        wharf: Some(crate::carting::carry(P).wharf),
        // a month at the least: `Project::months` of 0 marks a project of no way's
        build_months: K.build_months.max(1.0),
        build,
        knows: canal_knows,
        know: K.know,
        hurdle: K.hurdle,
        // on today's traffic and no more: the canals' own `induced` was 1, and
        // is folded into the hurdle (1 times the saving is the saving, to the bit)
        induced: 1.0,
        order_book: None,
        max_projects: MAX_PROJECTS,
        districts: DISTRICTS,
        branch_gap: BRANCH_GAP,
        district_spacing: DISTRICT_SPACING,
        cool_years: COOL_YEARS,
        layer: canal_layer,
        layer_mut: canal_layer_mut,
        book_mut: canal_book_mut,
        heads: Some(canal_heads),
        opened: Some(canal_opened),
        first_any: true,
        local: true,
        rivals: Some(railways_building),
    }
}

/// What the ground charges a canal: a river's valley is where a canal
/// wants to be (a river's cell 0.3 cheaper), height is locks (`lock_cells`
/// cells of cut for each unit of height, 1,500 m), and mountains are priced
/// like the sea: no canal crosses them.
pub fn build_cost(K: &CanalParams) -> BuildCost {
    BuildCost { lowland: 1.0, hills: 2.0, mountains: 1e6, other: 50.0, river: -0.3, slope: K.lock_cells, laid: 0.15 }
}

/// The canals open so far, put on a cost graph that `transport::build_graph`
/// has just made (called from `land::update_transport`).
pub fn float(st: &State, P: &Params, g: &mut tr::Graph) {
    if !P.canals.enabled || st.cn.links.is_empty() {
        return;
    }
    g.wharf = crate::carting::carry(P).wharf;
    let W = st.world.W;
    for l in &st.cn.links {
        let step = m::hypot((l.a / W) as f64 - (l.b / W) as f64, (l.a % W) as f64 - (l.b % W) as f64);
        g.link_boats(l.a, l.b, crate::carting::carry(P).canal * step);
    }
}

/// The yearly step (called from `sim::yearly`): the promoters look round, and
/// the coming year's paths are read for what the towns' trade will put on the water.
pub fn plan(st: &mut State, C: &Content, P: &Params, year: i64, pbar: &Mat, events: &mut Vec<Event>) {
    if !P.canals.enabled {
        return;
    }
    if st.canal.len() != st.N {
        st.canal = vec![0; st.N];
    }
    knowledge(st, C, P, year, events);
    let way = way(st, C, P);
    ways::plan(st, C, P, &way, year, pbar, events);
    // the book's fares are reckoned for a way on the ground; a canal's are what
    // its boats carried, and the wharves
    let freight = crate::longrun::freight(st, P);
    if let (Some(note), Some(y)) = (st.cn.book.years.last_mut(), st.cn.years.last()) {
        note.fares = if y.year == year { freight * (crate::carting::carry(P).canal * y.ton_cells + 2.0 * crate::carting::carry(P).wharf * y.boarded) } else { 0.0 };
    }
    st.cn.pair_cells = pair_cells(st);
}

/// The monthly step (called from `sim::run_month`): finished canals open.
pub fn progress(st: &mut State, C: &Content, P: &Params, year_float: f64, events: &mut Vec<Event>) {
    if !P.canals.enabled || !st.projects.iter().any(|pr| pr.way == ways::CANAL) {
        return;
    }
    let way = way(st, C, P);
    ways::progress(st, C, &way, year_float, events);
}

/// The start of a month's labour market: the navvies who dug last month, at last
/// month's wage, are not for hire (as `carting::take_carters`). They are counted
/// in the town whose market supplies the works, which is where they are paid.
///
/// They are taken on and let go by degrees, as the carters are
/// (`carting.adjust`): a canal's orders are filled in lumps, so its wage bill
/// is large one month and small the next, and a town that lost a sixth of its
/// hands in a month and had them back the month after saw its wage rise and
/// fall by half. The navvies move `NAVVY_ADJUST` of the way to what the bill
/// pays for; over the life of a canal that comes to the same hands.
pub fn take_navvies(st: &mut State, P: &Params, supply: &mut [f64]) {
    if !P.canals.enabled {
        return;
    }
    if !st.projects.iter().any(|pr| pr.way == ways::CANAL) && st.cn.navvies.iter().all(|&n| n <= 0.0) {
        st.cn.navvies.clear();
        return;
    }
    let T = supply.len();
    let mut want = vec![0.0; T];
    for pr in st.projects.iter().filter(|pr| pr.way == ways::CANAL) {
        if st.wage[pr.town] > 0.0 {
            want[pr.town] += pr.navvy_pay / st.wage[pr.town];
        }
    }
    let k = NAVVY_ADJUST;
    let was = if st.cn.navvies.len() == T { std::mem::take(&mut st.cn.navvies) } else { vec![0.0; T] };
    let mut hands = vec![0.0; T];
    for t in 0..T {
        let most = (NAVVY_MAX_SHARE * supply[t]).max(0.0);
        hands[t] = (was[t] + k * (want[t].min(most) - was[t])).clamp(0.0, most);
        #[cfg(feature = "caps-count")]
        if want[t] > 0.0 {
            crate::caps!(NavvyCap, t, supply[t], want[t], want[t].min(most));
            crate::caps!(NavvyPace, t, hands[t], want[t].min(most), hands[t]);
        }
        // (the last hundredth of a man goes at once, so that a town's gang ends)
        if hands[t] < 0.01 {
            hands[t] = 0.0;
        }
        supply[t] -= hands[t];
    }
    st.cn.navvy_acc += hands.iter().sum::<f64>();
    st.cn.navvies = hands;
}

/// Navvies are at work: count them in each town's employment.
pub fn count_navvies(st: &State, P: &Params, employment: &mut [f64]) {
    if !P.canals.enabled {
        return;
    }
    for (e, n) in employment.iter_mut().zip(&st.cn.navvies) {
        *e += n;
    }
}

/// What the month's trade between towns put on the water, good by good (called
/// from `econ::step_month` with its `qt`, the quantity of each good sent from
/// each active town to each other).
pub fn note_trade(st: &mut State, C: &Content, P: &Params, A_idx: &[usize], qt: &[f64]) {
    if !P.canals.enabled || st.cn.pair_cells.rows == 0 {
        return;
    }
    let (na, G) = (A_idx.len(), C.G);
    if st.cn.trade_acc.len() != G {
        st.cn.trade_acc = vec![0.0; G];
    }
    for (i, &ti) in A_idx.iter().enumerate() {
        for (j, &tj) in A_idx.iter().enumerate() {
            let cells = st.cn.pair_cells[(ti, tj)];
            if cells > 0.0 {
                for g in 0..G {
                    st.cn.trade_acc[g] += qt[(i * na + j) * G + g] * C.weight[g] * cells;
                }
            }
        }
    }
}

/// The cheapest way by boat from one cell to every cell its canal reaches:
/// (cells of canal passed, the cell before on the way).
type BoatTree = BTreeMap<usize, (f64, usize)>;

fn boat_tree(g: &tr::Graph, from: usize) -> BoatTree {
    use std::cmp::Reverse;
    use std::collections::BinaryHeap;
    let mut cost: BTreeMap<usize, f64> = BTreeMap::new();
    let mut tree: BoatTree = BTreeMap::new();
    let mut heap: BinaryHeap<(Reverse<u64>, usize)> = BinaryHeap::new();
    cost.insert(from, 0.0);
    tree.insert(from, (0.0, from));
    heap.push((Reverse(0f64.to_bits()), from));
    while let Some((Reverse(bits), u)) = heap.pop() {
        let d = f64::from_bits(bits);
        if d > cost[&u] {
            continue;
        }
        let len = tree[&u].0;
        for &(v, w) in &g.boat[u] {
            let v = v as usize;
            if cost.get(&v).is_none_or(|&old| d + w < old) {
                cost.insert(v, d + w);
                let step = m::hypot((u / g.W) as f64 - (v / g.W) as f64, (u % g.W) as f64 - (v % g.W) as f64);
                tree.insert(v, (len + step, u));
                heap.push((Reverse((d + w).to_bits()), v));
            }
        }
    }
    tree
}

/// Reads the trees of `land::update_transport` for the stretches that go by
/// water. In a town's tree a cell's predecessor is the next cell toward the
/// town, except where the load takes a boat: then it is the cell where the boat
/// is left, which may be far off (`transport::dijkstra_boats`).
pub(crate) struct Water<'a> {
    st: &'a State,
    trees: BTreeMap<usize, BoatTree>,
}

impl<'a> Water<'a> {
    pub(crate) fn new(st: &'a State) -> Water<'a> {
        Water { st, trees: BTreeMap::new() }
    }

    /// Whether the step from `n` to its predecessor `p` in town `i`'s tree is
    /// by boat: the two are not neighbours, or the step does not cost what the
    /// ground between them costs.
    pub(crate) fn afloat(&self, i: usize, p: usize, n: usize) -> bool {
        // haulage (docs/rules/haulage.md): with the railway a layer of its own
        // the search says how it reached each cell, and a train is not a boat
        if let Some(by) = self.st.hl.by.get(i).filter(|b| b.len() == self.st.N) {
            return by[n] == tr::BY_BOAT;
        }
        let g = &self.st.graph;
        // a boat is boarded and left only where there is a canal
        if g.boat[p].is_empty() || g.boat[n].is_empty() {
            return false;
        }
        for k in 0..8 {
            if tr::neighbour(g.H, g.W, p, k) == Some(n) {
                return self.st.dist[(i, n)] != self.st.dist[(i, p)] + g.w[p * 8 + k];
            }
        }
        true
    }

    /// Cells of canal between `p` and `n`, a stretch by boat.
    pub(crate) fn length(&mut self, p: usize, n: usize) -> f64 {
        let g = &self.st.graph;
        self.trees.entry(p).or_insert_with(|| boat_tree(g, p)).get(&n).map_or(0.0, |x| x.0)
    }

    /// traffic (docs/rules/traffic.md): the cells of canal from `n` to `p`,
    /// both ends in, in the order a boat passes them going from `n` to `p`.
    pub(crate) fn route(&mut self, p: usize, n: usize) -> Vec<usize> {
        let g = &self.st.graph;
        let tree = self.trees.entry(p).or_insert_with(|| boat_tree(g, p));
        let mut out = Vec::new();
        let mut c = n;
        while let Some(&(_, before)) = tree.get(&c) {
            out.push(c);
            if c == p || out.len() > 100_000 {
                break;
            }
            c = before;
        }
        out
    }

    /// Add `weight` to every cell of canal between `p` and `n`.
    fn carry(&mut self, p: usize, n: usize, weight: f64, on: &mut [f64]) {
        let g = &self.st.graph;
        let tree = self.trees.entry(p).or_insert_with(|| boat_tree(g, p));
        let mut c = n;
        let mut steps = 0;
        while let Some(&(_, before)) = tree.get(&c) {
            on[c] += weight;
            if c == p || steps > 100_000 {
                break;
            }
            c = before;
            steps += 1;
        }
    }
}

/// (T, T): cells of canal on the cheapest path from each town to each other,
/// on the paths as they stand.
fn pair_cells(st: &State) -> Mat {
    let T = st.T_max;
    let mut out = Mat::zeros(T, T);
    if !st.graph.has_boats() {
        return out;
    }
    let mut water = Water::new(st);
    for i in (0..T).filter(|&i| st.town_active[i] && !st.pred[i].is_empty()) {
        let root = st.town_node[i] as i64;
        for j in (0..T).filter(|&j| j != i && st.town_active[j]) {
            let mut n = st.town_node[j] as i64;
            let mut steps = 0;
            let mut cells = 0.0;
            while n != root && n >= 0 && steps < 100_000 {
                let p = st.pred[i][n as usize];
                if p >= 0 && water.afloat(i, p as usize, n as usize) {
                    cells += water.length(p as usize, n as usize);
                }
                n = p;
                steps += 1;
            }
            if n == root {
                out[(i, j)] = cells;
            }
        }
    }
    out
}

/// The year's goods on the water (called from `sim::yearly` after
/// `update_roads`, while the paths are still those the goods took): the weight
/// through every cell of canal, and what it was, as far as anyone can tell. The
/// towns' trade is known good by good (`note_trade` adds it up month by month).
/// The land's produce is taken at twelve times its last month, and what a cell
/// moved beyond that is its works' (as `ways::district_use` reckons).
pub fn year_traffic(st: &mut State, C: &Content, P: &Params, year: i64, warm: bool) {
    if !P.canals.enabled || warm || st.canal.is_empty() {
        return;
    }
    let (N, T) = (st.N, st.T_max);
    let trade = std::mem::replace(&mut st.cn.trade_acc, vec![0.0; C.G]);
    let navvies = std::mem::take(&mut st.cn.navvy_acc) / 12.0;
    let cells = st.canal.iter().filter(|&&c| c > 0).count();
    let mut y = CanalYear { year, trade: if trade.len() == C.G { trade } else { vec![0.0; C.G] }, land: vec![0.0; C.NS], cells, navvies, ..CanalYear::default() };
    let mut on = vec![0.0; N];
    if st.graph.has_boats() {
        // the land's produce by cell and sector, as weight a year
        let mut land_flow = vec![0.0; N];
        let mut by_sector: Vec<(usize, usize, f64)> = Vec::new();
        for u in 0..st.ex_cell.len().min(st.ex_out.len()) {
            let w = 12.0 * st.ex_out[u] * crate::content::weight_of_run(C, &C.sector_outputs[st.ex_sector[u]]);
            if w > 0.0 {
                land_flow[st.ex_cell[u]] += w;
                by_sector.push((st.ex_cell[u], st.ex_sector[u], w));
            }
        }
        let mut water = Water::new(st);
        // cells of canal between each cell and its market
        let mut to_market = vec![0.0; N];
        for i in (0..T).filter(|&i| st.town_active[i] && !st.pred[i].is_empty()) {
            // the weight each cell sends up the tree, children before parents
            let mut acc: Vec<f64> = (0..N).map(|c| if st.catch[c] == i as i64 { st.cell_flow_year[c] } else { 0.0 }).collect();
            for &n in st.settle[i].iter().rev() {
                let n = n as usize;
                let p = st.pred[i][n];
                if p < 0 {
                    continue;
                }
                let p = p as usize;
                if acc[n] > 0.0 && water.afloat(i, p, n) {
                    y.boarded += acc[n];
                    y.ton_cells += acc[n] * water.length(p, n);
                    water.carry(p, n, acc[n], &mut on);
                }
                acc[p] += acc[n];
            }
            // and how far each cell's own goods go by water, parents before children
            let mut far = vec![0.0; N];
            for &n in st.settle[i].iter() {
                let n = n as usize;
                let p = st.pred[i][n];
                if p < 0 {
                    continue;
                }
                let p = p as usize;
                far[n] = far[p] + if water.afloat(i, p, n) { water.length(p, n) } else { 0.0 };
                if st.catch[n] == i as i64 {
                    to_market[n] = far[n];
                }
            }
            // the town's trade, along the same tree
            let root = st.town_node[i] as i64;
            for j in (0..T).filter(|&j| j != i && st.town_active[j]) {
                let f = st.trade_F_year[(i, j)];
                if f <= 0.0 || !st.town_cost[(i, j)].is_finite() {
                    continue;
                }
                let mut n = st.town_node[j] as i64;
                let mut steps = 0;
                while n != root && n >= 0 && steps < 100_000 {
                    let p = st.pred[i][n as usize];
                    if p >= 0 && water.afloat(i, p as usize, n as usize) {
                        y.boarded += f;
                        y.ton_cells += f * water.length(p as usize, n as usize);
                        water.carry(p as usize, n as usize, f, &mut on);
                    }
                    n = p;
                    steps += 1;
                }
            }
        }
        for &(c, s, w) in &by_sector {
            y.land[s] += w * to_market[c];
        }
        for c in 0..N {
            y.works += (st.cell_flow_year[c] - land_flow[c]).max(0.0) * to_market[c];
        }
    }
    y.busy_cells = (0..N).filter(|&c| st.canal[c] > 0 && on[c] > 0.0).count();
    st.cn.traffic = on;
    st.cn.years.push(y);
}

/// Every link of canal for the record and the live view: those open, and those
/// of canals still being dug (with no opening).
pub fn links_out(st: &State) -> Vec<LinkOut> {
    let mut out: Vec<LinkOut> = st.cn.links.iter().map(|l| LinkOut { a: l.a, b: l.b, begun: l.begun, opened: Some(l.opened), pts: Vec::new(), levels: Vec::new() }).collect();
    for pr in st.projects.iter().filter(|pr| pr.way == ways::CANAL) {
        for p in pr.cells.windows(2) {
            if !out.iter().any(|l| (l.a == p[0] && l.b == p[1]) || (l.a == p[1] && l.b == p[0])) {
                out.push(LinkOut { a: p[0], b: p[1], begun: pr.start, opened: None, pts: Vec::new(), levels: Vec::new() });
            }
        }
    }
    // each link's course, from `a`'s point to `b`'s
    let w = st.world.W;
    for l in out.iter_mut() {
        let Some((o, s)) = crate::traffic::link(w, l.a, l.b) else { continue };
        if let Some(c) = st.cn.courses.get(&((o * 4 + s) as u32)) {
            let (mut pts, mut levels) = (c.pts.clone(), c.levels.clone());
            if o != l.a {
                pts.reverse();
                levels.reverse();
            }
            (l.pts, l.levels) = (pts, levels);
        }
    }
    out
}
// ------------------------------------------------------------------ the course

/// The rise of a lock, metres: the Caen Hill flight on the Kennet and Avon,
/// 29 locks for 237 feet (72 m), 2.5 m each. A canal's water steps by a
/// lock wherever the ground along its course lies more than this above or
/// below its pound, so that it is never cut or banked deeper than one lock.
pub const LOCK_RISE_M: f32 = 2.5;
/// A town's square (its houses or a park, `rail_course::rail_town`) to a
/// canal's course, against a cell of open ground's 1: picked by hand, dear
/// enough that a canal goes round a town and ends at its edge, where its wharf is.
pub const TOWN: f32 = 30.0;
/// How far from the roads' meeting place a canal's point in a cell keeps, in
/// cells (some 120 m): a wharf stands beside the roads, not under them.
pub const APART: f32 = 0.06;

/// Whether canals are dug on courses of their own in this run: on the new
/// land, where the roads' courses read the ground the canal reads too.
pub fn coursed(st: &State, P: &Params) -> bool {
    P.canals.enabled && crate::rail_course::active(st, P)
}

/// The canal's card for the box `bx`: the roads' numbers for what a square is,
/// standing water refused and no cart's limit; a cell of length 1 on open or
/// wet ground alike; a town's square at `TOWN` more; and every metre of rise
/// or fall `lock_cells` cells over the height's unit (`h_ref`), the locks'
/// price the promoters' route reads (`build_cost`), so a canal keeps to the
/// contour where going round costs less than the locks.
fn canal_card(st: &State, P: &Params) -> crate::finder::Card {
    let mut card = crate::courses::road_numbers(1);
    card.plain = st.wc.plain;
    (card.open, card.wet, card.worn) = (1.0, 1.0, 1.0);
    card.town = TOWN;
    // (`Field::climb` pays half of rise and fall at 1 / (r_way * CELL_M) a metre)
    let h_ref = st.world.landform.as_deref().map_or(1500.0, |lf| lf.h_ref.max(1.0)) as f32;
    card.r_way = h_ref / (2.0 * crate::courses::CELL_M * P.canals.lock_cells.max(1e-9) as f32);
    card
}

/// The box round `a` and `b` priced by the canal's card, the ground known;
/// `flat`, without its heights.
fn canal_field(st: &mut State, P: &Params, a: (f32, f32), b: (f32, f32), own: [usize; 2], flat: bool) -> crate::finder::Field {
    town_field(st, P, a, b, own, flat, true)
}

/// `canal_field`, the streets about a town's blocks counted the town's or not (`streets`).
fn town_field(st: &mut State, P: &Params, a: (f32, f32), b: (f32, f32), own: [usize; 2], flat: bool, with_streets: bool) -> crate::finder::Field {
    use crate::courses::PAD;
    use crate::finder::{Field, LandBox};
    crate::courses::know(st, (a.0.min(b.0) - PAD, a.1.min(b.1) - PAD), (a.0.max(b.0) + PAD, a.1.max(b.1) + PAD));
    let mut bx = if flat { LandBox::flat(st, a, b, own, &st.urban) } else { LandBox::laid(st, a, b, own, &st.urban) };
    crate::rail_course::rail_town(st, &mut bx);
    if with_streets {
        streets(st, &mut bx);
    }
    let card = canal_card(st, P);
    Field::of(bx, card)
}

/// The streets about a town's blocks, as a canal sees them: in a town's cell,
/// every square beside a house or park square (`rail_town`) is the town's too,
/// so that a canal's point and course keep off the streets between the blocks
/// and its wharf stands at the town's edge.
fn streets(st: &State, bx: &mut crate::finder::LandBox) {
    let (w, f) = (st.world.W, crate::courses::FINE);
    let was = bx.town.clone();
    for i in 0..bx.town.len() {
        if was[i] {
            continue;
        }
        let (x, y) = ((i % bx.nx) as isize, (i / bx.nx) as isize);
        let (sx, sy) = ((bx.x0 + x) as usize, (bx.y0 + y) as usize);
        if !st.urban.get((sy / f) * w + sx / f).copied().unwrap_or(false) {
            continue;
        }
        let near = (-1..=1isize).any(|dy| {
            (-1..=1isize).any(|dx| {
                let (xx, yy) = (x + dx, y + dy);
                xx >= 0 && yy >= 0 && (xx as usize) < bx.nx && (yy as usize) < bx.ny && was[yy as usize * bx.nx + xx as usize]
            })
        });
        bx.town[i] = near;
    }
}

/// The canal's point in cell c: as the railway's is chosen
/// (`rail_course::best_spot`), on the canal's card and no nearer the roads'
/// meeting place than `APART`, off the town's blocks and the streets about them
/// (`streets`) where the cell has such a spot. A town's cell built up whole
/// has none: there it is a basin at the built ground's edge (`basin`), and
/// only where none is in reach a spot off its blocks, though in a street.
fn canal_point(st: &mut State, P: &Params, c: usize, far: &[(f32, f32)]) -> (f32, f32) {
    let w = st.world.W;
    let (cx, cy) = ((c % w) as f32, (c / w) as f32);
    let (mut lo, mut hi) = ((cx, cy), (cx + 1.0, cy + 1.0));
    for o in far {
        (lo, hi) = ((lo.0.min(o.0), lo.1.min(o.1)), (hi.0.max(o.0), hi.1.max(o.1)));
    }
    let fd = canal_field(st, P, lo, hi, [usize::MAX; 2], true);
    let p = crate::rail_course::best_spot(st, c, far, &fd, APART);
    if p != crate::courses::meeting(st, c) {
        return p;
    }
    if let Some(p) = basin(st, P, c, far) {
        return p;
    }
    // (no edge in reach: a spot off its blocks, though in a street, and not the roads'
    // meeting place, which is all `best_spot` has left)
    let fd = town_field(st, P, lo, hi, [usize::MAX; 2], true, false);
    crate::rail_course::best_spot(st, c, far, &fd, APART)
}

/// How far past its own cell a town's canal point may lie, in cells (1 km):
/// half a cell, so that a basin at the edge of a town that fills its cell
/// stands by the town's last street on one of the cell's four sides.
pub const BASIN_REACH: f32 = 0.5;

/// The canal's point of a town's cell built up whole, where no spot of the
/// cell lies off its blocks and the streets about them: a basin at the built
/// ground's edge, on a square of open ground beside the town's last street
/// (a square the canal's card counts the town's, `streets`), in the cell or
/// within `BASIN_REACH` of it; of those, as `best_spot` chooses, the one
/// where the straight lengths to `far` cost least on the canal's card, so
/// the basin faces the way the canal comes. A cut on into the town from it
/// is billed as the houses it takes (`course_houses`). None where no such
/// square is in reach.
fn basin(st: &mut State, P: &Params, c: usize, far: &[(f32, f32)]) -> Option<(f32, f32)> {
    use crate::courses::FINE;
    let w = st.world.W;
    let (cx, cy) = ((c % w) as f32, (c / w) as f32);
    let (mut lo, mut hi) = ((cx - BASIN_REACH, cy - BASIN_REACH), (cx + 1.0 + BASIN_REACH, cy + 1.0 + BASIN_REACH));
    for o in far {
        (lo, hi) = ((lo.0.min(o.0), lo.1.min(o.1)), (hi.0.max(o.0), hi.1.max(o.1)));
    }
    let fd = canal_field(st, P, lo, hi, [usize::MAX; 2], true);
    let f = FINE as f32;
    let span = |a: f32, b: f32, lo: isize, hi: isize| (((a * f).floor() as isize).max(lo), (((b * f).ceil() as isize) - 1).min(hi));
    let (x0, x1) = span(cx - BASIN_REACH, cx + 1.0 + BASIN_REACH, fd.x0, fd.x1);
    let (y0, y1) = span(cy - BASIN_REACH, cy + 1.0 + BASIN_REACH, fd.y0, fd.y1);
    let town = |sx: isize, sy: isize| sx >= fd.x0 && sx <= fd.x1 && sy >= fd.y0 && sy <= fd.y1 && fd.carter.town[(sy - fd.y0) as usize * fd.nx + (sx - fd.x0) as usize] > 0.0;
    let mut spots = Vec::new();
    for sy in y0..=y1 {
        for sx in x0..=x1 {
            if !town(sx, sy) && (-1..=1).any(|dy| (-1..=1).any(|dx| town(sx + dx, sy + dy))) {
                spots.push(((sx as f32 + 0.5) / f, (sy as f32 + 0.5) / f));
            }
        }
    }
    crate::rail_course::cheapest_spot(st, crate::courses::meeting(st, c), &spots, far, &fd, 0.0)
}

/// The length of a course over a town's house blocks, in cells: the houses
/// its cut takes. A square is a house block's where the squares are kept
/// (`Tenant::Houses`) and its houses stood in the course's year (a town that
/// grows on to a canal's banks later is no part of its bill), and every
/// square of a town's cell where they are not, as the railway reads a town
/// (`rail_course::rail_town`).
pub fn course_houses(st: &State, c: &crate::courses::Course) -> f64 {
    use crate::courses::{CourseBook, FINE};
    use crate::squares::Tenant;
    let (w, h, f) = (st.world.W, st.world.H, FINE as f32);
    let house = |p: (f32, f32)| {
        let (sx, sy) = ((p.0 * f).floor(), (p.1 * f).floor());
        if sx < 0.0 || sy < 0.0 || sx as usize >= w * FINE || sy as usize >= h * FINE {
            return false;
        }
        let (sx, sy) = (sx as usize, sy as usize);
        let cell = (sy / FINE) * w + sx / FINE;
        st.urban.get(cell).copied().unwrap_or(false)
            && (!st.sq.kept() || matches!(st.sq.at(cell, (sy % FINE) * FINE + sx % FINE), (Tenant::Houses(_), y) if y <= c.year))
    };
    let mut on = 0.0f64;
    for pair in c.pts.windows(2) {
        let (p, q) = (CourseBook::at(pair[0]), CourseBook::at(pair[1]));
        let len = m::hypotf(q.0 - p.0, q.1 - p.1);
        // (read four times a square)
        let n = ((len * f * 4.0).ceil() as usize).max(1);
        for i in 0..n {
            let t = (i as f32 + 0.5) / n as f32;
            if house((p.0 + (q.0 - p.0) * t, p.1 + (q.1 - p.1) * t)) {
                on += (len / n as f32) as f64;
            }
        }
    }
    on
}

/// What a mile of level cut cost against a lock and against earth moved, read
/// on the Grantham Canal (Jessop, 1793 to 1797): 33 miles, 18 locks at about
/// £950 each (C. Beadle, "A Short History of the Grantham Canal"), raised
/// £75,000 and later £24,000 more (its Acts), so a mile of cut without its
/// locks some £1,755 to £2,480, about £2,100: a cell (2 km) some £2,610. Earth
/// was cut at 3½d a cubic yard (the Brecon canal's contract of the 1790s, and
/// the Market Weighton's), some £0.019 a cubic metre. A cell of length of
/// earth a square metre of section deep is so this many cells of level cut.
pub const EARTH_CELLS: f32 = 0.0146;
/// The cut's width at the water, with its towpath and bank (a narrow canal's
/// 30 feet of water and some 15 of paths), metres, and its sides' slope, one
/// and a half across to one down: a cut or a bank `d` metres past the ground
/// is `CUT_WIDTH_M * d + CUT_SLOPE * d * d` square metres of section.
pub const CUT_WIDTH_M: f32 = 14.0;
pub const CUT_SLOPE: f32 = 1.5;
/// The deepest a pound is cut below the ground or banked above it, metres (the
/// Tring cutting of the Grand Junction is some 9 m, the Shelmore bank of the
/// Shropshire Union some 18 m): past it a canal takes locks, its earth dearer
/// than any lock long before.
pub const MAX_CUT_M: f32 = 18.0;

/// What a cut or bank `d` metres past the ground costs a cell of its length, in
/// cells of level cut (`EARTH_CELLS`).
pub fn earth(d: f32) -> f32 {
    let d = d.abs();
    EARTH_CELLS * (CUT_WIDTH_M * d + CUT_SLOPE * d * d)
}

/// What a lock costs, in cells of level cut: `lock_cells` over the height's
/// unit, for each metre of its rise, as the route and the bill read it.
pub fn lock_price(st: &State, P: &Params) -> f32 {
    let h_ref = st.world.landform.as_deref().map_or(1500.0, |lf| lf.h_ref.max(1.0));
    (P.canals.lock_cells / h_ref as f64) as f32 * LOCK_RISE_M
}

/// The water's level at cell `c`'s canal point, decimetres, where a course
/// already dug meets it there: a link's water holds that level through the
/// meeting place (the first course of the map's order that meets it).
fn level_at(st: &State, c: usize) -> Option<i16> {
    let (w, h) = (st.world.W, st.world.H);
    st.cn.courses.iter().find_map(|(&l, co)| {
        let (o, s) = ((l / 4) as usize, (l % 4) as usize);
        if co.levels.is_empty() {
            None
        } else if o == c {
            co.levels.first().copied()
        } else if crate::traffic::other_end(w, h, o, s) == Some(c) {
            co.levels.last().copied()
        } else {
            None
        }
    })
}

/// The ground along a course (`courses::spaced` of its points, in cells),
/// metres, and the length each spaced point stands for, in cells (half its
/// lengths either side).
fn ground_along(st: &State, pts: &[(f32, f32)]) -> (Vec<f32>, Vec<f32>) {
    let lf = st.world.landform.as_deref().expect("the new land");
    let land = crate::crossings::OnLand { lf, w: st.world.W, h: st.world.H };
    let sp = crate::courses::spaced(pts);
    let ground: Vec<f32> = sp.iter().map(|p| crate::crossings::metres_at(&land, p.0, p.1).max(0.0)).collect();
    let lens: Vec<f32> = sp.windows(2).map(|w| m::hypotf(w[1].0 - w[0].0, w[1].1 - w[0].1)).collect();
    let share = (0..sp.len()).map(|i| 0.5 * (if i > 0 { lens[i - 1] } else { 0.0 } + lens.get(i).copied().unwrap_or(0.0))).collect();
    (ground, share)
}

/// The water's level along a course (`courses::spaced` of its points, in
/// cells), decimetres: the pounds and locks that cost least, each lock at
/// `lock` cells of level cut and each spaced point's cut or bank at `earth`
/// over the length it stands for, the water never more than `MAX_CUT_M` from
/// the ground. The levels step by whole locks (`LOCK_RISE_M`) from the first
/// point's, which is `from` where a course already dug meets it there and the
/// ground's where none does; where one meets the last point (`to`) the water
/// ends at its level, the last lock making up what is left. So a pound holds
/// its level through a rise of the ground where cutting is cheaper than two
/// locks, and through a meeting place where the ground lets it.
fn pounds(st: &State, pts: &[(f32, f32)], from: Option<i16>, to: Option<i16>, lock: f32) -> Vec<i16> {
    let (ground, share) = ground_along(st, pts);
    let n = ground.len();
    let l0 = from.map_or(ground[0], |v| v as f32 / 10.0);
    let lo = ground.iter().fold(l0, |a, &g| a.min(g)) - MAX_CUT_M;
    let hi = ground.iter().fold(l0, |a, &g| a.max(g)) + MAX_CUT_M;
    // (the levels a pound may lie at: the first's, and whole locks above and below it)
    let (k0, k1) = (((lo - l0) / LOCK_RISE_M).floor() as i32, ((hi - l0) / LOCK_RISE_M).ceil() as i32);
    let ks = (k1 - k0 + 1) as usize;
    let lv = |k: usize| l0 + (k as i32 + k0) as f32 * LOCK_RISE_M;
    let at = |i: usize, level: f32| {
        let d = level - ground[i];
        if d.abs() > MAX_CUT_M { f32::INFINITY } else { share[i] * earth(d) }
    };
    let start = (-k0) as usize;
    let mut cost = vec![f32::INFINITY; ks];
    cost[start] = at(0, l0).min(1e30);
    let mut back: Vec<Vec<u16>> = Vec::with_capacity(n);
    back.push(vec![start as u16; ks]);
    let last_free = to.is_none();
    for i in 1..n {
        let mut next = vec![f32::INFINITY; ks];
        let mut from_k = vec![0u16; ks];
        if i + 1 == n && !last_free {
            // (the last point at the level a course already dug holds there)
            let end = to.map_or(0.0, |v| v as f32 / 10.0);
            let (mut best, mut arg) = (f32::INFINITY, 0usize);
            for (j, &c) in cost.iter().enumerate() {
                let steps = ((end - lv(j)).abs() / LOCK_RISE_M - 1e-3).ceil().max(0.0);
                let x = c + steps * lock;
                if x < best {
                    (best, arg) = (x, j);
                }
            }
            next[0] = best + at(i, end).min(1e30);
            from_k[0] = arg as u16;
        } else {
            for k in 0..ks {
                let here = at(i, lv(k));
                if here == f32::INFINITY {
                    continue;
                }
                let (mut best, mut arg) = (f32::INFINITY, k);
                for (j, &c) in cost.iter().enumerate() {
                    let x = c + (k as i32 - j as i32).unsigned_abs() as f32 * lock;
                    if x < best {
                        (best, arg) = (x, j);
                    }
                }
                next[k] = best + here;
                from_k[k] = arg as u16;
            }
        }
        cost = next;
        back.push(from_k);
    }
    // (the cheapest at the last point, then back along the course)
    let mut k = if last_free { (0..ks).fold(start, |b, k| if cost[k] < cost[b] { k } else { b }) } else { 0 };
    let mut ks_of = vec![0usize; n];
    for i in (0..n).rev() {
        ks_of[i] = k;
        k = back[i][k] as usize;
    }
    (0..n)
        .map(|i| {
            let level = if i + 1 == n && !last_free { to.map_or(0.0, |v| v as f32 / 10.0) } else { lv(ks_of[i]) };
            (level * 10.0).round().clamp(i16::MIN as f32, i16::MAX as f32) as i16
        })
        .collect()
}

/// What a course's earth costs, in cells of level cut: each spaced point's cut
/// or bank between its water and the ground (`earth`) over the length it
/// stands for. A course with no levels has none.
pub fn course_earth(st: &State, c: &crate::courses::Course) -> f64 {
    use crate::courses::CourseBook;
    let pts: Vec<(f32, f32)> = c.pts.iter().map(|&q| CourseBook::at(q)).collect();
    if pts.len() < 2 || st.world.landform.is_none() {
        return 0.0;
    }
    let (ground, share) = ground_along(st, &pts);
    if ground.len() != c.levels.len() {
        return 0.0;
    }
    ground.iter().zip(&share).zip(&c.levels).map(|((&g, &s), &v)| (s * earth(v as f32 / 10.0 - g)) as f64).sum::<f64>() + 0.0
}

/// What a course is: its length in cells, and the metres its locks rise and fall.
pub fn course_size(c: &crate::courses::Course) -> (f64, f64) {
    use crate::courses::CourseBook;
    let len: f32 = c.pts.windows(2).map(|w| {
        let (p, q) = (CourseBook::at(w[0]), CourseBook::at(w[1]));
        m::hypotf(q.0 - p.0, q.1 - p.1)
    }).sum();
    let locks: i64 = c.levels.windows(2).map(|w| (w[1] as i64 - w[0] as i64).abs()).sum();
    (len as f64, locks as f64 / 10.0)
}

/// The locks of a course: each step of its water is as many locks as it
/// takes of `LOCK_RISE_M`, a part of one a whole lock.
pub fn lock_count(c: &crate::courses::Course) -> usize {
    let rise = (LOCK_RISE_M * 10.0).round() as i64;
    c.levels.windows(2).map(|w| ((w[1] as i64 - w[0] as i64).abs() + rise - 1) / rise).sum::<i64>() as usize
}

/// A canal promoted (`ways::promote`, after the project is put in hand): the
/// points of its cells that have none, and a course for each of its links
/// that has none, found over the ground by the canal's card (`canal_card`)
/// between the two points, pulled taut, with its pounds and locks
/// (`pounds`). Then its bill: the materials of a cell for each cell of its
/// new links' courses' length, and the locks' for each metre they rise and
/// fall, in place of the promoters' reckoning by cells and the cells' heights.
/// The promoters raised what they reckoned; what the course costs more is
/// called up from the subscribers month by month (`ways::progress`), what it
/// costs less goes back to them when it opens.
pub fn promoted(st: &mut State, C: &Content, P: &Params, way_id: u8, year: i64) {
    use crate::courses::{quant, Course, CourseBook};
    if way_id != ways::CANAL || !coursed(st, P) {
        return;
    }
    let Some(pr) = st.projects.last() else { return };
    let (path, new) = (pr.cells.clone(), pr.new.clone());
    let w = st.world.W;
    let y16 = year.clamp(i16::MIN as i64, i16::MAX as i64) as i16;
    for i in 0..path.len() {
        let c = path[i];
        if st.cn.points.contains_key(&(c as u32)) {
            continue;
        }
        let far: Vec<(f32, f32)> = [i.checked_sub(1), Some(i + 1).filter(|&j| j < path.len())]
            .into_iter()
            .flatten()
            .map(|j| st.cn.points.get(&(path[j] as u32)).map_or_else(|| crate::courses::meeting(st, path[j]), |&p| CourseBook::at(p)))
            .collect();
        let p = canal_point(st, P, c, &far);
        st.cn.points.insert(c as u32, quant(p));
    }
    let (mut length, mut locks, mut any) = (0.0f64, 0.0f64, false);
    for pair in path.windows(2) {
        let Some((o, s)) = crate::traffic::link(w, pair[0], pair[1]) else { continue };
        let l = (o * 4 + s) as u32;
        if !st.cn.courses.contains_key(&l) {
            let m_ = if o == pair[0] { pair[1] } else { pair[0] };
            let (pa, pb) = (st.cn.points[&(o as u32)], st.cn.points[&(m_ as u32)]);
            let (a, b) = (CourseBook::at(pa), CourseBook::at(pb));
            let fd = canal_field(st, P, a, b, [o, m_], false);
            let (got, _) = crate::finder::seek(st, fd, a, b, None);
            let mut pts = vec![pa];
            if got.found {
                pts.extend(got.mid.into_iter().map(quant));
            }
            pts.push(pb);
            pts.dedup();
            let (from, to) = (level_at(st, o), level_at(st, m_));
            let levels = pounds(st, &pts.iter().map(|&q| CourseBook::at(q)).collect::<Vec<_>>(), from, to, lock_price(st, P));
            st.cn.courses.insert(l, Course { year: y16, kind: 0, pts, levels });
        }
        if new.contains(&pair[0]) || new.contains(&pair[1]) {
            let (len, lk) = course_size(&st.cn.courses[&l]);
            length += len + course_earth(st, &st.cn.courses[&l]) + TOWN as f64 * course_houses(st, &st.cn.courses[&l]);
            locks += lk;
            any = true;
        }
    }
    if !any {
        return;
    }
    let way = way(st, C, P);
    let h_ref = st.world.landform.as_deref().map_or(1500.0, |lf| lf.h_ref.max(1.0));
    let need: Vec<f64> = way.materials.iter().zip(&way.rise).map(|(&m_, &r)| m_ * length + r * locks / h_ref).collect();
    let pr = st.projects.last_mut().expect("the canal just promoted");
    pr.order = need.clone();
    pr.need = need;
}

