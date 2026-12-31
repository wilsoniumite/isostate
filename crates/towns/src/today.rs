//! What is gone through once a day for all towns together, so that a street need not look
//! through every group and every project of the region by itself.

use crate::Towns;
use crate::given::*;
use crate::homes;
use crate::place::{Offers, Place};
use base::*;
use board::{Look, ProjectState, ProjectWhat};
use facts::{GroundKind, LoanKind, RoomKind, Task, Ware};
use judging::Temper;
use market::Seen;
use rayon::prelude::*;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

pub(crate) struct Today {
    /// Everybody who belongs to a town.
    pub heads: Vec<u32>,
    /// Of those of each kind, the share who live in its villages; and how many that is.
    pub out: Vec<[f32; board::LIVINGS.len()]>,
    pub country: Vec<f64>,
    /// Of those who live in the villages of each town, the share who live from a trade, a desk or a
    /// business: its smiths, weavers and innkeepers.
    pub crafts: Vec<f64>,
    /// People who live out on each tract, by `[farm, works]`, as they were counted there and as it stands on the board
    /// (`Board::live`).
    pub live: Table<TractId, [f32; 2]>,
    /// The same people where they would live if everybody lived by his work ([`who_works_where`]). Whoever wants to know where beds are lacking asks for these.
    pub work_for: Table<TractId, [f32; 2]>,
    /// By town, as far as somebody has asked today.
    beds: Vec<OnceLock<Beds>>,
    /// Groups by town, and where each town's begin.
    groups: Vec<(TownId, GroupId)>,
    starts: Vec<usize>,
    /// Rooms in all houses that somebody has begun or ordered, by town; metres of front that they take, by street.
    /// In the streets of the town and in the lanes on its land.
    pub rising: Vec<[f64; 2]>,
    pub on_street: BTreeMap<StreetId, f64>,
    /// Those houses one row after the other, by town, and what they will still take, for whoever asks.
    pub begun: Vec<Vec<Begun>>,
    /// Of the houses in the streets, and of those in the lanes.
    still_take: Vec<[OnceLock<Vec<(GoodId, f64)>>; 2]>,
    /// Goods that go into one house of a kind and a height, by town, as far as somebody has asked today.
    stuff: Vec<Mutex<BTreeMap<(BuildId, u8), Arc<Vec<(GoodId, f64)>>>>>,
    /// By town and kind of house: how many were finished in the last years, and by how many months all of that kind
    /// have been late, one house added to the other, with those that were given up and those that stand open.
    late: BTreeMap<(TownId, BuildId), [f64; 2]>,
    pub wares: Wares,
    /// Works with a place of their own, by town: where their gate is and how many hands.
    pub sited: Vec<Sited>,
    /// The trade of whoever has learnt nothing.
    common: Option<TradeId>,
    /// Pounds for an hour of common work in the region, each town by its people.
    pub usual_hour: Option<f64>,
    /// What rivers and ores offer a place.
    offers: Arc<Offers>,
}

/// Some houses that somebody has begun or ordered: the part of the work that is still to do, whose they are to be, and
/// pounds that they will still cost.
#[derive(Clone, Copy)]
pub(crate) struct Begun { pub project: ProjectId, pub build: BuildId, pub storeys: u8, pub count: u32, pub left: f64, pub who: Party, pub costs: f64, pub lane: bool }

pub(crate) fn months(days: i32) -> f64 { days as f64 * 12.0 / rate::YEAR }

#[derive(Clone, Copy)]
pub(crate) struct Sited { pub town: TownId, pub works: WorksId, pub tract: TractId, pub gate: Spot, pub hands: f32 }

#[derive(Clone, Copy)]
pub(crate) struct Wares { pub home: WareId, pub shop: WareId, pub lane: WareId, pub town_ground: WareId, pub works_ground: WareId, pub safe: WareId }

impl Wares {
    /// Rooms to live in, in the streets of a town or in the lanes on its land.
    pub fn rooms(&self, lane: bool) -> WareId { if lane { self.lane } else { self.home } }
}

/// Is a town on the board yet? One founded today is not, and has no market before tomorrow.
pub(crate) fn posted(look: &Look, town: TownId) -> bool { town.index() < look.board.towns.len() && town.index() < look.board.wares.rows() }

pub(crate) fn seen(look: &Look, town: TownId, ware: WareId) -> Seen { if posted(look, town) { look.board.seen(town, ware) } else { Seen::default() } }

