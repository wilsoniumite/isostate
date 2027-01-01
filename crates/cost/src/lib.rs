//! What a thing costs, here, now, by the cheapest way known here; and what something is
//! worth (design pages 2 and 6, and the first and third row of "What has to be one
//! thing").
//!
//! Knows: how to add up. Reads recipes, prices, wages, rents, routes and what is known.
//! Does not know: anything of its own. It has no memory; the same look gives the same
//! answer.
//! Promises: every price asked by a maker, every bill for something built, every
//! founder's sum and every card uses these sums and no others. Each comes apart into
//! goods, fuel, wages, ground, wear, waiting and carriage, and the parts add up.
//!
//! The chain closes over time and not in one go: goods that go in are taken at the
//! price of the place, or at their own cost where nobody sells them.
//!
//! # How it stays cheap
//!
//! [`of_town`] works out what every good costs in one town, once a week, and the world puts
//! that on the board. It is the packed table that all other sums read: a run, a wall or an
//! hour of digging looks a good up there and never follows its chain again. What else has
//! to be known of a town (the wage of a trade nobody was hired for, where a good that is
//! not sold here is fetched from, what each part of a building costs) is worked out when
//! somebody first asks on a day and read by everybody else until night. See `page.rs`.
//!
//! # Those who do without
//!
//! Not everybody uses all that his town knows. A sum can be asked for somebody who has not taken to
//! some ideas ([`RunAsk::but`]), and `taking` says how likely he is to take to them within a year.
//!
//! # What keeps it calm
//!
//! * A cost is made of prices and never of last week's costs, so costs cannot push one
//!   another up in a ring.
//! * What has no way to be begun has no cost. None travels up the chain by itself: without
//!   ore no iron, without iron no rail.
//! * Work always has a wage ([`wage`]), and hands can always do what a machine does. So a new
//!   trade or a missing engine never stops a sum.
//! * A machine takes over at the wage at which it costs the same as hands. There a cost
//!   bends and does not jump.

mod acres;
mod ahead;
mod along;
mod beds;
mod bill;
mod dams;
mod drinks;
mod feed;
mod flood;
mod food;
pub mod given;
mod ground;
mod hands;
pub mod hiring;
mod kept;
mod lent;
mod line;
pub mod more;
pub mod masters;
mod packed;
mod page;
pub mod parts;
pub use parts::Part;
mod power;
pub mod roll;
mod run;
pub mod saving;
pub use saving::{least_deed, of_today};
mod sending;
mod sum;
mod taking;
mod town;
mod trust;
mod whole;
mod worth;
mod year;

pub use ahead::{holds_until, lays_in, part_had, runs_short};
pub use along::{Along, Ground, along, would_put_in};
pub use beds::{Bed, Sleeps, beds, not_let, tenants_go};
pub use dams::{DamFor, DamSite, Lake, Plant, best_dam, dam_at, dam_kw, fall_behind, lake, runs_past};
pub use drinks::{Drinks, TownLake, lifts_m3_s, town_drinks, town_lake};
pub use feed::{Feed, Puller, counts_for, days_to_keep, feed, pullers, scraps};
pub use flood::{Low, bank_of, bridge_hurt, bridges, flooded_sites, flooded_streets, low_streets, river_takes, wet_house, wet_wear};
pub use food::{eaten_at_home, fills_at_home, food_in, ground_at_home};
pub use given::{BAD_DEBTS, BLUNT, EATS, FETCHES_HOURS, FIRST_WAGE, GIVENS, HOUR_RIDING, HOUR_WALKING, LEARNING, LOSES_SAFE, LOSES_VENTURE, MAKES_DO, MINE_REACH, PUBLIC_WAITS, PUT_OFF, ROOM_M3, SAVERS_ASK, SEASON_MONTHS, STANDS_OUT, TRUST_DAYS, WAITING, WALKS_KMH, WORKED_DAY, WRONG_HAND, YEAR_HOURS};
pub use kept::{a_room, if_kept, lies, room_comes_for, wastes};
pub use lent::{by_anybody, lent};
pub use line::{Prices, bridge_for, may_force, slopes};
pub use power::{Engine, Turner};
pub use sending::{Sends, sends_for};
pub use run::{blunt, fleeting, helps, is_dam, needed};
pub use year::{DayHours, WORK_DAYS, by_daylight, day_hours, day_hours_on, under_law, usual_day, usual_year, year, year_hours, year_on};
pub use town::ONE_MARKET;
pub use taking::{Gain, LIKED, PLANNED, all_had_for, changes_land, comes_in_a_good, draws, first_pace, had_for, has_thought_of, homes_say, machine_pays, newest, pace, pace_with, share_after, takes_to_it, usual_pace};
pub use town::left_over;
pub use whole::knows_since_today;
pub use trust::{Buyer, InHand, OnTrust, Seller, both_ways, buyer, card_on_trust, in_trade, let_have, pays_late, seller, stand, stood_since, takes_word, turns_to_coin, waits, waits_at_most};

use base::*;
use board::{CostLine, CostParts, Look};
use facts::{Build, BuildPart, Catalogue, Measure, PartWay, Task, Travels};
use land::{GroundWork, Plot, PlotWant};
use serde::{Deserialize, Serialize};
use sum::{Patience, Size, gather};
use town::{Shelf, with};

/// A viaduct is written at several heights. All the builds that whoever asks for this one
/// reckons between, itself among them.
pub fn heights(all: &Catalogue, build: BuildId) -> Vec<BuildId> {
    let usual = Givens::default();
    packed::rungs(all, &usual, build).into_iter().map(|r| r.1).collect()
}

/// Lists who sells what where, for all sums of this look. Whoever is about to have many do
/// sums at once calls it first; without it the first who asks makes the list and the others
/// wait. It changes no answer.
pub fn make_ready(look: &Look) { page::of(look).make_ready(look) }

/// The cost of every good in one town, for its line on the board. Posted once a week,
/// each town on a day of its own.
///
/// Towns can be done at the same time. What they have in common (who sells what where) is
/// worked out by the first and read by the others.
pub fn of_town(look: &Look, town: TownId) -> Vec<CostLine> {
    with(look, town, whole::of_town)
}

