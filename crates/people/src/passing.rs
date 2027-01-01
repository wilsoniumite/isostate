//! People who pass from one group to another, what they take along, and what the dead leave.
//!
//! All of it is done here, one after the other, when every town has finished its day:
//! whoever leaves home, changes trade, moves away, retires or comes by sea is a [`Pass`].
//! The people change groups at once. Coin and promises follow as soon as both purses are
//! open, which for a new group is the next day ([`Will`]).

use crate::given::*;
use crate::group::{Cell, Group, Kid, Kind, MEN, RELIEF, SALES, WAGES, WOMEN, WantNow, whole};
use crate::kit::Kit;
use crate::memory::{Days, Habits, Means, Sums};
use crate::placed::PutIn;
use crate::town::{Ctx, Out, Turn};
use crate::{People, Place, TAG_OPEN, TAG_PASS};
use base::*;
use board::{Call, Happening, LivesOn, Look, Thing, Tray, What};
use books::{BookAct, Deal, Leased, Terms, Why};
use judging::Temper;
use land::GroundAct;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use ways::WayAct;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum PassWhy {
    LeftHome,
    ChangedTrade,
    Rests,
    LivesOnOwn,
    MovedAway,
    /// Back to the town they or their parents came from.
    WentHome,
    /// Hungry and on foot, to where there is bread.
    ByRoad,
    /// To a university, and from there to wherever they take a place.
    Studies,
    Graduates,
    /// The land they live on sells in another town now.
    District,
    /// Only things pass: to those who come after.
    Inherits,
}

impl PassWhy {
    /// Somebody young leaves his parents' table, for work or for a university, and begins a life of his own.
    fn leaves_home(self) -> bool { matches!(self, PassWhy::LeftHome | PassWhy::Studies) }
}

/// So many more of a town in a list, or fewer.
fn more(list: &mut Vec<(TownId, f64)>, town: TownId, n: f64) {
    match list.iter_mut().find(|(t, _)| *t == town) {
        Some(x) => x.1 = (x.1 + n).max(0.0),
        None if n > 0.0 => list.push((town, n)),
        None => {}
    }
}

#[derive(Clone, Debug)]
pub(crate) struct Pass {
    pub from: GroupId,
    pub to: Kind,
    pub grown: Vec<Cell>,
    pub kids: Vec<Kid>,
    pub skill: f32,
    pub learnt: [f32; 2],
    pub school: f32,
    pub childhood: f32,
    pub coin: Coin,
    /// What they carry with them, out of the house and off the bench.
    pub goods: Vec<(GoodId, Amount)>,
    /// And how much of each: a share in a mill goes whole, of fields that are let a part.
    pub deals: Vec<(DealId, f32)>,
    pub houses: Vec<SomeHouses>,
    /// Agreements for the rooms they live in, where these come under another town with them.
    pub homes: Vec<DealId>,
    /// The part of the ground their group holds that goes with them.
    pub ground: f32,
    /// Pounds a year they are used to live on, by where it came from, and to pay for rooms.
    /// They reckon with it until they have seen what they get where they go.
    pub income: [f32; 5],
    pub rent: f32,
    pub why: PassWhy,
}

/// Land that comes under another town.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Moved { pub from: TownId, pub to: TownId, pub tracts: Vec<TractId> }

/// So many houses of one row of a street.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct SomeHouses {
    pub street: StreetId,
    pub build: BuildId,
    pub built: i32,
    pub count: u32,
    /// They live in these themselves, and so do those who get them.
    pub home: Option<land::Row>,
}

/// Income that goes with those who move or take up another trade. Rents and shares stay with whoever owns something; only those who come along with their land have a part of these too
/// ([`crate::along`]).
pub(crate) const EARNED: [usize; 3] = [WAGES, SALES, RELIEF];

/// The part of the grown people of a group who have to be a generation younger than the dead, for these to have their heirs among them.
pub(crate) const HAS_HEIRS: f64 = 0.15;

impl Pass {
    /// Nobody and nothing yet, from a group whose people know and remember what they do.
    pub fn from(g: &Group, to: Kind, why: PassWhy) -> Pass {
        Pass {
            from: g.id,
            to,
            grown: Vec::new(),
            kids: Vec::new(),
            skill: g.means.skill,
            learnt: g.means.learnt,
            school: g.means.school,
            childhood: g.means.childhood,
            coin: Coin::NONE,
            goods: Vec::new(),
            deals: Vec::new(),
            houses: Vec::new(),
            homes: Vec::new(),
            ground: 0.0,
            income: [0.0; 5],
            rent: 0.0,
            why,
        }
    }
    pub fn heads(&self) -> u32 {
        self.grown.iter().map(|c| c.n[0] + c.n[1]).sum::<u32>() + self.kids.iter().map(|k| k.n[0] + k.n[1]).sum::<u32>()
    }
}

/// Coin and promises on their way from one group to another.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Will {
    pub from: GroupId,
    pub to: GroupId,
    pub coin: Coin,
    pub goods: Vec<(GoodId, Amount)>,
    /// And how much of each: a share in a mill goes whole, of fields that are let a part.
    pub deals: Vec<(DealId, f32)>,
    pub houses: Vec<SomeHouses>,
    pub homes: Vec<DealId>,
    /// They live where they lived, and it is the market of their land that has changed.
    pub with_their_land: bool,
    pub why: Why,
}

/// What can be handed on by itself: a share in a firm, a farm or a bank, the rent of fields, and what
/// somebody was lent, a neighbour or the government. Rents of rooms belong to the house. A family that
/// lives in one pays the old owner until its agreement runs out, and agrees the next with the new one.
pub(crate) fn can_pass(terms: &Terms) -> bool {
    matches!(terms, Terms::Owned { .. } | Terms::Lease { what: Leased::Farm { .. }, .. } | Terms::Loan { .. })
}

