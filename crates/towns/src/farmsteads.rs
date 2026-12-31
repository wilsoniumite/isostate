//! Houses that stand among the fields and in no street: farmhouses, cottages by a holding, cabins on
//! ground that was cleared last spring (design pages 14, 16 and 17).
//!
//! They go with the ground. Whoever holds fields lives in one, and whoever clears wild ground beyond
//! the last house puts one up with his own hands. The land's book says of such a house what it says of
//! the fields round it, *the farmers who sell in this town*, and which of the families there have how
//! many rooms in them is for `people` to say, as `fields` says who holds how many hectares
//! (design page 14). Three things pass between them:
//!
//! | | |
//! |---|---|
//! | `Board::cabins` | what a family could put up out of what lies on its ground, and where one is lacking |
//! | `Call::Cabins` | so many of them stand now, and are entered where they are lacking most |
//! | `Call::FarmsLivedIn` | in so many rooms somebody lives; the others stand empty |
//!
//! # What it is built of
//!
//! Of whatever lies there. Logs where trees stand, loose stones where rock comes up to the grass,
//! clay or turf elsewhere. The facts name the stuff and the hours of putting it together
//! (`own_hands` in facts/builds); what it takes to win the stuff is said here. A house of logs
//! costs its people some weeks and lets the wind through, one of clay takes longer and is warmer, and
//! what a cold house burns in fifteen winters weighs as much as the building of it: that is why
//! nobody has to be told what to build where.
//!
//! # What becomes of it
//!
//! Whoever lives there keeps it up with his own hands. When nobody does the rain comes through
//! the roof, and after some years there are walls in the grass.

use crate::Towns;
use crate::ages::Known;
use crate::given::*;
use crate::homes::{self, Home, Sky};
use crate::memory::*;
use crate::today::{self, Today};
use crate::wear;
use base::*;
use board::{CabinLine, FarmHomes, Look, Opening, Tray};
use facts::{Build, BuildKind};
use land::{GroundAct, Houses, Land, OnFarm, Tract};
use rayon::prelude::*;
use std::collections::BTreeMap;

/// So many kinds are held out to those who mean to build.
const KINDS: usize = 3;

/// Houses that families of one group have put up by themselves.
pub(crate) struct Cabins { pub by: GroupId, pub town: TownId, pub build: BuildId, pub material: Option<MaterialId>, pub count: u32 }

/// What lies on a piece of ground that somebody could build of.
struct Lies { wood: bool, earth: bool, stone: bool }

impl Lies {
    fn on(look: &Look, id: TractId) -> Lies {
        let t = &look.land.tracts[id];
        let rock = look.facts.rocks.get(t.rock);
        let cover_m = look.land.under(t.middle).map_or(0.0, |u| u.cover_m as f64);
        let hard = rock.is_some_and(|r| r.dig_hours_m3 >= look.given(&HARD_ROCK));
        // Sand and gravel hold no wall together, and water runs through them.
        let binds = rock.is_some_and(|r| !hard && r.leaks <= look.given(&EARTH_BINDS));
        Lies {
            wood: look.board.tracts.get(id).is_some_and(|l| l.timber_m3 as f64 > look.given(&TREES_FOR_CABINS)),
            earth: binds || cover_m > 0.6,
            stone: hard && (cover_m < 1.5 || t.slope > 0.08),
        }
    }
}