/// Whoever carries and digs, which nearly anybody can do.
pub(crate) fn common_trade(look: &Look) -> Option<TradeId> {
    let years = |t: &facts::Trade| t.school_years + t.work_years;
    let of = |usual: bool| {
        look.facts
            .trades
            .iter()
            .filter(|(_, t)| !usual || t.usual_for.contains(&Task::Hauling))
            .min_by(|a, b| years(a.1).total_cmp(&years(b.1)).then(a.0.cmp(&b.0)))
            .map(|t| t.0)
    };
    of(true).or_else(|| of(false))
}

impl Today {
    pub fn of(me: &Towns, look: &Look) -> Today {
        let n = me.towns.len();
        let ware = |w| look.facts.ware(w);
        let wares = Wares {
            home: ware(Ware::Room(RoomKind::Home)),
            shop: ware(Ware::Room(RoomKind::Shop)),
            lane: ware(Ware::Room(RoomKind::Lane)),
            town_ground: ware(Ware::Ground(GroundKind::Town)),
            works_ground: ware(Ware::Ground(GroundKind::Works)),
            safe: ware(Ware::Loan(LoanKind::Safe)),
        };

        // Four walks through long lists, none of which needs another.
        let people = || {
            let mut heads = vec![0u32; n];
            let mut kinds = vec![[0.0f64; board::LIVINGS.len()]; n];
            let mut groups: Vec<(TownId, GroupId)> = Vec::with_capacity(look.board.groups.len());
            for (id, g) in look.board.groups_alive() {
                if g.gone.is_some() || g.town.index() >= n { continue; }
                let these = g.women + g.men + g.children;
                heads[g.town.index()] += these;
                kinds[g.town.index()][g.lives_on as usize] += these as f64;
                groups.push((g.town, id));
            }
            groups.sort_unstable();
            let mut starts = vec![0usize; n + 1];
            for (t, _) in &groups { starts[t.index() + 1] += 1; }
            for i in 0..n { starts[i + 1] += starts[i]; }
            (heads, kinds, groups, starts)
        };

        let plans = || {
            let mut rising = vec![[0.0f64; 2]; n];
            let lane = |s: Option<StreetId>| s.and_then(|s| me.streets.get(s)).and_then(|a| a.as_ref()).is_some_and(|a| a.village.is_some());
            let mut on_street: BTreeMap<StreetId, f64> = BTreeMap::new();
            let mut begun: Vec<Vec<Begun>> = vec![Vec::new(); n];
            let mut late: BTreeMap<(TownId, BuildId), [f64; 2]> = BTreeMap::new();
            let mut add = |town: TownId, street: Option<StreetId>, rooms: f64, front_m: f64| {
                if let Some(r) = rising.get_mut(town.index()) { r[lane(street) as usize] += rooms; }
                if let Some(s) = street { *on_street.entry(s).or_default() += front_m; }
            };
            let mut took = |town: TownId, build: BuildId, count: u32, months: f64, done: bool| {
                let x = late.entry((town, build)).or_default();
                if done { x[0] += count as f64; }
                x[1] += count as f64 * (months - look.facts.builds[build].months).max(0.0);
            };
            // Every room that somebody has begun will be to let before one that is begun after it, since both wait
            // for the same doors. So all of them count, those as well at which nobody works today.
            for (id, p) in look.board.projects_alive() {
                if matches!(p.state, ProjectState::Finished | ProjectState::GivenUp) { continue; }
                let ProjectWhat::Homes { build, street, count, storeys, .. } = &p.what else { continue };
                let Some(b) = look.facts.builds.get(*build) else { continue };
                add(p.town, *street, homes::rooms_in(look.facts, *build, *storeys) * *count as f64, homes::front_of(b) * *count as f64);
                if p.state != ProjectState::Waiting { took(p.town, *build, *count, months(look.day - p.since), false); }
                let (left, costs) = (1.0 - (p.share_done as f64).clamp(0.0, 1.0), (p.bill.to_f64() - p.spent.to_f64()).max(0.0));
                if let Some(b) = begun.get_mut(p.town.index()) { b.push(Begun { project: id, build: *build, storeys: *storeys, count: *count, left, who: p.for_whom, costs, lane: lane(*street) }); }
            }
            // Told to the builders and not on their page yet.
            for c in &me.called { add(c.town, Some(c.street), c.rooms as f64, c.front_m as f64); }
            for s in &me.stood { took(s.town, s.build, s.count, s.months as f64, s.done); }
            (rising, on_street, begun, late)
        };

        let works = || {
            let mut sited: Vec<Sited> = Vec::new();
            for (id, w) in look.board.works.iter() {
                if w.hands <= 0.0 { continue; }
                let Some(s) = w.site.and_then(|s| look.land.sites.get(s)).filter(|s| s.gone.is_none()) else { continue };
                sited.push(Sited { town: w.town, works: id, tract: s.tract, gate: s.gate, hands: w.hands });
            }
            sited.sort_by_key(|s| (s.town, s.works));
            sited
        };
        let (((heads, kinds, groups, starts), (rising, on_street, begun, late)), (sited, hands)) = rayon::join(|| rayon::join(people, plans), || rayon::join(works, || hands_in_fields(me, look)));
        let out: Vec<[f32; board::LIVINGS.len()]> = me.towns.rows().iter().zip(&kinds).map(|(t, k)| t.lives_out(k)).collect();
        let country: Vec<f64> = out.iter().zip(&kinds).map(|(o, k)| o.iter().zip(k).map(|(o, n)| *o as f64 * n).sum()).collect();
        let of_trade = |o: &[f32; board::LIVINGS.len()], k: &[f64; board::LIVINGS.len()]| crate::founders::KEEPERS.iter().map(|l| o[*l as usize] as f64 * k[*l as usize]).sum::<f64>();
        let crafts: Vec<f64> = out.iter().zip(&kinds).zip(&country).map(|((o, k), all)| of_trade(o, k) / all.max(1.0)).collect();
        let farms = on_farms(me, look);
        let (live, work_for) = (who_lives_where(me, look, &sited, &farms), who_works_where(me, look, &sited, &country, hands));
        let mut today = Today { heads, out, country, crafts, live, work_for, beds: (0..n).map(|_| Default::default()).collect(), groups, starts, rising, on_street, begun, still_take: (0..n).map(|_| Default::default()).collect(), stuff: (0..n).map(|_| Default::default()).collect(), late, wares, sited, common: common_trade(look), usual_hour: None, offers: Arc::clone(&me.offers) };
        let (mut paid, mut people) = (0.0, 0.0);
        for (id, _) in me.towns.iter().filter(|(id, t)| t.stands() && posted(look, *id)) {
            let Some(hour) = today.hour(look, id) else { continue };
            // A town founded yesterday counts, if only a little.
            let n = today.heads[id.index()] as f64 + 1.0;
            paid += n * hour;
            people += n;
        }
        today.usual_hour = (people > 0.0).then(|| paid / people);
        today
    }

