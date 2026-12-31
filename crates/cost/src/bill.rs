//! Whatever is built where it stands: part by part, each of the thing that serves, is known
//! here and is cheapest to own (design page 8, "One bill for everything").
//!
//! Cheapest to own is not cheapest to buy. A wooden pier costs a third of a brick one and is
//! gone in a sixth of the time. Whoever builds asks what a part comes to for each year that it
//! stands, at the patience they have, so a town that borrows at five in a hundred builds of
//! stone where a contractor at ten takes timber.
//!
//! A part grows with size as it must: what holds or makes grows in step, a wall by the
//! two thirds, an edge by the third, and a gate not at all. So a large furnace is cheaper
//! for each tonne than a small one, ten cottages cost ten times one, and nothing here
//! says that being large is good.

use crate::given::{MONTH, PIERS_GROW, SHAFT_SHARE};
use crate::hands::Crew;
use crate::packed::{Part, Way};
use crate::sum::{NEVER, Patience, Size, Sum, gather};
use crate::town::{Shelf, Town};
use crate::{Bill, Hired};
use base::*;
use facts::{Build, BuildKind, GroundKind};

/// What a build of size 1 costs here, and of what, for somebody who is so patient.
#[derive(Clone, Debug)]
pub(crate) struct Raised {
    pub parts: Box<[Stood]>,
    /// What some of the parts would rather be of, if anybody here made it or brought it, and how
    /// many times what it costs to make that would still be no dearer than what they are of.
    pub rather: Box<[(Stood, f64)]>,
    /// Pounds for putting the parts together, which has to be done again when the longest
    /// lived of them is worn out.
    pub labour: f64,
    pub longest: f64,
}

/// A part made in one way.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Stood {
    /// Which part of the build it is.
    n: u32,
    pub coin: f64,
    pub part: Part,
    pub way: Way,
}

/// Every way to make each part of a build that somebody might choose: none is dearer than
/// another and sooner gone as well.
#[derive(Clone, Debug)]
pub(crate) struct Choices {
    /// By part, and within a part from the cheapest to the longest lived.
    ways: Box<[Stood]>,
    /// The same of a stuff that nobody here has for sale and nobody could soon bring or make.
    dreams: Box<[Stood]>,
    labour: f64,
}

/// None where some part cannot be had in any way that is known.
///
/// `soon` says which goods can be laid hands on within a season. A way that asks for others counts
/// only where a part can be made in no other way: then the thing is ordered and waited for. A
/// roof that could be of slate is not planned in a stuff that nobody makes, however little that
/// would cost if somebody did. But the builders say that they would rather have it (`Bill::rather`),
/// and that is how somebody comes to make it.
pub(crate) fn choices<S: Shelf>(shelf: &S, hour: impl Fn(u32) -> f64, town: &Town, build: BuildId, soon: Option<&dyn Fn(GoodId) -> bool>) -> Option<Choices> {
    let packed = town.packed;
    let built = packed.builds.get(build.index())?;
    // To raise things to their place, by an engine that others hire on other days.
    let lifting = town.wheels().map_or(NEVER, |w| w.cost.total());
    let mut ways: Vec<Stood> = Vec::new();
    let mut dreams: Vec<Stood> = Vec::new();
    for (n, part) in built.parts.of(&packed.parts).iter().enumerate() {
        let first = ways.len();
        let mut later: Vec<Stood> = Vec::new();
        for way in part.ways.of(&packed.ways) {
            if !town.knows(way.knows.of(&packed.ideas)) {
                continue;
            }
            let goods: f64 = way.goods.of(&packed.pairs).iter().map(|(g, n)| n * shelf.had(*g).each).sum();
            let hours: f64 = way.work.of(&packed.work).iter().map(|w| w.hours * hour(w.kind)).sum();
            let coin = goods + hours + if way.kwh > 0.0 { way.kwh * lifting } else { 0.0 };
            if coin.is_finite() {
                let there = soon.is_none_or(|soon| way.goods.of(&packed.pairs).iter().all(|(g, _)| soon(*g)));
                (if there { &mut ways } else { &mut later }).push(Stood { n: n as u32, coin, part: *part, way: *way });
            }
        }
        if ways.len() == first { ways.append(&mut later); }
        worth_choosing(&mut ways, first);
        let begins = dreams.len();
        dreams.append(&mut later);
        worth_choosing(&mut dreams, begins);
        if ways.len() == first {
            return None;
        }
    }
    let labour = built.labour.of(&packed.work).iter().map(|w| w.hours * hour(w.kind)).sum();
    Some(Choices { ways: ways.into_boxed_slice(), dreams: dreams.into_boxed_slice(), labour })
}

