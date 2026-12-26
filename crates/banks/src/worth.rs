//! What a pledge is worth to a lender, and what somebody has beside what they owe.
//!
//! The sum itself is `cost::pledge_worth`: the least of what was paid, what it would cost
//! to build again as worn as it is, and what it will earn. Here stands what goes into it.
//!
//! # What a thing fetches in a hurry
//!
//! That depends on who else could use it, and so on what it is ([`goods`], [`broken_up`]):
//!
//! | Thing | Who would take it |
//! |---|---|
//! | corn, coal, bar iron, cloth by the bale | anybody who deals in it |
//! | what stands finished in a shop | any household, a little cheaper |
//! | yarn, dough, hides in the pit | the few who work such stuff up |
//! | a loom, an engine, a cart | any works that has a use for one, after a journey |
//! | walls, a furnace, a shaft | somebody who wants just that, just there |
//! | a works that runs | somebody who goes on with it: more than all its pieces |
//!
//! Lender and loser look at it from two sides. Whoever lends on a mill does not know whether it will be
//! taken on or taken to pieces, and lends on the mean of both ([`lent_on`]). When it has failed
//! that is known.

use crate::given;
use base::*;
use board::{Look, ProjectLine, ProjectState, ProjectWhat, WareLine, WorksState};
use books::{Pledge, Terms, Why};
use cost::Hope;
use facts::{BuildPart, RoomKind};
use land::Use;
use std::collections::BTreeMap;

pub(crate) fn line<'a>(look: &Look<'a>, town: TownId, ware: WareId) -> Option<&'a WareLine> {
    let wares = &look.board.wares;
    (town.index() < wares.rows() && ware.index() < wares.columns()).then(|| &wares[(town, ware)])
}

/// What a good can be counted on to fetch: a price that has just run up is not lent on.
fn price(look: &Look, town: TownId, good: GoodId) -> f64 {
    let Some(ware) = look.facts.find.good_ware.get(good) else { return 0.0 };
    let Some(l) = line(look, town, *ware) else { return 0.0 };
    match (l.price, l.slow) {
        (Some(now), Some(slow)) => now.min(slow).to_f64(),
        (now, slow) => now.or(slow).map_or(0.0, Price::to_f64),
    }
}

/// Lost on a good that is sold in a hurry.
fn haste_on(look: &Look, good: GoodId) -> f64 {
    let g = &look.facts.goods[good];
    let of = if !g.serves.is_empty() || g.lasts_years > 0.0 {
        &given::HASTE_WARES
    } else if matches!(g.family.as_str(), "machine" | "vehicle") {
        &given::HASTE_MACHINES
    } else if look.facts.find.raw[good] || look.facts.find.used_by[good].len() as f64 > look.given(&given::SEVERAL) {
        // Corn and coal, and iron: many trades have a use for it.
        &given::HASTE_STUFF
    } else {
        &given::HASTE_HALF_MADE
    };
    haste(look, of)
}

/// Everything in a store, less what will have spoiled by the time it is sold: at its price, and what
/// it would fetch in a hurry. And no more of
/// anything than the town will take off a lender's hands: the last bale of yarn that somebody bought
/// at a fancy price says nothing of what a barn full of it would bring where hardly anybody is left.
pub(crate) fn goods(look: &Look, store: StoreId) -> Has {
    let mut all = Has::default();
    let Some(s) = look.books.get_store(store) else { return all };
    let days = look.given(&given::SELLING_DAYS);
    for (good, amount) in &s.goods {
        let line = look.facts.find.good_ware.get(*good).and_then(|w| line(look, s.town, *w));
        let takes = line.map_or(0.0, |l| l.sold.to_f64()) * 12.0 * look.given(&given::TAKES_YEARS);
        let keeps = maths::pow((1.0 - look.facts.goods[*good].spoils_a_day).clamp(0.0, 1.0), days);
        all.add(amount.to_f64().min(takes) * price(look, s.town, *good) * keeps, haste_on(look, *good));
    }
    all
}

