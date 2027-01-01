//! What floods cost, and the walls that are put up against them (design page 4: "Ground dear enough
//! to pay for the wall").
//!
//! On the morning after a river has gone back, everybody sees what it did. Landlords, works and the
//! owners of bridges pay the menders for what is broken; and the place remembers what it all came to.
//! That memory fades: after some years without a flood people build in the meadows again.
//!
//! Once a year each place that has had a flood asks whether a bank of earth would have cost less. A
//! town asks for the stretch before its low streets, and before those of each of its villages, on each
//! side of the river by itself, and its council builds; the owners of the houses behind it pay for it year by year, each by the rooms that
//! stand dry. What the river does to bridges is remembered by no place, since no wall keeps it off them. The farmers along a stretch ask
//! for all of it, and pay out of the purse that they have in common. A bank is as high as the
//! highest water anybody remembers and somewhat more, so one day a higher one comes over it.

use crate::menders::{Asked, Minded};
use crate::project::{Project, tag};
use crate::{Building, SELF, begin, bill, given, links, prices};
use base::*;
use board::{Happening, Look, Plan, ProjectWhat, RowToMend, Thing, Tray, WallLine, What};
use books::{BookAct, Why};
use facts::Catalogue;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use ways::WayAct;

/// The streets that one wall could stand before, or None for everything along a stretch of river.
pub type Place = (ReachId, Option<Streets>);

/// The streets of a town, or of one of its villages, on one side of a river: its left, looking
/// along the line.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Streets { pub town: TownId, pub village: Option<VillageId>, pub left: bool }

/// Of which such streets is one that lies low?
fn of(look: &Look, low: &cost::Low<StreetId>) -> Option<Streets> { Some(Streets { town: low.town?, village: look.board.lane_of.get(low.what).copied().flatten(), left: low.left }) }

/// What people remember of the floods of a place.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Remembered {
    /// Pounds a year, over as many years as people look back.
    pub a_year: f64,
    /// Metres over the bank, the most of all.
    pub most_m: f32,
    pub last: Day,
    pub floods: u16,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Wall {
    pub reach: ReachId,
    pub before: Option<Streets>,
    pub holder: Party,
    /// In whose market its clay and its hands are.
    pub at: TownId,
    pub since: Day,
    pub high_m: f32,
    pub metres: f64,
    /// Sizes of its build: a bank twice as high takes four times the earth.
    pub size: f64,
    /// Pounds a year that those behind it owe for it.
    pub a_year: f64,
    /// As in [`WallLine`].
    pub stands: Option<([f32; 2], bool)>,
    pub back: [f32; 2],
    pub round: bool,
}

impl Wall {
    fn place(&self) -> Place { (self.reach, self.before) }
}

impl Streets {
    /// Those of a town that has ended are the lanes of the village that it has become, and belong to the town where that sells, as those of its other villages do.
    fn now(self, look: &Look) -> Streets {
        let Some(old) = look.board.towns.get(self.town).filter(|t| t.gone.is_some()) else { return self };
        let village = self.village.or_else(|| look.board.villages.iter().find(|(_, v)| v.at == old.middle).map(|v| v.0));
        let sells = village.and_then(|v| look.board.villages.get(v)?.town).filter(|t| prices::stands(look, *t));
        Streets { town: sells.or_else(|| look.town_now(self.town)).unwrap_or(self.town), village, ..self }
    }
}

/// Metres high for which the bill of a metre of bank is written.
const WRITTEN_HIGH_M: f64 = 3.0;

/// Steps in which one looks for the ground where a wall can end.
const STEP_M: f64 = 15.0;

/// From the end of a wall beside a river, metres back to the first ground that is as high as its
/// top. None where that is further than the water comes.
fn back_to_high_ground(look: &Look, r: &land::Reach, along_m: f64, left: bool, high_m: f64) -> Option<f64> {
    let (spot, angle) = r.line.at(along_m)?;
    let out = angle + if left { maths::PI / 2.0 } else { -maths::PI / 2.0 };
    let top = look.land.height(cost::bank_of(r, spot, spot.step(out, 1000.0))) as f64 + high_m;
    let most = look.given(&cost::given::FLOOD_PLAIN_M);
    let mut m = STEP_M;
    while m < most {
        if look.land.height(spot.step(out, m)) as f64 >= top { return Some(m); }
        m += STEP_M;
    }
    None
}

