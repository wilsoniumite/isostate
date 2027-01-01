//! Whose page is whose.
//!
//! At night the board is taken apart ([`Board::taken_apart`]): each of the nine parts is lent its own pages to write and nothing else, so nobody can write on another's page, and
//! several can write at once. Whatever a part reads of the others while they write is lent to it beside them and stands in the signature of its `post`, with the night
//! of which it is. In which order they write, and who of them at once, says `world` (`parts.rs`).
//!
//! Four pages have lines of several parts on them. Who trusts whom ([`Board::trust`]), who has ended ([`Board::over`]), who uses what ([`Board::uses`]) and what
//! somebody would have ([`Board::would_have`]): of these each hands in his own lines, and they are put together when all have written ([`Apart::put_together`]), in one order,
//! whoever was sooner. And what ideas and laws change ([`Effects`]) is written by `state` and by `knowing` in turn, each through a door that lets him touch only his own lines
//! ([`EffectLines`]).
//!
//! Whoever adds a page to the board has to say here whose it is, or it does not compile.

use crate::*;
use std::ops::Deref;
use std::sync::Arc;
use ways::{Detours, Rates, RoutesFrom};

/// The board at night, taken apart.
pub struct Apart<'b> {
    pub state: StatePages<'b>,
    pub knowing: KnowingPages<'b>,
    pub towns: TownsPages<'b>,
    pub people: PeoplePages<'b>,
    pub works: WorksPages<'b>,
    pub fields: FieldsPages<'b>,
    pub trade: TradePages<'b>,
    pub building: BuildingPages<'b>,
    pub banks: BanksPages<'b>,
    /// By `state` and `knowing`.
    pub effects: EffectsPage<'b>,
    /// By `fields` before all its others, for merchants read it while those are written.
    pub off_land: &'b mut Table<TownId, Vec<OffLand>>,
    trust: &'b mut Vec<(Party, TrustLine)>,
    over: &'b mut Vec<(Party, Day)>,
    uses: &'b mut Table<TownId, Vec<UseLine>>,
    would_have: &'b mut Table<TownId, Vec<WouldHave>>,
}

pub struct StatePages<'b> {
    pub laws: &'b mut Table<LawId, LawLine>,
    pub treasury: &'b mut TreasuryLine,
    pub councils: &'b mut Table<TownId, CouncilLine>,
    /// To hand in: councils that have ended, and when.
    pub over: Vec<(TownId, Day)>,
}

pub struct KnowingPages<'b> {
    day: Day,
    pub known: &'b mut Cross<TownId, IdeaId, Known>,
    /// All but what the markets said, which the world notes down.
    pub hearing: &'b mut Hearing,
    pub lodes: &'b mut Table<BedId, LodeLine>,
    today: &'b mut Arc<Today>,
    /// To hand in.
    pub uses: Uses<'b>,
}

pub struct TownsPages<'b> {
    pub towns: &'b mut Table<TownId, TownLine>,
    pub villages: &'b mut Table<VillageId, VillageLine>,
    pub lane_of: &'b mut Table<StreetId, Option<VillageId>>,
    pub belongs: &'b mut Arc<Table<TractId, Option<VillageId>>>,
    pub live: &'b mut Table<TractId, [f32; 2]>,
    pub cabins: &'b mut Table<TownId, Vec<CabinLine>>,
    pub farm_homes: &'b mut Table<TownId, FarmHomes>,
    pub at_home: &'b mut Table<GroupId, [f32; 3]>,
    pub houses_for_sale: &'b mut Table<TownId, Vec<HouseLine>>,
}

pub struct PeoplePages<'b> {
    /// What an ordinary home has ([`Measure::home`]).
    pub home: &'b mut f64,
    pub groups: &'b mut Table<GroupId, GroupLine>,
    pub living: &'b mut Table<TownId, LivingLine>,
    pub wishes: &'b mut Table<TownId, Vec<WishLine>>,
    pub dearer: &'b mut f32,
    /// To hand in.
    pub trust: Vec<(GroupId, TrustLine)>,
    pub uses: Uses<'b>,
}

pub struct WorksPages<'b> {
    pub works: &'b mut Table<WorksId, WorksLine>,
    pub firms: &'b mut Table<FirmId, FirmLine>,
    pub mills: &'b mut Table<ReachId, MillLine>,
    pub commons: &'b mut Vec<CommonLine>,
    pub at_table: &'b mut Vec<(DealId, f32, f32)>,
    pub crafts: &'b mut Vec<CraftLine>,
    /// To hand in.
    pub trust: Vec<(WorksId, TrustLine)>,
    pub uses: Uses<'b>,
    pub would_have: Wanted,
}