/// What a family could put up on a tract with its own hands, and what living in it would be like.
fn on_tract(look: &Look, town: TownId, tract: TractId, id: BuildId, b: &Build, comfort: homes::Comfort) -> Option<CabinLine> {
    if !b.knows.iter().all(|i| homes::knows(look, town, *i)) || look.land.tracts[tract].slope as f64 > b.steepest { return None; }
    let g = look.givens;
    let all = look.facts;
    let lies = Lies::on(look, tract);
    let sky = Sky::of(&look.land.tracts[tract]);
    // Turf grows wherever it rains.
    const DRY_MM: f64 = 250.0;
    let (mut hours, mut keep) = (b.hours.iter().map(|h| h.hours).sum::<f64>(), 0.0);
    let mut buys: Vec<(GoodId, f32)> = Vec::new();
    let mut walls: Option<(Option<MaterialId>, f64, bool)> = None;
    for p in &b.parts {
        // The way that takes the fewest hours for each year that it lasts, of those whose stuff lies there.
        let mut best: Option<(f64, f64, f64, &facts::PartWay, bool)> = None;
        for w in p.ways.iter().filter(|w| w.knows.iter().all(|i| homes::knows(look, town, *i))) {
            let (mut wins, mut made, mut soil) = (w.hours.iter().map(|h| h.hours).sum::<f64>(), 0.0, false);
            let mut there = true;
            for (good, n) in &w.goods {
                let t = all.goods[*good].weight_t * n;
                if !all.find.raw[*good] { made += t; continue; }
                let wood = all.goods[*good].burns.is_some();
                let stony = !wood && all.rocks.iter().any(|(_, r)| r.good == Some(*good) && r.dig_hours_m3 >= g.get(&HARD_ROCK));
                let here = if wood { lies.wood } else if stony { lies.stone } else { lies.earth };
                // A few poles and a hearth stone are dragged here from further off.
                const A_FEW_T: f64 = 1.3;
                there &= here || t <= A_FEW_T;
                soil |= !wood && !stony && t > A_FEW_T;
                wins += t * g.get(if wood { &WINS_WOOD } else { &WINS_EARTH }) * if here { 1.0 } else { 2.0 };
            }
            // Of what has to be bought only a door, a pane or some nails are done without: no wall is.
            if !there || made > 0.5 { continue; }
            let years = cost::lasts(all, p, w).max(1.0);
            let a_year = wins / maths::annuity(g.get(&cost::WAITING), years) + made;
            if best.is_none_or(|b| a_year < b.0) { best = Some((a_year, wins, years, w, soil)); }
        }
        let Some((_, wins, years, way, soil)) = best else {
            // Boards on the floor and panes in the window come later; a wall and a roof have to be there.
            if walls.is_none() || p.name.contains("roof") { return None; }
            continue;
        };
        hours += wins;
        keep += wins / years;
        for (good, n) in way.goods.iter().filter(|x| !all.find.raw[x.0]) {
            match buys.iter_mut().find(|b| b.0 == *good) { Some(b) => b.1 += *n as f32, None => buys.push((*good, *n as f32)) }
        }
        if walls.is_none() { walls = Some((way.material, years, soil)); }
    }
    let (material, years, of_earth) = walls?;
    // A house whose walls are hours and nothing else is of turf.
    let of_turf = !lies.wood && !of_earth && b.hours.iter().map(|h| h.hours).sum::<f64>() > 0.8 * hours;
    if of_turf && sky.rain.iter().sum::<f64>() < DRY_MM { return None; }
    // What went into it once goes into it again, piece by piece, as long as somebody lives there.
    keep += b.hours.iter().map(|h| h.hours).sum::<f64>() / years * 0.5;
    let warm = |leaks: f64, weighs: f64| { let (gj, hot) = sky.asks(leaks, weighs, g); ByYear::of(gj * comfort.gj + hot * comfort.hot) };
    Some(CabinLine {
        build: id,
        material,
        tract,
        rooms: b.rooms as f32,
        hours: hours as f32,
        keep: ByYear::of(keep).kept(),
        buys,
        warm: warm(b.leaks_warmth, b.weighs_t_m2).kept(),
        colder: (warm(b.leaks_warmth, b.weighs_t_m2) - warm(COTTAGE[0], COTTAGE[1])).kept(),
        years: years as f32,
        of_earth: of_earth || of_turf,
        coin: 0.0,
        keep_coin: ByYear::NONE,
        storeys: b.storeys[0].clamp(1, 255) as u8,
        far_homes: 0.0,
        far_km: 0.0,
    })
}