/// Once a year: what those who died have left goes to the generation after them. A share in
/// a mill or a house passes whole, now one and now another, so that over the years as much has
/// passed as people have died. All fields that a group has let to the farms of a town are one lease, and
/// of those each year's dead leave their part.
pub(crate) fn hand_down(ctx: &Ctx, g: &mut Group, out: &mut Out) {
    let books = ctx.look.books;
    let owned: Vec<DealId> = books
        .is_owed(g.party())
        .into_iter()
        .filter(|id| can_pass(&books.deal(*id).terms) && !g.holds.shops.iter().any(|s| s.deal == *id))
        .collect();
    let died = std::mem::take(&mut g.means.died) as f64;
    // A shop goes to somebody who can work in it, and to him alone.
    crate::shop::left_behind(ctx, g, died, "died", out);
    // What is left while some of them live belongs to them. Small sums stay in the family.
    if died <= 0.0 {
        return;
    }
    let luck = ctx.luck(g.key, "inherit");
    let deals: Vec<(DealId, f32)> = owned
        .into_iter()
        .enumerate()
        .filter_map(|(i, id)| match books.deal(id).terms {
            Terms::Lease { .. } => Some((id, died as f32)),
            _ => luck.nth(i as i64).happens(died).then_some((id, 1.0)),
        })
        .collect();
    let coin = g.sums.last_coin.at_least_none().share(died);
    let houses = some_houses(ctx, g, [died; 2], luck);
    let ground = if ctx.look.board.holds(g.id).is_some() { died as f32 } else { 0.0 };
    if coin.is_none() && deals.is_empty() && houses.is_empty() && ground <= 0.0 {
        return;
    }
    let heirs = Kind { born: g.kind.born + GENERATION_DECADES, ..g.kind };
    out.passes.push(Pass { coin, deals, houses, ground, ..Pass::from(g, heirs, PassWhy::Inherits) });
}

/// So large a part of the houses a group owns, each whole: of those it lets, and of those in which it lives itself.
/// The first are found by the rooms let in them; one that stands empty waits for its tenant.
pub(crate) fn some_houses(ctx: &Ctx, g: &Group, [part, lived_in]: [f64; 2], luck: Chance) -> Vec<SomeHouses> {
    let mut houses = Vec::new();
    let mut streets = g.holds.lets.clone();
    if g.sums.roofs.street[1] > 0.0 && lived_in > 0.0 {
        let own = |s: &StreetId| ctx.look.land.streets.get(*s).is_some_and(|s| s.houses.iter().any(|h| h.own > 0 && h.owner == g.party()));
        for street in ctx.look.land.houses_of(g.party()).into_iter().filter(own) { if !streets.contains(&street) { streets.push(street); } }
    }
    for street in streets {
        let Some(s) = ctx.look.land.streets.get(street).filter(|s| s.gone.is_none()) else { continue };
        for (n, h) in s.houses.iter().enumerate().filter(|(_, h)| h.owner == g.party()) {
            let luck = luck.nth(1000 * (street.0 as i64 + 1) + n as i64);
            let some = SomeHouses { street, build: h.build, built: h.built, count: 0, home: None };
            let let_out = whole(h.for_others() as f64 * part, luck).min(h.for_others());
            let theirs = whole(h.own as f64 * lived_in, luck.why("their own")).min(h.own);
            if theirs > 0 { houses.push(SomeHouses { count: theirs, home: Some(h.row()), ..some }); }
            if let_out > 0 { houses.push(SomeHouses { count: let_out, ..some }); }
        }
    }
    houses
}

/// Thirty years between parents and children, in the tens of years that groups are cut by.
const GENERATION_DECADES: i16 = 30;

/// What those are like who come from another group: for the group that takes them in, or begins with them.
struct Like { heads: f32, since: Day, known_since: Day, means: Means, habits: Habits, wants: Vec<WantNow>, drawer: f32, lived: judging::Lived }

impl Like {
    fn of(look: &Look, g: &Group, why: PassWhy) -> Like {
        let heads = g.heads() as f32;
        let Group {
            lived, sums, means, habits,
            // It is counted, reckons and looks round on days of its own.
            days: Days { since, counted: _, reckoned: _, looked_round: _, thought: _, touched: _ },
            // Told in the pass: who comes, from where and into which kind.
            id: _, kind: _, grown: _, kids: _,
            // Whose temper they have says `like_whom`. Which days are theirs, what the group is called and what it believes of coin that is out is its own.
            temper: _, key: _, phase: _, believes: _,
            // What became of children who have left home is told where they left it.
            sent: _,
            // What they own of it comes after them, when both purses are open. How long they have been good for what they owe is known of them already.
            purse: _, store: _, holds, coming: _,
            recount: _,
        } = g;
        // They leave the house, and with it their rooms, the bench and the ground, and what the house does and needs. What they are used to live on
        // is told in the pass. What was used up and paid since it was last counted is counted there.
        let Sums {
            wants, drawer,
            slots: _, able: _, own: _, roofs: _, benches: _, rooms: _, lasting: _, leased: _, mouths: _, spared: _, helped: _, heals: _, smokes: _, school_need: _, school_had: _, places: _,
            last_coin: _, week: _, income: _, rent: _, taken: _, carried_t: _, freight: _, spends: _, lays_by: _,
        } = sums;
        let home = why.leaves_home();
        let mut like = Like {
            heads,
            since: *since,
            known_since: if holds.trust.since != Day::default() { holds.trust.since } else { *since },
            means: means.clone(),
            habits: habits.clone(),
            wants: wants.clone(),
            drawer: *drawer,
            // What they ran short of goes along with everybody, and children have a part of it from home.
            lived: lived.told(if home { look.given(&TOLD_AT_HOME) } else { 1.0 }),
        };
        for w in &mut like.wants { w.fresh = 0.0; }
        if home {
            // Whoever has only just left home has not smoked for long, has put off nothing, and knows how it was there. The rest know as much of their
            // childhood as before. How many children he would like he has not thought yet: what stands here is what his parents think of it.
            (like.means.smoked, like.means.put_off, like.means.wish, like.habits.grew) = ([0.0; 2], 0.0, 0.0, true);
        }
        like
    }
}

/// How well people live beyond the sea in a year, in the measure of `living`.
pub(crate) fn abroad(look: &Look, year: f64) -> f64 {
    look.given(&SEA_LIFE) * maths::exp((year - calendar::FIRST_YEAR as f64) * look.given(&SEA_GROWS))
}

impl People {
    pub(crate) fn group_mut(&mut self, id: GroupId) -> Option<&mut Group> {
        let town = self.places.get(id)?.town;
        let groups = &mut self.towns.get_mut(town.index())?.groups;
        let at = groups.binary_search_by_key(&id, |g| g.id).ok()?;
        groups.get_mut(at)
    }
    pub(crate) fn group(&self, id: GroupId) -> Option<&Group> {
        let town = self.places.get(id)?.town;
        let groups = &self.towns.get(town.index())?.groups;
        let at = groups.binary_search_by_key(&id, |g| g.id).ok()?;
        groups.get(at)
    }
    /// Who a group became, if it moved in with another. By its own places, and not by [`board::now`]: this very morning groups join that stand on the board as they were last
    /// night. By the evening both say the same ([`board::Part::goes_by`]).
    pub(crate) fn now(&self, mut id: GroupId) -> GroupId {
        while let Some(next) = self.places.get(id).and_then(|p| p.into) {
            id = next;
        }
        id
    }