/// Lost on a plant that is taken to pieces: little on its machines, which go to whoever has a use for
/// them, and most on its walls.
pub(crate) fn broken_up(look: &Look, town: TownId, build: BuildId) -> f64 {
    let bill = cost::build(look, town, build, 1.0);
    let moves = bill.filter(|b| b.coin > 0.0).map_or(0.0, |b| {
        let machines = b.goods.iter().filter(|(g, _)| matches!(look.facts.goods[*g].family.as_str(), "machine" | "vehicle"));
        machines.map(|(g, much)| much * cost::to_have(look, town, *g).unwrap_or(0.0)).sum::<f64>() / b.coin
    });
    maths::lerp(haste(look, &given::HASTE_FIXED), haste(look, &given::HASTE_MACHINES), moves.clamp(0.0, 1.0))
}

/// Lost on it as whoever lends has to reckon: half on its going on, and half on its being broken up.
pub(crate) fn lent_on(look: &Look, town: TownId, build: Option<BuildId>) -> f64 {
    let pieces = build.map_or_else(|| haste(look, &given::HASTE_FIXED), |b| broken_up(look, town, b));
    (haste(look, &given::HASTE_GOING) + pieces) / 2.0
}

/// The same for what is planned or rising: a house, a way or a plant.
pub(crate) fn plan_haste(look: &Look, line: &ProjectLine) -> f64 {
    match &line.what {
        ProjectWhat::Homes { .. } | ProjectWhat::Farmhouse { .. } => haste(look, &given::HASTE_HOUSES),
        ProjectWhat::Way { .. } => haste(look, &given::HASTE_WAY),
        ProjectWhat::Ground { .. } => haste(look, &given::HASTE_GROUND),
        _ => lent_on(look, line.town, build_of(line)),
    }
}

/// Which material each part of a build is of, by the part's name, as a bill says it.
type MadeOf = Vec<(String, Option<MaterialId>)>;

/// What whoever is so patient builds a thing of here. Empty where it cannot be built.
fn made_of(look: &Look, town: TownId, build: BuildId, patience: f64) -> MadeOf {
    cost::build_by(look, town, build, 1.0, patience).map_or_else(Vec::new, |bill| bill.made_of)
}

/// How long something built lasts, taking its parts together. Each lasts as long as what it
/// is made of (treaty 40): a wall of mud is gone in twenty years where one of brick stands for
/// a hundred. `wall` is what its first part is of, where that was written down. Of a part
/// that nobody can say anything about, the first way to make it is taken, as `building` does.
fn life(look: &Look, build: BuildId, made_of: &[(String, Option<MaterialId>)], wall: Option<MaterialId>) -> f64 {
    let Some(b) = look.facts.builds.get(build) else { return 1.0 };
    let lasts = |n: usize, part: &BuildPart| {
        let of = |material: Option<MaterialId>| part.ways.iter().find(|w| w.material == material);
        let written = if n == 0 && wall.is_some() { of(wall) } else { None };
        let way = written.or_else(|| made_of.iter().find(|m| m.0 == part.name).and_then(|m| of(m.1))).or_else(|| part.ways.first());
        way.map_or(part.years, |w| cost::lasts(look.facts, part, w))
    };
    let years: f64 = b.parts.iter().enumerate().map(|(n, part)| lasts(n, part)).sum();
    (years / b.parts.len().max(1) as f64).max(1.0)
}

/// What a plan would build, if it is a building.
pub(crate) fn build_of(line: &ProjectLine) -> Option<BuildId> {
    match &line.what {
        ProjectWhat::Plant { build, .. }
        | ProjectWhat::Homes { build, .. }
        | ProjectWhat::Farmhouse { build, .. }
        | ProjectWhat::Public { build, .. }
        | ProjectWhat::Ground { build, .. }
        | ProjectWhat::Dam { build, .. }
        | ProjectWhat::Net { build, .. } => Some(*build),
        ProjectWhat::Way { .. } | ProjectWhat::Bore { .. } => None,
    }
}

