//! Letting homes and shops, by the room, on the market day of each.
//!
//! A landlord offers what stands empty and asks what a room usually brings, a little less
//! when rooms are slow to go and a little more when they go at once, but never less than
//! it costs to have somebody living there. Waiting for a tenant is what keeps rents from
//! jumping: a lease binds for a year or more, so nobody lets for a song in a bad week.
//!
//! All rooms in the streets of a town are let at one price, so the better ones have to go first. A cold
//! house, or one far out, asks more by as much as living in it costs more. In a town with
//! rooms to spare it is therefore the cold, far, old houses that stand empty, and they are
//! the first to fall.
//!
//! The lanes of the villages on its land are a market of their own, on another day of the week. While both were
//! one, whoever looked for a room got one anywhere: of the clerks of a town six in ten lived out in the
//! villages within a year and their masters with them, farm hands lived by the market place, and a carter in a merchant's pay
//! walked twenty kilometres to his cart. Now each has a rent of its own, and `people` ask for rooms in the one or the other by where their
//! work is. If it is in the town, its rooms become dear, and that is what a landlord there builds for.
//!
//! Who does not pay is put out by the common rule: `people` end an agreement that they have
//! not kept for some months, and the rooms are free at the next market.
//!
//! A shop is a room at the front of a house. Whoever lets it asks no less than a family
//! would pay for it.

use crate::Towns;
use crate::given::*;
use crate::homes;
use crate::markets;
use crate::memory::*;
use crate::streets;
use crate::today::{self, Today};
use crate::villages::{self, Housed};
use crate::wear;
use base::*;
use board::{Look, Tray};
use books::{BookAct, Leased, Terms};
use land::{GroundAct, Houses};
use market::{Ask, Habit};
use rayon::prelude::*;
use std::collections::{BTreeMap, BTreeSet};

/// What came of one market day in rooms, to be entered when all towns are through.
#[derive(Default)]
pub(crate) struct Letting {
    pub tray: Tray,
    pub lets: Option<Vec<Let>>,
    pub streets: Vec<(StreetId, Told)>,
    pub town: Option<(f32, f32)>,
    /// Rooms in the lanes and those of them that stand empty; what one costs in ways to market; and the part from which one
    /// can go to work in the town.
    pub lanes: ([f32; 2], f32, f32),
    pub on_lease: (f32, ByMonth<f32>),
    pub called: Vec<Called>,
    /// Who lives in the town and who in its villages.
    pub housed: Option<Housed>,
}

/// What is let today: rooms in the streets, shops, and rooms in the lanes of the villages.
#[derive(Clone, Copy)]
pub(crate) struct Meets { pub homes: bool, pub shops: bool, pub lanes: bool }

/// Streets that are gone through by one thread at a time.
const TOGETHER: usize = 64;

/// The same of some streets of a town.
#[derive(Default)]
struct Quarter {
    tray: Tray,
    streets: Vec<(StreetId, Told)>,
    called: Vec<Called>,
    /// For each street its rooms, those in which nobody lives, and for a lane what it is to live there: pounds a year for the
    /// ways to market, and whether one can go to work in the town.
    rooms: Vec<(f64, f64, Option<(f64, bool)>)>,
    /// Landlords who have no purse in this town.
    away: Vec<Party>,
}

/// What there is to remember of a street after its market day.
pub(crate) struct Told { pub rooms: f32, pub let_out: f32, pub ask: Option<Price>, pub empty_since: Option<Day>, pub clearing: Option<Clearing> }

/// Enters the leases of yesterday. The deals are in the books by now.
pub(crate) fn enter(me: &mut Towns, look: &Look) {
    for f in std::mem::take(&mut me.fresh) {
        let Terms::Lease { what: Leased::Rooms { street, rooms }, .. } = &look.books.deal(f.deal).terms else { continue };
        // The book counts whole rooms; what was traded says how many when it does not.
        let rooms = if (*rooms as f32 - f.rooms).abs() < 1.0 { *rooms as f32 } else { f.rooms };
        // A street may have come under another town on the very day, and its leases go with it.
        let town = me.streets.get(*street).and_then(|a| a.as_ref()).map_or(f.town, |a| a.town);
        if let Some(t) = me.towns.get_mut(town) { t.lets.push(Let { deal: f.deal, street: *street, rooms, shop: f.shop }); }
    }
}