    /// Whose bench a tag on the tray is about, and which of his, if they moved in with somebody this morning.
    pub(crate) fn at_bench_now(&self, mut id: GroupId, mut tag: u32) -> (GroupId, u32) {
        while let Some((_, into, before)) = self.brought.iter().find(|b| b.0 == id) { (id, tag) = (*into, crate::making::behind(tag, *before)); }
        (id, tag)
    }

    /// The group of this kind, or a new one with a purse on the way.
    pub(crate) fn find_or_open(&mut self, look: &Look, kit: &Kit, kind: Kind, tray: &mut Tray) -> GroupId {
        let town = &mut self.towns[kind.town.index()];
        if let Some(g) = town.groups.iter().find(|g| g.kind == kind) {
            return g.id;
        }
        let id = self.places.next_id();
        let key = kind.key(town.key, kind.trade.map(|t| look.facts.trades[t].key), look.day);
        let mut g = Group::new(id, kind, key, look.chance, look.day, look.givens, kit);
        // Its own affairs begin at once: it does not wait two months to be counted.
        g.days.counted = look.day - 1;
        g.days.reckoned = look.day - 1000;
        self.places.add(Place { town: kind.town, into: None });
        town.groups.push(g);
        tray.book(Party::Group(id), TAG_OPEN, BookAct::Open { owner: Party::Group(id), town: kind.town });
        id
    }

    /// What people are like who are the first of their kind in a town. Whoever has only left home begins a life of his own, with a
    /// temper of his own: what others have made of their coin he hears like anybody (`Board::hopes`). All others are who they were.
    fn like_whom(&self, p: &Pass, id: GroupId) -> Option<Temper> {
        self.group(id).filter(|g| g.heads() == 0 && !p.why.leaves_home())?;
        self.group(p.from).map(|g| g.temper)
    }

    /// Lets people join a group. `like` is the group they came from, whose habits a new
    /// group begins with.
    pub(crate) fn join(&mut self, look: &Look, kit: &Kit, p: &Pass, tray: &mut Tray) -> GroupId {
        // Who they were is asked before a group is begun for them. Whoever comes over the sea comes from the number that nobody has yet, and it is the one that a new group is given.
        let like = self.group(p.from).map(|f| Like::of(look, f, p.why));
        let from = self.places.get(p.from).map(|x| x.town);
        // Whoever comes along with his land finds a purse for each kind, as at home. All others live with the nearest generation of their trade as long as that is a few hundred people.
        let theirs = if p.why == PassWhy::District { None } else { self.nearest_of_the_trade(look, p.to, None, p.heads()) };
        let id = theirs.unwrap_or_else(|| self.find_or_open(look, kit, p.to, tray));
        if let Some(temper) = self.like_whom(p, id)
            && let Some(g) = self.group_mut(id)
        {
            g.temper = temper;
        }
        // In the country they have not met what goes about in streets, and beyond the sea it is
        // another country's. So whoever lived in a village and now lives in a town is new to it, whether he
        // comes from far away or is a farmer's child from its own villages who takes up a trade there.
        // Whoever goes from village to village is not, nor is anybody whose village only sells in
        // another town from now on.
        let out = |town: Option<TownId>, lives: LivesOn| town.and_then(|t| look.board.towns.get(t)).map_or(0.0, |t| t.out[lives as usize].clamp(0.0, 1.0));
        // By where those live who are of their kind here already; and where there are none, by all who live by the same.
        let village = self.group(id).filter(|g| g.heads() > 0).map_or(out(Some(p.to.town), p.to.lives), |g| 1.0 - g.means.inside);
        let Some(g) = self.group_mut(id) else { return id };
        let (old, new) = (g.heads() as f32, p.heads() as f32);
        let part = if old + new > 0.0 { new / (old + new) } else { 1.0 };
        let fresh = match &like {
            None => look.given(&FRESH_BY_SEA) as f32,
            Some(l) if p.why == PassWhy::District => l.means.fresh,
            Some(l) => {
                let was = 1.0 - l.means.inside;
                let new = if from == Some(p.to.town) { (was - village).max(0.0) } else { was * (1.0 - village) };
                l.means.fresh + (1.0 - l.means.fresh) * new
            }
        };
        let wives = p.grown.iter().map(|c| c.wed).sum::<u32>() as f32;
        let of_wives = if wives > 0.0 { wives / (wives + g.wed() as f32) } else { 0.0 };
        let first = old <= 0.0;
        // Of whoever comes over the sea no more is known than the pass says, so he is taken for one of those who are here.
        let (mut theirs, rest) = match like {
            Some(Like { heads, since, known_since, means, habits, wants, drawer, lived }) => (means, Some((heads, since, known_since, habits, wants, drawer, lived))),
            None => (g.means.clone(), None),
        };
        (theirs.skill, theirs.learnt, theirs.school, theirs.childhood, theirs.fresh) = (p.skill, p.learnt, p.school, p.childhood, fresh);
        // They take rooms where those of their kind have theirs, and find their work where these have it. What the dead have left is handed on where
        // they died. And how long they have gone hungry is asked by whoever wonders whether to give up a place: they have given up theirs, and wait here as long
        // as anybody. How thin they are they bring along.
        // Whoever comes along with his land leaves neither his house nor his work nor his dead, and has been hungry for as long as he was.
        if p.why != PassWhy::District {
            (theirs.inside, theirs.near, theirs.died, theirs.hungry_months) = (1.0 - village, g.means.near, g.means.died, g.means.hungry_months);
        }
        // Only couples put off children.
        if wives <= 0.0 { theirs.put_off = 0.0; }
        if first { g.means = theirs; } else { g.means.joins(&theirs, part, of_wives, look.given(&HUNGRY_UNDER) as f32); }
        if let Some((heads, since, known_since, habits, wants, drawer, lived)) = rest {
            g.lived.hears(&lived, part as f64);
            if first {
                g.habits.begins_as(habits);
                g.holds.trust.since = known_since;
                // They begin here today, and look for a room by the work that they find and not by a quarter of a year without any (`near::week`). Only the first people
                // of a region, whose childhood is not known before they have lived there for a year, go on with that year.
                if !g.habits.grew { g.days.since = since; }
            }
            // It goes on wanting what it had at home, each for their share, until it has
            // reckoned for itself. With his land somebody brings all that he has (`along`).
            if first && p.why != PassWhy::District {
                let share = new / (heads + new).max(1.0);
                g.sums.wants = wants;
                for w in &mut g.sums.wants { w.keeps_part(share); }
                g.sums.drawer = drawer * share;
            }
        }
        for (all, theirs) in g.sums.income.iter_mut().zip(p.income) {
            *all += theirs;
        }
        g.sums.rent += p.rent;
        for c in &p.grown {
            g.add_grown(c);
        }
        g.kids.extend(p.kids.iter().copied());
        g.recount = true;
        g.tidy();
        g.days.touched = look.day;
        id
    }