/// Houses on a tract in which somebody lives or could, and how many there are.
fn stand(all: &facts::Catalogue, t: &Tract) -> FarmHomes {
    let mut out = FarmHomes::default();
    for h in &t.homes {
        let rooms = homes::rooms_in(all, h.build, h.storeys);
        let empty = h.empty as f64 * wear::fit(h);
        let lived = (h.count - h.empty.min(h.count)) as f64;
        out.houses += (lived + empty) as f32;
        out.rooms += ((lived + empty) * rooms) as f32;
        out.empty += empty as f32;
        out.empty_rooms += (empty * rooms) as f32;
    }
    out
}

/// The houses on the farms of every town, as the land has them tonight.
pub(crate) fn farm_homes(me: &Towns, land: &Land, all: &facts::Catalogue) -> Table<TownId, FarmHomes> {
    let mut out = Table::filled(me.towns.len(), FarmHomes::default());
    let found: Vec<(TownId, FarmHomes)> = land.tracts.rows().par_iter().enumerate().with_min_len(1024).filter(|(_, t)| !t.homes.is_empty()).filter_map(|(i, t)| Some((me.sells.get(TractId::new(i)).copied().flatten()?, stand(all, t)))).collect();
    for (town, h) in found {
        let sum = &mut out[town];
        (sum.houses, sum.rooms, sum.empty, sum.empty_rooms) = (sum.houses + h.houses, sum.rooms + h.rooms, sum.empty + h.empty, sum.empty_rooms + h.empty_rooms);
    }
    out
}

/// How many houses each tract of a town lacks: as many families live from its fields as fall to it of
/// all who hold ground there, and where there is more work than beds as many as have theirs there ([`Unhoused`]); and so many houses stand on it. Below nought: more than it needs.
fn lacks(me: &Towns, look: &Look, id: TownId) -> Vec<(f64, TractId)> {
    let farms = |h: &&board::HoldLine| h.town == id && h.all_ha() > 0.0;
    let homes: f64 = look.board.holdings.iter().filter(farms).filter_map(|h| look.board.groups.get(h.group)).filter(|g| g.lives_on == board::LivesOn::Land && g.gone.is_none()).map(|g| g.hearths as f64).sum();
    let ha = |t: TractId| look.board.tracts.get(t).map_or(0.0, |l| l.own as f64) * look.land.tracts[t].farmed_m2() as f64 / 10_000.0;
    let tracts: Vec<(f64, TractId)> = me.towns[id].tracts.iter().filter(|t| look.land.tracts[**t].into.is_empty()).map(|t| (ha(*t), *t)).collect();
    let all: f64 = tracts.iter().map(|t| t.0).sum();
    let no_bed: BTreeMap<TractId, f64> = me.no_bed.get(id).map_or(&[][..], |u| &u.homes).iter().map(|(t, n)| (*t, *n as f64)).collect();
    tracts
        .into_iter()
        .filter(|(ha, t)| *ha > 0.1 || !look.land.tracts[*t].homes.is_empty() || no_bed.contains_key(t))
        .map(|(ha, t)| ((homes * ha / all.max(1e-9) - stand(look.facts, &look.land.tracts[t]).houses as f64).max(no_bed.get(&t).copied().unwrap_or(f64::NEG_INFINITY)), t))
        .collect()
}

/// Households of a town that have their work where nobody has a bed for them, by tract, and how many kilometres they have there every morning by the road. As it was when the town
/// last looked round its farms.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Unhoused { homes: Vec<(TractId, f32)>, km: f32 }

impl Unhoused {
    fn of(me: &Towns, look: &Look, today: &Today, id: TownId) -> Unhoused {
        let beds = today.beds(me, id);
        let (heads, hearths) = look.board.groups_in(id).filter(|(_, g)| g.lives_on == board::LivesOn::Land).fold((0.0, 0.0), |s, (_, g)| (s.0 + (g.women + g.men + g.children) as f64, s.1 + g.hearths as f64));
        // They come from the nearest village where more live than its own fields ask for. Whoever can walk from there every morning does.
        let from: Vec<Spot> = me.villages_of(id).filter(|v| beds.over.get(v).is_some_and(|n| *n > 0.0)).map(|v| me.villages[v].at).chain([me.towns[id].at]).collect();
        let far = |t: TractId| from.iter().map(|v| v.far(look.land.tracts[t].middle)).fold(f64::INFINITY, f64::min) / 1000.0 * look.given(&WINDS);
        let walks_km = board::goes_to_work_m(me.towns[id].reach as f64) / 1000.0 * look.given(&WINDS);
        let homes: Vec<(TractId, f32)> = beds.none.iter().map(|(t, n)| (*t, (n * hearths / f64::max(heads, 1.0)) as f32)).filter(|x| x.1 >= 0.5 && far(x.0) > walks_km).collect();
        let (all, km) = homes.iter().fold((0.0, 0.0), |s, (t, n)| (s.0 + *n as f64, s.1 + *n as f64 * far(*t)));
        Unhoused { homes, km: (km / f64::max(all, 1e-9)) as f32 }
    }
}

