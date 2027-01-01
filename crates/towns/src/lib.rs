//! How towns begin, grow and empty (design page 14, and TOY.md for how many there are).
//!
//! Knows: each town and each village, its name and its reason, its market area, streets,
//! houses and who owns them; what the ground in it is worth.
//! Does not know: what the works in it make.
//! Decides: which village is worth a market and of what kind, where a street goes, whether a
//! house or a storey more will pay, which houses come down.
//! Offers: rooms, town ground. Wants: ground, projects.
//! Writes: `towns`.
//!
//! # How it goes together
//!
//! | File | Says |
//! |---|---|
//! | `plan` with `feeds`, `halves`, `markets` | the old country of the first day |
//! | `ages` | the past of an old town, street by street and house by house |
//! | `sample` | a town of any size and year, for looking at |
//! | `premises` | in such a town, the houses of shops and offices |
//! | `place`, `name` | what a place has to offer, and what it is called |
//! | `homes`, `worth` | what each home costs to build, keep and warm; what being near is worth |
//! | `round` | a town looked at afresh, four times a year |
//! | `rooms` | letting homes and shops |
//! | `wear` | which houses are worth mending, and which fall |
//! | `farmsteads` | houses that stand among the fields, and what a family can put up by itself |
//! | `sale` | houses in the streets in which their owner lives, and which a landlord would sell |
//! | `purses` | who has coin for a house, and where it brings him most |
//! | `streets`, `layout` | what a place offers whoever builds there, what is replaced, and along which line a street is laid |
//! | `cottages` | rows that a works far from any rooms puts up for its hands |
//! | `lofts` | homes in old walls that stand empty |
//! | `pays` | what a room lets for beside what one costs to build, for whoever asks why so many are begun |
//! | `carting` | what a tonne takes on the way to market, in the carter's and the horse's own hours |
//! | `villages` | the villages, who lives where, and raising one of them to a market |
//! | `founders` | who pays for a market hall, who comes to deal there, and who keeps a market that stands |
//! | `ground`, `life` | leases; what a market saves; market areas, keeping and ending |
//!
//! # What keeps it still
//!
//! Each street, each town, each piece of land and each purse has a day of its own in the year. Rents
//! move with what landlords ask, and they can wait. Builders count all the rooms that
//! somebody has begun, and begin none for which doors and glass would not come in time. Ground is worth what being near is worth in ordinary times, not in a
//! year without rooms. And founding, keeping and ending a town are one sum, so a town that
//! was worth beginning is not given up the year after.
//!
//! # Three kinds of place
//!
//! A **village** trades at the prices of the town whose land it lies on. A **post** is a
//! market of its own where nobody can reach a town: a row of the table of towns like any
//! other, but small, and without a council. A **town** is a full market. How many there are
//! of each comes out of the sum and is written nowhere.
//!
//! # What others can count on
//!
//! * Homes that `building` has finished stand in their street on the day after they are
//!   called out, empty and to let, and it is told from here (treaty 1).
//! * When a street or a whole town comes under another, the land has it that way too.
//! * All the land of a town that begins or ends is called out with `Call::District`.
//!   Otherwise that is done here only for land nobody works.
//! * A town that the player has ended is not founded again by anybody else.
//! * People of a town are those whose rooms are in its own streets; whoever rents in one of
//!   its villages is of the country, whatever they live from (treaty 45).

mod ages;
mod card;
mod cottages;
mod carting;
mod edit;
mod farmsteads;
mod feeds;
mod first;
mod founders;
mod given;
mod ground;
mod halves;
mod homes;
mod layout;
mod life;
mod lofts;
mod markets;
mod memory;
mod name;
mod pays;
mod place;
mod plan;
mod premises;
mod purses;
mod rooms;
mod sale;
mod sample;
mod round;
mod streets;
mod tally;
mod today;
mod villages;
mod wear;
mod worth;

pub use feeds::Harvest;
pub use given::{FRONTIER_KM, GIVENS, HEADS_A_HAND, IN_TOWNS};
pub use pays::RoomsPay;
pub use premises::Premises;
pub use sample::{Laidout, Sample, SampleYard, Stands, people_in, sample};
pub use tally::{Tally, TownTally};

use base::keep::Unreadable;
use base::*;
use board::{Call, Card, Done, EditWhat, GroupLine, Happening, Look, Night, Opening, Part, ProjectWhat, Thing, TownLine, TownsPages, Tray, VillageLine, What};
use land::{GroundAct, GroundDone, Houses};
use memory::*;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use today::Today;
use ways::WayDone;

