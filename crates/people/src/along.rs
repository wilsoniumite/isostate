//! Whoever goes along when the land he lives on sells in another town.
//!
//! Nobody moves on that day. The same families sit in the same houses with the same sacks in the
//! loft, reap the same fields and go to work for the same farm. Only the market has another name.
//! So each of the groups that live out there is cut in two, by as large a part as lives on the land
//! that goes, and the part that goes keeps everything: what it knows and is used to, its coin, its
//! larder, its bench, its rooms, its ground and its places at work.
//!
//! For a long time only the people, their coin and their rooms went, and the larder stayed with
//! those who had the old market still. Every town that was founded went hungry within weeks.
//!
//! It takes three evenings: they hear of their market and are a group of it; their purse and store
//! are open; and their things are carried over ([`Will`]). Until then they do nothing
//! ([`crate::memory::Coming`]).

use crate::group::{Group, Kind, whole};
use crate::kit::Kit;
use crate::making::Bench;
use crate::memory::{Days, Habits, Means, Parted, Sums};
use crate::passing::{Moved, Pass, PassWhy, SomeHouses, Will, can_pass};
use crate::{People, TAG_PASS};
use base::*;
use board::{Call, LivesOn, Look, Tray};
use books::{BookAct, Deal, Leased, Terms, Why};
use cost::Bed;
use judging::Temper;
use std::collections::BTreeMap;

/// Not before their things are there, and nobody knows yet when that will be.
pub(crate) const SOME_DAY: Day = Day(i32::MAX);

/// Those who go after their customers when these have a market of their own. A master stays with his shop, and nobody counts on him (`towns`, founders.rs).
const AFTER_CUSTOM: [LivesOn; 2] = [LivesOn::Shopwork, LivesOn::Office];

/// What one group gives to those of it who go: what stands in a book, and what does not.
struct Part { pass: Pass, goes: Goes, share: f64 }

/// What those who go have been so far and have at home, for a group that begins with them or takes them in.
#[derive(Clone)]
struct Goes { phase: u32, temper: Temper, sums: Sums, means: Means, habits: Habits, days: Days, jobs: Vec<Parted>, known_since: Day }

impl People {
    /// Land sells in another town now, and whoever lives on it goes along, whatever he lives from: each group by the beds that it has there ([`cost::beds`]), in
    /// the lanes of the villages that lie on it, in the houses on its farms, and out there without a roof.
    pub(crate) fn districts(&mut self, look: &Look, kit: &Kit, moved: &[Moved], tray: &mut Tray) {
        let begun: Vec<TownId> = moved.iter().map(|m| m.to).filter(|t| self.towns.get(t.index()).is_some_and(|t| t.groups.is_empty())).collect();
        // Of each group so large a part has gone this evening already: whoever goes to a second town goes out of those who are left.
        let mut gone: BTreeMap<GroupId, f64> = BTreeMap::new();
        for m in moved {
            let (from, to) = (m.from, m.to);
            if from == to || self.towns.get(from.index()).is_none_or(|t| t.gone) || self.towns.get(to.index()).is_none_or(|t| t.gone) {
                continue;
            }
            let land = Ground::of(look, m);
            // Where a market has begun some of the smiths and bakers in the old town's streets go after those who bought of them (`towns`, `hands_for`, has
            // counted on it). Whoever has his shop in some other village has his customers there.
            let custom = if begun.contains(&to) { (land.people / self.towns[from.index()].groups.iter().map(|g| g.heads() as f64).sum::<f64>().max(1.0)).min(1.0) * look.given(&cost::given::FOLLOWS_CUSTOM) } else { 0.0 };
            let mut parts = Vec::new();
            for g in self.towns[from.index()].groups.iter_mut() {
                // A master stays with his shop, which has its customers in the old market; and students are where their university is.
                if matches!(g.kind.lives, LivesOn::Study | LivesOn::Business) { continue; }
                let there = land.has(look, g);
                let all = if custom > 0.0 && AFTER_CUSTOM.contains(&g.kind.lives) { there + in_the_streets(look, g) * custom } else { there };
                let before = gone.entry(g.id).or_default();
                let left = 1.0 - *before;
                let part = (all / left.max(1e-9)).min(1.0);
                *before = (*before + all).min(1.0);
                if part > 0.0 { parts.extend(cut(look, g, to, part, left, &land)); }
            }
            // The town they leave adds up its people once a week, and the new one tomorrow. Until then
            // they would stand on both lines.
            let old = &mut self.towns[from.index()];
            old.touched = look.day;
            // What happened to them within the year goes along.
            let (go, stay): (f64, f64) = (parts.iter().map(|p| p.pass.heads() as f64).sum(), old.groups.iter().map(|g| g.heads() as f64).sum());
            let mut year = std::mem::take(&mut old.counted);
            let part = go / (go + stay).max(1.0);
            self.towns[to.index()].counted.take_from(&mut year, part);
            let old = &mut self.towns[from.index()];
            old.counted = year;
            for n in old.line.in_a_year.iter_mut().chain(&mut old.line.dead_of).chain(&mut old.line.in_streets) { *n *= 1.0 - part as f32; }
            for (born, n) in parts.iter().flat_map(|p| p.pass.grown.iter().map(|c| (c.born, c.n)).chain(p.pass.kids.iter().map(|k| (k.born, k.n)))) {
                let step = crate::town::step_of(look.day, born);
                for (all, n) in old.line.ages[step].iter_mut().zip(n) { *all = all.saturating_sub(n); }
            }
            for Part { pass, goes, share } in parts {
                let new = !self.towns[to.index()].groups.iter().any(|g| g.kind == pass.to);
                let id = pass.from;
                let Some(into) = self.pass(look, kit, pass, tray) else { continue };
                if let Some(g) = self.group_mut(into) { g.goes_on_as(goes, new, look.day); }
                tray.call(Call::Along { from: id, to: into, town: to, share: share as f32 });
            }
        }
    }
}