/// Where one more house is lacking most in a town, and what those who hold the ground could put up there by
/// themselves.
fn could_build(me: &Towns, look: &Look, today: &Today, id: TownId) -> Vec<CabinLine> {
    let Some(hour) = today.hour(look, id) else { return Vec::new() };
    let Some((_, tract)) = lacks(me, look, id).into_iter().max_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1))) else { return Vec::new() };
    let comfort = homes::comfort(look, id, hour);
    let rate = look.given(&cost::WAITING);
    let a_room = |c: &CabinLine| (c.hours as f64 / maths::annuity(rate, c.years as f64) + c.keep.to_f64().0) * hour / c.rooms as f64 + c.colder.to_f64().0;
    let mut out: Vec<CabinLine> = look.facts.builds.iter().filter(|(_, b)| b.own_hands && b.kind == BuildKind::Home && b.rooms > 0.0).filter_map(|(x, b)| on_tract(look, id, tract, x, b, comfort)).collect();
    out.sort_by(|a, b| a_room(a).total_cmp(&a_room(b)).then(a.build.cmp(&b.build)));
    out.truncate(KINDS);
    // And what a mason and a joiner would put there: the best of the smaller houses and of the larger ones
    // that have ground about them.
    let sky = Sky::of(&look.land.tracts[tract]);
    let warm = |leaks: f64, weighs: f64| { let (gj, hot) = sky.asks(leaks, weighs, look.givens); ByYear::of(gj * comfort.gj + hot * comfort.hot) };
    for rooms in [2.0..=4.0f32, 5.0..=9.0] {
        let fits = |h: &&Home| rooms.contains(&h.rooms) && look.facts.builds[h.build].yard_m2 >= 200.0;
        let Some(h) = me.towns[id].homes.iter().filter(fits).min_by(|a, b| a.a_year(rate).total_cmp(&b.a_year(rate)).then(a.build.cmp(&b.build))) else { continue };
        let b = &look.facts.builds[h.build];
        out.push(CabinLine {
            build: h.build, material: h.wall, tract, rooms: h.rooms, hours: 0.0, keep: ByYear::NONE, buys: Vec::new(),
            warm: warm(b.leaks_warmth, b.weighs_t_m2).kept(), colder: (warm(b.leaks_warmth, b.weighs_t_m2) - warm(COTTAGE[0], COTTAGE[1])).kept(),
            years: h.years, of_earth: false, coin: h.cost, keep_coin: ByYear::of(h.keep), storeys: h.storeys, far_homes: 0.0, far_km: 0.0,
        });
    }
    if let Some(u) = me.no_bed.get(id) { for c in &mut out { (c.far_homes, c.far_km) = (u.homes.iter().map(|h| h.1).sum(), u.km); } }
    out
}

/// How much warmth a room of a brick cottage loses, and what its walls weigh on each square metre: what others
/// are held against.
const COTTAGE: [f64; 2] = [1.0, 1.2];

impl Towns {
    /// Once a week each town looks round its farms.
    pub(crate) fn farms_day(&mut self, look: &Look, today: &Today) {
        self.cabins.grow_to(self.towns.len(), Vec::new());
        let ids: Vec<TownId> = self.towns.iter().filter(|(id, t)| t.stands() && today::posted(look, *id) && (self.cabins[*id].is_empty() || look.turn(t.key, 7, "what could be built out there"))).map(|t| t.0).collect();
        self.no_bed.grow_to(self.towns.len(), Unhoused::default());
        for id in ids {
            self.no_bed[id] = Unhoused::of(self, look, today, id);
            self.cabins[id] = could_build(self, look, today, id);
        }
    }