/// How long what a plan would build lasts, of the materials that whoever it is for chooses.
pub(crate) fn life_of(look: &Look, line: &ProjectLine) -> f64 {
    if let Some(build) = build_of(line) { return life(look, build, &made_of(look, line.town, build, cost::patience_of(look, line.for_whom)), None); }
    match &line.what {
        // What it brings in a year is told after its upkeep, and the upkeep lays new rails,
        // sleepers and ballast as the old ones wear out. To let it end with its first rails
        // would count the wear twice.
        ProjectWhat::Way { .. } => FOR_EVER,
        _ => 1.0,
    }
}

/// Pounds a month for which a room in a street is let, in the town or in a village on its land.
fn lets_for(look: &Look, town: TownId, street: Option<StreetId>) -> Option<f64> {
    let [streets, lanes] = look.board.rents(look.facts, town, |l| l.slow.or(l.price))?;
    Some(if street.is_some_and(|s| look.board.rooms_of(s) == RoomKind::Lane) { lanes } else { streets })
}

/// Pounds a year that the usual room in such a street brings its landlord: what rooms are let for there, and as
/// many of them as are let. Where every second one stands empty, half.
fn rent_of_a_room(look: &Look, town: TownId, street: Option<StreetId>) -> Option<f64> {
    let rent = lets_for(look, town, street)? * 12.0;
    let t = look.board.towns.get(town)?;
    let lane = street.is_some_and(|s| look.board.rooms_of(s) == RoomKind::Lane);
    let [all, lived_in] = if lane { [t.lane_rooms as f64, t.lived_in()[1]] } else { [t.rooms.saturating_sub(t.lane_rooms) as f64, t.lived_in()[0]] };
    Some(rent * if all > 0.0 { (lived_in / all).min(1.0) } else { 1.0 })
}

/// How good custom is for what a plan would build: of a mill how much is sold in a month, in all
/// towns together, of what it is to make. None where nobody can say, as with a thing that was never
/// sold before.
pub(crate) fn custom(look: &Look, line: &ProjectLine) -> Option<f64> {
    match &line.what {
        ProjectWhat::Plant { recipes, .. } => {
            let makes = look.facts.recipes.get(*recipes.first()?)?.main();
            let ware = *look.facts.find.good_ware.get(makes)?;
            Some(look.board.towns_alive().filter_map(|(t, _)| self::line(look, t, ware)).map(|l| l.sold.to_f64()).sum())
        }
        _ => None,
    }
}

/// What a plan will bring in a year, as a lender sees it today. The asker wrote it down on the
/// day he asked, and building takes a year.
///
/// What rooms let for in the town and how many stand empty everybody can see. So of houses that are
/// to be built no more is expected than of those that stand (`houses`), whatever their builder hopes.
/// What a mill will earn its owner knows better than any bank, as long as things stay as they are;
/// but whether anybody still buys flour can be seen as well, and less is expected in the measure in
/// which custom has fallen off since the papers were read.
pub(crate) fn brings(look: &Look, line: &ProjectLine, then: Option<f64>) -> f64 {
    let said = line.a_year.to_f64();
    if let ProjectWhat::Homes { build, count, storeys, street, .. } = &line.what {
        let rooms = cost::rooms_in(look.facts, *build, *storeys) * *count as f64;
        return rent_of_a_room(look, line.town, *street).map_or(said, |rent| said.min(rent * rooms * (1.0 - look.given(&given::KEEP_UP))));
    }
    match then {
        Some(then) if then > 0.0 => said * (custom(look, line).unwrap_or(then) / then).min(1.0),
        _ => said,
    }
}

