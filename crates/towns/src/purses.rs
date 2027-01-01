//! Where somebody builds who has coin for a house.
//!
//! Every home that has more coin than it keeps in the drawer thinks once a year, on a day of its own, of what houses would bring
//! it, and so does a council where rooms are lacking. They know the streets of their town and the lanes round it. For each they reckon
//! what one more room there would let for, once all that are rising are to be let as well, and what the best house for that ground would
//! cost with the plot. They order where a pound brings most, as many as still pay after those that they have ordered, and go on to the
//! next best place, until the next house would not pay, or their coin ends, or nobody could say when there would be doors for it.
//! Whoever would build and has only to wait for doors asks again on every market day. Where all plots of a street are taken another
//! may be laid out from it, and old walls may be made into flats: those are places like the others, by the same sum. Where no street has a plot or a way for
//! another left a field beside the town becomes one; whoever holds it sells it plot by plot.
//!
//! So how many houses go up, and whether they stand by the market place or in a village, follows from what a room brings and from who
//! has coin. As long as each street and each lane had a day of its own, on which somebody with coin was drawn for that one row and
//! asked only whether a house pays there, it followed from how many rows there were: there are ten lanes for each street, so nine in ten
//! new houses stood in lanes while a room in the streets let for several times what a new one has to bring, and towns held a tenth of
//! the people for a hundred years.
//!
//! All rooms in the lanes let at one price, so by that sum one lane is as good as another. Whoever builds out there is
//! asked by somebody who needs hands: he builds in the lane nearest to some field or pit, drawn by how many have their work there and no bed, or lays
//! out a new one where the nearest rooms are too far to walk from every morning.

use crate::Towns;
use crate::given::*;
use crate::homes::Home;
use crate::layout::Laid;
use crate::lofts::OldWalls;
use crate::memory::*;
use crate::streets::{self, AskedAt, Deed, Ground, Pick, Row};
use crate::today::{self, Today};
use base::*;
use board::{Call, Look};
use books::{BookAct, Why};
use cost::Hope;
use rayon::prelude::*;
use std::cell::{OnceCell, RefCell};
use std::collections::{BTreeMap, BTreeSet};

/// Somebody who could build: what he has to spare, and what of it he would lay out today.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Builder { pub who: Party, pub purse: PurseId, pub spare: f64, pub lays: f64, pub rate: f64, pub own_share: f64 }

impl Builder {
    fn has(self, look: &Look, spare: f64) -> Builder { Builder { spare, lays: spare * look.given(&PUTS_IN), ..self } }
}

/// Somebody with so many pounds to spare as a builder: what is his own of a house, and what he asks for waiting.
pub(crate) fn as_builder(look: &Look, today: &Today, town: TownId, who: Party, spare: f64) -> Option<Builder> {
    let purse = today::purse_in(look, who, town)?;
    let own = look.given(&OWN_LEAST);
    let loan = today.loan(look, town);
    let patient = match (who, loan) {
        (Party::Council(_) | Party::State, Some(l)) => l,
        _ => today::temper(look, who).patience(),
    };
    let (rate, own_share) = loan.map_or((patient, 1.0), |l| (own * patient + (1.0 - own) * l, own));
    // What houses of theirs will still cost that are going up here is spoken for.
    let spare = spare.min(look.books.can_pay(purse).to_f64()) - today.has_to_pay(look, town, who) * own;
    (spare > 0.0).then(|| Builder { who, purse, spare, lays: 0.0, rate: rate.max(0.001), own_share }.has(look, spare))
}

