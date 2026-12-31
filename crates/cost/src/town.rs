//! One town as whoever reckons there sees it: what is sold and at what, what an hour is
//! paid, what is known, and what can be fetched from elsewhere.

use crate::bill::{Choices, Raised, choices};
use crate::given::*;
use crate::hands::hired;
use crate::packed::Packed;
use crate::page::{self, Page, Slots};
use crate::power::{Wheels, wheels};
use crate::run::Practice;
use crate::sum::{Had, NEVER, Patience};
use base::*;
use board::{CostLine, Known, Look, WareLine};
use facts::{BuildKind, Catalogue, GroundKind, Task, Travels, Ware};
use std::sync::OnceLock;
use ways::RoutesFrom;

/// Where goods are had from. A town as it stands is one. A town whose costs are just being
/// worked out from the ground up is another.
pub(crate) trait Shelf {
    fn had(&self, good: GoodId) -> Had;
}

/// Somebody who does a sum: where, and how patient.
pub(crate) struct Reckon<'r> {
    pub town: &'r Town<'r>,
    pub patience: Patience,
    /// Ideas that the town knows and this one has not taken to.
    pub but: &'r [IdeaId],
    /// What they make. Nothing that turns or is handed about for that is fed with it: a power station has no current before
    /// it runs, and would wait for ever to be sold some.
    pub makes: Option<GoodId>,
    /// What this one has gone to market for week after week and come home without. He turns no wheel with it.
    pub lacks: &'r [GoodId],
    /// The engines that stand there already, and how large a part of those that it takes. What they cost is spent, and he goes on with them until another does the work
    /// for less than what they eat.
    pub has: &'r [(GoodId, f64)],
}

pub(crate) struct Town<'t> {
    pub look: Look<'t>,
    pub id: TownId,
    pub page: &'t Page,
    pub packed: &'t Packed,
    pub sheet: &'t Sheet,
    pub waiting: Patience,
    /// Hours of a year of work here ([`crate::year`]).
    pub year: f64,
    wares: &'t [WareLine],
    costs: &'t [CostLine],
    known: &'t [Known],
    routes: Option<&'t RoutesFrom>,
}

/// What follows from a town's lines on the board without anybody choosing.
pub(crate) struct Sheet {
    /// Pounds an hour, by trade. There is one for every trade ([`wage`]).
    pub wages: Vec<f64>,
    pub common: f64,
    /// What clerking is multiplied by.
    pub office: f64,
    /// By kind of work: the law keeps it for people, and no machine may take any of it.
    pub kept: Vec<bool>,
    /// By helper: hours of hands' work that it does in an hour of its own here. Nought where
    /// nobody knows it. Those who only just heard of it get less out of it for the same coal,
    /// the same minder and the same wear, so the first machines pay in few places, and in
    /// more as people learn.
    pub does: Vec<f64>,
    /// Pounds a square metre a year, in the order of `Ware::GROUNDS`.
    pub rents: [f64; 3],
    brought: Slots,
    dug: Slots,
    fetched: Slots,
    hired: Slots,
    fires: Slots,
    wheels: OnceLock<Option<Wheels>>,
    choices: Box<[OnceLock<Option<Box<Choices>>>]>,
    raised: Box<[OnceLock<Option<Box<Raised>>>]>,
    pub masonry: OnceLock<Option<MaterialId>>,
}

fn row<'a, R: Id, C: Id, T: Clone + Default>(table: &'a Cross<R, C, T>, at: R) -> &'a [T] {
    // A town founded today has no line on some pages until tomorrow.
    if (at.index() + 1) * table.columns() <= table.cells().len() { table.row(at) } else { &[] }
}

/// What each good costs to make in a town, as it was last reckoned.
pub(crate) fn costs<'a>(look: &Look<'a>, town: TownId) -> &'a [CostLine] {
    let board = look.board;
    row(&board.costs, town)
}

pub(crate) fn line<'a>(look: &Look<'a>, town: TownId, ware: WareId) -> Option<&'a WareLine> {
    let board = look.board;
    row(&board.wares, town).get(ware.index())
}