/// What an hour of a task costs where a machine may take part of it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Hour {
    /// Pounds for an hour's worth of the work, the best mixture.
    pub cost: f64,
    /// Hours of hands still in it, and which helper does the rest.
    pub hands: f64,
    pub helper: Option<u32>,
    /// The wage at which the next helper would pay: how near a machine stands.
    pub gives_way_at: Option<f64>,
}
/// For somebody who has so much of this work that a machine is never idle, or who hires it
/// for the hour. A small works pays more: [`run`] reckons with whole machines.
pub fn hour(look: &Look, town: TownId, trade: TradeId, task: Task, patience: f64) -> Hour {
    with(look, town, |t| {
        let kind = t.packed.general(trade, task);
        let mix = hands::mix(&t.reckon(Patience::new(patience)), kind, f64::INFINITY, t.wheels(), |_, _, _| {});
        Hour { cost: mix.cost.total(), hands: mix.hands, helper: mix.helper, gives_way_at: mix.next }
    })
}

/// How much more or less a plant does in a year at a place than where its recipe was written: one
/// that lives by the sun or the wind does as many runs as the sky there gives. 1 for all others.
pub fn by_sky(look: &Look, at: Spot, recipe: RecipeId) -> f64 {
    let Some(sky) = look.facts.recipes.get(recipe).and_then(|r| r.sky).filter(|s| s.hours > 0.0) else { return 1.0 };
    let Some(tract) = look.land.tract_at(at) else { return 1.0 };
    let hours = match sky.by {
        facts::raw::SkyGives::Sun => look.land.sun_hours(tract, look.givens),
        facts::raw::SkyGives::Wind => look.land.wind_hours(tract, look.givens),
    };
    hours / sky.hours
}

/// Of what a pledge would fetch, the part that a lender can count on: all of it where a court makes
/// people pay and hand over, and less where none sits.
pub fn by_court(look: &Look) -> f64 {
    1.0 - look.given(&given::NO_COURT) * (1.0 - look.board.treasury.court as f64).clamp(0.0, 1.0)
}

/// Does the law keep this work for people here? Then no machine takes any of it (design page 12).
pub fn kept(look: &Look, town: TownId, trade: TradeId, task: Task) -> bool {
    look.board.effects.keeps(town, &look.facts.trades[trade].name, Some(task))
}

/// May a thing be used that does without these trades altogether: a lorry without a driver, a
/// lesson without a teacher? Not where the law keeps their work for people.
pub fn may_spare(look: &Look, town: TownId, spares: &[TradeId]) -> bool {
    !spares.iter().any(|t| look.board.effects.keeps(town, &look.facts.trades[*t].name, None))
}

/// What whoever holds the ground gets of the price at the pit, as a share: by the custom of the
/// ore, or by the usual one.
pub fn royalty(look: &Look, ore: OreId) -> f64 {
    look.facts.ores.get(ore).and_then(|o| o.royalty).unwrap_or_else(|| look.given(&given::ROYALTY)).clamp(0.0, 0.9)
}

/// Pounds for an hour of a trade in a town, and the one answer to that question: what it goes for here, where at least
/// one hand was taken on in the last month ([`a_whole_hand`]); what those would come for who stand there without work; what was paid
/// here in the last years; where the town cannot say, the same of the nearest town by the road that can;
/// and where nobody anywhere has or wants such work, a labourer's hour here and what
/// the years of learning are worth. Before anybody was paid at all, the [`FIRST_WAGE`].
pub fn wage(look: &Look, town: TownId, trade: TradeId) -> f64 {
    page::of(look).sheet(look, town).wages[trade.index()]
}
/// Has a town taken on a hand of a trade in the years that it remembers? If not, what stands on its board for an hour of it is what somebody gave for a crumb.
pub fn is_hired(look: &Look, town: TownId, trade: TradeId) -> bool { town::line(look, town, look.facts.find.trade_ware[trade]).is_some_and(|l| town::hired_in_earnest(l, page::of(look).hand)) }
/// The same for whoever asks it of several trades at once: the sheet of the day is looked for once.
pub fn wages<R>(look: &Look, town: TownId, asks: impl FnOnce(&dyn Fn(TradeId) -> f64) -> R) -> R {
    let page = page::of(look);
    let wages = &page.sheet(look, town).wages;
    asks(&|trade| wages[trade.index()])
}

/// Hours of hands in a town that so much of something would stand in for which only helps by the hour ([`helps`]), less those
/// who mind it: what whoever gets none of it does himself.
pub fn stands_in_for(look: &Look, town: TownId, good: GoodId, much: f64) -> f64 { with(look, town, |t| run::stands_in_for(t, good, much)) }

/// Pounds for the hand tools that so many hours of work use up in a town, where no recipe has them already.
pub fn kit(look: &Look, town: TownId, hours: &[(TradeId, f64)]) -> f64 {
    look.facts.kit_worn(hours).map_or(0.0, |(good, worn)| worn * to_have(look, town, good).unwrap_or(0.0))
}

/// Pounds that an hour in a seat is worth to somebody who earns so much in an hour, and how many
/// times as much one on foot. There is one answer, for whoever sells a seat, lays a line or lets a
/// house at the edge of a town.
pub fn travel_hour(look: &Look, wage: f64) -> f64 { wage * look.given(&given::HOUR_RIDING) }
pub fn weary(givens: &Givens) -> f64 { givens.get(&given::HOUR_WALKING) / givens.get(&given::HOUR_RIDING).max(1e-6) }

/// Hours more that a kilometre between houses takes somebody who makes so many kilometres an hour between
/// the fields. A cart and a walker go no slower there, so before there were motors nobody lost anything by
/// going through a town.
pub fn slower_among(givens: &Givens, km_an_hour: f64) -> f64 { (1.0 / givens.get(&given::STREET_KMH).max(0.1) - 1.0 / km_an_hour.max(0.1)).max(0.0) }

/// Hours for which people are out of the house on the way to somewhere, by whatever they go: to work,
/// to market, to school, to their kin and for pleasure. When ways become faster they go further, and are
/// not home any sooner. The number stands with the other wants in the facts.
pub fn hours_out(all: &Catalogue) -> ByYear<f64> { ByYear::of(all.wants.iter().map(|(_, w)| w.hours).fold(0.0, f64::max)) }

/// Pounds that a kilometre costs whoever goes about in a town and its country, to somebody who earns
/// so much in an hour: his time and what he gives for it, as people there really go, some on foot and
/// some on wheels ([`board::About`]).
pub fn about_km(look: &Look, town: TownId, wage: f64) -> f64 {
    let about = look.board.living.get(town).map(|l| l.about).filter(|a| a.kmh > 0.0);
    let on_foot = look.given(&given::HOUR_WALKING) / look.given(&given::WALKS_KMH).max(0.1) * wage;
    let Some(a) = about else { return on_foot };
    let hour = maths::lerp(look.given(&given::HOUR_WALKING), look.given(&given::HOUR_RIDING), a.rides as f64);
    // Nobody has to take a seat.
    (hour * wage / a.kmh as f64 + a.pays as f64).min(on_foot)
}

