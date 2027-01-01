//! The lines of this part on the board: one for everything planned or rising, so that
//! founders see what is on its way, and one for every company and menders' yard.

use crate::company::{Company, Standing};
use crate::menders::Menders;
use crate::project::{Phase, Project};
use crate::Building;
use base::*;
use board::{BuildingPages, Custom, Night, ProjectLine, ProjectState, ProjectWhat};

impl Building {
    /// Its pages of the board. By the custom and the law of tonight a hand has so many hours.
    pub fn post(&self, night: &Night, mine: &mut BuildingPages, custom: Custom) {
        base::timed!("night/post/building/what came of plans", *mine.came_to = self.tell_what_came(night.day, night.givens.get(&crate::given::TALKED_OF)));
        let there = mine.projects.len();
        let all = self.next.max(1) as usize;
        if there < all { mine.projects.grow_to(all, blank()); }
        let step = base::watch!("night/post/building/lines");
        let new = (there..all).map(ProjectId::new);
        let changed = self.awake().filter(|p| p.fresh).map(|p| p.id).chain(self.fresh.iter().copied()).filter(|id| id.index() < there);
        for id in new.chain(changed) {
            if let Some(line) = self.line_of(night, custom, id) { mine.projects[id] = line; }
        }
        drop(step);
        base::timed!("night/post/building/half built", *mine.half_built = self.half_built(night));
        let step = base::watch!("night/post/building/dams and lakes");
        mine.dams.clear();
        mine.dams.extend(self.dams.iter().filter(|d| d.stands).filter_map(|d| Some(board::DamLine { reach: d.reach, site: d.site?, m3: d.m3 as f32 })));
        mine.town_lakes.clear();
        // A lake lives as long as its dam.
        mine.town_lakes.extend(self.town_lakes.iter().filter(|l| night.land.sites.get(l.0).is_some_and(|s| s.gone.is_none())).map(|l| (l.1, l.2)));
        drop(step);
        let step = base::watch!("night/post/building/what goes between");
        mine.town_works.clone_from(&self.town_works);
        mine.goes_between.clear();
        mine.goes_between.extend(self.traffic.lines());
        drop(step);
        let _step = base::watch!("night/post/building/walls, wells, trams, nets");
        mine.walls.clear();
        mine.walls.extend(self.wall_lines());
        *mine.wells = self.wells.seen();
        mine.over.extend(self.ended.iter().map(|(id, day)| (*id, *day)));
        *mine.menders = self.menders.iter().map(|m| m.id).collect();
        mine.menders.sort_unstable();
        mine.trams.clear();
        mine.trams.extend(Self::tram_lines(&self.trams, night.ways));
        mine.buses.clear();
        mine.buses.extend(Self::tram_lines(&self.buses, night.ways));
        mine.nets.clear();
        mine.nets.extend(self.nets.iter().filter(|n| n.metres > 0.0).map(|n| n.line()));
    }

    /// All plans but those that sleep, of which nothing is new.
    fn awake(&self) -> impl Iterator<Item = &Project> { self.live.iter().enumerate().filter(|(i, _)| self.naps.get(*i).is_none_or(|n| !n.sleeps())).map(|p| &**p.1) }

    fn line_of(&self, night: &Night, custom: Custom, id: ProjectId) -> Option<ProjectLine> {
        if let Some(p) = self.project(id) { 
            // Under a law on the working day it takes more hands for the same hours.
            return Some(of_project(night, p, cost::day_hours_on(night.givens, custom, p.town)));
        }
        if let Some(a) = self.past.get(&id) { return Some(a.line()); }
        if let Some(c) = self.companies.iter().find(|c| c.id == id) { return Some(of_company(c)); }
        self.menders.iter().find(|m| m.id == id).map(of_menders)
    }
}

/// The line of number 0, and of anything that left no trace.
fn blank() -> ProjectLine {
    ProjectLine {
        key: key_of("building"),
        for_whom: Party::Nobody,
        town: TownId(0),
        what: ProjectWhat::Net { build: BuildId(0), km: 0.0, streets: Vec::new() },
        site: None,
        since: Day::FIRST,
        risen: None,
        ready: Day::FIRST,
        share_done: 1.0,
        bill: Coin::NONE,
        spent: Coin::NONE,
        a_year: ByYear::NONE,
        hands: 0.0,
        state: ProjectState::Finished,
    }
}

fn of_project(night: &Night, p: &Project, day_h: f64) -> ProjectLine {
    let hours: f64 = p.jobs.hours();
    // Nobody can say when a court is done or a lender found; a plan is taken to need a
    // quarter of a year before its first spade.
    let waits = if matches!(p.phase, Phase::Rising | Phase::Ending(_)) { 0.0 } else { 13.0 };
    ProjectLine {
        key: p.key,
        for_whom: p.plan.for_whom,
        town: p.town,
        what: p.plan.what.clone(),
        site: p.site(),
        since: p.since,
        // On the evening on which its ground is there nobody has begun yet, and this is the last that the board hears of it until something has been built.
        risen: p.risen.or((p.phase == Phase::Rising).then_some(night.day + 1)),
        ready: night.day + ((p.weeks_left() + waits) * 7.0) as i32,
        share_done: p.share_done() as f32,
        bill: Coin::from_f64(p.bill),
        spent: p.spent,
        a_year: p.plan.a_year,
        hands: (hours / day_h.max(1.0)) as f32,
        state: p.state(),
    }
}

fn of_company(c: &Company) -> ProjectLine {
    ProjectLine {
        key: c.key,
        for_whom: c.party(),
        town: c.town,
        what: c.first.clone(),
        site: None,
        since: c.since,
        risen: None,
        ready: c.since,
        // A company that still looks for its coin is a line that is only planned.
        share_done: if c.standing == Standing::Raising { 0.0 } else { 1.0 },
        bill: Coin::from_f64(c.laid_out.max(c.next.as_ref().map_or(0.0, |l| l.cost))),
        spent: Coin::from_f64(c.laid_out),
        a_year: ByYear::NONE,
        hands: 0.0,
        state: match c.standing {
            Standing::Raising => ProjectState::Waiting,
            Standing::Running => ProjectState::Finished,
            Standing::Folded => ProjectState::GivenUp,
        },
    }
}

fn of_menders(m: &Menders) -> ProjectLine {
    ProjectLine { key: m.key, for_whom: Party::Project(m.id), town: m.town, since: m.since, bill: Coin::from_f64(m.a_year), ..blank() }
}
