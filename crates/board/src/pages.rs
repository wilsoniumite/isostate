//! The pages of the board. Each says which part writes it; all may read it.
//!
//! What passes in a time says by its type in which ([`base::rate`]): what was sold, made and paid by the month, which is what went by in the
//! last month, gliding, so that no figure jumps when a month turns; what somebody earns and owes by the year.

use base::*;
use books::Why;
use facts::{RoomKind, Task, Ware};
use market::Seen;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use ways::{Detours, Rates, Route, RoutesFrom};

/// What the people of a country hold their lives against: their own ordinary life, and not that of the country of which their tastes
/// were read. It is found when the country is laid out and nothing moves it afterwards, so that more to buy and dearer bread
/// lengthen the year of work, plenty shortens it, and whoever comes to live better marries sooner.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Measure {
    /// By the world, with the plan of the first day: what an hour's pay of common work is worth to those who live by their work, beside what it was worth in the year of the opening
    /// to those of whom rest and housework were read.
    pub hour: f64,
    /// By `people`: bare livings that an ordinary home has, which is what couples have here in the first year, the middle one of them by ratio.
    /// While that year lasts it is the mean of the days so far. Nought before the first of them.
    pub home: f64,
}
impl Default for Measure { fn default() -> Measure { Measure { hour: 1.0, home: 0.0 } } }

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Board {
    /// The night it was written.
    pub day: Day,
    /// What life is held against in this country.
    pub measure: Measure,
    /// By `towns`.
    pub towns: Table<TownId, TownLine>,
    pub villages: Table<VillageId, VillageLine>,
    /// Of which village each street is a lane. None: it is one of a town's own.
    pub lane_of: Table<StreetId, Option<VillageId>>,
    /// The village or the town whose fields each piece of land are: the town of which streets run there, or the nearest, if it lies no further than one village from the next. They sell where it
    /// sells, for those who work them live there. None: a farm that lies by itself, or no farm at all.
    pub belongs: Arc<Table<TractId, Option<VillageId>>>,
    /// By the world, from the market meetings: every ware in every town.
    pub wares: Cross<TownId, WareId, WareLine>,
    /// By `cost`, each town once a week.
    pub costs: Cross<TownId, GoodId, CostLine>,
    /// By `knowing`.
    pub known: Cross<TownId, IdeaId, Known>,
    /// Of whom each town hears, how much and how late.
    pub hearing: crate::Hearing,
    /// Who takes up what is known, and why the rest do not: town by town, in the order of the ideas
    /// and then of [`Users`]. By whoever has the users: `works`, `fields`, `people`, and `knowing` for
    /// what everybody has about them.
    pub uses: Table<TownId, Vec<UseLine>>,
    /// Machines that would pay those in a town who have not got them yet, most of whom have never
    /// thought of one. Whoever thinks of making such a thing where nobody sells it reads this. By
    /// `works` and `fields`.
    pub would_have: Table<TownId, Vec<WouldHave>>,
    pub lodes: Table<BedId, LodeLine>,
    /// By `people`.
    pub groups: Table<GroupId, GroupLine>,
    pub living: Table<TownId, LivingLine>,
    /// What the homes of each town would give for things that they cannot have yet, or that
    /// would be of no use to them: a lamp where there is no current. In the order of the goods.
    pub wishes: Table<TownId, Vec<WishLine>>,
    /// How much dearer a living has become in a year, on the mean of a good many years: 0.01 is one in a hundred, and
    /// below nought it has become cheaper. The one figure for how coin loses or gains, by which everybody reckons who
    /// lends or borrows (`cost::in_coin`).
    pub dearer: f32,
    /// By `works`.
    pub works: Table<WorksId, WorksLine>,
    pub firms: Table<FirmId, FirmLine>,
    /// The power in each stretch of river that mills stand on, and how much of it is taken.
    pub mills: Table<ReachId, MillLine>,
    /// Where the villages of each town dig for themselves, by town, then by bed.
    pub commons: Vec<CommonLine>,
    /// By `building`: what is rising, and what is only planned. Founders read it, so
    /// that five of them do not answer one shortage.
    pub projects: Table<ProjectId, ProjectLine>,
    /// Rows of houses that were given up half built, by street. By `building`.
    pub half_built: Vec<HalfLine>,
    /// What people tell of the lines, mines and large works that were built or given up in the last
    /// years: how many times its bill one came to. By `building`, in the order of the sorts.
    pub came_to: Vec<CameTo>,
    /// What lies in the streets: gas, current, telephone lines, water, drains.
    pub nets: Vec<NetLine>,
    /// Rails in the streets, with people on them.
    pub trams: Vec<TramLine>,
    /// The same for buses, on the roads of a town: each road on which they run.
    pub buses: Vec<TramLine>,
    /// By `fields`.
    pub tracts: Table<TractId, TractLine>,
    /// What is being done on the land today, and what the farms of each town have in their yards.
    /// For the picture.
    pub afield: Table<TractId, crate::AfieldLine>,
    pub yards: Table<TownId, crate::YardLine>,
    /// What each group holds of its town's fields, by [`GroupId`]. Whoever is not on it holds
    /// nothing.
    pub holdings: Vec<HoldLine>,
    /// Hands on the farms who have a part of their wage in corn, by [`DealId`]: pounds an hour that
    /// come on top of what the promise says.
    pub board_wages: Vec<(DealId, f32)>,
    /// And those in small shops who live with their master and eat at his table ([`OwnShop::boards`]): pounds an hour that this is worth to them, and which part of
    /// them do. By `works`.
    pub at_table: Vec<(DealId, f32, f32)>,
    /// By town and trade: small shops that have masters, and boys who are bound to them. Sorted. By `works`.
    pub crafts: Vec<CraftLine>,
    /// By town, what everybody there knows of a thing that comes off the land. By `fields`, sorted by good.
    pub off_land: Table<TownId, Vec<OffLand>>,
    /// What it takes in each town to begin on a farm that somebody works already, and what comes of it. By `fields`, once a week.
    pub to_farm: Table<TownId, ToFarm>,
    /// Cubic metres a second that ditches take out of each stretch of river, there and above.
    /// By [`ReachId`].
    pub ditches: Vec<f32>,
    /// Centimetres of ice on each stretch of river. By [`ReachId`], by `fields`.
    pub ice: Vec<f32>,
    /// Cubic metres a second that each stretch of river carries today. By [`ReachId`], by `fields`.
    pub carries: Vec<f32>,
    /// Rivers that stand over their banks, and those that did until this week. By `fields`.
    pub floods: Vec<FloodLine>,
    /// Villages with a well of their own, in the order of their ids. By `building`; None until it has looked.
    pub wells: Option<Vec<VillageId>>,
    /// Walls along rivers, and lakes that keep water for the fields below, by `building`.
    pub walls: Vec<WallLine>,
    pub dams: Vec<DamLine>,
    /// Lakes that a town has for its water works, and cubic metres in each. By `building`.
    pub town_lakes: Vec<(TownId, f32)>,
    /// What towns would have built and have no coin for. By `building`.
    pub town_works: Vec<TownWork>,
    /// What went between each two towns in the last year. By `building`.
    pub goes_between: Vec<GoesBetween>,
    /// What farmers would lead to their fields if the river had it in summer. By `fields`.
    pub thirst: Vec<ThirstLine>,
    /// By `trade`.
    pub rates: Rates,
    /// How one goes from town to town in the mean of a usual year: for whoever builds, moves or plans.
    /// Whoever sends something today, or wants to see it on its way, asks [`Board::load_goes`].
    pub routes: Table<TownId, Arc<RoutesFrom>>,
    /// And where ice or low water make it another way today, or a dearer one.
    pub detours: Table<TownId, Arc<Detours>>,
    /// What comes to a town by water and will not for some weeks of a usual year. By town and good.
    pub ahead: Vec<AheadLine>,
    /// The two nearest markets of every tract. Swept afresh now and then; each farm reads
    /// it on its own day.
    pub reach: Arc<Table<TractId, ways::Reaching>>,
    /// Who lives out in the country, tract by tract, as they were counted by their beds: those in the lanes of a village and those
    /// out there without a roof where the village lies, and those on the farms where their houses stand; first those who live from the fields, with the
    /// smiths and weavers of the villages among them, and then those who live from a pit or a works
    /// that stands there. All tracts of a town together are its [`TownLine::country`]. How many hands its fields ask for is another question
    /// ([`TractLine::hands`]). By `towns`.
    pub live: Table<TractId, [f32; 2]>,
    /// What a family could put up with its own hands on the land of each town, where its people hold
    /// ground and houses are lacking, the best first; and the houses that stand on its farms. By `towns`.
    pub cabins: Table<TownId, Vec<CabinLine>>,
    pub farm_homes: Table<TownId, FarmHomes>,
    /// Rooms and houses in streets and lanes in which the group that owns them lives itself, and those of the rooms that are in the streets; and what
    /// landlords would sell. By `towns`.
    pub at_home: Table<GroupId, [f32; 3]>,
    pub houses_for_sale: Table<TownId, Vec<HouseLine>>,
    /// What went from town to town this month, sorted by good, then from, then to.
    pub flows: Vec<Flow>,
    /// Who went from town to town, on his feet or in a seat, sorted by from, then to. By `trade`.
    pub travels: Vec<Travel>,
    /// Who carries between each town and its villages, and for how much.
    pub carters: Table<TownId, CarterLine>,
    /// Whoever buys or sells on trust, in the order of their names: works by `works`, merchants by `trade`, the farms of a town by
    /// `fields`, and families, who only buy so, by `people`.
    pub trust: Vec<(Party, TrustLine)>,
    /// What was sent for to other towns and has not come yet, in the order of who sent for it, and of the goods.
    pub orders: Vec<crate::Order>,
    /// By `banks`.
    pub banks: Table<BankId, BankLine>,
    /// By `state`.
    pub laws: Table<LawId, LawLine>,
    pub treasury: TreasuryLine,
    pub councils: Table<TownId, CouncilLine>,
    /// Whose all the coin is and how much of it lies still, counted once a week by the world.
    pub lies: CoinLies,
    /// Whoever has ended and has no line of his own that says so, and the day on which he did: merchant houses and carriers by `trade`, companies and menders' yards
    /// by `building`, councils of towns that can pay for none any more by `state`. Sorted. [`Board::gone_since`] is asked, and not this.
    pub over: Vec<(Party, Day)>,
    /// The menders' yards of the towns, among the projects, in the order of their numbers. By `building`.
    pub menders: Vec<ProjectId>,
    /// By `knowing` and `state`: what ideas and laws change that is no way of making.
    pub effects: Effects,
    /// Sums of coin by who paid whom and why, by the world, from the books.
    pub paid: Vec<PaidLine>,
    /// What one measure of each good leaves behind when it is worn out, as things are made with
    /// what anybody here knows; and how many ideas that was reckoned with. By the world.
    pub leaves: Arc<Table<GoodId, Vec<(GoodId, f64)>>>,
    pub leaves_by: u32,
    /// And what everything is made of ([`facts::Stuffs`]), by the same. By the world.
    pub stuffs: Arc<facts::Stuffs>,
    /// Where the country's matter is, once a month. By the world.
    pub matter: MatterPage,
    /// What follows from all these pages and is asked for all day ([`crate::Today`]). It is made afresh every night and not kept with a game. By the world.
    #[serde(skip)]
    pub today: Arc<crate::Today>,
}

impl ProjectLine {
    pub fn is_over(&self) -> bool { matches!(self.state, ProjectState::Finished | ProjectState::GivenUp) }
}

/// Today's way where it is another than the usual one.
fn goes<'a>(usual: Option<&'a Table<TownId, Option<Route>>>, today: Option<&'a [(TownId, Option<Route>)]>, to: TownId) -> Option<&'a Route> {
    if let Some(today) = today && let Ok(i) = today.binary_search_by_key(&to, |t| t.0) { return today[i].1.as_ref(); }
    usual?.get(to)?.as_ref()
}

impl Board {
    /// What somebody is known by for good, for asking their luck.
    ///
    /// Numbers are given in the order in which things begin, so one more works founded in one
    /// history moves the numbers of all that begin after it there. Their keys stay the same, and
    /// two histories part no faster than what parted them.
    pub fn key_of(&self, party: Party) -> Key {
        let known = match party {
            Party::Group(id) => self.groups.get(id).map(|g| g.key),
            Party::Works(id) => self.works.get(id).map(|w| w.key),
            Party::Firm(id) => self.firms.get(id).map(|f| f.key),
            Party::Bank(id) => self.banks.get(id).map(|b| b.key),
            Party::Project(id) => self.projects.get(id).map(|p| p.key),
            // A town's farms and its council go by the town, each under a number of its own.
            Party::Farms(town) => self.towns.get(town).map(|t| t.key.and(1)),
            Party::Council(town) => self.towns.get(town).map(|t| t.key.and(2)),
            Party::Merchant(_) | Party::State | Party::Hand | Party::Nobody => None,
        };
        // Merchants have no page, and whoever began today has no line yet, or an empty one.
        known.filter(|key| *key != Key::default()).unwrap_or_else(|| books::key_of_party(party))
    }