/// A piece of land that comes under another market, and who lives on it.
struct Ground {
    /// Its villages: lanes that belong to one of them go along.
    villages: Vec<VillageId>,
    /// The market that has begun in one of these villages. What were its lanes are the streets of that by now, and whoever lives in them goes along like all the others.
    begins: Option<TownId>,
    /// People who were counted there.
    people: f64,
    /// Of all rooms on the farms of the town in which somebody lives, the part that stands there; of all its people without a roof the part that is there; and of all who live
    /// on its land.
    farms: f64,
    open: f64,
    country: f64,
}

impl Ground {
    fn of(look: &Look, m: &Moved) -> Ground {
        let board = look.board;
        let mut comes = vec![false; look.land.tracts.len()];
        for t in &m.tracts { if let Some(c) = comes.get_mut(t.index()) { *c = true; } }
        let live = |t: &TractId| board.live.get(*t).map_or(0.0, |l| (l[0] + l[1]) as f64);
        // A market that begins has its land on the board before its people are told of it, so there the old town has only what is left to it. Where a village goes over
        // to another market all of it is still the old town's.
        let (mut farm, mut all_farm) = (0.0, 0.0);
        for (id, t) in look.land.tracts.iter().filter(|x| !x.1.homes.is_empty()) {
            if !comes[id.index()] && board.tracts.get(id).is_none_or(|l| l.market != Some(m.from)) { continue; }
            let rooms: f64 = t.homes.iter().map(|h| cost::rooms_in(look.facts, h.build, h.storeys) * (h.count - h.empty.min(h.count)) as f64).sum();
            all_farm += rooms;
            if comes[id.index()] { farm += rooms; }
        }
        let (mut villages, mut begins, mut open, mut all_open) = (Vec::new(), None, 0.0, 0.0);
        // The same with the villages, and the one in which the market is held is under none.
        for (id, v) in board.villages.iter().filter(|(_, v)| v.gone.is_none()) {
            let goes = comes.get(v.tract.index()) == Some(&true);
            if goes || v.town == Some(m.from) { all_open += v.roofless as f64; }
            if goes { villages.push(id); begins = begins.or(v.market); open += v.roofless as f64; }
        }
        let people: f64 = m.tracts.iter().map(live).sum();
        let country = board.towns.get(m.from).map_or(0.0, |t| t.country as f64);
        let part = |of: f64, all: f64| if all > 0.0 { (of / all).min(1.0) } else { 0.0 };
        Ground { villages, begins, people, farms: part(farm, all_farm), open: part(open, all_open), country: part(people, country) }
    }

    fn lane(&self, look: &Look, street: StreetId) -> bool {
        match look.board.lane_of.get(street).copied().flatten() {
            Some(v) => self.villages.contains(&v),
            None => self.begins.is_some() && look.land.streets.get(street).map(|s| s.town) == self.begins,
        }
    }