/// What those of a town ask for a year of a pound that they put into somebody's venture ([`board::LivingLine::partners_ask`]).
/// A town knows that of its own people. Where nobody has coin, what is usual.
pub fn partners_ask(look: &Look, town: TownId) -> f64 {
    look.board.living.get(town).map(|l| l.partners_ask as f64).filter(|asks| *asks > 0.0).unwrap_or_else(|| look.given(&WAITING))
}

/// What somebody who builds asks for a year's waiting, as far as anybody else can know it. A
/// council or the government pledges its taxes and waits for less than others.
pub fn patience_of(look: &Look, who: Party) -> f64 {
    look.given(if matches!(who, Party::Council(_) | Party::State) { &PUBLIC_WAITS } else { &WAITING })
}

/// The cheapest fuel hot enough, and pounds for so much heat.
///
/// Fuels that are named are believed: whoever wrote the recipe knew the furnace. Where none
/// is named, anything serves that gets as hot as is asked.
pub fn heat(look: &Look, town: TownId, mj: f64, celsius: f64, fuels: &[GoodId]) -> Option<(GoodId, f64)> {
    let all = look.facts;
    let list = if fuels.is_empty() {
        let hot = all.goods.iter().filter(|(_, g)| g.burns.is_some_and(|b| b.reaches_c >= celsius)).map(|(id, _)| id);
        packed::burning(all, hot)
    } else {
        packed::burning(all, fuels.iter().copied())
    };
    with(look, town, |t| power::fire(t, &list)).map(|(good, each, _)| (good, each * mj.max(0.0)))
}

/// The cheapest thing that turns wheels here, and pounds for a kilowatt hour. `river`
/// is the fall and flow at hand, in kilowatts.
///
/// With `electric`, what only a wire can give: current at its price here, or at what it
/// would cost to make it oneself.
pub fn power(look: &Look, town: TownId, electric: bool, river_kw: f64, patience: f64) -> Option<(board::Power, f64)> {
    with(look, town, |t| {
        if electric {
            return run::current(t, t).map(|(_, mwh)| (board::Power::Wire, mwh / 1000.0));
        }
        power::wheels(&t.reckon(Patience::new(patience)), f64::INFINITY, river_kw, f64::INFINITY).map(|w| (w.by, w.cost.total()))
    })
}

/// Everything that turns a wheel in a town, and what a kilowatt hour of it costs whoever keeps it turning.
pub fn turners(look: &Look, town: TownId) -> Vec<Turner> { with(look, town, |t| power::turners(&t.reckon(t.waiting))) }

/// What an hour of a trade costs in a town ([`wage`]), and who says so.
pub fn paid_from(look: &Look, town: TownId, trade: TradeId) -> (f64, &'static str) {
    let hand = page::of(look).hand;
    let seen = town::line(look, town, look.facts.find.trade_ware[trade]);
    let whence = match seen {
        Some(l) if l.sold.0.to_f64() >= hand => "taken on",
        Some(l) if l.next.is_some() && town::left_over(l) >= hand => "standing there",
        Some(l) if town::hired_in_earnest(l, hand) => "the last years",
        _ if page::of(look).payers(look, trade).is_empty() => "learning",
        _ => "the next town",
    };
    (wage(look, town, trade), whence)
}

/// Pounds for one measure of a good brought into a town: its price there, or its cost
/// where nobody sells it, or its price elsewhere and the way; the last also where only a crumb of it was sold, and for more.
///
/// Of the last two the lesser. That a town could make steel in a pit in the ground does not
/// keep anybody there from sending for it.
pub fn to_have(look: &Look, town: TownId, good: GoodId) -> Option<f64> {
    town::in_earnest(look, town, good).or_else(|| {
        let had = with(look, town, |t| t.had(good));
        had.can().then_some(had.each)
    })
}

/// The least of a good that anybody sends for: one horse, one cart, a sack of corn, a cartload of coal, stone or hay. The books may move a hundredth of a horse in a week, since
/// a street of families has one between them. But where less than one is sold in a month there is no price by which others could go: a builder whose
/// oven waited for forty kilograms of gypsum gave 342 pounds a tonne for them, and merchants bought five tonnes on the strength of it.
pub fn a_whole_one(facts: &Catalogue, givens: &Givens, good: GoodId) -> f64 {
    let g = &facts.goods[good];
    if g.measure == Measure::Piece { return 1.0; }
    if g.weight_t <= 0.0 { return 0.0; }
    // What is dug, felled or mown and thrown on a cart is fetched by the cart.
    givens.get(if g.travels == Travels::Loose && facts.find.raw[good] { &given::LOAD_T } else { &given::SACK_T }) / g.weight_t
}

/// The same of an hour of somebody's work, which is sold by the hours a day under one promise: one hand, for as long as people work in a day. A master who sends for a
/// fitter for an hour to mend a pump gives what he has to, and what he gave is no wage: in the country of 1854 fitters
/// were remembered at 91 pounds an hour in one town and at half a pound in the middle one, a labourer at 0.046, and every engine was reckoned by that.
pub fn a_whole_hand(givens: &Givens, board: &board::Board) -> f64 { year::usual_day(givens, board) }

/// Could somebody who builds in a town lay hands on a good within a season: is it sold there or
/// within reach, or could somebody there make it with what stands there today, and are those who wait for
/// it already served by then? What costs a reckoned sum and is nowhere to be had says no.
pub fn is_to_be_had(look: &Look, town: TownId, good: GoodId) -> bool {
    with(look, town, |t| t.soon(good))
}

/// The same without the line: is it known here as a thing that is sold? Seed of a kind that others were quicker
/// to buy is still one that a farmer can plan with.
pub fn is_sold_or_made(look: &Look, town: TownId, good: GoodId) -> bool { with(look, town, |t| t.sold_or_made(good)) }

/// Months until somebody who asks today would have so much of a good: what the joiner says who is asked when he could
/// have the doors done. All who wait for some already come first, or `ahead` where whoever asks knows that they
/// will want more than they have asked for yet. Infinite where nobody sells or makes any.
pub fn months_to_have(look: &Look, town: TownId, good: GoodId, much: f64, ahead: f64) -> f64 {
    with(look, town, |t| if t.sold_or_made(good) { t.months_for(good, much, ahead) } else { f64::INFINITY })
}

/// How much of a good somebody could have in a town within so many months who gives no more than so many pounds for a measure: what stood unsold at the last market but for
/// what is his `own`, and what is sold in that time; and how much lies unsold in the town from which most of it could be brought. For whoever takes what there is and does the
/// rest otherwise: a farmer who has to plough, a carrier who chooses his beasts. That somebody once named a price is none of it.
pub fn for_sale(look: &Look, town: TownId, good: GoodId, months: f64, pounds: f64, own: f64) -> [f64; 2] { with(look, town, |t| t.for_sale(good, months, pounds, own)) }