    /// What somebody is like who has it written on his line: a family, for whoever founds, lets or bores in its name.
    pub fn temper(&self, who: Party) -> Option<judging::Temper> {
        let Party::Group(id) = who else { return None };
        // A line that nobody has written yet has no name on it either.
        self.groups.get(id).filter(|g| g.key != Key::default()).map(|g| g.temper)
    }
    /// How a load goes from town to town today. None where nobody can go until the thaw.
    pub fn load_goes(&self, from: TownId, to: TownId) -> Option<&Route> { goes(self.routes.get(from).map(|r| &r.loads), self.detours.get(from).map(|d| &d.loads[..]), to) }
    /// How a traveller does.
    pub fn person_goes(&self, from: TownId, to: TownId) -> Option<&Route> { goes(self.routes.get(from).map(|r| &r.people), self.detours.get(from).map(|d| &d.people[..]), to) }
    /// What will be dear to bring to a town by water soon.
    pub fn dear_ahead(&self, town: TownId, good: GoodId) -> Option<&AheadLine> { self.ahead.binary_search_by_key(&(town, good), |l| (l.town, l.good)).ok().map(|i| &self.ahead[i]) }

    /// What somebody gives for all of a good that is brought to him in this town, today and always: the mint for silver.
    pub fn mints(&self, town: TownId, good: GoodId) -> Option<Price> {
        self.treasury.mint.filter(|m| m.0 == good && self.treasury.seat == Some(town)).map(|m| m.1)
    }
    pub fn seen(&self, town: TownId, ware: WareId) -> Seen { self.wares[(town, ware)].seen() }
    pub fn price(&self, town: TownId, ware: WareId) -> Option<Price> { self.wares[(town, ware)].price }
    /// The same over the last month: what every page shows ([`WareLine::went_for`]).
    pub fn went_for(&self, town: TownId, ware: WareId) -> Option<Price> { self.wares[(town, ware)].went_for() }
    /// The market of the village to which a piece of land belongs ([`Board::belongs`]): the one that is held there, or the one where it sells.
    pub fn sells_with(&self, tract: TractId) -> Option<TownId> {
        let v = self.villages.get((*self.belongs.get(tract)?)?)?;
        v.market.or(v.town).filter(|t| self.towns.get(*t).is_some_and(|t| t.gone.is_none()))
    }
    /// The piece of land that is asked where this one sells: that on which its village lies, or itself.
    pub fn asked_for(&self, tract: TractId) -> TractId { self.belongs.get(tract).copied().flatten().and_then(|v| self.villages.get(v)).map_or(tract, |v| v.tract) }
    /// As what the rooms of a street are let to live in: those of the town itself as one ware, and those in the lanes of its villages as another
    /// with a rent of its own. Whoever says what a house brings or is worth asks for this one.
    pub fn rooms_of(&self, street: StreetId) -> RoomKind { if self.lane_of.get(street).copied().flatten().is_some() { RoomKind::Lane } else { RoomKind::Home } }
    /// Pounds that a room is let for in the streets of a town and in the lanes on its land, by the price that is read off the line of each.
    /// Where nobody lets any in one of the two it is as in the other.
    pub fn rents(&self, facts: &facts::Catalogue, town: TownId, read: impl Fn(&WareLine) -> Option<Price>) -> Option<[ByMonth<f64>; 2]> {
        // Of a town that was founded today nobody has written down anything yet.
        if town.index() >= self.wares.rows() { return None; }
        let [streets, lanes] = [RoomKind::Home, RoomKind::Lane].map(|k| read(&self.wares[(town, facts.ware(Ware::Room(k)))]).filter(|p| p.0 > 0).map(|p| ByMonth::of(p.to_f64())));
        Some([streets.or(lanes)?, lanes.or(streets)?])
    }
    /// The same for the usual room of the two, by how many somebody lives in.
    pub fn rent(&self, facts: &facts::Catalogue, town: TownId, read: impl Fn(&WareLine) -> Option<Price>) -> Option<ByMonth<f64>> {
        let [streets, lanes] = self.rents(facts, town, read)?;
        let [a, b] = self.towns.get(town).map_or([0.0; 2], |t| t.lived_in());
        Some(if a + b > 0.0 { (streets * a + lanes * b) / (a + b) } else { streets })
    }
    /// Pounds an hour that somebody has in corn beside the coin of a job.
    pub fn in_corn(&self, job: DealId) -> f64 { self.board_wages.binary_search_by_key(&job, |b| b.0).map_or(0.0, |n| self.board_wages[n].1 as f64) }
    /// The small shops of a town, craft by craft.
    pub fn crafts_of(&self, town: TownId) -> &[CraftLine] {
        let from = self.crafts.partition_point(|c| c.town < town);
        let many = self.crafts[from..].partition_point(|c| c.town == town);
        &self.crafts[from..from + many]
    }
    /// Pounds an hour that somebody has in bed and board at his master's beside the coin of a job, and which part of those who hold it live there.
    pub fn at_table(&self, job: DealId) -> (f64, f64) { self.at_table.binary_search_by_key(&job, |b| b.0).map_or((0.0, 0.0), |n| (self.at_table[n].1 as f64, self.at_table[n].2 as f64)) }
    /// The ground of its own that a group lives from, if it has any.
    pub fn holds(&self, group: GroupId) -> Option<&HoldLine> { self.holdings.binary_search_by_key(&group, |h| h.group).ok().map(|n| &self.holdings[n]) }
    /// Of a town that was founded today nobody has written down anything yet.
    pub fn knows(&self, town: TownId, idea: IdeaId) -> bool { town.index() < self.known.rows() && self.known[(town, idea)].skill > 0.0 }
    /// Who uses an idea in a town and who could, one line for each kind of user.
    pub fn uses_of(&self, town: TownId, idea: IdeaId) -> &[UseLine] {
        let Some(lines) = self.uses.get(town) else { return &[] };
        let from = lines.partition_point(|l| l.idea < idea);
        let to = lines.partition_point(|l| l.idea <= idea);
        &lines[from..to]
    }
    /// Of the work here that could be done by an idea, the share that is, for whoever shows it. None where nobody has any
    /// such work.
    pub fn used(&self, engines: &Engines, town: TownId, idea: IdeaId) -> Option<f64> {
        let (could, does) = self.uses_of(town, idea).iter().fold((0.0, 0.0), |a, l| (a.0 + l.could(), a.1 + l.does()));
        (could > 0.0).then(|| if engines.runs(town, idea) { does / could } else { 0.0 })
    }
    /// What is left of so much of some goods when it is worn out: scrap, old cloth, waste paper.
    pub fn leavings(&self, worn: impl IntoIterator<Item = (GoodId, f64)>) -> Vec<(GoodId, f64)> {
        let mut out: Vec<(GoodId, f64)> = Vec::new();
        for (good, much) in worn {
            for (left, each) in self.leaves.get(good).map_or(&[][..], |l| l) {
                match out.iter_mut().find(|o| o.0 == *left) {
                    Some(o) => o.1 += much * each,
                    None => out.push((*left, much * each)),
                }
            }
        }
        out
    }
    /// How many times its bill people expect such a thing to come to, by those they have seen. 1 where
    /// nobody has seen any: the first ones are believed.
    pub fn came_to(&self, sort: WorkSort) -> f64 { self.came_to.iter().find(|c| c.sort == sort).map_or(1.0, |c| c.times as f64) }
    /// What homes in a town would have, if they could.
    pub fn wishes(&self, town: TownId) -> &[WishLine] { self.wishes.get(town).map_or(&[], |w| w) }
    /// How much of somebody is out in the country, among the villages of a town's land and not
    /// in its streets: 1 for its farms and for a pit out there, 0 for a merchant, and for people
    /// those of them who sleep in the villages. The small workshops that are counted
    /// together are where those who work in them live. What passes from one who is out there to
    /// another never sees the town.
    pub fn out_there(&self, who: Party, land: &land::Land) -> f64 {
        let lives = |town: TownId, kind: LivesOn| self.towns.get(town).map_or(0.0, |t| t.out[kind as usize] as f64);
        match who {
            Party::Farms(_) => 1.0,
            Party::Group(g) => self.groups.get(g).map_or(0.0, |l| (1.0 - l.inside as f64).clamp(0.0, 1.0)),
            Party::Works(w) => self.works.get(w).map_or(0.0, |w| match w.site.and_then(|s| land.sites.get(s)) {
                Some(s) => self.towns.get(w.town).map_or(0.0, |t| if t.is_out(s.gate) { 1.0 } else { 0.0 }),
                None => lives(w.town, LivesOn::Shopwork),
            }),
            _ => 0.0,
        }
    }
    /// How high the walls are between a river and what lies beside it so many metres along its line, on
    /// its left or on its right.
    pub fn walled(&self, reach: ReachId, along_m: f64, left: bool) -> f32 {
        self.walls.iter().filter(|w| w.reach == reach && w.guards(along_m, left)).map(|w| w.high_m).fold(0.0, f32::max)
    }
    /// What lies in the streets of a town by which one kind of thing comes to its houses, all of
    /// it together. None where nobody has ever laid any.
    pub fn led(&self, town: TownId, build: BuildId) -> Option<Led> {
        let mut out: Option<Led> = None;
        for n in self.nets.iter().filter(|n| n.town == town && n.build == build) {
            let l = out.get_or_insert(Led { reach: [0.0; 2], charge: n.charge, owner: n.owner });
            for (a, b) in l.reach.iter_mut().zip(n.reach) { *a = (*a + b).min(1.0); }
        }
        out
    }
    pub fn villages_alive(&self) -> impl Iterator<Item = (VillageId, &VillageLine)> + '_ {
        self.villages.iter().filter(|(_, v)| v.stands())
    }
    pub fn towns_alive(&self) -> impl Iterator<Item = (TownId, &TownLine)> + '_ {
        self.custom().towns_alive()
    }
    /// By what custom and law people work.
    pub fn custom(&self) -> Custom<'_> { Custom { towns: &self.towns, living: &self.living, effects: &self.effects } }
}

