//! Everybody who lives here, in groups (design page 9).
//!
//! Knows: how many of each age and sex, what they live on, what they can do, what they
//! want, own and have saved; births, deaths, learning, moving.
//! Does not know: how goods are made, or why a wage is what it is.
//! Decides: what to buy, how many hours to hire out and for how much at least, what to
//! make at home, what the children learn, whether to move, marry, save, and whether to put
//! coin into what somebody else means to begin.
//! Offers: hours of each trade, and things made at home (asks). Wants: goods and rooms
//! (bids).
//! Writes: `groups`, `living`, and its share of `uses`.
//!
//! # How it is divided
//!
//! | | |
//! |---|---|
//! | `kit` | what follows from the facts alone |
//! | `shelf` | the town's prices, as a household compares them |
//! | `purse` | what to spend, and what a coin more is worth |
//! | `buying`, `rooms` | going to market |
//! | `near` | whether their work is in the town or out on its land, and where they would live by that |
//! | `roofs` | a house of one's own, put up or bought, and those who have no roof |
//! | `using` | eating, burning, wearing out |
//! | `hours` | what somebody can do in one, what the house takes, and the year of work |
//! | `taking` | how homes come round to what is new, and who has it |
//! | `working`, `making`, `own` | hours for hire, at one's own bench, and on ground of one's own |
//! | `farms` | a farm of one's own: what it takes to begin on one, and what whoever leaves it is paid |
//! | `shop` | a small shop of one's own: whose hours go there, what it lives from and leaves, who comes after |
//! | `putting_by` | what is dried, pressed and salted at home before it spoils |
//! | `season` | hours for hire in another town, for some weeks |
//! | `stakes` | coin for somebody who means to begin something |
//! | `life`, `learning`, `moving` | what becomes of people |
//! | `news` | what they hear by what they have bought |
//! | `couples` | who lives with whom, and how many children they have |
//! | `dying`, `cures`, `sickness` | what they die of, what keeps them alive, and what goes about from town to town |
//! | `studies`, `patrons` | going away to a university, and where they settle afterwards; a scholar in a rich house |
//! | `frontier` | what a farm of one's own on free land would bring |
//! | `living` | what living costs, linked from year to year |
//! | `memory` | everything that a group remembers, sorted by what becomes of it when groups are cut in two, joined or begun |
//! | `passing`, `along` | who joins which group, and what they bring; who goes along with his land |
//! | `usual`, `opening` | what the households of an old country do in a year; the first day |
//! | `telling` | the board, cards and checks |
//!
//! # Who has a turn when
//!
//! A group sits down over its own affairs once a week, on a weekday of its own. On some of
//! those days it also reckons its budget (about monthly), is counted (about every two
//! months), looks at other towns (about twice a year) and thinks ahead (about yearly), each
//! drawn afresh. To market it goes when a good meets there and its turn has come for it.

mod about;
mod along;
mod buying;
mod cohorts;
mod couples;
mod cures;
mod dying;
mod farms;
mod frontier;
mod given;
mod group;
mod hours;
mod journeys;
mod kit;
mod learning;
mod lends;
mod life;
mod living;
mod lying;
mod making;
mod memory;
mod mortgages;
mod moving;
mod near;
mod news;
mod opening;
mod own;
mod passing;
mod placed;
mod purse;
mod putting_by;
mod roofs;
mod rooms;
mod season;
mod shelf;
mod sickness;
mod stakes;
mod stands;
mod stores;
mod studies;
mod taking;
mod telling;
mod town;
mod trust;
mod usual;
mod using;
mod patrons;
mod servants;
mod shop;
mod watch;
mod working;

use base::keep::Unreadable;
use base::*;
use board::{Call, Card, Done, EditWhat, Look, Opening, Part, Thing, Tray};
use books::{BookAct, BookDone, Why};
use facts::Ware;
use frontier::Survey;
pub use cohorts::{Cohorts, Times, USUAL};
pub use given::GIVENS;
pub use hours::an_hour_was_worth;
use group::{Group, RELIEF, RENTS, SALES, SHARES, WAGES};
use kit::Kit;
use passing::Will;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use stakes::Asker;
use std::sync::Arc;
use town::{Ages, Ctx, Face, Town};
pub use stands::{AtBench, ForHands, Spare};
pub use usual::Folk;
pub use watch::{TradeSeen, living, watch, watched, whys};

/// Could a family ever do this, with its hands and what stands in every house? By the rule by
/// which benches are chosen.
pub fn could_run(facts: &facts::Catalogue, recipe: RecipeId) -> bool { facts.recipes.get(recipe).is_some_and(|r| !r.forbidden && kit::by_hand(r)) }

// Tags on the tray, so that an answer finds its question. They begin high, because others
// too may put things on the tray in the name of a group.
const TAGS: u32 = 0x7000_0000;
pub(crate) const TAG_OPEN: u32 = TAGS + 1;
pub(crate) const TAG_USE: u32 = TAGS + 2;
pub(crate) const TAG_WORK: u32 = TAGS + 3;
pub(crate) const TAG_ROOMS: u32 = TAGS + 4;
pub(crate) const TAG_BANK: u32 = TAGS + 5;
pub(crate) const TAG_KIN: u32 = TAGS + 6;
pub(crate) const TAG_PASS: u32 = TAGS + 7;
pub(crate) const TAG_STAKE: u32 = TAGS + 9;
/// And the step of the bench that worked. The last of the tags.
pub(crate) const TAG_MAKE: u32 = TAGS + 0x100;

/// Where a group is, and whom it has joined if it is no more.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub(crate) struct Place {
    pub town: TownId,
    pub into: Option<GroupId>,
}