/// Of the ways of one part, from `first` on, those that somebody might choose: a dearer one is worth
/// thinking about only if it lasts longer.
fn worth_choosing(ways: &mut Vec<Stood>, first: usize) {
    ways[first..].sort_by(|a, b| a.coin.total_cmp(&b.coin).then(b.way.years.total_cmp(&a.way.years)));
    let (mut kept, mut lasts) = (first, 0.0);
    for i in first..ways.len() {
        if ways[i].way.years > lasts {
            lasts = ways[i].way.years;
            ways[kept] = ways[i];
            kept += 1;
        }
    }
    ways.truncate(kept);
}

impl Choices {
    /// What somebody of this patience builds of: of each part what comes to least for a year.
    pub fn by(&self, patience: &Patience) -> Raised {
        let a_year = |one: &Stood| one.coin * patience.a_year(one.way.years);
        let mut parts: Vec<Stood> = Vec::new();
        for ways in self.ways.chunk_by(|a, b| a.n == b.n) {
            let mut best = ways[0];
            if ways.len() > 1 {
                let mut least = NEVER;
                for one in ways {
                    if a_year(one) < least {
                        (least, best) = (a_year(one), *one);
                    }
                }
            }
            parts.push(best);
        }
        let better = |ways: &[Stood]| {
            let best = ways.iter().min_by(|a, b| a_year(a).total_cmp(&a_year(b)))?;
            let has = parts.iter().find(|p| p.n == best.n)?;
            (a_year(best) < a_year(has)).then(|| (*best, a_year(has) / a_year(best).max(1e-9)))
        };
        let rather: Vec<(Stood, f64)> = self.dreams.chunk_by(|a, b| a.n == b.n).filter_map(better).collect();
        let longest = parts.iter().map(|p| p.way.years).fold(1.0, f64::max);
        Raised { parts: parts.into_boxed_slice(), rather: rather.into_boxed_slice(), labour: self.labour, longest }
    }
}

impl Raised {
    /// Putting together grows as that does which is put together.
    fn labour_grows(&self, size: &Size) -> f64 {
        let (one, grown) = self.parts.iter().fold((0.0, 0.0), |(a, b), p| (a + p.coin, b + p.coin * size.at(p.part.grows)));
        if one > 0.0 { grown / one } else { size.one }
    }

    /// Pounds to build it so large.
    pub fn coin(&self, size: &Size) -> f64 {
        let parts: f64 = self.parts.iter().map(|p| p.coin * size.at(p.part.grows)).sum();
        parts + self.labour * self.labour_grows(size)
    }

    /// Of [`Raised::coin`] for size 1, what carries the rest.
    pub fn piers(&self) -> f64 {
        self.parts.iter().filter(|p| p.part.pier).map(|p| p.coin).sum()
    }

    /// What it has to bring back every year: its wear, and the waiting for whoever is so
    /// patient. Half the money lies idle for as long as the building takes.
    pub fn a_year(&self, size: &Size, patience: &Patience, months: f64) -> (f64, f64) {
        let idle = 0.5 * patience.rate * months / 12.0;
        let (mut wear, mut waiting) = (0.0, 0.0);
        let mut add = |coin: f64, years: f64| {
            wear += coin / years;
            waiting += coin * patience.waits(years) + coin * idle * patience.a_year(years);
        };
        for p in self.parts.iter() {
            add(p.coin * size.at(p.part.grows), p.way.years);
        }
        add(self.labour * self.labour_grows(size), self.longest);
        (wear, waiting)
    }