    /// Whoever comes after a group that has lost some of its people: the next generation in
    /// the same town that lives in the same way, else any younger one.
    fn heir(&self, kind: Kind, not: GroupId) -> Option<GroupId> {
        let town = self.towns.get(kind.town.index())?;
        // In a small trade old and young have one purse, and what the old leave is in it already.
        if self.group(not).is_some_and(|g| g.born_from(kind.born - GENERATION_DECADES / 3) >= HAS_HEIRS) { return None; }
        town.groups
            .iter()
            .filter(|g| g.id != not && g.kind.born > kind.born - GENERATION_DECADES && g.grown_ups() > 0 && g.kind.lives != LivesOn::Study)
            .min_by_key(|g| {
                let far = (g.kind.born - kind.born).unsigned_abs() as u32;
                ((g.kind.lives != kind.lives) as u32 * 40 + (g.kind.trade != kind.trade) as u32 * 20 + far, g.id)
            })
            .map(|g| g.id)
    }

    /// Carries out what a day has left to be done, in the order of the towns.
    pub(crate) fn settle(&mut self, look: &Look, kit: &Kit, outs: Vec<Out>, tray: &mut Tray) {
        for (n, out) in outs.into_iter().enumerate() {
            self.towns[n].counted.add(Turn::Left, out.sailed as f64);
            self.towns[n].counted.add(Turn::ToSea, out.sailed as f64);
            if out.sailed > 0 {
                self.sea.gone.resize(self.towns.len(), 0.0);
                self.sea.gone[n] += out.sailed as f64;
            }
            tray.join(out.tray);
            self.hands_on(look, out.shops, tray);
            for p in out.passes {
                self.pass(look, kit, p, tray);
            }
            for g in out.going {
                self.go_to_study(look, kit, g, tray);
            }
            for id in out.folds {
                self.fold(look, id, tray);
            }
            for id in out.near { self.moves_in(look, id, tray); }
            for (town, which, strength) in out.fevers {
                let t = &mut self.towns[town.index()];
                if let Some(f) = t.fevers.get_mut(which).filter(|f| f.now <= 0.0 && !t.gone) { f.now = strength; }
            }
        }
    }

    /// Gives the group they are in now, if there is one.
    pub(crate) fn pass(&mut self, look: &Look, kit: &Kit, mut p: Pass, tray: &mut Tray) -> Option<GroupId> {
        let home = self.places.get(p.from).map_or(p.to.town, |x| x.town);
        // A town that is gone by now takes nobody in.
        if self.towns.get(p.to.town.index()).is_none_or(|t| t.gone) {
            p.to.town = home;
        }
        // Those who leave a small trade are called by their own years and not by those of old and young together whom they leave, or a carpenter of 22 would live among labourers
        // of forty for good. Whoever comes along with his land goes on with those he lived with.
        if p.why != PassWhy::District && let Some(born) = crate::group::called(&p.grown) { p.to.born = born; }
        if p.why != PassWhy::Inherits && let Some(g) = self.group(p.from) { crate::watch::passes(&format!("{:?}", p.why), g.kind, p.to, p.heads()); }
        let to = if p.why == PassWhy::Inherits {
            match self.heir(p.to, p.from) {
                Some(id) => id,
                None => return None,
            }
        } else {
            self.join(look, kit, &p, tray)
        };
        if matches!(p.why, PassWhy::MovedAway | PassWhy::WentHome | PassWhy::ByRoad | PassWhy::LeftHome | PassWhy::Studies | PassWhy::Graduates) && home != p.to.town {
            let n = p.heads() as f64;
            let into = p.to.town;
            // Whoever goes home is at home again. Everybody else has kin in two places now. Whoever has studied comes from another town than that of his university
            // ([`People::leaves_university`]).
            match p.why {
                PassWhy::WentHome => self.lives_away(into, home, -n),
                PassWhy::Graduates => {}
                _ => self.lives_away(home, into, n),
            }
            let from = &mut self.towns[home.index()];
            from.counted.add(Turn::Left, n);
            more(&mut from.went_to, into, n);
            let fevers = from.fevers.clone();
            let country = self.group(p.from).map_or(0.0, |g| 1.0 - g.means.inside as f64);
            let to_town = &mut self.towns[into.index()];
            to_town.counted.add(Turn::Came, n);
            if p.why == PassWhy::WentHome { to_town.counted.add(Turn::Back, n); }
            if p.why == PassWhy::ByRoad { to_town.counted.add(Turn::ByRoad, n); }
            // They are on the road for some days, and seen there. Nobody lays rails for them: they go
            // once ("near", treaty 85).
            if let Some(Some(r)) = look.board.routes.get(home).and_then(|r| r.people.get(into)) {
                for (link, forth) in &r.links { tray.way(Party::Group(p.from), TAG_PASS, WayAct::Pass { link: *link, forth: *forth, tonnes: 0.0, people: n as f32, near: true }); }
            }
            let luck = look.luck(to_town.key, "who brought it").nth(p.from.0 as i64);
            crate::sickness::brought(look, &fevers, to_town, n, country, luck);
            tray.call(Call::Came { from: Some(home), to: into, trade: p.to.trade, people: n as u32 });
        }
        self.goes_along(look, p.from, to, p.coin);
        if to != p.from && p.ground > 0.0 {
            tray.call(Call::Ground { from: p.from, to, share: p.ground });
            // And of the houses that stand on it.
            if let Some(g) = self.group_mut(p.from) {
                let goes = g.sums.roofs.farm_goes(p.ground);
                (g.sums.rooms, g.sums.lasting) = ((g.sums.rooms - goes[0]).max(0.0), (g.sums.lasting - goes[0]).max(0.0));
                if let Some(h) = self.group_mut(to) {
                    h.sums.roofs.farm = [h.sums.roofs.farm[0] + goes[0], h.sums.roofs.farm[1] + goes[1]];
                    (h.sums.rooms, h.sums.lasting) = (h.sums.rooms + goes[0], h.sums.lasting + goes[0]);
                }
            }
        }
        if to != p.from && (p.why == PassWhy::District || p.coin.is_some() || !p.goods.is_empty() || !p.deals.is_empty() || !p.houses.is_empty() || !p.homes.is_empty()) {
            let why = if p.why == PassWhy::Inherits || p.why.leaves_home() { Why::Inherited } else { Why::Moved };
            self.wills.push(Will { from: p.from, to, coin: p.coin, goods: p.goods, deals: p.deals, houses: p.houses, homes: p.homes, with_their_land: p.why == PassWhy::District, why });
        }
        Some(to)
    }