/// Years for which a beast of work serves whoever drives it. None for what is no beast: that
/// is burnt or eaten by the hour, and gone.
///
/// A list of what an hour of a team takes names both in one breath, oats and a small part of a
/// horse. But a team without oats stands still today, and one without a young horse to follow
/// it goes on for years. So beasts stand in the yard, as many as wear out in that time.
pub fn works_years(look: &Look, good: GoodId) -> Option<f64> {
    let g = &look.facts.goods[good];
    (g.travels == Travels::OnFoot).then(|| if g.lasts_years > 0.0 { g.lasts_years } else { look.given(&given::BEAST_WORKS) })
}

/// Pounds that somebody gets for a measure of a good here: its price, or what another town
/// pays less the way there. Nought for what nobody wants.
pub fn fetches(look: &Look, town: TownId, good: GoodId) -> f64 {
    with(look, town, |t| t.fetches(good))
}

/// One run of a recipe, somewhere in particular and by somebody in particular.
#[derive(Clone, Debug)]
pub struct RunAsk<'a> {
    pub recipe: RecipeId,
    pub town: TownId,
    /// Runs a year that are planned, and the size of the plant: decides overseers and
    /// how much of the plant falls on each run. Nought: as many as the plant can do.
    pub runs_a_year: f64,
    pub size: f64,
    /// 1 is as well as the recipe says, and the gifted are a little over it; None takes the town's.
    pub skill: Option<f64>,
    /// Ideas that the town knows and this maker has not taken to yet: he does without their
    /// machines.
    pub but: &'a [IdeaId],
    pub patience: f64,
    pub river_kw: f64,
    /// Ground rent, if it is known for this very plot.
    pub ground: Option<ByYear<f64>>,
    /// Leave out the plant, the ground and the waiting: what a run costs whoever has the
    /// plant already.
    pub only_run: bool,
    /// The engines that turn its wheels today, if any stand there, and how large a part of those that it takes.
    pub has: &'a [(GoodId, f64)],
    /// Engines and fuels that he has asked for in vain: he turns his wheels with something else.
    pub lacks: &'a [GoodId],
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RunCost {
    /// Pounds for one run, and its parts. The parts add up to `whole` and `beside`
    /// together: they are what is paid, before anything is sold.
    pub whole: f64,
    pub parts: CostParts,
    /// What the by-products bring in, already taken off `whole`. Where they bring more than
    /// the run takes, `whole` is below nought.
    pub beside: f64,
    /// Pounds for one measure of the main product. Never less than picking it up.
    pub each: f64,
    /// What a run takes, as it would really be done here: fuel, tools, and the wear of the
    /// machines that help (so many thousandths of a loom) are on the list. The plant is not;
    /// it is mended by whoever owns it.
    pub takes: Vec<(GoodId, f64)>,
    pub hands: Vec<(TradeId, f64)>,
    pub fuel: Option<GoodId>,
    pub power: Option<board::Power>,
    /// What turns the wheels, for whoever has to buy it whole. Its wear, its fuel and those who mind it stand among `takes` and `hands` as well.
    pub engines: Vec<Engine>,
}
/// None when something it takes cannot be had here at any price.
///
/// Also when it is forbidden, or when nobody here knows how and `skill` is left open.
pub fn run(look: &Look, ask: &RunAsk) -> Option<RunCost> {
    with(look, ask.town, |t| run::run(t, ask, None, false))
}
/// The same in a plant that stands, whose grate was built for one fuel. It burns that,
/// however cheap another has become, and something else only where its own is not to be had.
pub fn run_burning(look: &Look, ask: &RunAsk, fuel: GoodId) -> Option<RunCost> {
    with(look, ask.town, |t| run::run(t, ask, Some(fuel), false))
}
/// The same in a house whose crew is hired apart, whatever is done in it and however little: a school has its caretaker, and a run is
/// what teachers do there. Whoever oversees them all is in it, as far as nobody of the crew does that.
pub fn run_in_house(look: &Look, ask: &RunAsk) -> Option<RunCost> {
    with(look, ask.town, |t| run::run(t, ask, None, true))
}
/// Pounds for those who mind a plant whatever it makes, and however little.
pub fn crew(look: &Look, town: TownId, build: BuildId, size: f64) -> ByYear<f64> {
    let Some(b) = look.facts.builds.get(build) else { return ByYear::NONE };
    let grows = bill::crew_grows(b.kind, &sum::Size::new(size));
    ByYear::of(wages(look, town, |wage| b.crew.iter().map(|h| h.hours * wage(h.trade)).sum::<f64>()) * grows)
}
/// Every fuel that a run of a recipe could be fired with in a town, in a plant of that size: measures of it for one run, and pounds for those.
pub fn fires(look: &Look, town: TownId, recipe: RecipeId, size: f64) -> Vec<(GoodId, f64, f64)> { with(look, town, |t| run::fires(t, recipe, size)) }

/// A machine that whoever builds has on the ground for a while. It is hired: they pay what
/// it costs to have it there, and nothing waits for it. Where nobody has one, hands do the
/// same.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Hired {
    pub machine: GoodId,
    /// How much of a machine is worn away by the job, repairs and all. So much of it stands
    /// among the goods of the bill as well.
    pub worn: f64,
    /// Pounds for it: that wear, and the waiting of whoever owns it. What it burns and who
    /// minds it are on the bill like everything else.
    pub coin: f64,
    /// Whose work it takes over, and how many hours of it.
    pub instead: (TradeId, f64),
}