    /// Where in a town there are more beds than work, and where more work than beds. Asked for by all who build there on one day.
    pub fn beds(&self, me: &Towns, town: TownId) -> &Beds { self.beds[town.index()].get_or_init(|| Beds::of(self, me, &me.towns[town].tracts)) }

    pub fn offers(&self, look: &Look, tract: TractId) -> Place { self.offers.to(look.land, tract) }

    pub fn groups_of(&self, town: TownId) -> impl Iterator<Item = GroupId> + '_ {
        let i = town.index();
        let (from, to) = if i + 1 < self.starts.len() { (self.starts[i], self.starts[i + 1]) } else { (0, 0) };
        self.groups[from..to].iter().map(|g| g.1)
    }

    /// Months that a house of a kind takes in a town, as those tell it who have had one built here or are still
    /// waiting for theirs: the usual months, and as many more as all of them have waited beyond that for each
    /// one that was finished. Where forty houses should have stood a year ago and one of them does, whoever comes
    /// after them has twenty years to wait. Where nobody has tried yet people believe the mason.
    pub fn takes_months(&self, town: TownId, home: &homes::Home) -> f64 {
        let [done, late] = self.late.get(&(town, home.build)).copied().unwrap_or_default();
        home.months as f64 + late / (done + 1.0)
    }

    /// What those houses that were begun or ordered in a town will still take whom somebody counts before him who begins one today in its streets, or
    /// in a lane on its land. Not all of it has been asked for at the market yet, but whoever walks past them sees how many have none.
    ///
    /// Whoever builds where rents are higher counts those who build there too, and the others count everybody. That is a rule of thumb: of two who have
    /// waited alike the one whose rooms let for more gives more for a door. But who builds gives what he has lost for all the weeks that he has
    /// waited (`building`, `go_on`), so a sod house that has stood open for a year comes before a town house of this month, and houses in the streets are
    /// finished no sooner than those in the lanes: half of them within 19 months where it was 16 (planet 7), and 18 and 18 (planet 5, both to the end of
    /// 1754, `iso-run housing`). He is as wrong about the time as everybody else who builds. When all counted all, hardly anybody began in the streets
    /// of a town, where a room lets for a third to a half more: 320 rooms were built there in five years, and 1,300 to 2,000 are now. (Tried, 25
    /// December 2026: he counts whoever will still give more than he when he has waited as long as he would. 320 to 530 rooms in four runs, given up more
    /// often and finished no sooner.)
    pub fn still_take(&self, look: &Look, town: TownId, good: GoodId, lane: bool) -> f64 {
        let Some(of) = self.still_take.get(town.index()) else { return 0.0 };
        let rent = |lane: bool| self.room_year(look, town, self.wares.rooms(lane)).unwrap_or(0.0);
        let first = rent(!lane) > rent(lane);
        [false, true].into_iter().filter(|l| *l == lane || first).map(|l| {
            let all = of[l as usize].get_or_init(|| {
                let mut kinds: BTreeMap<(BuildId, u8), f64> = BTreeMap::new();
                for b in self.begun[town.index()].iter().filter(|b| b.lane == l) { *kinds.entry((b.build, b.storeys)).or_default() += b.count as f64 * b.left; }
                let mut goods: BTreeMap<GoodId, f64> = BTreeMap::new();
                for ((build, storeys), houses) in kinds { for (g, each) in self.takes(look, town, build, storeys).iter() { *goods.entry(*g).or_default() += each * houses; } }
                goods.into_iter().collect()
            });
            all.binary_search_by_key(&good, |x| x.0).map_or(0.0, |i| all[i].1)
        }).sum()
    }

    /// Goods that are laid in one house of a kind and a height ([`homes::takes`]). All who think of building in a town ask for the same few.
    pub fn takes(&self, look: &Look, town: TownId, build: BuildId, storeys: u8) -> Arc<Vec<(GoodId, f64)>> {
        let ask = || Arc::new(homes::takes(look, town, build, storeys));
        let Some(known) = self.stuff.get(town.index()) else { return ask() };
        Arc::clone(known.lock().unwrap_or_else(PoisonError::into_inner).entry((build, storeys)).or_insert_with(ask))
    }

    /// Pounds that somebody has still to find for houses that are being built for him in a town, beyond what lies
    /// ready for them.
    pub fn has_to_pay(&self, look: &Look, town: TownId, who: Party) -> f64 {
        let of = |b: &&Begun| b.who == who;
        let coin = |p: ProjectId| look.books.purses_of(Party::Project(p)).into_iter().map(|x| look.books.can_pay(x).to_f64()).sum::<f64>();
        self.begun.get(town.index()).map_or(0.0, |all| all.iter().filter(of).map(|b| (b.costs - coin(b.project)).max(0.0)).sum())
    }

    pub fn sited_in(&self, town: TownId) -> &[Sited] {
        let from = self.sited.partition_point(|s| s.town < town);
        let to = self.sited.partition_point(|s| s.town <= town);
        &self.sited[from..to]
    }

    /// Pounds for an hour of common work in a town. `cost` has the one answer to that, for
    /// towns too that were founded this morning. None in a world without trades.
    pub fn hour(&self, look: &Look, town: TownId) -> Option<f64> { Some(cost::wage(look, town, self.common?)).filter(|h| *h > 0.0) }

    /// What a safe loan costs here, as a share a year. None where nobody lends.
    pub fn loan(&self, look: &Look, town: TownId) -> Option<f64> {
        let s = seen(look, town, self.wares.safe);
        s.slow.or(s.last).map(|p| p.to_f64()).filter(|p| *p > 0.0)
    }

    /// What is asked for waiting where nobody in particular asks: half a builder's own
    /// patience and half a lender's.
    pub fn rate(&self, look: &Look, town: TownId) -> f64 {
        let own = look.given(&cost::WAITING);
        self.loan(look, town).map_or(own, |l| (own + l) / 2.0)
    }

    /// What a new room lets for in a year: the slow mean of the last years and what rooms have gone for
    /// this month, half and half, so that one dear month starts no building, and one dear room not even that.
    pub fn room_year(&self, look: &Look, town: TownId, ware: WareId) -> Option<f64> {
        let s = seen(look, town, ware);
        let going = if posted(look, town) { look.board.wares[(town, ware)].going } else { None };
        let month = match (going.or(s.last), s.slow) {
            (Some(a), Some(b)) => (a.to_f64() + b.to_f64()) / 2.0,
            (a, b) => a.or(b)?.to_f64(),
        };
        Some(month * 12.0)
    }
}