    /// So many more who come from one town live in another, or fewer: the one has kin there, and the other has people from there.
    pub(crate) fn lives_away(&mut self, from: TownId, at: TownId, n: f64) {
        if from == at { return; }
        more(&mut self.towns[from.index()].kin, at, n);
        more(&mut self.towns[at.index()].roots, from, n);
    }

    /// With coin goes what was lived through with it, pound for pound: whoever leaves with a tenth of what a
    /// family owns has seen a tenth of its losses, and is as wary as those who stay.
    fn goes_along(&mut self, look: &Look, from: GroupId, to: GroupId, coin: Coin) {
        if from == to || !coin.is_some() { return; }
        // The coin is out of its purse already.
        let Some(g) = self.group_mut(from) else { return };
        let brings = g.lived.parts(coin.to_f64() / (g.owns_in_all() + coin.to_f64()));
        if let Some(g) = self.group_mut(to) { g.lived.joins(look.givens, &brings); }
    }

    /// Hands over coin and promises between groups whose purses are both open.
    pub(crate) fn hand_over(&mut self, look: &Look, tray: &mut Tray) {
        let wills = std::mem::take(&mut self.wills);
        // Hours that are left of each place of which some go to another town this evening.
        let mut left: BTreeMap<DealId, Amount> = BTreeMap::new();
        // And the part of each share, loan and field that is still there. Two wills of one morning may name the same one: some of a family have died, and others of it begin
        // to live on what they own, or their land sells elsewhere. The books say of it what they said last night until all have acted.
        let mut there: BTreeMap<DealId, f64> = BTreeMap::new();
        // Who has come along with his land as whom: a house keeps those who serve in it.
        let came: Vec<(GroupId, GroupId)> = wills.iter().filter(|w| w.with_their_land).map(|w| (self.now(w.from), self.now(w.to))).collect();
        for mut w in wills {
            (w.from, w.to) = (self.now(w.from), self.now(w.to));
            if w.from == w.to {
                if let Some(g) = self.group_mut(w.to) { g.coming.unpacks = None; }
                continue;
            }
            let purses = (self.group(w.from).and_then(|g| g.purse), self.group(w.to).and_then(|g| g.purse));
            let (Some(from), Some(to)) = purses else {
                self.wills.push(w);
                continue;
            };
            if w.coin.is_some() {
                tray.book(Party::Group(w.from), TAG_PASS, BookAct::Pay { from, to, most: w.coin, why: w.why });
                // It lies there tonight. Whoever has nothing in his purse and has not sat down over it here yet does not do so this morning, or he would take himself for a beggar for
                // a month. Whoever has some does not wait: to the young of a large town somebody brings his portion every day.
                if look.books.can_pay(to).is_none() && let Some(g) = self.group_mut(w.to).filter(|g| g.days.reckoned < g.days.since) { g.coming.coin_comes = Some(look.day); }
            }
            crate::along::carry(look, w.from, self.group(w.to).and_then(|g| g.store), &w.goods, w.why, tray);
            if w.with_their_land && let Some(g) = self.group(w.to) {
                let house = |h: GroupId| came.iter().filter(|c| c.0 == self.now(h)).filter_map(|c| self.group(c.1)).find(|x| x.kind.town == g.kind.town).and_then(|x| Some((x.id, x.purse?)));
                crate::along::follow_their_work(look, &w, g, to, house, &mut left, tray);
            }
            if let Some(g) = self.group_mut(w.to).filter(|g| g.coming.unpacks.is_some_and(|d| d > look.day)) { g.coming.unpacks = Some(look.day); }
            for h in w.houses {
                let [from, to] = [w.from, w.to].map(Party::Group);
                let act = match h.home {
                    Some(row) => GroundAct::HomesPass { street: h.street, row: land::Row { owner: from, ..row }, count: h.count, to },
                    None => GroundAct::HandHouses { street: h.street, build: h.build, built: h.built, count: h.count, from, to },
                };
                tray.ground(Party::Group(w.from), TAG_PASS, act);
            }
            for (id, part) in w.deals {
                let deal = look.books.deal(id);
                if deal.ended.is_some() || deal.to != Party::Group(w.from) {
                    continue;
                }
                let rest = there.entry(id).or_insert(1.0);
                let goes = *rest * part as f64;
                *rest -= goes;
                if goes <= 0.0 { continue; }
                let stays = *rest > 0.0;
                // A share is written anew in the name of the heir. A loan is not: it would be called in.
                if matches!(deal.terms, Terms::Loan { .. }) {
                    tray.book(Party::Group(w.from), TAG_PASS, BookAct::Bequeath { deal: id, to: Party::Group(w.to), purse: to });
                    continue;
                }
                let mut new = Deal { key: deal.key.and(look.day.0 as i64 as u64), to: Party::Group(w.to), to_purse: to, since: look.day, ..deal.clone() };
                if let Terms::Lease { what: Leased::Farm { m2, .. }, a_month } = &mut new.terms && goes < 1.0 {
                    (*m2, *a_month) = ((*m2 as f64 * goes) as i64, ByMonth::of(a_month.0.share(goes)));
                    if *m2 <= 0 { continue; }
                }
                match &new.terms {
                    // What goes of it is paid for from the day on which all of it was last paid for: on its next day the old lease asks less for the whole quarter. One that ends is
                    // paid up to today.
                    Terms::Lease { what: Leased::Farm { m2, .. }, a_month } if stays => {
                        tray.book(Party::Group(w.from), TAG_PASS, BookAct::Fields { deal: id, m2: -*m2, a_month: -*a_month, until: None });
                        new.since = deal.since;
                    }
                    _ => tray.book(Party::Group(w.from), TAG_PASS, BookAct::End { deal: id }),
                }
                tray.book(Party::Group(w.to), TAG_PASS, BookAct::Agree(new));
                // And the coin that stands in it, which only the family knows.
                if let Terms::Owned { of, .. } = deal.terms {
                    let coin = self.group_mut(w.from).map_or(Coin::NONE, |g| g.hands_share(id));
                    self.goes_along(look, w.from, w.to, coin);
                    if let Some(g) = self.group_mut(w.to).filter(|_| coin.is_some()) { g.holds.put_in.push(PutIn { with: of, coin, day: look.day }); }
                }
                if let Some(g) = self.group_mut(w.to) {
                    g.holds.owns = true;
                }
            }
            for id in w.homes {
                let deal = look.books.deal(id);
                if deal.ended.is_none() && deal.from == Party::Group(w.from) {
                    tray.book(Party::Group(w.to), TAG_PASS, BookAct::TakeOver { deal: id, by: Party::Group(w.to), purse: to });
                }
            }
        }
    }