    /// How much of it is worn out after so many years, by what each part cost.
    pub fn worn(&self, years: f64) -> f64 {
        let (mut all, mut gone) = (self.labour, self.labour * (years / self.longest).clamp(0.0, 1.0));
        for p in self.parts.iter() {
            all += p.coin;
            // Its owner put in a new one whenever the old one was done, so a part that
            // lasts less long than the walls is on average half worn.
            let worn = if years > p.way.years { 0.5 } else { years / p.way.years };
            gone += p.coin * worn.clamp(0.0, 1.0);
        }
        if all > 0.0 { gone / all } else { 0.0 }
    }
}

/// Hands to mind a plant grow by the two thirds, as its walls do: one person minds a large
/// vat as easily as a small one. A metre of track, a house or a hectare of drains is only
/// so many more of the same.
pub(crate) fn crew_grows(kind: BuildKind, size: &Size) -> f64 {
    match kind {
        BuildKind::Plant | BuildKind::Mine | BuildKind::Shop | BuildKind::Office | BuildKind::Public => size.skin,
        BuildKind::Home | BuildKind::Farm | BuildKind::WayPiece | BuildKind::Water | BuildKind::Net => size.one,
    }
}

/// Square metres of floor and of yard. A furnace that holds eight times as much stands on
/// four times the ground; ten houses stand on ten plots.
pub(crate) fn stands_on(build: &Build, size: &Size) -> [f64; 2] {
    let grows = match build.kind {
        BuildKind::Plant | BuildKind::Mine => size.skin,
        _ => size.one,
    };
    [build.floor_m2 * grows, build.yard_m2 * grows]
}

/// On what kind of ground a build looks for its place.
pub(crate) fn ground_for(kind: BuildKind) -> GroundKind {
    match kind {
        BuildKind::Plant | BuildKind::Mine | BuildKind::Water => GroundKind::Works,
        BuildKind::Home | BuildKind::Shop | BuildKind::Office | BuildKind::Public => GroundKind::Town,
        BuildKind::Farm | BuildKind::WayPiece | BuildKind::Net => GroundKind::Farm,
    }
}

/// Goods and hours thrown together, to be priced at the end.
#[derive(Clone, Debug, Default)]
pub(crate) struct Heap {
    pub goods: Vec<(GoodId, f64)>,
    pub work: Vec<(u32, f64)>,
    /// Kilowatt hours to raise it all to its place.
    pub kwh: f64,
}

impl Heap {
    pub fn good(&mut self, good: GoodId, much: f64) {
        self.goods.push((good, much));
    }

    pub fn hours(&mut self, town: &Town, trade: Option<TradeId>, task: facts::Task, hours: f64) {
        if let Some(trade) = trade.filter(|_| hours > 0.0) {
            self.work.push((town.packed.general(trade, task), hours));
        }
    }

    /// Hours of digging, carting and laying earth.
    pub fn earth(&mut self, town: &Town, hours: f64) {
        if let Some(kind) = town.packed.earth.filter(|_| hours > 0.0) {
            self.work.push((kind, hours));
        }
    }

    /// What it comes to. What the machines of the builders use up is on the list with the
    /// rest: a small part of a steam shovel, and its coal. Which of it is hired is told
    /// apart.
    pub fn settle(mut self, town: &Town) -> Option<Bill> {
        gather(&mut self.goods);
        self.work.sort_by_key(|w| w.0);
        self.work.dedup_by(|later, first| {
            let same = later.0 == first.0;
            if same {
                first.1 += later.1;
            }
            same
        });
        let mut sum = Sum::default();
        for (good, much) in &self.goods {
            let had = town.had(*good);
            if !had.can() {
                return None;
            }
            sum.goods += much * (had.each - had.way);
            sum.carriage += much * had.way;
        }
        let by = town.reckon(town.waiting);
        let mut crew = Crew::set(&by, &self.work, f64::INFINITY, town.wheels());
        sum += crew.cost;
        if self.kwh > 0.0 {
            sum += town.wheels()?.cost.times(self.kwh);
        }
        let kwh = self.kwh + crew.kwh;
        if let Some(wheels) = town.wheels().filter(|_| kwh > 0.0) {
            wheels.takes(&by, kwh, &mut crew.goods, &mut crew.hands, Some(&mut crew.hired), None);
        }
        crew.goods.append(&mut self.goods);
        crew.put_in_order();
        gather_hired(&mut crew.hired);
        Some(Bill { goods: crew.goods, hired: crew.hired, hours: crew.hands, coin: sum.total(), parts: sum.parts(), ..Bill::default() })
    }
}