/// Whoever comes over the sea.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Sea {
    pub open: bool,
    /// How bad the news from here was lately, 0 to 1.
    pub news: f64,
    /// Settlers who live in each port's country still, for their kin.
    pub came: Vec<f64>,
    /// By the town they left: those who sailed and may still come home.
    pub gone: Vec<f64>,
    pub told: Option<Day>,
}

/// All that this part remembers. Its insides are its own.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct People {
    /// By [`TownId`]. Each holds its groups, in the order of their ids.
    #[serde(serialize_with = "base::rows_by::<TownId, _, _>")]
    towns: Vec<Town>,
    /// Every group there ever was.
    places: Table<GroupId, Place>,
    /// Every town as it looks today, and as it looked in the last weeks: elsewhere they hear of it later.
    faces: Vec<Face>,
    stood: Vec<board::Stood<Face>>,
    wills: Vec<Will>,
    /// Ground that nobody uses, and what a farm there would bring.
    free: Survey,
    /// Groups that ended today, for the board.
    gone: Vec<(GroupId, Day)>,
    /// Those of them who have brought their benches to others today: who, to whom, and behind how many of theirs. Nobody asks for it after the evening.
    #[serde(skip)]
    brought: Vec<(GroupId, GroupId, usize)>,
    /// People a player wants in a town that he has put on the map this morning, and which nobody has on the board before tonight. They come tomorrow.
    awaited: Vec<(Spot, u32)>,
    /// Land that came under a town which a player founded this morning, and which nobody has
    /// on the board before tonight. Its people come along tomorrow.
    later: Vec<passing::Moved>,
    sea: Sea,
    studies: studies::Studies,
    first: living::First,
    ordinary: living::Ordinary,
    dearer: living::Dearer,
    /// A country has just been laid out, and the masters of its small shops have not said yet that they are there.
    laid_out: bool,
    #[serde(skip)]
    kit: Option<Arc<Kit>>,
}

/// Something that happened to the purse of one group, as far as it is income or a loss of it.
enum Flow {
    Came(usize, Coin),
    /// Out of a shop of its own.
    Shop(WorksId, Coin),
    Rent(Coin),
    /// Taxes, and what is given to kin.
    Gave(Coin),
    /// Coin that was put into something of somebody's and comes back.
    Back(Party, Coin),
    /// What it is called on for, of the debts of something that it owned.
    Called(Coin),
    /// What others were called on for, who owned a borrower of its own.
    Regained(Coin),
}

/// Under which head of the board's `income` a household enters what it was paid. None for
/// coin that is no income: what somebody left them, what they had lent, saved or put into
/// something and have back, and the price of ground they sold. The interest that comes back
/// along with what they had lent is entered by [`purse::accounts`].
fn income_of(look: &Look, why: Why) -> Option<usize> {
    match why {
        Why::Wages => Some(WAGES),
        Why::Bought(ware) => match look.facts.wares.get(ware)? {
            Ware::Good(_) | Ware::Hours(_) => Some(SALES),
            Ware::Room(_) => Some(RENTS),
            Ware::Ground(_) | Ware::Loan(_) => None,
        },
        Why::Sold | Why::Freight | Why::Toll | Why::OwnShop => Some(SALES),
        Why::Rent => Some(RENTS),
        Why::Share | Why::Interest => Some(SHARES),
        Why::Relief | Why::Dividend | Why::Pension | Why::PublicPay => Some(RELIEF),
        Why::Repaid | Why::Lent | Why::Saved | Why::Drawn | Why::Tax | Why::Compensation | Why::Inherited | Why::Moved | Why::Founded | Why::WoundUp | Why::ByHand => None,
        // What happens to goods moves no coin.
        _ => None,
    }
}

impl People {
    /// As it stands when the old country is laid out. Purses, stores and sites are asked
    /// for on the tray like everything else.
    pub fn open(look: &Look, opening: &Opening, tray: &mut Tray) -> Self {
        opening::open(look, opening, tray)
    }

    /// How a good stands with the benches of a town, for `iso-run wanted`.
    pub fn at_home(&self, look: &Look, town: TownId, good: GoodId) -> Option<(String, String)> {
        let kit = self.kit.clone().unwrap_or_else(|| Arc::new(Kit::new(look.facts, look.givens)));
        let ages = Ages::new(look.givens);
        making::at_home(&Ctx::new(*look, &kit, &self.faces, &self.free.found, &ages), self.towns.get(town.index())?, good)
    }

    /// How every trade looks to whoever chooses one in a town, for `iso-run livings`.
    pub fn trades_seen(&self, look: &Look, town: TownId) -> Vec<TradeSeen> {
        let kit = self.kit.clone().unwrap_or_else(|| Arc::new(Kit::new(look.facts, look.givens)));
        let ages = Ages::new(look.givens);
        self.towns.get(town.index()).map_or(Vec::new(), |t| watch::trades(&Ctx::new(*look, &kit, &self.faces, &self.free.found, &ages).with(&self.studies), t))
    }

    fn kit(&mut self, look: &Look) -> Arc<Kit> {
        self.kit.get_or_insert_with(|| Arc::new(Kit::new(look.facts, look.givens))).clone()
    }