    /// A group with only a few people left moves in with whoever is nearest to it: its
    /// children's generation, or the next door. Nobody is lost by it.
    pub(crate) fn fold(&mut self, look: &Look, id: GroupId, tray: &mut Tray) {
        let Some(g) = self.group(id) else { return };
        let (kind, empty) = (g.kind, g.heads() == 0);
        let near = |k: Kind, id: GroupId| {
            // The young take in the old rather than the other way round.
            let far = (k.born - kind.born).unsigned_abs() as u32 * if k.born >= kind.born { 1 } else { 2 };
            ((k.lives != kind.lives) as u32 * 40 + (k.trade != kind.trade) as u32 * 20 + far, id)
        };
        // A family does not move in with students.
        let here = self.towns[kind.town.index()].groups.iter().filter(|g| g.id != id && g.kind.lives != LivesOn::Study).min_by_key(|g| near(g.kind, g.id)).map(|g| g.id);
        let into = here.or_else(|| {
            // The last of a town. While they live they stay; what they leave goes to
            // somebody of their kind elsewhere.
            if !empty {
                return None;
            }
            self.towns.iter().filter(|t| !t.gone).flat_map(|t| &t.groups).filter(|g| g.id != id).min_by_key(|g| near(g.kind, g.id)).map(|g| g.id)
        });
        if let Some(into) = into {
            self.merge(look, id, into, tray);
        }
    }

    /// Of those in a town who live by one trade the generation that is nearest in years, if it and so many more are still too few for two purses. A cooper's trade of forty
    /// people had six, one for each ten years of birth, and each of them went to every market, thought of houses and kept a larder of its own: half of all groups were such, and
    /// had three in a hundred of the people. None where there is one of that very kind already.
    fn nearest_of_the_trade(&self, look: &Look, kind: Kind, not: Option<GroupId>, heads: u32) -> Option<GroupId> {
        if kind.lives == LivesOn::Study { return None; }
        let groups = &self.towns.get(kind.town.index())?.groups;
        let near = groups.iter().filter(|g| Some(g.id) != not && g.kind.lives == kind.lives && g.kind.trade == kind.trade && g.heads() > 0).min_by_key(|g| ((g.kind.born - kind.born).unsigned_abs(), g.id))?;
        (near.kind != kind && ((near.heads() + heads) as f64) < look.given(&OWN_PURSE)).then_some(near.id)
    }

    /// A small group and the nearest generation of its trade become one, the smaller with the larger, and are called by the years in which most of them were born.
    fn moves_in(&mut self, look: &Look, id: GroupId, tray: &mut Tray) {
        let Some((kind, heads)) = self.group(id).map(|g| (g.kind, g.heads())) else { return };
        let mut stays = id;
        if let Some(other) = self.nearest_of_the_trade(look, kind, Some(id), heads) {
            let (from, into) = if self.group(other).is_some_and(|g| g.heads() < heads) { (other, id) } else { (id, other) };
            self.merge(look, from, into, tray);
            stays = into;
        }
        let Some((kind, called)) = self.group(stays).map(|g| (g.kind, g.should_be_called())) else { return };
        let new = Kind { born: called, ..kind };
        if new != kind && !self.towns[kind.town.index()].groups.iter().any(|g| g.kind == new) && let Some(g) = self.group_mut(stays) { g.kind = new; }
    }

    /// Two groups become one, with everything they have.
    pub(crate) fn merge(&mut self, look: &Look, id: GroupId, into: GroupId, tray: &mut Tray) {
        let Some(town) = self.places.get(id).map(|p| p.town) else { return };
        let groups = &mut self.towns[town.index()].groups;
        let Ok(at) = groups.binary_search_by_key(&id, |g| g.id) else { return };
        let old = groups.remove(at);
        let home = self.places[into].town;
        if let Some(g) = self.group(into) { crate::watch::passes("Folds", old.kind, g.kind, old.heads()); }
        self.places[id].into = Some(into);
        // Whoever was about to open a shop of his own is asked under the name that they have now.
        for a in self.towns[town.index()].askers.iter_mut().filter(|a| a.whose == Some(id)) { a.whose = Some(into); }
        self.gone.push((id, look.day));
        let Some(g) = self.group_mut(into) else { return };
        let (a, b, wives) = (g.heads() as f32, old.heads() as f32, old.wed() as f32);
        let Group {
            kind, lived, grown, kids, sent, sums, mut means, holds,
            // They live as those do who take them in, on their days and by their temper.
            id: _, key: _, phase: _, temper: _, believes: _, habits: _, days: _,
            // Passed on in the books, below.
            purse: _, store: _,
            // It has long had what it was to be given.
            coming: _,
            recount: _,
        } = old;
        if b > 0.0 {
            let part = b / (a + b);
            // Whoever comes from another trade has not learnt this one.
            if kind.trade != g.kind.trade { means.learnt = [0.0; 2]; }
            g.means.joins(&means, part, wives / (g.wed() as f32 + wives).max(1.0), look.given(&HUNGRY_UNDER) as f32);
            g.lived.hears(&lived, part as f64);
        }
        g.lived.joins(look.givens, &lived);
        for c in &grown { g.add_grown(c); }
        g.kids.extend(kids);
        for (trade, n) in sent { g.sent_out(trade, n); }
        // What they began this morning is told tonight of these benches, which stand behind those of the others now.
        let before = g.sums.benches.len();
        g.sums.joins(sums);
        g.holds.joins(holds, look.day);
        self.brought.push((id, into, before));
        let Some(g) = self.group_mut(into) else { return };
        g.recount = true;
        g.days.touched = look.day;
        g.tidy();
        let (from, to) = (Party::Group(id), Party::Group(into));
        tray.book(from, TAG_PASS, BookAct::PassOn { from, to, home });
        tray.ground(from, TAG_PASS, GroundAct::PassOn { from, to });
        tray.way(from, TAG_PASS, WayAct::PassOn { from, to });
        // What comes later still, and whether anything is left in the books, is seen to in one place for everybody who is no more (`world::over`).
        tray.call(Call::Ground { from: id, to: into, share: 1.0 });
    }