/// What those of a town have ordered since the morning who lay out their coin today. It stands on no page yet, and whoever comes
/// after them counts with it: rooms in the streets and in the lanes, metres of front by street, goods, and streets that are to be laid.
#[derive(Default)]
pub(crate) struct Ordered {
    pub rooms: [f64; 2],
    pub fronts: BTreeMap<StreetId, f64>,
    pub goods: BTreeMap<GoodId, f64>,
    pub laid: Vec<Laid>,
    /// What the joiner has told them, until somebody orders again: whether all could be had for one more house of a kind in the streets, and in the lanes; and in how many months the next bit of a good.
    comes: RefCell<BTreeMap<(BuildId, u8, bool), bool>>,
    waits: RefCell<BTreeMap<(GoodId, bool), f64>>,
    /// The streets of the town as they lay this morning: the plots along each, and whether somebody has left a row half built there. And what lies behind those from which
    /// somebody has thought of another. Everybody who builds here today asks for all of them.
    morning: OnceCell<Vec<(StreetId, Ground, bool)>>,
    /// What walls of old works somebody could live in: the same for everybody who asks on one day.
    old_walls: OnceCell<Vec<OldWalls>>,
    behind: RefCell<BTreeMap<StreetId, Option<Ground>>>,
    /// Streets from which nobody finds a way for another, and half-built rows that somebody goes on with: they stand on the board until tonight.
    no_way: BTreeSet<StreetId>,
    walls: BTreeSet<ProjectId>,
    /// And nobody finds a field beside the town for one.
    pub no_field: bool,
}

/// He pays whoever has the walls of an old works, and has flats made in them. The doors open into the nearest street.
fn buys_walls(look: &Look, town: TownId, who: &Builder, w: &OldWalls, rent: f64, p: &Pick, deed: &mut Deed) {
    let to = look.books.purses_of(Party::Firm(w.firm)).into_iter().find(|p| !look.books.purse(*p).closed);
    if let Some(to) = to {
        deed.tray.book(who.who, NO_ANSWER, BookAct::Pay { from: who.purse, to, most: Coin::from_f64(w.asked), why: Why::Sold });
    }
    deed.tray.call(Call::TakeWalls { works: w.works, by: who.who, from: who.purse, to, coin: Coin::from_f64(w.asked) });
    deed.walls.push(w.works);
    let why = Said::new("towns.build.old_walls").with(Arg::Works(w.works)).with(Arg::Price(Price::from_f64(rent / 12.0)));
    let own = (p.outlay * who.own_share).max(p.outlay.min(who.spare - w.asked)).max(0.0);
    let wish = Wish { who: who.who, purse: who.purse, build: p.home.build, storeys: p.home.storeys, count: p.count, cost: p.outlay, a_year: p.a_year, own, why };
    let (c, called) = streets::call(look, town, w.street, look.land.streets[w.street].plan, &wish);
    deed.tray.call(c);
    deed.called.push(called);
}

impl Ordered {
    /// Could all that goes into one more house be had in time ([`streets::would_come`])?
    fn one_comes(&self, look: &Look, today: &Today, town: TownId, h: &Home, lane: bool) -> bool {
        let key = (h.build, h.storeys, lane);
        if let Some(said) = self.comes.borrow().get(&key) { return *said; }
        let (takes, content) = (today.takes(look, town, h.build, h.storeys), streets::content_to_wait(look, h.months as f64));
        // Mostly some one thing is lacking for all kinds of house.
        let next = |g: GoodId| *self.waits.borrow_mut().entry((g, lane)).or_insert_with(|| cost::months_to_have(look, town, g, 0.0, today.still_take(look, town, g, lane) + self.goods.get(&g).copied().unwrap_or(0.0)));
        let says = takes.iter().all(|(g, _)| next(*g) <= content) && streets::would_come(look, today, town, &takes, h.months as f64, lane, 1.0, self);
        self.comes.borrow_mut().insert(key, says);
        says
    }

    /// Rows that somebody left half built in a street, and nobody has taken today.
    fn walls_in(&self, look: &Look, at: StreetId) -> Vec<board::HalfLine> { streets::walls(look, at).iter().filter(|w| !self.walls.contains(&w.project)).copied().collect() }

    /// So many houses more, and whatever new street goes with them.
    fn takes(&mut self, look: &Look, today: &Today, town: TownId, lane: bool, p: &Pick, deed: &Deed) {
        self.rooms[lane as usize] += p.rooms();
        self.walls.extend(p.walls);
        for (g, each) in today.takes(look, town, p.home.build, p.home.storeys).iter() { *self.goods.entry(*g).or_default() += each * p.count as f64; }
        self.comes.borrow_mut().clear();
        self.waits.borrow_mut().clear();
        for (_, line, new) in &deed.lay[self.laid.len()..] { self.laid.push(Laid::new(line.clone(), new.half_m as f64, new.deep_m as f64)); }
    }
}