/// What the hours of a year follow from: who lives where, by what custom, and under what law. For whoever asks for them while the board is being written;
/// everybody else gives the board itself (`cost::year_on`, `cost::usual_day`).
#[derive(Clone, Copy)]
pub struct Custom<'a> { pub towns: &'a Table<TownId, TownLine>, pub living: &'a Table<TownId, LivingLine>, pub effects: &'a Effects }
impl<'a> From<&'a Board> for Custom<'a> {
    fn from(board: &'a Board) -> Self { board.custom() }
}
impl<'a> Custom<'a> {
    pub fn towns_alive(self) -> impl Iterator<Item = (TownId, &'a TownLine)> { self.towns.iter().filter(|(_, t)| t.gone.is_none()) }
}

/// What kind of market is held at a place (TOY.md, 1). Whoever trades there need not care.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Market {
    /// A full market, with a council, and a name everybody knows.
    #[default]
    Town,
    /// A small and dear one, where nobody can reach a town: a landing on new land, a mine
    /// beyond the range. It has prices, a merchant and a purse, and no council.
    Post,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TownLine {
    pub key: Key,
    pub name: String,
    pub node: NodeId,
    pub middle: Spot,
    pub founded: Day,
    pub gone: Option<Day>,
    pub why_here: Said,
    pub what: Market,
    /// Those whose rooms are in the town's own streets, and those in the villages on the land
    /// that sells here. Nobody is in both. Councils plan for the first, markets serve both.
    pub people: u32,
    pub country: u32,
    /// Of the people who live in each way, in the order of [`LivesOn`], the share whose rooms
    /// are in those villages.
    pub out: [f32; LIVINGS.len()],
    /// Kilometres by road from its villages to its market, over all who live there, and how
    /// many journeys there they make, all together.
    pub way_km: f32,
    pub journeys: ByYear<f32>,
    /// How many times as far as on foot its people come in an hour, all their ways together ([`About`]), as
    /// `towns` last looked at it. 1 where everybody walks.
    pub reach: f32,
    /// Square kilometres that sell here, and square metres built over in the town itself.
    pub area_km2: f32,
    pub built_m2: i64,
    /// Metres of streets in the town itself, without the lanes of its villages.
    pub streets_m: f32,
    /// Rent of a square metre of ground, in the middle and at the edge.
    pub ground: [ByYear<Price>; 2],
    pub rooms: u32,
    pub rooms_empty: u32,
    /// Of these, the ones in the lanes of its villages.
    pub lane_rooms: u32,
    pub lane_rooms_empty: u32,
    /// Rooms that families have had on a lease for a month and more, and pounds that they pay for all of them together: whoever is behind
    /// with his rent pays none. What one pays who moves in today is the price of a room on the board; what people pay who live here is this.
    pub on_lease: (f32, ByMonth<f32>),
    /// Pounds that a room out there costs its people more than one in the streets beside its rent, in ways to market and to keep warm, less what its garden gives; and the part of
    /// them from which one gets to work in the town and home again in a day.
    pub walk: ByYear<f32>,
    pub near: f32,
    /// Villages on its land in which somebody lives.
    pub villages: u32,
    pub harbour: bool,
    pub seat: bool,
}

impl TownLine {
    /// A post trades like a town and is none: it is not counted, ranked or named among them.
    pub fn is_town(&self) -> bool { self.what == Market::Town }
    /// Is a spot so far from its last houses that whoever works there lives there too?
    /// Half an hour's walk is far for every morning, and with a bicycle or a tram it is not.
    pub fn is_out(&self, at: Spot) -> bool { at.far(self.middle) > goes_to_work_m(self.reach as f64) + maths::sqrt(self.built_m2.max(0) as f64) }
    /// Rooms in its streets and in the lanes on its land in which somebody lives.
    pub fn lived_in(&self) -> [f64; 2] {
        let lanes = self.lane_rooms.saturating_sub(self.lane_rooms_empty) as f64;
        [(self.rooms.saturating_sub(self.rooms_empty) as f64 - lanes).max(0.0), lanes]
    }
    /// Everybody who belongs to it, in the town and on its land.
    pub fn everybody(&self) -> u32 { self.people + self.country }
    /// Of what is made or dug out there for sale, the part that goes to the market place. The
    /// villages have their share of what people want for themselves from the gate or the pit; what
    /// others work up goes to the town, where they are (treaty 59).
    pub fn sent_in(&self, good: &facts::Good) -> f64 { if good.serves.is_empty() { 1.0 } else { 1.0 - self.country as f64 / self.everybody().max(1) as f64 } }
}

/// Metres beyond the last houses from which hands still come home at night, where people come so many
/// times as far in an hour as on foot.
pub fn goes_to_work_m(reach: f64) -> f64 { 2500.0 * reach.max(1.0) }

/// A place on a town's land where people live together. It has a name, lanes and perhaps a
/// church, and no prices of its own: it trades at the town's, less or more by the carriage. A
/// town comes about only by giving a village a market, and stands on this list too.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct VillageLine {
    pub key: Key,
    pub name: String,
    pub at: Spot,
    /// The tract it lies in, and the town where that sells.
    pub tract: TractId,
    pub town: Option<TownId>,
    /// The market that is held here. It is a town or a post then, and no village.
    pub market: Option<TownId>,
    /// Those who live in its lanes. While a market is held here they are the town's.
    pub people: u32,
    /// Those who live in houses of their own on the farms round it, and those on that land who have no
    /// roof at all.
    pub on_farms: u32,
    pub roofless: u32,
    pub began: Day,
    pub gone: Option<Day>,
    /// What a market here would save everybody round about, and what it would take to
    /// keep one, in hours of common work, when it was last asked. Nought before that.
    pub saves: ByYear<f32>,
    pub keep: ByYear<f32>,
}

impl VillageLine {
    /// Is it a village today, neither a market nor a ruin?
    pub fn stands(&self) -> bool { self.gone.is_none() && self.market.is_none() }
    /// All who belong to it: in its lanes, on the farms round it, and those out there without a roof.
    pub fn everybody(&self) -> u32 { self.people + self.on_farms + self.roofless }
}

/// One ware in one town. The most read line in the game.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct WareLine {
    /// What it cost at the last market. None: nobody sells it here.
    pub price: Option<Price>,
    /// Of that, what goes to whoever owns the wire or the pipe by which it comes, and not to its seller ([`WareLine::gets`]). Nought for all that is carried.
    pub toll: Price,
    /// What it goes for these weeks, every market of the last month weighed by what was sold there; and
    /// where less was sold in it than is usual, or than one whole thing or one hand for a month (`cost::a_whole_one`, `cost::a_whole_hand`), the slow price for the rest. So a crumb at a mad
    /// price says next to nothing, and half as much sold at twice the price says half of it. Whoever adds up a cost, a
    /// bill or a plan takes this one. None where nothing has been sold for a month.
    pub going: Option<Price>,
    /// What the last market says to whoever has to guess at the next one: its price, and where less was sold there
    /// than on a usual day, the going price for the rest. None where nobody sold any.
    pub told: Option<Price>,
    /// The mean of three years, and what the market of this week told a year ago.
    pub slow: Option<Price>,
    pub year_ago: Option<Price>,
    /// What it has cost for as long as people remember, told in the money of today (`TREATIES.md`, *A price remembered is told in today's
    /// money*): the mean by ratio of all the years, each of which fades (`judging::REMEMBERS`). Whoever thinks of next year and not of next week goes by this one (`judging::Ahead`).
    pub long: Option<Price>,
    /// How much was sold in all the markets of the last three years that `slow` is made of. None where nobody has sold any yet, and the price is one of the plan,
    /// or was brought along from the town whose ground this one stands on. What a trade is paid is known only where it comes to a hand for a month (`cost::wage`).
    pub lately: Amount,
    pub sold: ByMonth<Amount>,
    /// What was needed in the week of each market, would have been bought at what the thing went for on that day, and was not to be had: by those who use it or sow it, and not by
    /// whoever would only have laid it in or sold it again. For whoever asks whether a thing has run short.
    pub unmet: ByMonth<Amount>,
    /// The same with those who would have laid it in or sold it again: all who stood before bare shelves that day. For whoever asks whether he would get any ([`WareLine::to_be_had`]).
    pub bare: ByMonth<Amount>,
    /// How much more would have been bought at the price `short_at`, beyond what was, by everybody who has the coin: of what is made at what it costs to make here, whether or not
    /// somebody still has a dear one on his shelf, and of what has a price of the day at what was asked before that climbed and sent people home. How much another
    /// maker could sell: he, founders and merchants go by this one, each at his own price ([`WareLine::lacking_at`]).
    pub short: ByMonth<Amount>,
    pub short_at: Option<Price>,
    pub offered: ByMonth<Amount>,
    /// In the town's stores, all together.
    pub stored: Amount,
    pub made: ByMonth<Amount>,
    pub used: ByMonth<Amount>,
    pub came: ByMonth<Amount>,
    pub went: ByMonth<Amount>,
    /// Of what was sold and of `short`, the part that merchants bought or asked for to sell it again, mostly in another town.
    pub carried: ByMonth<Amount>,
    pub to_carry: ByMonth<Amount>,
    /// Of what was sold, the part that was only to lie somewhere: in a larder, in the yard of a works, on a
    /// merchant's shelf (`market::TO_KEEP`). And of `short`, what those would have laid in who use it themselves, and what builders want once (`market::ONCE`).
    pub kept: ByMonth<Amount>,
    pub to_keep: ByMonth<Amount>,
    /// Of what was sold, the part that went to somebody who uses it himself: homes, farms, works, sites, halls and carters, and neither a merchant who
    /// means to sell it again nor a farmer who sows it (`market::Bid::is_to_use`). What those paid at the last market, and where they bought less of it there than they are used to, what they paid in the last
    /// month and the last year for the rest: the mean by ratio, so that a crumb at a mad price says next to nothing.
    pub to_use: ByMonth<Amount>,
    /// As much of that as in a usual month of the last year: a loom is bought once in a winter, and is no less wanted for it.
    pub use_usual: ByMonth<Amount>,
    pub use_paid: Option<Price>,
    /// What another load of it is worth to those who use it here: what they pay, less the waiting and the rot until all that lies here already and is on its
    /// way is used up. And what it can bring here at the most, to them or to those who use it in another town, less the way there, as far as
    /// news has come from it (`trade::mouths`). A merchant who asks what a sack fetches goes by no more than that: the last price may have been
    /// paid by one who hoped to sell it to the next. None where nobody can say yet who uses it.
    pub worth: Option<Price>,
    pub fetches: Option<Price>,
    /// The cheapest source not needed. It
    /// stands here also where nobody bought anything, so a good that is new can be seen to
    /// be on sale.
    pub next: Option<Price>,
    /// What those would give who went home without: a tenth of what they lack at `short_at` would still have been bought at this. Only of those who use the thing up, need
    /// it this week and can pay; whoever would lay it in is heard where nobody else went without, and a merchant or whoever breeds from it never: what these would
    /// give says what they believe of others. And the same with those who would sow it or breed from it, for whoever brings it to them.
    pub turned_away: Option<Price>,
    pub or_sown: Option<Price>,
    pub met: Day,
    /// From fields, herds, woods, waters and pits (`facts::Find::raw`): it has a new price at every
    /// market. All other goods stand on shelves with their price on them.
    pub raw: bool,
}

impl WareLine {
    /// What it has cost these weeks: every market of the last month, each weighed by what was sold there; where nothing was sold in it, what is
    /// asked. For whoever adds up a month, or shows a price beside what was made and sold in one (treaty 104).
    pub fn went_for(&self) -> Option<Price> { self.going.or(self.price) }
    /// What of a price here comes to whoever sells it. What he asks is without the toll, and the market adds it.
    pub fn gets(&self, price: Price) -> Price { Price(price.0 - self.toll.0.min(price.0 - 1).max(0)) }
    /// What can be seen of its price here, by whoever has to guess at the next one.
    pub fn seen(&self) -> Seen { Seen { last: self.told.or(self.price), slow: self.slow, year_ago: self.year_ago, long: self.long, raw: self.raw } }
    /// How much was wanted in vain, at the price at which that was counted. Whoever asks whether more is wanted here
    /// asks this.
    ///
    /// Merchants who would carry it away are among them: for whoever makes it here they are customers like others. Whoever
    /// looks at several towns together asks [`WareLine::lacking_here`], for he sees in the other town what they want it for.
    pub fn lacking(&self) -> ByMonth<Amount> { self.short }
    /// What those went without who would have used it here.
    pub fn lacking_here(&self) -> ByMonth<Amount> { (self.short - self.to_carry).at_least_none() }
    /// And of those, what was needed in the week, and will be again in the next.
    pub fn needed(&self) -> ByMonth<Amount> { (self.lacking_here() - self.to_keep).at_least_none() }
    /// How much more a month those would take on the mean of a year, for whoever founds, plants or sows for years: what was needed in the week in every week again, and what was only to lie in a
    /// larder or a yard, or in one roof, once: whoever did not get that asks for the same again at every market until it has come.
    pub fn needed_for_years(&self) -> ByMonth<f64> { self.needed().to_f64() + self.once_a_year(self.lacking_here() - self.needed()) }
    /// What is asked for at each market of a month and is one order, in the measure of a month: a twelfth of what one market would have had to bring.
    pub fn once_a_year(&self, much: ByMonth<Amount>) -> ByMonth<f64> { ByYear::of(much.a_week().0).a_month() }
    /// What users went without at what the thing went for, or for what has a price of the day before that climbed. So it is shown to people.
    pub fn users_lack(&self) -> ByMonth<Amount> { if self.raw { self.needed().max(self.unmet) } else { self.unmet } }

    /// The part of those who go without that would still buy if it cost so many pounds: all of them at the price at which they were counted, a
    /// tenth at what the keenest offered, and nobody above that. Between the two on a straight line by ratio. What was lacking at a penny is not lacking at a pound.
    /// Where nobody knows at what price all of them would, no more than the tenth is sure to.
    pub fn would_buy(&self, pounds: f64) -> f64 {
        let at = self.short_at.map(Price::to_f64).filter(|p| *p > 0.0);
        if at.is_some_and(|at| pounds <= at) { return 1.0; }
        let Some(most) = self.keenest().filter(|m| *m >= pounds) else { return 0.0 };
        at.map_or(market::IN_EARNEST, |at| maths::lerp(1.0, market::IN_EARNEST, maths::ln(pounds / at) / maths::ln(most / at).max(1e-9)))
    }
    /// How much of `lacking` would still be bought at so many pounds.
    pub fn lacking_at<D>(&self, lacking: Per<D, Amount>, pounds: f64) -> Per<D, f64> { lacking.to_f64() * self.would_buy(pounds) }
    /// Of all who need it and come for it at what it goes for, the part that goes home without: whether whoever has it may ask more. That more
    /// would be bought if it were cheaper is another question ([`WareLine::lacking`]).
    pub fn in_vain(&self) -> f64 { let lacks = self.users_lack().to_f64(); lacks / (self.sold.to_f64() + lacks).max(ByMonth::of(1e-9)) }
    /// What all of them together went home without at what the thing went for, dealers and larders among them. So it is written down.
    pub fn all_lack(&self) -> ByMonth<Amount> { if self.raw { self.short } else { self.bare } }
    /// Of all who come for it, for the week or for their stores, the part that gets it. Whoever sits down to sew stands at the door for cloth among all of them.
    pub fn to_be_had(&self) -> f64 {
        let lacks = self.all_lack();
        if self.sold.is_some() { self.sold.to_f64() / (self.sold + lacks).to_f64() } else if self.offered.is_none() || lacks.is_some() { 0.0 } else { 1.0 }
    }
    /// What a tenth of those who go without would give, the keenest of them. Where only merchants lack any it is what it can fetch where they would bring it.
    pub fn keenest(&self) -> Option<f64> { self.turned_away.or(self.fetches.filter(|_| self.to_carry.is_some())).map(Price::to_f64).filter(|p| *p > 0.0) }
    /// What they would give, for whoever thinks of making it ([`judging::would_pay`]). None where nobody goes without.
    pub fn would_pay(&self) -> Option<f64> { if self.short.is_some() { judging::would_pay(self.keenest(), self.short_at.map(Price::to_f64)) } else { None } }