/// All that this part remembers. Its insides are its own.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Towns {
    towns: Table<TownId, Town>,
    /// Which town each tract sells in. The land keeps no such list.
    sells: Table<TractId, Option<TownId>>,
    streets: Table<StreetId, Option<Along>>,
    villages: Table<VillageId, Village>,
    /// To which village or town each piece of land belongs ([`Board::belongs`]).
    belongs: Arc<Table<TractId, Option<VillageId>>>,
    /// Hours of common work for a tonne and a kilometre on a worn track, and for putting it on
    /// and off: the mean of some years ([`carting`]).
    fares: Option<[f64; 2]>,
    /// The two nearest markets of every tract over the ground, as when one last began or
    /// ended. It is kept with a game: tracts have been cut since, and looked up again it would
    /// not be the same.
    walks: markets::Walks,
    /// Asked for, and not answered yet.
    asked: BTreeMap<u32, Asked>,
    asks: u32,
    /// Houses of the first day that have no owner yet.
    waiting: Vec<Waiting>,
    /// Who lives where, for the board: worked out every day.
    #[serde(skip)]
    live: Table<TractId, [f32; 2]>,
    /// What a family could put up by itself on the land of each town, and until the country is laid out the
    /// two kinds of house that stand on its farms.
    cabins: Table<TownId, Vec<board::CabinLine>>,
    #[serde(skip)]
    first_farms: Vec<farmsteads::Farmhouses>,
    /// Households that have their work where there is no bed for them, by town.
    no_bed: Table<TownId, farmsteads::Unhoused>,
    /// Houses that landlords would sell, by town.
    for_sale: Table<TownId, Vec<board::HouseLine>>,
    /// Works that cannot fill their posts and ask for rooms by the gate.
    needs: Vec<cottages::Needs>,
    /// What rivers and ores give to whom. It follows from the land.
    #[serde(skip)]
    offers: Arc<place::Offers>,
    /// Leases of yesterday.
    fresh: Vec<Fresh>,
    called: Vec<Called>,
    /// What became of the houses that were begun in the last years, and in what time.
    stood: Vec<Stood>,
    /// The largest towns, in order.
    large: Vec<TownId>,
    /// Pounds of those who would build with them if only they could have doors, straw or glass for it: they ask again on every market day.
    would_build: BTreeMap<Party, f32>,
    /// Works that stand cold, and what is asked for them.
    #[serde(skip)]
    old_works: BTreeMap<WorksId, Coin>,
    /// Walls that somebody has bought and that still stand on the board as for sale: he pays today, and whoever has them hears of it tomorrow.
    walls_bought: Vec<(WorksId, Day)>,
    /// Where the player has ended a town.
    shut: Vec<Spot>,
    /// The day the old country was laid out, and evenings since then on which its houses have not yet all
    /// had their owners and their tenants.
    began: Day,
    #[serde(skip)]
    laid: Option<u8>,
    #[serde(skip)]
    lanes_of_old: Option<first::LanesOfOld>,
}

/// What one town does on one day, reckoned beside all the others.
#[derive(Default)]
struct TownDay { tray: Tray, letting: Option<rooms::Letting>, round: Option<round::Round>, asks_itself: bool }

impl Towns {
    /// As it stands when the old country is laid out. Purses, stores and sites are asked
    /// for on the tray like everything else.
    pub fn open(look: &Look, opening: &Opening, tray: &mut Tray) -> Self { first::open(look, opening, tray) }

    /// The market in which a piece of land sells from today, whoever says so.
    pub fn sells_in(&self, tract: TractId) -> Option<TownId> { self.sells.get(tract).copied().flatten() }

    /// Keeps a question until its answer comes, and gives it a number.
    fn ask(&mut self, what: Asked) -> u32 {
        self.asks = (self.asks + 1) % (TAGS - 1);
        let tag = TAGS + self.asks;
        self.asked.insert(tag, what);
        tag
    }

    fn lay(&mut self, tray: &mut Tray, who: Party, line: Line, new: NewStreet) {
        let (town, plan, half_m, deep_m) = (new.town, new.plan, new.half_m, new.deep_m);
        let tag = self.ask(Asked::Street(Box::new(new)));
        tray.ground(who, tag, GroundAct::LayStreet { town, line, plan, half_m, deep_m });
    }

    fn enter_deed(&mut self, day: Day, id: Option<StreetId>, d: streets::Deed, tray: &mut Tray) {
        tray.join(d.tray);
        for w in d.walls {
            self.old_works.remove(&w);
            self.walls_bought.push((w, day));
        }
        self.called.extend(d.called);
        for (who, line, new) in d.lay { self.lay(tray, who, line, new); }
        if let (Some(id), Some(c)) = (id, d.clearing) {
            if let Some(a) = self.streets.get_mut(id).and_then(|a| a.as_mut()) { a.clearing = Some(c); }
        }
    }

    fn count(&mut self, look: &Look, today: &Today) {
        for (id, t) in self.towns.iter_mut() {
            // Before the first board is written the plan is all there is to go by.
            if look.board.groups.is_empty() { continue; }
            let all = today.heads.get(id.index()).copied().unwrap_or_default();
            t.people = all;
            if let Some(o) = today.out.get(id.index()) { t.out = *o; }
            t.country = today.country.get(id.index()).map_or(0, |n| (n.round() as u32).min(all));
            // Of the town itself, as it is told everywhere: those on its land are no part of its size.
            if t.counted && t.own() > t.most.0 { t.most = (t.own(), look.day); }
        }
    }