/// One kind of house, as somebody reckons with it who thinks of building.
struct Kind {
    home: Home,
    /// How many times what the bill says he thinks it will cost him.
    taste: f64,
    /// What a pound a year from it is worth to him today, and a pound at the end of its years.
    a_year: f64,
    scrap: f64,
    /// Metres on a side.
    wide: f64,
}

impl Kind {
    fn of(look: &Look, today: &Today, town: TownId, h: &Home, rate: f64, luck: Chance) -> Kind {
        // Of the kind of house and not of its height: how high to build is the ground's to say.
        let taste = luck.who(look.facts.builds[h.build].key).around(1.0, look.given(&DIFFER));
        let hope = |a_year: f64, scrap: f64| Hope { a_year: ByYear::of(a_year), scrap, ..streets::hope(look.givens, h, today.takes_months(town, h), 0.0, 0.0, 0.0, rate) }.worth();
        // A level floor on a slope: twice as wide takes eight times the earth.
        Kind { home: *h, taste, a_year: hope(1.0, 0.0), scrap: hope(0.0, 1.0), wide: maths::sqrt(h.floor_m2 as f64 / 2.0) }
    }
}

/// Somebody with his purse, and how he reckons.
/// `first` as long as he has not ordered anything.
pub(crate) struct Reckons<'a> { look: &'a Look<'a>, today: &'a Today, town: TownId, t: &'a Town, pub who: Builder, first: bool, kinds: Vec<Kind> }