/// One line for each machine and whom it spares.
pub(crate) fn gather_hired(list: &mut Vec<Hired>) {
    list.sort_by_key(|h| (h.machine, h.instead.0));
    list.dedup_by(|later, first| {
        let same = (later.machine, later.instead.0) == (first.machine, first.instead.0);
        if same {
            first.worn += later.worn;
            first.coin += later.coin;
            first.instead.1 += later.instead.1;
        }
        same
    });
}

/// So large a build for somebody so patient, with its piers so many times what they are at
/// the height it was written for.
pub(crate) fn bill(town: &Town, id: BuildId, size: f64, piers: f64, patience: &Patience) -> Option<Bill> {
    let packed = town.packed;
    let build = town.facts().builds.get(id)?;
    let built = &packed.builds[id.index()];
    if !town.knows(built.knows.of(&packed.ideas)) {
        return None;
    }
    let own;
    let raised = if patience.rate == town.waiting.rate {
        town.raised(id)?
    } else {
        own = town.raised_by(id, patience)?;
        &own
    };
    let size = Size::new(size);
    let mut heap = Heap::default();
    let mut made_of = Vec::with_capacity(raised.parts.len());
    let mut upkeep = 0.0;
    for (stood, part) in raised.parts.iter().zip(&build.parts) {
        let much = size.at(stood.part.grows) * if stood.part.pier { piers } else { 1.0 };
        heap.goods.extend(stood.way.goods.of(&packed.pairs).iter().map(|(g, n)| (*g, n * much)));
        heap.work.extend(stood.way.work.of(&packed.work).iter().map(|w| (w.kind, w.hours * much)));
        heap.kwh += stood.way.kwh * much;
        upkeep += stood.coin * much / stood.way.years;
        made_of.push((part.name.clone(), stood.way.material));
    }
    let labour = raised.labour_grows(&size);
    heap.work.extend(built.labour.of(&packed.work).iter().map(|w| (w.kind, w.hours * labour)));

    // Who minds a mill is paid by whoever runs it. Who minds a road, a lock or a school is
    // part of keeping it up.
    let mut minding = 0.0;
    if !matches!(build.kind, BuildKind::Plant | BuildKind::Mine | BuildKind::Shop | BuildKind::Office | BuildKind::Farm) {
        let grows = crew_grows(build.kind, &size);
        let crew: Vec<(u32, f64)> = built.crew.of(&packed.work).iter().map(|w| (w.kind, w.hours * grows)).collect();
        minding = Crew::set(&town.reckon(town.waiting), &crew, 1.0, town.wheels()).cost.total();
    }

    let mut bill = heap.settle(town)?;
    // Twice as long, wide and high takes twice as long to finish: more hands find room.
    bill.months = build.months * size.edge;
    bill.upkeep = ByYear::of(upkeep + minding);
    bill.minding = ByYear::of(minding);
    bill.made_of = made_of;
    bill.rather = raised.rather.iter().flat_map(|(stood, worth)| {
        let much = size.at(stood.part.grows) * if stood.part.pier { piers } else { 1.0 };
        stood.way.goods.of(&packed.pairs).iter().filter(|(g, _)| !town.soon(*g)).map(move |(g, n)| (*g, n * much, town.had(*g).each * worth))
    }).collect();
    Some(bill)
}