/// The bank, as the facts name it: whatever is counted by the metre and holds back water.
pub(crate) fn bank(all: &Catalogue) -> Option<BuildId> { all.build("river_wall_metre") }

impl Building {
    // ------------------------------------------------------------ the morning after

    pub(crate) fn see_floods(&mut self, look: &Look, tray: &mut Tray) {
        let over: Vec<board::FloodLine> = look.board.floods.iter().filter(|f| f.is_just_over(look.day)).copied().collect();
        for f in over { self.after_a_flood(look, tray, &f); }
    }

    fn after_a_flood(&mut self, look: &Look, tray: &mut Tray, f: &board::FloodLine) {
        let rise = f.peak_m as f64;
        // By the streets it happened to; and what it did to bridges.
        let mut by_side: BTreeMap<Streets, f64> = BTreeMap::new();
        let mut at_bridges: BTreeMap<TownId, f64> = BTreeMap::new();
        // Houses that stood in the water, and those of them that fell.
        let (mut houses, mut fell) = (0u32, 0u32);
        if !f.held {
            let mut each: BTreeMap<(TownId, BuildId), f64> = BTreeMap::new();
            for low in cost::low_streets(look, f.reach, rise) {
                let Some(streets) = of(look, &low).filter(|s| prices::stands(look, s.town)) else { continue };
                let town = streets.town;
                if look.board.walled(f.reach, low.along_m, low.left) as f64 >= rise { continue; }
                let (falls, wet) = cost::wet_house(look, low.deep_m);
                let street = &look.land.streets[low.what];
                for h in &street.houses {
                    let one = *each.entry((town, h.build)).or_insert_with(|| cost::build(look, town, h.build, 1.0).map_or(0.0, |b| b.coin));
                    let gone = cost::river_takes(look, street, h, falls);
                    houses += h.count;
                    fell += gone;
                    let mended = one * (h.count - gone) as f64 * wet;
                    *by_side.entry(streets).or_default() += one * gone as f64 + mended;
                    let by = cost::wet_wear(wet);
                    let row = RowToMend { row: h.row(), work: 0.0, by: [by, by] };
                    self.make_good(look, tray, town, h.owner, h.build, Minded::Houses(low.what, h.owner), mended, 0.0, vec![row]);
                }
            }
            for low in cost::low_sites(look, f.reach, rise) {
                let Some(town) = low.town.filter(|t| prices::stands(look, *t)) else { continue };
                if look.board.walled(f.reach, low.along_m, low.left) as f64 >= rise { continue; }
                let Some(worth) = self.worth_of_site(look, town, low.what) else { continue };
                let (_, wet) = cost::wet_house(look, low.deep_m);
                *by_side.entry(Streets { town, village: None, left: low.left }).or_default() += worth * wet;
                self.mend_at_once(look, tray, low.what, Coin::from_f64(worth * wet));
            }
        }
        // A bridge stands in the river itself, behind no wall.
        let hurt = cost::bridge_hurt(look, rise);
        let mut bridges = 0u32;
        for (link, metres, build) in cost::bridges(look, f.reach) {
            let l = &look.ways.links[link];
            tray.way(SELF, tag::OTHER, WayAct::Hurt { link, by: hurt as f32 });
            bridges += 1;
            let Some(town) = l.line.at(l.length_m / 2.0).and_then(|m| links::town_near(look, m.0)) else { continue };
            let Some(bill) = build.and_then(|b| cost::build(look, town, b, metres)) else { continue };
            *at_bridges.entry(town).or_default() += bill.coin * hurt;
            // What belongs to nobody is seen to by the council, or by nobody.
            let owner = if l.owner == Party::Nobody { links::parish(look, town).map_or(Party::Nobody, |p| p.0) } else { l.owner };
            if let Some(b) = build { self.make_good(look, tray, town, owner, b, Minded::Link(link), bill.coin * hurt, hurt as f32, Vec::new()); }
        }

        let built: f64 = by_side.values().sum();
        let years = look.given(&given::FLOOD_YEARS).max(1.0);
        let mut note = |place: Place, lost: f64| {
            let r = self.rivers.entry(place).or_default();
            r.a_year += lost / years;
            r.most_m = r.most_m.max(f.peak_m);
            r.last = look.day;
            r.floods += 1;
        };
        for (at, lost) in &by_side { note((f.reach, Some(*at)), *lost); }
        // Those who hold the land count all of it: their fields, and what stands on them.
        if f.lost as f64 + built > 0.0 { note((f.reach, None), f.lost as f64 + built); }
        let mut by_town = at_bridges;
        for (s, lost) in &by_side { *by_town.entry(s.town).or_default() += lost; }
        let built: f64 = by_town.values().sum();

        let at = look.land.reaches.get(f.reach).and_then(|r| r.line.at(r.line.length_m() / 2.0)).map(|m| m.0);
        let near = by_town.iter().max_by(|a, b| a.1.total_cmp(b.1)).map(|t| *t.0).or_else(|| at.and_then(|s| links::town_near(look, s)));
        let Some(town) = near else { return };
        if f.held {
            tray.tell(Happening {
                day: look.day,
                what: What::Flood,
                of: vec![Thing::Reach(f.reach), Thing::Town(town)],
                at,
                said: Said::new("building.told.wall_held").with(Arg::Town(town)).with(Arg::Number(rise, Unit::Metres)),
                because: None,
                weight: 0.3,
            });
            return;
        }
        if f.ha < 1.0 && houses == 0 && bridges == 0 { return; }
        let year = prices::common(look, town).map_or(0.0, |c| c.1) * cost::year_hours(look, town).0;
        let all = built + f.lost as f64;
        tray.tell(Happening {
            day: look.day,
            what: What::Flood,
            of: vec![Thing::Reach(f.reach), Thing::Town(town)],
            at,
            said: Said::new("building.told.flood")
                .with(Arg::Town(town))
                .with(Arg::Number(rise, Unit::Metres))
                .with(Arg::Number(f.ha as f64, Unit::Hectares))
                .with(Arg::Number(houses as f64, Unit::Count))
                .with(Arg::Number(bridges as f64, Unit::Count))
                .with(Arg::Coin(Coin::from_f64(all)))
                .with(Arg::Number(fell as f64, Unit::Count)),
            because: Some(Said::new("building.flood.water")),
            // What it cost beside the pay of ten people for a year, like everything built.
            weight: if year > 0.0 { maths::sqrt(all / year / 10.0) as f32 } else { 0.5 },
        });
    }