impl<'a> Reckons<'a> {
    pub fn of(look: &'a Look<'a>, today: &'a Today, town: TownId, t: &'a Town, who: Builder) -> Reckons<'a> {
        // For life, or whoever asks again would find a cheaper bill one day.
        let luck = look.chance.who(today::key_of_party(look, who.who)).why("how they reckon");
        Reckons { look, today, town, t, who, first: true, kinds: t.homes.iter().map(|h| Kind::of(look, today, town, h, who.rate, luck)).collect() }
    }

    /// How many houses he can pay his part of that cost him so much each. Whoever has the whole share of one house alone builds one.
    fn can(&self, outlay: f64) -> f64 {
        let share = (outlay * self.who.own_share).max(1e-9);
        let n = (self.who.lays / share).floor();
        if n < 1.0 && self.first && self.who.spare >= share { 1.0 } else { n }
    }

    /// Could he have all that goes into so many houses in time ([`streets::would_come`])?
    fn would_come(&self, o: &Ordered, k: &Kind, lane: bool, houses: f64) -> bool {
        o.one_comes(self.look, self.today, self.town, &k.home, lane) && (houses <= 1.0 || streets::would_come(self.look, self.today, self.town, &self.today.takes(self.look, self.town, k.home.build, k.home.storeys), k.home.months as f64, lane, houses, o))
    }

    /// Pounds a year for a room there once so many more are let beside those that are ordered already.
    fn room(&self, o: &Ordered, lane: bool, rent: f64, more: f64) -> f64 { streets::rooms_after(self.look, self.today, self.town, self.t, lane, rent, o.rooms[lane as usize] + more) }

    /// Pounds that one house of a kind costs him on such ground with all that belongs to it, and what it would bring in a year and be worth to
    /// him if a room let for so much. `half` is a row that somebody left half built there: only the rest has to be paid for, and something for the walls.
    fn one(&self, k: &Kind, ground: &Ground, half: Option<&board::HalfLine>, room: f64) -> (f64, f64, f64) {
        let h = &k.home;
        let plot = h.plot_m2 as f64;
        let earth = ground.slope * k.wide * k.wide * k.wide / 4.0 * ground.digs;
        let costs = half.map_or(h.cost as f64, |w| h.cost as f64 * (1.0 - w.done as f64) + w.price as f64);
        let outlay = costs * k.taste + earth + (ground.price_m2 + ground.clears) * plot;
        let hope = streets::hope(self.look.givens, h, 0.0, room + self.t.better(ground.lane, h.warm as f64, ground.saves), ground.shops, ground.price_m2, self.who.rate);
        (outlay, hope.a_year.0, hope.a_year.0 * k.a_year + hope.scrap * k.scrap)
    }

    /// Does such a house stand on such ground at all? What needs a plot twice as deep as those of a street would stand in the next one.
    fn stands(h: &Home, ground: &Ground) -> bool { h.plot_m2 as f64 / h.front_m() <= ground.deep_m * 1.6 && (h.steepest <= 0.0 || ground.slope <= h.steepest as f64) }

    /// The best house for a piece of ground, and how many of them. `walls` are rows that somebody left half
    /// built there, on plots of their own. A pound has to bring more than `elsewhere`, for he could lay it out there as well: 1 is a pound for a pound.
    ///
    /// Two things keep somebody from building though it seems to pay. He knows from the street how long such a house takes here
    /// ([`Today::takes_months`]), and waits so long for the first rent. And he asks the joiner when he could have his
    /// doors: if those who wait for some already are not served within the season, he does not begin, and
    /// asks again on the next market day.
    pub fn best(&self, o: &Ordered, ground: &Ground, rent: f64, walls: &[board::HalfLine], elsewhere: f64) -> Option<Pick> {
        let mut found: Option<Pick> = None;
        for k in &self.kinds {
            let h = &k.home;
            let half = walls.iter().find(|w| w.build == h.build && w.storeys == h.storeys);
            let fits = half.map_or((ground.free_m / h.front_m()).floor(), |w| w.count as f64);
            if fits < 1.0 || !Self::stands(h, ground) { continue; }
            let (outlay, ..) = self.one(k, ground, half, 0.0);
            let mut n = fits.min(self.can(outlay));
            while n >= 1.0 {
                let (_, a_year, worth) = self.one(k, ground, half, self.room(o, ground.lane, rent, n * h.rooms as f64));
                let brings = worth / outlay.max(1e-9);
                if brings > elsewhere.max(1.0) && self.would_come(o, k, ground.lane, n * half.map_or(1.0, |w| 1.0 - w.done as f64)) {
                    if found.as_ref().is_none_or(|f| brings > f.brings) { found = Some(Pick { home: *h, count: n as u32, outlay: outlay * n, a_year: a_year * n, worth: worth * n, brings, walls: half.map(|w| w.project) }); }
                    break;
                }
                n = (n / 2.0).floor();
            }
        }
        found
    }

    /// So many flats in old walls, with what is asked for the walls.
    fn flats(&self, o: &Ordered, w: &OldWalls, rent: f64) -> Option<Pick> {
        let k = Kind::of(self.look, self.today, self.town, &w.flat, self.who.rate, self.look.chance.who(today::key_of_party(self.look, self.who.who)).why("how they reckon"));
        let (outlay, ..) = self.one(&k, &w.ground, None, 0.0);
        let mut n = w.ground.free_m.min(((self.who.lays - w.asked) / (outlay * self.who.own_share).max(1e-9)).floor());
        while n >= 1.0 {
            let (_, a_year, worth) = self.one(&k, &w.ground, None, self.room(o, false, rent, n * w.flat.rooms as f64));
            let (outlay, worth) = (outlay * n, worth * n);
            if worth > outlay + w.asked && self.would_come(o, &k, false, n) { return Some(Pick { home: w.flat, count: n as u32, outlay, a_year: a_year * n, worth, brings: worth / (outlay + w.asked), walls: None }); }
            n = (n / 2.0).floor();
        }
        None
    }

    /// What a pound brings in the first house that he would put on such ground, by the kinds of which he could have one in time.
    fn brings(&self, o: &Ordered, first: &[(f64, bool)], ground: &Ground, walls: &[board::HalfLine]) -> f64 {
        let each = self.kinds.iter().zip(first).filter_map(|(k, (room, comes))| {
            let half = walls.iter().find(|w| w.build == k.home.build && w.storeys == k.home.storeys);
            let comes = *comes || half.is_some_and(|w| streets::would_come(self.look, self.today, self.town, &self.today.takes(self.look, self.town, k.home.build, k.home.storeys), k.home.months as f64, ground.lane, 1.0 - w.done as f64, o));
            if !comes || half.is_none() && ground.free_m < k.home.front_m() || !Self::stands(&k.home, ground) { return None; }
            let (outlay, _, worth) = self.one(k, ground, half, *room);
            (self.can(outlay) >= 1.0).then(|| worth / outlay.max(1e-9))
        });
        each.fold(0.0, f64::max)
    }

    /// For each kind what a room lets for once one more of them is let, and whether all that goes into one could be had in time.
    fn first_rooms(&self, o: &Ordered, lane: bool, rent: f64) -> Vec<(f64, bool)> {
        self.kinds.iter().map(|k| (self.room(o, lane, rent, k.home.rooms as f64), self.would_come(o, k, lane, 1.0))).collect()
    }
}