/// What a lender would see again of something half built: the coin and the goods that lie there,
/// and of the walls no more than whoever finishes them would give, which is what the finished thing
/// is worth less what is still to be paid. If it stands still somebody has first to be found
/// for it. Where nobody would finish it, it is worth its bricks. And in no case more than was paid
/// for them: when nails have become a hundred times as dear, the walls that stand have not. `years` is
/// how long the finished thing would last (`life_of`).
pub(crate) fn half_built(look: &Look, id: ProjectId, line: &ProjectLine, then: Option<f64>, years: f64, patience: f64) -> f64 {
    let who = Party::Project(id);
    let coin: f64 = look.books.purses_of(who).into_iter().map(|p| look.books.can_pay(p).to_f64()).sum();
    let mut yard = Has::default();
    for s in look.books.stores_of(who) { yard.join(goods(look, s)); }
    let bill = line.bill.to_f64();
    let done = bill * (line.share_done as f64).clamp(0.0, 1.0);
    let laid = done.min((line.spent.to_f64() - yard.kept).max(0.0));
    let hope = Hope {
        a_year: brings(look, line, then),
        grows: 0.0,
        years,
        wait: (line.ready - look.day).max(0) as f64 / 365.0,
        scrap: 0.0,
        patience,
    };
    let stands = (hope.worth() - (bill - done)).max(laid * look.given(&given::SCRAP)).min(laid);
    let lost = match line.state {
        ProjectState::Stopped => plan_haste(look, line),
        _ => 0.0,
    };
    coin + yard.hurried + stands * (1.0 - lost)
}

/// Is what a loan stands on at work, so that it can bring in what is due on it?
pub(crate) fn at_work(look: &Look, against: Pledge, who: Party) -> bool {
    match against {
        Pledge::Works(id) => look.board.works.get(id).is_some_and(|w| matches!(w.state, WorksState::Running | WorksState::Slack | WorksState::Rising)),
        Pledge::Houses(street) => look.land.streets.get(street).is_some_and(|s| s.gone.is_none() && s.houses.iter().any(|h| h.owner == who && h.empty < h.count)),
        Pledge::Link(link) => way(look, link) > 0.0,
        Pledge::Project(id) => look.board.projects.get(id).is_some_and(|p| p.state == ProjectState::Finished),
        Pledge::Goods(_) | Pledge::Ground(_) | Pledge::Taxes | Pledge::Promise(_) => true,
    }
}

/// A works as it runs, or stands.
pub(crate) fn works(look: &Look, id: WorksId, paid: Option<f64>, patience: f64) -> f64 {
    let Some(w) = look.board.works.get(id) else { return 0.0 };
    let (Some(plant), false) = (w.plant, matches!(w.state, WorksState::Gone | WorksState::Derelict)) else { return 0.0 };
    // Small ones are counted together: so many plants, each of them small.
    let many = w.how_many.max(1) as f64;
    let bill = cost::build(look, w.town, plant, w.size as f64 / many);
    // The board does not say what it is built of. It is taken to be what it would be of today.
    let life = life(look, plant, bill.as_ref().map(|b| b.made_of.as_slice()).unwrap_or_default(), None);
    let size: f64 = w.parts.iter().map(|p| p.2 as f64).sum();
    let age = if size > 0.0 { w.parts.iter().map(|p| (look.day.year() - p.1 as i32).max(0) as f64 * p.2 as f64).sum::<f64>() / size } else { 0.0 };
    let worn = (age / life).clamp(0.0, 1.0);
    let again = bill.map(|b| b.coin * many);
    let hope = Hope {
        a_year: w.earns as f64,
        grows: 0.0,
        years: (life - age).max(1.0),
        wait: 0.0,
        scrap: again.or(paid).unwrap_or(0.0) * (1.0 - worn) * look.given(&given::SCRAP),
        patience,
    };
    // What nobody here could build again is worth what it was, or what it earns.
    let again = again.or(paid).unwrap_or_else(|| hope.worth());
    cost::pledge_worth(paid.unwrap_or(again), again, worn, &hope).max(0.0)
}