    fn towns_day(&mut self, look: &Look, today: &Today, tray: &mut Tray) {
        let ids: Vec<TownId> = self.towns.iter().filter(|(id, t)| t.stands() && today::posted(look, *id)).map(|t| t.0).collect();
        let me: &Towns = self;
        let days: Vec<TownDay> = ids
            .par_iter()
            .map(|id| {
                let id = *id;
                let t = &me.towns[id];
                let mut d = TownDay::default();
                let w = today.wares;
                let meets = rooms::Meets { homes: look.meets(id, w.home), shops: look.meets(id, w.shop), lanes: look.meets(id, w.lane) };
                if meets.homes || meets.shops || meets.lanes { d.letting = Some(rooms::market(me, look, today, id, meets)); }
                if look.meets(id, w.works_ground) { ground::offer(me, look, id, true, w.works_ground, &mut d.tray); }
                if look.meets(id, w.town_ground) { ground::offer(me, look, id, false, w.town_ground, &mut d.tray); }
                // A town that found nothing to build with looks again before long.
                let in_vain = || t.homes.is_empty() && look.turn(t.key, 7, "is there anything to build with");
                if t.looked.is_none() || look.turn(t.key, round::EVERY, "a look round the town") || in_vain() { d.round = round::look_round(me, look, today, id); }
                d.asks_itself = look.turn(t.key, 365, "is the market worth its keep");
                d
            })
            .collect();
        let mut asks = Vec::new();
        for (id, d) in ids.iter().copied().zip(days) {
            tray.join(d.tray);
            if let Some(l) = d.letting { self.enter_letting(look, id, l, tray); }
            if let Some(r) = d.round {
                self.enter_round(look, id, r, tray);
                self.overtakes(look, id, tray);
            }
            if d.asks_itself { asks.push(id); }
        }
        // Only when all that was reckoned by this morning's lists is entered: a market that ends hands on its streets with their leases, and whoever gets them may have
        // let rooms today.
        for id in asks { if self.towns[id].stands() { self.stays(look, today, id, tray); } }
    }

    fn streets_day(&mut self, look: &Look, today: &Today, tray: &mut Tray) {
        let me: &Towns = self;
        let year = look.turns(365, "a street's year");
        let deeds: Vec<(StreetId, streets::Deed)> = me
            .streets
            .rows()
            .par_iter()
            .enumerate()
            .filter(|(_, a)| a.is_some())
            .filter_map(|(i, _)| {
                let id = StreetId::new(i);
                let s = look.land.streets.get(id)?;
                (s.gone.is_none() && year.is(s.key)).then(|| (id, streets::turn(me, look, today, id)))
            })
            .collect();
        for (id, d) in deeds { self.enter_deed(look.day, Some(id), d, tray); }
    }

    fn villages_day(&mut self, look: &Look, today: &Today, tray: &mut Tray) {
        let me: &Towns = self;
        let wishes: Vec<(VillageId, villages::VillageWish)> = me
            .villages
            .rows()
            .par_iter()
            .enumerate()
            .filter(|(_, v)| v.stands() && look.turn(v.key, 365, "would a market pay here"))
            .filter_map(|(i, _)| villages::turn(me, look, today, VillageId::new(i)).map(|w| (VillageId::new(i), w)))
            .collect();
        for (id, wish) in wishes {
            match wish {
                villages::VillageWish::Gone => {
                    self.villages[id].gone = Some(look.day);
                    self.find_places(look, Some(id));
                }
                // One after the other, so that two founders of one day know of each other.
                villages::VillageWish::Asked { saves, keep, raised } => {
                    (self.villages[id].saves, self.villages[id].keep) = (saves as f32, keep as f32);
                    if !raised { continue; }
                    if let Some(site) = villages::weigh(self, look, today, id) { self.make_ready(look, today, site, tray); }
                }
            }
        }
    }

    fn tracts_day(&mut self, look: &Look, today: &Today, tray: &mut Tray) {
        // A tract that is all field is asked in vain, at a glance; one at the edge of a town
        // takes a proper look. Once in three years is often enough for either (split.rs).
        const SPLIT_EVERY: i32 = 3 * 365;
        let me: &Towns = self;
        let (asking, cutting) = (look.turns(365, "what a piece of land asks itself"), look.turns(SPLIT_EVERY, "is it still one piece"));
        let wishes: Vec<(TractId, Option<ground::TractWish>, Option<Line>, Tray)> = look
            .land
            .tracts
            .rows()
            .par_iter()
            .enumerate()
            .filter(|(_, t)| t.into.is_empty())
            .filter_map(|(i, t)| {
                let id = TractId::new(i);
                let asks = asking.is(t.key);
                let cut = cutting.is(t.key);
                if !asks && !cut { return None; }
                let wish = if asks { ground::turn(me, look, today, id) } else { None };
                let mut rain = Tray::new();
                if asks && !t.homes.is_empty() { Towns::farms_wear(look, id, t, &mut rain); }
                let line = if cut { look.land.split_wanted(id).map(|w| w.along) } else { None };
                (wish.is_some() || line.is_some() || !rain.ground.is_empty()).then_some((id, wish, line, rain))
            })
            .collect();
        for (id, wish, line, rain) in wishes {
            tray.join(rain);
            match wish {
                Some(ground::TractWish::Moves { tract, from, to }) => {
                    if !self.towns[to].stands() { continue; }
                    self.move_tract(look.land, tract, to, tray);
                    tray.call(Call::District { tract, from, to });
                }
                Some(ground::TractWish::Follows { tract, to }) => {
                    if self.towns[to].stands() { self.move_tract(look.land, tract, to, tray); }
                }
                None => {}
            }
            if let Some(along) = line { tray.ground(Party::Nobody, NO_ANSWER, GroundAct::Split { tract: id, along }); }
        }
    }