    /// Towns that have come onto the board since yesterday.
    fn meet_new_towns(&mut self, look: &Look, kit: &Kit, ages: &Ages) {
        let ctx = Ctx::new(*look, kit, &[], &[], ages);
        while self.towns.len() < look.board.towns.len() {
            let id = TownId::new(self.towns.len());
            let mut town = Town::new(&ctx, id);
            // Its land and its first people come from the nearest town there is.
            let middle = |t: TownId| look.board.towns.get(t).map(|l| l.middle);
            let near = middle(id).and_then(|at| {
                let old = self.towns.iter().filter(|t| !t.gone && !t.groups.is_empty());
                old.filter_map(|t| Some((middle(t.id)?.far(at), t))).min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.id.cmp(&b.1.id)))
            });
            if let Some((_, old)) = near {
                town.follow(old);
            }
            self.towns.push(town);
        }
        self.faces.resize_with(self.towns.len(), Face::default);
    }

    /// Whoever a player asked for when he put a town on the map comes on the first morning on which it stands on the board: when it is called out nobody can say yet where
    /// it is. `known` were there before.
    fn come_as_asked(&mut self, look: &Look, kit: &Kit, known: usize, tray: &mut Tray) {
        for town in (known..self.towns.len()).map(TownId::new) {
            let Some(at) = look.board.towns.get(town).map(|t| t.middle) else { continue };
            // The market was given to the nearest village, so it need not stand on the very spot.
            let far = |n: &usize| self.awaited[*n].0.far(at);
            let Some(n) = (0..self.awaited.len()).filter(|n| far(n) < 5000.0).min_by(|a, b| far(a).total_cmp(&far(b))) else { continue };
            let (_, people) = self.awaited.remove(n);
            self.newcomers(look, kit, town, people, None, look.given(&given::FIRST_COIN), tray);
        }
    }

    /// What households were paid and paid today beside what they bought, by who it was. The
    /// books say of every coin who paid it and why. Coin that somebody moves between purses of
    /// their own is no payment.
    fn flows(look: &Look, done: &Done) -> Vec<(GroupId, Flow)> {
        done.received
            .par_chunks(1024)
            .flat_map_iter(move |some| {
                some.iter().filter(|r| r.from != r.to).flat_map(move |r| {
                    let came = match r.to {
                        Party::Group(g) => match (r.from, r.why) {
                            (Party::Works(w), Why::OwnShop) => Some((g, Flow::Shop(w, r.coin))),
                            _ => income_of(look, r.why).map(|kind| (g, Flow::Came(kind, r.coin))),
                        },
                        _ => None,
                    };
                    let went = match (r.from, r.why) {
                        (Party::Group(g), Why::Rent) => Some((g, Flow::Rent(r.coin))),
                        (Party::Group(g), Why::Tax | Why::Relief) => Some((g, Flow::Gave(r.coin))),
                        (Party::Group(g), Why::Called) => Some((g, Flow::Called(r.coin))),
                        _ => None,
                    };
                    let back = match r.to {
                        Party::Group(g) if r.why == Why::Called => Some((g, Flow::Regained(r.coin))),
                        Party::Group(g) if placed::comes_back(r.from, r.why) => Some((g, Flow::Back(r.from, r.coin))),
                        _ => None,
                    };
                    came.into_iter().chain(went).chain(back)
                })
            })
            .collect()
    }
}

/// Tonnes of raw coal that would smoke as much as what somebody has bought to burn, as far as he burns
/// it in the town itself. Merchants carry it on, and what a village burns blows over its fields. Of what a family has bought for its bench not all is burnt: that is told where its
/// basket is parted ([`hear_in`]).
fn smoke_of(look: &Look, t: &board::TradeDone) -> f64 {
    let Ware::Good(good) = look.facts.wares[t.ware] else { return 0.0 };
    let each = smokes(look.facts, good);
    if each <= 0.0 || !matches!(t.buyer, Party::Group(_) | Party::Works(_) | Party::Council(_)) { return 0.0; }
    let burns = if let Party::Works(w) = t.buyer { look.board.works.get(w).map_or(1.0, |w| 1.0 - worked_up(look.facts, good, w)) } else { 1.0 };
    t.amount.to_f64() * each * burns * (1.0 - look.board.out_there(t.buyer, look.land))
}

/// The same for a measure of a good that is burnt.
fn smokes(all: &facts::Catalogue, good: GoodId) -> f64 {
    // Raw coal has 27 gigajoules a tonne and is what a fuel's smoke is measured by
    // (facts/goods/fuel.toml).
    const COAL_MJ: f64 = 27_000.0;
    all.goods[good].burns.map_or(0.0, |b| b.mj / COAL_MJ * b.smoke)
}

/// Measures of a good in a run of a recipe that go into what is made of it: timber at the saw, and black coal that is sold on as coal and burnt by whoever buys that. All else is burnt:
/// under a pan, in an engine, where a recipe asks for heat and for no fuel since the fire is in what it takes (coke among the ore), and where nothing that weighs anything comes of it
/// (current, or a ride).
fn goes_in(all: &facts::Catalogue, r: &facts::Recipe, good: GoodId) -> f64 {
    if r.heat_c > 0.0 && r.heat_mj <= 0.0 || r.makes.iter().all(|m| all.goods[m.0].weight_t <= 0.0) { return 0.0; }
    r.takes.iter().filter(|t| t.0 == good).map(|t| t.1).sum()
}

/// Of all that a works takes of a good, by what it has made of late, the part that goes into what it makes. Whatever could burn under it is taken to do so: which fuel its grate was built
/// for the board does not say.
fn worked_up(all: &facts::Catalogue, good: GoodId, works: &board::WorksLine) -> f64 {
    let (mut into, mut takes) = (0.0, 0.0);
    for m in &works.makes {
        let r = &all.recipes[m.recipe];
        // One that has made nothing yet buys for what it means to make.
        let runs = (m.a_month.0 as f64 / r.makes[0].1).max(1e-9);
        let fire = if r.fuels.contains(&good) { r.heat_mj / all.goods[good].burns.map_or(f64::INFINITY, |b| b.mj) } else { 0.0 };
        into += goes_in(all, r, good) * runs;
        takes += (r.takes.iter().filter(|t| t.0 == good).map(|t| t.1).sum::<f64>() + fire) * runs;
    }
    if takes > 0.0 { into / takes } else { 0.0 }
}