    /// The menders are sent for, and the owner is asked for what it comes to. A way gets as much sounder by it as the water has hurt it, and no more.
    #[allow(clippy::too_many_arguments)]
    fn make_good(&mut self, look: &Look, tray: &mut Tray, town: TownId, owner: Party, build: BuildId, what: Minded, pounds: f64, sounder: f32, rows: Vec<RowToMend>) {
        if pounds <= 0.0 || owner == Party::Nobody { return; }
        let Some(one) = self.wear_of_one(look, town, build, false, owner) else { return };
        let each = links::price_of(look, town, &one);
        if each <= 0.0 { return; }
        let at = self.menders_of(look, town, tray);
        self.menders[at].offer(look, tray, Asked { owner, what, needs: &one, times: pounds / each, years: 0.0, sounder, rows, all: false });
    }

    fn worth_of_site(&self, look: &Look, town: TownId, site: SiteId) -> Option<f64> {
        let (build, size) = self.of_site.get(&site).and_then(|p| self.past.get(p)).and_then(|a| begin::main_part(look, &a.what)).or_else(|| {
            let s = &look.land.sites[site];
            match s.what {
                land::SiteUse::Public(b) => { let of = look.facts.builds.get(b)?; Some((b, s.edge.area_m2() / (of.floor_m2 + of.yard_m2).max(1.0))) }
                _ => look.board.works.iter().find(|(_, w)| w.site == Some(site)).and_then(|(_, w)| Some((w.plant?, w.size as f64))),
            }
        })?;
        cost::build(look, town, build, size).map(|b| b.coin)
    }