    /// So many pounds, and no more than what those pay who use it here; or, where nobody does, than what it can fetch elsewhere. For whoever thinks
    /// of a price and would go by a merchant's hopes if he took the last one, or the mean of some years with such hopes in it. What it can fetch is no
    /// measure where people eat it: that has in it what farmers offer for seed, and a farmer who went by it would go by himself.
    pub fn as_used(&self, pounds: f64) -> f64 { self.use_paid.or(self.fetches).map_or(pounds, |p| pounds.min(p.to_f64())) }
}

/// What a good costs to make in a town by the cheapest way known there. None where it
/// cannot be made.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CostLine {
    pub cost: Option<Price>,
    pub recipe: Option<RecipeId>,
    pub parts: CostParts,
    /// Hours of common work in it when everything is followed to the ground.
    pub hours: f32,
    /// The same for whoever shows what a thing costs. See [`Shown`].
    pub shown: Shown,
    /// Could somebody here make it within a season, with what stands here and of what is to be had?
    pub soon: bool,
    /// What it would cost if all that goes into it were made in earnest: whatever is sold here for more than a proper
    /// plant would ask for it goes in at what such a plant would ask, and so do the ores of the towns round about. Where it
    /// is much less than `cost`, something on the way is dear only because so little of it is made. It can be more: what falls off beside it
    /// would not fetch so much if there were more of it.
    pub earnest: Option<Price>,
    /// By which way it would come to that: often another one than the cheapest today.
    pub earnest_by: Option<RecipeId>,
}

/// What a good costs if each of the things that come of one run bears the part of the cost that it has in what all of them fetch.
///
/// Whoever thinks of making something takes off his bill what he gets for the rest, and what is left is his `cost`: a hectare of wheat costs
/// a man who sells the straw next to nothing where straw is dear. That is how he reckons whether he will do it, and no answer for somebody who
/// asks what wheat costs. Every page and every line of the record tells this one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Shown {
    pub cost: Option<Price>,
    pub recipe: Option<RecipeId>,
    pub parts: CostParts,
    pub hours: f32,
}

/// Pounds for one measure, taken apart. They add up to the cost.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CostParts {
    pub goods: f32,
    pub fuel: f32,
    pub wages: f32,
    pub ground: f32,
    pub wear: f32,
    pub waiting: f32,
    pub carriage: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Known {
    /// 0 is unheard of; 1 is as good as it gets. A new recipe starts part of the way.
    pub skill: f32,
    pub since: Day,
    /// The town it came from.
    pub from: Option<TownId>,
    /// Of all the work here and in the towns of which people hear that could be done by it, the share that is: what
    /// people have before their eyes, or are told of. How much each town counts stands under `hearing`.
    pub seen: f32,
    /// How many times over it would pay for itself here, as it was last reckoned: 1 only just, less
    /// than 1 not at all. None where that cannot be said, as with a cure. Also of what nobody here
    /// has heard of, since whoever sells it reckons it before he sets out.
    pub pays: Option<f32>,
}

/// Whose work an idea changes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Users {
    #[default]
    Works,
    Farms,
    /// Hands at home, with a wheel or a bench.
    Homes,
    /// Everybody: a cure, a way of keeping books.
    All,
}
impl Users {
    pub const EACH: [Users; 4] = [Users::Works, Users::Farms, Users::Homes, Users::All];
}

/// Small, middling and large users. Works go by their hands: under twenty, which are counted
/// together and have no gate of their own, up to a hundred, and more.
/// Farms go by their hectares: under twenty, up to a hundred, and more, as the census of Germany
/// had them.
pub const SIZES: usize = 3;
pub const SIZE_HANDS: [f64; SIZES - 1] = [20.0, 100.0];
pub const SIZE_HA: [f64; SIZES - 1] = [20.0, 100.0];
/// Which of the three somebody is.
pub fn size_of(much: f64, bounds: [f64; SIZES - 1]) -> usize { bounds.iter().filter(|b| much >= **b).count() }

/// Why somebody who could use an idea does not.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum WhyNot {
    /// Has not given it a thought yet.
    #[default]
    NotThought,
    /// It would not pay for somebody of that size.
    TooDear,
    /// It would pay whoever is good at it, and nobody here is yet.
    Unskilled,
    /// It would pay if the old plant were not still good.
    OldStands,
    /// Wants it, and saves for it or waits for it to come.
    Waits,
    /// A law keeps the work for people.
    Law,
}
impl WhyNot {
    pub const EACH: [WhyNot; 6] = [WhyNot::NotThought, WhyNot::TooDear, WhyNot::Unskilled, WhyNot::OldStands, WhyNot::Waits, WhyNot::Law];
}

/// The users of one kind that one idea has in a town, by size. All in hands: how many people's
/// work it could change, and how many it has. So a spinning mill counts for as much as all the
/// wheels it stands for.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct UseLine {
    pub idea: IdeaId,
    pub who: Users,
    pub could: [f32; SIZES],
    pub does: [f32; SIZES],
    /// How many works or farms those are, and how many of them use it for anything at all.
    pub many: [f32; SIZES],
    pub takers: [f32; SIZES],
    /// What keeps the rest, in hands, in the order of [`WhyNot::EACH`].
    pub not: [f32; WhyNot::EACH.len()],
}

impl UseLine {
    pub fn new(idea: IdeaId, who: Users) -> Self { Self { idea, who, could: [0.0; SIZES], does: [0.0; SIZES], many: [0.0; SIZES], takers: [0.0; SIZES], not: [0.0; WhyNot::EACH.len()] } }
    pub fn could(&self) -> f64 { self.could.iter().map(|x| *x as f64).sum() }
    pub fn does(&self) -> f64 { self.does.iter().map(|x| *x as f64).sum() }
    /// Enters `many` users of a size with so many hands between them, who do so large a share of
    /// their work by it.
    pub fn enter(&mut self, size: usize, many: f64, hands: f64, share: f64, why: WhyNot) {
        let share = share.clamp(0.0, 1.0);
        self.could[size] += hands as f32;
        self.does[size] += (hands * share) as f32;
        self.many[size] += many as f32;
        // One who uses it for a part of his work uses it. Of many that are counted together it is as many
        // as the share says.
        self.takers[size] += (many * if many == 1.0 && share > 0.0 { 1.0 } else { share }) as f32;
        self.not[why as usize] += (hands * (1.0 - share)) as f32;
    }
}

/// So many of a machine would pay one kind of user in a town, at this price and less.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct WouldHave { pub good: GoodId, pub who: Users, pub many: f32, pub pounds: f32 }

/// Puts one part's lines about a town in place of those it had there.
pub(crate) fn put_would_have(all: &mut Table<TownId, Vec<WouldHave>>, town: TownId, who: Users, lines: impl Iterator<Item = (GoodId, f64, f64)>) {
    all.grow_to(town.index() + 1, Vec::new());
    let here = &mut all[town];
    here.retain(|l| l.who != who);
    here.extend(lines.filter(|l| l.1 > 0.0).map(|(good, many, pounds)| WouldHave { good, who, many: many as f32, pounds: pounds as f32 }));
    here.sort_by_key(|l| (l.good, l.who));
}

/// Adds so many at a price to a list of machines that somebody would have: the price is the mean.
pub fn add_would_have(list: &mut Vec<(GoodId, f64, f64)>, good: GoodId, many: f64, pounds: f64) {
    if many <= 0.0 || pounds <= 0.0 { return; }
    match list.iter_mut().find(|l| l.0 == good) {
        Some(l) => {
            l.2 = (l.1 * l.2 + many * pounds) / (l.1 + many);
            l.1 += many;
        }
        None => list.push((good, many, pounds)),
    }
}

/// Which ideas are about an engine, and what turns the wheels of the works in each town: for whoever shows who uses an idea.
///
/// A threshing set that was thought out for steam runs as well in the wind, and whoever has one goes by the idea of the high-pressure engine as far as
/// his way of threshing hangs on it. So the board counts it, by which people see what others do. But a page that says that thirteen thousand
/// hands use that engine, in a country in which none was ever built, says something else.
pub struct Engines { about: Vec<Vec<Power>>, turns: Vec<Vec<Power>> }

impl Engines {
    pub fn of(board: &Board, all: &facts::Catalogue) -> Engines {
        let mut about: Vec<Vec<Power>> = vec![Vec::new(); all.ideas.len()];
        for (good, turns) in all.goods.iter().filter_map(|(g, x)| Some((g, x.turns.as_ref()?))) {
            use facts::TurnsBy::*;
            let by = match turns.by { Beast => Power::Horses, Water => Power::Water, Wind => Power::Wind, Steam => Power::Steam, Engine => Power::Engine, Wire => Power::Wire };
            for idea in all.find.made_by[good].iter().flat_map(|r| &all.recipes[*r].knows).filter(|i| all.ideas[**i].branch == "power") {
                if !about[idea.index()].contains(&by) { about[idea.index()].push(by); }
            }
        }
        // A tractor and a saw have their engine in them, and current comes over a wire from somewhere else: whether anybody in a town uses those is not
        // seen by what turns the wheels of its works.
        for h in all.helpers.iter().filter(|h| !h.burns.is_empty()) { for i in &h.knows { about[i.index()].clear(); } }
        about.iter_mut().filter(|a| a.contains(&Power::Wire)).for_each(Vec::clear);
        let mut turns: Vec<Vec<Power>> = vec![Vec::new(); board.towns.len()];
        for w in board.works.rows().iter().filter(|w| w.hands > 0.0 && !matches!(w.state, WorksState::Gone | WorksState::Rising)) {
            if let Some(here) = turns.get_mut(w.town.index()).filter(|t| !t.contains(&w.power)) { here.push(w.power); }
        }
        Engines { about, turns }
    }
    /// Does one of the engines that an idea is about turn anything in a town? True of every idea that is about none.
    pub fn runs(&self, town: TownId, idea: IdeaId) -> bool {
        let about = self.about.get(idea.index()).map_or(&[][..], |a| a);
        about.is_empty() || self.turns.get(town.index()).is_some_and(|t| about.iter().any(|p| t.contains(p)))
    }
}

/// Puts one part's lines about a town in place of those it had there.
pub(crate) fn put_uses(uses: &mut Table<TownId, Vec<UseLine>>, town: TownId, who: Users, lines: &[UseLine]) {
    uses.grow_to(town.index() + 1, Vec::new());
    let here = &mut uses[town];
    here.retain(|l| l.who != who);
    here.extend_from_slice(lines);
    here.sort_by_key(|l| (l.idea, l.who));
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LodeLine {
    pub found: Option<Day>,
    pub by: Option<TownId>,
    /// Tonnes of clean ore known of, and dug in the last year.
    pub known_t: f64,
    pub dug_t: ByYear<f64>,
    pub years_left: Option<f32>,
}

/// Where the matter of a region is ([`MatterPage::PLACES`]): nothing of it is ever made or lost, it only changes its place and its shape.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MatterPage {
    /// The day on which it was counted. None in the first days of a game.
    pub on: Option<Day>,
    /// Tonnes of each watched element (`facts::stuffs::WATCHED`, and the rest) in each place.
    pub elements: Vec<Vec<f32>>,
    /// Tonnes of each stuff in each place.
    pub stuffs: Vec<Vec<f32>>,
    /// Of each good that lies somewhere, the part that had been something else before: out of ruins and tips, or of rags and scrap.
    pub old: Vec<f32>,
    /// Measures of each good that were won out of heaps, in the last year and ever since.
    pub won: Vec<(ByYear<f32>, f32)>,
}