/// Of the land of a town, who has his work where there is no bed for him.
pub(crate) struct Beds {
    /// People who live in each village and on the farms round it beyond those for whom its fields have work; below nought those who are lacking.
    pub over: BTreeMap<VillageId, f64>,
    /// People for whom there is work on each tract and no bed near it: neither in the village whose fields they are, nor on the farm. Whoever works next to a town may sleep there.
    pub none: Vec<(TractId, f64)>,
}

impl Beds {
    fn of(today: &Today, me: &Towns, tracts: &[TractId]) -> Beds {
        let place = |t: TractId| me.belongs.get(t).copied().flatten();
        let (mut over, mut work): (BTreeMap<VillageId, f64>, BTreeMap<VillageId, f64>) = Default::default();
        for t in tracts {
            let Some(v) = place(*t) else { continue };
            let there = on(&today.work_for, *t);
            *work.entry(v).or_default() += there;
            *over.entry(v).or_default() += on(&today.live, *t) - there;
        }
        let none = |t: TractId| match place(t) {
            Some(v) if me.villages[v].market.is_some() => 0.0,
            Some(v) => on(&today.work_for, t) * (-over[&v]).max(0.0) / work[&v].max(1e-9),
            None => (on(&today.work_for, t) - on(&today.live, t)).max(0.0),
        };
        let none = tracts.iter().map(|t| (*t, none(*t))).collect();
        Beds { over, none }
    }
}