    /// On the morning after a river has gone back, some of the houses that stood in it are not
    /// there any more, and the others are the worse for it until their landlords have had them mended,
    /// which is for `building` to do. What families had in the house is for `people` to count.
    fn after_floods(&self, look: &Look, tray: &mut Tray) {
        for f in look.board.floods.iter().filter(|f| f.is_just_over(look.day) && !f.held) {
            let mut fell: BTreeMap<TownId, (u32, Spot)> = BTreeMap::new();
            for low in cost::low_streets(look, f.reach, f.peak_m as f64) {
                if look.board.walled(f.reach, low.along_m, low.left) >= f.peak_m { continue; }
                let (falls, wet) = cost::wet_house(look, low.deep_m);
                let s = &look.land.streets[low.what];
                let mut down: Vec<(land::Row, u32)> = Vec::new();
                for h in &s.houses {
                    let by = cost::wet_wear(wet);
                    if by > 0 { tray.ground(h.owner, NO_ANSWER, GroundAct::Wear { street: low.what, row: h.row(), by: [by, by] }); }
                    let count = cost::river_takes(look, s, h, falls);
                    if count == 0 { continue; }
                    tray.ground(h.owner, NO_ANSWER, GroundAct::Unhouse { street: low.what, row: h.row(), count });
                    down.push((h.row(), count));
                    let at = s.line.at(s.line.length_m() / 2.0).map_or(Spot::default(), |m| m.0);
                    fell.entry(s.town).or_insert((0, at)).0 += count;
                }
                for (landlord, act) in cost::tenants_go(look, low.what, &down) { tray.book(landlord, NO_ANSWER, act); }
            }
            for (town, (count, at)) in fell {
                tray.tell(Happening {
                    day: look.day,
                    what: What::Flood,
                    of: vec![Thing::Reach(f.reach), Thing::Town(town)],
                    at: Some(at),
                    said: Said::new("towns.told.river_took").with(Arg::Number(count as f64, Unit::Count)).with(Arg::Town(town)),
                    because: None,
                    weight: maths::sqrt(count as f64 / look.given(&given::ROW_FROM).max(1.0)) as f32,
                });
            }
        }
    }

    /// A street has its number: enter it, take its ground, and send for the builders.
    fn street_laid(&mut self, look: &Look, id: StreetId, new: NewStreet, tray: &mut Tray) {
        let line = &look.land.streets[id].line;
        let middle = line.at(line.length_m() / 2.0).map_or(self.towns[new.town].at, |m| m.0);
        let Some(town) = self.enter_street(look, id, new.town, middle, new.belongs, new.saves, tray) else { return };
        if !new.first.is_empty() {
            self.waiting.push(Waiting { street: id, town, first: new.first, ground: new.ground, since: look.day });
        } else if let Some(w) = &new.wish {
            let plot = look.facts.builds.get(w.build).map_or(0.0, |b| (b.floor_m2 + b.yard_m2).max(1.0));
            ground::lay_out(look, tray, &new.ground, town, w.who, w.purse, new.price_m2, (plot * w.count as f64) as i64);
            let (call, called) = streets::call(look, town, id, new.plan, w);
            tray.call(call);
            self.called.push(called);
        } else {
            ground::lay_open(look, tray, &new.ground, town);
        }
    }

    /// People here have seen how long these houses took, or for how long somebody tried.
    fn remembers(&mut self, look: &Look, project: ProjectId, what: &ProjectWhat, town: TownId, done: bool) {
        let ProjectWhat::Homes { build, count, .. } = what else { return };
        let Some(p) = look.board.projects.get(project) else { return };
        // Of a plan that never left the paper nobody learns anything.
        if !done && !p.has_walls() { return; }
        self.stood.push(Stood { day: look.day, town, build: *build, count: *count, months: today::months(look.day - p.since) as f32, done });
    }

    /// The builders have finished some houses. They are entered in their street, empty, and
    /// everybody hears of it (treaty 1).
    fn houses_built(&self, look: &Look, project: ProjectId, owner: Party, what: &ProjectWhat, town: TownId, tray: &mut Tray) {
        let ProjectWhat::Homes { build, street, count, storeys, .. } = what else { return };
        let Some(town) = self.standing(town).filter(|_| *count > 0) else { return };
        let t = &self.towns[town];
        let stands = |s: &StreetId| look.land.streets.get(*s).is_some_and(|s| s.gone.is_none());
        // If the street was given up while they rose, they stand in the nearest that is left.
        let meant = street.and_then(|s| look.land.streets.get(s)).and_then(|s| s.line.0.first()).copied().unwrap_or(t.at);
        let far = |s: &StreetId| look.land.streets[*s].line.nearest(meant).map_or(f64::INFINITY, |n| n.2);
        let nearest = || t.streets.iter().copied().filter(|s| stands(s)).min_by(|a, b| far(a).total_cmp(&far(b)).then(a.cmp(b)));
        let Some(id) = street.filter(|s| stands(s)).or_else(nearest) else { return };
        let same = |h: &&homes::Home| h.build == *build && h.storeys == *storeys;
        let material = t.homes.iter().find(same).or_else(|| t.homes.iter().find(|h| h.build == *build)).and_then(|h| h.wall);
        let houses = Houses { build: *build, material, built: look.day.year(), storeys: *storeys, count: *count, empty: *count, own: 0, owner, worn: [0; 2] };
        tray.ground(owner, NO_ANSWER, GroundAct::House { street: id, houses });
        let line = &look.land.streets[id].line;
        // A row that one builder puts up at once is an ordinary piece of news.
        let weight = maths::sqrt(*count as f64 / look.given(&given::ROW_FROM).max(1.0)) as f32;
        tray.tell(Happening {
            day: look.day,
            what: What::HousesBuilt,
            of: vec![Thing::Street(id), Thing::Town(town), Thing::Project(project)],
            at: line.at(line.length_m() / 2.0).map(|m| m.0),
            said: Said::new("towns.built").with(Arg::Number(*count as f64, Unit::Count)).with(Arg::Build(*build)).with(Arg::Town(town)),
            because: None,
            weight,
        });
    }
}