impl MatterPage {
    /// What the rows are, in their order.
    pub const PLACES: [&'static str; 8] = ["ground", "soil", "air", "water", "goods", "walls", "heaps", "coin"];
}

/// What a group lives on (design page 9).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum LivesOn {
    #[default] Land, Shopwork, Office, Business, Property, Savings,
    /// Young people at a university, on what comes from home and what the law adds.
    Study,
}

/// All of them, in the order of every list that is kept by them.
pub const LIVINGS: [LivesOn; 7] = [LivesOn::Land, LivesOn::Shopwork, LivesOn::Office, LivesOn::Business, LivesOn::Property, LivesOn::Savings, LivesOn::Study];

/// Is there only a stone from this New Year on of somebody who went on that day? He went before the year that has just ended: an earlier day of a year is told from
/// how that year ended (`record::then`; of a year that was thinned out, from the next one that is kept), and for some months others still ask what he was.
pub fn is_long_gone(went: Day, new_year: Day) -> bool { went.year() < new_year.year() - 1 }

/// A household, for as long as anybody asks for it: its stone, and what it has while it lives ([`Life`]).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GroupLine {
    pub key: Key,
    pub town: TownId,
    pub lives_on: LivesOn,
    pub trade: Option<TradeId>,
    /// The first of the years in which its people were born ([`BORN_WITHIN`]). A small trade of a town is one group for all its generations, and
    /// then it is where they were born on the mean: how old they are says [`GroupNow::ages`].
    pub born: i16,
    pub gone: Option<Day>,
    /// Of one that is no more: the group that it went over into. Where that is by now says [`Board::last_of`].
    pub heir: Option<GroupId>,
    /// What it is like, drawn once for life. Whoever founds, lets or bores for it goes by this one too.
    pub temper: judging::Temper,
    /// The part of its people who sleep in the streets of the town, and not in a village or on a farm. Whatever still falls due from somebody who is gone comes from there.
    pub inside: f32,
    /// Read as if it stood here: `line.women`.
    pub now: Life<GroupNow>,
}

/// What a household has that lives. One that is no more has none of it.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct GroupNow {
    pub women: u32,
    pub men: u32,
    pub children: u32,
    /// Its grown people by age, in steps of five years like all of a town ([`LivingLine::ages`]).
    pub ages: [u32; 20],
    pub at_work: u32,
    pub looking: u32,
    pub school_years: f32,
    pub skill: f32,
    /// All rooms of the group together, not rooms a head; those of them in houses on farms, and those
    /// in houses of its own, on a farm or in a street.
    pub rooms: f32,
    pub farm_rooms: f32,
    pub own_rooms: f32,
    /// Hearths: households that live and eat together. A couple keeps one, with its children, its old and
    /// whoever is not married yet.
    pub hearths: f32,
    /// Those of its people who have no roof over them, and since when some of them have had none.
    pub roofless: u32,
    pub roofless_since: Option<Day>,
    /// The part of its people who sleep in the house that they serve in: none of its rooms is theirs.
    pub serves: f32,
    /// The part of them whose work is in the streets of the town, and the part whose work is out on its land. The rest can
    /// do theirs in one as well as in the other.
    pub works_at: [f32; 2],
    /// Pounds a head, children counted among the heads, by where it came from: wages,
    /// business, rent, shares, relief.
    pub income: [ByYear<f32>; 5],
    pub coin: Coin,
    /// How well each want is met, 1 being enough, in the order of the wants.
    pub met: Vec<f32>,
    /// For how many months they have eaten clearly less than a body needs.
    pub hungry_months: f32,
    /// Million kilocalories in its house that lie there for its benches and not for the table: tallow for candles, barley for the malt.
    pub at_bench: f32,
    /// Hours a working day that it gives to ground of its own, those that nobody has a use for,
    /// and pounds that one more of them would bring it.
    pub own_hours: f32,
    pub spare_hours: f32,
    pub hour: f32,
    /// Pounds that an hour of rest is worth to it: for less it does not lift a hand.
    pub rest: f32,
    /// Pounds that its homes have beyond what each of them keeps in the drawer, all of them together, and how many homes have any. By this they build houses to let, lend and
    /// put in for what others begin.
    pub to_spare: [f32; 2],
    /// Pounds that it would put into one thing that earned without end: a part of what lies beyond what each home keeps in the drawer, of those homes
    /// whose part would be worth the trouble (`cost::parts`), and how many homes these are. By the same sum it gives when it is asked, so whoever
    /// means to begin something can go by it.
    pub stakes: f32,
    pub partners: f32,
    /// Pounds that it means to lay by. Whoever asks for coin over some years, as a canal does while it is dug, goes by this for the years to come.
    pub lays_by: ByYear<f32>,
    /// Pounds that the best off of its homes could lay out for a shop of its own.
    pub one_home: f32,
    /// Of its grown people, the part that lives with neither man nor wife and can sleep where they work.
    pub single: f32,
    /// Of every pound that it has out for a year, what it reckons to lose, by what it has lived through and heard: lent safely,
    /// lent on a venture, put into shares, let others have on trust, and kept with a bank ([`judging::On`]).
    pub loses: [f32; judging::ON.len()],
}
base::nobody!(GroupNow);

/// A group is people born within so many years, the first of which ends in nought.
pub const BORN_WITHIN: i16 = 10;

impl GroupLine {
    /// How old those in the middle of it are in a year.
    pub fn age(&self, year: f64) -> f64 { year - self.born as f64 - BORN_WITHIN as f64 / 2.0 }
}

impl std::ops::Deref for GroupLine {
    type Target = GroupNow;
    fn deref(&self) -> &GroupNow { &self.now }
}

/// A house that a family can have on its ground: put up by itself, out of what lies there, or by a mason and a
/// joiner.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CabinLine {
    pub build: BuildId,
    /// What its walls are of, and a tract on which such ones are lacking.
    pub material: Option<MaterialId>,
    pub tract: TractId,
    pub rooms: f32,
    /// Hours to win the stuff and to put it up, and those that keep it up.
    pub hours: f32,
    pub keep: ByYear<f32>,
    /// What of it is made in a shop. Whoever cannot buy it does without.
    pub buys: Vec<(GoodId, f32)>,
    /// Pounds that it costs to keep a room of it warm in winter and bearable in summer, and what that
    /// is more than in a cottage.
    pub warm: ByYear<f32>,
    pub colder: ByYear<f32>,
    /// Years that it stands if it is kept up.
    pub years: f32,
    /// It is laid of earth, which nobody digs in a frost.
    pub of_earth: bool,
    /// Pounds for one that is had from a mason and a joiner, and those that keep it up. Nought for
    /// what a family puts up by itself: that costs it hours.
    pub coin: f32,
    pub keep_coin: ByYear<f32>,
    pub storeys: u8,
    /// How many households have their work out there where there is no bed for them, and how many kilometres they have to go every morning.
    pub far_homes: f32,
    pub far_km: f32,
}

/// Houses that stand on the farms of a town.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct FarmHomes {
    pub houses: f32,
    pub rooms: f32,
    /// Those of them in which nobody lives and somebody could.
    pub empty: f32,
    pub empty_rooms: f32,
}

/// Houses of one row that their landlord would sell to somebody who means to live in them.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct HouseLine {
    pub street: StreetId,
    pub row: land::Row,
    /// Those of them that stand empty. The others only their tenant buys.
    pub count: u32,
    pub empty: u32,
    /// Pounds for one of them, its rooms, and pounds that it takes to keep one up.
    pub price: f32,
    pub rooms: f32,
    pub keep: ByYear<f32>,
    /// Pounds that one of its rooms is better to live in than the usual one.
    pub better: ByYear<f32>,
    /// Where its owner is paid.
    pub purse: PurseId,
}

/// The part of a town's fields that one group holds and works for itself: its families' own,
/// or let to them. By `fields`, once a week.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct HoldLine {
    pub group: GroupId,
    pub town: TownId,
    /// Hectares of fields and grass, and how many of them are its own. For the rest it pays rent.
    pub ha: f32,
    pub owned: f32,
    /// Hectares of the waste that it has staked out for itself and is breaking. They are no field yet.
    pub stakes: f32,
    /// Its share of the beasts that the families of the town keep, on the common for the most
    /// part, 0 to 1. They are its own, bought or bred, and do not come with the ground.
    pub beasts: f32,
    /// Pounds for which all that it has on the land would go to whoever takes it over: its beasts, its ricks and seed, the work in the fields that it has sown, and the
    /// ground that is its own.
    pub worth: f32,
    /// What there is to do on it in the weeks to come: pounds that an hour of it bears, and so
    /// many hours a working day, from the most pressing down. The last but one is the work with beasts, and the last that on ground which
    /// is being broken.
    pub work: [(f32, f32); HOLD_WORK],
    /// How much of what its ground asked for it has done lately, 0 to 1.
    pub care: f32,
    /// Pounds that have come from it into the larder lately, at the prices of the town.
    pub brings: ByYear<f32>,
    /// The day of the year on which most of its food comes in ([`u16::MAX`]: nobody knows), and
    /// million kilocalories that lie in its ricks and are not threshed yet.
    pub reaps: u16,
    pub due: f32,
    /// Of that, as many as come out of the ricks as the flails go now. Nobody can eat the rest this week.
    pub threshed: ByWeek<f32>,
}

/// A farm in a town as somebody sees it who thinks of beginning on one, by the hectare: what stands and grazes there has an owner, who is paid for it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ToFarm {
    /// Pounds for the beasts and the seed that belong to a hectare of what families hold here.
    pub stock: f32,
    /// Pounds that a hectare has brought them lately, those for its rent, and the hours of hands that they have given it for that.
    pub brings: ByYear<f32>,
    pub rent: ByYear<f32>,
    pub hours: ByYear<f32>,
    /// Of all who would have had more of such ground within the last year, the part that found some, 0 to 1.
    pub place: f32,
}

/// What everybody in a town knows of a thing that comes off the land: what it takes to bring it, how full the barns are, and when
/// there is more.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct OffLand {
    pub good: GoodId,
    /// Pounds for the work without which a measure of it would not be at the market: the flail, the pail, the knife and
    /// the cart. Nobody sells it for less: he leaves it in the rick, or feeds it.
    pub least: f32,
    /// How many weeks' use lies there, in all the stores of the town and in the ricks, and how many weeks it is until new corn is threshed. For what comes
    /// in all the year round so many as a stock of it should last.
    pub weeks: f32,
    pub until: f32,
    /// And how many measures that is, all barns, ricks and stores together.
    pub lies: f32,
    /// Weeks from one harvest of it to the next; nought for what comes in all the year round.
    pub every: f32,
    /// What the fields of the town are to bear in a year, as they are sown or meant to be sown, with what will be left over of the last, beside what goes in a
    /// year: 1 is as much as is used. Everybody sees what stands in his neighbours' fields.
    pub grows: f32,
    /// How many times what lies there would be used until there is more, of all bread corn together ([`judging::Lies::lacks`]). Nought for what nobody lives on.
    pub lacks: f32,
}

impl Board {
    pub fn off_land(&self, town: TownId, good: GoodId) -> Option<&OffLand> { known_off_land(&self.off_land, town, good) }
    /// What a measure of something off the land has to fetch in a town before anybody brings it.
    pub fn least(&self, town: TownId, good: GoodId) -> f64 { self.off_land(town, good).map_or(0.0, |x| x.least as f64) }
}

pub fn known_off_land(page: &Table<TownId, Vec<OffLand>>, town: TownId, good: GoodId) -> Option<&OffLand> {
    let list = page.get(town)?;
    list.binary_search_by_key(&good, |x| x.good).ok().map(|n| &list[n])
}

/// Kinds of work on ground that somebody holds ([`HoldLine::work`]).
pub const HOLD_WORK: usize = 6;

impl HoldLine {
    /// Hectares that are its own or let to it, those among them that it is still breaking.
    pub fn all_ha(&self) -> f32 { self.ha + self.stakes }
    /// Hours a working day that all of it asks for.
    pub fn asks(&self) -> f32 { self.work.iter().map(|w| w.1).sum() }
}

/// The year of work by the custom of a town: hours of a day that is worked, and the days off beside the
/// Sundays, by what they are kept for. Asked of `cost::year`, which puts the law on top.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct YearOfWork {
    pub hours: f32,
    /// Holy days, Saint Mondays, Saturdays (an afternoon is half of one), and holidays.
    pub church: f32,
    pub mondays: f32,
    pub saturdays: f32,
    pub holidays: f32,
}

