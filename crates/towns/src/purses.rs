//! Where somebody builds who has coin for a house.
//!
//! Whoever has more coin than he needs to live on thinks once a year, on a day of his own, of what houses would bring
//! him. He knows the streets of his town and the lanes round it. For each he reckons what one more room there would let
//! for, once all that are rising are to be let as well, and what the best house for that ground would cost him with
//! the plot. He orders where a pound brings most, as many as still pay after those that he has ordered, and goes on to the next
//! best place, until the next house would not pay, or his coin ends, or nobody could say when there would be doors for it. Whoever would build and
//! has only to wait for doors asks again on every market day. Where
//! all plots of a street are taken he may have another laid out from its end: that is a place like the others, by the same sum.
//!
//! So how many houses go up, and whether they stand by the market place or in a village, follows from what a room brings and from who
//! has coin. As long as each street and each lane had a day of its own, on which somebody with coin was drawn for that one row and
//! asked only whether a house pays there, it followed from how many rows there were: there are ten lanes for each street, so nine in ten
//! new houses stood in lanes while a room in the streets let for several times what a new one has to bring, and towns held a tenth of
//! the people for a hundred years.
//!
//! All rooms in the lanes let at one price, so by that sum one lane is as good as another. Whoever builds out there is
//! asked by somebody who needs hands: he builds in the lane nearest to some field or pit, drawn by how many live from it, or lays
//! out a new one where the nearest rooms are too far to walk from every morning.

use crate::Towns;
use crate::given::*;
use crate::homes::{self, Home};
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
use std::cell::OnceCell;
use std::collections::BTreeMap;

/// Somebody who could build.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Builder { pub who: Party, pub purse: PurseId, pub spare: f64, pub rate: f64, pub own_share: f64 }

/// Those of a town who have coin to spare for a house, and how much, if it is their day. A family that lives from rents
/// has more of it lying idle than one that lives from its hands, so it is mostly landlords,
/// now and then a rich brewer, and in a new place whoever has saved something.
fn has_coin(look: &Look, today: &Today, town: TownId, t: &Town, asks: impl Fn(Party) -> bool) -> Vec<(Party, f64)> {
    let mut all: Vec<(Party, f64)> = Vec::new();
    for g in today.groups_of(town).filter(|g| asks(Party::Group(*g))) {
        let l = &look.board.groups[g];
        let heads = (l.women + l.men + l.children) as f64;
        // Some months' living is kept in the house.
        let living = l.income.iter().map(|i| *i as f64).sum::<f64>() * heads * look.given(&KEEPS_MONTHS) / 12.0;
        let spare = l.coin.to_f64() - living;
        // Not those who want their savings for bread, and not for less than a cottage.
        if spare > 1.0 && l.hungry_months < 1.0 { all.push((Party::Group(g), spare)); }
    }
    // The council borrows on its taxes at the price of a safe loan. It builds where rooms
    // were wanted in vain and nobody else has answered.
    if !asks(Party::Council(town)) || today.loan(look, town).is_none() { return all; }
    let short = streets::lacking(look, town, today, false);
    if let Some(c) = look.board.councils.get(town) && c.stands && t.rooms > 0.0 && short > t.stock(false)[0] as f64 * look.given(&EMPTY_USUAL) {
        all.push((Party::Council(town), c.coin.to_f64() * look.given(&COUNCIL_PUTS)));
    }
    all
}

/// The same somebody as a builder: what is his own of it, and what he asks for waiting.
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
    (spare > 0.0).then_some(Builder { who, purse, spare, rate: rate.max(0.001), own_share })
}

/// What those of a town have ordered since the morning who lay out their coin today. It stands on no page yet, and whoever comes
/// after them counts with it: rooms in the streets and in the lanes, ground by street, goods, and streets that are to be laid.
#[derive(Default)]
pub(crate) struct Ordered { pub rooms: [f64; 2], pub m2: BTreeMap<StreetId, f64>, pub goods: BTreeMap<GoodId, f64>, pub laid: Vec<Laid> }