pub struct FieldsPages<'b> {
    pub tracts: &'b mut Table<TractId, TractLine>,
    pub afield: &'b mut Table<TractId, AfieldLine>,
    pub yards: &'b mut Table<TownId, YardLine>,
    pub holdings: &'b mut Vec<HoldLine>,
    pub board_wages: &'b mut Vec<(DealId, f32)>,
    pub to_farm: &'b mut Table<TownId, ToFarm>,
    pub ditches: &'b mut Vec<f32>,
    pub ice: &'b mut Vec<f32>,
    pub carries: &'b mut Vec<f32>,
    pub floods: &'b mut Vec<FloodLine>,
    pub thirst: &'b mut Vec<ThirstLine>,
    /// To hand in: the farms of each town.
    pub trust: Vec<(TownId, TrustLine)>,
    pub uses: Uses<'b>,
    pub would_have: Wanted,
}

pub struct TradePages<'b> {
    /// What the markets said, by the world, with what it is worth to those who use it, by merchants.
    pub wares: WaresPage<'b>,
    pub rates: &'b mut Rates,
    pub routes: &'b mut Table<TownId, Arc<RoutesFrom>>,
    pub detours: &'b mut Table<TownId, Arc<Detours>>,
    pub ahead: &'b mut Vec<AheadLine>,
    pub reach: &'b mut Arc<Table<TractId, ways::Reaching>>,
    pub flows: &'b mut Vec<Flow>,
    pub travels: &'b mut Vec<Travel>,
    pub carters: &'b mut Table<TownId, CarterLine>,
    /// To hand in: merchant houses, and with them carriers that have ended.
    pub trust: Vec<(MerchantId, TrustLine)>,
    pub over: Vec<(MerchantId, Day)>,
}

pub struct BuildingPages<'b> {
    pub projects: &'b mut Table<ProjectId, ProjectLine>,
    pub half_built: &'b mut Vec<HalfLine>,
    pub came_to: &'b mut Vec<CameTo>,
    pub nets: &'b mut Vec<NetLine>,
    pub trams: &'b mut Vec<TramLine>,
    pub buses: &'b mut Vec<TramLine>,
    pub wells: &'b mut Option<Vec<VillageId>>,
    pub walls: &'b mut Vec<WallLine>,
    pub dams: &'b mut Vec<DamLine>,
    pub town_lakes: &'b mut Vec<(TownId, f32)>,
    pub town_works: &'b mut Vec<TownWork>,
    pub goes_between: &'b mut Vec<GoesBetween>,
    pub menders: &'b mut Vec<ProjectId>,
    /// To hand in: companies and menders' yards that have ended.
    pub over: Vec<(ProjectId, Day)>,
}

pub struct BanksPages<'b> {
    pub banks: &'b mut Table<BankId, BankLine>,
}

/// Who uses what in the towns that somebody has looked over today.
pub type Uses<'b> = Vec<(TownId, &'b [UseLine])>;
/// And what machines would pay whom there: how many of each good, and for how many pounds.
pub type Wanted = Vec<(TownId, Vec<(GoodId, f64, f64)>)>;

impl Board {
    /// Lends every part its own pages for the night.
    pub fn taken_apart(&mut self) -> Apart<'_> {
        // Every page by its name, so that a new one is forgotten nowhere. Of those that nobody is lent the world is the writer, or `cost`.
        let Board {
            day, measure, towns, villages, lane_of, belongs, wares, costs: _, known, hearing, uses, would_have, lodes, groups, living, wishes, dearer, works, firms, mills, commons, projects,
            half_built, came_to, nets, trams, buses, tracts, afield, yards, holdings, board_wages, at_table, crafts, off_land, to_farm, ditches, ice, carries, floods, wells, walls, dams, town_lakes,
            town_works, goes_between, thirst, rates, routes, detours, ahead, reach, live, cabins, farm_homes, at_home, houses_for_sale, flows, travels, carters, trust, orders: _, banks, laws,
            treasury, councils, lies: _, over, menders, effects, paid: _, leaves: _, leaves_by: _, stuffs: _, matter: _, today,
        } = self;
        Apart {
            state: StatePages { laws, treasury, councils, over: Vec::new() },
            knowing: KnowingPages { day: *day, known, hearing, lodes, today, uses: Vec::new() },
            towns: TownsPages { towns, villages, lane_of, belongs, live, cabins, farm_homes, at_home, houses_for_sale },
            people: PeoplePages { home: &mut measure.home, groups, living, wishes, dearer, trust: Vec::new(), uses: Vec::new() },
            works: WorksPages { works, firms, mills, commons, at_table, crafts, trust: Vec::new(), uses: Vec::new(), would_have: Vec::new() },
            fields: FieldsPages { tracts, afield, yards, holdings, board_wages, to_farm, ditches, ice, carries, floods, thirst, trust: Vec::new(), uses: Vec::new(), would_have: Vec::new() },
            trade: TradePages { wares: WaresPage(wares), rates, routes, detours, ahead, reach, flows, travels, carters, trust: Vec::new(), over: Vec::new() },
            building: BuildingPages { projects, half_built, came_to, nets, trams, buses, wells, walls, dams, town_lakes, town_works, goes_between, menders, over: Vec::new() },
            banks: BanksPages { banks },
            effects: EffectsPage(effects),
            off_land,
            trust,
            over,
            uses,
            would_have,
        }
    }
}