struct Row<'a> { houses: &'a Houses, rooms_each: f64, free: f64, keep: f64, warm: f64, cost: f64 }

impl Row<'_> {
    /// Of its rooms in which nobody lives, those in which somebody could. The others are waiting
    /// to fall down (`wear`).
    fn fit(&self) -> f64 { self.free * wear::fit(self.houses) }
    /// Is it of the houses that are to be pulled down for something better?
    fn makes_way(&self, c: &Clearing) -> bool { self.houses.build == c.build && self.houses.built == c.built && self.houses.owner == c.then.who && self.rooms_each as f32 == c.rooms_each }
}

/// Houses that were to make way, as things stand today: under the name by which their owner goes now, and only as many as are still his. Some may have gone to an heir or
/// to the family that lives there, and he builds as many fewer as their plots would bear. What falls by itself is not among them: it does so on the day on which he makes
/// up his mind (`streets::turn`), and after that none of them stands empty for long. None if there is nobody any more who means to build, or no plot for him.
fn still_his(look: &Look, town: TownId, mut c: Clearing, rows: &[Row]) -> Option<Clearing> {
    let who = look.last_of(c.then.who);
    if who != c.then.who { (c.then.who, c.then.purse) = (who, today::purse_in(look, who, town)?); }
    if look.board.gone_since(who).is_some() { return matches!(who, Party::Group(_)).then_some(c); }
    let his: u32 = rows.iter().filter(|r| r.makes_way(&c)).map(|r| r.houses.for_others()).sum();
    if his < c.count {
        let plot = |b: BuildId| look.facts.builds.get(b).map_or(1.0, |b| (b.floor_m2 + b.yard_m2).max(1.0));
        c.then.without(((c.count - his) as f64 * plot(c.build) / plot(c.then.build)).ceil() as u32);
        c.count = his;
    }
    (c.then.count > 0).then_some(c)
}

