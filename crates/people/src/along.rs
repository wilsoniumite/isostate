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

use crate::group::{Group, Kind};
use crate::kit::Kit;
use crate::memory::{Days, Habits, Means, Sums};
use crate::passing::{Moved, Pass, PassWhy, SomeHouses, Will};
use crate::{People, TAG_PASS};
use base::*;
use board::{Call, LivesOn, Look, Tray};
use books::{BookAct, Deal, Leased, Terms, Why};
use judging::Temper;

/// Not before their things are there, and nobody knows yet when that will be.
const SOME_DAY: Day = Day(i32::MAX);

/// Those who live on a piece of land when they do not live from it: the smiths and weavers of its
/// villages. Landlords and masters stay with what is theirs.
const COME_ALONG: [LivesOn; 2] = [LivesOn::Shopwork, LivesOn::Office];

/// What one group gives to those of it who go: what stands in a book, and what does not.
struct Part { pass: Pass, goes: Goes, share: f64 }

/// What those who go have been so far and have at home, for a group that begins with them or takes them in.
struct Goes { phase: u32, temper: Temper, sums: Sums, means: Means, habits: Habits, days: Days, known_since: Day }

impl People {
    /// Land sells in another town now, and whoever lives on it goes along: those who work it,
    /// and the smiths and weavers of its villages, each kind in the measure in which it lives
    /// out there. As many go as the board says live on it ([`board::Board::live`]), so a new
    /// market has the people it was founded for.
    pub(crate) fn districts(&mut self, look: &Look, kit: &Kit, moved: &[Moved], tray: &mut Tray) {
        let mut hands = vec![0.0f64; self.towns.len()];
        for (_, t) in look.board.tracts.iter() {
            if let Some(m) = t.market
                && let Some(h) = hands.get_mut(m.index())
            {
                *h += t.hands as f64;
            }
        }
        let begun: Vec<TownId> = moved.iter().map(|m| m.to).filter(|t| self.towns.get(t.index()).is_some_and(|t| t.groups.is_empty())).collect();
        for m in moved {
            let (from, to) = (m.from, m.to);
            if from == to || self.towns.get(from.index()).is_none_or(|t| t.gone) || self.towns.get(to.index()).is_none_or(|t| t.gone) {
                continue;
            }
            let out = look.board.towns.get(from).map_or([0.0; board::LIVINGS.len()], |t| t.out);
            // The board may count the tract with either town already.
            let farms = m.hands / hands[from.index()].max(m.hands).max(1e-9);
            // Whoever goes to a second town goes out of those who are left.
            hands[from.index()] = (hands[from.index()] - m.hands).max(0.0);
            let live_out = |of: &[LivesOn]| -> f64 { self.towns[from.index()].groups.iter().filter(|g| of.contains(&g.kind.lives)).map(|g| g.heads() as f64 * out[g.kind.lives as usize] as f64).sum() };
            let others = ((m.people - live_out(&[LivesOn::Land]) * farms) / live_out(&COME_ALONG).max(1.0)).clamp(0.0, 1.0);
            // Where a market has begun some of the old town's smiths and bakers go after those who bought of them (`towns`, `hands_for`, has
            // counted on it).
            let custom = if begun.contains(&to) { (m.people / self.towns[from.index()].groups.iter().map(|g| g.heads() as f64).sum::<f64>().max(1.0)).min(1.0) * look.given(&cost::given::FOLLOWS_CUSTOM) } else { 0.0 };
            let mut parts = Vec::new();
            for g in self.towns[from.index()].groups.iter_mut() {
                let part = match g.kind.lives {
                    LivesOn::Land => farms,
                    kind if COME_ALONG.contains(&kind) => { let there = others * out[kind as usize] as f64; there + (1.0 - there) * custom }
                    _ => continue,
                };
                if part > 0.0 { parts.extend(cut(look, g, to, part)); }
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
                if let Some(g) = self.group_mut(into) { g.goes_on_as(goes, new); }
                tray.call(Call::Along { from: id, to: into, town: to, share: share as f32 });
            }
        }
    }
}

/// Cuts a group in two. None if nobody goes.
fn cut(look: &Look, g: &mut Group, to: TownId, part: f64) -> Option<Part> {
    let all = g.grown_ups().max(1);
    let (grown, kids) = g.take(crate::town::year_of(look.day), |_| part, true, look.luck(g.key, "district"));
    if grown.is_empty() { return None; }
    let share = grown.iter().map(|c| c.n[0] + c.n[1]).sum::<u32>() as f64 / all as f64;
    let goes = g.gives(share);
    // Fewer live here from tonight, and the board has to say so: those who came are
    // on it already in the other town.
    g.days.touched = look.day;
    let goods = look.books.stores_of(g.party()).into_iter().flat_map(|s| look.books.store(s).goods.iter()).map(|(good, n)| (*good, n.share(share))).filter(|x| x.1.is_some()).collect();
    let own = own_homes(look, g, to);
    let homes = homes_of(look, g, &own, to, share);
    let houses = own.into_iter().filter(|h| h.0 == to).map(|(_, street, h)| SomeHouses { street, build: h.build, built: h.built, count: h.own, home: Some(h.row()) }).collect();
    let pass = Pass { grown, kids, coin: goes.sums.last_coin, goods, homes, houses, ..Pass::from(g, Kind { town: to, ..g.kind }, PassWhy::District) };
    Some(Part { pass, goes, share })
}