/// A place at which he could build.
#[derive(Clone, Copy, PartialEq, Eq)]
enum At {
    Street(StreetId),
    /// Another street, from one in which hardly a plot is left.
    From(StreetId),
    /// Through a field beside the town, once no street has a plot for him or a way for another.
    Field,
    /// In the villages, wherever somebody asks him.
    OutThere,
    /// In the walls of an old works, by its place on the list of those of the town.
    Walls(usize),
}

/// `seen` says that he has been there: until then he goes by what everybody knows who lives in the town. `brings` is what a pound brings in the first house
/// that he would put there.
/// `walls` says that somebody left a row half built there.
struct Place { at: At, ground: Ground, seen: bool, walls: bool, brings: f64 }

impl Towns {
    /// Those whose day it is think where they would build.
    pub(crate) fn purses_day(&mut self, look: &Look, today: &Today, tray: &mut board::Tray) {
        self.would_build.retain(|who, _| look.board.gone_since(*who).is_none());
        let me: &Towns = self;
        let ids: Vec<TownId> = me.towns.iter().filter(|(id, t)| t.stands() && today::posted(look, *id) && !t.homes.is_empty()).map(|t| t.0).collect();
        let deeds: Vec<(TownId, Deed, Vec<(Party, f64)>, Ordered)> = ids
            .par_iter()
            .map(|id| {
                let (mut deed, mut o) = (Deed::default(), Ordered::default());
                // One after the other, so that two of one day know of each other.
                let waits = me.think_of_it(look, today, *id).into_iter().map(|b| (b.who, me.lays_out(look, today, *id, b, &mut o, &mut deed))).collect();
                (*id, deed, waits, o)
            })
            .collect();
        for (town, d, waits, o) in deeds {
            self.enter_deed(look.day, None, d, tray);
            if o.no_field { self.towns[town].no_field = Some(look.day); }
            for s in o.no_way { if let Some(a) = self.streets.get_mut(s).and_then(|a| a.as_mut()) { a.no_way = Some(look.day); } }
            for (who, coin) in waits { if coin > 0.0 { self.would_build.insert(who, coin as f32); } else { self.would_build.remove(&who); } }
        }
    }

    /// Those of a town who think today of what houses would bring them, each with the coin that he has for it. Whoever lives from rents
    /// has more of it lying idle than one that lives from his hands, so it is mostly landlords,
    /// now and then a rich brewer, and in a new place whoever has saved something.
    ///
    /// A group is some hundreds of homes, and each of these has a day of its own in the year. So some of them think of it in every week, with their part of what
    /// all of them have to spare; and with them those who thought of it before and wait for doors. When a whole group had one day, its coin lay idle for the rest of the year: of the
    /// coin of planet 5 a few hundred pounds thought of houses in the first month of a game.
    fn think_of_it(&self, look: &Look, today: &Today, town: TownId) -> Vec<Builder> {
        let every = look.given(&ASKS_AGAIN);
        let (week, year) = (look.turns(every as i32, "what houses would bring him"), look.turns(365, "what houses would bring the council"));
        let waits = |who: Party| self.would_build.get(&who).map_or(0.0, |c| *c as f64);
        let mut all: Vec<Builder> = Vec::new();
        for g in today.groups_of(town) {
            let (l, who) = (&look.board.groups[g], Party::Group(g));
            let [coin, homes] = l.to_spare.map(|n| n as f64);
            // Not those who want their savings for bread.
            if coin < 1.0 || l.hungry_months >= 1.0 || !week.is(l.key) { continue; }
            let homes = homes.round().max(1.0);
            let think = look.luck(l.key, "whose day it is to think of houses").how_many(homes as u64, every / rate::YEAR) as f64;
            if think + waits(who) <= 0.0 { continue; }
            if let Some(b) = as_builder(look, today, town, who, coin) { all.push(b.has(look, (b.spare * think / homes + waits(who)).min(b.spare))); }
        }
        // The council borrows on its taxes at the price of a safe loan. It builds where rooms
        // were wanted in vain and nobody else has answered.
        let (who, t) = (Party::Council(town), &self.towns[town]);
        let key = today::key_of_party(look, who);
        if (year.is(key) || waits(who) > 0.0 && week.is(key)) && today.loan(look, town).is_some() && streets::lacking(look, town, today, false) > t.stock(false)[0] as f64 * look.given(&EMPTY_USUAL) {
            all.extend(look.board.councils.get(town).filter(|c| c.stands && t.rooms > 0.0).and_then(|c| as_builder(look, today, town, who, c.coin.to_f64() * look.given(&COUNCIL_PUTS))));
        }
        all
    }