/// Everybody on a tract, whatever he lives from.
fn on(all: &Table<TractId, [f32; 2]>, t: TractId) -> f64 { all.get(t).map_or(0.0, |l| (l[0] + l[1]) as f64) }

/// Hands that the fields ask for, by the town they sell in.
fn hands_in_fields(me: &Towns, look: &Look) -> Vec<f64> {
    let mut hands = vec![0.0f64; me.towns.len()];
    for (id, line) in look.board.tracts.iter().filter(|x| x.1.hands > 0.0) {
        if let Some(t) = me.sells.get(id).copied().flatten() { hands[t.index()] += line.hands as f64; }
    }
    hands
}

/// Everybody where he was counted ([`crate::villages::housed`]): in the lanes of a village and round it without a roof where the village lies, and in
/// the houses on the farms where those stand.
///
/// Whoever lives in a village lives from something: from a pit or a works out there, if one stands next to it, and otherwise from the fields, at the plough or at
/// the anvil.
fn who_lives_where(me: &Towns, look: &Look, sited: &[Sited], farms: &[(TractId, f64)]) -> Table<TractId, [f32; 2]> {
    let feeds = look.given(&HEADS_A_HAND);
    let mut of_works: BTreeMap<VillageId, f64> = BTreeMap::new();
    for s in sited.iter().filter(|s| me.towns.get(s.town).is_some_and(|t| t.is_out(s.gate))) {
        if let Some(v) = me.belongs.get(s.tract).copied().flatten() { *of_works.entry(v).or_default() += s.hands as f64 * feeds; }
    }
    let mut live: Table<TractId, [f32; 2]> = Table::filled(look.land.tracts.len(), [0.0; 2]);
    // Until the houses of the first day stand on the farms the plan is all that is known of them.
    let laid = !farms.is_empty();
    for (id, v) in me.villages.iter().filter(|(_, v)| v.stands()) {
        let n = if laid { v.people + v.roofless } else { v.everybody() } as f64;
        let works = of_works.get(&id).copied().unwrap_or(0.0).min(n);
        if let Some(l) = live.get_mut(v.tract) { *l = [l[0] + (n - works) as f32, l[1] + works as f32]; }
    }
    for (id, n) in farms { if let Some(l) = live.get_mut(*id) { l[0] += *n as f32; } }
    live
}

