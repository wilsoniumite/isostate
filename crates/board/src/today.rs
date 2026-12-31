//! The sheet of the day: what follows from last night's board and is asked for thousands of times before the next one is written.
//!
//! The world makes it every night when everybody has posted ([`Board::look_over`]), and again when a game is taken up. Nothing on it is a figure of
//! its own: throw it away, make it again, and the same comes out. So it is not kept with a game, and nobody but the world writes here.
//! **Whoever finds himself going through a whole page of the board for each of his questions looks here first, and lays here what is missing.**
//! What hangs from the ground of this very hour has no place here, since people dig and build all day.

use crate::hearing::Hearing;
use crate::pages::{Board, GroupLine, LIVINGS, LivesOn, ProjectLine, ProjectState, TractLine};
use base::*;
use land::Land;
use std::borrow::Cow;
use std::sync::Arc;

#[derive(Clone, Debug, Default)]
pub struct Today {
    /// The night whose board this follows from. None: nobody has made it yet.
    of: Option<Day>,
    /// The weekday on which each ware meets in each town, for [`crate::Look::market_day`], which draws it itself where there is no row yet. It follows from
    /// their names and never changes. The world adds a row for each new town.
    pub weekdays: Vec<Vec<u8>>,
    /// The households that are still there and the plans that are not over, by their numbers. A row never leaves its list, and after a hundred years there
    /// are eighty of the dead for each of the living: whoever wants the living goes by this ([`Board::groups_alive`], [`Board::projects_alive`]).
    groups: Vec<GroupId>,
    projects: Vec<ProjectId>,
    /// How far each of the two lists had been read.
    seen: [usize; 2],
    /// The households of each town, in the order of their numbers.
    groups_in: Vec<Vec<GroupId>>,
    /// The pieces of land that sell in each town, in the order of their numbers.
    tracts_in: Vec<Vec<TractId>>,
    beds: Vec<BedLeft>,
    news: News,
}

/// Where a bed of ore lies in which something is left and of which somebody has heard: its middle, and how far it reaches from there. Four beds in five are heaps
/// of rubbish that have long been gone through. By last night: whoever goes to one looks what is left there now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BedLeft { pub bed: BedId, pub middle: Spot, pub round_m: f64 }

impl BedLeft {
    /// How far it is from a spot to the circle round the bed. Below nought it lies in it.
    pub fn off_m(&self, at: Spot) -> f64 { self.middle.far(at) - self.round_m }

    fn all(board: &Board, land: &Land) -> Vec<BedLeft> {
        let is_there = |(id, line): &(BedId, &crate::LodeLine)| line.found.is_some() && land.beds.get(*id).is_some_and(|l| l.left.iter().any(|a| a.is_some()));
        let lies = |bed: BedId| {
            let edge = &land.beds[bed].edge;
            let middle = edge.middle();
            BedLeft { bed, middle, round_m: edge.0.iter().map(|c| c.far(middle)).fold(0.0, f64::max) }
        };
        board.lodes.iter().filter(is_there).map(|(id, _)| lies(id)).collect()
    }
}

/// How many days old news from one town is when it is heard in another, for every two towns and each way of living. Merchants ask it for every gap between two
/// markets, and two in three pairs of towns hear of each other only by way of others.
#[derive(Clone, Debug, Default)]
struct News {
    /// The evening on which it was made. Who hears whom is written early in it (`knowing`), and whoever writes his pages after that asks here already.
    of: Option<Day>,
    /// One row for each town that hears, a place in it for each that is heard of. Infinite: no news comes.
    days: Vec<[f32; LIVINGS.len()]>,
    towns: usize,
    oldest: f64,
}

const NO_NEWS: [f32; LIVINGS.len()] = [f32::INFINITY; LIVINGS.len()];

impl News {
    fn of(day: Day, hearing: &Hearing, towns: usize) -> News {
        let mut days = vec![NO_NEWS; towns * towns];
        for (here, row) in days.chunks_exact_mut(towns.max(1)).enumerate() { hearing.news_in(TownId::new(here), row); }
        News { of: Some(day), days, towns, oldest: hearing.oldest() }
    }

    fn takes(&self, today: Day, here: TownId, there: TownId) -> Option<[f32; LIVINGS.len()]> {
        let known = self.of == Some(today) && here.index() < self.towns && there.index() < self.towns;
        known.then(|| self.days[here.index() * self.towns + there.index()])
    }
}