    /// The part of a group that has its bed there.
    fn has(&self, look: &Look, g: &Group) -> f64 {
        let out = look.board.towns.get(g.kind.town).map_or(0.0, |t| t.out[g.kind.lives as usize].clamp(0.0, 1.0) as f64);
        cost::beds(look, g.id).into_iter().map(|(bed, part)| part * match bed {
            Bed::Street(s) => self.lane(look, s) as u8 as f64,
            Bed::Farm => self.farms,
            Bed::Open => self.open,
            // With others who live as they do.
            Bed::Lodged => if g.kind.lives == LivesOn::Land { self.farms } else { out * self.country },
        }).sum::<f64>().min(1.0)
    }
}

/// The part of a group that has its bed in the streets of its town, and not in the lanes on its land.
fn in_the_streets(look: &Look, g: &Group) -> f64 {
    let street = |s: StreetId| look.land.streets.get(s).is_some_and(|x| x.town == g.kind.town) && look.board.lane_of.get(s).copied().flatten().is_none();
    cost::beds(look, g.id).into_iter().filter(|(bed, _)| matches!(bed, Bed::Street(s) if street(*s))).map(|b| b.1).sum()
}

/// Cuts a group in two. None if nobody goes. `left` is what others have left of it who went to another town this evening: its larder stands in the books as it was this morning.
fn cut(look: &Look, g: &mut Group, to: TownId, part: f64, left: f64, land: &Ground) -> Option<Part> {
    let all = g.grown_ups().max(1);
    let (grown, kids) = g.take(crate::town::year_of(look.day), |_| part, true, look.luck(g.key, "district"));
    if grown.is_empty() { return None; }
    let share = grown.iter().map(|c| c.n[0] + c.n[1]).sum::<u32>() as f64 / all as f64;
    let mut goes = g.gives(share, look);
    // The houses on the farms go with the ground they stand on, and with whoever lives in them.
    let farm: [f32; 2] = std::array::from_fn(|n| g.sums.roofs.farm[n] + goes.sums.roofs.farm[n]);
    (goes.sums.roofs.farm, g.sums.roofs.farm) = (farm.map(|n| n * land.farms as f32), farm.map(|n| n * (1.0 - land.farms) as f32));
    // Fewer live here from tonight, and the board has to say so: those who came are
    // on it already in the other town.
    g.days.touched = look.day;
    let goods = look.books.stores_of(g.party()).into_iter().flat_map(|s| look.books.store(s).goods.iter()).map(|(good, n)| (*good, n.share(share * left))).filter(|x| x.1.is_some()).collect();
    let own = own_homes(look, g, land);
    let homes = homes_of(look, g, &own, land, share);
    let mut houses: Vec<SomeHouses> = own.into_iter().filter(|h| h.0).map(|(_, street, h)| SomeHouses { street, build: h.build, built: h.built, count: h.own, home: Some(h.row()) }).collect();
    let (deals, lets) = owned(look, g, to, share);
    houses.extend(lets);
    let pass = Pass { grown, kids, coin: goes.sums.last_coin, goods, deals, homes, houses, ..Pass::from(g, Kind { town: to, ..g.kind }, PassWhy::District) };
    Some(Part { pass, goes, share })
}

/// What a group has out in the rent of fields, in shares, in loans and in houses in which others live: whoever goes has as large a part of that as of its coin, and is paid from afar
/// where it lies elsewhere, like whoever stays. Nobody has written down which of its families it is whose field or whose loan that is. But not the shops in which some of them work.
fn owned(look: &Look, g: &Group, to: TownId, share: f64) -> (Vec<(DealId, f32)>, Vec<SomeHouses>) {
    // Land may go to two towns on one evening, and who goes to the second does not draw again what has gone to the first.
    let luck = look.luck(g.key, "what goes along").nth(to.0 as i64);
    let deals = look.books.is_owed(g.party()).into_iter().enumerate().filter_map(|(n, id)| {
        let d = look.books.deal(id);
        if d.ended.is_some() || !can_pass(&d.terms) || g.holds.shops.iter().any(|s| s.deal == id) { return None; }
        match d.terms {
            Terms::Lease { .. } => Some((id, share as f32)),
            _ => luck.nth(n as i64).happens(share).then_some((id, 1.0)),
        }
    }).collect();
    let mut houses = Vec::new();
    for street in look.land.houses_of(g.party()) {
        let Some(s) = look.land.streets.get(street).filter(|s| s.gone.is_none()) else { continue };
        for (n, h) in s.houses.iter().enumerate().filter(|(_, h)| h.owner == g.party()) {
            let count = whole(h.for_others() as f64 * share, luck.why("houses").nth(1000 * (street.0 as i64 + 1) + n as i64)).min(h.for_others());
            if count > 0 { houses.push(SomeHouses { street, build: h.build, built: h.built, count, home: None }); }
        }
    }
    (deals, houses)
}