/// He pays whoever has the walls of an old works, and has flats made in them. The doors open into the nearest street.
fn buys_walls(look: &Look, town: TownId, who: &Builder, w: &OldWalls, rent: f64, p: &Pick, deed: &mut Deed) {
    if let Some(to) = look.books.purses_of(Party::Firm(w.firm)).into_iter().find(|p| !look.books.purse(*p).closed) {
        deed.tray.book(who.who, NO_ANSWER, BookAct::Pay { from: who.purse, to, most: Coin::from_f64(w.asked), why: Why::Sold });
    }
    deed.tray.call(Call::TakeWalls { works: w.works, by: who.who });
    deed.walls.push(w.works);
    let why = Said::new("towns.build.old_walls").with(Arg::Works(w.works)).with(Arg::Price(Price::from_f64(rent / 12.0)));
    let own = (p.outlay * who.own_share).max(p.outlay.min(who.spare - w.asked)).max(0.0);
    let wish = Wish { who: who.who, purse: who.purse, build: p.home.build, storeys: p.home.storeys, count: p.count, cost: p.outlay, a_year: p.a_year, own, why };
    let (c, called) = streets::call(look, town, w.street, look.land.streets[w.street].plan, &wish);
    deed.tray.call(c);
    deed.called.push(called);
}

impl Ordered {
    /// So many houses more, and whatever new street goes with them.
    fn takes(&mut self, look: &Look, town: TownId, lane: bool, p: &Pick, deed: &Deed) {
        self.rooms[lane as usize] += p.rooms();
        for (g, each) in homes::takes(look, town, p.home.build, p.home.storeys) { *self.goods.entry(g).or_default() += each * p.count as f64; }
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
    /// Goods that go into one of them.
    takes: OnceCell<Vec<(GoodId, f64)>>,
}

impl Kind {
    fn of(look: &Look, today: &Today, town: TownId, h: &Home, rate: f64, luck: Chance) -> Kind {
        // Of the kind of house and not of its height: how high to build is the ground's to say.
        let taste = luck.nth(h.build.index() as i64).around(1.0, look.given(&DIFFER));
        let hope = |a_year: f64, scrap: f64| Hope { a_year, scrap, ..streets::hope(look.givens, h, today.takes_months(town, h), 0.0, 0.0, 0.0, rate) }.worth();
        Kind { home: *h, taste, a_year: hope(1.0, 0.0), scrap: hope(0.0, 1.0), takes: OnceCell::new() }
    }
}

/// Somebody with his purse, and how he reckons.
pub(crate) struct Reckons<'a> { look: &'a Look<'a>, today: &'a Today, town: TownId, t: &'a Town, pub who: Builder, kinds: Vec<Kind> }

impl<'a> Reckons<'a> {
    pub fn of(look: &'a Look<'a>, today: &'a Today, town: TownId, t: &'a Town, who: Builder) -> Reckons<'a> {
        // For life, or whoever asks again would find a cheaper bill one day.
        let luck = look.chance.who(today::key_of_party(look, who.who)).why("how they reckon");
        Reckons { look, today, town, t, who, kinds: t.homes.iter().map(|h| Kind::of(look, today, town, h, who.rate, luck)).collect() }
    }

    /// Could he have all that goes into so many houses in time ([`streets::would_come`])?
    fn would_come(&self, o: &Ordered, k: &Kind, lane: bool, houses: f64) -> bool {
        let takes = k.takes.get_or_init(|| homes::takes(self.look, self.town, k.home.build, k.home.storeys));
        streets::would_come(self.look, self.today, self.town, takes, k.home.months as f64, lane, houses, o)
    }

    /// Pounds a year for a room there once so many more are let beside those that are ordered already.
    fn room(&self, o: &Ordered, lane: bool, rent: f64, more: f64) -> f64 { streets::rooms_after(self.look, self.today, self.town, self.t, lane, rent, o.rooms[lane as usize] + more) }