    /// The streets of a town as he knows them, and the land round it. A council builds in its own streets alone.
    fn places(&self, look: &Look, today: &Today, town: TownId, o: &Ordered, lanes: bool, luck: Chance) -> Vec<Place> {
        let t = &self.towns[town];
        let least = streets::least_front(t);
        let mut out = Vec::new();
        let own = |s: &StreetId| self.streets.get(*s).and_then(|a| a.as_ref()).is_some_and(|a| a.village.is_none());
        let this_morning = |s: StreetId| Some((s, streets::from_afar(self, look, today, s, &Ordered::default())?, !streets::walls(look, s).is_empty()));
        let morning = o.morning.get_or_init(|| t.streets.iter().copied().filter(own).filter_map(this_morning).collect());
        // Nobody knows every street of a large town. Each has some in mind where he would live or let, and others have others.
        let step = morning.len().div_ceil(look.given(&STREETS_KNOWN).max(1.0) as usize).max(1);
        for (s, ground, walls) in morning.iter().skip(luck.why("which streets he knows").below(step as u64) as usize).step_by(step) {
            let ground = Ground { free_m: ground.free_m - o.fronts.get(s).copied().unwrap_or(0.0), ..*ground };
            if ground.free_m >= least || *walls && !o.walls_in(look, *s).is_empty() { out.push(Place { at: At::Street(*s), ground, seen: false, walls: *walls, brings: 0.0 }); }
            // Only a street that is built up sends out another.
            if ground.free_m < least * 2.0 { out.extend(self.another(look, today, *s, o)); }
        }
        if lanes { out.push(Place { at: At::OutThere, ground: streets::out_there(look, today, town, t, true), seen: true, walls: false, brings: 0.0 }); }
        out
    }

    /// He hears somebody out who asks for rooms out on the land.
    #[allow(clippy::too_many_arguments)]
    fn out_there(&self, look: &Look, today: &Today, town: TownId, he: &Reckons, elsewhere: f64, luck: Chance, o: &mut Ordered, deed: &mut Deed) -> Option<Pick> {
        let t = &self.towns[town];
        let rent = streets::rent_of_a_room(look, today, town, t, true)?;
        match streets::asked_for(self, look, today, town, luck)? {
            AskedAt::Along(s) => {
                let ground = streets::plots(self, look, today, s, o)?;
                if let Some(p) = he.best(o, &ground, rent, &o.walls_in(look, s), elsewhere) {
                    streets::orders(look, town, s, &he.who, &ground, rent, &p, deed);
                    if p.walls.is_none() { *o.fronts.entry(s).or_default() += p.count as f64 * p.home.front_m(); }
                    return Some(p);
                }
                if ground.free_m >= streets::least_front(t) * 2.0 { return None; }
                let ground = streets::at_its_end(look, town, s, self.another(look, today, s, o)?.ground)?;
                let p = he.best(o, &ground, rent, &[], elsewhere)?;
                self.lays_another(look, s, he, &ground, rent, p, luck.why("a new street"), o, deed)
            }
            AskedAt::OutThere(tract, near_m, hands) => {
                let why = Said::new("towns.build.near_the_fields").with(Arg::Number(near_m / 1000.0, Unit::Kilometres));
                let ways = vec![luck.why("which way it runs").between(0.0, maths::TAU)];
                streets::row_out_there(look, today, town, t, he, o, &Row { at: tract.middle, ways, near_m, hands, walk: 0.0, why }, elsewhere, luck, deed)
            }
        }
    }