    /// A town is no more. Its people, their purses and their promises go to another.
    pub(crate) fn town_gone(&mut self, look: &Look, town: TownId, into: Option<TownId>, tray: &mut Tray) {
        if self.towns.get(town.index()).is_none_or(|t| t.gone) {
            return;
        }
        let at = look.board.towns.get(town).map(|t| t.middle).unwrap_or_default();
        let alive = |t: TownId| t != town && self.towns.get(t.index()).is_some_and(|x| !x.gone);
        let next = into.filter(|t| alive(*t)).or_else(|| {
            look.board.nearest_town(at, alive)
        });
        // The last town of a region stays on the books as long as anybody lives there.
        let Some(next) = next else { return };
        // Whoever has kin there has them in the next town from now on, for that is where they live; and whoever would go home goes there.
        for t in self.towns.iter_mut().filter(|t| t.id != town) {
            for list in [&mut t.kin, &mut t.roots] {
                let Some(at) = list.iter().position(|k| k.0 == town) else { continue };
                let (_, n) = list.remove(at);
                if t.id != next { more(list, next, n); }
            }
        }
        // Its own people take along where their kin live and where they come from. Those of them who have sailed come home to the next town, and whoever has kin among its settlers
        // comes there.
        let old = &mut self.towns[town.index()];
        let (kin, roots) = (std::mem::take(&mut old.kin), std::mem::take(&mut old.roots));
        let goes_to = &mut self.towns[next.index()];
        for (list, theirs) in [(&mut goes_to.kin, kin), (&mut goes_to.roots, roots)] {
            for (t, n) in theirs.into_iter().filter(|k| k.0 != next) { more(list, t, n); }
        }
        for list in [&mut self.sea.gone, &mut self.sea.came] {
            list.resize(self.towns.len(), 0.0);
            let n = std::mem::take(&mut list[town.index()]);
            list[next.index()] += n;
        }
        // And whoever studies elsewhere comes home to where his people live by then.
        for s in self.studies.under_way.iter_mut().filter(|s| s.from == town) { s.from = next; }
        let groups = std::mem::take(&mut self.towns[town.index()].groups);
        let ids: Vec<GroupId> = groups.iter().map(|g| g.id).collect();
        self.towns[town.index()].groups = groups;
        for id in ids {
            let Some(kind) = self.group(id).map(|g| g.kind) else { continue };
            let there = self.towns[next.index()].groups.iter().find(|g| g.kind == Kind { town: next, ..kind }).map(|g| g.id);
            if let Some(there) = there {
                self.merge(look, id, there, tray);
                continue;
            }
            let from = &mut self.towns[town.index()].groups;
            let Ok(at) = from.binary_search_by_key(&id, |g| g.id) else { continue };
            let mut g = from.remove(at);
            g.kind.town = next;
            g.recount = true;
            g.days.touched = look.day;
            let to = &mut self.towns[next.index()].groups;
            let at = to.partition_point(|x| x.id < id);
            to.insert(at, g);
            self.places[id].town = next;
            tray.book(Party::Group(id), TAG_PASS, BookAct::Rehome { owner: Party::Group(id), home: next });
        }
        // Nobody lives here from tonight, and the board has to say so: they are counted elsewhere.
        let mut year = std::mem::take(&mut self.towns[town.index()].counted);
        self.towns[next.index()].counted.take_from(&mut year, 1.0);
        let t = &mut self.towns[town.index()];
        (t.gone, t.line, t.touched) = (true, board::LivingLine::default(), look.day);
        t.wishes.clear();
    }

    /// Newcomers from outside the region: young, with some children, and a little coin.
    pub(crate) fn newcomers(&mut self, look: &Look, kit: &Kit, town: TownId, people: u32, trade: Option<TradeId>, coin_each: f64, tray: &mut Tray) {
        let year = crate::town::year_of(look.day).floor() as i16;
        let key = self.towns[town.index()].key;
        let luck = look.luck(key, "newcomers");
        // Most of the grown are under thirty-five.
        let ages: Vec<f64> = (18..45).map(|a| maths::exp(-maths::pow((a as f64 - 25.0) / 7.0, 2.0) / 2.0)).collect();
        let kids_of: Vec<f64> = (0..14).map(|a| 1.0 / (1.0 + a as f64 * 0.2)).collect();
        let grown = (people as f64 * look.given(&SETTLERS_GROWN)).round() as i64;
        let ups = share_out(grown, &ages);
        let small = share_out(people as i64 - grown, &kids_of);
        let mut by_decade: Vec<(i16, Vec<Cell>)> = Vec::new();
        for (i, n) in ups.into_iter().enumerate().filter(|(_, n)| *n > 0) {
            let born = year - 18 - i as i16;
            let women = luck.nth(i as i64).how_many(n as u64, 0.45) as u32;
            // Most of the men come alone. Of the women nine in ten come with theirs, or marry on
            // the quay.
            let cell = Cell { born, n: [women, n as u32 - women], wed: (women as f64 * look.given(&SETTLERS_WED)).round() as u32, widows: 0 };
            let ten = crate::group::decade(born);
            match by_decade.iter_mut().find(|d| d.0 == ten) {
                Some(d) => d.1.push(cell),
                None => by_decade.push((ten, vec![cell])),
            }
        }
        let mut kids: Vec<Kid> = small
            .into_iter()
            .enumerate()
            .filter(|(_, n)| *n > 0)
            .map(|(a, n)| Kid { born: year - 1 - a as i16, n: [n as u32 / 2, n as u32 - n as u32 / 2], ..Kid::default() })
            .collect();
        let common = trade.or(kit.common);
        // They reckon with what their work is said to pay here, and remember the country they
        // grew up in.
        let pay = common.and_then(|t| self.towns[town.index()].trades.get(t.index())).map_or([0.0; 2], |t| t.pay);
        let childhood = abroad(look, year as f64 - 25.0) as f32;
        // The children go with the largest lot of grown people.
        let with = by_decade.iter().max_by_key(|d| (d.1.iter().map(|c| c.n[0] + c.n[1]).sum::<u32>(), d.0)).map(|d| d.0);
        for (born, grown) in by_decade {
            let mut income = [0.0; 5];
            income[WAGES] = grown.iter().map(|c| c.n[WOMEN] as f64 * pay[WOMEN] * look.given(&HER_YEAR) + c.n[MEN] as f64 * pay[MEN]).sum::<f64>() as f32;
            let p = Pass {
                // From nobody here.
                from: self.places.next_id(),
                to: Kind { town, lives: kit.lives(common), trade: common, born },
                grown,
                kids: if Some(born) == with { std::mem::take(&mut kids) } else { Vec::new() },
                skill: look.given(&SETTLERS_KNOW) as f32,
                learnt: [1.0; 2],
                school: 0.5,
                childhood,
                coin: Coin::NONE,
                goods: Vec::new(),
                deals: Vec::new(),
                houses: Vec::new(),
                homes: Vec::new(),
                ground: 0.0,
                income,
                rent: 0.0,
                why: PassWhy::MovedAway,
            };
            let n = p.heads();
            let id = self.join(look, kit, &p, tray);
            let coin = Coin::from_f64(coin_each * n as f64);
            if let Some(g) = self.group_mut(id) {
                match g.purse {
                    Some(purse) => {
                        g.sums.last_coin += coin;
                        tray.book(Party::Group(id), TAG_PASS, BookAct::Coin { purse, coin });
                    }
                    None => g.coming.first = Some(g.coming.first.unwrap_or(Coin::NONE) + coin),
                }
            }
        }
    }