/// Houses in which a group lives as its own landlord, and whether they stand on the land that goes.
fn own_homes(look: &Look, g: &Group, land: &Ground) -> Vec<(bool, StreetId, land::Houses)> {
    let here = |s: StreetId| look.land.streets.get(s).filter(|s| s.gone.is_none());
    look.land.houses_of(g.party()).into_iter().filter_map(|id| Some((id, land.lane(look, id), here(id)?))).flat_map(|(id, goes, s)| s.houses.iter().filter(|h| h.owner == g.party() && h.own > 0).map(move |h| (goes, id, *h))).collect()
}

/// The rooms of those who go. Nobody leaves his bed because his field sells its corn elsewhere from today:
/// they rent on in the lane where they have lived, until the lease is over. A lane that comes along brings
/// all its tenants, and those who live there in a house of their own; of the leases in the other lanes so many go with
/// them as they still need. Who owns the house he lives in is among those who stay, if it does.
fn homes_of(look: &Look, g: &Group, own: &[(bool, StreetId, land::Houses)], land: &Ground, share: f64) -> Vec<DealId> {
    let mut all: Vec<(DealId, f64, bool)> = g.holds.leases.iter().filter_map(|id| {
        let Terms::Lease { what: Leased::Rooms { street, rooms }, .. } = look.books.deal(*id).terms else { return None };
        Some((*id, rooms as f64, land.lane(look, street)))
    }).collect();
    all.sort_by_key(|l| l.0);
    let sum = |comes: bool| all.iter().filter(|l| l.2 == comes).map(|l| l.1).sum::<f64>();
    let (comes, stays) = (sum(true), sum(false));
    let own = |goes: bool| own.iter().filter(|h| h.0 == goes).map(|(.., h)| cost::rooms_in(look.facts, h.build, h.storeys) * h.own as f64).sum::<f64>();
    let (own_comes, own_stays) = (own(true), own(false));
    let part = ((share * (comes + stays + own_comes + own_stays) - comes - own_comes) / stays.max(1e-9)).clamp(0.0, 1.0);
    // Leases are not cut in two: one goes when so much is due.
    let mut due = 0.0;
    all.into_iter().filter(|(_, rooms, comes)| {
        if *comes { return true; }
        due += rooms * part;
        let goes = due >= rooms * 0.5 && part > 0.0;
        if goes { due -= rooms; }
        goes
    }).map(|l| l.0).collect()
}

impl Group {
    /// So large a part of its people goes. Gives what they are like and what they have, but for what stands in a book: that is carried after them.
    fn gives(&mut self, share: f64, look: &Look) -> Goes {
        let Group {
            phase, temper, sums, means, habits, days, holds,
            // Told in the pass itself: who goes, and what they have lived through with their coin.
            id: _, key: _, kind: _, grown: _, kids: _, lived: _,
            // What became of children who have left home is told of those who stay. What the others believe of coin that is out they ask in their new town.
            sent: _, believes: _,
            // Open under the new name tomorrow, or there already.
            purse: _, store: _, coming: _,
            recount: _,
        } = self;
        Goes { phase: *phase, temper: *temper, sums: sums.parts(share), means: means.clone(), habits: habits.clone(), days: *days, jobs: holds.parts(share, look.books, look.day), known_since: holds.trust.since }
    }