    // ------------------------------------------------------------ is a wall worth it?

    /// Once a week: what is remembered of the floods in a town that has ended, and the walls before it, are those of the village that it is now. Nobody had put up a wall there again, nor
    /// mended the one that stood.
    pub(crate) fn walls_follow(&mut self, look: &Look) {
        let gone: Vec<Place> = self.rivers.keys().filter(|p| p.1.is_some_and(|s| !prices::stands(look, s.town))).copied().collect();
        for place in gone {
            let (Some(old), Some(streets)) = (self.rivers.remove(&place), place.1) else { continue };
            let both = |r: &mut Remembered| *r = Remembered { a_year: r.a_year + old.a_year, most_m: r.most_m.max(old.most_m), last: r.last.max(old.last), floods: r.floods.max(old.floods) };
            self.rivers.entry((place.0, Some(streets.now(look)))).and_modify(both).or_insert(old);
        }
        for w in self.walls.iter_mut().chain(self.walling.iter_mut().map(|w| &mut w.1)) {
            w.before = w.before.map(|s| s.now(look));
            (w.at, w.holder) = (look.town_now(w.at).unwrap_or(w.at), look.last_of(w.holder));
        }
    }

    pub(crate) fn mind_rivers(&mut self, look: &Look, tray: &mut Tray) {
        let key = |p: &Place| look.land.reaches.get(p.0).map_or(key_of("river"), |r| r.key).and(p.1.map_or(0, |s| (s.town.0 as u64 + 1) * 2 + s.left as u64)).and(p.1.and_then(|s| s.village).map_or(0, |v| v.0 as u64 + 1));
        let fades = 1.0 - 1.0 / look.given(&given::FLOOD_YEARS).max(1.0);
        let today: Vec<Place> = self.rivers.keys().filter(|p| look.turn(key(p), 365, "what the river has cost")).copied().collect();
        for place in today {
            let Some(r) = self.rivers.get_mut(&place) else { continue };
            let r = { r.a_year *= fades; *r };
            // Three lifetimes of that memory, and nobody can say how high it stood.
            if look.day.years_since(r.last) > 3.0 * look.given(&given::FLOOD_YEARS) { self.rivers.remove(&place); continue; }
            self.think_of_a_wall(look, tray, place, &r);
        }
        self.mind_walls(look, tray);
    }