/// What one town hears of today's trades. `trades` are places in `done.trades`, `ran` the
/// answers to runs at the bench, `found` the tonnes that came out of the ground.
#[allow(clippy::too_many_arguments)]
fn hear_in(look: &Look, kit: &Kit, done: &Done, town: &mut Town, trades: &[u32], away: &[(GroupId, group::Held)], flows: &[(GroupId, Flow)], ran: &[(GroupId, u32, f64)], found: &[(GroupId, u32, f64)]) -> Tray {
    let mut tray = Tray::new();
    let Town { id, groups, trades: work, shelf, told, burnt, .. } = town;
    // Their numbers side by side: whoever is looked for among the groups themselves is looked for in a kilobyte and more of each.
    let ids: Vec<GroupId> = groups.iter().map(|g| g.id).collect();
    let place = |id: GroupId| ids.binary_search(&id).ok();
    for (who, flow) in flows {
        let Some(n) = place(*who) else { continue };
        let g = &mut groups[n];
        match flow {
            Flow::Came(kind, coin) => g.sums.week.came[*kind] += *coin,
            Flow::Shop(works, coin) => {
                g.sums.week.came[SALES] += *coin;
                if let Some(s) = g.holds.shops.iter_mut().find(|s| s.works == *works) { s.came += *coin; }
            }
            Flow::Rent(coin) => g.sums.week.rent += *coin,
            Flow::Gave(coin) => g.sums.week.gave += *coin,
            Flow::Back(from, coin) => g.has_back(*from, *coin),
            Flow::Called(coin) => g.loses(look, judging::On::Share, *coin),
            Flow::Regained(coin) => g.regains(look, *coin),
        }
    }
    for (who, tag, share) in ran {
        let Some(n) = place(*who) else { continue };
        if let Some((bench, at)) = making::step_of(&mut groups[n].sums.benches, *tag) { bench.did(look.facts, at, *share); }
    }
    for (who, tag, tonnes) in found {
        let Some(n) = place(*who) else { continue };
        let (Some(store), purse) = (groups[n].store, groups[n].purse) else { continue };
        let Some(step) = making::step_of(&mut groups[n].sums.benches, *tag).and_then(|(b, at)| b.steps.get_mut(at)) else { continue };
        let Some(dig) = step.digs else { continue };
        step.pending = tonnes / step.tonnes.max(1e-12);
        if *tonnes <= 0.0 { continue; }
        // It is brought home tomorrow, and the pit is that much larger.
        let gives = step.gives.iter().map(|&(g, n)| (g, Amount::from_f64(n * step.pending))).filter(|x| x.1.is_some()).collect();
        tray.book(Party::Group(*who), *tag, BookAct::Run { store, takes: Vec::new(), gives, why: Why::Dug, rest: books::Rest::Usual });
        making::wears(*who, store, step, step.pending, &mut tray);
        making::burns(*who, store, step, step.pending, &mut tray);
        making::pays_dues(look, *who, purse, *id, step, &mut tray);
        tray.call(Call::Dug { town: *id, bed: dig.bed, tonnes: *tonnes, barren_t: look.facts.recipes[step.recipe].waste_t * step.pending });
    }
    // Bought today and spoiled within days, or stuff for a bench: which group, which good, how much and for how
    // much coin, one line for each seller.
    let mut baskets: Vec<(usize, GoodId, Amount, Coin)> = Vec::new();
    // They come in the order of the buyers, so whoever bought ten things is looked for once.
    let mut last: (Party, Option<usize>, f64) = (Party::Nobody, None, 0.0);
    for t in trades {
        let t = &done.trades[*t as usize];
        let at = |who: Party| if let Party::Group(g) = who { place(g) } else { None };
        if last.0 != t.buyer { last = (t.buyer, at(t.buyer), look.board.out_there(t.buyer, look.land)); }
        let (buyer, seller) = (last.1, at(t.seller));
        let ware = look.facts.wares[t.ware];
        // Between somebody in the town and somebody in a village lies the carrier's round. It is
        // the villager who pays for it, whether he buys or sells. Of a group with people in
        // both it is as large a part as lives out there.
        if let Ware::Good(good) = ware {
            let (buys, sells) = (last.2, look.board.out_there(t.seller, look.land));
            let (n, each) = (t.amount.to_f64(), kit::on_a_cart(&look.facts.goods[good]));
            for (who, at, tonnes) in [(t.buyer, buyer, n * each * buys * (1.0 - sells)), (t.seller, seller, n * each * sells * (1.0 - buys))] {
                let Some(at) = at else { continue };
                // Whoever has dug it went to town with it himself, and his hours are in its price.
                if who == t.seller && groups[at].sums.benches.iter().any(|b| b.goods.has(good) && b.digs(good)) { continue; }
                groups[at].sums.carried_t += tonnes as f32;
            }
            if matches!(t.buyer, Party::Group(_)) && let Some(h) = kit.place(good) { shelf.bought(h, n * buys, n * buys * (1.0 - sells)); }
        }
        if let Some(n) = buyer {
            let g = &mut groups[n];
            match ware {
                Ware::Good(good) => {
                    if let Some(h) = kit.place(good) {
                        g.sums.smokes += (kit.goods[h].smoked * t.amount.to_f64()) as f32;
                        told.bought(kit, h, g.kind.lives, t.amount.to_f64());
                    }
                    if kit.place(good).is_some_and(|h| kit.goods[h].fresh) || g.sums.benches.iter().any(|b| b.goods.has(good) && b.works_up(good)) { baskets.push((n, good, t.amount, t.coin)); }
                }
                // The first month is paid when it is over; the promise is in the books.
                Ware::Room(_) => {
                    let rooms = t.amount.to_f64() as f32;
                    let streets = g.means.inside * g.sums.rooms + if t.ware == kit.lanes { 0.0 } else { rooms };
                    g.means.inside = streets / (g.sums.rooms + rooms).max(1e-6);
                    g.sums.rooms += rooms;
                    g.sums.lasting += rooms;
                    g.sums.leased[(t.ware == kit.lanes) as usize] += rooms;
                }
                Ware::Hours(_) => {
                    if let Some(new) = g.holds.servants.took_on(look, t) {
                        // By what a day of it comes to, until its own day, on which it reads the wage itself in the books.
                        new.wage = t.coin.to_f64() / new.hours;
                        servants::rounds(new);
                    }
                }
                Ware::Ground(_) | Ware::Loan(_) => {}
            }
        }
        if let Some(n) = seller {
            let g = &mut groups[n];
            match ware {
                Ware::Hours(trade) => {
                    if let Some(deal) = t.deal {
                        // Read in the books on the group's own day. Until then, what was
                        // agreed or what the trade pays.
                        let hours = t.amount.to_f64();
                        let wage = if t.coin.is_some() && hours > 0.0 { t.coin.to_f64() / hours } else { work[trade.index()].hour };
                        is_hired(g, group::Held { deal, trade, hours: hours as f32, wage: wage as f32 }, look.day);
                        // Counted afresh once a week (`working::town_trades`), and on the first evening for the first time.
                        work[trade.index()].hired += hours;
                    }
                }
                Ware::Good(good) => {
                    // Two benches may have some of it. Whichever has most has sold it.
                    let has = |b: &making::Bench| b.outs.iter().find(|o| o.good == good).map_or(Amount(-1), |o| o.stock);
                    let Some(bench) = g.sums.benches.iter_mut().filter(|b| b.goods.has(good)).max_by_key(|b| has(b)) else { continue };
                    if let Some(o) = bench.outs.iter_mut().find(|o| o.good == good) {
                        o.stock = (o.stock - t.amount).at_least_none();
                        o.sold += t.amount;
                        bench.took += t.coin;
                    }
                    if bench.trial && bench.steps.first().is_some_and(|s| s.gives[0].0 == good) {
                        bench.trial = false;
                        // Many have tried it here before him and given it up again, and that is no news.
                        let seen = look.board.seen(*id, t.ware);
                        if seen.last.is_none() && seen.slow.is_none() { tray.tell(telling::first_of_its_kind(look, *id, g.id, good, t)); }
                    }
                }
                // Rooms and ground are let by the month; loans are the bank's affair.
                Ware::Room(_) | Ware::Ground(_) | Ware::Loan(_) => {}
            }
        }
    }
    for (who, job) in away { if let Some(n) = place(*who) { is_hired(&mut groups[n], *job, look.day); } }
    // What spoils is eaten at once, but for what somebody needs at the bench: whoever cooks for strangers does not
    // eat their meat on the way home from the market. What came from several sellers, some of it for the
    // table and some for the bench, lies in one basket and is parted once.
    baskets.sort_by_key(|x| (x.0, x.1));
    for basket in baskets.chunk_by(|a, b| (a.0, a.1) == (b.0, b.1)) {
        let (g, good) = (&mut groups[basket[0].0], basket[0].1);
        let bought = basket.iter().map(|x| x.2).sum::<Amount>().to_f64();
        let before = g.store.map_or(0.0, |s| look.books.has(s, good).to_f64()) - bought;
        let fresh = kit.place(good).filter(|h| kit.goods[*h].fresh);
        // Whoever has no use for it keeps nothing of it, unless a rounding makes it look as if less than nothing had been there.
        let kept = g.sums.benches.iter().filter(|b| b.goods.has(good) || before < 0.0).map(|b| if fresh.is_some() { b.keeps_fresh(good, before, bought) } else { b.keeps_of(good) }).sum::<f64>();
        let kept = if fresh.is_some() { kept } else { (kept - before.max(0.0)).max(0.0) }.min(bought);
        // And what they work up of the bench's is not burnt.
        let smoke = smokes(look.facts, good);
        if smoke > 0.0 {
            let (into, takes) = g.sums.benches.iter().flat_map(|b| b.steps.iter().map(|s| (s, s.per * b.runs_a_week()))).fold((0.0, 0.0), |sum, (s, runs)| {
                let takes: f64 = s.takes.iter().filter(|t| t.0 == good).map(|t| t.1).sum();
                (sum.0 + goes_in(look.facts, &look.facts.recipes[s.recipe], good) * runs, sum.1 + takes * runs)
            });
            if takes > 0.0 { *burnt -= kept * smoke * into / takes * (1.0 - look.board.out_there(g.party(), look.land)); }
        }
        if bought > 0.0 { g.sums.week.stuff += Coin::from_f64(basket.iter().map(|x| x.3).sum::<Coin>().to_f64() * kept / bought); }
        let Some(h) = fresh else { continue };
        let eaten = Amount::from_f64(bought - kept);
        enjoy(kit, g, h, eaten.to_f64(), shelf.beyond_walking(kit, h));
        if let Some(store) = g.store.filter(|_| eaten.is_some()) {
            tray.book(g.party(), TAG_USE, BookAct::Run { store, takes: vec![(good, eaten)], gives: Vec::new(), why: Why::Eaten, rest: books::Rest::Usual });
        }
    }
    tray
}