impl Towns {
    /// Its pages of the board. `groups` are those of last night, for `people` writes after it, and the seat of the government is that of tonight.
    pub fn post(&self, night: &Night, mine: &mut TownsPages, groups: &Table<GroupId, GroupLine>, seat: Option<TownId>) {
        mine.live.clone_from(&self.live);
        if !Arc::ptr_eq(mine.belongs, &self.belongs) { *mine.belongs = Arc::clone(&self.belongs); }
        mine.cabins.clone_from(&self.cabins);
        mine.houses_for_sale.clone_from(&self.for_sale);
        *mine.farm_homes = farmsteads::farm_homes(self, night.land, night.facts);
        sale::at_home(night, mine, groups);
        mine.lane_of.grow_to(self.streets.len(), None);
        for (id, a) in self.streets.iter() { mine.lane_of[id] = a.as_ref().and_then(|a| a.village); }
        let mut villages = vec![0u32; self.towns.len()];
        for (id, v) in self.villages.iter() {
            let town = self.sells.get(v.tract).copied().flatten();
            if let Some(t) = town.filter(|_| v.stands() && v.market.is_none() && v.everybody() > 0) { villages[t.index()] += 1; }
            match mine.villages.get_mut(id) {
                Some(line) => {
                    if line.name != v.name { line.name = v.name.clone(); }
                    (line.tract, line.town, line.market, line.people, line.gone) = (v.tract, town, v.market, v.people, v.gone);
                    (line.on_farms, line.roofless) = (v.on_farms, v.roofless);
                    (line.saves, line.keep) = (ByYear::of(v.saves), ByYear::of(v.keep));
                }
                None => {
                    mine.villages.add(VillageLine { key: v.key, name: v.name.clone(), at: v.at, tract: v.tract, town, market: v.market, people: v.people, on_farms: v.on_farms, roofless: v.roofless, began: v.began, gone: v.gone, saves: ByYear::of(v.saves), keep: ByYear::of(v.keep) });
                }
            }
        }
        for (id, t) in self.towns.iter() {
            // One asked for on the very day it is posted may have no point on the roads yet.
            let node = t.node.or_else(|| night.ways.nearest(t.at)).unwrap_or(NodeId(0));
            if id.index() >= mine.towns.len() {
                mine.towns.add(TownLine {
                    key: t.key,
                    name: t.name.clone(),
                    node,
                    middle: t.at,
                    founded: t.founded,
                    gone: None,
                    why_here: t.why.clone(),
                    what: t.what,
                    people: 0,
                    country: 0,
                    out: [0.0; board::LIVINGS.len()],
                    way_km: 0.0,
                    journeys: ByYear::NONE,
                    reach: 1.0,
                    area_km2: 0.0,
                    built_m2: 0,
                    streets_m: 0.0,
                    ground: [ByYear::NONE; 2],
                    rooms: 0,
                    rooms_empty: 0,
                    lane_rooms: 0,
                    lane_rooms_empty: 0,
                    on_lease: (0.0, ByMonth::NONE),
                    walk: ByYear::NONE,
                    near: 0.0,
                    villages: 0,
                    harbour: t.harbour,
                    seat: false,
                });
            }
            let is_seat = seat == Some(id);
            let line = &mut mine.towns[id];
            if line.name != t.name { line.name = t.name.clone(); }
            line.node = node;
            line.gone = t.gone;
            line.what = t.what;
            // Those in the town itself, and those on the land that sells here (treaty 45).
            (line.people, line.country) = if t.stands() { (t.own(), t.country) } else { (0, 0) };
            line.out = t.out;
            (line.way_km, line.journeys) = (t.way_km, ByYear::of(t.trips * line.country as f32));
            line.reach = t.reach;
            line.area_km2 = (t.area_m2 as f64 / 1.0e6) as f32;
            line.built_m2 = t.built_m2;
            line.streets_m = t.streets_m;
            line.ground = [t.curve.middle(), t.curve.edge()].map(|rent| ByYear::of(rent).kept());
            line.rooms = t.rooms.max(0.0) as u32;
            line.rooms_empty = t.empty.max(0.0) as u32;
            (line.lane_rooms, line.lane_rooms_empty) = (t.lanes[0].max(0.0) as u32, t.lanes[1].max(0.0) as u32);
            line.on_lease = t.on_lease;
            (line.walk, line.near, line.villages) = (ByYear::of(t.walk + t.lane_warm - t.usual_warm), t.near, villages[id.index()]);
            line.harbour = t.harbour;
            line.seat = is_seat;
        }
    }
}