pub(crate) fn market(me: &Towns, look: &Look, today: &Today, id: TownId, meets: Meets) -> Letting {
    let t = &me.towns[id];
    let mut out = Letting::default();
    // A place in the books is used again once what stood there is over, so the street has to
    // be the same as well.
    let stands = |l: &Let| {
        let deal = look.books.deal(l.deal);
        deal.ended.is_none() && matches!(deal.terms, Terms::Lease { what: Leased::Rooms { street, .. }, .. } if street == l.street)
    };
    // A street that a lake has covered, or that the player has cleared, has no rooms. The families look for others: their leases end with the houses.
    let is_gone = |l: &&Let| look.land.streets.get(l.street).is_none_or(|s| s.gone.is_some());
    for l in t.lets.iter().filter(|l| stands(l)).filter(is_gone) { out.tray.book(look.books.deal(l.deal).to, NO_ANSWER, BookAct::End { deal: l.deal }); }
    // Some of those who have a room more than they need give it up, and keep the others.
    let now = |mut l: Let| { if let Terms::Lease { what: Leased::Rooms { rooms, .. }, .. } = look.books.deal(l.deal).terms { l.rooms = l.rooms.min(rooms as f32); } l };
    // What is promised is not what is paid. In a hungry year families take rooms at any rent, pay nothing and are put out again, and in one such year they
    // promised seven times what they paid. So a lease counts when it has fallen due for the first time, and its rent if none of it is owing.
    let pays = |l: Let| {
        let deal = look.books.deal(l.deal);
        let (false, Party::Group(_), Terms::Lease { a_month, .. }) = (l.shop, deal.from, &deal.terms) else { return None };
        (look.day - deal.since > deal.every).then(|| if deal.missed == 0 { a_month.to_f64() } else { ByMonth::NONE })
    };
    // A town has ten thousand of them, and each lies somewhere else in the books. So they are read side by side and added up in their own order.
    let read: Vec<(Let, Option<ByMonth<f64>>)> = t.lets.par_iter().with_min_len(256).filter(|l| stands(l) && !is_gone(l)).map(|l| { let l = now(*l); (l, pays(l)) }).collect();
    let mut taken = vec![0.0f64; me.streets.len()];
    let mut on_lease = (0.0f64, ByMonth::<f64>::NONE);
    let mut lets: Vec<Let> = Vec::with_capacity(read.len());
    for (l, pays) in read {
        if let Some(all) = taken.get_mut(l.street.index()) { *all += l.rooms as f64; }
        if let Some(coin) = pays { on_lease = (on_lease.0 + l.rooms as f64, on_lease.1 + coin); }
        lets.push(l);
    }
    out.on_lease = (on_lease.0 as f32, on_lease.1.kept());

    let Some(hour) = today.hour(look, id) else { return out };
    let rate = today.rate(look, id);
    let seen_shop = today::seen(look, id, today.wares.shop);
    let slow_to_go = |ware: WareId, lane: bool| -> f64 {
        // Weeks until the rooms that stand empty are let, at the pace of the last month.
        let sold = if today::posted(look, id) { look.board.wares[(id, ware)].sold.a_week() } else { ByWeek::NONE };
        let empty = t.stock(lane)[1] as f64;
        if empty <= 0.0 { 0.0 } else if !sold.is_some() { rate::WEEKS_IN_YEAR } else { (empty / sold.0).min(rate::WEEKS_IN_YEAR) }
    };
    let shop_weeks = slow_to_go(today.wares.shop, false);
    // Of the streets, and of the lanes.
    let places = [false, true].map(|lane| (today.wares.rooms(lane), today::seen(look, id, today.wares.rooms(lane)), slow_to_go(today.wares.rooms(lane), lane), t.stock(lane)));
    // Pounds a year for each room and each kilometre that its people have to market.
    let trips = markets::goes(look.givens)[0].trips;
    let a_km = 2.0 * trips * cost::about_km(look, id, hour) / look.given(&ROOMS_A_HEAD);
    // And what those of each village have to the work in the fields, beside the mean of all lanes.
    let (to_work, usual_work) = if meets.lanes { to_work(me, look, today, id, hour) } else { Default::default() };
    // A town has thousands of rows of houses and a handful of kinds: rooms in one, and for each
    // room what it takes to keep, to warm and to pay for.
    let kind_of = |h: &Houses, lane: bool| {
        let each = homes::standing(look, id, t, h.build, h.storeys, lane).map_or([0.0, if lane { t.lane_warm } else { t.usual_warm } as f64, 0.0], |x| {
            let n = (x.rooms as f64).max(1e-6);
            [x.keep as f64 / n, x.warm as f64, x.a_year(rate) - x.warm as f64]
        });
        (h.build, h.storeys, homes::rooms_in(look.facts, h.build, h.storeys), each)
    };

    let some_streets = |some: &[StreetId]| {
        let mut out = Quarter::default();
        // How each landlord reckons, and his purse here. He has houses in many streets.
        let mut landlords: BTreeMap<Party, Option<(PurseId, Habit)>> = BTreeMap::new();
        let mut both: [Vec<(BuildId, u8, f64, [f64; 3])>; 2] = Default::default();
        for sid in some {
            let (Some(a), Some(s)) = (me.streets.get(*sid).and_then(|a| a.as_ref()), look.land.streets.get(*sid)) else { continue };
            if s.gone.is_some() { continue; }
            let lane = a.village.and_then(|v| me.villages.get(v));
            let (ware, seen_home, home_weeks, [t_rooms, t_empty]) = &places[lane.is_some() as usize];
            let homes_meet = if lane.is_some() { meets.lanes } else { meets.homes };
            // Who sells to a town does not do it from a cottage out in the fields.
            let shops_meet = meets.shops && lane.is_none();
            let kinds = &mut both[lane.is_some() as usize];
            let mut rows: Vec<Row> = s
                .houses
                .iter()
                .map(|h| {
                    let like = kinds.iter().position(|k| (k.0, k.1) == (h.build, h.storeys)).unwrap_or_else(|| {
                        kinds.push(kind_of(h, lane.is_some()));
                        kinds.len() - 1
                    });
                    let (_, _, rooms_each, [keep, warm, cost]) = kinds[like];
                    Row { houses: h, rooms_each, free: 0.0, keep, warm, cost }
                })
                .collect();
            // Where the owner lives himself nobody looks for a room.
            let his_own: f64 = rows.iter().map(|r| r.rooms_each * r.houses.own as f64).sum();
            let rooms: f64 = rows.iter().map(|r| r.rooms_each * r.houses.for_others() as f64).sum();
            let let_out = taken.get(sid.index()).copied().unwrap_or(0.0).min(rooms);
            let free = rooms - let_out;
            // The pace is that of the whole market; but whose street is emptier than the others has
            // waited longer than they have, and comes down further until somebody takes it. If all
            // moved by the same step, one that once asked too much would stand empty for ever.
            let beside = if *t_empty > 0.0 && *t_rooms > 0.0 && rooms > 0.0 { (free / rooms) / (*t_empty as f64 / *t_rooms as f64) } else { 1.0 };
            let home_weeks = (home_weeks * beside).min(rate::WEEKS_IN_YEAR);
            let walks = lane.map_or(0.0, |v| a_km * v.at.far(t.at) / 1000.0 * look.given(&WINDS));
            let work = a.village.and_then(|v| to_work.get(&v)).map_or(0.0, |n| n - usual_work);
            let mut told = Told { rooms: (rooms + his_own) as f32, let_out: (let_out + his_own) as f32, ask: None, empty_since: None, clearing: a.clearing.clone() };
            // A street without a house waits for people as well ([`Along::empty_since`]), and its years begin when the last one is gone.
            let (bare, was_bare) = (rows.is_empty(), a.rooms <= 0.0);
            if bare || rows.iter().map(|r| r.rooms_each).reduce(f64::min).is_some_and(|r| free >= r) { told.empty_since = a.empty_since.filter(|_| bare == was_bare).or(Some(look.day)); }

            // Houses that are to make way are let no more, and come down one by one as their
            // leases run out. Nobody is put on the street: the families look for other rooms
            // when their time is up, like anybody.
            let mut kept_back = 0.0;
            told.clearing = told.clearing.take().and_then(|c| still_his(look, id, c, &rows));
            if let Some(c) = &mut told.clearing {
                // Of a family that has moved in with another it is told at the end of the month whose its houses are now. Until then none comes down.
                let waits = look.board.gone_since(c.then.who).is_some();
                let down = if waits { 0 } else { ((free / c.rooms_each.max(0.1) as f64).floor() as u32).min(c.count) };
                let mut left = down;
                for r in rows.iter().filter(|r| r.makes_way(c)) {
                    let n = left.min(r.houses.for_others());
                    if n > 0 { out.tray.ground(c.then.who, NO_ANSWER, GroundAct::Unhouse { street: *sid, row: r.houses.row(), count: n }); }
                    left -= n;
                }
                c.count -= down;
                kept_back = free.min(c.count as f64 * c.rooms_each as f64) + down as f64 * c.rooms_each as f64;
            }
            if let Some(c) = told.clearing.take_if(|c| c.count == 0) {
                let (call, called) = streets::call(look, id, *sid, s.plan, &c.then);
                out.tray.call(call);
                out.called.push(called);
            }

            // The best rooms are the ones that are let; what is free is free in the worst.
            rows.sort_by(|x, y| (y.warm + y.keep).total_cmp(&(x.warm + x.keep)).then(x.houses.built.cmp(&y.houses.built)).then(x.houses.build.cmp(&y.houses.build)));
            let mut left = (free - kept_back).max(0.0);
            for r in &mut rows {
                r.free = left.min(r.rooms_each * r.houses.for_others() as f64);
                left -= r.free;
            }
            // A house that is nearly down is no room to let, and nobody counts on it.
            let unfit: f64 = rows.iter().map(|r| r.free - r.fit()).sum();
            out.rooms.push((rooms + his_own - unfit, (free - unfit).max(0.0), lane.map(|v| (walks, !t.is_out(v.at)))));
            for r in &rows {
                // For the picture: whole houses with nobody in them.
                let whole = (r.free / r.rooms_each.max(0.1)).floor() as u32;
                if homes_meet && whole != r.houses.empty {
                    out.tray.ground(r.houses.owner, NO_ANSWER, GroundAct::Empty { street: *sid, row: r.houses.row(), empty: whole });
                }
                // Rooms are let whole.
                let free = (r.fit() + 1.0e-6).floor();
                if free < 1.0 || r.houses.owner == Party::Nobody { continue; }
                let who = r.houses.owner;
                let landlord = landlords.entry(who).or_insert_with(|| {
                    let p = today::purse_in(look, who, id);
                    // Somebody who lives elsewhere lets through an agent with a purse here.
                    if p.is_none() { out.away.push(who); }
                    let draw = || today::temper(look, who).habit;
                    p.map(|p| (p, draw()))
                });
                let Some((purse, habit)) = landlord else { continue };
                let purse = *purse;
                let month = |year: f64| Price::from_f64(year / 12.0);
                let floor = month(r.keep);
                let cost = if r.cost > 0.0 { month(r.cost) } else { Price::from_f64(hour * look.given(&FIRST_RENT)) };
                let since = a.asked.map_or(i32::MAX, |d| look.day - d);
                let last = if since <= 60 && a.ask.0 > 0 { Some(a.ask) } else { habit.expects(seen_home, Some(cost)) };
                let last = last.unwrap_or(cost);
                let ask = habit.next_ask(last, floor, home_weeks, look.given(&WAITS_WEEKS));
                // What a tenant would have to be let off for a colder room, or one further out. Where the
                // rain comes in as much warmth goes out again.
                let leaks = r.warm.max(0.0) * r.houses.worn[1] as f64 / 1000.0;
                let worse = leaks - t.better(lane.is_some(), r.warm, a.saves as f64) + walks - if lane.is_some() { t.walk as f64 } else { 0.0 } + work;
                let least = |p: Price| Price::from_f64(p.to_f64() + worse / 12.0).max(floor);
                if homes_meet { told.ask = Some(ask); }

                let front = if shops_meet { (free / r.houses.storeys.max(1) as f64).ceil() } else { 0.0 };
                if front >= 1.0 {
                    let of_shops = habit.expects(&seen_shop, None).unwrap_or(ask);
                    let of_shops = habit.next_ask(of_shops, ask, shop_weeks, look.given(&WAITS_WEEKS));
                    put(&mut out.tray, id, today.wares.shop, who, purse, *sid, front, least(of_shops.max(ask)));
                }
                let rest = free - front;
                if homes_meet && rest >= 1.0 { put(&mut out.tray, id, *ware, who, purse, *sid, rest, least(ask)); }
            }
            out.streets.push((*sid, told));
        }
        out
    };
    let (parts, housed) = rayon::join(
        || t.streets.par_chunks(TOGETHER).map(some_streets).collect::<Vec<Quarter>>(),
        || meets.homes.then(|| villages::housed(me, look, today, id, &lets)),
    );
    let (mut all, mut empty) = (0.0f64, 0.0f64);
    let (mut lanes, mut walk, mut by_foot) = ([0.0f64; 2], 0.0f64, 0.0f64);
    let mut away: BTreeSet<Party> = BTreeSet::new();
    for p in parts {
        for who in p.away { if away.insert(who) { out.tray.book(who, NO_ANSWER, BookAct::Open { owner: who, town: id }); } }
        out.tray.join(p.tray);
        out.streets.extend(p.streets);
        out.called.extend(p.called);
        for (rooms, free, lane) in p.rooms {
            (all, empty) = (all + rooms, empty + free);
            if let Some((walks, near)) = lane { (lanes, walk, by_foot) = ([lanes[0] + rooms, lanes[1] + free], walk + walks * rooms, by_foot + rooms * near as u8 as f64); }
        }
    }
    out.lanes = (lanes.map(|n| n as f32), (walk / lanes[0].max(1.0)) as f32, (by_foot / lanes[0].max(1.0)) as f32);
    out.housed = housed;
    out.lets = Some(lets);
    out.town = Some((all as f32, empty as f32));
    out
}