impl YearOfWork {
    pub fn off(&self) -> f64 { (self.church + self.mondays + self.saturdays + self.holidays) as f64 }
    /// Days that are worked.
    pub fn days(&self) -> f64 { (books::WORKING_DAYS as f64 * rate::WEEKS_IN_YEAR - self.off()).max(0.0) }
    /// Hours of the whole of it.
    pub fn all(&self) -> ByYear<f64> { ByYear::of(self.days() * self.hours as f64) }
}

/// How many figures [`LivingLine::in_a_year`] has.
pub const TURNS: usize = 9;
/// Of those, the places of the ones who came home again, of those who came hungry and on foot, and of
/// new couples.
pub const CAME_HOME: usize = 6;
pub const BY_ROAD: usize = 7;
pub const WEDDINGS: usize = 8;

/// What people die of (`people::dying`). `small`, `sickness` and `age` are the dangers of a good life
/// in open country in 1750, less what medicine has taken off them; the others are what a hard life
/// adds.
pub const DIES_OF: [&str; 14] = ["small", "sickness", "age", "thin", "hunger", "cold", "crowd", "water", "smoke", "fever", "childbed", "work", "tobacco", "no_roof"];

/// Who lives with whom in a town, and how many children they have (`people::couples`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct HomesLine {
    /// Of the women from twenty to forty-five: the share who live with a man, and who have outlived
    /// theirs. The mean age of those who married lately.
    pub wed: f32,
    pub widows: f32,
    pub wed_at: f32,
    /// How ready the unmarried are to set up a home, beside England about 1700 at 1.
    pub ready: f32,
    /// Children to a woman who lives through her bearing years, if every year were like the last.
    pub born: f32,
    /// Children a couple would like to see grow up, and what one costs beside what the couple has.
    pub wish: f32,
    pub child_costs: f32,
    /// The part of the couples that has as many as it wants and no more.
    pub plans: f32,
    /// Of the children that would have come this year, the part that hunger and a bad year have
    /// put off. Below nought: children come that were put off before.
    pub put_off: f32,
    /// People of this town who are at work in another one for some weeks.
    pub away: f32,
}

/// The people of a town all together.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct LivingLine {
    /// Boys and girls who learn a trade that is not their parents' own and for which one goes to a master: the trade, how many, and hours of a working day that each of
    /// them does of somebody who knows it. And pounds that one more at the table costs a house.
    pub bound: Vec<(TradeId, f32, f32)>,
    pub keep: ByYear<f32>,
    /// Their year of work, by custom; and as it is with the law on top.
    pub year: YearOfWork,
    pub works: YearOfWork,
    pub born: ByMonth<f32>,
    pub died: ByMonth<f32>,
    pub came: ByMonth<f32>,
    pub left: ByMonth<f32>,
    pub from_sea: ByMonth<f32>,
    /// Those who left the region by ship because there was nothing to live on. They are among
    /// those who left.
    pub to_sea: ByMonth<f32>,
    /// The same six over the last 365 days, counted head by head; and behind them those who came home
    /// again, those who came hungry and on foot, and couples who married. Those who came back are among
    /// those who came or landed, and those from the road among those who came. Of a town that is younger,
    /// what it comes to at the pace so far.
    pub in_a_year: [ByYear<f32>; TURNS],
    /// Of those who died in that year, how many of what, in the order of [`DIES_OF`].
    pub dead_of: [ByYear<f32>; DIES_OF.len()],
    /// Of those born and of those who died in that year, how many were in the streets of the town itself. An old town buried more than it
    /// bore, and lived by those who came.
    pub in_streets: [ByYear<f32>; 2],
    pub homes: HomesLine,
    /// By age, in steps of five years, women and men.
    pub ages: [[u32; 2]; 20],
    pub lives_to: f32,
    /// What a labourer's day buys, in the basket of its own year, linked year to year, beside what it bought in the
    /// whole country in the first year of the game.
    pub real_wage: f32,
    /// The part of all wages of the town that women earn, and what a grown woman is paid beside a man for the
    /// same work.
    pub hers: f32,
    pub her_pay: f32,
    /// How well a living here compares with elsewhere, everything counted. People move by it.
    pub good_life: f32,
    /// Those who for some weeks have eaten clearly less than a body needs.
    pub hungry: u32,
    /// Those who have no roof over them. And of all who have one, the part who live in a house of their
    /// own, and the part who live out on a farm, in one that goes with the ground.
    pub roofless: u32,
    pub own_roof: f32,
    pub on_farms: f32,
    /// What they ask for a year of a pound that they put into somebody's venture, those with much coin before the others:
    /// their patience, and what such ventures have taught them to fear ([`judging::asks`]). Nought where nobody has any.
    pub partners_ask: f32,
    /// Share of the grown people who can read.
    pub schooled: f32,
    /// Students who live here, and children of this town who study elsewhere.
    pub students: u32,
    pub away: u32,
    /// Where people went, most first.
    pub moved_to: Vec<(TownId, ByMonth<f32>)>,
    /// People of this town who live in another, and those from there who live here, within a generation: whoever
    /// writes to somebody writes to them.
    pub kin: Vec<(TownId, f32)>,
    /// How many people live in each way, in the order of [`LIVINGS`], children among them.
    pub lives: [f32; LIVINGS.len()],
    /// Of all hours that they work, for hire, at a bench or in a shop of their own and on ground of their own, the part that goes to fields, beasts and woods,
    /// whoever's these are. Who lives off the land says nothing of it: he may weave half of the year, and a weaver has a cow.
    pub on_the_land: f32,
    /// Hours in which somebody of each of them hears others' voices by what he has bought: letters, papers,
    /// a set. By the good, in the order of their ids.
    pub news: Vec<(GoodId, [ByYear<f32>; LIVINGS.len()])>,
    /// The town to which people go from here for what is bought once a year or once in a life, and from
    /// which part of the homes somebody does.
    pub goes_to: Option<(TownId, f32)>,
    /// How people here get about.
    pub about: About,
    /// The share of all homes that are joined to the pipe or the wire for each such good.
    pub joined: Vec<(GoodId, f32)>,
    /// By way of living, what the homes have been through, a mean for one of them. Together with what works, banks and merchants
    /// have been through the town tells it to others ([`crate::Telling`]).
    pub lived: [judging::Told; LIVINGS.len()],
    pub larder: Larder,
}

/// What the homes of a town have in their larders and what they fear, the mean by heads.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Larder {
    /// Weeks' use of corn and flour that lie there, and that they would have at the usual price.
    pub has: f32,
    pub would: f32,
    /// For how many weeks of a year they reckon to go short of bread; and what of that comes of hearing how it went in other
    /// towns: below nought where those have it easier.
    pub fears: f32,
    pub heard: f32,
    /// Of the weeks that they would have, those that they would not have if they had heard of no town but their own.
    pub for_hearsay: f32,
    /// What the old people say of it: how often, for how long, and how dear bread is then.
    pub said: judging::Lacks,
}

/// How the people of a town and its country spend the hours in which they are out of the house on the
/// way to somewhere. How many those are hardly ever changes; how far they lead does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct About {
    /// Kilometres in an hour, over all of these hours, and in how many of them they ride, 0 to 1.
    pub kmh: f32,
    pub rides: f32,
    /// Pounds for a kilometre, over all of them: seats, and what a horse or a car takes.
    pub pays: f32,
    /// Kilometres a head.
    pub km: ByYear<f32>,
    /// Of the hours, those to work, to market, to school, and to kin and for pleasure.
    pub goes: [f32; 4],
    /// What stands before their doors, for each head: motor cars, and coaches and carriages behind horses. Counted in
    /// their stores, and not told from what was sold: in a month in which nobody buys one all of them are still there.
    pub owns: [f32; 2],
}

/// How many steps a wish has: from four times what the same comes to here now down to a
/// thirty-second part of it, each half of the one before.
pub const WISH_STEPS: usize = 8;

/// What the homes of a town would give for something that serves them and that they do not have,
/// because nobody sells it or because what it runs on is not to be had. A thing and everything it
/// needs is one whole to them: a telephone without a line is worth nothing, and so is the line.
/// So this says what the whole is worth, and whoever would make one part of it takes off what the
/// other parts cost (`works::demand`).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct WishLine {
    pub good: GoodId,
    /// What it would mostly be had for. Of several things for one want homes have one or the
    /// other, so what they would give for them cannot be added up.
    pub want: WantId,
    pub steps: [WishStep; WISH_STEPS],
}

/// At so many pounds a year for having one, with its wear, the waiting for what was paid and
/// everything it uses, so many would stand in the homes. Of what is used up: at so many pounds for
/// a measure with all it needs, so many measures a year.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct WishStep {
    pub pounds: f32,
    pub many: f32,
    /// In how many homes.
    pub homes: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum WorksState {
    #[default]
    Rising,
    Running,
    Slack,
    Cold,
    Derelict,
    Gone,
    /// People live in its old walls, and nothing is made there any more. It stands at the end because kept games name these by their place.
    Homes,
}

/// A stretch of river, in kilowatts of a dry month at the shaft: all that falls there, and what
/// the wheels on it use when they turn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MillLine { pub kw: f32, pub taken_kw: f32 }

/// Pits that belong to nobody's works: here whoever lives round about digs clay for a wall or
/// coal for the hearth, and pays whoever holds the ground.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct CommonLine {
    pub town: TownId,
    pub bed: BedId,
    pub at: Spot,
    /// Which part of the bed is dug now, how deep it lies there and how rich it is.
    pub class: u8,
    pub depth_m: f32,
    pub grade: f32,
    /// Pounds to bring a tonne from there to the market.
    pub cart: f32,
    pub owner: Party,
    /// Once the hole is large enough to be fenced.
    pub site: Option<SiteId>,
    pub hole_m3: f32,
    pub tip_m3: f32,
}

/// A works, for as long as anybody asks for it: its stone, and what it has while it stands ([`Life`]).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WorksLine {
    pub key: Key,
    pub name: String,
    pub firm: FirmId,
    pub town: TownId,
    /// Small ones are counted together by kind and town and have no site, unless they dig.
    pub site: Option<SiteId>,
    pub state: WorksState,
    pub since: Day,
    pub lode: Option<BedId>,
    /// Read as if it stood here.
    pub now: Life<WorksNow>,
}

/// What a works has that stands. One that is gone has none of it.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct WorksNow {
    pub how_many: u32,
    pub makes: Vec<Output>,
    pub plant: Option<BuildId>,
    pub size: f32,
    /// The year each part of the plant was built, oldest first.
    pub parts: Vec<(BuildId, i16, f32)>,
    /// Older walls in which all of that stands, where it was put into a works that had died: what
    /// they were, the year they were built and how large they are.
    pub walls: Vec<(BuildId, i16, f32)>,
    pub hands: f32,
    /// Share of what it could make.
    pub busy: f32,
    pub heap: Vec<(GoodId, f32)>,
    pub power: Power,
    pub depth_m: f32,
    /// For a mine: how rich the ore is that it is at now, tonnes of it brought up since it was
    /// begun, and cubic metres of the hole and of the tip.
    pub grade: f32,
    pub dug_t: f64,
    pub hole_m3: f32,
    pub tip_m3: f32,
    /// Pounds: sales, less everything it took.
    pub earns: ByYear<f32>,
    /// How often it had no coin for what it meant to do.
    pub broke: judging::Short,
    /// What is asked for it, walls, ground and all, if it stands empty and is for sale. None for whatever nobody can buy: a works that runs, a row of small shops, a pit without ore, and
    /// what the player has closed.
    pub asks: Option<Coin>,
    /// What those of whom it is could do there with their own hands. Nothing for a works that is no small shop.
    pub own: OwnShop,
}
base::nobody!(WorksNow);

impl std::ops::Deref for WorksLine {
    type Target = WorksNow;
    fn deref(&self) -> &WorksNow { &self.now }
}

/// The small shops of one craft in one town.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct CraftLine { pub town: TownId, pub trade: TradeId, pub shops: f32, pub boys: f32 }

/// A small shop as those see it whose own it is (`works/masters.rs`, `people/shop.rs`). All the small ones of a kind in one town
/// are counted together, and so are their masters.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct OwnShop {
    /// Shops at work, each of them some family's.
    pub shops: f32,
    /// Hours of a working day for which there is something to do in all of them together, and pounds that an hour of the hands costs who
    /// would have to be hired for what their masters do not do themselves.
    pub wants: f32,
    pub saves: f32,
    /// Of these hours, those that the masters and their families give, and those of hands who are paid.
    pub sits: f32,
    pub hired: f32,
    /// Hands who live in their masters' houses, and boys who are bound to them; and pounds that these cost there in bread and candles.
    pub boards: f32,
    pub boys: f32,
    pub table: ByYear<f32>,
    /// Pounds that are lacking for the stuff and the hired hands of the weeks that come.
    pub lacks: f32,
    /// Pounds that all of the benches and tools in them would fetch if they were sold.
    pub fetches: f32,
    /// Pounds that it has left to its masters in the last year: what they have taken home, less what they have brought from there and what hands and boys have
    /// eaten at their table. The hours that they gave for it, and pounds that these would have brought them elsewhere.
    pub leaves: ByYear<f32>,
    pub gave: ByYear<f32>,
    pub elsewhere: ByYear<f32>,
}