impl Part for Towns {
    fn name(&self) -> &'static str { "towns" }
    fn givens(&self) -> &'static [&'static Given] { GIVENS }

    fn act(&mut self, look: &Look, tray: &mut Tray) {
        base::timed!("act/towns/catch up", self.catch_up(look));
        if self.walks.is_empty() { self.walk_about(look.land); }
        base::timed!("act/towns/adopt", self.adopt(look, tray));
        // By then the builders have put them on their own page.
        self.called.retain(|c| look.day - c.since < 2);
        let talked_of = look.given(&given::TALKED_OF);
        self.stood.retain(|s| look.day.years_since(s.day) < talked_of);
        if !self.offers.is_for(look.land) { self.offers = Arc::new(place::Offers::of(look.land, look.facts)); }
        let mut today = Today::of(self, look);
        // On the evening before, when they were counted for the first time, nobody had said yet who lives in which house on the farms.
        if look.day <= self.began + 1 {
            self.count_again(look, &today);
            today = Today::of(self, look);
        }
        base::timed!("act/towns/count", self.count(look, &today));
        base::timed!("act/towns/note fares", self.note_fares(look));
        base::timed!("act/towns/first hand out", first::hand_out(self, look, &today, tray));
        base::timed!("act/towns/rooms enter", rooms::enter(self, look));
        base::timed!("act/towns/after floods", self.after_floods(look, tray));
        base::timed!("act/towns/towns day", self.towns_day(look, &today, tray));
        base::timed!("act/towns/streets day", self.streets_day(look, &today, tray));
        self.walls_for_sale(look);
        base::timed!("act/towns/purses day", self.purses_day(look, &today, tray));
        base::timed!("act/towns/cottages day", self.cottages_day(look, &today, tray));
        base::timed!("act/towns/farms day", self.farms_day(look, &today));
        base::timed!("act/towns/sales day", self.sales_day(look, &today));
        base::timed!("act/towns/villages day", self.villages_day(look, &today, tray));
        base::timed!("act/towns/open markets", self.open_markets(look, &today, tray));
        base::timed!("act/towns/halls to councils", self.halls_to_councils(look, tray));
        base::timed!("act/towns/tracts day", self.tracts_day(look, &today, tray));
        base::timed!("act/towns/onto the ways", self.onto_the_ways(tray));
        self.live = today.live;
    }

    fn hear(&mut self, look: &Look, done: &Done, tray: &mut Tray) {
        self.catch_up(look);
        for (_, tag, answer) in &done.ground {
            if *tag < TAGS { continue; }
            let Some(Asked::Street(new)) = self.asked.remove(tag) else { continue };
            // Refused: a wall stands there by now. Somebody will try another way next year.
            if let Ok(GroundDone::Street(id)) = answer { self.street_laid(look, *id, *new, tray); }
        }
        for (_, tag, answer) in &done.ways {
            if *tag < TAGS { continue; }
            let Some(Asked::Node(town)) = self.asked.remove(tag) else { continue };
            if let (Ok(WayDone::Node(n)), Some(t)) = (answer, self.towns.get_mut(town)) { t.node = Some(*n); }
        }
        for t in &done.trades {
            let facts::Ware::Room(kind) = look.facts.wares[t.ware] else { continue };
            let Some(deal) = t.deal else { continue };
            self.fresh.push(Fresh { town: t.town, deal, rooms: t.amount.to_f64() as f32, shop: kind == facts::RoomKind::Shop });
        }
        let mut lived: Vec<(TownId, f32)> = Vec::new();
        let mut put: Vec<farmsteads::Cabins> = Vec::new();
        let mut gone_over: Vec<(VillageId, TownId)> = Vec::new();
        for c in &done.calls {
            match c {
                // A farmer has chosen another market.
                Call::District { tract, to, .. } => {
                    if self.sells.get(*tract).is_some() && self.towns.get(*to).is_some_and(|t| t.stands()) {
                        self.move_tract(look.land, *tract, *to, tray);
                        gone_over.extend(self.villages.iter().filter(|(_, v)| v.tract == *tract && v.stands()).map(|v| (v.0, *to)));
                    }
                }
                Call::GivenUp { for_whom: by @ Party::Group(_), what: ProjectWhat::Public { .. }, town, .. } => self.hall_given_up(look, *by, *town),
                Call::GivenUp { project, what: what @ ProjectWhat::Homes { .. }, town, .. } => self.remembers(look, *project, what, *town, false),
                Call::Cabins { by, town, build, material, count } => if let Some(town) = self.standing(*town) { put.push(farmsteads::Cabins { by: *by, town, build: *build, material: *material, count: *count }); },
                Call::FarmsLivedIn { town, rooms } => if self.towns.get(*town).is_some_and(|t| t.stands()) { lived.push((*town, *rooms)); },
                Call::HouseBought { by, street, row, count } => sale::changes_hands(look, *by, *street, *row, *count, tray),
                Call::NeedsRooms { works, firm, town, lacks, all } => self.needs.push(cottages::Needs { works: *works, firm: *firm, town: *town, lacks: *lacks, all: *all }),
                Call::WorksClosed { works, firm, town, .. } => self.out_of_the_cottages(look, *firm, *works, *town, tray),
                Call::WouldDeal { village, .. } => if let Some(r) = self.villages.get_mut(*village).and_then(|v| v.ready.as_mut()) { r.dealers = r.dealers.saturating_add(1); },
                Call::Built { what: ProjectWhat::Farmhouse { build, tract, count, storeys }, town, .. } => if let Some(town) = self.standing(*town) { self.farmhouse_stands(look, town, *build, *tract, *count, *storeys, tray); },
                Call::Built { project, for_whom, what, town, .. } => {
                    self.remembers(look, *project, what, *town, true);
                    self.houses_built(look, *project, *for_whom, what, *town, tray);
                }
                _ => {}
            }
        }
        // What nobody farms among the fields of a village, a wood or a pit, goes where they go, and everybody hears of it tomorrow.
        if !gone_over.is_empty() {
            let belongs = Arc::clone(&self.belongs);
            for (tract, v) in belongs.iter() {
                let Some(to) = v.and_then(|v| gone_over.iter().find(|g| g.0 == v)).map(|g| g.1) else { continue };
                let from = self.sells.get(tract).copied().flatten();
                if from == Some(to) || look.board.tracts.get(tract).is_some_and(|t| t.market.is_some()) { continue; }
                self.move_tract(look.land, tract, to, tray);
                tray.call(Call::District { tract, from, to });
            }
        }
        self.cabins_stand(look, &put, tray);
        for (town, rooms) in lived { self.farms_lived_in(look, town, rooms as f64, tray); }
        self.laid = match self.laid.take() {
            // The streets lie. By the second evening the board says what the fields ask for, and the lanes of the villages are drawn for as many people. It says
            // too who lives from property, and on the third the houses along all of them are theirs; on the fourth they stand.
            Some(1) => { first::lay_lanes(self, look, &Today::of(self, look), tray); Some(2) }
            Some(2) => { first::hand_out(self, look, &Today::of(self, look), tray); Some(3) }
            // And as soon as the bargains of the country stand in the books it is known who lives in them. That is no round with a number: when one more
            // came before it the towns counted a round too early, by leases that nobody had yet, and Taronmeet had 23,122 people for one evening.
            // Where nobody hired or let anything that evening, on new land, it is the day after.
            Some(3..) if !done.trades.is_empty() || look.day > self.began => { first::count_rooms(self, look, tray); None }
            Some(n) => Some(n + 1),
            None => None,
        };
    }

    fn house(&mut self, look: &Look, _opening: &Opening, tray: &mut Tray) { first::lets(self, look, tray); }

    fn edit(&mut self, look: &Look, edit: &EditWhat, tray: &mut Tray) -> bool { edit::edit(self, look, edit, tray) }
    fn card(&self, look: &Look, thing: Thing) -> Option<Card> { card::card(self, look, thing) }

    fn check(&self, look: &Look) -> Vec<String> {
        let mut out = Vec::new();
        for (id, t) in self.towns.iter() {
            let m2: i64 = t.tracts.iter().filter_map(|x| look.land.tracts.get(*x)).map(|x| x.area_m2).sum();
            if t.stands() && m2 != t.area_m2 { out.push(format!("towns: {} sells {} m2 and its tracts come to {m2}", t.name, t.area_m2)); }
            if !t.stands() && !t.tracts.is_empty() && t.into.is_some() { out.push(format!("towns: {} is gone and still has {} tracts", t.name, t.tracts.len())); }
            for x in &t.tracts {
                if self.sells.get(*x).copied().flatten() != Some(id) { out.push(format!("towns: tract {} is on the list of {} and sells elsewhere", x.0, t.name)); }
            }
            for s in &t.streets {
                if self.streets.get(*s).and_then(|a| a.as_ref()).is_none_or(|a| a.town != id) { out.push(format!("towns: street {} is on the list of {} and belongs elsewhere", s.0, t.name)); }
            }
        }
        // A town and the village it is made of have one name between them.
        let mut names: BTreeSet<&str> = BTreeSet::new();
        for (id, v) in self.villages.iter() {
            if !names.insert(&v.name) { out.push(format!("towns: two places are called {}", v.name)); }
            if v.market.is_some_and(|t| self.towns.get(t).is_none_or(|t| !t.stands() || t.village != id)) { out.push(format!("towns: {} holds a market that does not know it", v.name)); }
            for s in &v.streets {
                if self.streets.get(*s).and_then(|a| a.as_ref()).is_none_or(|a| a.village != Some(id)) { out.push(format!("towns: street {} is on the list of {} and belongs elsewhere", s.0, v.name)); }
            }
        }
        out
    }

    fn goes_by(&self, name: Name) -> Option<Option<Name>> {
        let Name::Town(id) = name else { return None };
        Some(self.standing(id).map(Name::Town))
    }
    fn names(&self, each: &mut dyn FnMut(&base::leaves::Place, Name)) { base::leaves::names(self, each) }
    fn remembers(&self) -> &'static [(&'static str, &'static str)] {
        &[("stood", "what became of the houses that were begun in the last years, town by town"), ("towns.rows.streets", "a street that has grown over goes off the list when the town is looked round"), ("villages.rows.streets", "the same"), ("villages.rows.ready.by", "who began to pay for a hall: under what name he goes now is asked each time")]
    }
    fn keep(&self) -> Vec<u8> { base::keep::to_bytes(self) }
    fn fetch(&mut self, bytes: &[u8]) -> Result<(), Unreadable> { *self = base::keep::from_bytes(bytes)?; Ok(()) }
}