/// A shaft that goes deeper than the one its build was written for: the more of its lining, of the
/// hands that sank it, and of the months.
pub(crate) fn shaft(town: &Town, id: BuildId, size: f64, deep_m: f64) -> Option<Bill> {
    let packed = town.packed;
    let build = town.facts().builds.get(id)?;
    let Some(mine) = build.mine.filter(|m| m.worked == facts::Worked::Shaft && m.deep_m > 0.0 && deep_m > m.deep_m) else { return Some(Bill::default()) };
    let raised = town.raised(id)?;
    let built = &packed.builds[id.index()];
    let size = Size::new(size);
    let more = (deep_m / mine.deep_m - 1.0) * town.look.given(&SHAFT_SHARE);
    let mut heap = Heap::default();
    // The shafts and roadways are written first, as walls are.
    if let Some(stood) = raised.parts.first() {
        let much = size.at(stood.part.grows) * more;
        heap.goods.extend(stood.way.goods.of(&packed.pairs).iter().map(|(g, n)| (*g, n * much)));
        heap.work.extend(stood.way.work.of(&packed.work).iter().map(|w| (w.kind, w.hours * much)));
        heap.kwh += stood.way.kwh * much;
    }
    // A mine twice as large has not twice as many shafts, but wider ones.
    heap.work.extend(built.labour.of(&packed.work).iter().map(|w| (w.kind, w.hours * more * size.edge)));
    let mut bill = heap.settle(town)?;
    // One goes down after the other, however many hands there are.
    bill.months = build.months * more;
    Some(bill)
}

// ---------------------------------------------------------------- by height

/// What a metre of something costs at any height, read between those it is written for.
#[derive(Clone, Debug, Default)]
pub(crate) struct Ladder {
    rungs: Vec<Rung>,
    /// The power of its height by which a pier grows.
    grow: f64,
}

#[derive(Clone, Copy, Debug)]
struct Rung {
    high: f64,
    build: BuildId,
    rest: f64,
    piers: f64,
}

/// Which rungs a height lies between, and what each counts for.
enum Between {
    One { rung: Rung, piers: f64 },
    Two { low: Rung, up: Rung, t: f64 },
}

impl Ladder {
    pub fn of(town: &Town, id: BuildId) -> Ladder {
        let grow = town.look.given(&PIERS_GROW);
        let Some(built) = town.packed.builds.get(id.index()) else { return Ladder { rungs: Vec::new(), grow } };
        let known = |b: BuildId| town.knows(town.packed.builds[b.index()].knows.of(&town.packed.ideas));
        let rungs = built.rungs.iter().filter(|r| known(r.1)).filter_map(|(high, build)| {
            let raised = town.raised(*build)?;
            let piers = raised.piers();
            Some(Rung { high: *high, build: *build, rest: raised.coin(&Size::new(1.0)) - piers, piers })
        });
        Ladder { rungs: rungs.collect(), grow }
    }

    /// The foot of a pier carries the rest of it, so beyond what is written the piers grow
    /// by themselves, and there is always a price. It is only that nobody pays it.
    fn find(&self, high: f64) -> Option<Between> {
        let high = high.max(0.0);
        let grown = |r: &Rung| maths::pow(high / r.high, self.grow);
        let (first, last) = (self.rungs.first()?, self.rungs.last()?);
        if high <= first.high || high >= last.high {
            let rung = if high <= first.high { first } else { last };
            return Some(Between::One { rung: *rung, piers: if rung.piers > 0.0 { grown(rung) } else { 1.0 } });
        }
        let at = self.rungs.iter().position(|r| r.high > high)?.max(1);
        let (low, up) = (self.rungs[at - 1], self.rungs[at]);
        Some(Between::Two { low, up, t: (high - low.high) / (up.high - low.high) })
    }

    /// Pounds for a metre.
    pub fn at(&self, high: f64) -> f64 {
        match self.find(high) {
            None => NEVER,
            Some(Between::One { rung, piers }) => rung.rest + rung.piers * piers,
            Some(Between::Two { low, up, t }) => maths::lerp(low.rest + low.piers, up.rest + up.piers, t),
        }
    }

    pub fn bill(&self, high: f64, metres: f64, town: &Town) -> Option<Bill> {
        match self.find(high)? {
            Between::One { rung, piers } => bill(town, rung.build, metres, piers, &town.waiting),
            Between::Two { low, up, t } => {
                let mut both = bill(town, low.build, metres, 1.0, &town.waiting)?.times(1.0 - t);
                let other = bill(town, up.build, metres, 1.0, &town.waiting)?.times(t);
                let months = maths::lerp(both.months, other.months, t);
                both.add(&other);
                both.months = months;
                Some(both)
            }
        }
    }
}

/// Months for so many hours of work where so many pairs of hands find room.
pub(crate) fn months(town: &Town, hours: f64, hands: f64) -> f64 {
    hours / (hands.max(1.0) * town.look.given(&MONTH).max(1.0))
}