/// Pounds a year, for each room, that it would cost whoever takes one in a village now to walk to the fields every morning, and the mean of that over all lanes of the town.
///
/// A ploughman wants his bed where there is work for him. Where more live already than the fields of the village ask for, the next one has to go to the nearest village where hands
/// are lacking, there and back on every working day; and that is six times as many ways as he has to market. Let by the way to market alone, in one life of planet 7 nearly a
/// quarter more households had no bed near their work by the end of 1756.
fn to_work(me: &Towns, look: &Look, today: &Today, id: TownId, hour: f64) -> (BTreeMap<VillageId, f64>, f64) {
    let over = &today.beds(me, id).over;
    let g = look.givens;
    let farms = 1.0 - today.crafts.get(id.index()).copied().unwrap_or(0.0);
    let a_km = 2.0 * cost::WORK_DAYS * g.get(&WINDS) * cost::about_km(look, id, hour) / (g.get(&HEADS_A_HAND) * g.get(&ROOMS_A_HEAD)) * farms;
    let lacking: Vec<Spot> = over.iter().filter(|o| *o.1 < 0.0).map(|o| me.villages[*o.0].at).collect();
    let mut out: BTreeMap<VillageId, f64> = BTreeMap::new();
    let (mut sum, mut rooms) = (0.0, 0.0);
    for (v, over) in over.iter().filter(|(v, _)| me.villages[**v].stands()) {
        let at = me.villages[*v].at;
        let km = if *over <= 0.0 { 0.0 } else { lacking.iter().map(|s| s.far(at)).fold(f64::INFINITY, f64::min) / 1000.0 };
        let pounds = if km.is_finite() { km * a_km } else { 0.0 };
        let n: f64 = me.villages[*v].streets.iter().filter_map(|s| me.streets.get(*s)?.as_ref()).map(|a| a.rooms as f64).sum();
        (sum, rooms) = (sum + pounds * n, rooms + n);
        out.insert(*v, pounds);
    }
    (out, sum / rooms.max(1.0))
}