/// Something that brings a rent, bought by its rent.
fn by_rent(look: &Look, a_year: f64, years: f64) -> f64 {
    Hope { a_year, grows: 0.0, years, wait: 0.0, scrap: 0.0, patience: look.given(&given::GROUND_AT) }.worth().max(0.0)
}

/// Land does not wear out. A century is as good as for ever at any rate that is paid.
const FOR_EVER: f64 = 100.0;

/// Pounds a year that all somebody holds of a tract lets for: fields, meadows and pasture.
fn ground_rent(look: &Look, tract: TractId, who: Party) -> f64 {
    let (Some(land), Some(line)) = (look.land.tracts.get(tract), look.board.tracts.get(tract)) else { return 0.0 };
    // What lies idle brings nothing, whatever it might bring. A third of the ploughland rests in turn
    // and is in use all the same.
    let sown: f64 = line.crops.iter().map(|c| c.1 as f64).sum::<f64>() * 10_000.0 * 1.5;
    let fields: i64 = [Use::Plough, Use::Meadow, Use::Orchard].iter().map(|u| land.m2_of(*u)).sum();
    let grazed = line.herds.iter().any(|h| h.1 > 0.0);
    let in_use = |what: Use| match what {
        Use::Plough | Use::Meadow | Use::Orchard => (sown / fields.max(1) as f64).min(1.0),
        Use::Pasture | Use::Common => if grazed { 1.0 } else { 0.0 },
        Use::Wood | Use::Planted => 1.0,
        _ => 0.0,
    };
    let m2: f64 = land.held.iter().filter(|h| h.holder == who).map(|h| h.m2 as f64 * in_use(h.what)).sum();
    line.rent.max(0.0) as f64 * m2 / 10_000.0
}

/// What somebody holds of a tract, at what it lets for.
fn ground(look: &Look, tract: TractId, who: Party) -> f64 {
    let town = look.board.tracts.get(tract).and_then(|t| t.market);
    by_rent(look, ground_rent(look, tract, who) * town.map_or(0.0, |t| tilled(look, t)), FOR_EVER)
}

/// Pounds a year that a hectare of fields lets for round each town that somebody has asked about this evening. All land of the region
/// has to be looked through for one, and half of the families have a field: so it is looked up once for all of them.
pub(crate) type Lets = BTreeMap<TownId, f64>;

fn a_hectare(look: &Look, town: TownId) -> f64 {
    let (mut rent, mut ha) = (0.0, 0.0);
    for t in look.board.tracts.rows().iter().filter(|t| t.market == Some(town)) {
        let here: f64 = t.crops.iter().map(|c| c.1.max(0.0) as f64).sum();
        (rent, ha) = (rent + here * t.rent.max(0.0) as f64, ha + here);
    }
    if ha > 0.0 { rent / ha * tilled(look, town) } else { 0.0 }
}

/// The fields that a family has of its own, at what fields let for round its town.
fn family_fields(look: &Look, id: GroupId, lets: &mut Lets) -> f64 {
    let (Some(h), Some(g)) = (look.board.holds(id), look.board.groups.get(id)) else { return 0.0 };
    if h.owned <= 0.0 { return 0.0; }
    by_rent(look, h.owned as f64 * *lets.entry(g.town).or_insert_with(|| a_hectare(look, g.town)), FOR_EVER)
}

/// The part of the land of a town for which there are hands. What a field would bring with somebody
/// to plough it pays no debt where nobody is left, however dear bread has become.
fn tilled(look: &Look, town: TownId) -> f64 {
    let asked: f64 = look.board.tracts.iter().filter(|(_, t)| t.market == Some(town)).map(|(_, t)| t.hands as f64).sum();
    let there: f64 = look.board.groups_alive().filter(|(_, g)| g.town == town && g.gone.is_none()).map(|(_, g)| (g.women + g.men) as f64).sum();
    if asked > 0.0 { (there / asked).min(1.0) } else { 1.0 }
}