/// Draws the old country as the calendar begins: which half is settled, where its towns stand and
/// why, and how many live round each. Called before any part opens. The streets follow
/// ([`streets`]), when it is known in which year the game opens and how many live where by then.
pub fn plan(land: &land::Land, ways: &ways::Ways, all: &facts::Catalogue, givens: &Givens, beginning: &board::Beginning, chance: Chance) -> Opening {
    // Rivers and shores are read from the land itself. Before the first day there is no
    // other way on the list than those, so it has nothing to add.
    let _ = ways;
    plan::plan(land, all, givens, beginning, chance)
}

/// The same country in a later year: how far it has spread, and which towns it has founded there.
pub fn later(land: &land::Land, all: &facts::Catalogue, givens: &Givens, chance: Chance, opening: &mut Opening) { plan::later(land, all, givens, chance, opening) }

/// Shares its people out: the part `in_towns` lives in towns, and so many of them (`pits`, by town)
/// where ore is dug.
#[allow(clippy::too_many_arguments)]
pub fn settle_later(land: &land::Land, all: &facts::Catalogue, givens: &Givens, year: &Harvest, chance: Chance, in_towns: f64, pits: &[f64], opening: &mut Opening) { plan::settle_later(land, all, givens, year, chance, in_towns, pits, opening) }