impl WorksLine {
    /// Square metres of floor in its old walls in which nothing stands yet.
    pub fn free_m2(&self, facts: &facts::Catalogue) -> f64 {
        let of = |list: &[(BuildId, i16, f32)]| list.iter().map(|p| indoors_m2(&facts.builds[p.0], p.2 as f64)).sum::<f64>();
        (of(&self.walls) - of(&self.parts)).max(0.0)
    }
}

/// Square metres of floor under the roof of something so large, all storeys together.
pub fn indoors_m2(b: &facts::Build, size: f64) -> f64 { b.floor_m2 * size * (b.storeys[0].max(1) + b.storeys[1].max(1)) as f64 / 2.0 }

/// One recipe of a works and what it makes of it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Output {
    pub recipe: RecipeId,
    pub a_month: ByMonth<f32>,
    pub sent: SentBy,
    /// How well it is done there, 1 being as well as the recipe says. A few do it better.
    pub skill: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum SentBy { #[default] Cart, Boat, Rail, Lorry, Pipe }

/// What turns the wheels.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Power { #[default] Hands, Horses, Water, Wind, Steam, Engine, Wire }

/// A firm, for as long as anybody asks for it: its stone, and what it has while it is there ([`Life`]).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FirmLine {
    pub key: Key,
    pub name: String,
    pub home: TownId,
    pub founded: Day,
    pub gone: Option<Day>,
    /// These stay when it is gone, for what a house has lost is told for years after it has shut its doors (`knowing`): what it had in works and lost with them, as far as it still thinks of that, and all it owned before.
    pub lived: judging::Risked,
    pub had: f32,
    /// What its works brought beside what their founders' sums had said, by the kind of thing that they make.
    pub came: Vec<(Key, judging::Outcome)>,
    /// Read as if it stood here.
    pub now: Life<FirmNow>,
}

/// What a firm has that is there. One that is no more has none of it.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct FirmNow {
    pub works: Vec<WorksId>,
    pub coin: Coin,
    pub owes: Coin,
    pub worth: Coin,
    /// Coin that its works sent up to it in a year and that came in on its shares in others, less what it sent down. Not its profit: that is the sum of what its works earn (`WorksLine::earns`).
    pub earned: ByYear<Coin>,
    pub owners: Vec<(Party, u32)>,
}
base::nobody!(FirmNow);

impl std::ops::Deref for FirmLine {
    type Target = FirmNow;
    fn deref(&self) -> &FirmNow { &self.now }
}

/// A sort of work whose bill nobody knows before it is done.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum WorkSort { Way(WayKindId), Mine, Works }

/// How the bills of one sort came out, and how many of it were ever finished here.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct CameTo { pub sort: WorkSort, pub times: f32, pub built: u32 }

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ProjectLine {
    pub key: Key,
    pub for_whom: Party,
    pub town: TownId,
    pub what: crate::ProjectWhat,
    pub site: Option<SiteId>,
    /// The day of the plan, and that on which the work began. Between the two it looks for coin and ground, and many a plan never gets further.
    pub since: Day,
    pub risen: Option<Day>,
    /// When it should be ready, as far as anybody can see.
    pub ready: Day,
    /// How far the work has come, 0 to 1; of what was given up, how far it had come by then.
    pub share_done: f32,
    pub bill: Coin,
    /// What has been paid out for it so far: ground, wages, and goods, those in its yard among them.
    /// The bill goes up and down with today's prices, and this does not.
    pub spent: Coin,
    /// What the asker reckons will come in for it once it runs, after everything it
    /// takes: what a works or a railway earns, or what a council sets aside. Lenders value it
    /// by this. Nought where nothing comes in, and it is wanted for itself.
    pub a_year: ByYear<Coin>,
    pub hands: f32,
    pub state: ProjectState,
}

impl ProjectLine {
    /// Has it left the paper? Where hardly a stone was laid there is nothing to be seen, nothing to be sold and nothing to be learnt from.
    pub fn has_walls(&self) -> bool { self.share_done > A_WALL }
}

/// The part of a work from which on something of it stands.
pub const A_WALL: f32 = 0.02;

/// Houses that somebody began and did not finish. Whoever builds the same on goes on from the walls.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct HalfLine {
    /// The work that was given up, for whoever would look at it.
    pub project: ProjectId,
    pub street: StreetId,
    pub build: BuildId,
    pub storeys: u8,
    pub count: u32,
    /// The part of the work that is still there, 0 to 1, and pounds asked for each house as it stands.
    pub done: f32,
    pub price: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProjectState { Waiting, Rising, Stopped, Finished, GivenUp }

/// Pipes or wires in the streets of a town, laid street by street by whoever sells what comes
/// through them, or by the council. They lie there whether or not anybody pays for them later.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NetLine {
    pub town: TownId,
    /// A metre of it: a gas main, a wire on poles, a sewer.
    pub build: BuildId,
    pub owner: Party,
    pub since: Day,
    pub metres: f32,
    /// In the order of their ids.
    pub streets: Vec<StreetId>,
    /// The share of the homes that have it before the door: in the town itself, and in its villages.
    pub reach: [f32; 2],
    /// How many homes those are.
    pub homes: f32,
    /// Pounds that a home pays for being joined. Nought where all pay for it by their rates.
    pub charge: ByYear<f32>,
}

/// Rails along the streets of a town, and how much is ridden on them. `building` has laid them for
/// the council and counts who rides; the town's carriers run the cars (`trade`).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct TramLine {
    pub town: TownId,
    pub link: LinkId,
    /// Kilometres that all who ride on it go together.
    pub km: ByDay<f32>,
}

/// All nets of one kind in one town, as a home there sees them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Led { pub reach: [f32; 2], pub charge: ByYear<f32>, pub owner: Party }

/// Something that comes to a town by a river, a canal or the sea, and will have to come another way or not
/// at all for some weeks, as in every usual year: whoever needs it then lays it in before.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct AheadLine {
    pub town: TownId,
    pub good: GoodId,
    /// Pounds to bring one measure in each month of a usual year, and today.
    pub by_month: [f32; 12],
    pub today: f32,
    /// The part of what is sold there that comes that way.
    pub part: f32,
}

/// A stretch of river that has come over its banks.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct FloodLine {
    pub reach: ReachId,
    pub began: Day,
    /// The night on which it had gone back. Whoever has to see what it did looks on the morning after.
    pub over: Option<Day>,
    /// Metres over the bank tonight, the most of this flood, and by how much that grew today.
    pub rise_m: f32,
    pub peak_m: f32,
    pub fresh_m: f32,
    /// The walls along it have kept it out so far.
    pub held: bool,
    /// Hectares of fields and grass that were under water, and pounds of what stood on them.
    pub ha: f32,
    pub lost: f32,
}

impl FloodLine {
    /// Did it go back last night? Everybody sees that on one morning only.
    pub fn is_just_over(&self, today: Day) -> bool { self.over.is_some_and(|d| d + 1 == today) }
}

/// A lake whose water is let down to the fields along a river in the dry months.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct DamLine { pub reach: ReachId, pub site: SiteId, pub m3: f32 }

/// Along one stretch of river: hectares that would pay for a ditch and have no water for one, what
/// they would bear more, in pounds, and the cubic metres a second that would take.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct ThirstLine { pub reach: ReachId, pub ha: f32, pub a_year: ByYear<f32>, pub m3_s: f32 }

/// A bank of earth along a stretch of river that keeps its floods out up to a height.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct WallLine {
    pub reach: ReachId,
    /// Only the streets of this town stand behind it; None where it shuts off the whole stretch.
    pub town: Option<TownId>,
    /// Who sees to it, and pays for it with what those behind it give.
    pub holder: Party,
    pub since: Day,
    pub high_m: f32,
    pub metres: f32,
    /// From where to where along the line of the river, and on which side. None: on both, from end
    /// to end.
    pub stands: Option<([f32; 2], bool)>,
    /// Metres from the river by which each of its ends turns back, up to ground as high as itself.
    pub back: [f32; 2],
    /// Where the land is flat all round there is no such ground, and the wall closes behind the houses.
    pub round: bool,
}

impl WallLine {
    /// Does whatever lies so far along the river, on that side of it, stand behind this wall?
    pub fn guards(&self, along_m: f64, left: bool) -> bool {
        is_behind(self.stands, along_m, left)
    }
}

/// The same of a wall that stands so along its river ([`WallLine::stands`]). In the figures in which its ends are written: a street past the lower end of the river lies at the very end of
/// the line, and that is some millimetres more than the same length written shorter.
pub fn is_behind(stands: Option<([f32; 2], bool)>, along_m: f64, left: bool) -> bool {
    stands.is_none_or(|(m, side)| side == left && (m[0]..=m[1]).contains(&(along_m as f32)))
}

/// What a tract bears and who gets it.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct TractLine {
    /// The town it sells in, and pounds to bring a tonne there.
    pub market: Option<TownId>,
    pub reach: f32,
    pub crops: Vec<(CropId, f32)>,
    pub herds: Vec<(HerdId, f32)>,
    /// Tonnes a hectare against a usual year, 1 being usual.
    pub harvest: f32,
    /// Goodness of the soil now, 0 to 1.
    pub soil: f32,
    pub timber_m3: f32,
    /// How much of its free ground lies under trees, 0 to 1: whoever clears some has so much to fell.
    pub thick: f32,
    pub wild: f32,
    pub fish: f32,
    pub hands: f32,
    /// Pounds a hectare, and what it is made of: sales, work, carriage, else.
    pub rent: ByYear<f32>,
    pub rent_parts: [ByYear<f32>; 4],
    /// The part of its farmed ground that families hold and work for themselves. The rest is the
    /// farm's that hires.
    pub own: f32,
    /// The size of one field here, in hectares, as its farm's age, machines and slope make
    /// it. How much is tilled is the sum of `crops`.
    pub field_ha: f32,
    pub machines: f32,
    /// Tonnes that go from here to town on the farms' own carts.
    pub carts: ByYear<f32>,
    /// Growing now, for the picture: the crop's own time from sown (0) to reaped (1).
    pub season: f32,
    pub snow: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Flow {
    pub good: GoodId,
    pub from: TownId,
    pub to: TownId,
    pub a_month: ByMonth<Amount>,
    pub coin: ByMonth<Coin>,
}

/// What went of one good between two towns in the last year, both ways together, the lower number first: tonnes and pounds. Sorted by the towns and the good.
/// Whoever lays something that stands for forty years goes by this, and not by [`Flow`], which is the last month alone.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct GoesBetween { pub towns: [TownId; 2], pub good: GoodId, pub tonnes: ByYear<f32>, pub coin: ByYear<f32> }

/// Journeys from one town to another. Whoever goes comes home again, by the same way.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Travel { pub from: TownId, pub to: TownId, pub a_month: ByMonth<f32> }

/// The weekly round of a town's carriers through its villages (treaty 59).
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CarterLine {
    /// Where the freight is paid. None while nobody carries here, or not before next week: then
    /// people carry themselves.
    pub purse: Option<PurseId>,
    /// Pounds for a tonne between the town and its villages, over the mean of the way.
    pub tonne: f32,
    /// Tonnes that villagers had brought out to them or taken to town.
    pub a_month: ByMonth<f32>,
    /// Kilometres in an hour that somebody comes who buys a seat in the town, from door to door.
    /// Nought where there is none that is faster than one's feet.
    pub seat_kmh: f32,
    /// Where those pay who go along themselves, over the sea, and those of other towns who have something brought from the market here. None where nobody carries. Unlike the round it is not shut while the carts are late.
    pub rides: Option<PurseId>,
}