/// Everything a thing built takes, by the cheapest ways known, and what it comes to.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Bill {
    /// With the fuel and the wear of the builders' machines.
    pub goods: Vec<(GoodId, f64)>,
    /// Which of the goods are no more than the wear of a hired machine. Whoever draws up a
    /// list of what has to lie in the yard takes these off it and pays the hire.
    pub hired: Vec<Hired>,
    pub hours: Vec<(TradeId, f64)>,
    /// Pounds for all of it, goods and hours included, and what those hours use up of spades and trowels, which follows from them
    /// ([`facts::Catalogue::kit_worn`]) and stands on no line. The parts add up to it. Interest on
    /// the owner's money while it is being built is not in it: how long to wait is for
    /// [`Hope`] to say.
    pub coin: f64,
    pub parts: CostParts,
    pub months: f64,
    /// Pounds to keep it up: each part anew when it is worn out, and for roads,
    /// houses and public buildings whoever minds them. The crew of a plant is in [`run`].
    pub upkeep: ByYear<f64>,
    /// What of that is for whoever minds it. The owner of a public house hires those himself, and the menders ask for the rest.
    pub minding: ByYear<f64>,
    /// In which of its ways each part is made, for the menders, the picture and the card.
    pub made_of: Vec<(String, facts::Made)>,
    /// What some parts would rather have been made of: good, how much, and the pounds for
    /// one at which it would be as cheap to own as what is there. Nobody has it for sale, so
    /// nothing was planned with it, and it is not among the goods. Whoever builds asks for it at
    /// the market all the same: that is how somebody comes to make it.
    pub rather: Vec<(GoodId, f64, f64)>,
}
impl Bill {
    /// One thing after another: the months add up as well.
    pub fn add(&mut self, other: &Bill) {
        self.goods.extend_from_slice(&other.goods);
        gather(&mut self.goods);
        self.hired.extend_from_slice(&other.hired);
        bill::gather_hired(&mut self.hired);
        self.hours.extend_from_slice(&other.hours);
        gather(&mut self.hours);
        self.coin += other.coin;
        let (a, b) = (&mut self.parts, &other.parts);
        a.goods += b.goods;
        a.fuel += b.fuel;
        a.wages += b.wages;
        a.ground += b.ground;
        a.wear += b.wear;
        a.waiting += b.waiting;
        a.carriage += b.carriage;
        self.months += other.months;
        self.upkeep += other.upkeep;
        self.minding += other.minding;
        for part in &other.made_of {
            if !self.made_of.contains(part) {
                self.made_of.push(part.clone());
            }
        }
        self.rather.extend_from_slice(&other.rather);
    }
    /// So many of the same, side by side: they take no longer than one.
    pub fn times(&self, n: f64) -> Bill {
        let much = |list: f32| (list as f64 * n) as f32;
        let p = &self.parts;
        Bill {
            goods: self.goods.iter().map(|(g, a)| (*g, a * n)).collect(),
            hired: self
                .hired
                .iter()
                .map(|h| Hired { worn: h.worn * n, coin: h.coin * n, instead: (h.instead.0, h.instead.1 * n), ..*h })
                .collect(),
            hours: self.hours.iter().map(|(t, h)| (*t, h * n)).collect(),
            coin: self.coin * n,
            parts: CostParts {
                goods: much(p.goods),
                fuel: much(p.fuel),
                wages: much(p.wages),
                ground: much(p.ground),
                wear: much(p.wear),
                waiting: much(p.waiting),
                carriage: much(p.carriage),
            },
            months: self.months,
            upkeep: self.upkeep * n,
            minding: self.minding * n,
            made_of: self.made_of.clone(),
            rather: self.rather.iter().map(|(g, a, each)| (*g, a * n, *each)).collect(),
        }
    }
}
/// None when something it needs is not known or not to be had.
///
/// Each part is of the material that is cheapest to own at the usual patience ([`WAITING`]):
/// by what it comes to for each year that it lasts, and not by its price alone.
pub fn build(look: &Look, town: TownId, build: BuildId, size: f64) -> Option<Bill> {
    with(look, town, |t| bill::bill(t, build, size, 1.0, &t.waiting))
}
/// The same for somebody with a patience of their own ([`patience_of`]). Whoever waits
/// gladly builds of what lasts.
pub fn build_by(look: &Look, town: TownId, build: BuildId, size: f64, patience: f64) -> Option<Bill> {
    with(look, town, |t| bill::bill(t, build, size, 1.0, &Patience::new(patience)))
}
/// The metres that a shaft of a mine goes deeper than its bill in the facts knows, before the
/// first tonne: digging, lining and the months that takes. Nothing for what is dug from above.
pub fn shaft(look: &Look, town: TownId, build: BuildId, size: f64, deep_m: f64) -> Option<Bill> {
    with(look, town, |t| bill::shaft(t, build, size, deep_m))
}
/// How deep whoever begins a mine in a town could wind, with the ropes that are known and to be had
/// there. A rope hangs by its own strength, and past a certain depth it can only just hold itself;
/// which depth that is follows from what it is made of. No end for what has no rope.
pub fn winds_to(look: &Look, town: TownId, build: BuildId) -> f64 { winds(look, town, build, None) }
/// Can a mine that winds from one depth go on from another? It has a rope. Nobody sends the hands
/// home because the ropewalk has none to sell this month. Which rope it is nobody has written down:
/// it is taken to be the weakest of those known that reaches where it winds from today. Only where
/// the ore goes deeper than that one bears does it take a better, and that has to be had.
pub fn winds_on(look: &Look, town: TownId, build: BuildId, from_m: f64, to_m: f64) -> bool { to_m <= winds(look, town, build, Some(from_m)) }
fn winds(look: &Look, town: TownId, build: BuildId, from_m: Option<f64>) -> f64 {
    let Some(b) = look.facts.builds.get(build).filter(|b| b.mine.is_some_and(|m| m.worked == facts::Worked::Shaft)) else { return f64::INFINITY };
    let bears = |w: &PartWay| {
        let m = look.facts.materials.get(w.material?)?;
        Some(m.pull * 1.0e6 / (m.density * EARTH_PULL * look.facts.gravity.max(0.01)) * look.given(&given::ROPE_BEARS))
    };
    let reach = |p: &BuildPart| {
        let known: Vec<(f64, &PartWay)> = p.ways.iter().filter(|w| w.knows.iter().all(|i| look.board.knows(town, *i))).filter_map(|w| Some((bears(w)?, w))).collect();
        let has = from_m.and_then(|from| known.iter().map(|w| w.0).filter(|m| *m >= from).min_by(f64::total_cmp));
        let new = known.iter().filter(|(_, w)| w.goods.iter().all(|(g, _)| is_to_be_had(look, town, *g))).map(|w| w.0).fold(0.0, f64::max);
        has.unwrap_or(0.0).max(new)
    };
    b.parts.iter().filter(|p| p.name.contains("rope")).map(reach).fold(f64::INFINITY, f64::min)
}
/// Newtons a kilogram.
const EARTH_PULL: f64 = 9.81;
/// Years that a part stands when it is made in this way. Where its entry does not say, it
/// lasts as long as its material does, and no longer than its use lets it: a furnace is
/// relined every few years, whatever firebrick could bear elsewhere.
pub fn lasts(all: &Catalogue, part: &BuildPart, way: &PartWay) -> f64 {
    let material = way.material.and_then(|m| all.materials.get(m)).map(|m| m.lasts).filter(|years| *years > 0.0);
    let usual = material.map_or(part.years, |years| if part.years > 0.0 { years.min(part.years) } else { years });
    (if way.years > 0.0 { way.years } else { usual }).max(0.1)
}
/// Years after which a house or a hall falls when nobody mends it. The roof goes first, and what
/// stands without a roof does not stand long.
pub fn stands_unmended(look: &Look, build: BuildId, material: Option<MaterialId>) -> f64 {
    let Some(b) = look.facts.builds.get(build) else { return look.given(&given::OPEN_YEARS) };
    let years = |p: &BuildPart| p.ways.iter().find(|w| material.is_some() && w.material == material).or(p.ways.first()).map_or(p.years, |w| lasts(look.facts, p, w));
    // What keeps the rain out: the cover, else whatever of the roof goes first, else the walls.
    let roof = b.parts.iter().filter(|p| p.name.contains("cover")).map(years).reduce(f64::min);
    let roof = roof.or_else(|| b.parts.iter().filter(|p| p.name.contains("roof")).map(years).reduce(f64::min)).or_else(|| b.parts.first().map(years)).unwrap_or(0.0);
    roof * look.given(&given::UNMENDED) + look.given(&given::OPEN_YEARS)
}
/// The part of those who live in one way who have the house they live in for their own on the first day: `farms`
/// says that they live from ground they hold, and not from hire.
///
/// In 1750 a third of the price had to lie on the table. Where a society of builders or a law asks for less so many
/// more could pay it, and have.
pub fn owns_first(look: &Look, town: TownId, lives: board::LivesOn, farms: bool) -> f64 {
    use board::LivesOn::*;
    let givens = look.givens;
    let down = house_down(look, town);
    let more = givens.get(&given::ON_THE_DAY) / down.max(0.01);
    let first = match lives {
        // The house goes with the ground, whoever has that: nobody pays for it by itself.
        Land if farms => 1.0,
        Land => givens.get(&given::OWN_LAND),
        Shopwork => givens.get(&given::OWN_SHOP),
        Office => givens.get(&given::OWN_DESK),
        Business => givens.get(&given::OWN_BUSINESS),
        Savings => givens.get(&given::OWN_OLD),
        // Whoever lives from the rent of houses pays none.
        Property => 1.0,
        Study => 0.0,
    };
    (first * more).min(if first >= 1.0 { 1.0 } else { given::MOST_OWN })
}