/// The land of all the farms of a town. What goes to landlords is not theirs to pledge.
fn farms(look: &Look, town: TownId) -> f64 {
    let who = Party::Farms(town);
    let bears: f64 = look.board.tracts.iter().filter(|(_, t)| t.market == Some(town)).map(|(id, _)| ground_rent(look, id, who)).sum();
    let lets: f64 = look.books.owes(who).into_iter().map(|d| look.books.deal(d)).filter(|d| matches!(d.terms, Terms::Lease { .. })).map(|d| d.a_year()).sum();
    // Nor more than there are buyers for. At the price of a famine every field looks like a gold
    // mine, and those who are left could not buy a hundredth of what it would bear.
    let bears = (bears * tilled(look, town)).min(harvest_sold(look, town) * look.given(&given::RENT_OF_HARVEST));
    by_rent(look, (bears - lets).max(0.0), FOR_EVER)
}

/// Pounds a year that a town pays at its market for what fields, herds and woods give, at the pace
/// of the last month.
fn harvest_sold(look: &Look, town: TownId) -> f64 {
    let facts = look.facts;
    let mut goods: Vec<GoodId> = facts.crops.rows().iter().flat_map(|c| &c.gives).chain(facts.herds.rows().iter().flat_map(|h| h.gives.iter().chain(&h.killed))).map(|g| g.0).collect();
    goods.extend(facts.herds.rows().iter().map(|h| h.good));
    goods.extend(facts.good(facts::load::TIMBER));
    goods.sort_unstable();
    goods.dedup();
    let sold = |g: &GoodId| look.facts.find.good_ware.get(*g).and_then(|w| line(look, town, *w)).map_or(0.0, |l| l.sold.to_f64());
    goods.iter().map(|g| sold(g) * 12.0 * price(look, town, *g)).sum()
}

/// A way, by its tolls.
fn way(look: &Look, link: LinkId) -> f64 {
    let Some(l) = look.ways.links.get(link).filter(|l| l.closed.is_none()) else { return 0.0 };
    let [tonnes, people] = l.a_day();
    let tolls = tonnes * l.toll[0].to_f64() + people * l.toll[1].to_f64();
    let years = look.facts.way_kinds.get(l.kind).and_then(|k| k.metre.first()).map_or(1.0, |m| life(look, m.0, &[], None));
    by_rent(look, tolls * l.length_m / 1000.0 * 365.0 * (1.0 - look.given(&given::KEEP_UP_ROAD)), years)
}

/// Somebody's houses in one street, by what their rooms let for.
fn houses(look: &Look, street: StreetId, who: Party) -> f64 { houses_like(look, street, who, &mut BTreeMap::new()) }

/// The same for several streets of one town, which are built of the same: `kinds` is empty at first.
fn houses_like(look: &Look, street: StreetId, who: Party, kinds: &mut BTreeMap<BuildId, MadeOf>) -> f64 {
    let Some(s) = look.land.streets.get(street).filter(|s| s.gone.is_none()) else { return 0.0 };
    let rent = lets_for(look, s.town, Some(street)).unwrap_or(0.0);
    // Every row says of what its walls are. The rest of a house is taken to be of what it would be
    // built of today, which is one answer for all rows of a kind.
    s.houses
        .iter()
        .filter(|h| h.owner == who)
        .map(|h| {
            let rest = kinds.entry(h.build).or_insert_with(|| made_of(look, s.town, h.build, cost::patience_of(look, who)));
            let rooms = cost::rooms_in(look.facts, h.build, h.storeys) * h.count.saturating_sub(h.empty) as f64;
            let left = life(look, h.build, rest, h.material) - (look.day.year() - h.built).max(0) as f64;
            // Of a house that nobody mended there are fewer years left.
            let left = left * (1.0 - (h.worn[0] as f64 / 1000.0).min(1.0));
            by_rent(look, rooms * rent * 12.0 * (1.0 - look.given(&given::KEEP_UP)), left.max(1.0))
        })
        .sum()
}