    /// One purse. Says how many pounds of it wait for doors, straw or glass.
    fn lays_out(&self, look: &Look, today: &Today, town: TownId, who: Builder, o: &mut Ordered, deed: &mut Deed) -> f64 {
        let t = &self.towns[town];
        let luck = look.luck(today::key_of_party(look, who.who), "what houses would bring him");
        let rents = [false, true].map(|lane| streets::rent_of_a_room(look, today, town, t, lane));
        // On most market days there is nothing to be had for anybody, and nobody need think of places.
        let half_built = || look.board.half_built.iter().any(|w| t.streets.binary_search(&w.street).is_ok());
        if !t.homes.iter().any(|h| o.one_comes(look, today, town, h, false) || o.one_comes(look, today, town, h, true)) && !half_built() { return who.spare; }
        let mut he = Reckons::of(look, today, town, t, who);
        // What a room lets for once he has let one more house, by kind, in the streets and in the lanes, and whether he could have all that goes into it. It changes with whatever he orders.
        let first = |he: &Reckons, o: &Ordered| [false, true].map(|lane| rents[lane as usize].map_or(Vec::new(), |r| he.first_rooms(o, lane, r)));
        let mut rooms = first(&he, o);
        let mut places = self.places(look, today, town, o, !matches!(who.who, Party::Council(_) | Party::State), luck);
        let full_m = streets::least_front(t) * 2.0;
        let walls = |p: &Place, o: &Ordered| match p.at { At::Street(s) if p.walls => o.walls_in(look, s), _ => Vec::new() };
        let old: Vec<OldWalls> = o.old_walls.get_or_init(|| self.old_walls(look, town)).iter().filter(|w| !deed.walls.contains(&w.works)).cloned().collect();
        places.extend(old.iter().enumerate().map(|(n, w)| Place { at: At::Walls(n), ground: w.ground, seen: true, walls: false, brings: 0.0 }));
        // How many he has heard out, and how many of them since he last built where one of them asked him to.
        let (mut heard, mut in_vain, hears) = (0, 0, look.given(&HEARS_OUT) as i64);
        let mut waits = false;
        // Whether he has thought of the fields beside the town, or knows that somebody looked there in vain this year.
        let mut field = o.no_field || t.no_field.is_some_and(|d| look.day - d < 365);
        let mut anew = true;
        while he.who.lays > 0.0 {
            if std::mem::take(&mut anew) {
                rooms = first(&he, o);
                for p in &mut places {
                    p.brings = match p.at {
                        At::Walls(n) => rents[0].and_then(|r| he.flats(o, &old[n], r)).map_or(0.0, |p| p.brings),
                        _ => he.brings(o, &rooms[p.ground.lane as usize], &p.ground, &walls(p, o)),
                    };
                }
            }
            // Only when no street has a plot that pays, or a way for another, does he think of the fields.
            if !field && places.iter().all(|p| p.ground.lane || p.brings <= 1.0) {
                field = true;
                let ground = streets::out_there(look, today, town, t, false);
                places.push(Place { at: At::Field, brings: he.brings(o, &rooms[0], &ground, &[]), ground, seen: true, walls: false });
            }
            let better = |a: &usize, b: &usize| places[*a].brings.total_cmp(&places[*b].brings).then(b.cmp(a));
            let Some(n) = (0..places.len()).filter(|i| places[*i].brings > 1.0).max_by(better) else {
                // Would he have built, if he could have everything?
                // What he could have was weighed a moment ago and does not pay.
                let any = rooms.each_ref().map(|r| r.iter().map(|x| (x.0, !x.1)).collect::<Vec<_>>());
                waits = any.iter().flatten().any(|x| x.1) && places.iter().filter(|p| !matches!(p.at, At::Walls(_))).any(|p| he.brings(o, &any[p.ground.lane as usize], &p.ground, &[]) > 1.0);
                break;
            };
            let (at, ground) = (places[n].at, places[n].ground);
            // He goes there before he orders anything: a yard may have taken the corner, and the ground may lean.
            if !places[n].seen {
                let there = match at {
                    At::Street(s) => streets::plots(self, look, today, s, o),
                    At::From(s) => streets::at_its_end(look, town, s, ground),
                    At::Field | At::OutThere | At::Walls(_) => None,
                };
                let Some(there) = there else { places.swap_remove(n); continue };
                places[n] = Place { brings: he.brings(o, &rooms[0], &there, &walls(&places[n], o)), ground: there, seen: true, ..places[n] };
                if let At::Street(s) = at && ground.free_m >= full_m && there.free_m < full_m {
                    places.extend(self.another(look, today, s, o).map(|p| Place { brings: he.brings(o, &rooms[0], &p.ground, &[]), ..p }));
                }
                continue;
            }
            // What a pound would bring him in a room of the other kind. As long as it brings more here he builds here.
            let elsewhere = places.iter().filter(|p| p.ground.lane != ground.lane).map(|p| p.brings).fold(1.0, f64::max);
            let rent = rents[ground.lane as usize].unwrap_or(0.0);
            let done = match at {
                At::Street(s) => he.best(o, &ground, rent, &walls(&places[n], o), elsewhere).inspect(|p| streets::orders(look, town, s, &he.who, &ground, rent, p, deed)),
                At::From(s) => he.best(o, &ground, rent, &[], elsewhere).and_then(|p| self.lays_another(look, s, &he, &ground, rent, p, luck.why("a new street").nth(s.0 as i64), o, deed)),
                At::Field => he.best(o, &ground, rent, &[], elsewhere).and_then(|p| streets::through_a_field(self, look, today, town, &he, rent, &p, elsewhere, luck.why("a street through a field"), o, deed)),
                At::Walls(n) => he.flats(o, &old[n], rent).inspect(|p| { buys_walls(look, town, &he.who, &old[n], rent, p, deed); (he.who.spare, he.who.lays) = (he.who.spare - old[n].asked, he.who.lays - old[n].asked); }),
                At::OutThere if in_vain >= hears => None,
                At::OutThere => {
                    heard += 1;
                    self.out_there(look, today, town, &he, elsewhere, luck.why("who asks him for rooms").nth(heard), o, deed)
                }
            };
            let Some(p) = done else {
                // Nothing pays there after all, or no line can be found for a street. Out on the land somebody else may ask him.
                if at == At::OutThere && in_vain < hears { in_vain += 1; } else { places.swap_remove(n); }
                continue;
            };
            let his = p.outlay * he.who.own_share;
            (he.who.spare, he.who.lays, he.first) = (he.who.spare - his, he.who.lays - his, false);
            o.takes(look, today, town, ground.lane, &p, deed);
            match at {
                // The walls stand on plots of their own.
                At::Street(_) if p.walls.is_some() => {}
                At::Street(s) => {
                    *o.fronts.entry(s).or_default() += p.count as f64 * p.home.front_m();
                    let free_m = ground.free_m - p.count as f64 * p.home.front_m();
                    places[n].ground.free_m = free_m;
                    if ground.free_m >= full_m && free_m < full_m { places.extend(self.another(look, today, s, o)); }
                }
                // One new street from each is enough for a day.
                At::From(_) | At::Field | At::Walls(_) => { places.swap_remove(n); }
                At::OutThere => in_vain = 0,
            }
            anew = true;
        }
        if waits { he.who.lays.max(0.0) / look.given(&PUTS_IN).max(1e-9) } else { 0.0 }
    }

    /// Another street from one that is built up, if nobody has looked in vain this year for a way for one.
    fn another(&self, look: &Look, today: &Today, s: StreetId, o: &Ordered) -> Option<Place> {
        if self.streets.get(s)?.as_ref()?.no_way.is_some_and(|d| look.day - d < 365) || o.no_way.contains(&s) { return None; }
        let ground = (*o.behind.borrow_mut().entry(s).or_insert_with(|| streets::beyond(self, look, today, s)))?;
        Some(Place { at: At::From(s), ground, seen: false, walls: false, brings: 0.0 })
    }

    /// He has it laid, or it gets about that there is no way for one.
    #[allow(clippy::too_many_arguments)]
    fn lays_another(&self, look: &Look, s: StreetId, he: &Reckons, ground: &Ground, rent: f64, p: Pick, luck: Chance, o: &mut Ordered, deed: &mut Deed) -> Option<Pick> {
        let laid = streets::onward(self, look, s, he, ground, rent, p, luck, o, deed);
        if laid.is_none() { o.no_way.insert(s); }
        laid
    }
}