impl Apart<'_> {
    /// Puts the lines together that several have handed in. All have written by now: whose line is missing here trusts nobody, and has not ended.
    pub fn put_together(self) {
        let Apart { state, knowing, people, works, fields, trade, building, trust, over, uses, would_have, .. } = self;
        trust.clear();
        trust.extend(people.trust.into_iter().map(|l| (Party::Group(l.0), l.1)));
        trust.extend(fields.trust.into_iter().map(|l| (Party::Farms(l.0), l.1)));
        trust.extend(works.trust.into_iter().map(|l| (Party::Works(l.0), l.1)));
        trust.extend(trade.trust.into_iter().map(|l| (Party::Merchant(l.0), l.1)));
        trust.sort_unstable_by_key(|l| l.0);
        over.clear();
        over.extend(trade.over.into_iter().map(|l| (Party::Merchant(l.0), l.1)));
        over.extend(state.over.into_iter().map(|l| (Party::Council(l.0), l.1)));
        over.extend(building.over.into_iter().map(|l| (Party::Project(l.0), l.1)));
        over.sort_unstable();
        for (who, lines) in [(Users::All, knowing.uses), (Users::Homes, people.uses), (Users::Works, works.uses), (Users::Farms, fields.uses)] {
            for (town, lines) in lines { put_uses(uses, town, who, lines); }
        }
        for (who, lines) in [(Users::Works, works.would_have), (Users::Farms, fields.would_have)] {
            for (town, lines) in lines { put_would_have(would_have, town, who, lines.into_iter()); }
        }
    }
}

impl KnowingPages<'_> {
    /// How old news is, as soon as it is written who hears whom: whoever writes after that asks it for every good and every two towns. Of so many towns.
    pub fn look_who_hears(&mut self, towns: usize) { Arc::make_mut(self.today).hears_anew(self.day, self.hearing, towns); }
    /// For whoever writes after that.
    pub fn hears(&self, towns: usize) -> Hears<'_> { Hears { day: self.day, towns, hearing: self.hearing, today: self.today } }
}

/// The prices of tonight, on which only what the merchants reckon can still be written.
pub struct WaresPage<'b>(&'b mut Cross<TownId, WareId, WareLine>);
impl Deref for WaresPage<'_> {
    type Target = Cross<TownId, WareId, WareLine>;
    fn deref(&self) -> &Self::Target { self.0 }
}
impl WaresPage<'_> {
    pub fn worth(&mut self, town: TownId, ware: WareId, worth: Option<Price>) { self.0[(town, ware)].worth = worth; }
    pub fn fetches(&mut self, town: TownId, ware: WareId, fetches: Option<Price>) { self.0[(town, ware)].fetches = fetches; }
}

/// What ideas and laws change: one page that two write.
pub struct EffectsPage<'b>(&'b mut Effects);
impl Deref for EffectsPage<'_> {
    type Target = Effects;
    fn deref(&self) -> &Effects { self.0 }
}
impl EffectsPage<'_> {
    pub fn of_laws(&mut self) -> EffectLines<'_> { EffectLines { all: self.0, laws: true } }
    pub fn of_ideas(&mut self) -> EffectLines<'_> { EffectLines { all: self.0, laws: false } }
}

/// Those lines of it that come from laws, or those that come from ideas, to be written. All of it can be read.
pub struct EffectLines<'b> { all: &'b mut Effects, laws: bool }
impl Deref for EffectLines<'_> {
    type Target = Effects;
    fn deref(&self) -> &Effects { self.all }
}
impl EffectLines<'_> {
    pub fn grow_to(&mut self, towns: usize) { self.all.towns.grow_to(towns, Vec::new()); }
    /// How many lines of this kind stand there, for the region or for a town.
    pub fn many(&self, town: Option<TownId>) -> usize {
        let page = town.map_or(&self.all.region, |t| &self.all.towns[t]);
        page.iter().filter(|l| is_law(&l.0) == self.laws).count()
    }
    /// Writes them anew.
    pub fn put(&mut self, town: Option<TownId>, lines: impl ExactSizeIterator<Item = EffectLine>) {
        if lines.len() == 0 && self.many(town) == 0 { return; }
        let page = match town { Some(t) => &mut self.all.towns[t], None => &mut self.all.region };
        page.retain(|l| is_law(&l.0) != self.laws);
        page.extend(lines);
        // Even, so that settings of one name stay in the order in which they came.
        page.sort_by(|a, b| a.0.cmp(&b.0));
    }
}
