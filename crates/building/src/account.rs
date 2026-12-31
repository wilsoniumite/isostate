//! What is remembered of a project when it is over: enough for its card ("how many tonnes
//! of brick, how many hands for how many months, and who paid") and for its line on the
//! board, and no more, since there will be tens of thousands.

use crate::project::Project;
use crate::unforeseen::CameOut;
use base::*;
use board::{ProjectLine, ProjectState, ProjectWhat, WorkSort};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Account {
    pub key: Key,
    pub for_whom: Party,
    pub town: TownId,
    pub what: ProjectWhat,
    pub site: Option<SiteId>,
    pub link: Option<LinkId>,
    pub since: Day,
    /// The day on which the work began. None of what never got off the paper.
    pub risen: Option<Day>,
    pub ended: Day,
    pub state: ProjectState,
    /// How far it had come by then.
    pub done: f32,
    /// What it was one of, if its bill could have gone far wrong.
    pub sort: Option<WorkSort>,
    /// What it was to cost when the first spade went in, and what came to light since.
    pub thought: Coin,
    pub came_out: Vec<CameOut>,
    /// What it was to cost by the last reckoning, and what it did.
    pub bill: Coin,
    pub cost: Coin,
    pub upkeep: f32,
    /// What went in, most first. Only of larger things.
    pub used: Vec<(GoodId, f32)>,
    pub hours: f32,
    pub top_hands: f32,
    pub made_of: Vec<(String, Option<MaterialId>)>,
    pub why: Said,
    /// Why it was given up.
    pub because: Option<Said>,
}

impl Account {
    pub fn of(p: &Project, state: ProjectState, day: Day, because: Option<Said>) -> Account {
        let large = p.link.is_some() || p.stakes.iter().any(|s| s.site.is_some());
        let mut used: Vec<(GoodId, f32)> = if large { p.used.iter().map(|(g, n)| (*g, *n as f32)).collect() } else { Vec::new() };
        used.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        Account {
            key: p.key,
            for_whom: p.plan.for_whom,
            town: p.town,
            what: small(&p.plan.what),
            site: p.site(),
            link: p.link,
            since: p.since,
            risen: p.risen,
            ended: day,
            state,
            done: if state == ProjectState::Finished { 1.0 } else { p.share_done() as f32 },
            sort: p.unforeseen.sort,
            thought: Coin::from_f64(p.unforeseen.thought),
            came_out: p.unforeseen.came_out.clone(),
            bill: Coin::from_f64(p.bill),
            cost: p.spent,
            upkeep: p.upkeep as f32,
            used,
            hours: p.hours as f32,
            top_hands: p.top_hands,
            made_of: if large { p.made_of.clone() } else { Vec::new() },
            why: p.plan.why.clone(),
            because,
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn never_begun(key: Key, for_whom: Party, town: TownId, what: ProjectWhat, day: Day, why: Said, because: Said) -> Account {
        Account {
            key,
            for_whom,
            town,
            what: small(&what),
            site: None,
            link: None,
            since: day,
            risen: None,
            ended: day,
            state: ProjectState::GivenUp,
            done: 0.0,
            sort: None,
            thought: Coin::NONE,
            came_out: Vec::new(),
            bill: Coin::NONE,
            cost: Coin::NONE,
            upkeep: 0.0,
            used: Vec::new(),
            hours: 0.0,
            top_hands: 0.0,
            made_of: Vec::new(),
            why,
            because: Some(because),
        }
    }

    pub fn line(&self) -> ProjectLine {
        ProjectLine {
            key: self.key,
            for_whom: self.for_whom,
            town: self.town,
            what: self.what.clone(),
            site: self.site,
            since: self.since,
            risen: self.risen,
            ready: self.ended,
            share_done: self.done,
            bill: if self.cost.is_some() { self.cost } else { self.bill },
            spent: self.cost,
            a_year: ByYear::NONE,
            hands: 0.0,
            state: self.state,
        }
    }
}

/// A line's own course is kept with its link; here only its kind and its pieces.
fn small(what: &ProjectWhat) -> ProjectWhat {
    match what {
        ProjectWhat::Way { line, lanes, ends } => {
            let mut l = (**line).clone();
            l.line = Line::default();
            l.level_m = Vec::new();
            l.work = land::GroundWork::default();
            ProjectWhat::Way { line: Box::new(l), lanes: *lanes, ends: *ends }
        }
        ProjectWhat::Plant { build, size, lode, deep_m, onto, rooms, .. } => ProjectWhat::Plant { build: *build, size: *size, recipes: Vec::new(), lode: *lode, deep_m: *deep_m, onto: *onto, rooms: *rooms },
        other => other.clone(),
    }
}