/// Houses in which a group lives as its own landlord, in the streets and lanes of its town and of another.
fn own_homes(look: &Look, g: &Group, to: TownId) -> Vec<(TownId, StreetId, land::Houses)> {
    let here = |s: &StreetId| look.land.streets.get(*s).filter(|s| s.gone.is_none() && (s.town == to || s.town == g.kind.town));
    look.land.houses_of(g.party()).into_iter().filter_map(|id| Some((id, here(&id)?))).flat_map(|(id, s)| s.houses.iter().filter(|h| h.owner == g.party() && h.own > 0).map(move |h| (s.town, id, *h))).collect()
}

/// The rooms of those who go. Nobody leaves his bed because his field sells its corn elsewhere from today:
/// they rent on in the lane where they have lived, until the lease is over. A lane that comes along brings
/// all its tenants, and those who live there in a house of their own; of the leases in the other lanes so many go with
/// them as they still need. Who owns the house he lives in is among those who stay, if it does.
fn homes_of(look: &Look, g: &Group, own: &[(TownId, StreetId, land::Houses)], to: TownId, share: f64) -> Vec<DealId> {
    let mut all: Vec<(DealId, f64, bool)> = g.holds.leases.iter().filter_map(|id| {
        let Terms::Lease { what: Leased::Rooms { street, rooms }, .. } = look.books.deal(*id).terms else { return None };
        Some((*id, rooms as f64, look.land.streets.get(street).is_some_and(|s| s.town == to)))
    }).collect();
    all.sort_by_key(|l| l.0);
    let sum = |comes: bool| all.iter().filter(|l| l.2 == comes).map(|l| l.1).sum::<f64>();
    let (comes, stays) = (sum(true), sum(false));
    let own = |town: TownId| own.iter().filter(|h| h.0 == town).map(|(.., h)| cost::rooms_in(look.facts, h.build, h.storeys) * h.own as f64).sum::<f64>();
    let (own_comes, own_stays) = (own(to), own(g.kind.town));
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
    fn gives(&mut self, share: f64) -> Goes {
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
        Goes { phase: *phase, temper: *temper, sums: sums.parts(share), means: means.clone(), habits: habits.clone(), days: *days, known_since: holds.trust.since }
    }

    /// These have come along with their land. A group that begins with them (`new`) goes on as they did; one that was there already has them beside
    /// its own. What they are like it knows already ([`People::join`]).
    fn goes_on_as(&mut self, goes: Goes, new: bool) {
        let Goes { phase, temper, sums, means, habits, days, known_since } = goes;
        self.coming.unpacks = Some(SOME_DAY);
        if !new {
            // Not taken along so far: their hours, their schooling, and what they pay in taxes.
            self.sums.joins(Sums { able: Default::default(), school_need: Default::default(), school_had: Default::default(), taken: 0.0, ..sums });
            return;
        }
        (self.phase, self.temper) = (phase, temper);
        self.sums = Sums { drawer: self.sums.drawer, ..sums };
        let m = &self.means;
        self.means = Means { skill: m.skill, learnt: m.learnt, childhood: m.childhood, put_off: m.put_off, died: m.died, ..means };
        // In another market they look round anew for a fair and for a harvest to go to.
        self.habits = Habits { goes: 0.0, away: None, ..habits };
        self.days = Days { touched: self.days.touched, ..days };
        // What was bought on trust is owed by those who stay, and so much coin was left with them. But
        // everybody knows how long these have been in trade.
        self.holds.trust.since = known_since;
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

/// A works on land that goes to another market keeps its hands, for they live beside it. Its promises
/// to those who have come along with it are theirs from now on. Those of the farms are for `fields`
/// to hand over, since the farm itself is another one then ([`Call::Along`]).
pub(crate) fn follow_their_work(look: &Look, w: &Will, purse: PurseId, tray: &mut Tray) {
    if !w.with_their_land { return; }
    let (from, to) = (Party::Group(w.from), Party::Group(w.to));
    let Some(town) = look.board.groups.get(w.to).map(|g| g.town) else { return };
    for id in look.books.is_owed(from) {
        let deal = look.books.deal(id);
        let (Party::Works(works), Terms::Job { hours_a_day, .. }, None) = (deal.from, &deal.terms, deal.ended) else { continue };
        if hours_a_day.is_none() || look.board.works.get(works).is_none_or(|l| l.town != town) { continue; }
        let new = Deal { key: deal.key.and(look.day.0 as i64 as u64), to, to_purse: purse, since: look.day, behind: Coin::NONE, missed: 0, ..deal.clone() };
        tray.book(from, TAG_PASS, BookAct::End { deal: id });
        tray.book(to, TAG_PASS, BookAct::Agree(new));
    }
}