/// Draws the streets of every town, with their houses and the ground kept among them.
pub fn streets(land: &land::Land, all: &facts::Catalogue, givens: &Givens, chance: Chance, opening: &mut Opening) { plan::streets(land, all, givens, chance, opening) }

/// People that some tracts feed in a year, by what farmers know.
pub fn fed(land: &land::Land, all: &facts::Catalogue, year: &Harvest, tracts: &[TractId]) -> f64 { plan::fed(land, all, year, tracts) }

/// The tracts of the land on which a spot lies, from sea to sea, with the islands off its coast: what is old country
/// where [`board::Beginning::old_land`] names that spot.
pub fn from_sea_to_sea(land: &land::Land, at: Spot) -> Vec<TractId> { halves::from_sea_to_sea(land, at).into_iter().enumerate().filter(|o| o.1).map(|o| TractId::new(o.0)).collect() }

/// People that each tract would feed as an old country has it, all of it held, by what farmers know.
pub fn feeds(land: &land::Land, all: &facts::Catalogue, year: &Harvest) -> Vec<f64> { feeds::whole_land(land, all, year).into_iter().map(|f| f.people).collect() }

/// Empty land to which the people of an old country can go on, the nearest first, and how many
/// kilometres of ground lie between.
pub fn beyond(land: &land::Land, opening: &Opening) -> Vec<(TractId, f32)> { plan::beyond(land, opening) }

/// Pounds a year that a room has to bring in each town of a country that is being laid out, at the prices on the board: in the house that
/// whoever builds to let would build there today, standing empty as long as is usual. Any other rent would not have stayed one,
/// since anybody could build. None where no house can be built.
pub fn rooms_bring(look: &board::Look, opening: &Opening) -> Vec<Option<f64>> {
    let g = look.givens;
    let hour = g.get(&cost::FIRST_WAGE);
    opening.towns.iter().enumerate().map(|(t, first)| {
        let id = TownId::new(t);
        let homes = homes::known(look, id, &homes::Sky::at(look.land, first.at), homes::comfort(look, id, hour));
        let rate = g.get(&cost::WAITING);
        // Who lives there pays for his own fire, but he looks at both together.
        let best = homes.iter().min_by(|a, b| a.a_year(rate).total_cmp(&b.a_year(rate)))?;
        Some((best.a_year(rate) - best.warm as f64) / (1.0 - g.get(&given::EMPTY_USUAL))).filter(|r| r.is_finite() && *r > 0.0)
    }).collect()
}

/// The towns of the plan as they stand on the board while the first prices are looked for. Once
/// this part has opened it writes them itself.
pub fn lines(land: &land::Land, opening: &Opening) -> Vec<TownLine> {
    let one = |f: &board::FirstTown| TownLine {
        key: first::key_of_town(land, f.at),
        name: f.name.clone(),
        node: NodeId(0),
        middle: f.at,
        founded: opening.beginning.first_day(),
        gone: None,
        why_here: f.why.clone(),
        what: f.what,
        people: f.people,
        country: f.country_people,
        out: [0.0; board::LIVINGS.len()],
        way_km: 0.0,
        journeys: ByYear::NONE,
        reach: 1.0,
        area_km2: 0.0,
        built_m2: 0,
        streets_m: 0.0,
        ground: [ByYear::NONE; 2],
        rooms: 0,
        rooms_empty: 0,
        lane_rooms: 0,
        lane_rooms_empty: 0,
        on_lease: (0.0, ByMonth::NONE),
        walk: ByYear::NONE,
        near: 0.0,
        villages: 0,
        harbour: place::has_landing(land, f.at),
        seat: false,
    };
    opening.towns.iter().map(one).collect()
}

/// A name for a place, after the place it stands in. Never one used before.
pub fn name(land: &land::Land, at: Spot, taken: &dyn Fn(&str) -> bool, luck: Chance) -> String { name::name(land, at, taken, luck) }