    fn think_of_a_wall(&mut self, look: &Look, tray: &mut Tray, place: Place, r: &Remembered) {
        let (reach, before) = place;
        let Some(build) = bank(look.facts) else { return };
        let Some(line) = look.land.reaches.get(reach).map(|r| &r.line) else { return };
        if self.walling.iter().any(|w| w.1.place() == place) { return; }
        let high = (r.most_m as f64 * (1.0 + look.given(&given::WALL_OVER))).max(look.given(&given::WALL_LEAST_M));
        let there = self.walls.iter().filter(|w| w.metres > 0.0 && w.reach == reach && (w.place() == place || w.before.is_none())).map(|w| w.high_m as f64).fold(0.0, f64::max);
        if there >= high * 0.95 { return; }
        // How much of the bank: before the low streets on that side and some way beyond the last
        // house, and from both ends back to high ground; or all of it, on both.
        let (mut back, mut round) = ([0.0f32; 2], false);
        let (metres, stands) = match before {
            Some(streets) => {
                let low = cost::low_streets(look, reach, r.most_m as f64).into_iter().filter(|l| of(look, l) == before);
                let turns = look.given(&given::WALL_TURNS_M);
                let from_river = |s: StreetId| { let l = &look.land.streets[s].line; l.at(l.length_m() / 2.0).and_then(|m| line.nearest(m.0)).map_or(0.0, |n| n.2) };
                let (lo, hi, far) = low.fold((f64::INFINITY, 0.0f64, 0.0f64), |s, l| (s.0.min(l.along_m), s.1.max(l.along_m), s.2.max(from_river(l.what))));
                if !lo.is_finite() { return; }
                let ends = [(lo - turns).max(0.0), (hi + turns).min(line.length_m())];
                let front = ends[1] - ends[0];
                // A bank that runs up a slope takes a third of the earth that it takes on the level.
                let up = ends.map(|m| back_to_high_ground(look, &look.land.reaches[reach], m, streets.left, high));
                let behind = far + turns;
                let more = match up { [Some(a), Some(b)] if a + b < 3.0 * (2.0 * behind + front) => { back = [a as f32, b as f32]; (a + b) / 3.0 } _ => { (back, round) = ([behind as f32; 2], true); 2.0 * behind + front } };
                (front + more, Some((ends.map(|m| m as f32), streets.left)))
            }
            None => (line.length_m() * 2.0, None),
        };
        if metres <= 0.0 { return; }
        let holder = match before {
            Some(s) => links::parish(look, s.town).map(|p| (p.0, p.1, s.town)),
            None => line.at(line.length_m() / 2.0).and_then(|m| links::town_near(look, m.0)).and_then(|t| Some((Party::Farms(t), prices::purse_of(look.books, Party::Farms(t), t)?, t))),
        };
        let Some((who, purse, at)) = holder else { return };
        let size = metres * (high * high - there * there) / (WRITTEN_HIGH_M * WRITTEN_HIGH_M);
        let patience = cost::patience_of(look, who);
        let Some(bill) = cost::build_by(look, at, build, size, patience) else { return };
        let years = look.given(&given::RECKONS);
        let lasts = bill::life(look, build, &[], years).unwrap_or(years);
        let a_year = bill.coin / maths::annuity(patience, lasts).max(1e-6) + bill.upkeep.0;
        if r.a_year <= a_year { return; }
        let own = look.books.can_pay(purse).to_f64() * look.given(&given::WALL_PUTS);
        if own < bill.coin * look.given(&given::WALL_LEAST) { return; }
        let Some(tract) = line.at(line.length_m() / 2.0).and_then(|m| look.land.tract_at(m.0)) else { return };
        // A bank is staked by its foot: metres of it times the width of that.
        let wide = look.facts.builds[build].floor_m2.max(1.0);
        let why = Said::new("building.wall.pays").with(Arg::Number(r.floods as f64, Unit::Count)).with(Arg::Coin(Coin::from_f64(r.a_year))).with(Arg::Coin(Coin::from_f64(a_year)));
        let plan = Plan {
            for_whom: who,
            purse,
            town: at,
            what: ProjectWhat::Ground { build, tract, m2: (size * wide) as i64 },
            plot: None,
            cost: Coin::from_f64(bill.coin),
            a_year: ByYear::of(r.a_year - bill.upkeep.0).kept(),
            own: Coin::from_f64(own.min(bill.coin)),
            why,
        };
        let Some(id) = self.begin(look, plan, begin::Extra::default(), tray) else { return };
        self.walling.push((id, Wall { reach, before, holder: who, at, since: look.day, high_m: high as f32, metres, size, a_year, stands, back, round }));
    }

    /// It stands, or it is given up.
    pub(crate) fn wall_built(&mut self, look: &Look, p: &Project, stands: bool, tray: &mut Tray) {
        let Some(i) = self.walling.iter().position(|w| w.0 == p.id) else { return };
        let (_, mut new) = self.walling.remove(i);
        if !stands { return; }
        new.since = look.day;
        match self.walls.iter_mut().find(|w| w.place() == new.place()) {
            // The old bank stands inside the new one.
            Some(w) => { let (size, a_year) = if w.metres > 0.0 { (w.size + new.size, w.a_year + new.a_year) } else { (new.size, new.a_year) }; *w = Wall { size, a_year, ..new }; }
            None => self.walls.push(new),
        }
        tray.tell(Happening {
            day: look.day,
            what: What::PublicOpened,
            of: vec![Thing::Project(p.id), Thing::Reach(new.reach), Thing::Town(new.at)],
            at: look.land.reaches.get(new.reach).and_then(|r| r.line.at(r.line.length_m() / 2.0)).map(|m| m.0),
            said: Said::new("building.told.wall").with(Arg::Town(new.at)).with(Arg::Number(new.metres / 1000.0, Unit::Kilometres)).with(Arg::Number(new.high_m as f64, Unit::Metres)).with(Arg::Coin(p.spent)),
            because: Some(p.plan.why.clone()),
            weight: p.weight(look),
        });
    }