/// Some of a group have a place from tomorrow, here or in another town.
fn is_hired(g: &mut Group, job: group::Held, today: Day) {
    let hours = job.hours as f64;
    // A place for one in a hundred is no comfort to the other ninety-nine.
    let part = (hours / g.idle().max(hours).max(1e-9)) as f32;
    g.holds.jobs.push(job);
    g.habits.idle_weeks *= 1.0 - part;
    // So that nobody counts on those hours for their own ground tonight.
    g.days.touched = today;
}

/// Something that would be spoiled by the end of the week is eaten or enjoyed at once.
///
/// `gives` says how much of what stands in the facts it is worth here: a seat in a slow coach is
/// little more than a walk.
fn enjoy(kit: &Kit, g: &mut Group, h: usize, much: f64, gives: f64) {
    let k = &kit.goods[h];
    let used = k.slot.map_or(0.0, |s| {
        // What runs a lamp or a set serves through it. Only the rest serves by itself.
        let slot = &mut g.sums.slots[s as usize];
        let runs = f64::min(much, (slot.need as f64 / 4.0 - slot.got as f64).max(0.0));
        slot.got += runs as f32;
        runs
    });
    for &(w, n) in &k.serves {
        g.sums.wants[w].fresh += ((much - used) * n * gives) as f32;
        if k.spares && Some(w) == kit.home_things {
            g.sums.helped += ((much - used) * n) as f32;
        }
    }
    if let Some(level) = kit.level(h) {
        g.sums.school_had[level] += much as f32;
        if level == kit::STUDY { g.sums.places += much as f32; }
    }
    if let Some(n) = k.heal {
        if g.sums.heals.len() <= n as usize { g.sums.heals.resize(kit.heals.len(), 0.0); }
        g.sums.heals[n as usize] += much as f32;
    }
}