pub(crate) fn price(look: &Look, town: TownId, good: GoodId) -> Option<f64> {
    let line = line(look, town, look.facts.find.good_ware[good])?;
    line.price.and(line.going.or(line.price)).map(Price::to_f64)
}

/// Was a whole one of it sold in the last month ([`crate::a_whole_one`])?
fn by_the_load(look: &Look, good: GoodId, line: &WareLine) -> bool { line.sold.0.to_f64() >= crate::a_whole_one(look.facts, look.givens, good) }

/// The price of a thing of which a whole one was sold here in the last month: that is what it goes for, wherever else it is to be had.
pub(crate) fn in_earnest(look: &Look, town: TownId, good: GoodId) -> Option<f64> {
    let line = line(look, town, look.facts.find.good_ware[good])?;
    price(look, town, good).filter(|_| by_the_load(look, good, line))
}

/// Is what was paid here for an hour of a trade its wage? It is where at least one hand was taken on in the last month, or in the years that people remember.
pub(crate) fn hired_in_earnest(line: &WareLine, hand: f64) -> bool {
    // Before the first market everybody goes by the plan.
    line.sold.0.to_f64() >= hand || line.lately.to_f64() >= hand || line.price.is_some() && line.lately.is_none()
}

/// What an hour of a trade costs whoever wants a hand here, and None where the town itself cannot say.
///
/// First what it goes for, where a hand was taken on in the last month. Then what those ask who stand there and have found no work: they would come for that,
/// whatever the last one was paid who came. Where nobody stands there because all of them have work, what those were promised who have
/// come in the last years.
///
/// The last hours that a trade sold are no answer. For ninety-six years nobody opened a pit in a country with four thousand miners at their benches,
/// because three thousand boreholes of one summer had paid them forty times what a labourer has.
pub(crate) fn paid(look: &Look, town: TownId, hand: f64, trade: TradeId) -> Option<f64> {
    let line = line(look, town, look.facts.find.trade_ware[trade])?;
    let wage = if line.sold.0.to_f64() >= hand {
        line.going.or(line.price)
    } else if line.next.is_some() && left_over(line) >= hand {
        line.next
    } else if hired_in_earnest(line, hand) {
        line.slow.or(line.price)
    } else {
        None
    };
    wage.map(Price::to_f64).filter(|w| *w > 0.0)
}

/// The same in the nearest town, by the hours on the road, that can say. Those that
/// no road is known to come after all others, by how far they lie.
fn paid_nearby(look: &Look, town: TownId, page: &Page, trade: TradeId) -> Option<f64> {
    let towns = &look.board.towns;
    let here = towns.get(town)?.middle;
    let routes = look.board.routes.get(town);
    let far = |there: TownId| {
        let led = routes.and_then(|r| r.people.get(there)).and_then(|r| r.as_ref()).map(|r| r.hours as f64);
        led.map_or_else(|| (true, here.far(towns[there].middle)), |hours| (false, hours))
    };
    page.payers(look, trade)
        .iter()
        .filter(|p| p.0 != town)
        .map(|(there, wage)| (far(*there), *there, *wage))
        .min_by(|a, b| a.0.0.cmp(&b.0.0).then(a.0.1.total_cmp(&b.0.1)).then(a.1.cmp(&b.1)))
        .map(|nearest| nearest.2)
}

/// An hour of common work in a town: what whoever carries was last paid here, or in the
/// nearest town that has paid any, or else what the region's other wages tell.
fn common_work(look: &Look, town: TownId, page: &Page) -> f64 {
    let hauler = page.packed.usual[Task::Hauling as usize];
    let seen = hauler.and_then(|t| paid(look, town, page.hand, t).or_else(|| paid_nearby(look, town, page, t)));
    seen.unwrap_or_else(|| page.common(look)).max(1e-6)
}

/// An hour of a trade in a town, the one answer for everybody (`TREATIES.md`, 29): what a hand of it
/// goes for or would come for here ([`paid`]); or else in the nearest town by the road that can say; or else a
/// labourer's here, and what the years of learning are worth.
fn wage(look: &Look, town: TownId, page: &Page, common: f64, trade: TradeId) -> f64 {
    paid(look, town, page.hand, trade)
        .or_else(|| paid_nearby(look, town, page, trade))
        .unwrap_or_else(|| common * page.learnt[trade.index()])
}