/// What a town or the state can owe: some years of what it takes in. Coin that was lent to it
/// or struck in its own mint came in too, and is nothing to pay a debt from: if it counted,
/// every pound borrowed would bear four more.
pub(crate) fn taxes(look: &Look, who: Party) -> f64 {
    let a_year = match who {
        Party::State => {
            let took = look.board.treasury.took.iter().filter(|t| matches!(t.0, Why::Tax | Why::Toll | Why::Rent | Why::Interest));
            took.map(|t| t.1.to_f64()).sum::<f64>() * 12.0
        }
        Party::Council(town) => match (look.board.councils.get(town), look.board.towns.get(town)) {
            (Some(c), Some(t)) => (t.ground[0].to_f64() + t.ground[1].to_f64()) / 2.0 * t.built_m2 as f64 * c.rate as f64,
            _ => 0.0,
        },
        _ => 0.0,
    };
    a_year * look.given(&given::TAX_YEARS)
}

/// The share of a pledge that is lost by selling it in a hurry: what the hurry costs, and what the
/// debtor keeps back where no court makes him hand it over.
pub(crate) fn haste(look: &Look, of: &Given) -> f64 { 1.0 - (1.0 - look.given(of)) * cost::by_court(look) }

/// What a pledge is worth while it is kept going, and the share of it that would be lost by
/// selling it in a hurry. Something still rising is valued by its plan, not here.
pub(crate) fn pledge(look: &Look, against: Pledge, who: Party, paid: Option<f64>, patience: f64) -> (f64, f64) {
    match against {
        Pledge::Goods(store) => {
            let all = goods(look, store);
            (all.kept, if all.kept > 0.0 { 1.0 - all.hurried / all.kept } else { haste(look, &given::HASTE_STUFF) })
        }
        Pledge::Works(id) => (works(look, id, paid, patience), look.board.works.get(id).map_or(1.0, |w| lent_on(look, w.town, w.plant))),
        // The land's book has all fields in the name of the farms. Which of them is a family's own says the board.
        Pledge::Ground(tract) => (if let Party::Group(id) = who { family_fields(look, id, &mut Lets::new()) } else { ground(look, tract, who) }, haste(look, &given::HASTE_GROUND)),
        Pledge::Link(link) => (way(look, link).min(paid.unwrap_or(f64::MAX)), haste(look, &given::HASTE_WAY)),
        Pledge::Houses(street) => (houses(look, street, who).min(paid.unwrap_or(f64::MAX)), haste(look, &given::HASTE_HOUSES)),
        Pledge::Taxes => (taxes(look, who), 0.0),
        Pledge::Promise(id) => (look.books.get_deal(id).map_or(0.0, |d| if let Terms::Trust { owed, .. } = d.terms { owed.to_f64() } else { 0.0 }), 0.0),
        // Finished, and of a kind that is no works, street or way: worth what was paid. What was
        // given up half built stands in the rain, and nobody lends on it.
        Pledge::Project(id) if at_work(look, against, who) => (paid.unwrap_or(0.0), look.board.projects.get(id).map_or(1.0, |l| plan_haste(look, l))),
        Pledge::Project(_) => (0.0, 0.0),
    }
}

// ---------------------------------------------------------------- all of somebody

/// Whoever stands behind a borrower: a works is its firm's, with all the others.
pub(crate) fn head(look: &Look, who: Party) -> Party {
    match who {
        Party::Works(id) => match look.board.works.get(id) {
            Some(w) if look.board.firms.get(w.firm).is_some_and(|f| f.gone.is_none()) => Party::Firm(w.firm),
            _ => who,
        },
        _ => who,
    }
}

/// A borrower with everything that hangs together with it.
pub(crate) fn family(look: &Look, who: Party) -> Vec<Party> {
    let mut all = vec![who];
    if let Party::Firm(id) = who
        && let Some(firm) = look.board.firms.get(id)
    {
        all.extend(firm.works.iter().map(|w| Party::Works(*w)));
    }
    all
}

