//! Monthly market news (docs/rules/market-news.md). All three readers use the
//! same edition and the same record of delivery. Only the observations made
//! here go into a town's survey log, so a report can never count twice.
use crate::{
    content::Content,
    mat::Mat,
    params::{AtStart, Rule},
    state::State,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct MarketNewsParams {
    pub enabled: bool,
    /// How deep a test proves the ground with boring rods turned by hand, m:
    /// the art every coalfield knew long before 1750, and every town has.
    /// The deepest bores of the north of England in 1765, 600 feet (Jars, as
    /// Galloway's *Annals of Coal Mining*, 1898, p. 283, gives him).
    pub rods_m: f64,
    /// How deep a test proves the ground with each later way of boring, m, by
    /// the name of its idea: a town bores as deep as the deepest of these it
    /// knows (docs/rules/market-news.md has each depth's source). An idea the
    /// content lacks is passed over.
    pub bores: std::collections::BTreeMap<String, f64>,
}

impl Default for MarketNewsParams {
    fn default() -> Self {
        Self {
            enabled: false,
            rods_m: 183.,
            bores: [("deep_boring", 548.), ("cable_tool", 2251.)].into_iter().map(|(n, m)| (n.to_string(), m)).collect(),
        }
    }
}

impl Rule for MarketNewsParams {
    const SWITCH: Option<&'static str> = Some("enabled");
    // A town needs its history of surveys and deliveries from the first month.
    const AT_START: AtStart = AtStart::Whole;
}

impl MarketNewsParams {
    pub fn game() -> Self {
        Self { enabled: true, ..Self::default() }
    }

    /// How deep each active town's tests prove the ground this month, m: the
    /// rods', or the deepest way of boring the town knows (`inspect::KNOWS`,
    /// the know from which a town may build a works of an idea).
    pub fn reach(&self, st: &State, c: &Content) -> Vec<f64> {
        let tools: Vec<(usize, f64)> = self
            .bores
            .iter()
            .filter_map(|(name, &m)| c.tech_name.iter().position(|n| n == name).map(|t| (t, m)))
            .collect();
        (0..st.T_max)
            .map(|i| {
                tools
                    .iter()
                    .filter(|&&(t, _)| st.know.rows > i && st.know[(i, t)] > crate::inspect::KNOWS)
                    .fold(self.rods_m, |r, &(_, m)| r.max(m))
            })
            .collect()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Sample {
    tests: u32,
    hits: u32,
}

type Log = [Sample; crate::landform::ROCK_NAMES.len()];

#[derive(Clone, Debug, Default, PartialEq)]
struct Edition {
    prices: Mat,
    skills: Mat,
    surveys: Vec<Log>,
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Route {
    sent: bool,
    arrived: bool,
    meetings: u8,
}

#[derive(Clone, Debug, PartialEq)]
struct Mineral {
    sector_row: usize,
    /// The ground its mines dig (`World::ores`; "ore" in a card is iron).
    ground: String,
    public: Vec<bool>,
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Surveys {
    rocks: Vec<usize>,
    /// How deep each square has been tested, m: 0 where it never was. A
    /// square is tested again once its town can bore deeper.
    tested: Vec<f64>,
    minerals: Vec<Mineral>,
    local: Vec<Log>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MarketNews {
    towns: usize,
    month: u8,
    routes: Vec<Route>,
    received: Edition,
    posted: Edition,
    surveys: Surveys,
}

/// Called after warm-up, when the opening towns and leases are known.
pub fn start(st: &mut State, c: &Content) {
    let n = st.T_max;
    let mut news = MarketNews {
        towns: n,
        routes: vec![Route::default(); n * n],
        ..MarketNews::default()
    };
    if let Some(lf) = st.world.landform.as_ref() {
        let ds = &lf.deposits;
        for (row, &sector) in st.mine_sectors.iter().enumerate() {
            let field = c.sector_field[sector].as_str();
            if !crate::world::is_ground(field) {
                continue;
            }
            let ground = crate::world::ground_of(field).to_string();
            let deposit = ds.kind(&ground);
            let mut public = vec![false; st.N];
            for (cell, known) in public.iter_mut().enumerate() {
                let idx = row * st.N + cell;
                // Unopened heads must not remember bids on hidden ground.
                if st.mine_opened[idx] == 0 {
                    st.mine_promise[(row, cell)] = 0.;
                }
                *known = st.mine_head[idx] >= 0
                    || deposit.is_some_and(|d| ds.nodes(cell, st.world.W).any(|k| d.shows(k)));
            }
            news.surveys.minerals.push(Mineral {
                sector_row: row,
                ground,
                public,
            });
        }
        if !news.surveys.minerals.is_empty() {
            news.surveys.local = vec![Log::default(); n];
            news.surveys.tested = vec![0.; st.N];
            news.surveys.rocks = (0..st.N)
                .map(|cell| {
                    let mut count = [0; crate::landform::ROCK_NAMES.len()];
                    for k in ds.nodes(cell, st.world.W) {
                        if lf.height[k] > 0. && lf.lake_id[k] == 0 {
                            count[lf.rock[k] as usize] += 1;
                        }
                    }
                    (0..count.len()).max_by_key(|&r| count[r]).unwrap()
                })
                .collect();
        }
    }
    st.market_news = Some(Box::new(news));
}

pub fn exchange(st: &mut State, c: &Content, p: &MarketNewsParams) {
    if let Some(mut news) = st.market_news.take() {
        news.deliver(st);
        if !news.surveys.minerals.is_empty() {
            let reach = p.reach(st, c);
            news.survey(st, &reach);
        }
        st.market_news = Some(news);
    }
}

impl MarketNews {
    fn deliver(&mut self, st: &State) {
        // Read last month's post before choosing this month's tests. Reuse
        // both sets of buffers. A new route needs one month to carry news.
        std::mem::swap(&mut self.received, &mut self.posted);
        self.posted.prices.data.clone_from(&st.price.data);
        self.posted.prices.rows = st.price.rows;
        self.posted.prices.cols = st.price.cols;
        self.posted.skills.data.clone_from(&st.know.data);
        self.posted.skills.rows = st.know.rows;
        self.posted.skills.cols = st.know.cols;
        self.posted.surveys.clone_from(&self.surveys.local);
        for i in 0..self.towns {
            for j in 0..self.towns {
                let route = &mut self.routes[i * self.towns + j];
                let connected = i != j
                    && st.town_active[i]
                    && st.town_active[j]
                    && st.town_cost[(i, j)].is_finite();
                if self.month == 0 || !connected {
                    route.meetings = 0;
                }
                route.arrived = connected && route.sent;
                route.sent = connected;
                route.meetings += u8::from(route.arrived);
            }
        }
        self.month = (self.month + 1) % 12;
    }

    fn from(&self, market: usize, source: usize) -> Option<(&Edition, u8)> {
        let r = &self.routes[market * self.towns + source];
        r.arrived.then_some((&self.received, r.meetings))
    }

    pub fn quote(&self, i: usize, j: usize, g: usize) -> Option<f64> {
        self.from(i, j).map(|(edition, _)| edition.prices[(j, g)])
    }

    pub fn skill(&self, i: usize, j: usize, t: usize) -> f64 {
        self.from(i, j).map_or(0., |(edition, count)| {
            edition.skills[(j, t)] * (f64::from(count) / 12.)
        })
    }

    pub fn proved(&self, row: usize, cell: usize) -> bool {
        self.surveys
            .minerals
            .iter()
            .find(|m| m.sector_row == row)
            .is_none_or(|m| m.public[cell])
    }

    /// A deposit laid by hand is known even on ground with no natural seam.
    /// It tells surveyors nothing about other squares of the same rock.
    pub(crate) fn laid(&mut self, row: usize, cell: usize) {
        if let Some(m) = self.surveys.minerals.iter_mut().find(|m| m.sector_row == row) {
            m.public[cell] = true;
        }
    }

    fn evidence(&self, i: usize) -> Log {
        let mut total = self.surveys.local[i];
        for j in 0..self.towns {
            if let Some((edition, _)) = self.from(i, j) {
                for (all, sample) in total.iter_mut().zip(edition.surveys[j]) {
                    all.tests += sample.tests;
                    all.hits += sample.hits;
                }
            }
        }
        total
    }

    /// Each active town tests one square a month, as deep as `reach` (m, a
    /// town's) says it can bore.
    fn survey(&mut self, st: &State, reach: &[f64]) {
        let mut counts = vec![Log::default(); self.towns];
        for (i, total) in counts.iter_mut().enumerate() {
            if st.town_active[i] {
                *total = self.evidence(i);
            }
        }
        let s = &mut self.surveys;
        let mut picks = vec![(0., 0); self.towns];
        // Selection reads only public observations, the surface and cartage.
        // Ties go to the first square in map order.
        for cell in 0..st.N {
            if st.catch[cell] < 0
                || !st.world.land[cell]
                || st.urban[cell]
                || s.minerals.iter().all(|m| m.public[cell])
            {
                continue;
            }
            let i = st.catch[cell] as usize;
            if !st.town_active[i] || s.tested[cell] >= reach[i] {
                continue;
            }
            let sample = counts[i][s.rocks[cell]];
            let score = (1. + f64::from(sample.hits))
                / (2. + f64::from(sample.tests))
                / (1. + st.dcatch[cell] / 10.);
            if score > picks[i].0 {
                picks[i] = (score, cell);
            }
        }
        let Some(lf) = &st.world.landform else { return };
        let ds = &lf.deposits;
        for (town, (score, cell)) in picks.into_iter().enumerate() {
            if score <= 0. {
                continue;
            }
            let deep = reach[town];
            s.tested[cell] = deep;
            let mut hit = false;
            for m in &mut s.minerals {
                if m.public[cell] {
                    continue;
                }
                let (Some(d), Some(field)) = (ds.kind(&m.ground), st.world.ore_field(&m.ground)) else { continue };
                if field[cell] > 0.
                    && ds
                        .nodes(cell, st.world.W)
                        .any(|k| d.holds(k) && f64::from(d.top_m(k)) <= deep)
                {
                    m.public[cell] = true;
                    hit = true;
                }
            }
            let sample = &mut s.local[town][s.rocks[cell]];
            sample.tests += 1;
            sample.hits += u32::from(hit);
        }
    }
}

#[cfg(test)]
mod tests;

// kept in a saved game (state_file.rs)
crate::state_file::keep!(MarketNews { towns, month, routes, received, posted, surveys });

// kept in a saved game (state_file.rs)
crate::state_file::keep!(Edition { prices, skills, surveys });

// kept in a saved game (state_file.rs)
crate::state_file::keep!(Sample { tests, hits });

// kept in a saved game (state_file.rs)
crate::state_file::keep!(Surveys { rocks, tested, minerals, local });

// kept in a saved game (state_file.rs)
crate::state_file::keep!(Route { sent, arrived, meetings });

// kept in a saved game (state_file.rs)
crate::state_file::keep!(Mineral { sector_row, ground, public });
