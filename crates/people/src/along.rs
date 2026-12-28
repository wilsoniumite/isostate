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

use crate::given::*;
use crate::group::{Group, Kind};
use crate::kit::Kit;
use crate::making::Bench;
use crate::passing::{EARNED, Moved, Pass, PassWhy, SomeHouses, Will};
use crate::{People, TAG_PASS};
use base::*;
use board::{Call, LivesOn, Look, Tray};
use books::{BookAct, Deal, Leased, Terms, Why};

/// Not before their things are there, and nobody knows yet when that will be.
const SOME_DAY: Day = Day(i32::MAX);

/// Those who live on a piece of land when they do not live from it: the smiths and weavers of its
/// villages. Landlords and masters stay with what is theirs.
const COME_ALONG: [LivesOn; 2] = [LivesOn::Shopwork, LivesOn::Office];

/// What one group gives to those of it who go.
struct Part { pass: Pass, was: Group, share: f64 }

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
            for Part { pass, was, share } in parts {
                let new = !self.towns[to.index()].groups.iter().any(|g| g.kind == pass.to);
                let (id, coin) = (pass.from, pass.coin);
                let Some(into) = self.pass(look, kit, pass, tray) else { continue };
                if let Some(g) = self.group_mut(into) { g.goes_on_as(was, share, coin, new); }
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
    // What it was like, for those who go on as they did. Its people are gone from it by now, and nobody asks it for them. Whenever a
    // field changes its market every group of the town is asked, and hardly one has anybody who goes.
    let was = g.clone();
    let share = grown.iter().map(|c| c.n[0] + c.n[1]).sum::<u32>() as f64 / all as f64;
    g.keeps_part(1.0 - share);
    // The purse and what lies at the bank: whoever pays more than he has in it draws the rest.
    let coin = g.sums.last_coin.at_least_none().share(share);
    g.sums.last_coin -= coin;
    // Fewer live here from tonight, and the board has to say so: those who came are
    // on it already in the other town.
    g.days.touched = look.day;
    let goods = look.books.stores_of(g.party()).into_iter().flat_map(|s| look.books.store(s).goods.iter()).map(|(good, n)| (*good, n.share(share))).filter(|x| x.1.is_some()).collect();
    let (income, rent) = (g.part_income(&EARNED, share), g.sums.rent * share as f32);
    let own = own_homes(look, &was, to);
    let homes = homes_of(look, &was, &own, to, share);
    let houses = own.into_iter().filter(|h| h.0 == to).map(|(_, street, h)| SomeHouses { street, build: h.build, built: h.built, count: h.own, home: Some(h.row()) }).collect();
    let pass = Pass { grown, kids, coin, goods, homes, houses, income, rent, ..Pass::from(g, Kind { town: to, ..g.kind }, PassWhy::District) };
    Some(Part { pass, was, share })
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
    /// So large a part of everything it has that goes by the head and stands in no book: what it
    /// wants and is used to have, its hours, and what its benches do.
    fn keeps_part(&mut self, share: f64) {
        let by = share.clamp(0.0, 1.0) as f32;
        for w in &mut self.sums.wants { for x in [&mut w.heads, &mut w.plan, &mut w.base, &mut w.least, &mut w.aside, &mut w.free, &mut w.had, &mut w.fresh, &mut w.coin] { *x *= by; } }
        for s in &mut self.sums.slots { (s.need, s.got) = (s.need * by, s.got * by); }
        for w in &mut self.sums.own.work { w.1 *= by; }
        let a = &mut self.sums.able;
        for x in [&mut a.own, &mut a.other, &mut a.kitchen, &mut a.house, &mut a.hands] { *x *= by; }
        for x in [&mut self.sums.own.over, &mut self.sums.spared, &mut self.sums.mouths, &mut self.sums.rooms, &mut self.sums.lasting, &mut self.sums.helped, &mut self.sums.smokes, &mut self.sums.spends, &mut self.sums.drawer, &mut self.sums.own.beyond] { *x *= by; }
        for x in self.sums.school_need.iter_mut().chain(&mut self.sums.school_had).chain(&mut self.sums.leased).chain([&mut self.sums.freight]) { *x *= by; }
        self.sums.roofs.keeps_part(by);
        for b in &mut self.sums.benches { b.keeps_part(share); }
    }

    /// Those who have come along were so large a part of `was`. A group that begins with them (`new`)
    /// goes on as they did; one that was there already has them beside its own.
    fn goes_on_as(&mut self, mut was: Group, share: f64, coin: Coin, new: bool) {
        was.keeps_part(share);
        self.coming.unpacks = Some(SOME_DAY);
        self.sums.last_coin += coin;
        if !new {
            for (mine, theirs) in self.sums.wants.iter_mut().zip(&was.sums.wants) {
                for (x, y) in [(&mut mine.heads, theirs.heads), (&mut mine.plan, theirs.plan), (&mut mine.base, theirs.base), (&mut mine.least, theirs.least), (&mut mine.aside, theirs.aside), (&mut mine.free, theirs.free), (&mut mine.had, theirs.had), (&mut mine.fresh, theirs.fresh), (&mut mine.coin, theirs.coin)] { *x += y; }
            }
            for (mine, theirs) in self.sums.slots.iter_mut().zip(&was.sums.slots) { (mine.need, mine.got) = (mine.need + theirs.need, mine.got + theirs.got); }
            for (x, y) in [(&mut self.sums.own.over, was.sums.own.over), (&mut self.sums.spared, was.sums.spared), (&mut self.sums.mouths, was.sums.mouths), (&mut self.sums.rooms, was.sums.rooms), (&mut self.sums.lasting, was.sums.lasting), (&mut self.sums.helped, was.sums.helped), (&mut self.sums.smokes, was.sums.smokes), (&mut self.sums.spends, was.sums.spends), (&mut self.sums.drawer, was.sums.drawer), (&mut self.sums.own.beyond, was.sums.own.beyond)] { *x += y; }
            for (x, y) in self.sums.leased.iter_mut().zip(was.sums.leased) { *x += y; }
            self.sums.freight += was.sums.freight;
            self.sums.roofs.adds(&was.sums.roofs);
            // They sit down beside whoever does the same, or bring their own bench ([`crate::making::BENCHES`] are cleared
            // up when somebody next looks round).
            for theirs in was.sums.benches {
                let what = |b: &Bench| b.steps.first().map(|s| s.recipe);
                match self.sums.benches.iter_mut().find(|b| what(b) == what(&theirs)) {
                    Some(mine) => mine.takes_in(theirs),
                    None => self.sums.benches.push(theirs),
                }
            }
            return;
        }
        // What it earned since the last week was added up was paid to those who stayed.
        (self.phase, self.temper) = (was.phase, was.temper);
        (self.sums.wants, self.sums.slots, self.means.healed, self.habits.gates, self.means.table) = (was.sums.wants, was.sums.slots, was.means.healed, was.habits.gates, was.means.table);
        (self.habits.school_to, self.sums.school_need, self.habits.school_got, self.sums.school_had) = (was.habits.school_to, was.sums.school_need, was.habits.school_got, was.sums.school_had);
        (self.habits.ln_worth, self.habits.poor, self.sums.mouths, self.sums.taken) = (was.habits.ln_worth, was.habits.poor, was.sums.mouths, was.sums.taken * share as f32);
        (self.sums.able, self.habits.other, self.habits.hers, self.habits.idle_weeks) = (was.sums.able, was.habits.other, was.habits.hers, was.habits.idle_weeks);
        (self.habits.rests, self.sums.spends) = (was.habits.rests, was.sums.spends);
        // What was bought on trust is owed by those who stay, and so much coin was left with them. But
        // everybody knows how long these have been in trade.
        self.holds.trust.since = was.holds.trust.since;
        (self.sums.benches, self.habits.bench_hour, self.sums.own, self.sums.spared) = (was.sums.benches, was.habits.bench_hour, was.sums.own, was.sums.spared);
        (self.means.body, self.means.hungry_months, self.sums.helped, self.sums.smokes) = (was.means.body, was.means.hungry_months, was.sums.helped, was.sums.smokes);
        (self.sums.rooms, self.sums.lasting, self.sums.roofs, self.sums.leased, self.means.near, self.means.inside, self.sums.freight) = (was.sums.rooms, was.sums.lasting, was.sums.roofs, was.sums.leased, was.means.near, was.means.inside, was.sums.freight);
        (self.days.counted, self.days.reckoned, self.days.looked_round, self.days.thought) = (was.days.counted, was.days.reckoned, was.days.looked_round, was.days.thought);
    }
}

impl Bench {
    /// So large a part of the hands that sit at it, and of what they have made.
    fn keeps_part(&mut self, share: f64) {
        let share = share.clamp(0.0, 1.0);
        self.goes_by(share);
        for o in &mut self.outs { (o.stock, o.ready, o.sold, o.pace) = (o.stock.share(share), o.ready.share(share), o.sold.share(share), o.pace * share); }
    }

    /// Others who do the same come to sit beside them. What they had made of something else is
    /// sold here too.
    fn takes_in(&mut self, theirs: Bench) {
        let same = matches!((self.steps.first(), theirs.steps.first()), (Some(a), Some(b)) if a.recipe == b.recipe);
        if same { self.adds(&theirs); }
        self.goods = self.goods.or(&theirs.goods);
        for o in theirs.outs {
            match self.outs.iter_mut().find(|x| x.good == o.good) {
                Some(x) => (x.stock, x.pace) = (x.stock + o.stock, x.pace + if same { o.pace } else { 0.0 }),
                None => self.outs.push(o),
            }
        }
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