impl Part for People {
    fn name(&self) -> &'static str { "people" }
    fn givens(&self) -> &'static [&'static Given] { GIVENS }

    fn act(&mut self, look: &Look, tray: &mut Tray) {
        let kit = self.kit(look);
        let ages = Ages::new(look.givens);
        self.gone.clear();
        self.brought.clear();
        self.laid_out = false;
        let known = self.towns.len();
        self.meet_new_towns(look, &kit, &ages);
        self.come_as_asked(look, &kit, known, tray);
        self.hand_over(look, tray);
        self.free.day(look, &kit, &self.towns);
        self.studies.look_about(look, &kit, &self.faces);
        self.students_of_old(look, &kit, tray);
        let outs = {
            let ctx = Ctx::new(*look, &kit, &self.faces, &self.free.found, &ages).with(&self.studies).with_old(&self.stood);
            // Towns do not touch one another, so each can have a thread of its own. What
            // they leave to be done is joined in the order of the towns.
            self.towns.par_iter_mut().map(|t| t.day(&ctx)).collect::<Vec<_>>()
        };
        self.settle(look, &kit, outs, tray);
        self.study(look, &kit, tray);
        self.sea(look, &kit, tray);
        self.stood.resize_with(self.towns.len(), Default::default);
        let still_told = look.day - (look.board.oldest_news().ceil() as i32 + 8);
        for ((face, stood), town) in self.faces.iter_mut().zip(&mut self.stood).zip(&self.towns) {
            if town.touched == look.day {
                face.clone_from(&town.face);
                stood.forget_before(still_told);
                // What an old town is like when it is first added up it has been for years.
                let began = look.board.hearing.began();
                let old = stood.is_empty() && look.board.towns.get(town.id).is_some_and(|t| t.founded <= began);
                stood.write(if old { look.day.min(began) } else { look.day }, face.clone());
            }
            face.alive &= !town.gone;
        }
        // Every town adds up its week on a day of its own, and `touched` is that day. Once a year that is the week of its link.
        let all: f64 = self.faces.iter().filter(|f| f.alive).map(|f| f.people).sum();
        self.dearer.day(self.towns.iter().zip(&self.faces).filter(|(t, _)| !t.gone && t.touched == look.day).filter_map(|(t, f)| Some((t.living.moved()?, f.people))), all, look.given(&given::LOOKS_BACK));
        if self.ordinary.asks(look.day) {
            let ctx = Ctx::new(*look, &kit, &self.faces, &self.free.found, &ages);
            self.ordinary.day(look.day, self.towns.iter().filter(|t| !t.gone).map(|t| couples::ordinary(&ctx, t, &t.groups)).fold((0.0, 0.0), |a, b| (a.0 + b.0, a.1 + b.1)));
        }
        self.first.day(look.day, self.towns.iter().zip(&self.faces).filter(|(t, _)| !t.gone).map(|(t, f)| (t.line.real_wage as f64, f.people)));
    }

    fn engage(&mut self, look: &Look, opening: &Opening, tray: &mut Tray) {
        let kit = self.kit(look);
        let ages = Ages::new(look.givens);
        let ctx = Ctx::new(*look, &kit, &self.faces, &self.free.found, &ages);
        for ((town, year), first) in self.towns.iter_mut().zip(&opening.year).zip(&opening.towns) {
            town.as_ever(&ctx);
            roofs::as_ever(&ctx, first, town);
            opening::for_hire(&ctx, town, year, tray);
            let mut groups = std::mem::take(&mut town.groups);
            for g in &mut groups {
                opening::last_week(&ctx, town, year, g, tray);
                crate::trust::trades(&ctx, g, tray);
                g.holds.trust.since = crate::trust::since_grown(&ctx, g);
            }
            town.groups = groups;
        }
    }

    fn house(&mut self, look: &Look, opening: &Opening, tray: &mut Tray) {
        let kit = self.kit(look);
        let ages = Ages::new(look.givens);
        let ctx = Ctx::new(*look, &kit, &self.faces, &self.free.found, &ages);
        for (town, year) in self.towns.iter_mut().zip(&opening.year) { opening::roofs(&ctx, town, year, tray); }
    }

    fn hear(&mut self, look: &Look, done: &Done, tray: &mut Tray) {
        let kit = self.kit(look);
        let ages = Ages::new(look.givens);

        // What came of today, sorted by the town in which it was agreed. Most who buy and sell there live there. Whoever has gone to another town for work is told at home that he has
        // found some (`season`), or the same hours would stand in the market at home until his own day.
        let mut trades: Vec<Vec<u32>> = vec![Vec::new(); self.towns.len()];
        let mut away: Vec<Vec<(GroupId, group::Held)>> = vec![Vec::new(); self.towns.len()];
        for (n, t) in done.trades.iter().enumerate() {
            if let Some(town) = self.towns.get_mut(t.town.index()) { town.burnt += smoke_of(look, t); }
            if (matches!(t.buyer, Party::Group(_)) || matches!(t.seller, Party::Group(_)))
                && let Some(list) = trades.get_mut(t.town.index())
            {
                list.push(n as u32);
            }
            if let (Ware::Hours(trade), Party::Group(g), Some(deal)) = (look.facts.wares[t.ware], t.seller, t.deal)
                && let g = self.now(g)
                && let Some(p) = self.places.get(g).filter(|p| p.town != t.town)
            {
                let hours = t.amount.to_f64();
                let pays = self.faces.get(t.town.index()).and_then(|f| f.hour.get(trade.index())).copied().unwrap_or(0.0);
                let wage = if t.coin.is_some() && hours > 0.0 { t.coin.to_f64() / hours } else { pays };
                away[p.town.index()].push((g, group::Held { deal, trade, hours: hours as f32, wage: wage as f32 }));
            }
        }
        let mut flows: Vec<Vec<(GroupId, Flow)>> = Vec::new();
        flows.resize_with(self.towns.len(), Vec::new);
        for (g, flow) in Self::flows(look, done) {
            // Whoever moved in with somebody today has brought them this too.
            let g = self.now(g);
            if let Some(p) = self.places.get(g) {
                flows[p.town.index()].push((g, flow));
            }
        }
        let mut ran: Vec<Vec<(GroupId, u32, f64)>> = vec![Vec::new(); self.towns.len()];
        for (who, tag, answer) in &done.book {
            if let (Party::Group(g), BookDone::Ran(share)) = (who, answer)
                && *tag >= TAG_MAKE
                && let (g, tag) = self.at_bench_now(*g, *tag)
                && let Some(p) = self.places.get(g)
            {
                ran[p.town.index()].push((g, tag, *share));
            }
        }

        let mut found: Vec<Vec<(GroupId, u32, f64)>> = vec![Vec::new(); self.towns.len()];
        for (who, tag, answer) in &done.ground {
            if let Party::Group(g) = who
                && *tag >= TAG_MAKE
                && let (g, tag) = self.at_bench_now(*g, *tag)
                && let Some(p) = self.places.get(g)
            {
                let tonnes = if let Ok(land::GroundDone::Tonnes(t)) = answer { t.iter().map(|a| a.to_f64()).sum() } else { 0.0 };
                found[p.town.index()].push((g, tag, tonnes));
            }
        }

        let trays: Vec<Tray> = self
            .towns
            .par_iter_mut()
            .enumerate()
            .map(|(n, town)| hear_in(look, &kit, done, town, &trades[n], &away[n], &flows[n], &ran[n], &found[n]))
            .collect();
        for t in trays {
            tray.join(t);
        }

        self.meet_new_towns(look, &kit, &ages);
        if self.laid_out {
            let ctx = Ctx::new(*look, &kit, &self.faces, &self.free.found, &ages);
            for town in &mut self.towns {
                let mut groups = std::mem::take(&mut town.groups);
                for g in &mut groups { if shop::as_ever(&ctx, town, g, tray) { self.laid_out = false; } }
                town.groups = groups;
            }
        }
        let mut moved: Vec<passing::Moved> = std::mem::take(&mut self.later);
        let mut ended: Vec<(TownId, Option<TownId>)> = Vec::new();
        for call in &done.calls {
            match call {
                Call::Opened { owner: Party::Group(id), purse, store } => self.opened(look, &kit, *id, *purse, *store, tray),
                Call::TownGone { town, into } => ended.push((*town, *into)),
                Call::Built { for_whom: Party::Group(id), what, .. } | Call::GivenUp { for_whom: Party::Group(id), what, .. } => {
                    let id = self.now(*id);
                    if let Some(g) = self.group_mut(id) { roofs::built(look, g, what, matches!(call, Call::Built { .. })); }
                }
                Call::District { tract, from: Some(from), to } => {
                    match moved.iter_mut().find(|m| m.from == *from && m.to == *to) {
                        Some(m) => m.tracts.push(*tract),
                        None => moved.push(passing::Moved { from: *from, to: *to, tracts: vec![*tract] }),
                    }
                }
                // Whoever it was lent by has it in his own ledger from today.
                Call::NotPaid { to: Party::Group(id), lost, lent: Some(kind), .. } => {
                    let id = self.now(*id);
                    if let Some(g) = self.group_mut(id) { g.loses(look, placed::sort_of(*kind), *lost); }
                }
                Call::Stake { by, purse, town, coin, earns, parts, until, gains, whose, .. } => {
                    let whose = whose.map(|g| self.now(g));
                    if let Some(t) = self.towns.get_mut(town.index())
                        && coin.is_some()
                        && *parts > 0
                    {
                        let along = gains.as_ref().map_or(ByYear::NONE, |g| cost::along(look, g, *town).land);
                        // Whose the ground is goes through all the land, so it is asked once for all of them.
                        if along.is_some() { t.ground = cost::Ground::of(look, *town); }
                        t.askers.push(Asker { by: *by, purse: *purse, coin: *coin, lacks: *coin, earns: *earns, along, parts: *parts, m2: 0, whose, heard: look.day, until: *until });
                    }
                }
                Call::GroundForSale { by, purse, town, m2, coin, a_year, until, .. } => {
                    // In parts of a hundredth of a hectare or so: nobody buys a field by the pound.
                    let parts = (m2 / 100).clamp(1, 100_000) as u32;
                    if let Some(t) = self.towns.get_mut(town.index())
                        && coin.is_some()
                    {
                        t.askers.push(Asker { by: *by, purse: *purse, coin: *coin, lacks: *coin, earns: a_year.to_f64().0 / coin.to_f64(), along: ByYear::NONE, parts, m2: *m2, whose: None, heard: look.day, until: *until });
                    }
                }
                _ => {}
            }
        }
        // Where no town is on its way there was no ground for it, and nobody waits for one that begins there some day by itself.
        let known = self.towns.len();
        if !done.calls.iter().any(|c| matches!(c, Call::TownFounded { town } if town.index() >= known)) { self.awaited.clear(); }
        // Where the town itself goes all that is left of it goes at once.
        moved.retain(|m| !ended.contains(&(m.from, Some(m.to))));
        self.later = moved.extract_if(.., |m| m.to.index() >= known).collect();
        if !moved.is_empty() {
            self.districts(look, &kit, &moved, tray);
        }
        // Whoever lived on land that sells in a third town now has gone there. The others, and all
        // who lived in the town itself, go where it went.
        for (town, into) in ended { self.town_gone(look, town, into, tray); }
    }

    fn edit(&mut self, look: &Look, edit: &EditWhat, tray: &mut Tray) -> bool {
        match edit {
            EditWhat::People { town, people } => {
                let kit = self.kit(look);
                self.by_hand(look, &kit, *town, *people, tray);
                true
            }
            EditWhat::FoundTown { at, people } => {
                // `towns` founds it; who is to live there is kept until it stands on the board.
                if *people > 0 {
                    self.awaited.push((*at, *people));
                }
                false
            }
            _ => false,
        }
    }

    fn card(&self, look: &Look, thing: Thing) -> Option<Card> {
        let kit = self.kit.clone().unwrap_or_else(|| Arc::new(Kit::new(look.facts, look.givens)));
        telling::card(self, look, &kit, thing)
    }

    fn thinks(&self, look: &Look, who: Party) -> Vec<(String, f64)> {
        telling::thinks(self, look, who)
    }
    fn check(&self, look: &Look) -> Vec<String> {
        telling::check(self, look)
    }

    fn goes_by(&self, name: Name) -> Option<Option<Name>> {
        let Name::Party(Party::Group(id)) = name else { return None };
        let last = self.now(id);
        Some(self.group(last).map(|_| Name::Party(Party::Group(last))))
    }
    fn names(&self, each: &mut dyn FnMut(&base::leaves::Place, Name)) { base::leaves::names(self, each) }
    fn remembers(&self) -> &'static [(&'static str, &'static str)] {
        &[
            ("towns.groups.holds.placed", "a claim on somebody who has ended stands in the books until those are closed, within a year and a day"),
            ("towns.groups.holds.trust.town", "until a new family looks into its books, within the week, this is the first town of the country"),
            ("towns.went_to", "where people have moved to lately, and fewer of it every day"),
            ("towns.line.moved_to", "the same, as it is told"),
            ("towns.groups.holds.put_in", "what was put in waits sixty days for the share that it buys, and is forgotten then"),
        ]
    }
    fn keep(&self) -> Vec<u8> { base::keep::to_bytes(self) }
    fn fetch(&mut self, bytes: &[u8]) -> Result<(), Unreadable> { *self = base::keep::from_bytes(bytes)?; Ok(()) }
}