/// Of the price of a house, what whoever buys it to live in has to pay on the day.
pub fn house_down(look: &Look, town: TownId) -> f64 {
    ["home.down", "law.home_down"].into_iter().filter_map(|x| look.board.effects.to(Some(town), x, None)).fold(look.given(&given::ON_THE_DAY), f64::min).clamp(0.0, 1.0)
}

/// Rooms in one house of a kind that was built so many storeys high. The facts give a house at
/// its usual height, the middle of its storeys, and more storeys are more of the same.
pub fn rooms_in(all: &Catalogue, build: BuildId, storeys: u8) -> f64 {
    let Some(b) = all.builds.get(build) else { return 0.0 };
    let lo = b.storeys[0].max(1) as f64;
    let hi = (b.storeys[1] as f64).max(lo);
    b.rooms * storeys.max(1) as f64 / ((lo + hi) / 2.0)
}

/// What a loan of a kind is lent at round about, as a yearly rate: the least that a bank with
/// coin in its till asks for the next pound, here or in a town that can be reached. None where
/// no bank has any to lend.
///
/// Whoever needs coin asks this before they say how much they would give for it. However much a
/// plan should bring in, nobody pays six times what the bank of the next town asks.
pub fn lends_at(look: &Look, town: TownId, kind: facts::LoanKind) -> Option<f64> {
    let routes = look.board.routes.get(town);
    let near = |there: TownId| there == town || routes.and_then(|r| r.loads.get(there)).is_some_and(|r| r.is_some());
    let kind = facts::Ware::LOANS.iter().position(|k| *k == kind)?;
    let banks = look.board.banks.iter().filter(|(_, b)| b.serves() && b.own.is_some() && b.till.is_some() && near(b.town));
    banks.map(|(_, b)| b.asks[kind] as f64).filter(|a| *a > 0.0).min_by(f64::total_cmp)
}
/// The most that a house which owns so much has out with one and the same borrower, whatever he brings.
pub fn to_one_name(look: &Look, owns: Coin) -> f64 { owns.to_f64().max(0.0) * look.given(&given::ONE_NAME) }

/// What banks would put into one thing that is built in a town, however large it is and however good: the ones there and those of the other
/// towns from which a road leads there, each no more than it lends to one name. Those elsewhere send at once no more than half of what lies
/// in their till (`banks::together`). Whoever draws up a plan goes by this, and the banker who reads it by the same, or
/// companies are founded that no lender may give what they were founded on.
pub fn lent_to_one(look: &Look, town: TownId) -> f64 {
    let kind = facts::Ware::LOANS.iter().position(|k| *k == facts::LoanKind::Venture).unwrap_or(0);
    // A house that lends on no such thing today, or would have to ask more than the law lets it for the ride, puts nothing in.
    let lends = |b: &board::BankLine| b.serves() && b.lends[kind] > 0.0 && bank_asks(look, b.town, b.asks[kind] as f64, town).is_some();
    look.board.banks.iter().filter(|(_, b)| lends(b)).map(|(_, b)| (b.till.to_f64() * if b.town == town { 1.0 } else { 0.5 }).min(to_one_name(look, b.own))).sum()
}

/// On which of the two days of loans whoever has something built asks for one. What is built for all stands on what taxes bring, and walls with rooms
/// in them and drained land are as good as sold; anything else has to earn first what it is to pay.
pub fn lent_on_as(for_whom: Party, what: &board::ProjectWhat) -> facts::LoanKind {
    use board::ProjectWhat::{Farmhouse, Ground, Homes};
    let safe = matches!(for_whom, Party::Council(_) | Party::State) || matches!(what, Homes { .. } | Farmhouse { .. } | Ground { .. });
    if safe { facts::LoanKind::Safe } else { facts::LoanKind::Venture }
}

/// What a bank asks for a loan in some town: what it asks at home, and the ride. No more than the law lets it take or
/// than a partner there would want. None where it lends nothing on such things, and where the ride takes all of it: then nobody rides.
pub fn bank_asks(look: &Look, home: TownId, asks: f64, town: TownId) -> Option<f64> {
    if asks <= 0.0 { return None; }
    if home == town { return Some(asks); }
    let ride = ride(look, home, town)?;
    let most = interest_most(look).unwrap_or(f64::INFINITY).min(in_coin(look, partners_ask(look, town)));
    // Whoever may not take what he would like for the ride takes what he may, as he does at home. The bank itself looks whether that is better than nothing.
    Some((asks + ride).min(most)).filter(|a| *a > ride)
}