    /// Families have put up houses, all those of one day together. Each stands where one was lacking: on the
    /// farms, or for those who live from something else along the streets of their town or in a lane.
    pub(crate) fn cabins_stand(&mut self, look: &Look, put: &[Cabins], tray: &mut Tray) {
        if put.is_empty() { return; }
        let mut lack: BTreeMap<TownId, Vec<(f64, TractId)>> = BTreeMap::new();
        for c in put {
            let storeys = look.facts.builds[c.build].storeys[0].clamp(1, 255) as u8;
            let houses = Houses { build: c.build, material: c.material, built: look.day.year(), storeys, count: c.count, empty: 0, own: 0, owner: Party::Farms(c.town), worn: [0; 2] };
            if look.board.groups.get(c.by).is_some_and(|g| g.lives_on != board::LivesOn::Land) {
                let Some(street) = self.where_there_is_room(look, c.town) else { continue };
                tray.ground(Party::Group(c.by), NO_ANSWER, GroundAct::House { street, houses: Houses { own: c.count, owner: Party::Group(c.by), ..houses } });
                continue;
            }
            let list = lack.entry(c.town).or_insert_with(|| lacks(self, look, c.town));
            let mut there: BTreeMap<TractId, u32> = BTreeMap::new();
            for _ in 0..c.count {
                let Some(most) = list.iter_mut().max_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1))) else { break };
                most.0 -= 1.0;
                *there.entry(most.1).or_default() += 1;
            }
            // Until the town looks round again there are so many more beds.
            if let Some(u) = self.no_bed.get_mut(c.town) { for (t, n) in &mut u.homes { *n = (*n - there.get(t).copied().unwrap_or(0) as f32).max(0.0); } }
            for (tract, count) in there { tray.ground(Party::Farms(c.town), NO_ANSWER, GroundAct::OnFarm { tract, what: OnFarm::Put(Houses { count, ..houses }) }); }
        }
    }

    /// The street of a town, or a lane of its villages where it has none, with the most front that nobody has
    /// built on.
    fn where_there_is_room(&self, look: &Look, town: TownId) -> Option<StreetId> {
        let free = |s: &StreetId| look.land.streets.get(*s).filter(|s| s.gone.is_none()).map(|s| s.front_m - s.built_m);
        let lane = |s: &StreetId| self.streets.get(*s).and_then(|a| a.as_ref()).is_none_or(|a| a.village.is_some());
        self.towns[town].streets.iter().filter_map(|s| Some((lane(s), free(s)?, *s))).min_by(|a, b| a.0.cmp(&b.0).then(b.1.total_cmp(&a.1)).then(a.2.cmp(&b.2))).map(|x| x.2)
    }

    /// The masons have finished houses for somebody who farms here.
    pub(crate) fn farmhouse_stands(&self, look: &Look, town: TownId, build: BuildId, tract: TractId, count: u32, storeys: u8, tray: &mut Tray) {
        let homes = &self.towns[town].homes;
        let material = homes.iter().find(|h| h.build == build && h.storeys == storeys).or_else(|| homes.iter().find(|h| h.build == build)).and_then(|h| h.wall);
        let houses = Houses { build, material, built: look.day.year(), storeys, count, empty: 0, own: 0, owner: Party::Farms(town), worn: [0; 2] };
        tray.ground(Party::Farms(town), NO_ANSWER, GroundAct::OnFarm { tract, what: OnFarm::Put(houses) });
    }

    /// In so many rooms on its farms somebody lives. The others stand empty: where there are more than are
    /// needed, and of those the worst.
    pub(crate) fn farms_lived_in(&self, look: &Look, town: TownId, rooms: f64, tray: &mut Tray) {
        struct Some_ { lack: f64, tract: TractId, row: usize, each: f64 }
        let mut rows: Vec<Some_> = Vec::new();
        let mut lived = 0.0;
        for (lack, tract) in lacks(self, look, town) {
            for (row, h) in look.land.tracts[tract].homes.iter().enumerate() {
                let each = homes::rooms_in(look.facts, h.build, h.storeys);
                lived += each * (h.count - h.empty.min(h.count)) as f64;
                rows.push(Some_ { lack, tract, row, each });
            }
        }
        // Somebody moves in where houses are lacking, or out where there are too many.
        let mut more = rooms - lived;
        // The better house first when they move in, and the cabin first when they move out.
        rows.sort_by(|a, b| (if more > 0.0 { b.lack.total_cmp(&a.lack).then(b.each.total_cmp(&a.each)) } else { a.each.total_cmp(&b.each).then(a.lack.total_cmp(&b.lack)) }).then(a.tract.cmp(&b.tract)).then(a.row.cmp(&b.row)));
        for r in rows {
            let h = &look.land.tracts[r.tract].homes[r.row];
            let n = (more.abs() / r.each.max(0.1) + 0.5).floor() as u32;
            if n == 0 { break; }
            let empty = if more > 0.0 { h.empty - n.min((h.empty as f64 * wear::fit(h)).floor() as u32) } else { h.empty + n.min(h.count - h.empty) };
            if empty == h.empty { continue; }
            more -= (h.empty as f64 - empty as f64) * r.each;
            tray.ground(h.owner, NO_ANSWER, GroundAct::OnFarm { tract: r.tract, what: OnFarm::Empty { row: h.row(), empty } });
        }
    }

    /// A year of rain on the houses of a tract. Whoever lives in one sees to it by himself, and those that
    /// stand empty go the way of all empty houses (`wear`).
    pub(crate) fn farms_wear(look: &Look, id: TractId, t: &Tract, tray: &mut Tray) {
        for (i, h) in t.homes.iter().enumerate() {
            let luck = look.luck(t.key, "a year of rain on the farms").nth(i as i64);
            let whole = |x: f64, why: &str| (x + luck.why(why).unit()).floor();
            let by = whole(1000.0 / cost::stands_unmended(look, h.build, h.material).max(1.0), "how much") as i32;
            // What was let go before is put right a year's worth at a time.
            tray.ground(h.owner, NO_ANSWER, GroundAct::OnFarm { tract: id, what: OnFarm::Wear { row: h.row(), by: [-by, by] } });
            let after = Houses { worn: [h.worn[0], (h.worn[1] as i32 + by).min(u16::MAX as i32) as u16], ..*h };
            let down = (whole(h.empty as f64 * after.past(1, 1000.0), "which are down") as u32).min(h.empty);
            if down > 0 { tray.ground(h.owner, NO_ANSWER, GroundAct::OnFarm { tract: id, what: OnFarm::Fall { row: h.row(), count: down } }); }
        }
    }
}