/// Pounds that somebody's things are worth: as they stand and kept going, and what a careful
/// lender would lend on them, which is what they fetch in a hurry.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Has { pub kept: f64, pub hurried: f64 }

impl Has {
    fn add(&mut self, worth: f64, haste: f64) {
        self.kept += worth;
        self.hurried += worth * (1.0 - haste).clamp(0.0, 1.0);
    }
    pub fn join(&mut self, other: Has) {
        self.kept += other.kept;
        self.hurried += other.hurried;
    }
}

/// Everything somebody has. `lets` is what has been found out already about the land.
pub(crate) fn has(look: &Look, who: Party, patience: f64, lets: &mut Lets) -> Has {
    let coin: f64 = look.books.purses_of(who).into_iter().map(|p| look.books.coin(p).to_f64()).sum();
    let claims: f64 = look.books.is_owed(who).into_iter().map(|d| match look.books.deal(d).terms {
        Terms::Loan { owed, .. } => owed.to_f64(),
        // Goods that others had and will pay for. Of one who is behind already nobody expects anything.
        Terms::Trust { owed, .. } => if look.books.deal(d).behind.is_some() { 0.0 } else { owed.to_f64() },
        // What lies at a house that is shut comes back in part, some day.
        Terms::Savings { owed } => if matches!(look.books.deal(d).from, Party::Bank(b) if look.books.is_shut(b)) { 0.0 } else { owed.to_f64() },
        _ => 0.0,
    }).sum();
    let mut all = Has::default();
    all.add(coin + claims, 0.0);
    for s in look.books.stores_of(who) { all.join(goods(look, s)); }
    match who {
        // One that runs is taken on as it stands. One that is cold goes in pieces.
        Party::Works(id) => {
            let runs = at_work(look, Pledge::Works(id), who);
            let lost = if runs { haste(look, &given::HASTE_GOING) } else { look.board.works.get(id).and_then(|w| Some(broken_up(look, w.town, w.plant?))).unwrap_or(1.0) };
            all.add(works(look, id, None, patience), lost);
        }
        Party::Council(_) | Party::State => all.add(taxes(look, who), 0.0),
        Party::Farms(town) => all.add(farms(look, town), haste(look, &given::HASTE_GROUND)),
        Party::Group(id) => {
            let town = look.board.groups.get(id).map(|g| g.town);
            let mut kinds = BTreeMap::new();
            let homes: f64 = look.land.houses_of(who).into_iter().filter(|id| Some(look.land.streets[*id].town) == town).map(|id| houses_like(look, id, who, &mut kinds)).sum();
            all.add(homes, haste(look, &given::HASTE_HOUSES));
            all.add(family_fields(look, id, lets), haste(look, &given::HASTE_GROUND));
        }
        _ => {}
    }
    // Railways, canals and toll roads. Households and works seldom have one.
    let ways: f64 = match who {
        Party::Firm(_) | Party::Project(_) | Party::Council(_) | Party::State => {
            look.ways.links.iter().filter(|(_, l)| l.owner == who).map(|(id, _)| way(look, id)).sum()
        }
        _ => 0.0,
    };
    all.add(ways, haste(look, &given::HASTE_WAY));
    all
}

/// What somebody owes: all their loans and what they had on trust, and what they are behind with on everything that
/// comes before a lender.
pub(crate) fn owes(look: &Look, who: Party) -> (Vec<(DealId, Coin)>, f64) {
    let (mut loans, mut first) = (Vec::new(), 0.0);
    for id in look.books.owes(who) {
        let deal = look.books.deal(id);
        match deal.terms {
            Terms::Loan { owed, .. } | Terms::Trust { owed, .. } => loans.push((id, owed)),
            Terms::Savings { .. } | Terms::Owned { .. } => {}
            _ => first += deal.behind.to_f64(),
        }
    }
    (loans, first)
}