/// What it costs a bank in a year to lend in another town, for each pound: somebody rides there and looks. None where no road leads there.
pub fn ride(look: &Look, home: TownId, town: TownId) -> Option<f64> {
    if home == town { return Some(0.0); }
    let km = look.board.routes.get(town)?.loads.get(home)?.as_ref()?.km as f64;
    Some(look.given(&given::RIDES_THERE) * km.max(0.0) / look.given(&given::NEAR_KM))
}

/// The most that the law lets a lender take for a year. None where it is left to the two of them.
pub fn interest_most(look: &Look) -> Option<f64> { look.board.effects.to(None, "law.interest_most", None).filter(|m| *m > 0.0) }

/// What whoever owns a thing answers with when it owes more than it has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OwnersOwe { AllTheyHave, AsMuchAgain, TheirPart }

/// By the law of today. Where no law says anything it is as it always was: with all they have.
pub fn owners_owe(look: &Look) -> OwnersOwe {
    match look.board.effects.to(None, "law.owners_owe", None).unwrap_or(0.0) as i64 {
        i64::MIN..=0 => OwnersOwe::AllTheyHave,
        1 => OwnersOwe::AsMuchAgain,
        _ => OwnersOwe::TheirPart,
    }
}

/// The smallest loan for which anybody in a town writes papers: the bank's, or where there is none a neighbour's.
pub fn least_loan(look: &Look, town: TownId, kind: facts::LoanKind) -> f64 {
    let kind = facts::Ware::LOANS.iter().position(|k| *k == kind).unwrap_or(0);
    let bank = look.board.banks.iter().find(|(_, b)| b.town == town && b.serves() && b.lends[kind] > 0.0);
    bank.map_or(0.0, |(_, b)| b.least[kind] as f64).max(least_deed(look))
}

/// How many of those who have savings at a bank, or its notes, would come for them this week, from what
/// everybody can see: what it lost in the last month, against what it has left of its
/// own. If the next month were like the last, would it come out of the savings? Nought for a
/// bank that has lost little, 1 for one that owns nothing any more.
///
/// And where people stand at the counter and wait, others come because of that alone.
pub fn fear_for(look: &Look, bank: BankId) -> f64 {
    let Some(b) = look.board.banks.get(bank).filter(|b| b.gone.is_none() && b.door == board::Door::Open && (b.owes_savers + b.notes).is_some()) else { return 0.0 };
    if !b.own.is_some() { return 1.0; }
    let queue = if b.stopped { look.given(&given::QUEUES) } else { 0.0 };
    maths::ease(look.given(&given::FEARS_FROM), 1.0, b.lost.to_f64().0 / b.own.to_f64()).max(queue)
}

/// Whoever has a bank's notes in his purse, and hears bad things of that bank, takes them there and wants
/// coin. Asked once a week by whoever keeps a purse; `who` is his name for good. One errand for each such bank.
pub fn wants_coin<'a>(look: &'a Look, who: Key, purse: PurseId) -> impl Iterator<Item = books::BookAct> + 'a {
    let paper = look.books.get_purse(purse).map_or(&[][..], |p| &p.paper);
    paper.iter().filter(move |(bank, _)| look.luck(who, "is its paper good").nth(bank.0 as i64).happens(fear_for(look, *bank))).map(move |(bank, much)| books::BookAct::Cash { purse, of: Some(*bank), most: *much })
}
/// Years that one pair of hands would be at a work of so many pounds, at the wage of whoever carries and
/// digs. Nought where nobody can say.
pub fn years_work(look: &Look, town: TownId, coin: f64) -> f64 {
    let common = look.facts.trades.iter().find(|(_, t)| t.usual_for.contains(&Task::Hauling)).map(|t| t.0);
    let year = common.map_or(0.0, |t| wage(look, town, t)) * year_hours(look, town).0;
    if year > 0.0 { coin / year } else { 0.0 }
}
/// Years of one pair of hands from which a mill or a hall is a large one, whose bill can go far wrong for
/// all that nobody sees when it is drawn up.
pub const LARGE: f64 = 10.0;
/// Of which sort is a mine or a works for so many pounds, if it is one whose bill can go far wrong? Into the
/// ground nobody can look at all: a mine that goes down into it is one from a year's work on, and what is
/// less than that is a hole in a field. `anew` is false for what is only set into walls that stand.
pub fn unsure_plant(look: &Look, town: TownId, build: BuildId, deep_m: f64, anew: bool, coin: f64) -> Option<board::WorkSort> {
    let years = years_work(look, town, coin);
    let mine = anew && look.facts.builds.get(build).is_some_and(|b| b.kind == facts::BuildKind::Mine);
    if mine && (years >= LARGE || deep_m > 0.0 && years >= 1.0) { return Some(board::WorkSort::Mine); }
    (years >= LARGE).then_some(board::WorkSort::Works)
}
/// How many times its bill a new mine or works is expected to come to, by whoever puts coin into one here:
/// what the last ones came to.
pub fn comes_to(look: &Look, town: TownId, build: BuildId, deep_m: f64, coin: f64) -> f64 {
    unsure_plant(look, town, build, deep_m, true, coin).map_or(1.0, |sort| look.board.came_to(sort))
}
/// Square metres of floor and of yard that a build of some size takes.
pub fn stands_on(build: &Build, size: f64) -> [f64; 2] {
    bill::stands_on(build, &Size::new(size))
}
/// The plots that the land offers near a spot, as [`land::Land::plots`], but for those that lie across a road, a railway or a canal:
/// whoever goes there would have to go through the yard, for nobody leads the way round it.
pub fn plots(look: &Look, near: Spot, want: &PlotWant, chance: Chance) -> Vec<Plot> {
    look.land.plots(near, want, look.facts, chance).into_iter().filter(|p| !is_crossed(look, &p.edge)).collect()
}
/// Does a way on the ground run through a yard, and not only along its edge or over a corner of it?
pub fn is_crossed(look: &Look, yard: &Ring) -> bool {
    ground::is_crossed(look, yard)
}
/// Earth, rock, piles, walls and drains.
pub fn ground(look: &Look, town: TownId, work: &GroundWork) -> Bill {
    with(look, town, |t| ground::ready(t, work))
}
/// To buy out and clear whoever stands there, in pounds; with what they would take.
/// None where somebody will not sell and nobody can make them.
///
/// Whoever asks takes their own ground off the list first, or asks [`clearing_for`]: this
/// does not know who they are.
pub fn clearing(look: &Look, town: TownId, work: &GroundWork, forced: bool) -> Option<f64> {
    clearing_for(look, town, work, Party::Nobody, forced)
}
/// The same for somebody in particular: their own fields and sites cost them nothing.
pub fn clearing_for(look: &Look, town: TownId, work: &GroundWork, who: Party, forced: bool) -> Option<f64> {
    with(look, town, |t| ground::clearing(t, work, who, forced))
}
/// A whole way: earth, metres, bridges, tunnels, land. One track or lane of it. What the
/// land costs stands under `parts.ground`.
pub fn way(look: &Look, town: TownId, plan: &ways::LinePlan) -> Option<Bill> {
    with(look, town, |t| line::way(t, plan))
}