// ---------------------------------------------------------------- the first day

/// What stands on the farms of a town on the first day: the two houses of an old country, or what those have put up with their own hands
/// who landed in the summer.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Farmhouses { None, Old([Home; 2]), Cabins }

/// The part of the country people of each town of the plan who live in houses on their own farms, and
/// not in the lanes of a village.
pub(crate) fn on_farms(opening: &Opening, town: usize) -> f64 {
    let Some(year) = opening.year.get(town) else { return 0.0 };
    let f = &opening.towns[town];
    let farmers: f64 = year.folk.iter().filter(|f| f.lives == board::LivesOn::Land && f.trade.is_none()).map(|f| f.share).sum::<f64>() / year.folk.iter().map(|f| f.share).sum::<f64>().max(1e-9);
    let all = (f.people + f.country_people) as f64;
    (farmers * all / (f.country_people as f64).max(1.0)).min(0.95)
}

/// The two houses that stand on the farms of an old country: what a holding of some acres has, and what
/// the larger farms have. Of whatever is cheapest to have there, as in its villages.
pub(crate) fn kinds_of_old(look: &Look, known: &Known, f: &board::FirstTown) -> Option<[Home; 2]> {
    let tract = look.land.tract_at(f.at).or(f.tracts.first().copied())?;
    let (t, sky) = (&look.land.tracts[tract], Sky::of(&look.land.tracts[tract]));
    let list = known.homes(look.facts, look.day.year(), t, &sky, look.givens);
    let rate = look.given(&cost::WAITING);
    let best = |rooms: std::ops::RangeInclusive<f32>| {
        let fits = |h: &&Home| rooms.contains(&h.rooms) && look.facts.builds[h.build].yard_m2 >= 200.0;
        list.iter().filter(fits).min_by(|a, b| a.a_year(rate).total_cmp(&b.a_year(rate)).then(a.build.cmp(&b.build))).copied()
    };
    let small = best(2.0..=4.0).or_else(|| best(1.0..=9.0))?;
    Some([small, best(5.0..=9.0).unwrap_or(small)])
}