    /// Once a year: moles and cattle are made good, and those behind it pay their part.
    fn mind_walls(&mut self, look: &Look, tray: &mut Tray) {
        for i in prices::visited(look, "a look at a river wall", self.walls.len()) {
            let w = self.walls[i];
            if w.metres <= 0.0 || !prices::stands(look, w.at) { continue; }
            if let (Some(s), Party::Council(_)) = (w.before, w.holder) { self.collect(look, tray, &w, s.town); }
            let Some(build) = bank(look.facts) else { continue };
            let Some(one) = self.wear_of_one(look, w.at, build, true, w.holder) else { continue };
            let what = Minded::Wall(i as u32);
            let years = { let b = self.behind.entry(what).or_insert(0.0); *b += 1.0; *b };
            let at = self.menders_of(look, w.at, tray);
            self.menders[at].offer(look, tray, Asked { owner: w.holder, what, needs: &one, times: w.size * years as f64, years, sounder: 0.0, rows: Vec::new(), all: true });
            if years as f64 <= look.given(&given::WALL_ROTS) { continue; }
            self.behind.remove(&what);
            self.walls[i].metres = 0.0;
            tray.tell(Happening {
                day: look.day,
                what: What::ProjectStopped,
                of: vec![Thing::Reach(w.reach), Thing::Town(w.at)],
                at: look.board.towns.get(w.at).map(|t| t.middle),
                said: Said::new("building.told.wall_gone").with(Arg::Town(w.at)),
                because: Some(Said::new("building.fell.nobody_mended")),
                weight: 0.5,
            });
        }
    }

    /// The owners of the houses behind a wall pay what it costs in a year, each by the rooms that
    /// stay dry. It is a due for the wall and no rate: by the rates that come in of all that it has asked for a council judges how high the next has to be.
    fn collect(&self, look: &Look, tray: &mut Tray, w: &Wall, town: TownId) {
        let Some(to) = prices::purse_of(look.books, w.holder, town) else { return };
        let mut owners: BTreeMap<Party, f64> = BTreeMap::new();
        let behind = |l: &cost::Low<StreetId>| l.town == Some(town) && w.stands.is_none_or(|(m, left)| l.left == left && (m[0] as f64..=m[1] as f64).contains(&l.along_m));
        for low in cost::low_streets(look, w.reach, w.high_m as f64).into_iter().filter(behind) {
            for h in &look.land.streets[low.what].houses {
                *owners.entry(h.owner).or_default() += cost::rooms_in(look.facts, h.build, h.storeys) * h.count as f64;
            }
        }
        let all: f64 = owners.values().sum();
        for (who, rooms) in owners {
            if who == w.holder || who == Party::Nobody || all <= 0.0 { continue; }
            let Some(from) = prices::purse_of(look.books, who, town) else { continue };
            let most = Coin::from_f64(w.a_year * rooms / all);
            if most.is_some() { tray.book(who, tag::OTHER, BookAct::Pay { from, to, most, why: Why::Toll }); }
        }
    }

    pub(crate) fn wall_lines(&self) -> impl Iterator<Item = WallLine> + '_ {
        self.walls.iter().filter(|w| w.metres > 0.0).map(|w| WallLine { reach: w.reach, town: w.before.map(|s| s.town), holder: w.holder, since: w.since, high_m: w.high_m, metres: w.metres as f32, stands: w.stands, back: w.back, round: w.round })
    }
}