    /// These have come along with their land. A group that begins with them (`new`) goes on as they did; one that was there already has them beside
    /// its own. What they are like it knows already ([`People::join`]).
    fn goes_on_as(&mut self, goes: Goes, new: bool, today: Day) {
        let Goes { phase, temper, sums, means, habits, days, jobs, known_since } = goes;
        // Whoever begins waits for all that he has. To those who have a purse and a barn already it comes tomorrow.
        self.coming.unpacks = Some(if new || self.coming.unpacks == Some(SOME_DAY) { SOME_DAY } else { today + 1 });
        self.holds.takes_places(jobs);
        if !new {
            self.sums.joins(sums);
            self.sums.benches = Bench::as_one(std::mem::take(&mut self.sums.benches));
            return;
        }
        (self.phase, self.temper) = (phase, temper);
        (self.sums, self.means) = (sums, means);
        // Only couples put off children, and it may be that none of these went.
        if self.wed() == 0 { self.means.put_off = 0.0; }
        // In another market they look round anew for a fair and for a harvest to go to.
        self.habits = Habits { goes: 0.0, away: None, ..habits };
        self.days = Days { touched: self.days.touched, ..days };
        // What was bought on trust is owed by those who stay, and so much coin was left with them. But
        // everybody knows how long these have been in trade.
        self.holds.trust.since = known_since;
    }
}

/// Of two lists of what can be counted, whatever is no longer what it was.
fn apart(which: &str, was: &[(&'static str, f64)], is: &[(&'static str, f64)], out: &mut Vec<String>) {
    for ((what, was), (_, is)) in was.iter().zip(is) {
        if (was - is).abs() > 1e-4 * was.abs() + 1e-2 { out.push(format!("{which}: {what} was {was:.3} and is {is:.3}")); }
    }
}