/// Tonnes that a measure pays for on the road, by its weight or by the room it takes. None
/// for what is used where it is made, and for what only a pipe or a wire can bring.
pub(crate) fn paid_t(look: &Look, good: GoodId) -> Option<f64> {
    let g = &look.facts.goods[good];
    let t = g.weight_t.max(g.bulk_m3 / look.given(&CART_M3).max(0.1));
    match g.travels {
        Travels::Never | Travels::Pipe | Travels::Wire => None,
        Travels::Signal => Some(0.0),
        Travels::OnFoot => Some(g.weight_t * look.given(&ON_FOOT)),
        Travels::Loose | Travels::Sacks | Travels::Boxed | Travels::Tank => Some(t),
    }
}

impl Sheet {
    pub fn new(look: &Look, town: TownId, page: &Page) -> Sheet {
        let facts = look.facts;
        let common = common_work(look, town, page);
        let known = row(&look.board.known, town);
        let effects = &look.board.effects;
        let does = |h: &facts::Helper| {
            let skill = h.knows.iter().map(|i| known.get(i.index()).map_or(0.0, |k| k.skill as f64)).fold(1.0, f64::min);
            if skill > 0.0 { h.does_hours / Practice::of(look, skill).hours } else { 0.0 }
        };

        let ground = |kind| line(look, town, facts.ware(Ware::Ground(kind))).and_then(|l| l.going.or(l.price).or(l.slow)).map(Price::to_f64);
        let farm = ground(GroundKind::Farm).unwrap_or_else(|| {
            // What the fields round the town bring in. Nobody's land costs nothing.
            let middle = look.board.towns.get(town).and_then(|t| look.land.tract_at(t.middle));
            let rent = middle.and_then(|t| look.board.tracts.get(t)).map_or(0.0, |t| t.rent.to_f64().0);
            rent.max(0.0) / HECTARE_M2
        });
        let edge = look.board.towns.get(town).map(|t| t.ground[1].to_f64().0).filter(|p| *p > 0.0).unwrap_or(farm);
        let rents = Ware::GROUNDS.map(|kind| match kind {
            GroundKind::Farm => farm,
            GroundKind::Town | GroundKind::Works => ground(kind).unwrap_or(edge),
        });

        Sheet {
            wages: facts.trades.ids().map(|t| wage(look, town, page, common, t)).collect(),
            common,
            office: effects.times(Some(town), "office.hours", None),
            kept: page.packed.kinds.iter().map(|k| effects.keeps(town, &facts.trades[k.trade].name, Some(k.task))).collect(),
            does: facts.helpers.iter().map(does).collect(),
            rents,
            brought: Slots::new(facts.goods.len()),
            dug: Slots::new(facts.goods.len()),
            fetched: Slots::new(facts.goods.len()),
            hired: Slots::new(page.packed.kinds.len()),
            fires: Slots::new(facts.goods.len()),
            wheels: OnceLock::new(),
            choices: (0..facts.builds.len()).map(|_| OnceLock::new()).collect(),
            raised: (0..facts.builds.len()).map(|_| OnceLock::new()).collect(),
            masonry: OnceLock::new(),
        }
    }
}

pub(crate) const HECTARE_M2: f64 = 10_000.0;

/// The figures of a month hold some four markets, and whoever got nothing or sold nothing stands at each of
/// them again. So much of such a figure is what one market saw.
pub const ONE_MARKET: f64 = rate::WEEK / rate::MONTH;
/// What those want who would have paid the price of the day at the last market and went home without.
fn in_line(l: &WareLine) -> f64 { l.bare.to_f64().0 * ONE_MARKET }
/// What was brought to it and found no buyer.
pub fn left_over(l: &WareLine) -> f64 { (l.offered.to_f64() - l.sold.to_f64()).at_least_none().0 * ONE_MARKET }
/// Would the cheapest of that go for so many pounds? All that can be had at any price counts as offered (`TREATIES.md`, *What a price says, and who sells*), the horse among
/// it that a carter parts with for ten times what one costs.
fn goes_for(l: &WareLine, pounds: f64) -> bool { l.next.is_none_or(|p| p.to_f64() <= pounds) }