#[allow(clippy::too_many_arguments)]
fn put(tray: &mut Tray, town: TownId, ware: WareId, who: Party, purse: PurseId, street: StreetId, rooms: f64, least: Price) {
    let what = Some(Leased::Rooms { street, rooms: rooms as u32 });
    tray.ask(town, ware, Ask { who, purse, store: None, amount: Amount::from_f64(rooms), least, each: None, what });
}

impl Towns {
    pub(crate) fn enter_letting(&mut self, look: &Look, id: TownId, l: Letting, tray: &mut Tray) {
        tray.join(l.tray);
        self.called.extend(l.called);
        for (sid, told) in l.streets {
            let Some(a) = self.streets.get_mut(sid).and_then(|a| a.as_mut()) else { continue };
            a.rooms = told.rooms;
            a.let_out = told.let_out;
            a.empty_since = told.empty_since;
            a.clearing = told.clearing;
            if let Some(ask) = told.ask {
                a.ask = ask;
                a.asked = Some(look.day);
            }
        }
        let Some(t) = self.towns.get_mut(id) else { return };
        if let Some(lets) = l.lets { t.lets = lets; }
        if let Some((rooms, empty)) = l.town { (t.rooms, t.empty, t.lanes, t.walk, t.near, t.on_lease) = (rooms, empty, l.lanes.0, l.lanes.1, l.lanes.2, l.on_lease); }
        if let Some(h) = l.housed { self.enter_housed(id, h); }
    }

    fn enter_housed(&mut self, id: TownId, h: Housed) {
        let t = &mut self.towns[id];
        (t.out, t.counted) = (h.out, true);
        for (v, people) in h.villages { (self.villages[v].people, self.villages[v].on_farms, self.villages[v].roofless) = people.into(); }
    }

    /// Who lives where in each town, on a day on which no rooms are let.
    pub(crate) fn count_again(&mut self, look: &Look, today: &Today) {
        let ids: Vec<TownId> = self.towns.iter().filter(|(id, t)| t.stands() && today::posted(look, *id)).map(|t| t.0).collect();
        let me: &Towns = self;
        let housed: Vec<Housed> = ids.par_iter().map(|id| villages::housed(me, look, today, *id, &me.towns[*id].lets)).collect();
        for (id, h) in ids.into_iter().zip(housed) { self.enter_housed(id, h); }
    }
}