impl People {
    /// Cuts every group in two and joins it again, and lets the smallest of every town move in with others, all in a copy in which nobody lives. Says how
    /// many there were of each, or what there is less or more of afterwards. For `iso-run check`.
    pub fn cut_and_joined(&self, look: &Look) -> Result<[usize; 2], Vec<String>> {
        let kit = Kit::new(look.facts, look.givens);
        let (mut me, mut faults, mut cut, mut moved) = (self.clone(), Vec::new(), 0, 0);
        let counts = |g: &Group| { let mut all = g.sums.counts(); all.push(("hours promised", g.at_work().iter().map(|h| *h as f64).sum())); all };
        for g in me.towns.iter_mut().flat_map(|t| &mut t.groups) {
            let (which, was, like) = (format!("group {}", g.id.0), counts(g), g.means.clone());
            let lists = (g.sums.benches.len(), g.holds.jobs.len());
            let goes = g.gives(0.3, look);
            let mut new = Group::new(g.id, g.kind, g.key, look.chance, look.day, look.givens, &kit);
            new.goes_on_as(goes.clone(), true, look.day);
            let both: Vec<_> = counts(g).into_iter().zip(counts(&new)).map(|(a, b)| (a.0, a.1 + b.1)).collect();
            apart(&format!("{which} and those who left it"), &was, &both, &mut faults);
            g.goes_on_as(goes, false, look.day);
            apart(&format!("{which}, cut in two and joined"), &was, &counts(g), &mut faults);
            // It can happen every few days, and then a list that grows a little each time grows without end.
            if g.sums.benches.len() > lists.0 || g.holds.jobs.len() > lists.1 { faults.push(format!("{which} has more benches or places at work since it was cut in two and joined")); }
            g.means.joins(&like, 0.3, 0.2, look.given(&crate::given::HUNGRY_UNDER) as f32);
            if g.means != like { faults.push(format!("{which} is no longer what it was when people like its own have joined it")); }
            cut += 1;
        }
        // Everybody together: what goes by the head, and what each of them is.
        let all = |me: &People| -> Vec<(&'static str, f64)> {
            let mut out: Vec<(&'static str, f64)> = Vec::new();
            for g in me.towns.iter().flat_map(|t| &t.groups) {
                let (heads, m) = (g.heads() as f64, &g.means);
                let each = [("women", g.women() as f64), ("men", g.men() as f64), ("children", g.children() as f64), ("wives", g.wed() as f64)];
                let mean = [("how well they live", m.life), ("how well they are used to live", m.usual), ("their childhood", m.childhood), ("what they eat", m.body), ("their school", m.school)];
                let these = counts(g).into_iter().chain(each).chain(mean.map(|(what, n)| (what, n as f64 * heads)));
                if out.is_empty() { out = these.collect(); } else { for (all, this) in out.iter_mut().zip(these) { all.1 += this.1; } }
            }
            out
        };
        for t in 0..self.towns.len() {
            let Some(id) = me.towns[t].groups.iter().filter(|g| g.grown_ups() > 0).min_by_key(|g| (g.grown_ups(), g.id)).map(|g| g.id) else { continue };
            let was = all(&me);
            me.fold(look, id, &mut Tray::new());
            if me.now(id) == id { continue; }
            apart(&format!("group {} moved in with {}", id.0, me.now(id).0), &was, &all(&me), &mut faults);
            moved += 1;
        }
        if faults.is_empty() { Ok([cut, moved]) } else { Err(faults) }
    }
}

/// Carries goods from the stores of one group to that of another, as far as they are still there.
/// Most lie at home; those of a group that has only just moved in with others lie where it lived.
pub(crate) fn carry(look: &Look, from: GroupId, to: Option<StoreId>, goods: &[(GoodId, Amount)], why: Why, tray: &mut Tray) {
    let Some(to) = to.filter(|_| !goods.is_empty()) else { return };
    let who = Party::Group(from);
    let stores = look.books.stores_of(who);
    for &(good, much) in goods {
        let mut left = much;
        for s in &stores {
            let most = look.books.has(*s, good).min(left);
            if !most.is_some() || *s == to { continue; }
            left -= most;
            tray.book(who, TAG_PASS, BookAct::Move { from: *s, to, good, most, why });
        }
    }
}

/// Nobody loses his place because the land on which he lives sells elsewhere from today: whoever has come along with it has as large a part of every place of his group as of its people, and goes
/// on being paid by whoever paid him. Whoever serves in a house that has come along serves it here (`house`: what that household is now, and its purse). And a works that stands on that land
/// keeps its hands, those who live beside it and those who come from further off: as many hours as those have to give who have come along with it are promised to them, and the rest to those who
/// stay as before. The promises of the farms are for `fields` to hand over, since the farm itself is another one then ([`Call::Along`]). `left` is what is left of a place of which others have taken
/// a part this evening.
pub(crate) fn follow_their_work(look: &Look, w: &Will, g: &Group, purse: PurseId, house: impl Fn(GroupId) -> Option<(GroupId, PurseId)>, left: &mut BTreeMap<DealId, Amount>, tray: &mut Tray) {
    let (from, to) = (Party::Group(w.from), Party::Group(w.to));
    let Some(town) = look.board.groups.get(w.to).map(|g| g.town) else { return };
    let mut free = ((g.sums.able.own + g.sums.able.other - g.at_work().iter().sum::<f32>()) as f64).max(0.0);
    for id in look.books.is_owed(from) {
        let deal = look.books.deal(id);
        let (Terms::Job { trade, hours_a_day, wage }, None) = (&deal.terms, deal.ended) else { continue };
        let hours_a_day = left.get(&id).copied().unwrap_or(*hours_a_day);
        let (all, had) = (hours_a_day.to_f64(), g.holds.jobs.iter().find(|j| j.deal == id).map_or(0.0, |j| j.hours as f64));
        let (pays, from_purse, goes) = match deal.from {
            Party::Farms(_) => continue,
            // A house of which nobody has come keeps whoever serves there.
            Party::Group(h) => { let Some((h, purse)) = house(h) else { continue }; (Party::Group(h), purse, all.min(had)) }
            Party::Works(works) if look.board.works.get(works).is_some_and(|l| l.town == town) => (deal.from, deal.from_purse, all.min(had + free)),
            _ => (deal.from, deal.from_purse, all.min(had)),
        };
        free = (free - (goes - had).max(0.0)).max(0.0);
        let goes = Amount::from_f64(goes).min(hours_a_day);
        if !goes.is_some() { continue; }
        let stays = hours_a_day - goes;
        left.insert(id, stays);
        // Where some of it stays, the old promise asks on its next payday for the whole week, for fewer hours: so the new one has the same payday, and asks for these. One that ends
        // is paid up to today.
        let since = if stays.is_some() { deal.since } else { look.day };
        let new = Deal { key: deal.key.and(w.to.0 as u64).and(look.day.0 as i64 as u64), from: pays, from_purse, to, to_purse: purse, terms: Terms::Job { trade: *trade, hours_a_day: goes, wage: *wage }, since, behind: Coin::NONE, missed: 0, ..deal.clone() };
        tray.book(from, TAG_PASS, if stays.is_some() { BookAct::Alter { deal: id, terms: Terms::Job { trade: *trade, hours_a_day: stays, wage: *wage }, until: deal.until } } else { BookAct::End { deal: id } });
        tray.book(to, TAG_PASS, BookAct::Agree(new));
    }
}