/// Does a sum in a town.
pub(crate) fn with<R>(look: &Look, town: TownId, sum: impl FnOnce(&Town) -> R) -> R {
    let page = page::of(look);
    sum(&Town::new(look, town, &page))
}

impl<'t> Town<'t> {
    pub fn new(look: &Look<'t>, id: TownId, page: &'t Page) -> Town<'t> {
        let board = look.board;
        Town {
            look: *look,
            id,
            page,
            packed: &page.packed,
            sheet: page.sheet(look, id),
            waiting: Patience::new(look.given(&WAITING)),
            year: crate::year_hours(look, id).0,
            wares: row(&board.wares, id),
            costs: row(&board.costs, id),
            known: row(&board.known, id),
            routes: board.routes.get(id).map(|r| &**r),
        }
    }

    pub fn facts(&self) -> &'t Catalogue {
        self.look.facts
    }

    pub fn reckon(&self, patience: Patience) -> Reckon<'_> {
        Reckon { town: self, patience, but: &[], makes: None, lacks: &[], has: &[] }
    }

    /// For somebody who does without some of what is known here.
    pub fn reckon_but<'r>(&'r self, patience: Patience, but: &'r [IdeaId]) -> Reckon<'r> {
        Reckon { town: self, patience, but, makes: None, lacks: &[], has: &[] }
    }

    // ------------------------------------------------------------ people and ideas

    pub fn wage(&self, trade: TradeId) -> f64 {
        self.sheet.wages[trade.index()]
    }

    pub fn knows(&self, ideas: &[IdeaId]) -> bool {
        ideas.iter().all(|i| self.skill_in(*i) > 0.0)
    }

    pub fn skill_in(&self, idea: IdeaId) -> f64 {
        self.known.get(idea.index()).map_or(0.0, |k| k.skill as f64)
    }

    /// How well a thing is done here that asks for some ideas: as well as the least well
    /// known of them. What needs no idea has been done for ever.
    pub fn skill(&self, ideas: &[IdeaId]) -> f64 {
        ideas.iter().map(|i| self.skill_in(*i)).fold(1.0, f64::min).clamp(0.0, 1.0)
    }

    // ------------------------------------------------------------ goods

    /// What a measure goes for these weeks ([`WareLine::going`]), and not what the last one was
    /// sold at, however few there were. None: nobody sells it here.
    pub fn price(&self, good: GoodId) -> Option<f64> {
        let line = self.wares.get(self.facts().find.good_ware[good].index())?;
        line.price.and(line.going.or(line.price)).map(Price::to_f64)
    }

    /// What it is usually sold for here, if it only happens to be sold out: somebody sold some
    /// within the last month, and nobody had any on the last market day. Without this
    /// a sum would jump to the cost by hand and back whenever a shelf was empty for a week.
    pub fn lately(&self, good: GoodId) -> Option<f64> {
        let line = self.wares.get(self.facts().find.good_ware[good].index())?;
        if line.price.is_none() && line.sold.is_some() { line.going.or(line.slow).map(Price::to_f64) } else { None }
    }

    /// What it has gone for here in the last years, on the mean of what was sold. Nought where nobody ever sold any.
    pub fn for_years(&self, good: GoodId) -> f64 {
        self.wares.get(self.facts().find.good_ware[good].index()).and_then(|l| l.slow).map_or(0.0, Price::to_f64)
    }

    /// What whoever has to buy it reckons with where nobody sells any this week, when making it here costs so much. The land and the water give only
    /// so much of a thing, and what the keeping of a sheep comes to on the best of the grass buys nobody her wool: there it is what it has gone for
    /// in the last years. A week without a fleece on the market had put wool at 1.4 pounds a tonne where it went for 108, and
    /// spinning mills were founded by that.
    pub fn as_ever(&self, good: GoodId, own: f64) -> f64 {
        let find = &self.facts().find;
        let of_the_land = find.raw[good] && find.made_by[good].iter().all(|r| self.facts().recipes[*r].digs.is_none());
        if of_the_land { own.max(self.for_years(good)) } else { own }
    }

    /// What somebody asks for it who found no buyer on the last market day: it can be had for
    /// that. Without this wheat that nobody bought for a week would look as dear to a miller as
    /// it is to grow, though it stood before his door for a tenth of that, and he would never
    /// buy it again.
    pub fn offered(&self, good: GoodId) -> Option<f64> {
        let line = self.wares.get(self.facts().find.good_ware[good].index())?;
        if line.price.is_none() { line.next.map(Price::to_f64) } else { None }
    }

    /// The page of costs as it stands on the board.
    pub fn last_week(&self) -> &'t [CostLine] { self.costs }

    /// What it costs to make here, as the board had it this week.
    pub fn own(&self, good: GoodId) -> f64 {
        self.costs.get(good.index()).and_then(|c| c.cost).map_or(NEVER, Price::to_f64)
    }

    pub fn hours_in(&self, good: GoodId) -> f64 {
        self.costs.get(good.index()).map_or(0.0, |c| c.hours as f64)
    }

    /// Its cheapest price in another town, and the way from there.
    pub fn brought(&self, good: GoodId) -> Had {
        let (each, way) = self.sheet.brought.get(good.index(), || {
            let mut best = Had::NEVER;
            self.elsewhere(good, |price, way, _| {
                if price + way < best.each {
                    best = Had { each: price + way, way };
                }
            });
            (best.each, best.way)
        });
        Had { each, way }
    }

    /// What it goes for here; and where less than a whole one of it was sold in a month, what it costs to send for it, if that is
    /// less. What the last crumb of a thing went for says what somebody gave who could not wait. Whoever reckons what a way, a wall or a year of work
    /// costs has one brought from where they have some. By a price that a hundredth of a horse had fetched, every
    /// carrier of a country once reckoned what a kilometre costs.
    pub fn or_brought(&self, good: GoodId, price: f64) -> Had {
        let whole = self.wares.get(self.facts().find.good_ware[good].index()).is_none_or(|l| by_the_load(&self.look, good, l));
        if whole { return Had::here(price); }
        let brought = self.brought(good);
        if brought.each < price { brought } else { Had::here(price) }
    }

    /// An ore that is known of under another town within reach, where nobody has begun to dig it for
    /// sale: what a measure would cost there, and the way from there. Whoever wants it can open the
    /// pit, or have it opened (`works::prospect`). Without this a thing that takes two ores from
    /// under two towns had no cost in either, and nobody could ever begin it.
    ///
    /// It is a cost and no offer: nobody can send for it tomorrow ([`Town::soon`]).
    pub fn dug_elsewhere(&self, good: GoodId) -> Had {
        let (each, way) = self.sheet.dug.get(good.index(), || {
            let mut best = Had::NEVER;
            if let (Some(t), Some(routes)) = (paid_t(&self.look, good), self.routes) {
                for (town, cost, _) in self.page.diggers(&self.look, good).iter().filter(|d| d.0 != self.id && !d.2) {
                    let Some(Some(route)) = routes.loads.get(*town) else { continue };
                    let way = route.tonne * t;
                    if cost + way < best.each { best = Had { each: cost + way, way }; }
                }
            }
            (best.each, best.way)
        });
        Had { each, way }
    }

    /// The same whether or not somebody sells a little of it there: what it would cost to have it from a pit of one's own under
    /// another town. For whoever reckons what a thing would cost if it were made in earnest.
    pub fn dug_in_earnest(&self, good: GoodId) -> Had {
        let mut best = Had::NEVER;
        let (Some(t), Some(routes)) = (paid_t(&self.look, good), self.routes) else { return best };
        for (town, cost, _) in self.page.diggers(&self.look, good).iter().filter(|d| d.0 != self.id) {
            let Some(Some(route)) = routes.loads.get(*town) else { continue };
            let way = route.tonne * t;
            if cost + way < best.each { best = Had { each: cost + way, way }; }
        }
        best
    }

    /// What somebody gets for a measure here: its price, or what another town pays less the
    /// way there. What nobody wants brings nothing.
    pub fn fetches(&self, good: GoodId) -> f64 {
        self.price(good).or_else(|| self.lately(good)).unwrap_or_else(|| {
            self.sheet
                .fetched
                .get(good.index(), || {
                    let mut best = 0.0f64;
                    self.elsewhere(good, |price, way, sold| if sold { best = best.max(price - way) });
                    (best, 0.0)
                })
                .0
        })
    }

    /// Goes through the towns that sell a good and can be reached: price, pounds for the way,
    /// and whether anybody pays that price. A load that comes by pipe or wire is sold in the town where the wire ends,
    /// and where there is none nobody can fetch it with a cart.
    fn elsewhere(&self, good: GoodId, mut each: impl FnMut(f64, f64, bool)) { self.elsewhere_in(good, |_, price, way, sold| each(price, way, sold)) }

    fn elsewhere_in(&self, good: GoodId, mut each: impl FnMut(TownId, f64, f64, bool)) {
        let Some(t) = paid_t(&self.look, good) else { return };
        if self.facts().goods[good].travels == Travels::Signal {
            // It comes to whoever listens, by no road.
            return self.page.sellers(&self.look, good).iter().filter(|s| s.0 != self.id).for_each(|(town, price, sold)| each(*town, *price, 0.0, *sold));
        }
        let Some(routes) = self.routes else { return };
        for (town, price, sold) in self.page.sellers(&self.look, good) {
            if *town != self.id
                && let Some(Some(route)) = routes.loads.get(*town)
            {
                each(*town, *price, route.tonne * t, *sold);
            }
        }
    }

    /// Could somebody who builds here lay hands on it within a season? What is sold here or was
    /// lately, what another town within reach has for sale, and what somebody here could make of
    /// such things without first building a works: a family at its bench, a pit of the village, or
    /// a works that stands. What a good would cost if it were made is another question
    /// ([`Town::own`]), and nobody lays a roof with the answer.
    ///
    /// And whoever comes today stands behind all who went home without it last week. A crumb that was sold
    /// says that there is a joiner, and not when he has doors for one more: so it is to be had if the line is
    /// served within the season.
    ///
    /// Before the first market nothing has ever been sold, and the cost is all there is.
    pub fn soon(&self, good: GoodId) -> bool { self.sold_or_made(good) && self.months_for(good, 0.0, 0.0) <= self.look.given(&SEASON_MONTHS) }

    /// The same without asking how many are waiting for it already.
    pub fn sold_or_made(&self, good: GoodId) -> bool {
        self.is_there(good) || (self.costs.get(good.index()).is_some_and(|c| c.soon) && !self.in_vain(good)) || !self.page.has_traded(&self.look)
    }

    /// Is this something to lay a fire with, or to run an engine on? Not what nobody here could lay hands on within a season,
    /// whatever it would cost if somebody made it: bakers and brass founders of 1901 had chosen diesel by such a sum, in a country
    /// where nobody sold any, and stood before cold ovens for as long as they lived.
    pub fn can_burn(&self, good: GoodId) -> bool { self.sheet.fires.get(good.index(), || (if self.soon(good) { 1.0 } else { 0.0 }, 0.0)).0 > 0.5 }

    /// Months until somebody who asks for it today would have so much of it: all who went home without any last
    /// week are served before him, or `ahead` if he knows of more who will want it, by what lies unsold on the shelves here or in another town within reach, and
    /// at the pace at which it was sold here in the last month. A good that nobody has asked for in vain has no line.
    pub fn months_for(&self, good: GoodId, much: f64, ahead: f64) -> f64 {
        let Some(line) = self.wares.get(self.facts().find.good_ware[good].index()) else { return 0.0 };
        let wants = in_line(line).max(ahead) + much;
        if wants <= 0.0 || !self.page.has_traded(&self.look) { return 0.0; }
        let short = wants - left_over(line);
        if short <= 0.0 { return 0.0; }
        let short = short - self.left_elsewhere(good);
        if short <= 0.0 { return 0.0; }
        let pace = line.sold.to_f64();
        // Nobody has sold or wanted any for a month, and nobody can say how quickly it would be made.
        if !pace.is_some() && !line.bare.is_some() { return if self.sold_or_made(good) { 0.0 } else { NEVER }; }
        short / pace.0.max(1.0e-9)
    }

    /// The most that lies unsold in another town from which it can be fetched.
    fn left_elsewhere(&self, good: GoodId) -> f64 { self.left_elsewhere_for(good, f64::INFINITY) }

    /// The same of what can be had there for so many pounds, the way here among them.
    fn left_elsewhere_for(&self, good: GoodId, pounds: f64) -> f64 {
        let ware = self.facts().find.good_ware[good];
        let mut most = 0.0f64;
        self.elsewhere_in(good, |town, _, way, _| if let Some(l) = line(&self.look, town, ware) && goes_for(l, pounds - way) { most = most.max(left_over(l) - in_line(l)); });
        most
    }

    /// How much of a good somebody could have within so many months who gives no more than so many pounds for a measure. First here: what stood unsold at the last market,
    /// but for his `own`, and what is sold in that time. Then in the town that has most of it left over, for whoever asks whether merchants could bring any. The other
    /// way round of [`Town::months_for`], for whoever takes what there is and does the rest otherwise.
    pub fn for_sale(&self, good: GoodId, months: f64, pounds: f64, own: f64) -> [f64; 2] {
        let Some(line) = self.wares.get(self.facts().find.good_ware[good].index()) else { return [0.0; 2] };
        let left = if line.next.is_some() && goes_for(line, pounds) { (left_over(line) - own).max(0.0) } else { 0.0 };
        [left + months * line.sold.to_f64().0, self.left_elsewhere_for(good, pounds)]
    }

    fn is_there(&self, good: GoodId) -> bool {
        self.price(good).is_some() || self.offered(good).is_some() || self.lately(good).is_some() || self.brought(good).can()
    }

    /// Somebody could make it, and for a month people have asked for it and gone home without: then
    /// nobody does.
    fn in_vain(&self, good: GoodId) -> bool {
        self.wares.get(self.facts().find.good_ware[good].index()).is_some_and(|w| w.bare.is_some() && !w.sold.is_some() && w.price.is_none() && w.next.is_none())
    }

    /// What could be made here within a season, for the page of costs (`CostLine::soon`). `own` is
    /// what each good costs to make here, as far as it can be.
    pub fn within_a_season(&self, own: &dyn Fn(GoodId) -> bool) -> Vec<bool> {
        let (facts, packed) = (self.facts(), self.packed);
        let (made, dug) = self.page.done_in(&self.look, self.id);
        // Timber, straw and hides come from the land here, and from no bench.
        let grows = |g: GoodId| facts.find.made_by[g].is_empty() && own(g);
        let can: Vec<RecipeId> = packed.order.iter().copied().filter(|id| {
            let (r, flat) = (&facts.recipes[*id], &packed.recipes[id.index()]);
            let here = made.binary_search(id).is_ok() || match r.plant {
                // Whoever holds the fields can turn to anything that grows there.
                Some(b) => facts.builds[b].kind == BuildKind::Farm,
                None => flat.digs.is_none() || r.makes.iter().any(|m| dug.contains(&m.0)),
            };
            here && !r.forbidden && !self.in_vain(r.main()) && self.knows(flat.knows.of(&packed.ideas))
        }).collect();
        let mut soon: Vec<bool> = facts.goods.ids().map(|g| self.is_there(g) || grows(g)).collect();
        // Goods before what is made of them, as far as that goes. A second round finds the few
        // that go into each other.
        for _ in 0..2 {
            for r in can.iter().map(|id| &facts.recipes[*id]) {
                if !facts.begins_with(r).all(|(g, _)| soon[g.index()]) { continue; }
                // What falls off beside it comes in crumbs, unless nothing else gives it.
                for (n, m) in r.makes.iter().enumerate() { if n == 0 || !packed.sought[m.0.index()] { soon[m.0.index()] = true; } }
            }
        }
        soon
    }

    /// Nothing is cheaper than picking it up.
    pub fn least(&self, good: GoodId) -> f64 {
        let lifting = self.facts().goods[good].weight_t * self.look.given(&PICK_UP) * self.sheet.common;
        lifting.max(1.0 / ONE as f64)
    }

    // ------------------------------------------------------------ work, power, walls

    /// Pounds for an hour of a kind of work with machines that are hired by the hour, for
    /// whoever builds.
    pub fn hired(&self, kind: u32) -> f64 {
        self.sheet.hired.get(kind as usize, || (hired(&self.reckon(self.waiting), kind), 0.0)).0
    }

    /// Pounds for the hand tools that an hour of a trade uses up. Nothing where nobody has any to sell: then people make do.
    pub fn kit(&self, trade: TradeId) -> f64 {
        let facts = self.facts();
        facts.find.kit.map(|kit| self.had(kit)).filter(|had| had.can()).map_or(0.0, |had| facts.trades[trade].kit_t_h * had.each)
    }

    /// What turns wheels here for somebody without a river who keeps them turning.
    pub fn wheels(&self) -> Option<&'t Wheels> {
        let sheet = self.sheet;
        sheet.wheels.get_or_init(|| wheels(&self.reckon(self.waiting), f64::INFINITY, 0.0, f64::INFINITY)).as_ref()
    }

    /// Every way worth choosing to make each part of something of size 1. None where a part
    /// of it cannot be had.
    fn choices(&self, build: BuildId) -> Option<&'t Choices> {
        let sheet = self.sheet;
        let soon = |g: GoodId| self.soon(g);
        sheet.choices.get(build.index())?.get_or_init(|| choices(self, |kind| self.hired(kind), self, build, Some(&soon)).map(Box::new)).as_deref()
    }

    /// What it costs to build something of size 1, of what is cheapest to own at the usual
    /// patience. None where a part of it cannot be had.
    pub fn raised(&self, build: BuildId) -> Option<&'t Raised> {
        let sheet = self.sheet;
        let slot = sheet.raised.get(build.index())?;
        slot.get_or_init(|| self.choices(build).map(|c| Box::new(c.by(&self.waiting)))).as_deref()
    }

    /// The same for somebody with a patience of their own. Whoever waits gladly builds of
    /// what lasts.
    pub fn raised_by(&self, build: BuildId, patience: &Patience) -> Option<Raised> {
        self.choices(build).map(|c| c.by(patience))
    }

    pub fn rent(&self, kind: GroundKind) -> f64 {
        let at = Ware::GROUNDS.iter().position(|k| *k == kind).unwrap_or(0);
        self.sheet.rents[at]
    }

    /// The same in another town: what is asked there, or what this one would where nobody asks.
    pub fn rent_in(&self, other: TownId, kind: GroundKind) -> f64 {
        if other == self.id { return self.rent(kind); }
        let asked = line(&self.look, other, self.look.facts.ware(Ware::Ground(kind))).and_then(|l| l.price.or(l.slow));
        asked.map_or_else(|| self.rent(kind), |p| p.to_f64())
    }
}

impl Shelf for Town<'_> {
    /// Its price here; or else the least of what it costs to make here, what it costs to fetch and
    /// what it would cost to dig in the next town, and no more than usual if it is only sold out. That holds as well where it is made nowhere
    /// near and no other town has a price for it this week: a power station does not give up its gas
    /// for petrol because the pipe was empty on one market day.
    fn had(&self, good: GoodId) -> Had {
        if let Some(price) = self.price(good) { return self.or_brought(good, price); }
        let own = self.as_ever(good, self.own(good));
        let brought = self.brought(good);
        let dug = self.dug_elsewhere(good);
        let from_there = if brought.each <= dug.each { brought } else { dug };
        let least = if own <= from_there.each { Had::here(own) } else { from_there };
        let least = match self.offered(good) {
            Some(asked) if asked < least.each => Had::here(asked),
            _ => least,
        };
        match self.lately(good) {
            Some(usual) if usual < least.each => Had::here(usual),
            _ => least,
        }
    }
}