impl Hearing {
    /// How many days old news from each town is when somebody hears it here, by way of living. Of a town of which he does not hear himself he is told by those
    /// between, who had it from whoever hears of it first.
    fn news_in(&self, here: TownId, row: &mut [[f32; LIVINGS.len()]]) {
        let Some(line) = self.towns.get(here) else { return };
        for ear in &line.from {
            for on in self.towns.get(ear.town).iter().flat_map(|next| &next.from) {
                let Some(takes) = row.get_mut(on.town.index()) else { continue };
                let first = on.days.iter().copied().fold(f32::INFINITY, f32::min);
                for (t, own) in takes.iter_mut().zip(ear.days) { *t = t.min(own + first); }
            }
        }
        // What he hears of himself he does not wait to be told.
        for ear in &line.from { if let Some(takes) = row.get_mut(ear.town.index()) { *takes = ear.days; } }
        if let Some(own) = row.get_mut(here.index()) { *own = [0.0; LIVINGS.len()]; }
    }
}

impl Board {
    /// Makes the sheet for tomorrow, when all pages are written.
    pub fn look_over(&mut self, land: &Land) {
        let mut today = Arc::unwrap_or_clone(std::mem::take(&mut self.today));
        today.strike_out(self);
        if today.news.of != Some(self.day) || today.news.towns != self.towns.len() { today.news = News::of(self.day, &self.hearing, self.towns.len()); }
        today.beds = BedLeft::all(self, land);
        today.of = Some(self.day);
        self.today = Arc::new(today);
    }

    /// How old news is, as soon as tonight's page on who hears whom is written: whoever writes his own after that asks it for every good and every two towns.
    pub fn look_who_hears(&mut self) {
        let news = News::of(self.day, &self.hearing, self.towns.len());
        Arc::make_mut(&mut self.today).news = news;
    }

    /// Once a month what lies in the heaps is laid out anew when the board is written already.
    pub fn look_at_beds(&mut self, land: &Land) {
        let beds = BedLeft::all(self, land);
        Arc::make_mut(&mut self.today).beds = beds;
    }

    /// The same for a board on which some of the gone have come back: that of an earlier day, put together from a later one.
    pub fn look_over_again(&mut self, land: &Land) {
        self.today = Arc::new(Today { weekdays: self.today.weekdays.clone(), ..Today::default() });
        self.look_over(land);
    }

    /// Does the sheet say what the pages say? Not while they are being written.
    fn is_looked_over(&self) -> bool { self.today.of == Some(self.day) && self.today.news.towns == self.towns.len() }

    /// Who has a household now that is no more, as far as anybody has written down: a group moves in with another, and that one with a third.
    pub fn heir_of(&self, group: GroupId) -> Option<GroupId> {
        let next = |id: GroupId| self.groups.get(id).and_then(|g| g.heir);
        let mut heir = next(group)?;
        while let Some(then) = next(heir) { heir = then; }
        Some(heir)
    }

    /// Has somebody sent for a thing to another town, and it has not come yet?
    pub fn has_sent_for(&self, who: Party, good: GoodId) -> bool { self.orders.binary_search_by_key(&(who, good), |o| (o.who, o.good)).is_ok() }

    /// How many days old news from a town is when somebody of this living hears it here. None where no news comes at all.
    pub fn news_takes(&self, here: TownId, lives: LivesOn, there: TownId) -> Option<f64> {
        if here == there { return Some(0.0); }
        let towns = self.towns.len();
        if here.index() >= towns || there.index() >= towns { return None; }
        let days = self.today.news.takes(self.day, here, there).unwrap_or_else(|| {
            let mut row = vec![NO_NEWS; towns];
            self.hearing.news_in(here, &mut row);
            row[there.index()]
        });
        Some(days[lives as usize] as f64).filter(|d| d.is_finite())
    }

    /// The oldest news that still comes to anybody, in days.
    pub fn oldest_news(&self) -> f64 { if self.today.news.of == Some(self.day) { self.today.news.oldest } else { self.hearing.oldest() } }