/// The same people where they would live if everybody lived by his work: those of a pit or a works out there where that stands, and all others by the hands that the fields of
/// each tract ask for in a year, the smith and the weaver among the ploughmen for whom they work. How many people there are says the count: after a bad year there are fewer than
/// the fields could do with.
fn who_works_where(me: &Towns, look: &Look, sited: &[Sited], country: &[f64], hands: Vec<f64>) -> Table<TractId, [f32; 2]> {
    let feeds = look.given(&HEADS_A_HAND);
    let mut work: Table<TractId, [f32; 2]> = Table::filled(look.land.tracts.len(), [0.0; 2]);
    let out = |s: &&Sited| me.towns.get(s.town).is_some_and(|t| t.is_out(s.gate));
    let mut of_works = vec![0.0f64; me.towns.len()];
    for s in sited.iter().filter(out) { of_works[s.town.index()] += s.hands as f64 * feeds; }
    for s in sited.iter().filter(out) {
        let there = (country[s.town.index()] / of_works[s.town.index()].max(1.0)).min(1.0);
        if let Some(l) = work.get_mut(s.tract) { l[1] += (s.hands as f64 * feeds * there) as f32; }
    }
    let each: Vec<f32> = (0..me.towns.len()).map(|t| ((country[t] - of_works[t]).max(0.0) / hands[t].max(1.0e-9)) as f32).collect();
    work.rows_mut().par_iter_mut().zip(look.board.tracts.rows()).enumerate().with_min_len(1024).for_each(|(i, (l, line))| {
        if line.hands <= 0.0 { return; }
        if let Some(t) = me.sells.get(TractId::new(i)).copied().flatten() { l[0] = line.hands * each[t.index()]; }
    });
    work
}

/// Heads that live in the houses on the farms, by tract: as many to a room as those who hold them have on the
/// whole.
fn on_farms(me: &Towns, look: &Look) -> Vec<(TractId, f64)> {
    let mut heads = vec![[0.0f64; 2]; me.towns.len()];
    for (_, g) in look.board.groups_alive().filter(|(_, g)| g.farm_rooms > 0.0 && g.town.index() < me.towns.len()) {
        let n = (g.women + g.men + g.children).saturating_sub(g.roofless) as f64;
        let x = &mut heads[g.town.index()];
        (x[0], x[1]) = (x[0] + n * (g.farm_rooms / g.rooms.max(g.farm_rooms)) as f64, x[1] + g.farm_rooms as f64);
    }
    let lived = |t: &land::Tract| t.homes.iter().map(|h| homes::rooms_in(look.facts, h.build, h.storeys) * (h.count - h.empty.min(h.count)) as f64).sum::<f64>();
    let rows: Vec<(TractId, TownId, f64)> = look.land.tracts.iter().filter(|(_, t)| !t.homes.is_empty()).filter_map(|(id, t)| Some((id, me.sells.get(id).copied().flatten()?, lived(t)))).collect();
    let mut all = vec![0.0f64; me.towns.len()];
    for (_, t, n) in &rows { all[t.index()] += n; }
    rows.into_iter().map(|(id, t, n)| (id, n * heads[t.index()][0] / all[t.index()].max(1e-9))).collect()
}

/// By what somebody is known for good.
pub(crate) fn key_of_party(look: &Look, who: Party) -> Key {
    match who {
        Party::Group(g) => look.board.groups.get(g).map_or(key_of("group").and(g.0 as u64), |l| l.key),
        Party::Firm(f) => look.board.firms.get(f).map_or(key_of("firm").and(f.0 as u64), |l| l.key),
        Party::Works(w) => look.board.works.get(w).map_or(key_of("works").and(w.0 as u64), |l| l.key),
        Party::Council(t) => key_of("council").and(t.0 as u64),
        Party::Farms(t) => key_of("farms").and(t.0 as u64),
        Party::Merchant(m) => key_of("merchant").and(m.0 as u64),
        Party::Bank(b) => key_of("bank").and(b.0 as u64),
        Party::Project(p) => key_of("project").and(p.0 as u64),
        Party::State => key_of("state"),
        Party::Hand => key_of("hand"),
        Party::Nobody => key_of("nobody"),
    }
}

/// Somebody's purse in a town, if they keep one there.
pub(crate) fn purse_in(look: &Look, who: Party, town: TownId) -> Option<PurseId> {
    look.books.purses_of(who).into_iter().find(|p| { let p = look.books.purse(*p); p.home == town && !p.closed })
}

/// Under what name somebody goes by now: that of the family with which his has moved in since, if it has.
pub(crate) fn who_now(look: &Look, who: Party) -> Party {
    match who {
        Party::Group(g) => look.board.heir_of(g).map_or(who, Party::Group),
        _ => who,
    }
}

/// What somebody is like, drawn once for life. A family is the same when it lets rooms as when it lends. For others who
/// have houses it is drawn here.
pub(crate) fn temper(look: &Look, who: Party) -> Temper {
    if let Some(theirs) = look.board.temper(who) { return theirs; }
    Temper::draw(look.givens, look.chance.who(key_of_party(look, who)), look.given(&cost::WAITING))
}