/// Pounds on which a student lives in a town where the least of everything costs `bare`
/// and a room `room`. Whoever pays for it, his family (`people`) or the law (`state`),
/// reckons with this.
pub fn student_lives(look: &Look, bare: ByYear<f64>, room: ByYear<f64>) -> ByYear<f64> { (bare + room * look.given(&given::STUDENTS_ROOM)) * look.given(&given::STUDENT_LIVES) }

/// To bring one measure of a good from one town to another, in pounds.
///
/// What is bulky pays for its room, and what walks costs less than what is carried. None
/// where nothing leads, and for what is used where it is made.
pub fn carriage(look: &Look, from: TownId, to: TownId, good: GoodId) -> Option<f64> {
    let g = look.facts.goods.get(good)?;
    if matches!(g.travels, Travels::Never) {
        return None;
    }
    if from == to || g.travels == Travels::Signal {
        return Some(0.0);
    }
    if matches!(g.travels, Travels::Pipe | Travels::Wire) {
        // Only its own way will do, and there are few of those: this one is looked for. For most
        // of history there is none at all, and that is known without looking.
        if !page::of(look).is_led(look, g.travels) {
            return None;
        }
        let (a, b) = (look.board.towns.get(from)?.middle, look.board.towns.get(to)?.middle);
        let route = look.ways.route(look.land, a, b, &look.board.rates, g.travels, look.facts)?;
        // A megawatt hour stands for a tonne (facts/ways.toml).
        return Some(route.tonne * if g.weight_t > 0.0 { g.weight_t } else { 1.0 });
    }
    let paid = town::paid_t(look, good)?;
    let led = |a: TownId, b: TownId| look.board.routes.get(a)?.loads.get(b)?.as_ref().map(|r| r.tonne);
    // A town founded this week may not have looked round yet. The other end has.
    Some(led(from, to).or_else(|| led(to, from))? * paid)
}
pub fn travels(look: &Look, good: GoodId) -> Travels { look.facts.goods[good].travels }

/// The names of the parts of a cost, in the order of [`CostParts`], for cards.
pub const PARTS: [Word; 7] = [
    Word::new("cost.goods"),
    Word::new("cost.fuel"),
    Word::new("cost.wages"),
    Word::new("cost.ground"),
    Word::new("cost.wear"),
    Word::new("cost.waiting"),
    Word::new("cost.carriage"),
];
/// A cost taken apart, each part with its name.
pub fn taken_apart(parts: &CostParts) -> Vec<(Word, f64)> {
    let each = [parts.goods, parts.fuel, parts.wages, parts.ground, parts.wear, parts.waiting, parts.carriage];
    PARTS.into_iter().zip(each).map(|(word, much)| (word, much as f64)).collect()
}

// ---------------------------------------------------------------- worth

/// How much dearer everything becomes in a year, as people have come to know it.
///
/// Ten in a hundred is meant in what coin buys and not in coin. What a mill or a house brings in rises and falls with all prices,
/// and so does everything else that its owner could have had for his coin. So whoever founds or builds reckons at the prices of
/// today, and has no need of this figure: a [`Hope`] is in what coin buys, its patience and what it earns alike. (To let its income grow by
/// this and hold it against the same ten would be ten in coin: with prices that fall by two in a hundred a canal would be worth a sixth
/// less than it is.) Only a loan is written in coin, and is paid back in as many pounds, whatever they buy by then. That is where
/// this belongs: [`in_coin`].
pub fn dearer(look: &Look) -> f64 { look.board.dearer as f64 }

/// The rate of a loan that comes to `asks` a year in what coin buys: whoever lends asks so much, and whoever borrows can bear so
/// much. What a loan at some rate really costs is that rate less [`dearer`].
pub fn in_coin(look: &Look, asks: f64) -> f64 { asks + dearer(look) }

/// What somebody thinks something will bring in. The sum is one; what goes in is their
/// own.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Hope {
    /// Pounds once it runs, after everything it takes but before waiting, at the prices of today.
    pub a_year: ByYear<f64>,
    /// How that changes from year to year beside all other prices, as a share: more traffic, or less ore.
    pub grows: f64,
    pub years: f64,
    /// Years until it runs.
    pub wait: f64,
    /// What it would fetch at the end.
    pub scrap: f64,
    pub patience: f64,
}
impl Hope {
    /// What it is worth today, in pounds.
    pub fn worth(&self) -> f64 { self.now() }
    /// The yearly return on so much laid out, as a share. Below nought where the outlay
    /// does not come back.
    pub fn earns_on(&self, outlay: f64) -> f64 { self.returns(outlay) }
    /// The lesser of that and another rate. Closing in on a return takes some fifty sums, and whether
    /// it is above a rate takes one: what is still to come would be worth more than the outlay
    /// even to whoever asks that rate.
    pub fn earns_or(&self, outlay: f64, rate: f64) -> f64 {
        let hope = Hope { patience: rate * (1.0 + 1.0e-6), ..*self };
        if rate > 0.0 && rate < 1.0e8 && self.a_year.is_some() && self.scrap >= 0.0 && hope.worth() > outlay.max(1.0) * (1.0 + 1.0e-9) { rate } else { self.returns(outlay).min(rate) }
    }
}
/// What a thing is worth to a lender: the least of what was paid, what it would cost to
/// build again as worn as it is, and what it will earn.
pub fn pledge_worth(paid: f64, again: f64, worn: f64, hope: &Hope) -> f64 { worth::pledge(paid, again, worn, hope) }

/// Of homes that live on so much, the share that would give so much for being joined
/// to a pipe or a wire: half of them where it takes the part of an income that is given.
pub fn would_join(look: &Look, income: ByYear<f64>, charge: ByYear<f64>) -> f64 {
    if !charge.is_some() { return 1.0; }
    let (bears, charge) = (income.0.max(0.0) * look.given(&given::JOINED_FOR), charge.0);
    bears * bears / (bears * bears + charge * charge)
}