    /// Pounds that one house of a kind costs him on such ground with all that belongs to it, and what it would bring in a year and be worth to
    /// him if a room let for so much. `half` is a row that somebody left half built there: only the rest has to be paid for, and something for the walls.
    fn one(&self, k: &Kind, ground: &Ground, half: Option<&board::HalfLine>, room: f64) -> (f64, f64, f64) {
        let h = &k.home;
        let plot = h.plot_m2 as f64;
        // A level floor on a slope: twice as wide takes eight times the earth.
        let wide = maths::sqrt(h.floor_m2 as f64 / 2.0);
        let earth = ground.slope * wide * wide * wide / 4.0 * ground.digs;
        let costs = half.map_or(h.cost as f64, |w| h.cost as f64 * (1.0 - w.done as f64) + w.price as f64);
        let outlay = costs * k.taste + earth + (ground.price_m2 + ground.clears) * plot;
        let hope = streets::hope(self.look.givens, h, 0.0, room + self.t.better(ground.lane, h.warm as f64, ground.saves), ground.shops, ground.price_m2, self.who.rate);
        (outlay, hope.a_year, hope.a_year * k.a_year + hope.scrap * k.scrap)
    }

    /// Does such a house stand on such ground at all? What needs a plot twice as deep as those of a street would stand in the next one.
    fn stands(h: &Home, ground: &Ground) -> bool { h.plot_m2 as f64 / h.front_m() <= ground.deep_m * 1.6 && (h.steepest <= 0.0 || ground.slope <= h.steepest as f64) }