/// Puts the farmhouses of the old country among its fields, once the board says who farms and where the
/// fields are.
pub(crate) fn first_farms(me: &mut Towns, look: &Look, today: &Today, tray: &mut Tray) {
    let kinds = std::mem::take(&mut me.first_farms);
    let large = look.given(&LARGE_FARMHOUSES);
    let old = look.given(&FARMHOUSE_YEARS);
    for (n, two) in kinds.into_iter().enumerate() {
        let id = TownId::new(n);
        let new = matches!(two, Farmhouses::Cabins);
        let two = match two {
            Farmhouses::None => continue,
            Farmhouses::Old(two) => two.map(|h| (h.build, h.wall, h.storeys)),
            // The best to live in of what lies there, as whoever clears a field on any other day has it to choose from.
            Farmhouses::Cabins => match could_build(me, look, today, id).into_iter().find(|c| c.coin <= 0.0) { Some(c) => [(c.build, c.material, c.storeys); 2], None => continue },
        };
        // Those who live from a farm; whoever hires himself out has his cottage in the village.
        let homes: f64 = today.groups_of(id).map(|g| &look.board.groups[g]).filter(|g| g.lives_on == board::LivesOn::Land && g.trade.is_none()).map(|g| g.hearths as f64).sum();
        let own = |t: &TractId| look.board.tracts.get(*t).map_or(0.0, |l| l.own as f64) * look.land.tracts[*t].farmed_m2() as f64;
        let tracts = &me.towns[id].tracts;
        let weights: Vec<f64> = tracts.iter().map(own).collect();
        if weights.iter().sum::<f64>() <= 0.0 { continue; }
        for (t, count) in tracts.iter().zip(share_out(homes.round() as i64, &weights)) {
            if count <= 0 { continue; }
            let luck = look.chance.who(look.land.tracts[*t].key).why("farmhouses of the old country");
            let of_the_large = ((count as f64 * large + luck.why("a large one").unit()).floor() as u32).min(count as u32);
            for (k, ((build, material, storeys), many)) in two.iter().zip([count as u32 - of_the_large, of_the_large]).enumerate() {
                if many == 0 { continue; }
                let built = look.day.year() - if new { 0 } else { luck.why("how old").nth(k as i64).between(3.0, old) as i32 };
                let houses = Houses { build: *build, material: *material, built, storeys: *storeys, count: many, empty: 0, own: 0, owner: Party::Farms(id), worn: [0; 2] };
                tray.ground(houses.owner, NO_ANSWER, GroundAct::OnFarm { tract: *t, what: OnFarm::Put(houses) });
            }
        }
    }
}

// ---------------------------------------------------------------- counting

/// People who live in houses on the farms, by village: each house belongs to the nearest one.
pub(crate) fn by_village(me: &Towns, look: &Look, id: TownId, here: &[VillageId]) -> BTreeMap<VillageId, f64> {
    let mut out: BTreeMap<VillageId, f64> = BTreeMap::new();
    for t in &me.towns[id].tracts {
        let tract = &look.land.tracts[*t];
        if tract.homes.is_empty() { continue; }
        let h = stand(look.facts, tract);
        let near = here.iter().map(|v| (me.villages[*v].at.far(tract.middle), *v)).min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        if let Some((_, v)) = near { *out.entry(v).or_default() += (h.rooms - h.empty_rooms).max(0.0) as f64; }
    }
    out
}