    /// In the order of their numbers, like the whole list. What came since last night is looked for in
    /// the list itself.
    pub fn groups_alive(&self) -> impl Iterator<Item = (GroupId, &GroupLine)> + '_ {
        let new = (self.today.seen[0]..self.groups.len()).map(GroupId::new);
        self.today.groups.iter().copied().chain(new).map(|id| (id, &self.groups[id])).filter(|(_, g)| g.gone.is_none())
    }
    /// The households of one town, in the order of their numbers.
    pub fn groups_in(&self, town: TownId) -> impl Iterator<Item = (GroupId, &GroupLine)> + '_ {
        // While the board is being written somebody may have moved.
        let done = self.is_looked_over();
        let list = if done { self.today.groups_in.get(town.index()) } else { Some(&self.today.groups) };
        let new = (if done { self.groups.len() } else { self.today.seen[0] }..self.groups.len()).map(GroupId::new);
        list.into_iter().flatten().copied().chain(new).map(|id| (id, &self.groups[id])).filter(move |(_, g)| g.town == town && g.gone.is_none())
    }
    /// The pieces of land that sell in a town, in the order of their numbers.
    pub fn tracts_in(&self, town: TownId) -> impl Iterator<Item = (TractId, &TractLine)> + '_ {
        let done = self.is_looked_over();
        let known = if done { self.today.tracts_in.get(town.index()) } else { None };
        let all = (0..if done { 0 } else { self.tracts.len() }).map(TractId::new);
        known.into_iter().flatten().copied().chain(all).map(|id| (id, &self.tracts[id])).filter(move |(_, t)| t.market == Some(town))
    }
    /// The beds of ore that still hold something and of which somebody has heard, in the order of their numbers.
    pub fn beds_left(&self, land: &Land) -> Cow<'_, [BedLeft]> { if self.is_looked_over() { Cow::Borrowed(&self.today.beds) } else { Cow::Owned(BedLeft::all(self, land)) } }
    pub fn projects_alive(&self) -> impl Iterator<Item = (ProjectId, &ProjectLine)> + '_ {
        let new = (self.today.seen[1]..self.projects.len()).map(ProjectId::new);
        self.today.projects.iter().copied().chain(new).map(|id| (id, &self.projects[id])).filter(|(_, p)| !p.is_over())
    }
}

impl Today {
    /// Strikes out whoever has gone and adds whoever has come. Nobody comes back but a company: it is entered as what it has built itself, rests when a line is
    /// finished, and looks for partners again for the next one. So it stays on the list until it is given up.
    fn strike_out(&mut self, board: &Board) {
        let is_there = |id: &GroupId| board.groups[*id].gone.is_none();
        self.groups.retain(is_there);
        self.groups.extend((self.seen[0]..board.groups.len()).map(GroupId::new).filter(is_there));
        let stands = |id: &ProjectId| { let p = &board.projects[*id]; !p.is_over() || p.state == ProjectState::Finished && p.for_whom == Party::Project(*id) };
        self.projects.retain(stands);
        self.projects.extend((self.seen[1]..board.projects.len()).map(ProjectId::new).filter(stands));
        self.seen = [board.groups.len(), board.projects.len()];
        self.groups_in.resize(board.towns.len(), Vec::new());
        self.groups_in.iter_mut().for_each(Vec::clear);
        for id in &self.groups { if let Some(here) = self.groups_in.get_mut(board.groups[*id].town.index()) { here.push(*id); } }
        self.tracts_in.resize(board.towns.len(), Vec::new());
        self.tracts_in.iter_mut().for_each(Vec::clear);
        for (id, t) in board.tracts.iter() { if let Some(here) = t.market.and_then(|m| self.tracts_in.get_mut(m.index())) { here.push(id); } }
    }
}

#[cfg(test)]
mod tests {
    use crate::{Board, ProjectLine, ProjectState, ProjectWhat};
    use base::*;
    use land::Land;

    /// The first is a company that lays a line and then looks for partners for a second one; the second a house that is built once.
    #[test]
    fn a_company_that_looks_for_partners_again_is_on_the_list() {
        let (mut board, land) = (Board::default(), Land::default());
        let line = |for_whom: Party| ProjectLine { key: Key(0), for_whom, town: TownId(0), what: ProjectWhat::Bore { at: Spot::default(), deep_m: 1.0 }, site: None, since: Day(0), risen: None, ready: Day(0), share_done: 0.0, bill: Coin::NONE, spent: Coin::NONE, a_year: ByYear::NONE, hands: 0.0, state: ProjectState::Waiting };
        for for_whom in [Party::Project(ProjectId(0)), Party::State] { board.projects.add(line(for_whom)); }
        for (state, alive) in [(ProjectState::Waiting, 2), (ProjectState::Finished, 0), (ProjectState::Waiting, 1), (ProjectState::GivenUp, 0)] {
            board.projects[ProjectId(0)].state = state;
            if state != ProjectState::Waiting { board.projects[ProjectId(1)].state = ProjectState::Finished; }
            board.day = board.day + 1;
            board.look_over(&land);
            assert_eq!(board.projects_alive().count(), alive, "{state:?}");
        }
    }
}