    /// The best house for a piece of ground, and how many of them. `walls` are rows that somebody left half
    /// built there, on plots of their own. A pound has to bring more than `elsewhere`, for he could lay it out there as well: 1 is a pound for a pound.
    ///
    /// Two things keep somebody from building though it seems to pay. He knows from the street how long such a house takes here
    /// ([`Today::takes_months`]), and waits so long for the first rent. And he asks the joiner when he could have his
    /// doors: if those who wait for some already are not served within the season, he does not begin, and
    /// thinks of it again next year.
    pub fn best(&self, o: &Ordered, ground: &Ground, rent: f64, walls: &[board::HalfLine], elsewhere: f64) -> Option<Pick> {
        let g = self.look.givens;
        let mut found: Option<Pick> = None;
        for k in &self.kinds {
            let h = &k.home;
            let half = walls.iter().find(|w| w.build == h.build && w.storeys == h.storeys);
            let fits = half.map_or((ground.free_m / h.front_m()).floor(), |w| w.count as f64);
            if fits < 1.0 || !Self::stands(h, ground) { continue; }
            let (outlay, ..) = self.one(k, ground, half, 0.0);
            let can = (self.who.spare * g.get(&PUTS_IN) / (outlay * self.who.own_share).max(1e-9)).floor();
            // Whoever can pay for one house alone builds one, if they have the whole share.
            let can = if can < 1.0 && self.who.spare >= outlay * self.who.own_share { 1.0 } else { can };
            let mut n = fits.min(can);
            while n >= 1.0 {
                let (_, a_year, worth) = self.one(k, ground, half, self.room(o, ground.lane, rent, n * h.rooms as f64));
                let brings = worth / outlay.max(1e-9);
                if brings > elsewhere.max(1.0) && self.would_come(o, k, ground.lane, n * half.map_or(1.0, |w| 1.0 - w.done as f64)) {
                    if found.as_ref().is_none_or(|f| brings > f.brings) { found = Some(Pick { home: *h, count: n as u32, outlay: outlay * n, a_year: a_year * n, worth: worth * n, brings }); }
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
        let mut n = w.ground.free_m.min(((self.who.spare * self.look.given(&PUTS_IN) - w.asked) / (outlay * self.who.own_share).max(1e-9)).floor());
        while n >= 1.0 {
            let (_, a_year, worth) = self.one(&k, &w.ground, None, self.room(o, false, rent, n * w.flat.rooms as f64));
            let (outlay, worth) = (outlay * n, worth * n);
            if worth > outlay + w.asked && self.would_come(o, &k, false, n) { return Some(Pick { home: w.flat, count: n as u32, outlay, a_year: a_year * n, worth, brings: worth / (outlay + w.asked) }); }
            n = (n / 2.0).floor();
        }
        None
    }

    /// What a pound brings in the first house that he would put on such ground, by the kinds of which he could have one in time.
    fn brings(&self, o: &Ordered, first: &[(f64, bool)], ground: &Ground, walls: &[board::HalfLine]) -> f64 {
        let each = self.kinds.iter().zip(first).filter_map(|(k, (room, comes))| {
            let half = walls.iter().find(|w| w.build == k.home.build && w.storeys == k.home.storeys);
            let comes = half.map_or(*comes, |w| self.would_come(o, k, ground.lane, 1.0 - w.done as f64));
            if !comes || half.is_none() && ground.free_m < k.home.front_m() || !Self::stands(&k.home, ground) { return None; }
            let (outlay, _, worth) = self.one(k, ground, half, *room);
            // Whoever has not his share of a house builds none.
            (self.who.spare >= outlay * self.who.own_share).then(|| worth / outlay.max(1e-9))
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
    /// In the villages, wherever somebody asks him.
    OutThere,
    /// In the walls of an old works, by its place on the list of those of the town.
    Walls(usize),
}

/// `seen` says that he has been there: until then he goes by what everybody knows who lives in the town. `brings` is what a pound brings in the first house
/// that he would put there.
struct Place { at: At, ground: Ground, seen: bool, brings: f64 }

/// Why somebody orders no more today.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Ends { Pays, Coin, Goods }

/// So many who ask him for rooms on the land he hears out, before he thinks no more of building there this year.
const HEARS_OUT: i64 = 4;

impl Towns {
    /// Those whose day it is think where they would build.
    pub(crate) fn purses_day(&mut self, look: &Look, today: &Today, tray: &mut board::Tray) {
        // Whoever has died, or has waited for a year, wants it no more: he thinks of it afresh on his day.
        self.would_build.retain(|who, since| look.day - *since < 365 && look.board.gone_since(*who).is_none());
        let me: &Towns = self;
        let (year, again) = (look.turns(365, "what houses would bring him"), look.turns(look.given(&ASKS_AGAIN) as i32, "asks the joiner again"));
        let his_day = |who: Party| year.is(today::key_of_party(look, who));
        let thinks = |who: Party| his_day(who) || me.would_build.contains_key(&who) && again.is(today::key_of_party(look, who));
        let ids: Vec<TownId> = me.towns.iter().filter(|(id, t)| t.stands() && today::posted(look, *id) && !t.homes.is_empty()).map(|t| t.0).collect();
        let deeds: Vec<(Deed, Vec<(Party, bool)>)> = ids
            .par_iter()
            .map(|id| {
                let (mut deed, mut o) = (Deed::default(), Ordered::default());
                // One after the other, so that two of one day know of each other.
                let waits = has_coin(look, today, *id, &me.towns[*id], thinks).into_iter().map(|(who, spare)| {
                    let ends = as_builder(look, today, *id, who, spare).map_or(Ends::Coin, |b| me.lays_out(look, today, *id, b, !his_day(who), &mut o, &mut deed));
                    (who, ends == Ends::Goods)
                }).collect();
                (deed, waits)
            })
            .collect();
        for (d, waits) in deeds {
            self.enter_deed(None, d, tray);
            for (who, waits) in waits { if waits { self.would_build.entry(who).or_insert(look.day); } else { self.would_build.remove(&who); } }
        }
    }

    /// The streets of a town as he knows them, and the land round it. A council builds in its own streets alone.
    fn places(&self, look: &Look, today: &Today, town: TownId, o: &Ordered, lanes: bool) -> Vec<Place> {
        let t = &self.towns[town];
        let least = streets::least_front(t);
        let mut out = Vec::new();
        for s in t.streets.iter().copied().filter(|s| self.streets.get(*s).and_then(|a| a.as_ref()).is_some_and(|a| a.village.is_none())) {
            let Some(ground) = streets::from_afar(self, look, today, s, o) else { continue };
            if ground.free_m >= least || !streets::walls(look, s).is_empty() { out.push(Place { at: At::Street(s), ground, seen: false, brings: 0.0 }); }
            // Only a street that is built up sends out another.
            if ground.free_m < least * 2.0 { out.extend(self.another(look, today, s)); }
        }
        if lanes { out.push(Place { at: At::OutThere, ground: streets::out_there(look, today, town, t), seen: true, brings: 0.0 }); }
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
                if let Some(p) = he.best(o, &ground, rent, streets::walls(look, s), elsewhere) {
                    streets::orders(look, town, s, &he.who, &ground, rent, &p, deed);
                    *o.m2.entry(s).or_default() += p.count as f64 * p.home.plot_m2 as f64;
                    return Some(p);
                }
                if ground.free_m >= streets::least_front(t) * 2.0 { return None; }
                let ground = streets::at_its_end(look, town, s, streets::beyond(self, look, today, s)?)?;
                let p = he.best(o, &ground, rent, &[], elsewhere)?;
                streets::onward(self, look, s, he, &ground, rent, p, luck.why("a new street"), o, deed)
            }
            AskedAt::OutThere(tract, near_m, hands) => {
                let why = Said::new("towns.build.near_the_fields").with(Arg::Number(near_m / 1000.0, Unit::Kilometres));
                let ways = vec![luck.why("which way it runs").between(0.0, maths::TAU)];
                streets::row_out_there(look, today, town, t, he, o, &Row { at: tract.middle, ways, near_m, hands, walk: 0.0, why }, elsewhere, luck, deed)
            }
        }
    }

    /// One purse, on its day, or `again` on a market day after it.
    fn lays_out(&self, look: &Look, today: &Today, town: TownId, who: Builder, again: bool, o: &mut Ordered, deed: &mut Deed) -> Ends {
        let t = &self.towns[town];
        let luck = look.luck(today::key_of_party(look, who.who), "what houses would bring him");
        let rents = [false, true].map(|lane| streets::rent_of_a_room(look, today, town, t, lane));
        let mut he = Reckons::of(look, today, town, t, who);
        // What a room lets for once he has let one more house, by kind, in the streets and in the lanes, and whether he could have all that goes into it. It changes with whatever he orders.
        let first = |he: &Reckons, o: &Ordered| [false, true].map(|lane| rents[lane as usize].map_or(Vec::new(), |r| he.first_rooms(o, lane, r)));
        let mut rooms = first(&he, o);
        // On most market days there is nothing for him, and he need not think of places.
        let half_built = || look.board.half_built.iter().any(|w| t.streets.binary_search(&w.street).is_ok());
        if again && rooms.iter().flatten().all(|r| !r.1) && !half_built() { return Ends::Goods; }
        let mut places = self.places(look, today, town, o, !matches!(who.who, Party::Council(_) | Party::State));
        let full_m = streets::least_front(t) * 2.0;
        let walls = |at: At| if let At::Street(s) = at { streets::walls(look, s) } else { &[] };
        let old: Vec<OldWalls> = self.old_walls(look, town).into_iter().filter(|w| !deed.walls.contains(&w.works)).collect();
        places.extend(old.iter().enumerate().map(|(n, w)| Place { at: At::Walls(n), ground: w.ground, seen: true, brings: 0.0 }));
        // How many he has heard out, and how many of them since he last built where one of them asked him to.
        let (mut heard, mut in_vain) = (0, 0);
        let mut ends = Ends::Coin;
        let mut anew = true;
        while he.who.spare > 1.0 {
            if std::mem::take(&mut anew) {
                rooms = first(&he, o);
                for p in &mut places {
                    p.brings = match p.at {
                        At::Walls(n) => rents[0].and_then(|r| he.flats(o, &old[n], r)).map_or(0.0, |p| p.brings),
                        at => he.brings(o, &rooms[p.ground.lane as usize], &p.ground, walls(at)),
                    };
                }
            }
            let better = |a: &usize, b: &usize| places[*a].brings.total_cmp(&places[*b].brings).then(b.cmp(a));
            let Some(n) = (0..places.len()).filter(|i| places[*i].brings > 1.0).max_by(better) else {
                // Would he have built, if he could have everything?
                let any = rooms.each_ref().map(|r| r.iter().map(|x| (x.0, true)).collect::<Vec<_>>());
                ends = if places.iter().filter(|p| !matches!(p.at, At::Walls(_))).any(|p| he.brings(o, &any[p.ground.lane as usize], &p.ground, &[]) > 1.0) { Ends::Goods } else { Ends::Pays };
                break;
            };
            let (at, ground) = (places[n].at, places[n].ground);
            // He goes there before he orders anything: a yard may have taken the corner, and the ground may lean.
            if !places[n].seen {
                let there = match at {
                    At::Street(s) => streets::plots(self, look, today, s, o),
                    At::From(s) => streets::at_its_end(look, town, s, ground),
                    At::OutThere | At::Walls(_) => None,
                };
                let Some(there) = there else { places.swap_remove(n); continue };
                places[n] = Place { at, brings: he.brings(o, &rooms[0], &there, walls(at)), ground: there, seen: true };
                if let At::Street(s) = at && ground.free_m >= full_m && there.free_m < full_m {
                    places.extend(self.another(look, today, s).map(|p| Place { brings: he.brings(o, &rooms[0], &p.ground, &[]), ..p }));
                }
                continue;
            }
            // What a pound would bring him in a room of the other kind. As long as it brings more here he builds here.
            let elsewhere = places.iter().filter(|p| p.ground.lane != ground.lane).map(|p| p.brings).fold(1.0, f64::max);
            let rent = rents[ground.lane as usize].unwrap_or(0.0);
            let done = match at {
                At::Street(s) => he.best(o, &ground, rent, walls(at), elsewhere).inspect(|p| streets::orders(look, town, s, &he.who, &ground, rent, p, deed)),
                At::From(s) => he.best(o, &ground, rent, &[], elsewhere).and_then(|p| streets::onward(self, look, s, &he, &ground, rent, p, luck.why("a new street").nth(s.0 as i64), o, deed)),
                At::Walls(n) => he.flats(o, &old[n], rent).inspect(|p| { buys_walls(look, town, &he.who, &old[n], rent, p, deed); he.who.spare -= old[n].asked; }),
                At::OutThere if in_vain >= HEARS_OUT => None,
                At::OutThere => {
                    heard += 1;
                    self.out_there(look, today, town, &he, elsewhere, luck.why("who asks him for rooms").nth(heard), o, deed)
                }
            };
            let Some(p) = done else {
                // Nothing pays there after all, or no line can be found for a street. Out on the land somebody else may ask him.
                if at == At::OutThere && in_vain < HEARS_OUT { in_vain += 1; } else { places.swap_remove(n); }
                continue;
            };
            he.who.spare -= p.outlay * he.who.own_share;
            o.takes(look, town, ground.lane, &p, deed);
            match at {
                At::Street(s) => {
                    *o.m2.entry(s).or_default() += p.count as f64 * p.home.plot_m2 as f64;
                    let free_m = ground.free_m - p.count as f64 * p.home.front_m();
                    places[n].ground.free_m = free_m;
                    if ground.free_m >= full_m && free_m < full_m { places.extend(self.another(look, today, s)); }
                }
                // One new street from each is enough for a day.
                At::From(_) | At::Walls(_) => { places.swap_remove(n); }
                At::OutThere => in_vain = 0,
            }
            anew = true;
        }
        ends
    }

    /// Another street from one that is built up.
    fn another(&self, look: &Look, today: &Today, s: StreetId) -> Option<Place> { streets::beyond(self, look, today, s).map(|ground| Place { at: At::From(s), ground, seen: false, brings: 0.0 }) }
}