/// How far a banking house has come, or how far it is gone.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Door {
    /// An attorney or a notary: he knows who has coin to spare and who wants some, writes the papers
    /// and minds them. He takes in no savings and lends nothing himself.
    #[default]
    Notary,
    /// A bank: it takes in savings, lends, and writes notes.
    Open,
    /// It owed more than it had. What it is owed is called in and shared out, over years.
    Shut,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BankLine {
    pub key: Key,
    pub town: TownId,
    /// Is it a bank already, or still an attorney who brings lenders and borrowers together; or has it shut its
    /// doors for good?
    pub door: Door,
    /// Coin and the notes of other banks.
    pub till: Coin,
    /// Its own notes that go from hand to hand, and that it owes to whoever has them.
    pub notes: Coin,
    /// All that borrowers owe it, and how much of that it does not expect to see again. The
    /// second is off what it owns already.
    pub lent: Coin,
    pub doubt: Coin,
    pub to_banks: Coin,
    pub owes_savers: Coin,
    pub own: Coin,
    pub pays: f32,
    pub asks: [f32; 2],
    /// How much it lends on a thing beside the usual. Less than 1 where a law caps interest below what the risk
    /// is worth, or where it has lost much on such loans; nought where it lends on none of them.
    pub lends: [f32; 2],
    /// The smallest loan of each kind for which it writes papers, in pounds.
    pub least: [f32; 2],
    pub lost: ByMonth<Coin>,
    /// The best plan it had no coin for.
    pub refused: Option<(Party, f32)>,
    pub stopped: bool,
    pub gone: Option<Day>,
    /// Of one that is no more: the house that took over what it had and owed.
    pub into: Option<BankId>,
    /// What it had lent, safely and on ventures, and what it kept with other banks, and what it lost of each, as far as it still thinks of that
    /// ([`BankLine::RISKS`]); and all it owned before it lost any of it.
    pub lived: [judging::Risked; 3],
    pub had: Coin,
}

impl BankLine {
    pub const RISKS: [judging::On; 3] = [judging::On::Safe, judging::On::Venture, judging::On::Bank];
    /// Can somebody go there today with their savings, or for a loan?
    pub fn serves(&self) -> bool { self.gone.is_none() && self.door == Door::Open && !self.stopped }
}

/// How somebody stands in trade, for whoever thinks of letting him have goods on trust, and for whoever would have some
/// from him.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct TrustLine {
    /// Since when it has been in the same hands, and the town it is at home in.
    pub since: Day,
    pub town: TownId,
    /// What it owes for goods, and what of that it could not pay on the day; and what others owe it.
    pub owes: Coin,
    pub late: Coin,
    pub owed: Coin,
    /// Pounds of goods that it usually buys, to work them up or to sell them on.
    pub a_month: ByMonth<Coin>,
    /// What it has beside what it owes: coin, stock, claims, and what its plant would fetch; of a family, what it earns until it pays.
    pub worth: Coin,
    /// A family pays when it has coin again, on pay day or after the harvest: so many days from now. Nought for a trade, which
    /// keeps to whatever is the custom of the house it buys from.
    pub slate: i32,
    /// How long it lets people wait, what it asks for a year of that, and how much more it would let stand out today.
    pub days: i32,
    pub asks: f32,
    pub lets: Coin,
}

impl Default for TrustLine {
    /// Of somebody in no trade. He buys nothing, lets nobody have anything, and is trusted by nobody.
    fn default() -> Self { TrustLine { since: Day::default(), town: TownId(0), owes: Coin::NONE, late: Coin::NONE, owed: Coin::NONE, a_month: ByMonth::NONE, worth: Coin::NONE, slate: 0, days: 0, asks: 0.0, lets: Coin::NONE } }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct LawLine {
    /// Which answer is in force, and since when.
    pub answer: u8,
    pub since: Day,
    pub by_hand: bool,
    /// For every answer, what each kind of living would have paid (below nought) or got
    /// last year, a head. The order is that of [`LivesOn`].
    pub would: Vec<[ByYear<f32>; LIVINGS.len()]>,
    /// For every answer, the pounds that would have changed hands by it last year, also between two who
    /// live in one way.
    pub moves: Vec<ByYear<f32>>,
    /// The part of the people among whom it is kept: a law goes as far as somebody is paid to uphold it. And
    /// the towns in which nobody does.
    pub kept: f32,
    pub loose: Vec<TownId>,
}

/// Among the effects of the laws: by how much the four taxes stand above or below the numbers that the laws give them, all in step.
pub const TAX_LEVEL: &str = "law.tax.level";
/// And there: what a tax would take of a pound under one of its answers, everything else being as it is.
pub fn would_take(law: &str, answer: &str) -> String { format!("{TAX_LEVEL}.{law}.{answer}") }

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct TreasuryLine {
    pub coin: Coin,
    /// What of that is not spoken for: not the pay of its own clerks and judges for the next weeks, and nothing that it
    /// lays by or has borrowed for the towns. Whoever builds in its name spends out of this.
    pub free: Coin,
    pub owes: Coin,
    pub took: Vec<(Why, ByMonth<Coin>)>,
    pub spent: Vec<(Why, ByMonth<Coin>)>,
    pub seat: Option<TownId>,
    pub hands: f32,
    /// How far people can count on a court to make somebody pay or hand over: 1 where there are
    /// judges enough, 0 where there have been none for years.
    pub court: f32,
    /// The part of all taxes and payments that its own clerks see to: 1 where it has as many as it needs.
    pub clerks: f32,
    /// What its mint gives for a measure of silver, at the seat: a pound is so many grams of it, so that never
    /// changes, and whoever has silver there asks no less ([`Board::mints`]).
    pub mint: Option<(GoodId, Price)>,
}

/// `water`, `drains`, `schools` and `beds` are shares of what the town needs: 0 is none and
/// 1 enough for everybody in it. `schools` counts only places that all pay for.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct CouncilLine {
    pub stands: bool,
    pub coin: Coin,
    /// Of what rooms, farmland and the ground of works are worth in rent, for all that it does but feeding the poor.
    pub rate: f32,
    /// Pounds that this brings, by what of it comes in. Whoever lends to the town goes by it.
    pub brings: ByYear<Coin>,
    /// What it gives back, to each head alike, where the rate is nothing and more lies in the chest than a year asks of it.
    pub gives_back: ByYear<Coin>,
    pub poor: PoorLine,
    pub water: f32,
    pub drains: f32,
    pub lamps: Option<GoodId>,
    pub schools: f32,
    pub beds: f32,
    pub parks_m2: i64,
    /// Shares of what the town would use, as above, of what stands and has its people: constables
    /// on their round, lit streets, stalls under a roof, seats in church, parks, and books.
    pub watch: f32,
    pub lit: f32,
    pub market: f32,
    pub church: f32,
    pub park: f32,
    pub library: f32,
    /// What all that it keeps is worth to those who live there, as a share of a living.
    pub worth: f32,
    /// How far people here count on a constable to see that a law is kept, 0 to 1. `watch` is how many
    /// of them are on their round today.
    pub order: f32,
    pub public: Vec<(BuildId, SiteId, i16)>,
}

/// Something that would be worth more to a town than it costs, as whoever builds has drawn it up, and for which its council has
/// not the coin today: pounds for all of it, and pounds that everybody together has of it, less its upkeep. The council holds it against whatever
/// else it could wish for, and lays by for the best ([`crate::Call::GoAhead`]).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct TownWork { pub town: TownId, pub what: TownWorkWhat, pub cost: Coin, pub gains: ByYear<Coin>, pub since: Day }

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum TownWorkWhat {
    /// A quay, a dock or a port.
    Quay,
    /// Rails in the streets.
    Tram,
}

/// Those of a town who cannot buy their bread, as the overseers found them this week. Stands also where no council does and where the
/// law feeds nobody.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PoorLine {
    /// People who have neither the bread in the house nor the coin for it, and how many of them are given it.
    pub lacks: f32,
    pub fed: f32,
    /// What they are given, and the rate for it, on the same as the other.
    pub gives: ByWeek<Coin>,
    pub rate: f32,
    /// What a million kilocalories of the cheapest food cost of which there is enough for them.
    pub bread: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct PaidLine { pub from: Who, pub to: Who, pub why: Why, pub coin: ByMonth<Coin> }

/// Which ware was paid for, where coin went for one.
pub fn bought(why: &Why) -> Option<WareId> { if let Why::Bought(ware) = why { Some(*ware) } else { None } }

/// Whose a purse is: everybody who can have one. Of nobody are those of the dead and of what was wound up, until somebody has inherited them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Whose { Families, Shops, Works, Merchants, Farms, Banks, Sites, Menders, Lines, Councils, State, Nobody }

impl Whose {
    pub const ALL: [Whose; 12] = [Whose::Families, Whose::Shops, Whose::Works, Whose::Merchants, Whose::Farms, Whose::Banks, Whose::Sites, Whose::Menders, Whose::Lines, Whose::Councils, Whose::State, Whose::Nobody];
    /// Under what name it stands on a page and in the record: `coin_farms`, and `still_farms` for what lies still.
    pub fn name(self) -> &'static str {
        ["families", "shops", "works", "merchants", "farms", "banks", "building", "menders", "lines", "councils", "state", "nobody"][self as usize]
    }
    /// May coin lie there for years? In people's own drawers, where there is no bank or none that they trust; and a bank holds what others may come for.
    pub fn may_lie(self) -> bool { matches!(self, Whose::Families | Whose::Banks) }
}

/// Coin of one kind of owner: all that lies in their purses, what of that has never gone out for a year, what they have at banks beside it, and in how many purses there is any.
/// And what they owe: on loans, with the interest, and for goods had on trust, whoever it is owed to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Lies { pub coin: Coin, pub still: Coin, pub at_bank: Coin, pub purses: u32, pub owes: Coin }

/// Whose all the coin is, in the order of [`Whose::ALL`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CoinLies { pub of: [Lies; 12] }
impl std::ops::Index<Whose> for CoinLies { type Output = Lies; fn index(&self, w: Whose) -> &Lies { &self.of[w as usize] } }
impl CoinLies {
    /// Pounds that have not moved for a year where they should have ([`Whose::may_lie`]).
    pub fn stuck(&self) -> f64 { Whose::ALL.iter().filter(|w| !w.may_lie()).map(|w| self[*w].still.to_f64()).sum() }
    pub fn all(&self) -> f64 { self.of.iter().map(|l| l.coin.to_f64()).sum() }
}

/// Kinds of payer, for the flows of coin.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Who { People(LivesOn), Works, Merchants, Banks, Councils, State, Projects, Hand, Nobody }

/// What ideas and laws change beside ways of making. A rule asks by name; where nobody
/// changed anything the answer is 1 for a multiplier and None for a setting.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Effects {
    /// For the whole region, and for single towns. Sorted by name.
    pub region: Vec<EffectLine>,
    pub towns: Table<TownId, Vec<EffectLine>>,
}
/// What is changed, of what where not of all of it, and how.
pub type EffectLine = (String, Option<String>, Change);
/// Does a line of this name come from a law, and not from an idea?
pub fn is_law(name: &str) -> bool { name.starts_with("law.") }

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Change { Times(f64), To(f64) }

/// The name under which a law keeps work for people, with a trade or a task as its `of`.
const KEPT: &str = "law.kept_work";

impl Effects {
    /// The product of everything that multiplies `what`, for the region and this town.
    pub fn times(&self, town: Option<TownId>, what: &str, of: Option<&str>) -> f64 {
        // What was said without an `of` holds for every one of them.
        let meant = |e: &&EffectLine| e.0 == what && (e.1.is_none() || e.1.as_deref() == of);
        self.region
            .iter()
            .chain(town.and_then(|t| self.towns.get(t)).into_iter().flatten())
            .filter(meant)
            .fold(1.0, |all, e| if let Change::Times(n) = e.2 { all * n } else { all })
    }
    /// The last setting of `what`, the town's before the region's.
    pub fn to(&self, town: Option<TownId>, what: &str, of: Option<&str>) -> Option<f64> {
        let last = |list: &[EffectLine]| {
            list.iter().rev().filter(|e| e.0 == what && (e.1.is_none() || e.1.as_deref() == of)).find_map(|e| match e.2 {
                Change::To(n) => Some(n),
                Change::Times(_) => None,
            })
        };
        town.and_then(|t| self.towns.get(t)).and_then(|list| last(list)).or_else(|| last(&self.region))
    }
    /// Is there a law here that keeps any work for people?
    pub fn keeps_any(&self, town: TownId) -> bool {
        let kept = |e: &EffectLine| e.0 == KEPT && matches!(e.2, Change::To(n) if n >= 1.0);
        self.region.iter().chain(self.towns.get(town).into_iter().flatten()).any(kept)
    }
    /// Does the law keep this work for people: all that a trade does, or one kind of work
    /// whoever does it? No machine may be given it then, however cheap it is (design page 12).
    pub fn keeps(&self, town: TownId, trade: &str, task: Option<Task>) -> bool {
        let named = |of: &str| self.to(Some(town), KEPT, Some(of)).is_some_and(|n| n >= 1.0);
        self.keeps_any(town) && (named(trade) || task.is_some_and(|t| named(t.name())))
    }
}

/// Hours a machine now does of what hands could, by task. For the People page.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Taken { pub task: Task, pub share: f32 }