    /// Of those who sailed some come home, with what they have put by: two in five in the time
    /// of the steamers. The others stay where they are and grow roots there. Nobody comes back to a town
    /// where people starve.
    fn home_from_sea(&mut self, look: &Look, kit: &Kit, tray: &mut Tray) {
        self.sea.gone.resize(self.towns.len(), 0.0);
        for t in 0..self.towns.len() {
            let away = self.sea.gone[t];
            if away < 0.5 { continue; }
            let f = &self.faces[t];
            let fed = (1.0 - look.given(&SHUNS_HUNGER) * f.hungry).max(0.0);
            let luck = look.luck(self.towns[t].key, "home from over the sea");
            let n = if self.towns[t].gone || !f.alive { 0 } else { whole(away * look.given(&SEA_BACK) * fed * rate::WEEK_IN_YEARS, luck) };
            self.sea.gone[t] = (away * (1.0 - rate::WEEK_IN_YEARS / look.given(&SEA_ROOTS)) - n as f64).max(0.0);
            if n == 0 { continue; }
            let coin = (f.bare + f.room * 0.3) * look.given(&SETTLER_MONTHS) / 12.0;
            let town = TownId::new(t);
            self.newcomers(look, kit, town, n, kit.common, coin, tray);
            self.towns[t].counted.add(Turn::FromSea, n as f64);
            self.towns[t].counted.add(Turn::Back, n as f64);
            tray.call(Call::Came { from: None, to: town, trade: kit.common, people: n });
        }
    }

    /// Settlers come by sea to a port that lives better than the country they leave, and the
    /// more so where others came before them. News of hunger keeps them away for years.
    pub(crate) fn sea(&mut self, look: &Look, kit: &Kit, tray: &mut Tray) {
        if look.day.0.rem_euclid(7) != 0 {
            return;
        }
        self.home_from_sea(look, kit, tray);
        if !self.sea.open {
            return;
        }
        let (mut hungry, mut heads) = (0.0, 0.0);
        for f in self.faces.iter().filter(|f| f.alive) {
            hungry += f.hungry * f.people;
            heads += f.people;
        }
        let news = if heads > 0.0 { (hungry / heads * 10.0).min(1.0) } else { 0.0 };
        self.sea.news = f64::max(self.sea.news * (1.0 - 7.0 / (rate::YEAR * look.given(&NEWS_YEARS))), news);
        let abroad = abroad(look, crate::town::year_of(look.day));
        for t in 0..self.towns.len() {
            let f = &self.faces[t];
            if !f.alive || !f.harbour || self.towns[t].gone || f.life <= abroad {
                continue;
            }
            self.sea.came.resize(self.towns.len(), 0.0);
            let pull = f.life / abroad - 1.0;
            let kin = self.sea.came[t];
            let a_year = (look.given(&SEA_FEW) + look.given(&SEA_KIN) * kin) * pull / (1.0 + pull) * (1.0 - self.sea.news);
            let town = TownId::new(t);
            let luck = look.luck(self.towns[t].key, "settlers");
            let n = crate::group::whole(a_year * crate::roofs::sails(look, &self.towns[t], f.empty) * rate::WEEK_IN_YEARS, luck);
            self.sea.came[t] = kin * (1.0 - 7.0 / (rate::YEAR * 20.0)) + n as f64;
            if n == 0 {
                continue;
            }
            let pays = |x: Option<TradeId>| x.and_then(|x| f.pay.get(x.index())).map_or(0.0, |p| p[1]);
            // Whoever could have ground of his own comes for the land.
            let trade = if f.land.max(pays(kit.field)) > pays(kit.common) { kit.field } else { kit.common };
            let coin = (f.bare + f.room * 0.3) * look.given(&SETTLER_MONTHS) / 12.0;
            self.newcomers(look, kit, town, n, trade, coin, tray);
            self.towns[t].counted.add(Turn::FromSea, n as f64);
            tray.call(Call::Came { from: None, to: town, trade, people: n });
            if self.sea.told.is_none_or(|d| look.day - d > 365) {
                self.sea.told = Some(look.day);
                tray.tell(Happening {
                    day: look.day,
                    what: What::Settlers,
                    of: vec![Thing::Town(town)],
                    at: look.board.towns.get(town).map(|l| l.middle),
                    said: Said::new("people.settlers").with(Arg::Town(town)).with(Arg::Number(a_year, Unit::Count)),
                    because: Some(Said::new("people.settlers.because").with(Arg::Number(f64::max(1.0, pull + 1.0), Unit::Ratio))),
                    weight: (a_year / 300.0) as f32,
                });
            }
        }
    }
}