impl People {
    /// A purse and a store are there. On the first day some coin and food go into them.
    fn opened(&mut self, look: &Look, kit: &Kit, id: GroupId, purse: PurseId, store: StoreId, tray: &mut Tray) {
        let Some(place) = self.places.get(id).copied() else { return };
        // It moved in with somebody before its purse was ready.
        if place.into.is_some() { return; }
        // Whoever lets houses in another town has a purse there too. That is not this one.
        if look.books.purse(purse).home != place.town {
            return;
        }
        let warmth = self.towns[place.town.index()].warmth;
        let Some(g) = self.group_mut(id) else { return };
        if g.purse.is_some() {
            return;
        }
        (g.purse, g.store) = (Some(purse), Some(store));
        let who = Party::Group(id);
        if let Some(coin) = g.coming.first.take()
            && coin.is_some()
        {
            g.coming.coin_comes = Some(look.day + 1);
            tray.book(who, TAG_OPEN, BookAct::Coin { purse, coin });
        }
        let fed = std::mem::take(&mut g.coming.fed_first);
        if fed || !g.coming.given.is_empty() {
            // On new land everybody has brought food until his first corn is in. No two larders are equally full, or
            // everybody would be back at the market in the same week; but nobody has less than that.
            let full = look.chance.who(g.key).why("how full the larder is").between(1.0, 1.0 + look.given(&given::LARDERS_DIFFER));
            let mut gives = if fed { opening::larder(look, kit, &warmth, purse::mouths(g).max(g.heads() as f64 * 0.8), full) } else { Vec::new() };
            for (good, n) in std::mem::take(&mut g.coming.given) {
                match gives.iter_mut().find(|x| x.0 == good) {
                    Some(x) => x.1 += n,
                    None => gives.push((good, n)),
                }
            }
            if !gives.is_empty() {
                tray.book(who, TAG_OPEN, BookAct::Run { store, takes: Vec::new(), gives, why: Why::ByHand, rest: books::Rest::Usual });
            }
        }
    }

    /// The player lets people come to a town or leave it.
    fn by_hand(&mut self, look: &Look, kit: &Kit, town: TownId, people: i32, tray: &mut Tray) {
        if self.towns.get(town.index()).is_none_or(|t| t.gone) {
            return;
        }
        if people > 0 {
            let coin = look.given(&given::FIRST_COIN);
            self.newcomers(look, kit, town, people as u32, None, coin, tray);
        } else {
            let t = &mut self.towns[town.index()];
            let all: u32 = t.groups.iter().map(|g| g.heads()).sum();
            let part = people.unsigned_abs() as f64 / all.max(1) as f64;
            let now = town::year_of(look.day);
            for g in &mut t.groups {
                let luck = look.luck(g.key, "taken away by hand");
                g.take(now, |_| part, true, luck);
                g.tidy();
                g.days.touched = look.day;
            }
        }
        tray.tell(telling::by_hand(look, town, people));
    }
}
