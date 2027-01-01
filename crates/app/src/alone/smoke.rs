//! Does it work at all? A handful of quick checks for after every change: whether it starts,
//! runs, keeps what it has and paints. Not one of them asks how the people fare, what bread
//! costs or how large a town is.
//!
//! `iso-run check --all` runs them side by side in a few copies of itself, with a line for each,
//! and `cargo test` runs the same ones (`crates/app/tests/smoke.rs`). They leave nothing behind but the
//! pictures.

use super::args::Args;
use super::landscapes::{LANDSCAPES, look_at};
use super::names::written;
use super::run::why_stopped;
use super::same::lines;
use super::setup::{Setup, work_out};
use super::view::{Camera, photograph, run_to, wait, with_pages};
use super::planet::fine;
use crate::carried;
use crate::pace::now;
use base::*;
use board::{Beginning, Edit, EditWhat, Start};
use draw::Painter;
use game::{Game, Player};
use planet::{Planet, Region, Settings, Size};
use scene::Stage;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};
use world::{Hands, World};

/// One check: what it says of itself when it passes, and what it does.
pub struct Smoke { pub name: &'static str, pub run: fn() -> Result<String, String> }

pub static ALL: &[Smoke] = &[
    Smoke { name: "every way of making gives what goes in and has somebody who could run it, and every thing its picture", run: hands_for_all },
    Smoke { name: "food keeps longer the cooler it lies and without air, and what is to keep longer is boiled down further", run: food_keeps },
    Smoke { name: "thirteen small landscapes, a sensible line on each", run: landscapes },
    Smoke { name: "notes of three banks go round and add up to the penny", run: notes_go_round },
    Smoke { name: "promises for goods go from hand to hand and add up to the penny", run: promises_go_round },
    Smoke { name: "fields are let again and again, and stay as many as they were on one lease or two", run: fields_let_again },
    Smoke { name: "whoever is over pays from every purse, owes in no ring, and gets out of the books", run: over_and_gone },
    Smoke { name: "a coarse planet is made, and kept", run: a_planet },
    Smoke { name: "a region begins half settled and lives", run: || lives(Start::HalfSettled) },
    Smoke { name: "of two shores one is old country and the other empty, and the sea between them can be made wider", run: two_shores },
    Smoke { name: "a region begins settled and lives", run: || lives(Start::Settled) },
    Smoke { name: "a region begins on new land and lives", run: || lives(Start::NewLand) },
    Smoke { name: "a region begins in 1900 and lives", run: later },
    Smoke { name: "a small country begins in 1865 with a few pounds a head", run: no_dear_hemp },
    Smoke { name: "one way of each kind is laid by hand, and taken up", run: ways_by_hand },
    Smoke { name: "whoever is no more stands in nobody's list a month later but where the dead belong", run: the_dead },
    Smoke { name: "how each works stands goes with its plants, its firm, its ground and the board, also where the player closes and opens some", run: works_agree },
    Smoke { name: "families live from ground of their own", run: own_ground },
    Smoke { name: "every bite of food comes from somewhere and goes somewhere", run: food_adds_up },
    Smoke { name: "matter is neither made nor lost, and what lies in heaps can be dug", run: matter_adds_up },
    Smoke { name: "whoever cannot buy bread is fed by the parish, and by nobody where the law says so", run: a_parish },
    Smoke { name: "a group of households that is cut in two and joined again has what it had, and so have two that become one", run: cut_and_joined },
    Smoke { name: "whoever comes under a new market keeps larder, ground and work, and again when it ends", run: a_new_market },
    Smoke { name: "somebody has a hall built in a village, merchants come, and a market opens there", run: a_market_hall },
    Smoke { name: "news goes from town to town, and nobody is told what has not happened yet", run: hearsay },
    Smoke { name: "couples set up homes, children are born to them, and every death has a cause", run: homes },
    Smoke { name: "a country opens with debts between its trades, goods go on trust, and a works without stuff has it fetched from another town", run: on_trust },
    Smoke { name: "every purse is somebody's who is alive, and nobody but families and banks holds more and more coin that never moves", run: coin_goes_round },
    Smoke { name: "small shops have masters who sit in them, take home what is over and hand them on", run: masters },
    Smoke { name: "whoever loses what he lent asks more, and it wears off", run: a_loss_is_learnt },
    Smoke { name: "whoever has gone hungry keeps more corn, fills up when it is cheap, and forgets in time", run: a_shortage_is_learnt },
    Smoke { name: "whoever has corn keeps it in a cheap year and lets it go in a dear one", run: a_barn },
    Smoke { name: "a hunger is told next door, whoever saw it himself is told nothing new, and a loan that failed is heard of", run: a_fright_is_told },
    Smoke { name: "an ironworks that did better than its founder's sums makes others think of one, and of anything else a little less", run: a_success_is_told },
    Smoke { name: "a heap of corn in one town goes to the others, and every merchant says why not", run: a_heap },
    Smoke { name: "nothing stands for a year at a hundred times its cost with hardly any sold, and no good goes round among merchants for nobody", run: nothing_runs_away },
    Smoke { name: "a lamp and its current, a telephone and its line are thought of as one", run: together },
    Smoke { name: "coal, ore and a furnace that pay only together come about where people are wrong, and not where nobody is", run: wrong_founders },
    Smoke { name: "work that the law keeps for people is done by nobody else", run: kept_work },
    Smoke { name: "works own what turns their wheels, and no pit waits for the wind with its water", run: wheels },
    Smoke { name: "a world put away in the middle of a year goes on the same", run: put_away },
    Smoke { name: "whatever a country does not have is told with the gate at which it stops", run: what_never_was },
    Smoke { name: "a bank whose till is robbed week after week shuts, and whoever had coin there remembers it and tells it", run: a_bank_shuts },
    Smoke { name: "whoever has his coin at the bank buys his bread and his yarn with it", run: bought_from_the_bank },
    Smoke { name: "a game saved, closed and opened goes on the same", run: saved },
    Smoke { name: "one thread and eight live the same history", run: threads },
    Smoke { name: "gas comes to a town, street by street, and homes are joined to it", run: a_net },
    Smoke { name: "rails are laid in a street, and people ride on them", run: a_tram },
    Smoke { name: "a country that is given what it lacks founds a company, pays for a railway and opens it", run: a_railway },
    Smoke { name: "a law sends children to school, and the school finds its teachers", run: a_school },
    Smoke { name: "a law that nobody is paid to uphold stops working, and every question has its sum", run: a_law_needs_somebody },
    Smoke { name: "a river rises over its banks, and people put up a wall", run: a_flood },
    Smoke { name: "rivers freeze, goods go another way, and in the thaw the boats go again", run: a_frost },
    Smoke { name: "an old country has its ditches and wells, and boats land fish that is sold", run: old_waters },
    Smoke { name: "an old harbour has its quay, and what boats bring goes over it", run: a_quay },
    Smoke { name: "a dam is put across a valley, and a lake fills behind it", run: a_dam },
    Smoke { name: "whoever comes to new land puts up a roof, and nobody lies where there is no room", run: own_roofs },
    Smoke { name: "houses are begun where doors can be had and a room brings most, and finished", run: houses_to_let },
    Smoke { name: "a menders' yard with coin in it goes on mending", run: a_yard },
    Smoke { name: "who has work in the town lives in its streets, and all are counted once", run: by_their_work },
    Smoke { name: "a picture of the land and one of a page are made", run: pictures },
    Smoke { name: "an earlier day is told alike on card, tooltip, line and map", run: an_earlier_day },
    Smoke { name: "every piece is put together, whatever its size and age", run: pieces },
    Smoke { name: "every sound can be made, and all of them together play to nobody", run: super::sounds::all_at_once },
];

/// A yard that has far more coin than its orders cost takes new orders all the same, and works them off with what lies there. Such
/// orders were once dropped, since nobody had to pay anything for them: then the yard is paid less and less in a year and its coin lies still.
fn a_yard() -> Result<String, String> {
    let setup = common()?.starting(Start::HalfSettled);
    let mut world = begun(&setup)?;
    live(&mut world, 14, &setup)?;
    let yard = |world: &World, town: TownId| world.yards_wait().into_iter().find(|y| y.0 == town).map_or((0.0, 0.0), |y| (y.1.map_or(0.0, |p| world.books().coin(p).to_f64()), y.3));
    let (town, purse) = world.yards_wait().into_iter().filter_map(|y| Some((y.0, y.1?, y.3))).max_by(|a, b| a.2.total_cmp(&b.2)).map(|y| (y.0, y.1)).ok_or("there is no menders' yard on the first day")?;
    let usual = yard(&world, town).1;
    let given = Edit { day: world.today() + 1, what: EditWhat::GiveCoin { to: world.books().purse(purse).owner, coin: Coin::from_f64(3.0 * usual) }, off: false };
    world.day(&[given]).map_err(|why| why_stopped(&why, &setup, world.board()))?;
    let (lay, _) = yard(&world, town);
    const SEASON: i32 = 90;
    live(&mut world, SEASON, &setup)?;
    let (lies, orders) = yard(&world, town);
    if orders < 0.8 * usual { return Err(format!("the yard of {} has {lies:.0} pounds, and takes orders for {orders:.0} a year where it took {usual:.0}", world.board().towns[town].name)); }
    if lies > lay - 0.3 * usual * SEASON as f64 / rate::YEAR { return Err(format!("of {lay:.0} pounds in the yard of {} there are {lies:.0} after {SEASON} days, though it takes orders for {orders:.0} a year", world.board().towns[town].name)); }
    Ok(format!("{lay:.0} pounds in the yard of {}, and {lies:.0} after {SEASON} days; orders for {usual:.0} a year before and {orders:.0} then", world.board().towns[town].name))
}

/// A region with two lands and a wide sea, found on the planet of these tests. Whichever of the two is called the old one is all old country
/// and the other all empty, and left to itself the border falls on the sea too. No world.
fn two_shores() -> Result<String, String> {
    let c = &common()?.setup;
    let (planet, facts, givens) = (&c.planet, &c.facts, Givens::default());
    let grain = facts.crops.iter().filter(|(_, x)| x.knows.is_empty() && x.gives.iter().any(|g| Some(g.0) == facts.good("wheat") || Some(g.0) == facts.good("rye"))).map(|x| x.0).collect();
    let ask = planet::ShoresAsk { land_km2: [6_000.0, 20_000.0], apart_km: 60.0, grain, grounds: Vec::new(), most: 1 };
    let found = planet.shores(facts, &ask).into_iter().next().ok_or("no two shores on this planet")?;
    let land = land::Land::cut(planet, &found.region, facts);
    let radius_km = planet.settings.radius_km;
    let spots = [0, 1].map(|n| found.region.to_spot(found.lands[n].at.way(), radius_km).unwrap_or_default());
    let isle = land.lands();
    let of = spots.map(|s| land.tract_at(s).and_then(|t| isle[t.index()]));
    if of[0].is_none() || of[1].is_none() || of[0] == of[1] { return Err(format!("its two lands are {of:?}")); }
    let mut told = Vec::new();
    for old_land in [Some(spots[0]), Some(spots[1]), None] {
        let opening = world::almanac::old_country(&land, facts, &givens, &Beginning { old_land, ..Beginning::default() });
        let m2 = |of: Option<TractId>, tracts: &mut dyn Iterator<Item = TractId>| -> f64 { tracts.filter(|t| isle[t.index()] == of).map(|t| land.tracts[t].area_m2 as f64).sum() };
        // Of each land the part that is old country.
        let part = of.map(|l| m2(l, &mut opening.old_country.iter().copied()) / m2(l, &mut land.in_use().map(|t| t.0)).max(1.0));
        let (most, least) = (part[0].max(part[1]), part[0].min(part[1]));
        // Where not even a boat goes nobody has settled, and that may be a rock or two.
        if most < 0.97 || least > 0.0 || old_land.is_some_and(|s| s == spots[0]) && part[0] < part[1] || old_land.is_some_and(|s| s == spots[1]) && part[1] < part[0] { return Err(format!("with {old_land:?} as the old land {:.2} of the one and {:.2} of the other are old country", part[0], part[1])); }
        told.push(opening.towns.len());
    }
    let near = ways::Ways::from_water(&land, facts);
    let mut far = near.clone();
    far.widen_sea(&land, 20.0);
    let longer: Vec<f64> = near.links.iter().zip(far.links.iter()).map(|((_, a), (_, b))| b.to_go_m() / a.to_go_m()).collect();
    let (most, same) = (longer.iter().copied().fold(0.0, f64::max), longer.iter().filter(|x| **x == 1.0).count());
    if !(most > 10.0 && most <= 20.001 && same * 2 > longer.len()) { return Err(format!("with a sea twenty times as wide one lane is {most:.1} times as far, and {same} of {} are as before", longer.len())); }
    Ok(format!("{:.0} km of sea between {:.0} and {:.0} km²; {}, {} or {} towns on the old one; twenty times as wide, {} of {} lanes take longer", found.apart_km, found.lands[0].km2, found.lands[1].km2, told[0], told[1], told[2], longer.len() - same, longer.len()))
}

/// What corn is worth to whoever has a barn, in cheap years and dear ones, and what he asks for each part of it. No world.
fn a_barn() -> Result<String, String> {
    use judging::{Ahead, Costs, Lies, Store};
    let givens = Givens::default();
    let costs = Costs { waits: 0.1, wastes: 0.2 };
    // Corn that has always cost three pounds, and as much of it in the town as lasts until the harvest in thirty weeks.
    let (ahead, just) = (|now: f64| Ahead { now, usual: 3.0 }, Lies { weeks: 30.0, until: 30.0, every: 52.0, grows: 1.0, lacks: 0.0 });
    let [cheap, dear] = [1.5, 6.0].map(|now| ahead(now).to_keep(&givens, costs, just));
    if !(cheap > 1.5 && cheap < 3.0 && dear < 6.0 && dear > 3.0) { return Err(format!("at 1.50 pounds it is worth {cheap:.2} to keep it, and at 6.00 {dear:.2}")); }
    let [full, fuller] = [80.0, 200.0].map(|weeks| ahead(2.5).to_keep(&givens, costs, Lies { weeks, until: 30.0, every: 52.0, grows: weeks / 52.0, lacks: 0.0 }));
    if !(fuller < full && full < ahead(2.5).to_keep(&givens, costs, just)) { return Err(format!("with corn for 80 weeks a sack is worth {full:.2}, and with corn for 200 {fuller:.2}")); }
    // Of bread everybody sees how much there is. With just enough of it a sack is worth nearly the same to whoever keeps it, whether it goes for half as much as usual this week or for twice as much; and with corn for twenty
    // weeks of the thirty everybody knows in the autumn that somebody will do without.
    let bread = |now: f64, weeks: f64| ahead(now).to_keep(&givens, costs, Lies { weeks, lacks: 30.0 / weeks, ..just });
    if !((bread(1.5, 30.0) - bread(6.0, 30.0)).abs() < 0.2 * bread(3.0, 30.0) && bread(3.0, 20.0) > 2.0 * bread(3.0, 30.0)) { return Err(format!("with just enough corn a sack is worth {:.2} and {:.2}, and with corn for twenty weeks of thirty {:.2}", bread(1.5, 30.0), bread(6.0, 30.0), bread(3.0, 20.0))); }
    let milk = ahead(1.0).to_keep(&givens, Costs { waits: 0.1, wastes: 120.0 }, Lies { weeks: 5.0, until: 5.0, every: 0.0, grows: 1.0, lacks: 0.0 });
    if milk > 0.01 { return Err(format!("milk is kept for {milk:.2} pounds")); }
    // Salt that goes for a penny beside a heap, and costs a third of a pound to make: the last of it will be wanted at that, so it is worth the more the sooner the heap is gone.
    let [two, twelve] = [104.0, 624.0].map(|weeks| Ahead { now: 0.004, usual: 0.33 }.to_keep(&givens, costs, Lies { weeks, until: 0.0, every: 0.0, grows: 1.0, lacks: 0.0 }));
    if !(two > 5.0 * 0.004 && two < 0.33 && twelve < two) { return Err(format!("beside salt for two years a tonne is worth {two:.3} pounds to keep, and beside salt for twelve {twelve:.3}")); }
    // A dear spring says something of the next harvest, and nothing of the day on which an orchard bears.
    let [soon, orchard] = [ahead(6.0).in_years(&givens, 1.0), ahead(6.0).from_then_on(&givens, 6.0, 0.1)];
    if !(soon > 4.0 && soon < 6.0 && orchard < 3.1 && orchard >= 3.0) { return Err(format!("at 6 pounds today he reckons with {soon:.2} in a year and {orchard:.2} for an orchard")); }
    let spare = Amount::from_f64(100.0);
    let all = Store { spare, all: 120.0, a_week: Amount::from_f64(4.0), over: just.over(), kept: cheap, going: 1.5, least: 0.4, pressed: 0.1 }.asks(&givens);
    let sum: Amount = all.iter().map(|a| a.0).sum();
    if sum != spare { return Err(format!("he asks something for {} of {}", sum.to_f64(), spare.to_f64())); }
    let climbs = |a: &[(Amount, f64)]| a.windows(2).all(|w| w[0].1 <= w[1].1);
    if !(all[0].1 < cheap && climbs(&all[1..5]) && climbs(&all[5..]) && all[8].1 > cheap) { return Err(format!("he asks {:?}", all.map(|a| a.1))); }
    Ok(format!("three pounds in most years: at 1.50 today a sack is worth {cheap:.2} to keep, at 6.00 {dear:.2}; and with corn for four years in the barns {fuller:.2} at 2.50"))
}

/// What is kept of thread, leather, milk and corn, by the one sum for all of them and by what somebody has run short of. No world.
fn a_shortage_is_learnt() -> Result<String, String> {
    use judging::{Costs, Lacks, Lived, Need, Of, divides, keeps, keeps_at};
    let (givens, waits) = (Givens::default(), 0.1);
    let heard = Lacks::of_anything(&givens);
    // A fiftieth of a coat, and all of it stands still; most of a shoe; and what is sour by the evening.
    let [thread, leather, milk] = [(50.0, 0.0), (1.6, 0.05), (1.6, 100.0)].map(|(hurt, wastes)| keeps(&heard, hurt, Costs { waits, wastes }).weeks);
    if !(thread > 12.0 && thread > 2.0 * leather && leather > 1.0 && milk == 0.0) { return Err(format!("thread for {thread:.1} weeks, leather for {leather:.1}, milk for {milk:.1}")); }
    // Whoever ran out alone finds bread at the usual price, and is helped by coin; where everybody did coin buys little.
    let costs = Costs { waits, wastes: 0.1 };
    let [alone, all] = [1.0, 4.0].map(|dear| keeps(&Lacks { dear, ..heard }, 6.0, costs));
    if !(alone.coin > alone.weeks && all.weeks > all.coin) { return Err(format!("alone {alone:?}, and where everybody ran out {all:?}")); }
    // Ten good years, half a year of hunger at three times the price, and forty good years.
    let (mut lived, corn) = (Lived::default(), Of::Want(WantId(0)));
    let mut day = Day(0);
    let mut live = |weeks: i32, had: f64, dear: f64, lived: &mut Lived| {
        for _ in 0..weeks { day = day + 7; lived.lives(&givens, day, 40.0, corn, had, dear); }
        let lacks = lived.reckons(&givens, corn, &heard);
        (keeps(&lacks, lacks.dear * lacks.dear, costs).weeks, lacks)
    };
    let (calm, _) = live(520, 1.0, 1.0, &mut lived);
    let (after, lacks) = live(26, 0.3, 3.0, &mut lived);
    if lived.short_of(corn).and_then(|s| s.since()).is_none() { return Err("nobody can say since when it is feared".to_string()); }
    let (later, _) = live(2080, 1.0, 1.0, &mut lived);
    if !(after > 2.0 * calm && later < 0.7 * after) { return Err(format!("corn for {calm:.1} weeks in calm years, for {after:.1} after the hunger and for {later:.1} forty years on")); }
    // It is laid in when it is cheap and not in the middle of the dearth.
    let [cheap, usual, dear] = [0.7, 1.0, 2.5].map(|price| keeps_at(&lacks, lacks.dear * lacks.dear, costs, price));
    if !(cheap >= usual && dear < 0.5 * usual) { return Err(format!("{cheap:.1} weeks when it is cheap, {usual:.1} at the usual price and {dear:.1} when it is dear")); }
    // A short purse keeps less of everything, and a full one is not asked twice.
    let need = [Need { lacks, hurt: 6.0, wastes: 0.1, a_week: 1.0 }, Need { lacks: heard, hurt: 3.0, wastes: 0.0, a_week: 1.0 }];
    if !(divides(&givens, &need, waits, 5.0, 0.0).0 > divides(&givens, &need, waits, 20.0, 0.0).0 && divides(&givens, &need, waits, 1000.0, 0.0).0 == 0.0) { return Err("a short purse is not felt".to_string()); }
    // What lies there can be sold for the rent, and what he only means to have cannot.
    let one = [Need { lacks: Lacks { dear: 1.0, ..heard }, hurt: 6.0, wastes: 0.0, a_week: 1.0 }];
    let [bare, full] = [0.0, 5.0].map(|goods| divides(&givens, &one, waits, 1000.0, goods).1);
    if !(bare > full && full > 0.0) { return Err(format!("{bare:.1} pounds in the drawer of an empty house and {full:.1} in that of a full one")); }
    Ok(format!("thread for {thread:.0} weeks, leather for {leather:.0}; corn for {calm:.0} weeks in calm years, {after:.0} after a hunger, {later:.0} forty years on"))
}

/// Ten years in which one valley went hungry for half a year and the next one did not; and somebody who comes to live in each. No world:
/// only what is told and what is made of it.
fn a_fright_is_told() -> Result<String, String> {
    use judging::{Heard, Lacks, Lived, Of, On, Tells};
    let (givens, corn) = (Givens::default(), Of::Want(WantId(0)));
    let say = Lacks { times: 1.0 / 6.0, weeks: 26.0, dear: 2.0 };
    let mut day = Day(0);
    let [mut calm, mut hungry] = [Lived::default(), Lived::default()];
    for week in 0..520 {
        day = day + 7;
        calm.lives(&givens, day, 40.0, corn, 1.0, 1.0);
        let short = (400..426).contains(&week);
        hungry.lives(&givens, day, 40.0, corn, if short { 0.3 } else { 1.0 }, if short { 3.0 } else { 1.0 });
    }
    // One of them lent a hundred pounds for two years and never saw them again; most of the rest never lent any.
    hungry.risks(&givens, day, On::Safe, 200.0, 100.0);
    let of_town = |who: &Lived| { let mut t = Tells::default(); t.adds(&givens, day, who, 1.0, 1000.0); t.adds(&givens, day, &who.told(1.0), 30.0, 50.0); t.told() };
    let [from_calm, from_hungry] = [&calm, &hungry].map(of_town);
    // Who hears nineteen words in twenty at home, and one from the other valley.
    let hears = |home: &judging::Told, far: Option<&judging::Told>| {
        let mut h = Heard::default();
        h.hears(&givens, day, home, 0.95, true);
        h.is_one_of(home, 0.95);
        if let Some(far) = far { h.hears(&givens, day, far, 0.05, false); }
        h
    };
    let weeks = |h: &Heard, own: &Lived| own.reckons(&givens, corn, &h.short(&givens, corn, &say, own.short_of(corn))).a_year();
    let [alone, told, calmed] = [hears(&from_calm, None), hears(&from_calm, Some(&from_hungry)), hears(&from_calm, Some(&from_calm))];
    let (before, after) = (weeks(&calmed, &calm), weeks(&told, &calm));
    if (weeks(&alone, &calm) - calm.reckons(&givens, corn, &say).a_year()).abs() > 1e-9 { return Err("somebody is told what he was there for himself".to_string()); }
    if !(after > before && after < weeks(&hears(&from_hungry, None), &hungry)) { return Err(format!("next door they reckon with {after:.2} weeks after it and {before:.2} without it")); }
    // One whose own field fed him while the town starved is frightened a little by the others, and less than they are.
    let full = weeks(&hears(&from_hungry, None), &calm);
    let (his, theirs) = (weeks(&alone, &calm), weeks(&hears(&from_hungry, None), &hungry));
    if !(full > his && full - his < 0.7 * (theirs - his)) { return Err(format!("with a full larder among the hungry they reckon with {full:.2} weeks")); }
    let new = Lived::default();
    let (there, here) = (weeks(&hears(&from_hungry, None), &new), weeks(&alone, &new));
    if !(there > here && here < say.a_year()) { return Err(format!("whoever comes to live there reckons with {there:.2} weeks, and here with {here:.2}")); }
    // The loan: heard of next door, louder at home, and nobody frightens himself twice.
    let loses = |h: &Heard, own: &Lived, had: f64| own.loses(&givens, day, On::Safe, h.lost(&givens, day, On::Safe, 0.004, own.risked(On::Safe)), had);
    let (nobody, next, at_home) = (loses(&alone, &new, 200.0), loses(&told, &new, 200.0), loses(&hears(&from_hungry, None), &new, 200.0));
    if !(nobody == 0.004 && next > nobody && at_home > next) { return Err(format!("of a pound they reckon to lose {nobody}, next door {next}, where it happened {at_home}")); }
    let (his, his_own) = (loses(&hears(&from_hungry, None), &hungry, 1000.0), hungry.loses(&givens, day, On::Safe, 0.004, 1000.0));
    if (his - his_own).abs() > 1e-9 { return Err(format!("he who lost it reckons to lose {his}, and by his own memory {his_own}")); }
    Ok(format!("weeks of hunger a year: {:.2} next door and {:.2} had it been calm there; with a full larder among the hungry {full:.2}, and the hungry themselves {theirs:.2}; a newcomer {there:.2} there and {here:.2} here; of a hundred pounds lent {:.2} are lost, next door {:.2}, where one was lost {:.2}", after, before, nobody * 100.0, next * 100.0, at_home * 100.0))
}

/// In one town somebody founded an ironworks that brings more than he had promised himself, and in another one that brings less. No world: only what is told and
/// what is made of it.
fn a_success_is_told() -> Result<String, String> {
    use judging::{Heard, Lived, On, Tells, Temper};
    let (givens, metal, cloth) = (Givens::default(), key_of("metal"), key_of("cloth"));
    let day = |year: i32| Day(year * calendar::DAYS_IN_YEAR);
    // Five years with a thousand pounds in it, and each year as much more, or less, as if iron had fetched three tenths more, or less.
    let founder = |beside: f64| { let mut l = Lived::default(); for year in 1..=5 { l.sees(&givens, day(year), metal, 1000.0, 1000.0 * beside); } l };
    let now = day(5);
    // Those who live on business there: he, and others with as much again who never founded anything.
    let of_town = |who: &Lived| { let mut t = Tells::default(); t.began(&givens, who.came(), 1500.0); t.began(&givens, &[], 1500.0); t.told() };
    let hears = |told: &judging::Told, share: f64| { let mut h = Heard::default(); h.hears(&givens, now, told, share, share > 0.5); if share > 0.5 { h.is_one_of(told, share); } h };
    let (none, rich, poor) = (Lived::default(), founder(0.3), founder(-0.3));
    let [there, next, unlucky, nowhere] = [hears(&of_town(&rich), 0.95), hears(&of_town(&rich), 0.05), hears(&of_town(&poor), 0.95), hears(&of_town(&none), 0.95)];
    let hopes = |h: &Heard, kind: Key| h.hopes(&givens, now, kind, &none, 0.0);
    let (iron, other, far, less) = (hopes(&there, metal), hopes(&there, cloth), hopes(&next, metal), hopes(&unlucky, metal));
    if hopes(&nowhere, metal) != 0.0 { return Err("where nobody founded anything something is heard of it".to_string()); }
    if !(iron > other && other > 0.0 && far > 0.0 && far < iron && iron < 0.3 && less < 0.0) { return Err(format!("iron {iron:.3}, cloth {other:.3}, iron in the next town {far:.3}, and where it brought less {less:.3}")); }
    // He knows of it already, and is told nothing new.
    let (his, alone) = (there.hopes(&givens, now, metal, &rich, 1500.0), nowhere.hopes(&givens, now, metal, &rich, 1500.0));
    if (his - alone).abs() > 1e-9 { return Err(format!("he who has it hopes for {his:.4} more, and by what he saw himself for {alone:.4}")); }
    // It moves what he hopes and not what he is like; and a loan that was lost is another matter.
    let temper = Temper::draw(&givens, Chance::new(NUMBER).who(key_of("a founder")), 0.1);
    let [plain, moved] = [0.0, iron].map(|came| temper.hopes_of(&givens, metal, came));
    if (moved / plain - 1.0 - iron).abs() > 1e-9 { return Err("a temper took part of it".to_string()); }
    if rich.lost(&givens, now, On::Share) != 0.0 { return Err("what was earned is counted as lost".to_string()); }
    // It fades like a loss.
    let later = { let told = of_town(&rich); let mut h = Heard::default(); h.hears(&givens, day(35), &told, 0.95, true); h.hopes(&givens, day(35), metal, &none, 0.0) };
    if later >= iron / 3.0 { return Err(format!("thirty years on they still hope for {later:.3} more")); }
    Ok(format!("an ironworks that brings three tenths more than its sums makes others there hope for {:.1} in 100 more of iron, {:.1} of cloth, {:.1} of iron in the next town; one that brings less, for {:.1} less", iron * 100.0, other * 100.0, far * 100.0, -less * 100.0))
}

/// Somebody takes the coin out of the till of the largest bank every week until it shuts its doors.
fn a_bank_shuts() -> Result<String, String> {
    use board::{Door, Edit, EditWhat, LivesOn, On};
    let setup = common()?.starting(Start::HalfSettled);
    let mut world = begun(&setup)?;
    live(&mut world, 14, &setup)?;
    let (id, home) = world.board().banks.iter().filter(|b| b.1.serves()).max_by_key(|b| b.1.owes_savers + b.1.notes).map(|b| (b.0, b.1.town)).ok_or("there is no bank on the first day")?;
    let fears = |world: &World, here: bool| {
        let groups = world.board().groups_alive().filter(|(_, g)| g.gone.is_none() && (g.town == home) == here);
        groups.map(|(_, g)| g.loses[On::Bank as usize] as f64).fold(0.0, f64::max)
    };
    if fears(&world, true) > 0.0 { return Err("somebody fears for his savings before any bank has shut".to_string()); }
    let mut days = 0;
    while world.board().banks[id].door == Door::Open {
        if days > 400 { return Err(format!("a bank without a pound in its till is open after {days} days")); }
        let robbed = Edit { day: world.today() + 1, what: EditWhat::GiveCoin { to: Party::Bank(id), coin: Coin(-1_000_000 * ONE) }, off: false };
        world.day(&[robbed]).map_err(|why| why_stopped(&why, &setup, world.board()))?;
        live(&mut world, 6, &setup)?;
        days += 7;
    }
    let owed = world.board().banks[id].owes_savers;
    // They look into their books once a week, and the week after it is told.
    live(&mut world, 16, &setup)?;
    let (here, said) = (fears(&world, true), world.board().first_lost(world.givens(), home, LivesOn::Business, On::Bank, 0.0, Default::default()));
    if !(here > 0.0) { return Err(format!("the bank of {} has shut with {:.0} pounds of its savers, and none of them fears for his coin", world.board().towns[home].name, owed.to_f64())); }
    if !(said > 0.0) { return Err("nobody tells what was lost there".to_string()); }
    live(&mut world, 60, &setup)?;
    let told = world.board().towns_alive().filter(|t| t.0 != home).filter(|t| world.board().first_lost(world.givens(), t.0, LivesOn::Business, On::Bank, 0.0, Default::default()) > 0.0).count();
    if told == 0 { return Err("no other town has heard of it after two months".to_string()); }
    Ok(format!("it shut after {days} days; of a hundred pounds in a year its savers reckon to lose up to {:.1}, and in {told} other towns it is heard of", here * 100.0))
}

/// Families with more at the bank than in the drawer, twice: with the coin in their drawers, and with all of that taken away. For a week they buy the same things, for
/// the stall draws on what lies at the bank. Not for as many pounds: whoever has less coin lays in less lamp oil for the winter. They once bid by what was in the drawer alone, and went without until their next errand to the bank, a month later.
fn bought_from_the_bank() -> Result<String, String> {
    use world::{Ear, books::Terms};
    let setup = common()?.starting(Start::Settled);
    let mut world = begun(&setup)?;
    // Until some of them have been to the bank and left most there. They go once a month, each on a day of their own, so on one evening there may be nobody.
    let mut savers: Vec<Party> = Vec::new();
    for _ in 0..5 {
        live(&mut world, 12, &setup)?;
        let books = world.books();
        let mut saved: BTreeMap<Party, Coin> = BTreeMap::new();
        for (_, d) in books.deals().filter(|(_, d)| d.ended.is_none() && matches!(d.to, Party::Group(_))) { if let Terms::Savings { owed } = d.terms { *saved.entry(d.to).or_default() += owed; } }
        savers = saved.into_iter().filter(|(who, much)| books.purses_of(*who).first().is_some_and(|p| books.coin(*p).is_some() && *much > books.coin(*p) && books.can_pay(*p) > *much)).map(|s| s.0).collect();
        if !savers.is_empty() { break; }
    }
    if savers.is_empty() { return Err("no family has more at a bank than in its drawer".to_string()); }
    let bought = |empty: bool| -> Result<(BTreeSet<WareId>, f64), String> {
        let mut world = World::fetch(&world.keep()).map_err(|e| e.to_string())?;
        world.listen(Some(Ear::new(savers.clone(), Vec::new())));
        let takes: Vec<Edit> = savers.iter().filter(|_| empty).map(|who| Edit { day: world.today() + 1, what: EditWhat::GiveCoin { to: *who, coin: Coin(-1_000_000 * ONE) }, off: false }).collect();
        let (mut what, mut all) = (BTreeSet::new(), 0.0);
        for day in 0..7 {
            world.day(if day == 0 { &takes } else { &[] }).map_err(|why| why_stopped(&why, &setup, world.board()))?;
            // On the first day some of them had bid before anybody came.
            if day == 0 { continue; }
            for t in world.heard().trades.iter().filter(|t| savers.contains(&t.buyer) && matches!(setup.facts.wares[t.ware], facts::Ware::Good(_))) {
                what.insert(t.ware);
                all += (t.coin - t.later).to_f64();
            }
        }
        Ok((what, all))
    };
    let ((with, pounds), (without, fewer)) = (bought(false)?, bought(true)?);
    let still = with.intersection(&without).count();
    let said = format!("{} groups with more at a bank than in the drawer buy {} things for {pounds:.0} pounds in a week, and {still} of them, for {fewer:.0}, when nothing lies there", savers.len(), with.len());
    // Whoever has just lost what was in his drawer leaves the cupboard and the paint for another month, and not what is on his table.
    let on_table = cost::eaten_at_home(&setup.facts);
    let hungry: Vec<&str> = with.difference(&without).filter_map(|w| if let facts::Ware::Good(g) = setup.facts.wares[*w] { Some(g) } else { None }).filter(|g| on_table[g.index()] > 0.0).map(|g| &*setup.facts.goods[g].name).collect();
    if !hungry.is_empty() || 2 * still < with.len() { Err(format!("{said}; of what they ate they no longer buy {hungry:?}")) } else { Ok(said) }
}

/// A widow with two hundred pounds loses a loan of fifty. No world: only the sum by which everybody judges how likely a loss is.
fn a_loss_is_learnt() -> Result<String, String> {
    use judging::{Lived, On, Temper};
    let (givens, day, told, has) = (Givens::default(), |year: i32| Day(year * calendar::DAYS_IN_YEAR), 0.004, 200.0);
    let mut lived = Lived::default();
    let fears = |l: &Lived, year: i32| l.loses(&givens, day(year), On::Safe, told, has);
    if fears(&lived, 0) != told { return Err("whoever has lent nothing does not believe what he was told".to_string()); }
    // Five calm years with a quarter of it out, and then it is gone.
    for year in 1..=5 { lived.risks(&givens, day(year), On::Safe, 50.0, 0.0); }
    let calm = fears(&lived, 5);
    lived.risks(&givens, day(5), On::Safe, 0.0, 50.0);
    let (after, later) = (fears(&lived, 5), fears(&lived, 45));
    if !(calm < told && after > told && later < after && later > told / 2.0) { return Err(format!("told {told}, after calm years {calm}, after the loss {after}, forty years on {later}")); }
    if lived.loses(&givens, day(5), On::Share, 0.0, has) != 0.0 { return Err("a loan that was lost frightens him of shares".to_string()); }
    // The same name is the same person, wherever he is asked.
    let who = Chance::new(NUMBER).who(key_of("a widow"));
    if Temper::draw(&givens, who, 0.1) != Temper::draw(&givens, who, 0.1) { return Err("one person has two tempers".to_string()); }
    Ok(format!("of a hundred pounds in a year {:.2} at first, {:.2} after calm years, {:.2} after the loss, {:.2} forty years on", told * 100.0, calm * 100.0, after * 100.0, later * 100.0))
}

/// Three banks, one of which shuts its doors, and twenty people in four towns who pay one another at random,
/// save, draw, borrow and bring notes for coin. No world and no reasons: only the books. After every round
/// all coin and all paper have to be somewhere, and to be of somebody.
fn notes_go_round() -> Result<String, String> {
    use world::books::{BookAct, BookDone, Books, Deal, Pledge, Terms, Why};
    const ROUNDS: i32 = 4000;
    let facts = &work_out(&mut Args::new(Vec::new()))?.catalogue;
    let mut b = Books::new(facts);
    let luck = Chance::new(NUMBER).why("notes go round");
    let day = |n: i32| Day(n);
    let banks: Vec<(BankId, PurseId)> = (0..3u32).map(|n| (BankId(n), b.open_purse(Party::Bank(BankId(n)), TownId(n)))).collect();
    let people: Vec<(Party, PurseId)> = (0..40u32).map(|n| (Party::Group(GroupId(n % 20)), b.open_purse(Party::Group(GroupId(n % 20)), TownId((n + n / 20) % 4)))).collect();
    for (n, (_, purse)) in banks.iter().enumerate() { b.act(BookAct::Coin { purse: *purse, coin: Coin((n as i64 + 1) * 1000 * ONE) }, day(0)); }
    for (_, purse) in &people { b.act(BookAct::Coin { purse: *purse, coin: Coin(100 * ONE + 7) }, day(0)); }
    let coin: i64 = b.purses().map(|(_, p)| p.coin.0).sum();
    // The third bank's paper is taken in the fourth town too, which has none.
    let passes = |n: usize| if n == 2 { vec![TownId(2), TownId(3)] } else { vec![TownId(n as u32)] };
    let (mut most, mut turned) = (Coin::NONE, 0);
    let mut deals: Vec<DealId> = Vec::new();
    // Everybody has a purse in two towns and owes something to the next one every few days, and many fetch it from their bank.
    for (n, ((from, from_purse), (to, to_purse))) in people.iter().zip(people.iter().cycle().skip(1)).enumerate() {
        let terms = Terms::Dues { a_month: ByMonth::of(Coin((40 + 9 * n as i64) * ONE + 1)), why: Why::Relief };
        b.act(BookAct::Agree(Deal { key: Key(n as u64), from: *from, from_purse: *from_purse, to: *to, to_purse: *to_purse, terms, since: day(0), until: None, every: 5 + n as i32 % 3, behind: Coin::NONE, missed: 0, ended: None }), day(0));
    }
    for round in 1..=ROUNDS {
        let luck = luck.nth(round as i64);
        let some = |what: &str, of: usize| luck.why(what).below(of as u64) as usize;
        let much = Coin((some("much", 90 * ONE as usize) + 1) as i64);
        let ((who, purse), (_, other)) = (people[some("who", people.len())], people[some("whom", people.len())]);
        let (bank, till) = banks[some("bank", banks.len())];
        let today = day(round);
        if round % 50 == 1 {
            // Now and then a bank wants fewer of its notes about than there are: then each that comes home takes coin out of its till for good.
            for (n, (bank, till)) in banks.iter().enumerate() {
                let most = if luck.why("few").nth(n as i64).below(3) == 0 { 0 } else { 2500 };
                b.act(BookAct::Paper { bank: *bank, till: *till, most: Coin(most * ONE), passes: passes(n) }, today);
            }
        }
        let deal = |terms: Terms| Deal { key: Key(round as u64), from: if matches!(terms, Terms::Loan { .. }) { who } else { Party::Bank(bank) }, from_purse: if matches!(terms, Terms::Loan { .. }) { purse } else { till }, to: if matches!(terms, Terms::Loan { .. }) { Party::Bank(bank) } else { who }, to_purse: if matches!(terms, Terms::Loan { .. }) { till } else { purse }, terms, since: today, until: None, every: 30, behind: Coin::NONE, missed: 0, ended: None };
        let act = match some("does", 8) {
            0..=2 => BookAct::Pay { from: purse, to: other, most: much, why: Why::Sold },
            3 => BookAct::Agree(deal(Terms::Savings { owed: much })),
            4 => BookAct::Agree(deal(Terms::Loan { kind: facts::LoanKind::Safe, lent: Coin::NONE, owed: Coin::NONE, rate: Price(ONE / 20), days: 300, against: Pledge::Taxes })),
            5 if !deals.is_empty() => BookAct::Settle { deal: deals[some("which", deals.len())], coin: if some("back", 2) == 0 { much } else { -much } },
            6 => BookAct::Cash { purse, of: if some("of one", 2) == 0 { Some(bank) } else { None }, most: much },
            _ => BookAct::Pay { from: till, to: purse, most: much, why: Why::Interest },
        };
        match b.act(act, today) {
            BookDone::Agreed(id) => if !deals.contains(&id) { deals.push(id) },
            BookDone::Refused => turned += 1,
            _ => {}
        }
        if round == ROUNDS / 2 { b.act(BookAct::Shut { bank: banks[1].0 }, today); }
        if round == ROUNDS * 3 / 4 {
            for id in b.owes(Party::Bank(banks[1].0)) { b.act(BookAct::PayOut { deal: id, coin: much }, today); }
            b.act(BookAct::Unshut { bank: banks[1].0 }, today);
        }
        if round == ROUNDS * 7 / 8 { b.act(BookAct::PassOn { from: Party::Bank(banks[0].0), to: Party::Bank(banks[2].0), home: TownId(2) }, today); }
        // The mornings, on which savings that were asked for in vain are tried again.
        b.fall_due(today);
        most = most.max(b.all_paper());
        let there: i64 = b.purses().map(|(_, p)| p.metal().0).sum();
        if there != coin { return Err(format!("in round {round} there is {there} of coin, and there was {coin}")); }
        if let Some((_, p)) = b.purses().find(|(_, p)| p.coin.0 < 0) { return Err(format!("in round {round} {:?} has paid {} more than was there", p.owner, -p.coin.0)); }
        // Going through all of the books takes longer than changing them.
        if round % 40 != 0 && round != ROUNDS { continue; }
        // What was put in on the first day is counted as added since: the books were not begun by a world.
        let wrong: Vec<String> = b.check(facts).into_iter().filter(|f| f.what != "books.fault.coin_out_of_nowhere").map(|f| format!("{} {:?} {}", f.what, f.who, f.by)).collect();
        if !wrong.is_empty() { return Err(format!("in round {round}: {}", wrong.join("; "))); }
    }
    if !most.is_some() { return Err("no bank ever wrote a note".to_string()); }
    Ok(format!("{:.0} pounds of paper at the most beside {:.0} of coin, in {ROUNDS} rounds, of which {turned} were refused", most.to_f64(), Coin(coin).to_f64()))
}

/// Five landlords have let fields to the farms of a town. For a century they let them again piece by piece as their leases run out, sell some
/// to one another and leave them to one another. No world and no reasons: only the books. All the time there are as many hectares in the
/// leases as there were, nobody has more than two of them with the farms, and nobody is owed the rent of more than half a year.
fn fields_let_again() -> Result<String, String> {
    use world::books::{BookAct, BookDone, Books, Deal, Leased, RENT_STANDS, Terms};
    const DAYS: i32 = 100 * calendar::DAYS_IN_YEAR;
    let facts = &work_out(&mut Args::new(Vec::new()))?.catalogue;
    let mut b = Books::new(facts);
    let luck = Chance::new(NUMBER).why("fields let again");
    let farms = Party::Farms(TownId(0));
    let pays = b.open_purse(farms, TownId(0));
    let lords: Vec<(Party, PurseId)> = (0..5u32).map(|n| (Party::Group(GroupId(n)), b.open_purse(Party::Group(GroupId(n)), TownId(0)))).collect();
    let new = |(to, to_purse): (Party, PurseId), m2: i64, a_m2: f64, today: Day, days: i32| Deal { key: Key(today.0 as u64), from: farms, from_purse: pays, to, to_purse, terms: Terms::Lease { what: Leased::Farm { tract: TractId(0), m2 }, a_month: ByMonth::of(m2 as f64 * a_m2).kept() }, since: today, until: Some(today + days), every: 91, behind: Coin::NONE, missed: 0, ended: None };
    for (n, l) in lords.iter().enumerate() { b.act(BookAct::Agree(new(*l, 1_000_000 * (n as i64 + 1), 1e-5, Day(0), 900 + 400 * n as i32)), Day(0)); }
    let all = |b: &Books| -> Vec<(DealId, Party, i64, Option<Day>)> { b.owes(farms).into_iter().filter_map(|id| match b.deal(id).terms { Terms::Lease { what: Leased::Farm { m2, .. }, .. } => Some((id, b.deal(id).to, m2, b.deal(id).until)), _ => None }).collect() };
    let whole: i64 = all(&b).iter().map(|l| l.2).sum();
    let (mut let_again, mut most) = (0, 0);
    for d in 1..=DAYS {
        let (today, luck) = (Day(d), luck.nth(d as i64));
        // In some years the farms have coin and in others none.
        if d / 1000 % 2 == 0 && d % 30 == 0 { b.act(BookAct::Coin { purse: pays, coin: Coin(200 * ONE) }, today); }
        for deal in b.fall_due(today).into_iter().map(|k| b.deal(k.deal)) {
            if let Terms::Lease { a_month, .. } = deal.terms && deal.behind.0 > a_month.0.0 * RENT_STANDS { return Err(format!("on day {d} {:.2} pounds are behind on a rent of {:.2} a month", deal.behind.to_f64(), a_month.to_f64().0)); }
        }
        let of = |b: &Books, lord: Party| { let mut his: Vec<_> = all(b).into_iter().filter(|l| l.1 == lord).collect(); his.sort_by_key(|l| (l.3, l.0)); his };
        for lord in lords.iter().filter(|_| d % 7 == 0) {
            let Some((id, _, m2, Some(until))) = of(&b, lord.0).first().copied().filter(|l| l.3.is_some_and(|u| u - today < 120)) else { continue };
            if until - today < 14 {
                b.act(BookAct::Fields { deal: id, m2: 0, a_month: ByMonth::NONE, until: Some(today + 365) }, today);
                continue;
            }
            // As on a market with several prices: in two lots, and not all of it.
            for part in [0.4, 0.3] { if b.act(BookAct::LetAnew(new(*lord, (m2 as f64 * part) as i64, 1.2e-5, today, 2300 + luck.why("years").below(1900) as i32)), today) != BookDone::Refused { let_again += 1; } }
        }
        let lord = lords[luck.why("who").below(5) as usize];
        let his = of(&b, lord.0);
        if luck.why("sells").below(300) == 0 && let (Some((id, _, m2, _)), Some(other)) = (his.last().copied(), lords.iter().find(|l| l.0 != lord.0)) {
            let rent = match b.deal(id).terms { Terms::Lease { a_month, .. } => a_month, _ => ByMonth::NONE };
            b.act(BookAct::Fields { deal: id, m2: -(m2 / 10), a_month: ByMonth::of(Coin(-(rent.0.0 / 10))), until: None }, today);
            b.act(BookAct::Agree(new(*other, m2 / 10, 1e-5, today, 3000)), today);
        } else if d % 9000 == 0 && let Some(other) = lords.iter().find(|l| l.0 != lord.0) {
            // He leaves everything to another, and somebody new comes to land.
            b.act(BookAct::PassOn { from: lord.0, to: other.0, home: TownId(0) }, today);
            b.act(BookAct::Open { owner: lord.0, town: TownId(0) }, today);
        }
        let now = all(&b);
        if now.iter().map(|l| l.2).sum::<i64>() != whole { return Err(format!("on day {d} {} square metres are let, and {whole} were at first", now.iter().map(|l| l.2).sum::<i64>())); }
        for l in &lords { most = most.max(now.iter().filter(|x| x.1 == l.0).count()); }
        if most > 2 { return Err(format!("on day {d} a landlord has {most} leases with the farms of one town")); }
    }
    if let_again < 50 { return Err(format!("only {let_again} lots were let again in a hundred years")); }
    Ok(format!("{let_again} lots let again in a hundred years, on {most} leases at the most for each landlord"))
}

/// Twelve houses with two purses each owe one another at random, and each belongs to two families. Then eight of them end on one day, among them some whose coin lies where none of
/// their bills is made out, and some who owe one another in a ring. No world: only the books, asked once a week what is to be done. Nobody loses anything as long as
/// whoever owes it has a penny, what is over is with the families, no coin comes or goes, and within a year and a day and some weeks nothing of the eight is left.
fn over_and_gone() -> Result<String, String> {
    use world::books::{A_YEAR_AND_A_DAY, After, BookAct, Books, Deal, Terms, Why};
    let facts = &work_out(&mut Args::new(Vec::new()))?.catalogue;
    let mut b = Books::new(facts);
    let luck = Chance::new(NUMBER).why("over and gone");
    let house = |n: u32| Party::Merchant(MerchantId(n));
    let families: Vec<PurseId> = (0..3u32).map(|n| b.open_purse(Party::Group(GroupId(n)), TownId(n))).collect();
    let council = b.open_purse(Party::Council(TownId(0)), TownId(0));
    let deal = |key: u64, from: Party, from_purse: PurseId, to: Party, to_purse: PurseId, terms: Terms, until: Option<Day>| Deal { key: Key(key), from, from_purse, to, to_purse, terms, since: Day(0), until, every: 30, behind: Coin::NONE, missed: 0, ended: None };
    let mut desks: Vec<[PurseId; 2]> = Vec::new();
    for n in 0..12u32 {
        let two = [b.open_purse(house(n), TownId(n % 3)), b.open_purse(house(n), TownId((n + 1) % 3))];
        // At home all of it, and at the desk nothing: a poor one, a rich one, one with nothing at all.
        b.act(BookAct::Coin { purse: two[0], coin: Coin([40, 900, 0][n as usize % 3] * ONE + n as i64) }, Day(0));
        for (k, parts) in [(n % 3, 700), ((n + 1) % 3, 300)] { b.act(BookAct::Agree(deal(1000 + n as u64 * 2 + k as u64, house(n), two[0], Party::Group(GroupId(k)), families[k as usize], Terms::Owned { of: house(n), parts }, None)), Day(0)); }
        desks.push(two);
    }
    for k in 0..140u64 {
        let luck = luck.nth(k as i64);
        // The first eight in a ring, and then as it comes.
        let (from, to) = if k < 8 { (k as usize, (k as usize + 1) % 8) } else { (luck.why("who").below(12) as usize, luck.why("whom").below(12) as usize) };
        let owed = Coin((luck.why("how much").below(30 * ONE as u64) + 1) as i64);
        b.act(BookAct::Agree(deal(k, house(from as u32), desks[from][1], house(to as u32), desks[to][1], Terms::Trust { owed, good: GoodId(0), backs: Vec::new() }, Some(Day(20 + luck.why("when").below(150) as i32)))), Day(0));
    }
    // One of them has a hundred pounds at a bank that has lent out all but forty.
    let (bank, till) = (Party::Bank(BankId(0)), b.open_purse(Party::Bank(BankId(0)), TownId(0)));
    b.act(BookAct::Agree(deal(500, bank, till, house(1), desks[1][0], Terms::Savings { owed: Coin(100 * ONE) }, None)), Day(0));
    b.act(BookAct::Pay { from: till, to: desks[11][0], most: Coin(60 * ONE), why: Why::Lent }, Day(0));
    let coin = |b: &Books| -> i64 { b.purses().map(|p| p.1.coin.0).sum() };
    let (all, ended) = (coin(&b), Day(60));
    let (mut last, mut lost, mut rest) = (ended, 0i64, Coin::NONE);
    for day in 1..ended.0 + A_YEAR_AND_A_DAY + 40 {
        let day = Day(day);
        b.fall_due(day);
        let open: Vec<u32> = (0..8).filter(|n| !b.purses_of(house(*n)).is_empty()).collect();
        if day < ended || day.0 % 7 != 0 || open.is_empty() { continue; }
        last = day;
        for n in open {
            let had = b.can_pay(families[0]) + b.can_pay(families[1]) + b.can_pay(families[2]);
            for act in b.winds_up(house(n), After::Nobody(Some((Party::Council(TownId(0)), TownId(0)))), day - ended > A_YEAR_AND_A_DAY, day) {
                if let BookAct::WriteOff { deal, .. } = act {
                    let has: Coin = b.purses_of(house(n)).into_iter().map(|p| b.can_pay(p)).sum();
                    if let Terms::Trust { owed, .. } = b.deal(deal).terms { lost += owed.0; }
                    if has.is_some() { return Err(format!("house {n} has {:.2} pounds on {} and pays no more of what it owes", has.to_f64(), written(day))); }
                }
                b.act(act, day);
            }
            rest += b.can_pay(families[0]) + b.can_pay(families[1]) + b.can_pay(families[2]) - had;
        }
        if coin(&b) != all { return Err(format!("there are {} of coin on {}, and there were {all}", coin(&b), written(day))); }
        let wrong: Vec<String> = b.check(facts).into_iter().filter(|f| f.what != "books.fault.coin_out_of_nowhere").map(|f| format!("{} {:?} {}", f.what, f.who, f.by)).collect();
        if !wrong.is_empty() { return Err(format!("on {}: {}", written(day), wrong.join("; "))); }
    }
    let left: Vec<String> = (0..8).filter(|n| !b.purses_of(house(*n)).is_empty() || !b.owes(house(*n)).is_empty() || !b.is_owed(house(*n)).is_empty()).map(|n| format!("house {n}: {} purses, owes {}, is owed {}", b.purses_of(house(n)).len(), b.owes(house(n)).len(), b.is_owed(house(n)).len())).collect();
    if !left.is_empty() { return Err(format!("a year and a day later there are still {}", left.join("; "))); }
    if b.names().any(|n| (0..8).any(|k| n.0 == house(k))) { return Err("somebody still talks of a house that is no more".to_string()); }
    if b.coin(council).is_some() { return Err("the council has what belongs to those who owned the houses".to_string()); }
    if !rest.is_some() { return Err("nobody who owned a house had anything of what was over".to_string()); }

    // The desks at which the other four have had nothing for a year are closed, and two years later others have those places. The purse that somebody had first is his first all the same.
    let there = b.rows();
    let first: Vec<PurseId> = (8..12).map(|n| b.purses_of(house(n))[0]).collect();
    let mut day = last;
    while day - last < 3 * 366 + 40 {
        day = day + 30;
        b.fall_due(day);
        b.tidy(day);
    }
    let away = (8..12).filter(|n| b.purses_of(house(*n)).len() > 1 && b.coin(b.purses_of(house(*n))[1]).is_none() && b.owes(house(*n)).is_empty()).count();
    if away > 0 { return Err(format!("{away} desks at which nothing has been for years are still open")); }
    for n in 0..10 { b.act(BookAct::Open { owner: house(40 + n / 2), town: TownId(1 - n % 2) }, day); }
    if b.rows()[0] != there[0] { return Err(format!("ten new purses, and there are {} rows where there were {}", b.rows()[0], there[0])); }
    for (n, id) in (8..12).zip(&first) { if b.purses_of(house(n)).first() != Some(id) { return Err(format!("the first purse of house {n} is another now")); } }
    for n in 40..45 { if b.purse(b.purses_of(house(n))[0]).home != TownId(1) { return Err(format!("the first purse of house {n} is not the one that it was given first")); } }
    let wrong = b.check(facts).into_iter().find(|f| f.what != "books.fault.coin_out_of_nowhere");
    if let Some(f) = wrong { return Err(format!("with old places given to others: {} {:?} {}", f.what, f.who, f.by)); }

    // One without a penny ends who owes two landlords rent, and a neighbour more than that, and whose two customers have still to pay. The landlords come first, and each has one of the two.
    let mut b = Books::new(facts);
    let purse: Vec<PurseId> = (0..6u32).map(|n| b.open_purse(house(n), TownId(0))).collect();
    let rent = |a_month: Coin| Terms::Lease { what: world::books::Leased::Rooms { street: StreetId(0), rooms: 1 }, a_month: ByMonth::of(a_month) };
    let bill = |owed: Coin| Terms::Trust { owed, good: GoodId(0), backs: Vec::new() };
    for (n, terms) in [(1, rent(Coin(15 * ONE))), (2, rent(Coin(15 * ONE))), (3, bill(Coin(100 * ONE)))] { b.act(BookAct::Agree(deal(n, house(0), purse[0], house(n as u32), purse[n as usize], terms, None)), Day(0)); }
    for n in [4, 5] { b.act(BookAct::Agree(deal(n, house(n as u32), purse[n as usize], house(0), purse[0], bill(Coin(20 * ONE)), Some(Day(300)))), Day(0)); }
    for day in 1..70 { b.fall_due(Day(day)); }
    for act in b.winds_up(house(0), After::Nobody(None), false, Day(70)) { b.act(act, Day(70)); }
    for n in [1, 2] {
        let has: i64 = b.is_owed(house(n)).into_iter().filter(|d| b.deal(*d).from != house(0)).map(|d| if let Terms::Trust { owed, .. } = b.deal(d).terms { owed.0 } else { 0 }).sum();
        if has != 20 * ONE { return Err(format!("landlord {n} of one who ended has {:.2} pounds of what others owed that one, and not 20", Coin(has).to_f64())); }
    }
    Ok(format!("eight houses of twelve were out of the books after {} days; those who owned them had {:.0} pounds, and {:.0} were lost to others", last - ended, rest.to_f64(), Coin(lost).to_f64()))
}

/// Fifteen houses in three towns who let one another have goods on trust at random, pay, pass on what others have promised them, pay with it, go back
/// with it, forgive some of it and take over one another's business. No world and no reasons: only the books. After every act what is owed in all has changed by
/// just as much as the act says.
fn promises_go_round() -> Result<String, String> {
    use world::books::{BookAct, BookDone, Books, Deal, Terms, Why};
    const ROUNDS: i32 = 6000;
    let facts = &work_out(&mut Args::new(Vec::new()))?.catalogue;
    let mut b = Books::new(facts);
    let luck = Chance::new(NUMBER).why("promises go round");
    let houses: Vec<(Party, PurseId)> = (0..15u32).map(|n| (Party::Merchant(MerchantId(n)), b.open_purse(Party::Merchant(MerchantId(n)), TownId(n % 3)))).collect();
    for (_, purse) in &houses { b.act(BookAct::Coin { purse: *purse, coin: Coin(200 * ONE + 7) }, Day(0)); }
    // Every third has a desk in the next town, with coin that nobody asks for by its name.
    for n in (0..15u32).step_by(3) {
        let there = b.open_purse(Party::Merchant(MerchantId(n)), TownId((n + 1) % 3));
        b.act(BookAct::Coin { purse: there, coin: Coin(150 * ONE + 11) }, Day(0));
    }
    let coin: i64 = b.purses().map(|(_, p)| p.coin.0).sum();
    let owed = |b: &Books, id: DealId| match b.deal(id).terms { Terms::Trust { owed, .. } if b.deal(id).ended.is_none() => owed.0, _ => 0 };
    let all = |b: &Books| -> i64 { b.deals().map(|(id, _)| owed(b, id)).sum() };
    let (mut passed_on, mut went_back, mut paid_with, mut ceded, mut refused) = (0, 0, 0, 0, 0);
    for round in 1..=ROUNDS {
        let luck = luck.nth(round as i64);
        let some = |what: &str, of: usize| luck.why(what).below(of.max(1) as u64) as usize;
        let today = Day(round / 4);
        let much = Coin((some("much", 40 * ONE as usize) + 1) as i64);
        let ((from, from_purse), (to, to_purse)) = (houses[some("who", 15)], houses[some("whom", 15)]);
        let deals: Vec<DealId> = b.deals().map(|d| d.0).collect();
        let one = deals.get(some("which", deals.len())).copied();
        let new = |owed: Coin| Deal { key: Key(round as u64), from, from_purse, to, to_purse, terms: Terms::Trust { owed, good: GoodId(0), backs: Vec::new() }, since: today, until: Some(today + 30 + some("days", 150) as i32), every: 30, behind: Coin::NONE, missed: 0, ended: None };
        let (had, there) = (all(&b), one.map_or(0, |id| owed(&b, id)));
        let own = |b: &Books, id: DealId, purse: PurseId| b.purse(purse).owner == b.deal(id).from;
        // By how much what is owed in all should change, from what the answer says.
        let (done, should): (BookDone, Option<i64>) = match (some("does", 11), one) {
            (0..=3, _) | (_, None) => {
                let done = b.act(BookAct::Agree(new(much)), today);
                let should = if done == BookDone::Refused { 0 } else { much.0 };
                (done, Some(should))
            }
            (4 | 5, Some(id)) => {
                let its_own = own(&b, id, to_purse);
                let done = b.act(BookAct::HandOn { deal: id, purse: to_purse, much }, today);
                if done != BookDone::Refused { passed_on += 1; }
                let should = if done != BookDone::Refused && its_own { -much.0.min(there) } else { 0 };
                (done, Some(should))
            }
            (6, Some(id)) => {
                // Something that whoever owes it has from others.
                let has: Vec<DealId> = b.is_owed(b.deal(id).from);
                let Some(with) = has.get(some("with", has.len())).copied() else { continue };
                let (its_own, was) = (b.deal(with).from == b.deal(id).to, owed(&b, with));
                let done = b.act(BookAct::PayWith { debt: id, with, worth: Price(ONE * 97 / 100) }, today);
                let off = if let BookDone::Paid(off) = done { paid_with += 1; off.0 } else { 0 };
                // If it is the word of whoever takes it, both are gone: how much of it, the promise itself tells.
                let gone = if its_own && off > 0 { was - owed(&b, with) } else { 0 };
                (done, Some(-off - gone))
            }
            (7, Some(id)) => {
                let done = b.act(BookAct::Settle { deal: id, coin: much }, today);
                let paid = if let BookDone::Paid(c) = done { c.0 } else { 0 };
                (done, Some(-paid))
            }
            (8, Some(id)) if some("forgives", 3) == 0 => {
                let done = b.act(BookAct::WriteOff { deal: id, coin: much }, today);
                let lost = if let BookDone::Paid(c) = done { c.0 } else { 0 };
                (done, Some(-lost))
            }
            (8, Some(id)) => {
                let backed = matches!(&b.deal(id).terms, Terms::Trust { backs, .. } if !backs.is_empty());
                let done = b.act(BookAct::GoesBack { deal: id }, today);
                let more = all(&b) - had;
                if more > 0 { went_back += 1; }
                if more != 0 && !(backed && more == there) { return Err(format!("in round {round} a promise of {there} went back and {more} more was owed")); }
                (done, None)
            }
            (10, Some(id)) => {
                // The same with a claim that nobody would take of his own will.
                let has: Vec<DealId> = b.is_owed(b.deal(id).from);
                let Some(with) = has.get(some("with", has.len())).copied() else { continue };
                let its_own = b.deal(with).from == b.deal(id).to;
                let done = b.act(BookAct::Cede { debt: id, with, much }, today);
                let off = if let BookDone::Paid(off) = done { ceded += 1; off.0 } else { 0 };
                (done, Some(if its_own { -2 * off } else { -off }))
            }
            // One house takes over another, and what the two owed each other is settled by it.
            _ if round % 500 == 0 => (b.act(BookAct::PassOn { from, to, home: b.purse(to_purse).home }, today), None),
            _ => (b.act(BookAct::Pay { from: from_purse, to: to_purse, most: much, why: Why::Sold }, today), Some(0)),
        };
        if done == BookDone::Refused { refused += 1; }
        if let Some(should) = should && all(&b) - had != should { return Err(format!("in round {round} {} is owed more than before, and it should be {should}: {done:?}", all(&b) - had)); }
        b.fall_due(today);
        let there: i64 = b.purses().map(|(_, p)| p.coin.0).sum();
        if there != coin { return Err(format!("in round {round} there is {there} of coin, and there was {coin}")); }
        if round % 40 != 0 && round != ROUNDS { continue; }
        let wrong: Vec<String> = b.check(facts).into_iter().filter(|f| f.what != "books.fault.coin_out_of_nowhere").map(|f| format!("{} {:?} {}", f.what, f.who, f.by)).collect();
        if !wrong.is_empty() { return Err(format!("in round {round}: {}", wrong.join("; "))); }
    }
    if passed_on == 0 || went_back == 0 || paid_with == 0 || ceded == 0 { return Err(format!("{passed_on} promises were passed on, {went_back} went back, {paid_with} debts were paid with others and {ceded} more with whatever there was")); }
    let lost: f64 = b.names().map(|n| n.1.lost.to_f64()).sum();
    Ok(format!("{passed_on} passed on, {went_back} gone back, {paid_with} debts paid with others and {ceded} with whatever there was, {refused} refused, in {ROUNDS} rounds; {:.0} pounds stand and {lost:.0} are remembered as lost", Coin(all(&b)).to_f64()))
}

/// The drawings came from another game and were asked for other sizes there. One that stops
/// halfway takes the picture with it, so all of them are made: what is on the showroom's sheets,
/// and thousands more in sizes, ages and states that a scene might ask for.
fn pieces() -> Result<String, String> {
    use kit::Kit;
    let all = super::showroom::many();
    let mut wrong = Vec::new();
    let mut worst: std::collections::BTreeMap<String, (f32, String)> = Default::default();
    let (mut made, mut bytes) = (0usize, 0usize);
    for piece in &all {
        for detail in [kit::Detail::Near, kit::Detail::Usual, kit::Detail::Far] {
            let mesh = drawn::Drawn.make(piece, detail);
            made += 1;
            bytes += mesh.points.len() * 20 + mesh.corners.len() * 4;
            let n = mesh.points.len();
            let whole = mesh.faces.len() == n && mesh.dyes.len() == n && mesh.corners.len() % 3 == 0 && mesh.corners.iter().all(|c| (*c as usize) < n);
            let finite = mesh.points.iter().chain(&mesh.faces).flatten().all(|v| v.is_finite() && v.abs() < 1000.0);
            // A house or a works keeps to the ground it was told, but for its eaves and its steps.
            if let (kit::PieceWhat::House(_) | kit::PieceWhat::Plant(_), true) = (&piece.what, finite) {
                let on = drawn::Drawn.stands_on(piece);
                let over = [0, 2].map(|k| mesh.points.iter().map(|p| p[k].abs()).fold(0.0f32, f32::max) - on[k / 2] / 2.0);
                // What the stand-in already took of its neighbour's ground, the scene leaves free.
                let plain = kit::Plain.make(piece, kit::Detail::Near);
                let taken = [0, 2].map(|k| plain.points.iter().map(|p| p[k].abs()).fold(0.0f32, f32::max) - on[k / 2] / 2.0);
                let far = (over[0] - taken[0].max(0.0)).max(over[1] - taken[1].max(0.0));
                // Of each kind the one that is furthest out says enough.
                let kind = match &piece.what { kit::PieceWhat::House(h) => format!("{:?}", h.style), kit::PieceWhat::Plant(p) => format!("{:?}", p.what), _ => String::new() };
                let known = worst.entry(kind).or_default();
                if far > known.0 { *known = (far, format!("{piece:?} at {detail:?}")); }
            }
            if !whole || !finite { wrong.push(format!("{piece:?} at {detail:?}: {}", if whole { "a corner is nowhere" } else { "its lists do not fit together" })); }
        }
        let on = drawn::Drawn.stands_on(piece);
        if !on.iter().all(|m| m.is_finite() && *m > 0.0) { wrong.push(format!("{piece:?} stands on {on:?}")); }
    }
    wrong.extend(worst.iter().filter(|(_, (far, _))| *far > 3.0).map(|(kind, (far, which))| format!("{kind} reaches {far:.1} m past its ground: {which}")));
    let many = wrong.len();
    wrong.truncate(12);
    if wrong.is_empty() { Ok(format!("{made} shapes of {} pieces, {} MB", all.len(), bytes / 1_000_000)) } else { Err(format!("{many} are wrong, of {made}:\n{}", wrong.join("\n"))) }
}

/// How many copies of the program share the tests, and the threads each of them takes.
const COPIES: usize = 4;
const THREADS: usize = 8;

/// Which test comes when, by its place in [`ALL`]; and how long each took, name and seconds, written by whoever ran it. Both lie in the folder that the copies share.
const TURNS: &str = "turns";
const TOOK: &str = "took";
/// What they took the last time, beside the program.
const TIMES: &str = "smoke-times.txt";

/// All of them, side by side. Every copy of the program takes the next test that nobody has taken yet, those first that took longest the last time: so none waits for
/// one that had the long ones. What they write down carries the number of their process, so none gets in another's way.
pub fn side_by_side() -> bool {
    let begun = now();
    let Ok(program) = std::env::current_exe() else { return all("") };
    let threads = std::env::var("RAYON_NUM_THREADS").unwrap_or_else(|_| THREADS.to_string());
    // Beside the program and not among the scratch files of the computer: a world is some tens of megabytes.
    let shared = program.with_file_name(format!("smoke-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&shared);
    // All of them begin on the same planet, so it is made before they are called.
    if let Ok(common) = common() { let _ = std::fs::write(shared.join(PLANET), keep::to_bytes(&(&*common.setup.planet, common.took))); }
    let last = times_in(&program.with_file_name(TIMES));
    let mut turns: Vec<usize> = (0..ALL.len()).collect();
    // Of one that nobody has timed yet nobody knows whether it is long.
    turns.sort_by(|a, b| { let took = |i: &usize| last.get(ALL[*i].name).copied().unwrap_or(f64::INFINITY); took(b).total_cmp(&took(a)) });
    if std::fs::write(shared.join(TURNS), turns.iter().map(|i| format!("{i}\n")).collect::<String>()).is_err() { return all("") }
    let copies: Vec<_> = (0..COPIES).map(|_| std::process::Command::new(&program).args(["check", "--turns"]).env("RAYON_NUM_THREADS", &threads).env(SHARED, &shared).spawn()).collect();
    let mut well = copies.into_iter().map(|c| c.and_then(|mut c| c.wait())).fold(true, |well, c| well & c.is_ok_and(|c| c.success()));
    let took: BTreeMap<String, f64> = std::fs::read_dir(&shared).into_iter().flatten().flatten().filter(|f| f.file_name().to_string_lossy().starts_with(TOOK)).flat_map(|f| times_in(&f.path())).collect();
    // A copy that broke down says nothing of the test that it was at.
    for lost in ALL.iter().filter(|s| !took.contains_key(s.name)) {
        well = false;
        println!("FAILED           {}\n                 it never came to an end", lost.name);
    }
    let _ = std::fs::write(program.with_file_name(TIMES), took.iter().map(|(name, s)| format!("{s:.1}\t{name}\n")).collect::<String>());
    let _ = std::fs::remove_dir_all(&shared);
    println!("{} of the {} passed, in {:.0} s; one after another they are {:.0} s", if well { "All" } else { "Not all" }, ALL.len(), begun.elapsed().as_secs_f64(), took.values().sum::<f64>());
    well
}

/// Name and seconds, a line each.
fn times_in(file: &std::path::Path) -> BTreeMap<String, f64> {
    std::fs::read_to_string(file).unwrap_or_default().lines().filter_map(|l| l.split_once('\t')).filter_map(|(s, name)| Some((name.to_string(), s.parse().ok()?))).collect()
}

/// One of the copies: takes one test after another from the common list until there is none left.
pub fn turns() -> bool {
    use std::io::Write;
    let Some(shared) = std::env::var_os(SHARED).map(PathBuf::from) else { return false };
    let mut well = true;
    for i in std::fs::read_to_string(shared.join(TURNS)).unwrap_or_default().lines().filter_map(|l| l.parse::<usize>().ok()) {
        let Some(smoke) = ALL.get(i) else { continue };
        // Only one can make this file, and whoever does has the test.
        if std::fs::File::create_new(shared.join(format!("taken-{i}"))).is_err() { continue; }
        let (passed, took) = one(smoke);
        well &= passed;
        let _ = std::fs::OpenOptions::new().create(true).append(true).open(shared.join(format!("{TOOK}-{}", std::process::id()))).and_then(|mut f| writeln!(f, "{took:.1}\t{}", smoke.name));
    }
    well
}

/// Runs all of them with a word in their name, with a line for each. True if every one passed.
pub fn all(word: &str) -> bool {
    let begun = now();
    let these: Vec<&Smoke> = ALL.iter().filter(|s| s.name.contains(word)).collect();
    // Whoever misspells a word has tried nothing, and should not read that all of it passed.
    if these.is_empty() {
        println!("No test has \"{word}\" in its name. There are:\n  {}", ALL.iter().map(|s| s.name).collect::<Vec<_>>().join("\n  "));
        return false;
    }
    let well = these.into_iter().fold(true, |well, s| well & one(s).0);
    println!("{} in {:.0} s", if well { "All passed" } else { "Not all passed" }, begun.elapsed().as_secs_f64());
    well
}

/// Runs one and says how it went. True if it passed, and the seconds it took.
fn one(smoke: &Smoke) -> (bool, f64) {
    let at = now();
    let came = (smoke.run)();
    let took = at.elapsed().as_secs_f64();
    match &came {
        Ok(more) => println!("passed  {took:>5.1} s  {}{}", smoke.name, if more.is_empty() { String::new() } else { format!(": {more}") }),
        Err(why) => println!("FAILED  {took:>5.1} s  {}\n{}", smoke.name, why.lines().map(|l| format!("                 {l}")).collect::<Vec<_>>().join("\n")),
    }
    (came.is_ok(), took)
}

/// Families hold ground, work it with their own hands, and what it bears comes into their own
/// stores, where they eat from it. Every beast among them is somebody's: all their parts of the herd of a town together are the whole of it, whoever has come and gone, and whoever has them when a common is fenced owes for them. In a half settled country they break new ground beside their fields with the hours that they have over, whatever the farm that
/// hires can pay for.
fn own_ground() -> Result<String, String> {
    let setup = common()?.starting(Start::HalfSettled);
    let mut world = begun(&setup)?;
    world.listen(Some(world::Ear::default()));
    let ha = |w: &World| w.board().holdings.iter().map(|h| h.ha as f64).sum::<f64>();
    live(&mut world, 21, &setup)?;
    let first = ha(&world);
    live(&mut world, DAYS, &setup)?;
    let board = world.board();
    let hours: f64 = board.groups.rows().iter().filter(|g| g.gone.is_none()).map(|g| g.own_hours as f64).sum();
    let (last, holders) = (ha(&world), board.holdings.iter().filter(|h| h.ha > 0.0).count());
    let owned: f64 = board.holdings.iter().map(|h| h.owned as f64).sum();
    if holders == 0 || first <= 0.0 { return Err("nobody holds any ground".to_string()); }
    if hours <= 0.0 { return Err(format!("{holders} groups hold {last:.0} ha and nobody works on them")); }
    let sums = world.sums();
    let of = |why: &str| sums.iter().filter(|(k, _)| k.0 == "people" && k.1 == why).map(|(_, n)| n.abs()).sum::<f64>();
    let (grown, eaten) = (of("grown"), of("eaten"));
    if grown <= 0.0 { return Err(format!("{holders} groups work {hours:.0} hours a day on ground of their own and nothing comes of it")); }
    if eaten <= 0.0 { return Err("nobody eats of it".to_string()); }
    let of_all = |what: &str| world.board().towns_alive().map(|(t, _)| world.thinks(Party::Farms(t)).into_iter().find(|x| x.0 == what).map_or(0.0, |x| x.1)).sum::<f64>();
    let (fresh, idle) = (of_all("small.fresh"), of_all("small.idle"));
    if fresh <= 0.0 { return Err(format!("they have {idle:.0} hours a day over and have broken no hectare of the waste in a year")); }
    let board = world.board();
    for (t, line) in board.towns_alive() {
        let (parts, worth) = board.holdings.iter().filter(|h| h.town == t).fold((0.0f64, 0.0f64), |s, h| (s.0 + h.beasts as f64, s.1 + h.worth as f64));
        if board.to_farm.get(t).is_some_and(|f| f.stock > 0.0) && ((parts - 1.0).abs() > 0.02 || worth <= 0.0) { return Err(format!("the families of {} have {parts:.3} of the beasts that they have, and what they have on the land is worth {worth:.0} pounds", line.name)); }
    }
    let said = format!("{holders} groups hold {last:.0} ha, {owned:.0} of them their own, and give them {hours:.0} hours a day; {fresh:.0} ha are new, with {idle:.0} hours a day over");
    // The law fences the commons. The cows that stood there go to whoever has the grass now, and he owes for them or has paid.
    let (law, answer) = setup.facts.laws.iter().find_map(|(id, l)| Some((id, l.answers.iter().position(|a| a.effects.iter().any(|e| e.what == "law.common" && e.to == Some(0.0)))?))).ok_or("no law fences the commons")?;
    // Pounds that the farms owe families for beasts, and those that the families' beasts are worth.
    let told = |w: &World| w.board().towns_alive().flat_map(|(t, _)| w.thinks(Party::Farms(t))).fold([0.0f64; 2], |s, (what, x)| match what.as_str() { "small.turned" => [s[0] + (-x).max(0.0), s[1]], "small.worth.beasts" => [s[0], s[1] + x], _ => s });
    let [owed, had] = told(&world);
    world.day(&[Edit { day: world.today() + 1, what: EditWhat::Law { law, answer: answer as u8 }, off: false }]).map_err(|why| why_stopped(&why, &setup, world.board()))?;
    let (mut owes, mut have) = (owed, had);
    for _ in 0..5 {
        live(&mut world, 7, &setup)?;
        let [a, b] = told(&world);
        (owes, have) = (owes.max(a), have.min(b));
    }
    let (owes, lost) = (owes - owed, had - have);
    if owes < 0.5 * lost { return Err(format!("the commons are fenced, families have {lost:.0} pounds of beasts less, and the great farms owe them {owes:.0}")); }
    Ok(format!("{said}; when the commons are fenced they have {lost:.0} pounds of beasts less, and the great farms owe them {owes:.0}"))
}

/// What lies in all stores, ricks and lofts is as much more after two months as was reaped, milked and made, less what was sown, fed,
/// eaten and went bad (`iso-run food`).
fn food_adds_up() -> Result<String, String> {
    let setup = common()?.starting(Start::Settled);
    let mut world = begun(&setup)?;
    world.listen(Some(world::Ear::default()));
    live(&mut world, 3, &setup)?;
    let [eaten, land, stores] = super::food::drawn_up(&mut world, &setup.facts, 60)?;
    let line = format!("{eaten:.0} million kilocalories eaten in two months; {land:.1} on the land and {stores:.1} in the stores went a way that nobody wrote down");
    if eaten > 0.0 && land.abs().max(stores.abs()) < 0.002 * eaten { Ok(line) } else { Err(line) }
}

/// The tonnes of fourteen elements that were in the ground, the soil, goods and walls when the counting began are there after some
/// months, in those or in heaps, water and air (`iso-run matter --ledger`). What the scales say lies in the stores does lie there.
/// And whatever was left lying is laid out as lodes for whoever digs.
fn matter_adds_up() -> Result<String, String> {
    let setup = common()?.starting(Start::Settled);
    let mut world = begun(&setup)?;
    live(&mut world, 95, &setup)?;
    let b = world.matter().ok_or("the counting never began")?;
    let (gap, over) = super::ledger::gaps(&b);
    let worst = gap.iter().zip(&over).map(|(g, o)| g.abs() / o.max(1.0)).fold(0.0, f64::max);
    let unseen: f64 = b.unseen.iter().map(|u| u.1.abs() / u.2.max(1.0)).fold(0.0, f64::max);
    let heaps: f64 = b.stuffs.iter().find(|s| s.0 == "heaps").map_or(0.0, |s| s.2.iter().sum());
    let lodes = world.land().beds.rows().iter().filter(|l| l.heap.is_some() && l.left.iter().any(|a| a.is_some())).count();
    let nothing = super::ledger::out_of_nothing(&b).into_iter().map(|x| x.1.abs()).fold(0.0, f64::max);
    let line = format!("{:.0} tonnes weighed; {:.6} of an element missing at most, {:.6} of a good not weighed, {:.4} out of nothing by the recipes; {heaps:.0} tonnes in {} heaps, laid out as {lodes} lodes", b.moved, worst, unseen, nothing, b.heaps);
    if worst <= super::ledger::CLOSES && unseen < 0.01 && heaps > 1.0 && lodes > 0 { Ok(line) } else { Err(line) }
}

/// All coin is taken from the people of a town. The overseers bring them bread within six weeks, out of a rate on those who still have
/// some. Then the law has nobody feed the hungry, and nobody does.
fn a_parish() -> Result<String, String> {
    let setup = common()?.starting(Start::Settled);
    let mut world = begun(&setup)?;
    live(&mut world, 5, &setup)?;
    let (town, _) = world.board().towns_alive().filter(|(id, _)| world.board().councils.get(*id).is_some_and(|c| c.stands)).max_by_key(|(id, t)| (t.people, std::cmp::Reverse(*id))).ok_or("no town has a council")?;
    let (law, relief) = setup.facts.laws.iter().find_map(|(id, l)| Some((id, l.answers.iter().position(|a| a.effects.iter().any(|e| e.what == "law.relief.to" && e.to == Some(0.0)))?))).ok_or("no law says that nobody is fed")?;
    let act = |world: &mut World, what: EditWhat| world.day(&[Edit { day: world.today() + 1, what, off: false }]).map(|_| ()).map_err(|why| why_stopped(&why, &setup, world.board()));
    act(&mut world, EditWhat::GiveTown { town, coin: Coin::from_f64(-1.0e6) })?;
    // Their larders last for a while. The week in which most are fed counts.
    let mut fed = world.board().councils[town].poor;
    for _ in 0..6 {
        live(&mut world, 7, &setup)?;
        fed = [fed, world.board().councils[town].poor].into_iter().max_by(|a, b| a.fed.total_cmp(&b.fed)).unwrap_or(fed);
    }
    act(&mut world, EditWhat::Law { law, answer: relief as u8 })?;
    live(&mut world, 14, &setup)?;
    let begs = world.board().councils[town].poor;
    let line = format!("{:.0} people without bread, {:.0} of them fed for {:.2} pounds a week; under the other law {:.0} without and {:.0} fed", fed.lacks, fed.fed, fed.gives.to_f64(), begs.lacks, begs.fed);
    if fed.fed > 0.0 && fed.gives.is_some() && begs.fed <= 0.0 { Ok(line) } else { Err(line) }
}

/// People pass from group to group all the time: they move, take up another trade, go along with their land, and small groups move in with others. Whatever is not
/// told of them on such a day is lost, and nobody sees it. So in a country that has lived for three weeks every group is cut in two and joined again.
fn cut_and_joined() -> Result<String, String> {
    let setup = common()?.starting(Start::Settled);
    let mut world = begun(&setup)?;
    live(&mut world, 21, &setup)?;
    match world.groups_cut_and_joined() {
        Ok([0, _] | [_, 0]) => Err("there was nobody to try it with".to_string()),
        Ok([cut, moved]) => Ok(format!("{cut} groups cut in two and joined, {moved} moved in with others")),
        Err(faults) => Err(format!("{} counts are not what they were\n{}", faults.len(), faults[..faults.len().min(12)].join("\n"))),
    }
}

/// A market is begun by hand in the village that has it furthest, and given up again. Nobody has
/// moved house, so on both days the families have in the loft, on the fields and at work what they
/// had the week before.
fn a_new_market() -> Result<String, String> {
    let setup = common()?.starting(Start::HalfSettled);
    let mut world = begun(&setup)?;
    live(&mut world, 30, &setup)?;
    let board = world.board();
    let far = |v: &board::VillageLine| v.town.and_then(|t| board.towns.get(t)).map_or(0.0, |t| t.middle.far(v.at));
    let (at, mother) = board.villages_alive().filter(|(_, v)| v.people > 100 && v.market.is_none()).max_by(|a, b| far(a.1).total_cmp(&far(b.1)).then(b.0.cmp(&a.0))).and_then(|(_, v)| Some((v.at, v.town?))).ok_or("there is no village")?;
    let on_table = world.food_in();
    // People who live from the land in a town, farmers and those who work for hire each by themselves; million kilocalories in the house, hectares and places at work of all of them.
    let by_trade = |w: &World, town: Option<TownId>| -> BTreeMap<Option<TradeId>, [f64; 4]> {
        let (board, books) = (w.board(), w.books());
        let mut all: BTreeMap<Option<TradeId>, [f64; 4]> = BTreeMap::new();
        for (id, g) in board.groups.iter().filter(|(_, g)| g.gone.is_none() && g.lives_on == board::LivesOn::Land && town.is_none_or(|t| g.town == t)) {
            let sums = all.entry(g.trade).or_default();
            sums[0] += f64::from(g.women + g.men + g.children);
            sums[1] += books.stores_of(Party::Group(id)).into_iter().flat_map(|s| &books.store(s).goods).map(|(g, a)| on_table[g.index()] * a.to_f64()).sum::<f64>();
            sums[2] += board.holds(id).map_or(0.0, |h| h.ha as f64);
            sums[3] += f64::from(g.at_work);
        }
        all
    };
    // For each head, where there are so many of each trade.
    let each = |has: &BTreeMap<Option<TradeId>, [f64; 4]>, heads: &BTreeMap<Option<TradeId>, [f64; 4]>| -> [f64; 4] {
        let n: f64 = heads.values().map(|x| x[0]).sum();
        let of = |k: usize| heads.iter().filter_map(|(t, x)| has.get(t).map(|h| x[0] * h[k] / h[0].max(1.0))).sum::<f64>() / n.max(1.0);
        [n, of(1), of(2), of(3)]
    };
    let of = |w: &World, town: Option<TownId>| -> [f64; 4] { let all = by_trade(w, town); each(&all, &all) };
    let before = by_trade(&world, Some(mother));
    // Who slept on each piece of land when nobody knew of the market yet.
    let slept = world.board().live.clone();
    // Everybody of the country, and what would come of it in a day if somebody stood on two lines or on none.
    let heads = |w: &World| -> f64 { w.board().groups.iter().filter(|(_, g)| g.gone.is_none()).map(|(_, g)| f64::from(g.women + g.men + g.children)).sum() };
    let by_hand = |world: &mut World, what: EditWhat, mut comes: u32| -> Result<(), String> {
        let edit = Edit { day: world.today() + 1, what, off: false };
        let mut was = heads(world);
        for n in 0..10 {
            if n == 0 { world.day(std::slice::from_ref(&edit)).map_err(|why| why_stopped(&why, &setup, world.board()))?; } else { live(world, 1, &setup)?; }
            let is = heads(world);
            // Those whom the player asked for come once, all of them on one day.
            if comes > 0 && (is - was - f64::from(comes)).abs() <= 0.002 * was && is - was > 0.002 * was { (was, comes) = (is, 0); continue; }
            if (is - was).abs() > 0.002 * was { return Err(format!("on the evening of day {} {is:.0} people stand on the board, and {was:.0} the evening before", n + 1)); }
            was = is;
        }
        if comes > 0 { return Err(format!("{comes} people were to come to the new town, and nobody came")); }
        Ok(())
    };
    // Rooms in the streets, in the lanes and on the farms of a town for each of its people.
    let rooms = |w: &World, town: TownId| -> f64 {
        let (t, farms) = (&w.board().towns[town], w.board().farm_homes.get(town).map_or(0.0, |h| h.rooms as f64));
        (t.rooms as f64 + farms) / f64::from(t.everybody()).max(1.0)
    };
    by_hand(&mut world, EditWhat::FoundTown { at, people: 0 }, 0)?;
    let new = TownId::new(world.board().towns.len() - 1);
    let name = world.board().towns[new].name.clone();
    if world.board().towns[new].founded + 12 < world.today() { return Err("no market was begun".to_string()); }
    let come = by_trade(&world, Some(new));
    // What so many farmers and so many labourers had among them where they come from.
    let (after, before) = (each(&come, &come), each(&before, &come));
    let said = |x: [f64; 4]| format!("{:.0} people from the land, {:.2} Mkcal, {:.2} ha and {:.2} places each", x[0], x[1], x[2], x[3]);
    let kept = |was: [f64; 4], is: [f64; 4]| (1..4).all(|n| is[n] >= 0.4 * was[n]);
    if after[0] < 100.0 || !kept(before, after) { return Err(format!("{name} has {}; as many like them had {} where they came from", said(after), said(before))); }
    // Whoever has slept there comes along, from the lanes of its villages too: they once stayed behind when their rooms had gone, because the board had
    // their villages under the new market already on that evening.
    let there: f64 = slept.iter().filter(|(id, _)| world.sells_in(*id) == Some(new)).map(|(_, l)| (l[0] + l[1]) as f64).sum();
    let came: f64 = world.board().groups.iter().filter(|(_, g)| g.gone.is_none() && g.town == new).map(|(_, g)| f64::from(g.women + g.men + g.children)).sum();
    if came < 0.85 * there { return Err(format!("{there:.0} people slept on the land of {name}, and {came:.0} of them live there now")); }
    // Those too who live in the very village in which the market is held: once none of them did, for on that evening its lanes were streets of the new town already.
    let mut streets = [0u64; 2];
    for (_, d) in world.books().deals() {
        let (Party::Group(g), books::Terms::Lease { what: books::Leased::Rooms { street, rooms }, .. }) = (d.from, &d.terms) else { continue };
        if world.land().streets[*street].town == new && world.board().lane_of.get(*street).copied().flatten().is_none() { streets[(world.board().groups[g].town == new) as usize] += u64::from(*rooms); }
    }
    // And they have their places still, with a merchant, on a building site and in the houses where they serve too: once nobody had any but on the farms, and the servants no bed.
    let served = |town: TownId| -> f64 {
        let (mut grown, mut hours) = (0.0f64, 0.0);
        for (id, g) in world.board().groups.iter().filter(|(_, g)| g.gone.is_none() && g.town == town) {
            grown += f64::from(g.women + g.men);
            hours += world.books().is_owed(Party::Group(id)).into_iter().map(|d| world.books().deal(d)).filter(|d| d.ended.is_none() && !matches!(d.from, Party::Farms(_))).map(|d| if let books::Terms::Job { hours_a_day, .. } = d.terms { hours_a_day.to_f64() } else { 0.0 }).sum::<f64>();
        }
        hours / grown.max(1.0)
    };
    let [serve, served] = [served(new), served(mother)];
    if serve < 0.2 * served { return Err(format!("beside the farms the grown-ups of {name} have places for {serve:.2} hours a day each, and those of the old town for {served:.2}")); }
    if streets[0] > streets[1] { return Err(format!("in the streets of {name} {} rooms are let to people of other towns, and {} to its own", streets[0], streets[1])); }
    // Whoever is counted there has his bed there, so there is about as much room as where they come from. Once ten times as many people came as had one.
    let [has, had] = [rooms(&world, new), rooms(&world, mother)];
    if has < 0.5 * had { return Err(format!("{name} has {has:.2} rooms a head, and {} has {had:.2}", world.board().towns[mother].name)); }
    let stalls = world.books().stores().filter(|(_, s)| s.town == new && matches!(s.owner, Party::Merchant(_))).count();
    if stalls < 2 { return Err(format!("nobody but the carrier keeps a store in {name}")); }
    let all = of(&world, None);
    by_hand(&mut world, EditWhat::Close { thing: board::Thing::Town(new) }, 0)?;
    let lost: u32 = world.board().groups.rows().iter().filter(|g| g.gone.is_none() && g.town == new).map(|g| g.women + g.men + g.children).sum();
    if lost > 0 { return Err(format!("{lost} people live in {name}, which is no more")); }
    let last = of(&world, None);
    if (1..4).any(|n| last[n] < 0.8 * all[n]) { return Err(format!("with {name} the whole country had {}, and without it {}", said(all), said(last))); }
    // Begun once more, and people are asked for with it. They never came: on the day on which it is founded a town is not on the board yet.
    let comes = 500;
    by_hand(&mut world, EditWhat::FoundTown { at, people: comes }, comes)?;
    Ok(format!("{name} began with {}, {has:.2} rooms a head where the old town has {had:.2}, and {stalls} merchants; {comes} people came when it was begun again", said(after)))
}

/// A country in which families move in with one another, building sites are finished and ground is cut anyhow, and in which somebody shuts a bank, a market that has just begun and the largest
/// town, some works and firms, and has roads taken up. A month and more later none of their names stands in any list of any part that is for the living ([`world::World::named`]): within a week whoever kept one goes by the name of
/// today or has struck it out, and ground, houses and ways have gone over within ten days and a month (`world/over.rs`), which only the land itself has to wait for. And whoever went, the part to
/// which he belonged and the board say the same of who goes on in his place.
fn the_dead() -> Result<String, String> {
    const MOST: i32 = 31;
    let setup = common()?.starting(Start::HalfSettled);
    let mut world = begun(&setup)?;
    let board = world.board();
    let far = |v: &board::VillageLine| v.town.and_then(|t| board.towns.get(t)).map_or(0.0, |t| t.middle.far(v.at));
    let at = board.villages_alive().filter(|(_, v)| v.people > 100 && v.market.is_none()).max_by(|a, b| far(a.1).total_cmp(&far(b.1)).then(b.0.cmp(&a.0))).map(|(_, v)| v.at).ok_or("there is no village")?;
    let by_hand = |world: &mut World, all: Vec<EditWhat>| -> Result<(), String> {
        let day = world.today() + 1;
        let edits: Vec<Edit> = all.into_iter().map(|what| Edit { day, what, off: false }).collect();
        world.day(&edits).map(|_| ()).map_err(|why| why_stopped(&why, &setup, world.board()))
    };
    // A firm whose works are shut still has them. It is no more when it has none left, their books are closed and what lay there is sold, and that takes its time:
    // so the works of twenty houses that have only one are cleared away on the first day.
    let only = |firm: FirmId| board.works.iter().filter(|(_, w)| w.firm == firm && w.state != board::WorksState::Gone).count() == 1;
    let alone = board.works.iter().filter(|(_, w)| w.state != board::WorksState::Gone && board.firms.get(w.firm).is_some_and(|f| f.gone.is_none()) && only(w.firm)).filter_map(|(_, w)| w.site);
    let mut first: Vec<EditWhat> = alone.filter_map(|site| Some(EditWhat::Clear { site, what: world.land().sites.get(site)?.what.clone() })).take(20).collect();
    first.push(EditWhat::FoundTown { at, people: 0 });
    by_hand(&mut world, first)?;
    live(&mut world, 100, &setup)?;
    let board = world.board();
    let new = TownId::new(board.towns.len() - 1);
    let shut = |thing| EditWhat::Close { thing };
    // The new one, in which nobody has much yet, and the largest, with its bank, its council, its river and those who study elsewhere.
    let old = board.towns_alive().filter(|(t, _)| *t != new).max_by_key(|(t, l)| (l.people, std::cmp::Reverse(*t))).map(|t| t.0).ok_or("there is no town")?;
    let mut ends = vec![shut(board::Thing::Town(new)), shut(board::Thing::Town(old))];
    ends.extend(board.banks.iter().filter(|(_, b)| b.gone.is_none()).map(|(id, _)| shut(board::Thing::Bank(id))).take(1));
    ends.extend(board.works.iter().filter(|(_, w)| w.state == board::WorksState::Running).map(|(id, _)| shut(board::Thing::Works(id))).step_by(40).take(5));
    ends.extend(board.firms.iter().filter(|(_, f)| f.gone.is_none()).map(|(id, _)| shut(board::Thing::Firm(id))).step_by(40).take(5));
    ends.extend(world.land().sites.iter().filter(|(_, s)| s.gone.is_none() && matches!(s.what, land::SiteUse::Public(_))).map(|(id, _)| shut(board::Thing::Site(id))).take(2));
    ends.extend(world.ways().links.iter().filter(|(_, l)| l.closed.is_none() && l.water.is_none()).map(|(id, _)| shut(board::Thing::Link(id))).step_by(25).take(10));
    by_hand(&mut world, ends)?;
    live(&mut world, MOST + 10, &setup)?;
    let dead: Vec<String> = world.named(MOST).into_iter().filter(|l| l.gone > 0 && l.why.is_none()).map(|l| {
        let first = l.first.map_or(String::new(), |(row, name, since)| format!(", first {name:?} since {} at {row}", written(since)));
        format!("{}: {} of {} names in {}{first}", l.part, l.gone, l.names, l.list)
    }).collect();
    if !dead.is_empty() { return Err(format!("on {} there are still names of those who have been gone for more than {MOST} days (`iso-run dead`; `Part::remembers` says where they may stand)\n{}", written(world.today()), dead.join("\n"))); }
    if let Some((part, name, own, by)) = world.of_two_minds().into_iter().next() { return Err(format!("{part} says that {name:?} is {own:?} now, and the board that it is {by:?}")); }
    let ended = world.ended(MOST);
    if let Some(lacks) = ["families", "works", "firms", "banks", "projects", "farms", "towns", "land", "sites", "ways"].iter().find(|kind| !ended.contains_key(*kind)) { return Err(format!("nothing was tried of {lacks}: none has ended")); }
    Ok(format!("gone for more than {MOST} days: {}", ended.iter().map(|(kind, n)| format!("{n} {kind}")).collect::<Vec<_>>().join(", ")))
}

/// Debts for goods stand on the first evening; new ones are made, some old ones are paid, and somebody in trade says on the board how long he waits. And what a works lacks
/// is fetched for it from other towns (`world/orders.rs`).
fn on_trust() -> Result<String, String> {
    use world::books::Terms;
    let setup = common()?.starting(Start::Settled);
    let mut world = begun(&setup)?;
    let owed = |w: &World| -> (usize, f64) { w.books().deals().filter_map(|(_, d)| if let Terms::Trust { owed, .. } = d.terms { Some(owed.to_f64()) } else { None }).fold((0, 0.0), |a, x| (a.0 + 1, a.1 + x)) };
    let (many, first) = owed(&world);
    if many == 0 { return Err("nobody owes anybody anything for goods on the first morning".to_string()); }
    let day = world.today();
    // Whoever sends for something has it from the town he sent to, and pays a carrier for the way.
    let works = |w: &World| world::Ear::new(w.board().works.ids().map(Party::Works).collect(), Vec::new());
    let (mut fetched, mut freight) = (0, 0.0);
    for _ in 0..DAYS {
        let ear = works(&world);
        world.listen(Some(ear));
        live(&mut world, 1, &setup)?;
        fetched += world.heard().trades.iter().filter(|t| if let Party::Works(id) = t.buyer { world.board().works[id].town != t.town } else { false }).count();
        freight += world.heard().paid.iter().filter(|p| p.why == "freight" && matches!((p.from, p.to), (Party::Works(_), Party::Merchant(_)))).map(|p| p.coin.to_f64()).sum::<f64>();
    }
    world.listen(None);
    if fetched == 0 || freight <= 0.0 { return Err(format!("{} orders are under way, {fetched} times something was bought for a works in another town, and {freight:.2} pounds were paid for the way", world.board().orders.len())); }
    let books = world.books();
    let new = books.deals().filter(|(_, d)| matches!(d.terms, Terms::Trust { .. }) && d.since > day).count();
    let paid = world.board().paid.iter().filter(|p| p.why == world::books::Why::OnTrust).map(|p| p.coin.to_f64().0).sum::<f64>();
    let lets = world.board().trust.iter().filter(|l| l.1.lets.is_some()).count();
    if new == 0 { return Err("nobody had anything on trust".to_string()); }
    if paid <= 0.0 { return Err("nobody paid what he had on trust".to_string()); }
    if lets == 0 { return Err("nobody lets anybody have goods on trust".to_string()); }
    let (still, now) = owed(&world);
    Ok(format!("{first:.0} pounds in {many} bills on the first day and {now:.0} in {still} after {DAYS}, {new} of them new; {paid:.0} paid in a month; {lets} houses let people wait; {fetched} loads were fetched for works from other towns for {freight:.0} pounds"))
}

/// Two years are lived. Coin that has not gone out for a year may lie in a family's drawer and in the till of a bank. If any others hold more than a trifle
/// of all the coin so, and more of it a year later, then something asks for coin and does nothing with it, as building sites, power stations and
/// the menders' yards did, one after the other. An alarm and no rule of the game. And whoever mends roofs has masters who live by it, and mends some.
fn coin_goes_round() -> Result<String, String> {
    use world::books::{Leased, Terms};
    /// From this part of all coin on it is no trifle. A house that pays its hands every Saturday has some weeks' wages in hand all the year round: of farms, merchants and
    /// works these are up to six in a hundred each. The menders' yards of old had seventeen in the fifth year.
    const A_TRIFLE: f64 = 0.1;
    let setup = common()?.starting(Start::Settled);
    let mut world = begun(&setup)?;
    let yards = |w: &World| -> [usize; 3] {
        let (board, books) = (w.board(), w.books());
        let owned = board.menders.iter().filter(|p| !books.owners(Party::Project(**p)).is_empty()).count();
        [board.menders.len(), owned, w.yards_wait().iter().filter(|y| y.3 > 0.0).count()]
    };
    live(&mut world, 380, &setup)?;
    let was = world.board().lies;
    live(&mut world, 350, &setup)?;
    let now = world.board().lies;
    let all = now.all();
    if all <= 0.0 { return Err("nobody counted the coin".to_string()); }
    for w in board::Whose::ALL.into_iter().filter(|w| !w.may_lie()) {
        let (then, still) = (was[w].still.to_f64(), now[w].still.to_f64());
        if still > A_TRIFLE * all && still > then { return Err(format!("coin gets stuck: {still:.0} of {all:.0} pounds have not moved for a year and belong to {}; a year ago it was {then:.0}", super::coin::in_words(w))); }
    }
    // Nor does anybody pay twice for one field. Each lease is measured once a year and the farms grow and shrink by the week, so a tenth is no fault.
    let farms: Vec<Party> = world.board().towns_alive().map(|(t, _)| Party::Farms(t)).collect();
    let leased: f64 = farms.iter().flat_map(|f| world.books().owes(*f)).filter_map(|d| match world.books().deal(d).terms { Terms::Lease { what: Leased::Farm { m2, .. }, .. } => Some(m2 as f64 / 1e4), _ => None }).sum();
    let meant: f64 = farms.iter().flat_map(|f| world.thinks(*f)).filter(|n| n.0 == "let_ha").map(|n| n.1).sum();
    if leased > meant * 1.1 { return Err(format!("the farms pay rent for {leased:.0} hectares, and landlords have {meant:.0}")); }
    // Whoever is no more is out of the books within a year and a day, and a few weeks. Before that there are those whose customers have still to pay.
    let (never, soon) = (world.left(world::books::A_YEAR_AND_A_DAY + 21), world.left(60));
    if never.who > 0 { return Err(format!("{} who have been gone for more than a year still have {} purses, {} stores and {} promises, with {:.0} pounds", never.who, never.purses, never.stores, never.promises, never.coin.to_f64())); }
    if soon.coin.to_f64() > 0.01 * all { return Err(format!("{:.0} of {all:.0} pounds lie with {} who have been gone for two months", soon.coin.to_f64(), soon.who)); }
    let [there, owned, busy] = yards(&world);
    if there == 0 || owned < there || busy == 0 { return Err(format!("of {there} menders' yards {owned} have masters and {busy} have had orders")); }
    Ok(format!("{:.1} in 100 of all coin has not moved for a year where it should; {leased:.0} hectares are let of {meant:.0} that landlords have; {there} menders' yards have masters, {busy} of them had work; {} who have been gone for two months wait for {} promises", 100.0 * now.stuck() / all, soon.who, soon.promises))
}

/// On the first morning nearly every small shop is some family's, who give it their hours; within some weeks they have taken coin home from it. A shop whose
/// masters live by its trade is in a firm of theirs, and the board says how many shops, hours and heads at the table there are.
fn masters() -> Result<String, String> {
    let setup = common()?.starting(Start::Settled);
    let mut world = begun(&setup)?;
    let small = |w: &World| -> [f64; 5] {
        w.board().works.rows().iter().map(|l| &l.own).filter(|o| o.shops > 0.0).fold([0.0; 5], |s, o| [s[0] + o.shops as f64, s[1] + if o.sits > 0.0 { o.shops as f64 } else { 0.0 }, s[2] + o.sits as f64, s[3] + o.hired as f64, s[4] + (o.boards + o.boys) as f64])
    };
    let first = small(&world);
    if first[0] < 10.0 { return Err(format!("there are {} small shops", first[0])); }
    if first[1] < 0.8 * first[0] { return Err(format!("in {:.0} of {:.0} small shops somebody sits whose own they are", first[1], first[0])); }
    live(&mut world, DAYS, &setup)?;
    let last = small(&world);
    let home = world.board().paid.iter().filter(|p| p.why == world::books::Why::OwnShop).map(|p| p.coin.to_f64().0).sum::<f64>();
    if home <= 0.0 { return Err("no master took anything home".to_string()); }
    if last[2] <= 0.0 || last[1] < 0.5 * last[0] { return Err(format!("after {DAYS} days somebody sits in {:.0} of {:.0} small shops, for {:.0} hours a day", last[1], last[0], last[2])); }
    // Closed by hand they open again by hand, and those very ones: they have no ground by which they could be found, only their town and what they do. Where a town
    // has several rows of one kind, one word opens all that were closed.
    let runs = |w: &board::WorksLine| w.site.is_none() && w.how_many > 0 && w.state == board::WorksState::Running;
    let kind = |w: &board::WorksLine| (w.town, w.makes.first().map(|m| m.recipe));
    let works = &world.board().works;
    let rows = works.rows().iter().filter(|w| runs(w)).map(|w| works.iter().filter(|(_, o)| runs(o) && kind(o) == kind(w)).map(|o| o.0).collect::<Vec<_>>()).max_by_key(Vec::len).ok_or("no row of small shops is at work")?;
    let (town, recipe) = kind(&works[rows[0]]);
    let (at, recipe) = (world.board().towns[town].middle, recipe.ok_or("a row of small shops makes nothing")?);
    let mut by_hand = |what: Vec<EditWhat>| {
        let day = world.today() + 1;
        let edits: Vec<Edit> = what.into_iter().map(|what| Edit { day, what, off: false }).collect();
        world.day(&edits).map(|_| rows.iter().filter(|w| world.board().works[**w].state == board::WorksState::Cold).count()).map_err(|why| why_stopped(&why, &setup, world.board()))
    };
    let shut = by_hand(rows.iter().map(|w| EditWhat::Close { thing: board::Thing::Works(*w) }).collect())?;
    if shut != rows.len() { return Err(format!("of {} rows of small shops that were closed by hand {shut} are closed", rows.len())); }
    let still = by_hand(vec![EditWhat::FoundWorks { at, recipe, size: 1.0 }])?;
    if still > 0 { return Err(format!("of {} rows of small shops that were opened again by hand {still} stay cold", rows.len())); }
    Ok(format!("{:.0} shops on the first morning and {:.0} after {DAYS} days; masters give them {:.0} hours a day beside {:.0} of hired hands, {:.0} heads live with them, and {home:.0} pounds went home in a month", first[0], last[0], last[2], last[3], last[4]))
}

/// Two alarms on one country of two years. The one was missing when a horse cost 618,791 pounds and forty to rear. It is no test of prices, which may be what they like where
/// somebody buys and sells: it asks whether anything has run away with nobody there to stop it. The other was missing when rye went from four pounds a tonne to eight
/// hundred, and every buyer was a merchant who sold it to the next. Merchants may buy of one another as often as they like, as long as somebody uses it in the end.
fn nothing_runs_away() -> Result<String, String> {
    const YEARS: i32 = 2;
    let setup = common()?.starting(Start::HalfSettled);
    let mut world = begun(&setup)?;
    let mut year = super::echo::Year::listen(&mut world);
    let facts = setup.facts.clone();
    let first = super::worth::prices_of(&world, &setup)?;
    let (mut mad, mut went_round) = (super::dear::Alarm::default(), String::new());
    for _ in 0..YEARS {
        year.again();
        loop {
            let done = world.day(&[]).map_err(|why| why_stopped(&why, &setup, world.board()))?;
            if done.month_end { mad.month(&world, &facts, &first); year.month(&world, &facts); }
            if world.today().is_year_end() { break; }
        }
        let rounds = year.rounds();
        let bad: Vec<String> = rounds.iter().filter(|r| r.is_echo()).map(|r| r.told(&facts)).collect();
        if !bad.is_empty() { return Err(bad.join("\n")); }
        went_round = rounds.first().map_or("nothing went from one merchant to another".into(), |r| r.told(&facts));
    }
    let mad = mad.since(&world, &facts, 12);
    if !mad.is_empty() { return Err(mad.join("\n")); }
    let dearest = super::dear::stands(&world, &facts, &first).into_iter().next().ok_or("nothing is sold")?;
    Ok(format!("after {YEARS} years the dearest beside its cost is {} at {:.0} times that; and in the last of them most of all {went_round}", facts.goods[dearest.good].name, dearest.times()))
}

/// Somebody puts down a heap of rye in one town, where it is cheap from then on. Merchants bring some of it to other
/// towns, by the carriers. Every gap between two towns has its sum and an answer from each house that has a desk in
/// one of them, and the page of the good has a sentence for each town that sells it.
fn a_heap() -> Result<String, String> {
    let setup = common()?.starting(Start::Settled);
    let mut world = begun(&setup)?;
    live(&mut world, 20, &setup)?;
    let facts = world.facts().clone();
    let good = facts.good("rye").ok_or("nobody knows rye")?;
    let (town, name) = world.board().towns_alive().max_by_key(|t| t.1.everybody()).map(|t| (t.0, t.1.name.clone())).ok_or("there is no town")?;
    let sent = |w: &World| w.board().flows.iter().filter(|f| f.good == good && f.from == town).map(|f| f.a_month.to_f64().0).sum::<f64>();
    let edit = Edit { day: world.today() + 1, what: EditWhat::GiveGoods { town, good, amount: Amount::from_f64(5000.0) }, off: false };
    world.day(&[edit]).map_err(|why| why_stopped(&why, &setup, world.board()))?;
    let mut most: f64 = 0.0;
    // Who has heard of the carts: everybody at once where they left, and elsewhere those to whom the news has come.
    let (mut known, mut behind) = (0, 0);
    let towns: Vec<TownId> = world.board().towns_alive().map(|t| t.0).collect();
    for n in 0..90 {
        live(&mut world, 1, &setup)?;
        if n % 15 == 14 { most = most.max(sent(&world)); }
        for &to in towns.iter().filter(|t| **t != town) {
            for &home in &towns {
                let [heard, all] = world.heard_of_loads(home, to, good);
                if heard > all + 1e-6 { return Err(format!("in town {} they have heard of {heard:.1} t on the way to town {} and there are {all:.1}", home.0, to.0)); }
                if all > 0.0 { if heard < all - 1e-6 { behind += 1 } else { known += 1 } }
            }
        }
    }
    if known == 0 || behind == 0 { return Err(format!("of the carts with rye everybody had heard {known} times and somebody had not {behind} times")); }
    if most <= 0.0 { return Err(format!("5000 t of rye lay in {name} for a quarter of a year, and nobody sent any of it anywhere")); }
    let gaps = world.gaps(0.05);
    for b in &gaps {
        let sums = [b.here, b.there, b.left, b.had, b.taken, b.road].into_iter().chain(b.way);
        if sums.into_iter().any(|x| !x.is_finite()) { return Err(format!("the sum of a gap in {} is no number: {b:?}", facts.goods[b.good].name)); }
        if b.says.is_empty() { return Err(format!("no merchant has a desk in {} or {}", b.from.0, b.to.0)); }
    }
    let sells = world.board().towns_alive().filter(|(t, _)| world.board().wares[(*t, facts.ware(facts::Ware::Good(good)))].going.is_some()).count();
    let said = world.card(board::Thing::Good(good)).map_or(0, |c| c.blocks.iter().map(|b| if let board::Block::Links { term, to } = b { if &*term.0 == "merchant.why_dear" { to.len() } else { 0 } } else { 0 }).sum::<usize>());
    if said != sells { return Err(format!("{sells} towns sell rye, and the page says of {said} why it is no cheaper there")); }
    let yards = world.yards();
    if yards.is_empty() { return Err("no carrier has done anything".to_string()); }
    if yards.iter().flat_map(|y| [y.asks, y.dear, y.homeward, y.home_part, y.hurried, y.others]).any(|x| !x.is_finite() || x < 0.0) { return Err("a carrier's books hold something that is no number".to_string()); }
    // What draws those carts stands in the facts, and so does what it eats.
    let teams = cost::pullers(&facts);
    let slower = teams.iter().skip(1).all(|p| p.does() > 0.0 && p.does() <= teams[0].does());
    if teams.len() < 2 || !slower { return Err("the facts name no two beasts that draw, the better first".to_string()); }
    let feed = cost::feed(&facts, world.givens());
    if feed.rough.is_empty() || feed.corn.is_empty() { return Err("the facts name nothing that a beast could eat".to_string()); }
    Ok(format!("{most:.0} t of rye went from {name} to other towns in a month; of what was on its way they had heard elsewhere in {:.0} of 100 cases; {} gaps, each with its answers", 100.0 * known as f64 / (known + behind) as f64, gaps.len()))
}

/// Where a market takes far fewer hands than it does, one pays in many a village. Then somebody of the town
/// pays for a hall, merchants say that they will come, and before all of it stands a post opens.
fn a_market_hall() -> Result<String, String> {
    let setup = common()?.starting(Start::HalfSettled);
    let mut world = begun(&setup)?;
    live(&mut world, 10, &setup)?;
    let had = world.board().towns.len();
    let day = world.today() + 1;
    let eased = |key: &str, value: f64| Edit { day, what: EditWhat::Given { key: key.to_string(), value }, off: false };
    world.day(&[eased("towns::given::HANDS_A_TRADE", 0.5), eased("towns::given::OPENS_AT", 0.02)]).map_err(|why| why_stopped(&why, &setup, world.board()))?;
    for n in 1..=12 {
        live(&mut world, 30, &setup)?;
        let board = world.board();
        let halls = board.projects.iter().filter(|(_, p)| matches!((&p.what, p.for_whom), (board::ProjectWhat::Public { .. }, Party::Group(_)))).count();
        let Some((id, t)) = board.towns.iter().find(|(id, t)| id.index() >= had && t.gone.is_none()) else { continue };
        if halls == 0 { return Err(format!("{} has a market and nobody has paid for a hall", t.name)); }
        live(&mut world, 10, &setup)?;
        let stalls = world.books().stores().filter(|(_, s)| s.town == id && matches!(s.owner, Party::Merchant(_))).count();
        if stalls < 2 { return Err(format!("nobody but the carrier keeps a store in {}", world.board().towns[id].name)); }
        return Ok(format!("{halls} halls in {} months; {} has a market with {stalls} merchants", n, world.board().towns[id].name));
    }
    let halls = world.board().projects.iter().filter(|(_, p)| matches!((&p.what, p.for_whom), (board::ProjectWhat::Public { .. }, Party::Group(_)))).count();
    Err(format!("within a year nobody opened a market; {halls} halls were begun"))
}

/// Every town hears of others, what it hears comes to one whole, and a price from elsewhere is one that was really
/// paid there on a day when the news can have left.
fn hearsay() -> Result<String, String> {
    use board::{LIVINGS, LivesOn};
    let setup = common()?.starting(Start::HalfSettled);
    let mut world = begun(&setup)?;
    live(&mut world, 1, &setup)?;
    // What was really paid, town by town, evening after evening.
    let mut paid: Vec<(Day, Vec<Vec<Option<Price>>>)> = Vec::new();
    let mut told = 0;
    let mut other = 0;
    let mut knew: std::collections::BTreeMap<(TownId, TownId, usize), Day> = Default::default();
    for _ in 0..60 {
        live(&mut world, 1, &setup)?;
        let board = world.board();
        // Roads freeze and close in these weeks. What somebody has heard once he does not forget by that.
        for (here, there) in board.towns_alive().flat_map(|a| board.towns_alive().filter(move |b| b.0 != a.0).map(move |b| (a.0, b.0))) {
            for (n, lives) in LIVINGS.into_iter().enumerate() {
                let now = board.knows_until(here, lives, there);
                if let Some(was) = knew.insert((here, there, n), now) && now < was {
                    return Err(format!("yesterday they knew in {} of {} until day {}, and today only until day {}", board.towns[here].name, board.towns[there].name, was.0, now.0));
                }
            }
        }
        // The sheet of the day says of news and of the living what the pages say that it was made from.
        if board.day.0 % 10 == 0 {
            let bare = board::Board { today: Default::default(), ..board.clone() };
            let takes = |b: &board::Board| -> Vec<Option<f64>> { b.towns.ids().flat_map(|a| b.towns.ids().flat_map(move |t| LIVINGS.map(|l| b.news_takes(a, l, t)))).collect() };
            let alive = |b: &board::Board| (b.groups_alive().map(|g| g.0).collect::<Vec<_>>(), b.projects_alive().map(|p| p.0).collect::<Vec<_>>(), b.towns.ids().flat_map(|t| b.groups_in(t).map(|g| g.0)).collect::<Vec<_>>(), b.towns.ids().flat_map(|t| b.tracts_in(t).map(|x| x.0)).collect::<Vec<_>>(), b.beds_left(world.land()).into_owned());
            if takes(&bare) != takes(board) || bare.oldest_news() != board.oldest_news() || alive(&bare) != alive(board) { return Err("the sheet of the day does not say what the board says".to_string()); }
        }
        paid.push((board.day, (0..board.wares.rows()).map(|t| board.wares.row(TownId::new(t)).iter().map(|w| w.price).collect()).collect()));
        for (here, _) in board.towns_alive() {
            let line = board.hearing.towns.get(here).filter(|l| l.day.is_some()).ok_or(format!("nobody has reckoned whom {} hears", board.towns[here].name))?;
            for lives in LIVINGS {
                let home = line.at_home(lives);
                if !(0.0..=1.0).contains(&home) || line.from.iter().any(|e| e.share[lives as usize] < 0.0) { return Err(format!("in {} {home} of what is heard comes from home", board.towns[here].name)); }
            }
            for (there, _) in board.towns_alive().filter(|t| t.0 != here) {
                let Some(until) = board.heard_until(here, LivesOn::Business, there) else { continue };
                if until > board.day { return Err(format!("{} hears of {} what will be on another day", board.towns[here].name, board.towns[there].name)); }
                if board.has_heard(here, LivesOn::Business, there, board.day + 1) { return Err("somebody has heard of tomorrow".to_string()); }
                for ware in world.facts().wares.ids() {
                    let heard = board.ware_heard(here, LivesOn::Business, there, ware);
                    let Some(price) = heard.price else { continue };
                    // What was paid on the first day had been paid for years.
                    if heard.met > until && heard.met > board.hearing.began() { return Err(format!("a price of day {} is told on day {}, when no news from after day {} can be there", heard.met.0, board.day.0, until.0)); }
                    let Some((_, then)) = paid.iter().find(|p| p.0 == heard.met) else { continue };
                    let real = then.get(there.index()).and_then(|t| t[ware.index()]).map_or(0.0, |p| p.to_f64());
                    if (real - price.to_f64()).abs() > 1e-3 * real.max(1e-3) { return Err(format!("{} was sold for {real} on day {}, and {} is told", super::names::ware_name(world.facts(), ware), heard.met.0, price.to_f64())); }
                    told += 1;
                    if board.wares[(there, ware)].price != Some(price) { other += 1; }
                }
            }
        }
    }
    if told == 0 { return Err("no price was ever told in another town".to_string()); }
    Ok(format!("{told} prices were told elsewhere, and of those {other} were no longer true"))
}

/// Rest and a clean house are held against an hour's pay in this country and not in another: on the first evening people would like to work
/// about as long a year, and give about as much of a day to a house where she finds work, as was read of the year in which it opens. Held
/// against English prices they would have worked a fifth to a quarter less and swept for twice as long.
fn by_their_own_measure(world: &World, year: f64, house: f64) -> Result<String, String> {
    let mut sums = [0.0f64; 4];
    for (id, g) in world.board().groups_alive() {
        let has: BTreeMap<String, f64> = world.thinks(Party::Group(id)).into_iter().collect();
        let of = |name: &str| has.get(name).copied().unwrap_or(0.0);
        if of("would_work") > 0.0 { let hands = (g.women + g.men) as f64; sums[0] += of("would_work") * hands; sums[1] += hands; }
        sums[2] += of("house.at_work") * of("hearths");
        sums[3] += of("hearths");
    }
    let (would, sweeps) = (sums[0] / sums[1].max(1e-9), sums[2] / sums[3].max(1e-9));
    if !(0.85..1.3).contains(&(would / year)) { return Err(format!("they would like to work {would:.0} hours a year where {year:.0} were read")); }
    if !(0.6..1.6).contains(&(sweeps / house)) { return Err(format!("a house takes {sweeps:.1} hours a day where {house:.1} were read")); }
    Ok(format!("they would work {would:.0} hours a year and give a house {sweeps:.1} a day"))
}

/// On the first evening current and gas fetch in each town what a run costs the works that make them there. Once they stood everywhere at what they cost beside the pit: then
/// two power stations in three stood still from the first morning on, though they were asked for all that they could make. Tells also of how much of what all works make
/// that is so.
fn gets_its_costs(world: &World) -> Result<String, String> {
    let (mut covered, mut all) = ([0.0f64; 2], [0.0f64; 2]);
    for (id, _) in world.board().works.iter() {
        let has: BTreeMap<String, f64> = world.thinks(Party::Works(id)).into_iter().collect();
        for (way, gross) in has.iter().filter_map(|(k, x)| Some((k.strip_suffix(".gross")?, *x))) {
            let of = |what: &str| has.get(&format!("{way}.{what}")).copied().unwrap_or(0.0);
            let worth = of("wished") * gross;
            let bound = ["electricity.", "town_gas."].iter().any(|k| way.starts_with(k));
            for n in 0..if bound { 2 } else { 1 } {
                all[n] += worth;
                if of("brings") >= 0.85 * gross { covered[n] += worth; }
            }
        }
    }
    if all[0] <= 0.0 { return Err("no works stands on the first evening".to_string()); }
    let [every, bound] = [0, 1].map(|n| if all[n] > 0.0 { 100.0 * covered[n] / all[n] } else { 100.0 });
    if bound < 60.0 { return Err(format!("only {bound:.0} in 100 of the current and gas fetches its cost on the first evening")); }
    Ok(format!("{bound:.0} in 100 of the current and gas and {every:.0} of all that works make fetches its cost on the first evening"))
}

/// No field is let twice: what the farms of a town have on lease is no more than what is farmed there. Tells the largest part of it.
fn let_once(world: &World) -> Result<f64, String> {
    let mut most = 0.0f64;
    for (town, line) in world.board().towns_alive() {
        let farmed = world.thinks(Party::Farms(town)).into_iter().find(|n| n.0 == "farmed_ha").map_or(0.0, |n| n.1);
        let of = |d: &world::books::Deal| if let world::books::Terms::Lease { what: world::books::Leased::Farm { m2, .. }, .. } = &d.terms { *m2 as f64 / 1e4 } else { 0.0 };
        let on_lease: f64 = world.books().deals().filter(|(_, d)| d.ended.is_none() && d.from == Party::Farms(town)).map(|(_, d)| of(d)).sum();
        // Each lease is measured once a year, so a town that shrinks has some hectares too many for a while.
        if on_lease > farmed * 1.1 + 5.0 { return Err(format!("the farms of {} pay for {on_lease:.0} ha and farm {farmed:.0}", line.name)); }
        if farmed > 1.0 { most = most.max(on_lease / farmed); }
    }
    Ok(most)
}

/// Every death stands under one cause, whoever marries is somebody, and nobody is counted twice.
fn homes() -> Result<String, String> {
    let setup = common()?.starting(Start::HalfSettled);
    let mut world = begun(&setup)?;
    let measure = by_their_own_measure(&world, 2668.0, 5.0)?;
    of_every_year(&world)?;
    live(&mut world, DAYS, &setup)?;
    of_every_year(&world)?;
    let on_lease = let_once(&world)?;
    let lines: Vec<&board::LivingLine> = world.board().living.rows().iter().filter(|l| l.ages.iter().flatten().any(|n| *n > 0)).collect();
    let turn = |n: usize| lines.iter().map(|l| l.in_a_year[n].to_f64().0).sum::<f64>();
    let (born, died, wed) = (turn(0), turn(1), turn(8));
    let of: f64 = lines.iter().flat_map(|l| l.dead_of).map(|n| n.to_f64().0).sum();
    if born <= 0.0 || died <= 0.0 || wed <= 0.0 { return Err(format!("in a year {born:.0} are born, {died:.0} die and {wed:.0} couples set up a home")); }
    if (of - died).abs() > 0.001 * died + 1.0 { return Err(format!("{died:.0} died, and of the causes {of:.0}")); }
    // A town adds up its people once a week, so the two are a few births and deaths apart.
    let on_lines: f64 = lines.iter().flat_map(|l| l.ages.iter().flatten()).map(|n| *n as f64).sum();
    let in_groups: f64 = world.board().groups.iter().filter(|(_, g)| g.gone.is_none()).map(|(_, g)| f64::from(g.women + g.men + g.children)).sum();
    // By age each group counts the same grown people, and one that is gone has none of any age.
    if let Some((id, g)) = world.board().groups.iter().find(|(_, g)| g.ages.iter().sum::<u32>() != g.women + g.men) { return Err(format!("group {} has {} grown people, and by age it has {}", id.0, g.women + g.men, g.ages.iter().sum::<u32>())); }
    if (on_lines - in_groups).abs() > 0.01 * in_groups { return Err(format!("the towns count {on_lines:.0} people, and there are {in_groups:.0}")); }
    if let Some(l) = lines.iter().find(|l| !(0.0..=1.0).contains(&l.homes.wed) || !(0.0..=1.0).contains(&l.homes.plans) || !l.homes.born.is_finite()) { return Err(format!("the homes of a town do not add up: {:?}", l.homes)); }
    let causes = (0..board::DIES_OF.len()).filter(|n| lines.iter().any(|l| l.dead_of[*n].is_some())).count();
    Ok(format!("{measure}; in a year {wed:.0} couples, {born:.0} births, and {died:.0} deaths of {causes} causes; at the most {:.0} in 100 of a town's fields are on lease", 100.0 * on_lease))
}

/// Are there children of every year of birth, down to that of this evening? A country once began with none of the year before its first day, and thirteen years later nobody came of age.
fn of_every_year(world: &World) -> Result<(), String> {
    let mut born: std::collections::BTreeMap<i32, f64> = std::collections::BTreeMap::new();
    for (id, _) in world.board().groups_alive() {
        for (name, n) in world.thinks(Party::Group(id)) {
            if let Some(year) = name.strip_prefix("born.").and_then(|y| y.parse::<i32>().ok()) { *born.entry(year).or_default() += n; }
        }
    }
    let now = world.today().year();
    match (now - 13..=now).find(|y| born.get(y).is_none_or(|n| *n <= 0.0)) {
        Some(year) => Err(format!("on {} no child is there that was born in {year}: {born:?}", written(world.today()))),
        None => Ok(()),
    }
}

// ---------------------------------------------------------------- what they begin from

/// A way that belongs to nobody looks like any other in the facts, and nothing comes of it.
fn hands_for_all() -> Result<String, String> {
    let worked = matter::work_out(&matter::earth().map_err(|t| format!("{t:?}"))?, &matter::Here::default()).map_err(|t| format!("{t:?}"))?;
    let (facts, report) = (worked.catalogue, worked.report);
    let wrong = [("cannot be made", report.cannot.len()), ("give more or less than goes in", report.unbalanced.len()), ("give a metal their ore does not hold", report.from_nowhere.len())];
    if let Some((what, n)) = wrong.iter().find(|w| w.1 > 0) { return Err(format!("{n} {what}; iso-run matter names them")); }
    let undrawn = super::small::faults(&facts);
    if !undrawn.is_empty() { return Err(format!("{} small pictures are missing or broken:\n{}", undrawn.len(), undrawn[..undrawn.len().min(12)].join("\n"))); }
    let count = super::who::count(&facts);
    if count.nobody() > 0 { return Err(format!("{} recipes belong to nobody; iso-run matter --who names them", count.nobody())); }
    if let Some(wrong) = kit_is_worn(&facts) { return Err(wrong); }
    let unused = super::never::unused(&facts);
    Ok(format!("{} recipes{}", facts.recipes.len(), if unused.is_empty() { String::new() } else { format!("; nothing uses {}", unused.join(", ")) }))
}

/// Whoever forges, digs or builds uses up what he has in his hands, and the first tool of all is made without one, of what is gathered without one: or else a land that has
/// lost its last could never have any again.
fn kit_is_worn(facts: &facts::Catalogue) -> Option<String> {
    let Some(kit) = facts.find.kit else { return Some("nobody has written what people have in their hands".to_string()) };
    let bare = |r: &facts::Recipe| !r.wears.iter().any(|w| facts.is_kit(w.0));
    // Trees are felled by the farms. What lies on the tip is there for whoever comes later.
    let new = |r: &&facts::Recipe| r.digs.is_none_or(|o| !facts.ores[o].is_old());
    let gathered = |g: GoodId| { let mut ways = facts.find.made_by[g].iter().map(|r| &facts.recipes[*r]).filter(new).peekable(); ways.peek().is_none() || ways.any(|r| r.at_home && r.takes.is_empty() && bare(r)) };
    if !facts.find.made_by[kit].iter().any(|r| { let r = &facts.recipes[*r]; r.at_home && r.knows.is_empty() && bare(r) && r.takes.iter().all(|t| gathered(t.0)) }) { return Some("no tool can be made without a tool".to_string()); }
    let digs = facts.recipes.rows().iter().filter(|r| r.digs.is_some_and(|o| !facts.ores[o].is_old()) && r.hours.iter().map(|h| h.hours).sum::<f64>() > 0.0);
    let (all, without) = digs.fold((0, 0), |n, r| (n.0 + 1, n.1 + usize::from(bare(r))));
    (without * 10 > all).then(|| format!("{without} of {all} ways of digging wear no pick"))
}

/// How long food keeps is worked out, and so is how it is made to (`matter::keeping`): a slip there shows as food that keeps for ever or not at all, or as a good that nobody can make.
fn food_keeps() -> Result<String, String> {
    let made = |physics: &matter::Physics| matter::work_out(physics, &matter::Here::default()).map(|w| w.catalogue).map_err(|t| format!("{t:?}"));
    let earth = matter::earth().map_err(|t| format!("{t:?}"))?;
    let (fresh, dead) = matter::keeps(&earth, &[2.0, 10.0, 20.0]);
    if let Some(k) = fresh.iter().find(|k| !(k.days > 0.5 && k.days < 3_650.0)) { return Err(format!("{} keeps {} days", k.what, k.days)); }
    for (what, row) in &dead {
        if row.windows(2).any(|w| w[1][0] > w[0][0]) { return Err(format!("{what} keeps longer when it is warmer")); }
        if row.iter().any(|[open, shut]| shut < open) { return Err(format!("{what} keeps longer in the open than without air")); }
    }
    let facts = made(&earth)?;
    // Every good that is made to keep once more, and for half as long again: what is boiled down takes more fire.
    let mut longer = earth.clone();
    let keys: Vec<String> = earth.facts.keeping.iter().map(|k| k.key.clone()).collect();
    for g in longer.facts.good.iter_mut().filter(|g| keys.contains(&g.key)) { g.half_spoiled_days *= 1.5; }
    let harder = made(&longer)?;
    let (mut ways, mut hotter) = (0, 0);
    for key in &keys {
        let id = facts.good(key).ok_or_else(|| format!("there is no {key}"))?;
        if facts.find.made_by[id].is_empty() { return Err(format!("nothing makes {key}")); }
        for r in facts.find.made_by[id].iter().map(|r| &facts.recipes[*r]) {
            ways += 1;
            hotter += usize::from(harder.recipes.iter().any(|(_, x)| x.name == r.name && x.heat_mj > r.heat_mj * 1.01));
        }
    }
    if hotter == 0 { return Err("nothing takes more fire to keep longer".to_string()); }
    Ok(format!("{}; {ways} ways to {} goods that keep", fresh.iter().map(|k| format!("{} {:.0} days", k.what, k.days)).collect::<Vec<_>>().join(", "), keys.len()))
}

/// The same planet for all, made once. Its number means nothing: it is one on which the ground of the
/// trials has land, sea and rivers.
const NUMBER: u64 = 7;
/// Kilometres. Some twenty towns stood on it when this was written.
const SMALL: (f64, f64) = (120.0, 160.0);
const DAYS: i32 = 90;

struct Common { setup: Setup, took: f64 }

fn common() -> Result<&'static Common, String> {
    static COMMON: OnceLock<Result<Common, String>> = OnceLock::new();
    COMMON
        .get_or_init(|| {
            let words = carried::words("en")?;
            let facts = Arc::new(work_out(&mut Args::new(Vec::new()))?.catalogue);
            let begun = now();
            let settings = Settings { seed: NUMBER, spacing_km: super::setup::COARSE_KM, ..Settings::default() };
            let made: Option<(Planet, f64)> = std::env::var_os(SHARED).and_then(|folder| std::fs::read(PathBuf::from(folder).join(PLANET)).ok()).and_then(|bytes| keep::from_bytes(&bytes).ok());
            let (planet, took) = made.unwrap_or_else(|| {
                let planet = planet::make(&settings, &matter::Here::default(), &facts, &Quiet);
                (planet, begun.elapsed().as_secs_f64())
            });
            let region = super::setup::cut_from(&planet, &facts, SMALL.0, SMALL.1);
            // The unseen years only take time here.
            let beginning = Beginning { years_before: 0, ..Beginning::default() };
            Ok(Common { setup: Setup { words, facts, planet: Arc::new(planet), region, beginning, givens: Givens::default(), take_up: None, anew: false }, took })
        })
        .as_ref()
        .map_err(String::clone)
}

impl Common {
    fn starting(&self, start: Start) -> Setup {
        let s = &self.setup;
        Setup { words: s.words.clone(), facts: s.facts.clone(), planet: s.planet.clone(), region: s.region.clone(), beginning: Beginning { start, ..s.beginning.clone() }, givens: s.givens.clone(), take_up: None, anew: false }
    }
}

/// Whoever waits and does not want to hear of it.
struct Quiet;
impl planet::Watch for Quiet {
    fn stage(&self, _: Said, _: f32) {}
    fn look(&self, _: Arc<planet::Glimpse>) {}
}
impl world::Waiting for Quiet {
    fn stage(&self, _: Said, _: f32) {}
}

/// Where the copies of the program that share the tests put first mornings away for one another.
const SHARED: &str = "ISO_SMOKE_SHARED";
const PLANET: &str = "first.planet";

/// Half of the tests begin with the same country on the same morning, and to think that out takes longer than
/// most of what they try. So whoever comes to it first puts it away, and the others take it up from there: it
/// is the same world to the last bit, as `put_away` and `saved` hold against worlds that nobody ever kept.
/// Whoever asks for something of the first evening that is not kept, or tries the beginning itself, begins
/// anew ([`begun_anew`]).
fn begun(setup: &Setup) -> Result<World, String> {
    let name = |s: &Setup| keep::fingerprint(&keep::to_bytes(&(&s.beginning, &s.region, &s.givens)));
    let usual = common()?;
    let is_usual = [Start::HalfSettled, Start::Settled].iter().any(|start| name(&usual.starting(*start)) == name(setup));
    let Some(folder) = std::env::var_os(SHARED).map(PathBuf::from).filter(|_| is_usual) else { return begun_anew(setup) };
    let file = folder.join(format!("{:016x}.world", name(setup)));
    if let Ok(bytes) = std::fs::read(&file) { return World::fetch(&bytes).map_err(|e| e.to_string()); }
    let world = begun_anew(setup)?;
    // Under a name of its own until all of it is there, so that nobody reads half a world. Where there is no
    // room for it the next one thinks it out again.
    let own = file.with_extension(std::process::id().to_string());
    if std::fs::write(&own, world.keep()).is_ok() { let _ = std::fs::rename(&own, &file); }
    Ok(world)
}

fn begun_anew(setup: &Setup) -> Result<World, String> {
    World::begin(&setup.planet, &setup.region, setup.facts.clone(), &setup.beginning, setup.givens.clone(), &Quiet).map_err(|why| format!("the region could not be begun.\n{}", why_stopped(&why, setup, &board::Board::default())))
}

/// Of the villages of a country, how many are tied to their market by roads and lanes, and how many there are.
fn tied_to_market(world: &World, setup: &Setup) -> [usize; 2] {
    let (board, ways) = (world.board(), world.ways());
    let is_road = |l: &ways::Link| l.closed.is_none() && setup.facts.way_kinds.get(l.kind).is_some_and(|k| k.medium == facts::Medium::Road);
    // Outward from every market place along the roads: whose market is it that one comes to?
    let mut near: Vec<Vec<TownId>> = vec![Vec::new(); ways.nodes.len()];
    for (id, town) in board.towns_alive() {
        let mut open = vec![town.node];
        while let Some(n) = open.pop() {
            if near[n.index()].contains(&id) { continue; }
            near[n.index()].push(id);
            open.extend(ways.nodes[n].links.iter().map(|l| &ways.links[*l]).filter(|l| is_road(l)).flat_map(|l| l.ends));
        }
    }
    let nodes: BTreeMap<VillageId, NodeId> = ways.nodes.iter().filter(|(_, n)| n.gone.is_none()).filter_map(|(id, n)| if let ways::NodeWhat::Village(v) = n.what { Some((v, id)) } else { None }).collect();
    let tied = |(v, line): &(VillageId, &board::VillageLine)| line.town.is_none_or(|t| nodes.get(v).is_some_and(|n| near[n.index()].contains(&t)));
    [board.villages_alive().filter(tied).count(), board.villages_alive().count()]
}

/// How many of its people a country could feed by what the plan of its first day has its fields bear, each
/// with the least that a body needs. One of 1900 once began without a field, and a month did not show it.
fn fed_by_its_fields(world: &World, setup: &Setup) -> Result<f64, String> {
    let food = cost::food_in(&setup.facts);
    let sown: Vec<bool> = setup.facts.goods.iter().map(|(id, _)| setup.facts.crops.iter().any(|(_, c)| c.gives.iter().any(|g| g.0 == id))).collect();
    let bear: f64 = world.planned().iter().flat_map(|y| &y.makes).filter(|m| sown[m.0.index()]).map(|(g, n)| n.0 * food[g.index()]).sum();
    let people: f64 = world.board().towns_alive().map(|(_, t)| (t.people + t.country) as f64).sum();
    let fed = bear / (people * LEAST_A_HEAD).max(1e-9);
    if fed < 1.0 { return Err(format!("the fields of the first day bear food for {:.0} in 100 of its people", fed * 100.0)); }
    Ok(fed)
}
/// Million kilocalories a year, by `facts/people/wants.toml`.
const LEAST_A_HEAD: f64 = 0.75;

fn live(world: &mut World, days: i32, setup: &Setup) -> Result<(), String> {
    for _ in 0..days { world.day(&[]).map_err(|why| why_stopped(&why, setup, world.board()))?; }
    Ok(())
}

/// Says that two worlds are the same, or where they are not.
fn alike(a: &World, b: &World) -> Result<String, String> {
    if a.fingerprint() == b.fingerprint() { return Ok(format!("{:016x} on {}", a.fingerprint(), written(a.today()))); }
    let apart = a.differs(b, 4);
    Err(format!("on {} they are not the same; `iso-run same` finds the first day\n{}", written(a.today()), lines(&apart).join("\n")))
}

// ---------------------------------------------------------------- the checks

/// Every evening of nine months everything that is written of a works says the same of it (`iso-run stands`), though each month some are closed by the player's hand, one that is empty already among them, and
/// opened again half a year later. The table of what may follow what is asked by the check at the end of each month.
fn works_agree() -> Result<String, String> {
    const DAYS: i32 = 270;
    let setup = common()?.starting(Start::Settled);
    let mut world = begun(&setup)?;
    let (mut seen, mut closed, mut ways) = (BTreeMap::new(), Vec::new(), BTreeMap::<String, usize>::new());
    let mut stood: Vec<board::WorksState> = world.board().works.rows().iter().map(|w| w.state).collect();
    for day in 0..DAYS {
        let edits = if day % 30 == 10 { super::stands::by_hand(&world, &mut closed) } else { Vec::new() };
        world.day(&edits).map_err(|why| why_stopped(&why, &setup, world.board()))?;
        super::stands::asks(&world, &mut seen);
        for (id, w) in world.board().works.iter() {
            match stood.get_mut(id.index()) {
                Some(s) if *s != w.state => { *ways.entry(format!("{s:?} to {:?}", w.state)).or_default() += 1; *s = w.state; }
                Some(_) => {}
                None => stood.push(w.state),
            }
        }
    }
    if !seen.is_empty() { return Err(super::stands::told(&seen).join("\n")); }
    Ok(format!("on {DAYS} evenings; {}", ways.iter().map(|(way, n)| format!("{n} {way}")).collect::<Vec<_>>().join(", ")))
}

fn landscapes() -> Result<String, String> {
    let facts = &common()?.setup.facts;
    let mut wrong = Vec::new();
    for (name, _) in &LANDSCAPES {
        let seen = look_at(name, facts, false);
        if !seen.faults.is_empty() { wrong.push(format!("{name}: {}", seen.faults.join("; "))); }
    }
    if wrong.is_empty() { Ok(String::new()) } else { Err(wrong.join("\n")) }
}

fn a_planet() -> Result<String, String> {
    let common = common()?;
    let planet = &common.setup.planet;
    let bytes = keep::to_bytes(&**planet);
    let again: Planet = keep::from_bytes(&bytes).map_err(|e| e.to_string())?;
    if keep::to_bytes(&again) != bytes { return Err("read back it is another planet".to_string()); }
    let card = planet.card(&common.setup.region, &common.setup.facts);
    if let Some(why) = &card.refused { return Err(format!("its region is refused: {why:?}")); }
    for size in Size::ALL {
        let (region, [wide, tall]) = (planet.offer(&common.setup.facts, size), size.km());
        let card = planet.card(&region, &common.setup.facts);
        if let Some(why) = &card.refused { return Err(format!("what it offers as {size:?} is refused: {why:?}")); }
        if card.area_km2 < 0.99 * wide * tall { return Err(format!("what it offers as {size:?} has {:.0} km² and not {:.0}", card.area_km2, wide * tall)); }
    }
    if !(card.land_share > 0.05 && card.land_share < 1.0) { return Err(format!("{:.0} in a hundred of its region are land", card.land_share * 100.0)); }
    Ok(format!("{} points in {:.1} s", planet.net.len(), common.took))
}

fn lives(start: Start) -> Result<String, String> {
    let setup = common()?.starting(start);
    let mut world = begun_anew(&setup)?;
    no_flood_of_coin(&world)?;
    if start != Start::NewLand { fed_by_its_fields(&world, &setup)?; } else { settled_for_a_year(&world, &setup)?; }
    // The roads and lanes of an old country lie there before its first morning.
    let [tied, villages] = tied_to_market(&world, &setup);
    if start != Start::NewLand && tied * 10 < villages * 9 { return Err(format!("only {tied} of {villages} villages have a way to their market on the first morning")); }
    let old = long_dug(&world, start)?;
    let off = grown_as_wanted(&world)?;
    live(&mut world, DAYS, &setup)?;
    if world.board().towns_alive().next().is_none() { return Err("no town stands".to_string()); }
    Ok(format!("{} towns, {tied} of {villages} villages with a way to their market on the first morning, {old} old silver workings, fields off what is wanted of them by {:.0} in 100, until {}", world.board().towns_alive().count(), off * 100.0, written(world.today())))
}

/// Purses are filled on the first evening by what things cost. One country of 1840 had a price of 2.7 million pounds for a tonne of beets, its sugar works were given coin to buy them,
/// and with 26,000 pounds a head in its purses a seventh of it was hungry within two years. What people had then was a few pounds a head.
fn no_flood_of_coin(world: &World) -> Result<(), String> {
    let coin: f64 = world.books().purses().map(|(_, p)| p.metal().to_f64()).sum();
    let people: f64 = world.board().groups_alive().map(|(_, g)| (g.women + g.men + g.children) as f64).sum();
    if coin > 200.0 * people.max(1.0) { return Err(format!("{:.0} pounds of coin a head lie in the purses of the first evening", coin / people.max(1.0))); }
    Ok(())
}

/// A thing is as dear as what goes into it. Of twenty-four small countries that began in 1865 nineteen once opened with millions of pounds a head: paper was made of hemp for thousands of
/// pounds and sold for one, so everybody went on asking for paper, and the plan for hemp.
fn no_dear_hemp() -> Result<String, String> {
    let mut setup = common()?.starting(Start::HalfSettled);
    setup.beginning.year = 1865;
    setup.region = super::setup::cut_from(&setup.planet, &setup.facts, 60.0, 80.0);
    let world = begun_anew(&setup)?;
    no_flood_of_coin(&world)?;
    nothing_out_of_nowhere(&world)?;
    Ok(format!("fields off what is wanted of them by {:.0} in 100", grown_as_wanted(&world)? * 100.0))
}

/// What the plan of a first day uses somebody in it grows, catches, digs or makes. For an hour on 1 January 2027 no plan had a fisherman, and everybody in it ate fish.
/// A good of which less than a hundredth part of all is used, by worth, is not asked for: in one plan of eight nobody has taken up hens yet, and eggs are two thirds of that.
fn nothing_out_of_nowhere(world: &World) -> Result<(), String> {
    let mut all: BTreeMap<GoodId, (f64, f64)> = BTreeMap::new();
    if world.planned().is_empty() { return Err("the plan of the first day is not kept".to_string()); }
    for year in world.planned() {
        for (g, n) in &year.uses { all.entry(*g).or_default().0 += n.0; }
        for (g, n) in &year.makes { all.entry(*g).or_default().1 += n.0; }
    }
    let worth = |g: GoodId, n: f64| n * world.board().wares[(TownId(0), world.facts().find.good_ware[g])].price.map_or(0.0, Price::to_f64);
    let much = all.iter().map(|(g, n)| worth(*g, n.0)).sum::<f64>() / 100.0;
    let none: Vec<&str> = all.iter().filter(|(g, (uses, makes))| *makes < 0.01 * uses && worth(**g, *uses) > much).map(|(g, _)| world.facts().goods[*g].name.as_str()).collect();
    if none.is_empty() { Ok(()) } else { Err(format!("the plan of the first day uses what nobody in it has: {}", none.join(", "))) }
}

/// The farmers of the first morning grow what is wanted of them, by worth: the search for the first prices has come near enough to standing still. Where it has not the second
/// harvest is that of another country. On new land nothing is looked for.
fn grown_as_wanted(world: &World) -> Result<f64, String> {
    let off = world.past().off;
    if off < 0.5 { Ok(off) } else { Err(format!("on the first morning the farmers grow {:.0} in 100 too much or too little of what is wanted of them, by worth", off * 100.0)) }
}

/// Silver that would have paid at the mint was dug long ago wherever an old country could get at it, or the first ten years drown in coin; and
/// on new land nobody has touched it. Says how many old workings there are.
fn long_dug(world: &World, start: Start) -> Result<usize, String> {
    let old = world.left_places();
    if start == Start::NewLand {
        return if old.is_empty() { Ok(0) } else { Err(format!("{} old workings where nobody ever lived", old.len())) };
    }
    if let Some(b) = world.bonanzas().first() {
        return Err(format!("near {} a tonne of {} costs {:.0} pounds to dig and brings {:.0}, and in all the centuries nobody dug it", world.board().towns[b.town].name, world.facts().ores[world.land().beds[b.bed].bed.ore].name, b.each, b.brings));
    }
    Ok(old.len())
}

/// Whoever has landed on new land has broken ground and brought bread until it bears: nearly all are farmers who hold their own fields, and
/// in their houses lies what keeps them until the harvest. Nobody lives from rents, and no works stands that somebody would have had to build.
fn settled_for_a_year(world: &World, setup: &Setup) -> Result<(), String> {
    let board = world.board();
    let heads = |g: &board::GroupLine| (g.women + g.men + g.children) as f64;
    let (mut all, mut farm, mut owned, mut food) = (0.0, 0.0, 0.0, 0.0);
    let eaten = cost::eaten_at_home(&setup.facts);
    for (id, g) in board.groups_alive() {
        all += heads(g);
        if g.lives_on == board::LivesOn::Property { return Err("somebody lives from rents on new land".to_string()); }
        if g.lives_on != board::LivesOn::Land { continue; }
        farm += heads(g);
        owned += board.holds(id).map_or(0.0, |h| h.owned as f64);
        food += world.books().stores_of(Party::Group(id)).into_iter().flat_map(|s| &world.books().store(s).goods).map(|(good, n)| eaten[good.index()] * n.to_f64()).sum::<f64>();
    }
    if farm < 0.6 * all { return Err(format!("only {farm:.0} of {all:.0} settlers live from the land")); }
    if owned < 0.1 * farm { return Err(format!("{farm:.0} settlers have {owned:.0} hectares of their own")); }
    if food < 0.05 * farm { return Err(format!("{farm:.0} settlers have bread for {:.0} days", food / farm * rate::YEAR)); }
    if world.board().works.iter().next().is_some() { return Err("a works stands where everybody landed last summer".to_string()); }
    Ok(())
}

/// A country of a later year: its ideas, towns and ways are reckoned and not lived, and it goes on
/// from there like any other. What was made for a day after its first is put away and goes on the same.
fn later() -> Result<String, String> {
    const YEAR: i32 = 1900;
    let mut setup = common()?.starting(Start::HalfSettled);
    setup.beginning.year = YEAR;
    let mut world = begun_anew(&setup)?;
    no_flood_of_coin(&world)?;
    let fed = fed_by_its_fields(&world, &setup)?;
    if world.today() + 1 != Day::of(YEAR, Month(0), 1) { return Err(format!("it stands on {}", written(world.today()))); }
    let known = |world: &World| setup.facts.ideas.iter().filter(|(id, i)| i.year > calendar::FIRST_YEAR && world.board().towns_alive().any(|(t, _)| world.board().knows(t, *id))).count();
    if known(&world) == 0 { return Err("nothing was found out in a hundred and fifty years".to_string()); }
    let measure = by_their_own_measure(&world, 2650.0, 7.5)?;
    of_every_year(&world)?;
    let costs = gets_its_costs(&world)?;
    if let Some((_, i)) = setup.facts.ideas.iter().find(|(id, i)| i.year > YEAR && world.board().towns_alive().any(|(t, _)| world.board().knows(t, *id))) { return Err(format!("{} of {} is known", i.name, i.year)); }
    let laid = world.ways().links.iter().filter(|(_, l)| l.closed.is_none() && !setup.facts.way_kinds[l.kind].worn && matches!(setup.facts.way_kinds[l.kind].medium, facts::Medium::Road | facts::Medium::Rail | facts::Medium::Canal)).count();
    let ideas = known(&world);
    // The plan has reckoned with the hours that people then work, and with those who have stopped working.
    let hours = |world: &World| { let towns: Vec<f64> = world.board().towns_alive().map(|(t, _)| cost::year_on(&setup.givens, world.board(), t).all().0).collect(); towns.iter().sum::<f64>() / towns.len().max(1) as f64 };
    let of = |world: &World, all: bool| world.board().groups_alive().filter(|(_, g)| all || g.lives_on == board::LivesOn::Savings).map(|(_, g)| (g.women + g.men + g.children) as f64).sum::<f64>();
    let (first, rest) = (hours(&world), of(&world, false) / of(&world, true).max(1.0));
    if rest < 0.01 { return Err(format!("{:.2} in 100 people of {YEAR} are at rest", 100.0 * rest)); }
    live(&mut world, DAYS / 3, &setup)?;
    let then = hours(&world);
    if (then / first - 1.0).abs() > 0.05 { return Err(format!("people of {YEAR} work {first:.0} hours a year on the first evening and {then:.0} after some weeks")); }
    // Until 1 January 2027 a yard without an engine sent its loads by rail all the same, and nobody burnt coal for them.
    let railways = |y: &world::Yard| setup.facts.way_kinds[y.way].medium == facts::Medium::Rail;
    let (by_rail, bare) = world.yards().iter().filter(|y| railways(y)).fold((0.0, 0.0), |s, y| (s.0 + y.km, s.1 + y.bare));
    if bare > 0.01 * by_rail { return Err(format!("of {by_rail:.0} tonne-kilometres a day by rail {bare:.0} go without an engine")); }
    let mut again = World::fetch(&world.keep()).map_err(|e| e.to_string())?;
    live(&mut world, 3, &setup)?;
    live(&mut again, 3, &setup)?;
    alike(&world, &again)?;
    Ok(format!("{by_rail:.0} t km a day by rail, all behind an engine; {measure}; {costs}; {} towns, fields that would feed {fed:.1} times its people, {ideas} ideas had since, {laid} stretches of road, canal and railway laid since, until {}", world.board().towns_alive().count(), written(world.today())))
}

fn ways_by_hand() -> Result<String, String> {
    let setup = &common()?.setup;
    let mut world = begun(setup)?;
    live(&mut world, 3, setup)?;
    super::made_ways::one_of_each(&mut world, &setup.facts)
}

/// Tells the largest town all that history knew by some year.
fn taught(world: &mut World, year: i32, setup: &Setup) -> Result<TownId, String> {
    let town = world.board().towns_alive().max_by_key(|(_, t)| t.people).map(|t| t.0).ok_or("no town stands")?;
    let day = world.today();
    let ideas = setup.facts.ideas.iter().filter(|(_, i)| i.year <= year && i.year > calendar::FIRST_YEAR);
    let edits: Vec<Edit> = ideas.map(|(idea, _)| Edit { day, what: EditWhat::Teach { town, idea }, off: false }).collect();
    world.day(&edits).map_err(|why| why_stopped(&why, setup, world.board()))?;
    Ok(town)
}

/// In a town that has only just heard of them nobody sells a lamp or a telephone, and nobody the
/// current or the line. (A wireless set waits for the current as well as for a broadcast, and its
/// turn comes when the station stands.) Homes have to want the first for all that, and whoever
/// thinks of founding the second has to see them. Whether it pays is not asked.
fn together() -> Result<String, String> {
    let setup = &common()?.setup;
    let mut world = begun(setup)?;
    live(&mut world, 10, setup)?;
    let town = taught(&mut world, 1925, setup)?;
    // Once round the week, so that every shop has looked at what is new.
    live(&mut world, 21, setup)?;
    let mut said = Vec::new();
    for (thing, runs_on) in [("filament_lamp", "electricity"), ("telephone", "telephone_net")] {
        let (Some(thing_id), Some(on)) = (setup.facts.good(thing), setup.facts.good(runs_on)) else { continue };
        let homes = world.board().wishes(town).iter().filter(|w| w.good == thing_id).map(|w| w.steps.iter().map(|s| s.homes).fold(0.0, f32::max)).fold(0.0, f32::max);
        if homes <= 0.0 { return Err(format!("no home would have a {thing} at any price, because nobody sells {runs_on}")); }
        let founder = world.first(town, on);
        if !founder.iter().any(|l| l.contains("for the sake of")) { return Err(format!("whoever thinks of being the first with {runs_on} sees nobody who would use it\n{}", founder.join("\n"))); }
        said.push(format!("{homes:.0} homes would have a {thing}"));
    }
    Ok(said.join(", "))
}

/// The works of an old country have the wheels, the mills and the beasts that drive them, whole ones, and whoever pumps has something
/// beside sails for a calm day. Mills had once gone by the wind at any hour with a thousandth of a windmill in their store,
/// at a fifteenth of what steam would have cost; and no engine was ever made.
fn wheels() -> Result<String, String> {
    let setup = &common()?.setup;
    let facts = &setup.facts;
    let world = begun(setup)?;
    let drives = world.engines();
    let (many, wants, there) = drives.iter().filter(|d| d.must).fold((0, 0.0, 0.0), |s, d| (s.0 + 1, s.1 + d.wants, s.2 + d.there));
    if let Some(d) = drives.iter().find(|d| d.must && d.there < 0.5) { return Err(format!("a plant that {} drives has {} of it", facts.goods[d.good].name, d.there)); }
    let mut said = format!("{many} plants with {there:.0} of the {wants:.0} that drive them");
    let sails = |e: &cost::Engine| facts.goods[e.good].turns.as_ref().is_some_and(|t| t.by == facts::TurnsBy::Wind);
    let pits: Vec<RecipeId> = facts.recipes.iter().filter(|(_, r)| r.pumps_kwh > 0.0 && r.knows.is_empty() && !r.forbidden).map(|r| r.0).collect();
    for (town, _) in world.board().towns_alive() {
        for pit in &pits {
            let Some(run) = world.a_run(town, *pit) else { continue };
            // Hands at a crank stand among the hands of the run and in no list of engines.
            let hands = run.hands.iter().filter(|h| facts.trades[h.0].usual_for.contains(&facts::Task::Hauling)).map(|h| h.1).sum::<f64>();
            let usual: f64 = facts.recipes[*pit].hours.iter().filter(|h| facts.trades[h.trade].usual_for.contains(&facts::Task::Hauling)).map(|h| h.hours).sum();
            if !run.engines.is_empty() && run.engines.iter().all(sails) && hands <= usual { return Err(format!("{} would be pumped by the wind and nothing else", facts.recipes[*pit].name)); }
        }
    }
    said.push_str(&format!("; {} ways to dig below the water, none that waits for the wind", pits.len()));
    Ok(said)
}

/// With all that is ever known machines do a part of a clerk's hour and of a weaver's. Under the
/// law that keeps it for people hands do all of it, and after the law is gone the machine is back.
fn kept_work() -> Result<String, String> {
    use facts::Task;
    let setup = &common()?.setup;
    let mut world = begun(setup)?;
    live(&mut world, 10, setup)?;
    let town = taught(&mut world, i32::MAX, setup)?;
    live(&mut world, 1, setup)?;
    let Some(law) = setup.facts.find.law.get("kept_work").copied() else { return Ok("there is no such law".to_string()) };
    let answers = setup.facts.laws[law].answers.iter().map(|a| a.name.as_str());
    let at = |name: &str| answers.clone().position(|a| a == name).map(|a| a as u8).ok_or(format!("the law has no answer \"{name}\""));
    let free = at("none")?;
    let mut said = Vec::new();
    for (kept, trade, task) in [("named_tasks", "clerk", Task::Clerking), ("the_crafts", "weaver", Task::Tending)] {
        let (Some(who), kept) = (setup.facts.trade(trade), at(kept)?) else { continue };
        let mut hands = Vec::new();
        for answer in [free, kept, free] {
            let edit = Edit { day: world.today(), what: EditWhat::Law { law, answer }, off: false };
            world.day(&[edit]).map_err(|why| why_stopped(&why, setup, world.board()))?;
            live(&mut world, 1, setup)?;
            hands.push(world.an_hour(town, who, task).1);
            // A mill does without weavers altogether, and is as much of a machine as a loom of theirs.
            let mut mills = setup.facts.recipes.iter().filter(|(_, r)| r.spares.contains(&who));
            if mills.any(|(id, _)| world.lets(town, id) == (answer == kept)) { return Err(format!("the law on a {trade} says one thing of machines and another of mills")); }
        }
        let line = format!("hands in the hour of a {trade}: {:.2} freely, {:.2} under the law, {:.2} after it", hands[0], hands[1], hands[2]);
        if !(hands[0] < 0.99 && hands[1] > 0.999 && hands[2] < 0.99) { return Err(line); }
        said.push(line);
    }
    Ok(said.join("; "))
}

/// One world lives on, and a copy that was put away and read back lives beside it. The day is
/// no end of a month and no end of a year.
fn put_away() -> Result<String, String> {
    let setup = &common()?.setup;
    let mut world = begun_anew(setup)?;
    live(&mut world, 40, setup)?;
    let mut again = World::fetch(&world.keep()).map_err(|e| e.to_string())?;
    live(&mut world, 50, setup)?;
    live(&mut again, 50, setup)?;
    alike(&world, &again)
}

/// The list of `iso-run never`, of a country three weeks old.
fn what_never_was() -> Result<String, String> {
    let setup = &common()?.setup;
    let mut world = begun_anew(setup)?;
    live(&mut world, 21, setup)?;
    super::never::tried(&world)
}

/// The same with a whole game and its files on the disc, beside a world that was never kept.
fn saved() -> Result<String, String> {
    let setup = &common()?.setup;
    let folder = Folder::new("saved");
    let (left, end) = (Day::FIRST + 40, Day::FIRST + 75);
    let player = Player::begin_in(game_of(setup), &folder.0);
    wait(&player, "the region", |p| p.sight())?;
    run_to(&player, left)?;
    player.end();
    let player = Player::load(&folder.0).map_err(|e| e.to_string())?;
    let there = wait(&player, "the kept day", |p| p.sight())?.day;
    if there != left { return Err(format!("it was left on {} and is taken up on {}", written(left), written(there))); }
    run_to(&player, end)?;
    let sight = wait(&player, "the last day", |p| p.sight().filter(|s| s.day >= end))?;
    player.end();

    let mut world = begun_anew(setup)?;
    let days = end - world.today();
    live(&mut world, days, setup)?;
    // A player shows the land, the ways and the board, and no more. Whatever else differed would
    // show on the board soon.
    let marks = |land: &land::Land, ways: &ways::Ways, board: &board::Board| [keep::fingerprint(&keep::to_bytes(&(&land.tracts, &land.sites, &land.streets))), keep::fingerprint(&keep::to_bytes(ways)), keep::fingerprint(&keep::to_bytes(board))];
    let (one, other) = (marks(&sight.land, &sight.ways, &sight.board), marks(world.land(), world.ways(), world.board()));
    if one == other { return Ok(format!("left on {}, the same on {}", written(left), written(end))); }
    let apart = leaves::differences(&*sight.board, world.board(), 6);
    Err(format!("on {} it is not what it would have been (land, ways, board: {:?})\n{}", written(end), [0, 1, 2].map(|n| one[n] == other[n]), apart.first.iter().map(|d| d.to_string()).collect::<Vec<_>>().join("\n")))
}

/// The largest town learns to make gas and is given a gasworks, with the pipes and the coin for the
/// first mile. What lies in its streets is then its own doing.
fn a_net() -> Result<String, String> {
    let setup = common()?.starting(Start::Settled);
    let mut world = begun(&setup)?;
    live(&mut world, 5, &setup)?;
    let facts = setup.facts.clone();
    let (town, at) = world.board().towns_alive().max_by_key(|(id, t)| (t.people, std::cmp::Reverse(*id))).map(|(id, t)| (id, t.middle)).ok_or("no town stands")?;
    let main = facts.good("town_gas").and_then(|g| facts.goods[g].laid_as).ok_or("nothing says what gas is led through")?;
    let recipe = facts.recipes.iter().find(|(_, r)| r.name.starts_with("town_gas.retort")).map(|r| r.0).ok_or("nobody can make gas")?;
    let idea = facts.idea("gasworks").ok_or("nobody can know of gas")?;
    let give = |good: &str, many: f64| facts.good(good).map(|good| EditWhat::GiveGoods { town, good, amount: Amount::from_f64(many) });
    let edits: Vec<EditWhat> = [Some(EditWhat::Teach { town, idea }), Some(EditWhat::FoundWorks { at, recipe, size: 1.0 })]
        .into_iter()
        .chain([give("pipes", 400.0), give("lead", 20.0), give("coal", 3000.0), give("coking_coal", 3000.0), give("oil_gas_lamp", 3000.0)])
        .flatten()
        .collect();
    let day = world.today() + 1;
    let edits: Vec<Edit> = edits.into_iter().map(|what| Edit { day, what, off: false }).collect();
    world.day(&edits).map_err(|why| why_stopped(&why, &setup, world.board()))?;
    live(&mut world, 3, &setup)?;
    let firm = world.board().works.iter().find(|(_, w)| w.town == town && w.makes.iter().any(|m| m.recipe == recipe)).map(|(_, w)| w.firm).ok_or("the gasworks does not stand")?;
    let day = world.today() + 1;
    world.day(&[Edit { day, what: EditWhat::GiveCoin { to: Party::Firm(firm), coin: Coin::from_f64(20_000.0) }, off: false }]).map_err(|why| why_stopped(&why, &setup, world.board()))?;
    // It has not only coin but a mind of its own: within two months there is a plan for its streets.
    let plans = |w: &World| w.board().projects.iter().find_map(|(_, p)| match &p.what { board::ProjectWhat::Net { build, streets, .. } if *build == main && p.town == town && p.for_whom == Party::Firm(firm) => Some(streets.len()), _ => None });
    let mut planned = None;
    for _ in 0..70 {
        live(&mut world, 1, &setup)?;
        planned = plans(&world);
        if planned.is_some() { break; }
    }
    let planned = planned.ok_or("the gasworks never thinks of laying a pipe")?;
    // A town of 1750 has no fitters, and whether it ever finds them is no part of this: the first
    // two stretches are laid by hand.
    let lies = |w: &World| w.board().nets.iter().find(|n| n.town == town && n.build == main).map(|n| (n.streets.clone(), n.metres, n.owner));
    let mut stretches = Vec::new();
    for metres in [400.0, 500.0] {
        let day = world.today() + 1;
        world.day(&[Edit { day, what: EditWhat::Public { at, build: main, size: metres }, off: false }]).map_err(|why| why_stopped(&why, &setup, world.board()))?;
        live(&mut world, 5, &setup)?;
        stretches.push(lies(&world).ok_or("no pipe lies in any street")?);
    }
    let (first, now) = (&stretches[0], &stretches[1]);
    if first.0.is_empty() || now.0.len() <= first.0.len() || !first.0.iter().all(|s| now.0.contains(s)) { return Err(format!("it lay in streets {:?} and then in {:?}", first.0, now.0)); }
    if now.2 != Party::Firm(firm) { return Err(format!("the mains belong to {:?}", now.2)); }
    live(&mut world, 40, &setup)?;
    let joined = world.board().living[town].joined.iter().find(|j| facts.goods[j.0].laid_as == Some(main)).map_or(0.0, |j| j.1);
    let line = world.board().nets.iter().find(|n| n.town == town && n.build == main).ok_or("the pipe is gone")?;
    if joined <= 0.0 { return Err(format!("it lies before {:.0} homes, and none is joined to it", line.homes)); }
    if joined > line.reach[0].max(line.reach[1]) { return Err(format!("{:.0} in a hundred homes are joined, and it lies before {:?} of them", joined * 100.0, line.reach)); }
    let all = world.land().streets.iter().filter(|(_, s)| s.town == town && s.gone.is_none()).count();
    Ok(format!("a plan for {planned} streets; {} and then {} of {all} streets, {:.1} km, before {:.0} homes; {:.3}% of all homes joined after forty days", first.0.len(), line.streets.len(), line.metres / 1000.0, line.homes, joined * 100.0))
}

/// Twice as many people as there are rooms for land in April. By July most of them live in houses that they put up
/// themselves, the land's book has as many of those as the people say they live in, and the count of who
/// lives where comes to everybody.
fn own_roofs() -> Result<String, String> {
    let setup = common()?.starting(Start::NewLand);
    let mut world = begun(&setup)?;
    live(&mut world, 90, &setup)?;
    let (town, rooms) = world.board().towns_alive().next().map(|(id, t)| (id, t.rooms)).ok_or("no town stands")?;
    let day = world.today() + 1;
    world.day(&[Edit { day, what: EditWhat::People { town, people: rooms as i32 * 9 }, off: false }]).map_err(|why| why_stopped(&why, &setup, world.board()))?;
    live(&mut world, 14, &setup)?;
    let none = |w: &World| w.board().groups_alive().map(|(_, g)| g.roofless as f64).sum::<f64>();
    let built = |w: &World| w.land().tracts.iter().flat_map(|(_, t)| &t.homes).map(|h| h.count).sum::<u32>() + w.land().streets.iter().flat_map(|(_, s)| &s.houses).filter(|h| setup.facts.builds[h.build].for_oneself).map(|h| h.count).sum::<u32>();
    let (at_first, before) = (none(&world), built(&world));
    live(&mut world, 100, &setup)?;
    let (at_last, after) = (none(&world), built(&world));
    if at_first < 100.0 { return Err(format!("{at_first:.0} people have no roof where {rooms} rooms are there for nine times as many")); }
    if after <= before || at_last >= at_first { return Err(format!("{at_first:.0} had no roof and {at_last:.0} have none a hundred days later; {before} and {after} houses of their own")); }
    let board = world.board();
    // Never more in a room than can lie down there, but for those who are told to have no roof or to lodge.
    let (farm, there) = (board.groups_alive().filter(|(_, g)| g.town == town).map(|(_, g)| g.farm_rooms as f64).sum::<f64>(), board.farm_homes.get(town).map_or(0.0, |f| f.rooms as f64));
    if farm > there * 1.1 + 60.0 { return Err(format!("people say they live in {farm:.0} rooms on the farms, and the land has {there:.0}")); }
    let all: u32 = board.groups_alive().filter(|(_, g)| g.town == town).map(|(_, g)| g.women + g.men + g.children).sum();
    let line = &board.towns[town];
    let out: u32 = board.villages.iter().filter(|(_, v)| v.stands() && v.town == Some(town)).map(|(_, v)| v.people + v.on_farms + v.roofless).sum();
    if (line.people + out).abs_diff(all) > all / 8 + 50 { return Err(format!("{} live in the town and {out} in its country, and there are {all}", line.people)); }
    let died = board.living[town].dead_of[board::DIES_OF.iter().position(|d| *d == "no_roof").ok_or("nobody can die of that")?];
    Ok(format!("{at_first:.0} people had no roof in April and {at_last:.0} in July; {} houses put up by hand; {died:.0} died of the want of one", after - before))
}

/// Every town gets the stuff for some houses each fortnight, so that nobody waits for a joiner. Then houses are begun
/// and some of them are finished, and whoever would build counts all rooms that are going up. How many is not asked.
fn houses_to_let() -> Result<String, String> {
    let setup = common()?.starting(Start::Settled);
    let mut world = begun(&setup)?;
    let stuff: Vec<(GoodId, f64)> = [("doors_windows", 20.0), ("glass", 5.0), ("sawn_timber", 100.0), ("nails_screws", 4.0), ("timber", 300.0), ("bark", 20.0), ("straw", 100.0), ("lime", 50.0), ("sand_gravel", 200.0), ("clay", 300.0), ("bricks", 200.0), ("roof_tiles", 50.0), ("building_stone", 100.0)]
        .into_iter().filter_map(|(name, n)| Some((setup.facts.good(name)?, n))).collect();
    for _ in 0..9 {
        let day = world.today() + 1;
        let gives: Vec<Edit> = world.board().towns_alive().flat_map(|(town, _)| stuff.iter().map(move |(good, n)| Edit { day, what: EditWhat::GiveGoods { town, good: *good, amount: Amount::from_f64(*n) }, off: false })).collect();
        world.day(&gives).map_err(|why| why_stopped(&why, &setup, world.board()))?;
        live(&mut world, 13, &setup)?;
    }
    let (mut begun, mut stand, mut rooms) = (0, 0, [0.0f64; 2]);
    for (_, p) in world.board().projects.iter() {
        let board::ProjectWhat::Homes { count, street, build, storeys, .. } = p.what else { continue };
        // Most plans wait for a lender or for ground.
        if p.risen.is_some() { begun += count; }
        if p.state == board::ProjectState::Finished { stand += count; }
        rooms[street.is_some_and(|s| world.board().rooms_of(s) == facts::RoomKind::Lane) as usize] += cost::rooms_in(&setup.facts, build, storeys) * count as f64;
    }
    if stand == 0 { return Err(format!("{begun} houses were begun and none was finished")); }
    // No more stand along a street, and are to stand there, than have their front on it, or in the courts behind.
    let mut fronts: BTreeMap<StreetId, f64> = BTreeMap::new();
    let mut takes = |street: StreetId, build: BuildId, n: u32| { let b = &setup.facts.builds[build]; if !b.within { *fronts.entry(street).or_default() += land::plot_of(b).front_m * n as f64; } };
    for (id, s) in world.land().streets.iter().filter(|(_, s)| s.gone.is_none()) { for h in &s.houses { takes(id, h.build, h.count); } }
    for (_, p) in world.board().projects_alive() { if let board::ProjectWhat::Homes { build, street: Some(s), count, .. } = p.what && !p.is_over() { takes(s, build, count); } }
    let full = |id: StreetId| { let s = &world.land().streets[id]; s.line.length_m() * s.plan.sides() as f64 * 1.8 };
    if let Some((id, m)) = fronts.iter().find(|(id, m)| **m > full(**id) + 20.0) { return Err(format!("the houses along street {} want {m:.0} m of front, where {:.0} m are the most that it has", id.0, full(*id))); }
    // There are ten lanes for each street, and a room in the streets lets for more. Whoever has coin builds where it brings most, and not wherever there is a plot: so for each room that
    // stands more are begun in the streets than in the lanes.
    let there = world.board().towns_alive().fold([0.0f64; 2], |s, (_, t)| [s[0] + t.rooms.saturating_sub(t.lane_rooms) as f64, s[1] + t.lane_rooms as f64]);
    if rooms[0] * there[1] < rooms[1] * there[0] { return Err(format!("{:.0} rooms were begun in the streets of the towns beside {:.0} that stand there, and {:.0} in the lanes beside {:.0}, where they let for less", rooms[0], there[0], rooms[1], there[1])); }
    let pays = world.rooms_pay();
    if let Some((town, x)) = pays.iter().find(|(_, x)| x.counted < 0.99 * (x.rising + x.still + x.waiting)) { return Err(format!("in {} {:.0} rooms are going up, and builders count with {:.0}", world.board().towns[*town].name, x.rising + x.still + x.waiting, x.counted)); }
    Ok(format!("{begun} houses begun in four months, {stand} of them finished; {:.0} rooms in the streets and {:.0} in the lanes", rooms[0], rooms[1]))
}

/// Two months in an old country. Whoever is hired in the town lives there sooner than a farmhand does; the count of the streets on the
/// board is that of the groups taken one by one; both kinds of rooms have a rent; and the ground on which the streets of a town run
/// is that town's, with the fields of whatever village stands there. How many live in a town is not asked.
fn by_their_work() -> Result<String, String> {
    let setup = common()?.starting(Start::Settled);
    let mut world = begun(&setup)?;
    // The one is counted on the day on which rooms are let and the other once a week, group by group.
    let agree = |board: &board::Board, when: &str| {
        for (id, t) in board.towns_alive().filter(|(_, t)| t.people > 1000) {
            let one_by_one: f64 = board.groups_alive().filter(|(_, g)| g.town == id).map(|(_, g)| (g.women + g.men + g.children) as f64 * g.inside as f64).sum();
            if (one_by_one - t.people as f64).abs() > 0.15 * t.people as f64 { return Err(format!("{when} {} live in {}, and one by one they are {one_by_one:.0}", t.people, t.name)); }
        }
        Ok(())
    };
    // On the first evening too: the most who ever lived in a town are remembered for good.
    agree(world.board(), "on the first evening")?;
    live(&mut world, 60, &setup)?;
    let (board, facts) = (world.board(), world.facts());
    agree(board, "after two months")?;
    let (mut town, mut land) = ([0.0f64; 2], [0.0f64; 2]);
    for (_, g) in board.groups_alive() {
        let n = (g.women + g.men + g.children) as f64;
        if !(0.0..=1.001).contains(&(g.works_at[0] + g.works_at[1])) || !(0.0..=1.001).contains(&g.inside) { return Err(format!("of a group {:?} have their work somewhere and {} live in the streets", g.works_at, g.inside)); }
        let to = if g.works_at[0] > 0.7 { &mut town } else if g.works_at[1] > 0.7 { &mut land } else { continue };
        *to = [to[0] + n * g.inside as f64, to[1] + n];
    }
    for (_, s) in world.land().streets.iter().filter(|(id, s)| s.gone.is_none() && board.lane_of.get(*id).is_some_and(|v| v.is_none())) {
        let Some(on) = s.line.at(s.line.length_m() / 2.0).and_then(|m| world.land().tract_at(m.0)).filter(|t| !world.land().tracts[*t].is_water()) else { continue };
        if !board.belongs[on].is_some_and(|v| board.villages[v].market.is_some()) { return Err(format!("the ground under a street of {} belongs to no town", board.towns[s.town].name)); }
    }
    for v in board.belongs.iter().filter_map(|(_, v)| *v) {
        let stands_on = board.belongs[board.villages[v].tract];
        if stands_on.is_some_and(|w| w != v && board.villages[w].market.is_some()) { return Err(format!("{} is a quarter of a town and has fields of its own", board.villages[v].name)); }
    }
    let [there, out] = [town, land].map(|x| x[0] / x[1].max(1.0));
    if town[1] < 1.0 || land[1] < 1.0 { return Err(format!("{:.0} people have their work in a town and {:.0} on the land", town[1], land[1])); }
    if there <= out { return Err(format!("of those with work in the town {:.0} in 100 live there, and of those with work on the land {:.0}", there * 100.0, out * 100.0)); }
    let mut said = Vec::new();
    for (id, t) in board.towns_alive().filter(|(_, t)| t.people > 1000) {
        // What rooms were let for in the month: on one market day of a full town it happens that none finds a new tenant.
        let rents = [facts::RoomKind::Home, facts::RoomKind::Lane].map(|k| board.wares[(id, facts.ware(facts::Ware::Room(k)))].going);
        let [Some(street), Some(lane)] = rents else { return Err(format!("in {} a room in the streets lets for {:?} and one in a village for {:?}", t.name, rents[0], rents[1])) };
        said.push(street.to_f64() / lane.to_f64());
    }
    Ok(format!("of those with work in the town {:.0} in 100 live there, and {:.0} of those with work on the land; a room in the streets lets for {:.2} times one in a village", there * 100.0, out * 100.0, said.iter().sum::<f64>() / said.len().max(1) as f64))
}

/// From the market place of the largest town outward for a mile and a half. The towns of 1750 are so
/// small that nobody would wait for a tram, so here everybody does who lives a hundred metres out. The
/// town's carriers run the cars: until they have one nobody rides, and nobody pays. Then the town knows how they are made, and a merchant has one for sale.
fn a_tram() -> Result<String, String> {
    let mut setup = common()?.starting(Start::Settled);
    for (key, value) in [("building::given::TRAM_FROM_KM", 0.0), ("building::given::TRAM_ALL_KM", 0.1)] { setup.givens.set(key, value); }
    let mut world = begun(&setup)?;
    live(&mut world, 5, &setup)?;
    let kind = setup.facts.way_kinds.iter().find(|(_, k)| k.name == "tramway").map(|k| k.0).ok_or("nobody can lay a tram")?;
    let (town, at) = world.board().towns_alive().max_by_key(|(id, t)| (t.people, std::cmp::Reverse(*id))).map(|(id, t)| (id, t.middle)).ok_or("no town stands")?;
    // Whichever way there is no sea.
    let mut lies = None;
    for k in 0..8 {
        let day = world.today() + 1;
        world.day(&[Edit { day, what: EditWhat::Way { kind, from: at, via: Vec::new(), to: at.step(maths::TAU * k as f64 / 8.0, 2400.0), offered: false }, off: false }]).map_err(|why| why_stopped(&why, &setup, world.board()))?;
        live(&mut world, 5, &setup)?;
        lies = world.board().trams.iter().find(|t| t.town == town).map(|t| t.link);
        if lies.is_some() { break; }
    }
    let link = lies.ok_or("no rails lie in any street")?;
    live(&mut world, 45, &setup)?;
    let seen = |world: &World| {
        let l = &world.ways().links[link];
        (world.board().trams.iter().find(|t| t.link == link).map_or(0.0, |t| t.km.0), l.people[0] + l.people[1])
    };
    let (km, rides) = seen(&world);
    if km <= 0.0 || rides > 0.0 { return Err(format!("there is no car, {km:.0} km a day would be ridden, and {rides:.1} people pass on the rails")); }
    let carriers = world.board().carters.get(town).and_then(|c| c.rides).and_then(|p| world.books().get_purse(p)).map(|p| p.owner).ok_or("nobody would drive the cars")?;
    // Nobody can say what a car costs who cannot say it of its motor, so the town hears of all that is ever known.
    let day = world.today() + 1;
    let taught: Vec<Edit> = setup.facts.ideas.iter().map(|(idea, _)| Edit { day, what: EditWhat::Teach { town, idea }, off: false }).collect();
    world.day(&taught).map_err(|why| why_stopped(&why, &setup, world.board()))?;
    live(&mut world, 14, &setup)?;
    let car = setup.facts.good("electric_train").ok_or("there are no cars")?;
    let day = world.today() + 1;
    let given = [EditWhat::GiveCoin { to: carriers, coin: Coin::from_f64(50_000.0) }, EditWhat::GiveGoods { town, good: car, amount: Amount::from_f64(1.0) }];
    world.day(&given.map(|what| Edit { day, what, off: false })).map_err(|why| why_stopped(&why, &setup, world.board()))?;
    live(&mut world, 45, &setup)?;
    let (km, rides) = seen(&world);
    if km <= 0.0 || rides <= 0.0 { return Err(format!("a car is for sale, {km:.0} km a day would be ridden, and {rides:.1} people pass on the rails")); }
    let l = &world.ways().links[link];
    Ok(format!("{:.1} km of rails, {km:.0} km ridden in a day, {rides:.0} people over the whole of them", l.length_m / 1000.0))
}

/// A small country knows how to lay rails, has coin, and has something to carry every day (`iso-run ways --trial railway`). The rest it does by
/// itself: somebody draws up a line, people in several towns sign for it and banks lend on it, the ground is bought, gangs lay it, and
/// something goes on it, goods or people. How much is not asked: most lines that open here stand empty (`open/ways.md`), and by which of them is drawn first one more or less
/// tonne a day decided whether this passed. Twice each part of this passed its own test while no line had opened for days: once the ground had
/// become a thousand times as dear within a summer, and once a promoter counted on coin that no banker may lend.
fn a_railway() -> Result<String, String> {
    use super::made_ways::{Asked, Trial, made};
    const YEARS: i32 = 5;
    let setup = common()?.starting(Start::Settled);
    let mut world = begun(&setup)?;
    let asked = Asked::new(&setup.facts, "railway")?;
    let kind = asked.kind;
    let mut trial = Trial::new(asked, &world, None)?;
    let begins = world.today();
    let (mut founded, mut rising) = (None, None);
    while world.today() - begins < YEARS * calendar::DAYS_IN_YEAR {
        let edits = trial.morning(&mut world);
        world.day(&edits).map_err(|why| why_stopped(&why, &setup, world.board()))?;
        let line = made(&world).find(|(_, l)| l.kind == kind && l.closed.is_none() && matches!(l.owner, Party::Project(_)) && l.a_day().iter().sum::<f64>() > 0.0);
        if let Some((_, l)) = line {
            let on = |d: Option<Day>| d.map_or("nobody saw when".to_string(), written);
            return Ok(format!("{:.0} km, founded {}, begun {}, opened {}; {:.1} t and {:.1} people a day so far", l.length_m / 1000.0, on(founded), on(rising), written(l.opened), l.a_day()[0], l.a_day()[1]));
        }
        let ways = || world.board().projects.iter().filter(|(_, p)| matches!(&p.what, board::ProjectWhat::Way { line, .. } if line.kind == kind));
        if founded.is_none() && ways().next().is_some() { founded = Some(world.today()); }
        if rising.is_none() && ways().any(|(_, p)| p.state == board::ProjectState::Rising) { rising = Some(world.today()); }
    }
    let stand: Vec<String> = world.board().projects.iter().filter_map(|(id, p)| match &p.what {
        board::ProjectWhat::Way { line, .. } if line.kind == kind => Some(format!("P{} {:.0} km {:?}, {:.0} of a hundred done, bill {:.0}", id.0, line.length_m / 1000.0, p.state, p.share_done * 100.0, p.bill.to_f64())),
        _ => None,
    }).collect();
    Err(format!("no railway carries anything after {YEARS} years: {}. `iso-run ways --trial railway` says more", if stand.is_empty() { "nobody drew one up".to_string() } else { stand.join("; ") }))
}

/// A school stands and the law sends children to it, in a country that has hardly anybody who could teach
/// there. Its council takes on whoever reads best, so that more teach there than before, and there are places
/// that all pay for. How many children come is not asked.
fn a_school() -> Result<String, String> {
    let setup = common()?.starting(Start::Settled);
    let mut world = begun(&setup)?;
    live(&mut world, 5, &setup)?;
    let facts = setup.facts.clone();
    let (town, at) = world.board().towns_alive().max_by_key(|(id, t)| (t.people, std::cmp::Reverse(*id))).map(|(id, t)| (id, t.middle)).ok_or("no town stands")?;
    let teacher = facts.trade("teacher").ok_or("nobody can teach")?;
    let build = facts.build("school").ok_or("nobody can build a school")?;
    let law = facts.find.law.get("school").copied().ok_or("no law speaks of schools")?;
    let free = |a: &facts::LawAnswer| ["law.school_to_age", "law.school_paid"].iter().all(|what| a.effects.iter().any(|e| e.what == *what && e.to.is_some_and(|x| x >= 1.0)));
    let answer = facts.laws[law].answers.iter().position(free).ok_or("no law sends anybody to school")? as u8;
    let teach = |w: &World| w.board().groups.iter().filter(|(_, g)| g.gone.is_none() && g.town == town && g.trade == Some(teacher)).map(|(_, g)| g.women + g.men).sum::<u32>();
    let before = teach(&world);
    let day = world.today() + 1;
    let give = |to: Party, pounds: f64| EditWhat::GiveCoin { to, coin: Coin::from_f64(pounds) };
    let edits = [EditWhat::Law { law, answer }, EditWhat::Public { at, build, size: 4.0 }, give(Party::State, 100_000.0), give(Party::Council(town), 20_000.0)];
    world.day(&edits.map(|what| Edit { day, what, off: false })).map_err(|why| why_stopped(&why, &setup, world.board()))?;
    let mut most = 0.0f32;
    for _ in 0..24 {
        live(&mut world, 10, &setup)?;
        most = most.max(world.board().councils.get(town).map_or(0.0, |c| c.schools));
        if most > 0.02 && teach(&world) > before { return Ok(format!("{:.0} in 100 children have a place that all pay for by {}; {before} people taught there before, and {} do now", 100.0 * most, written(world.today()), teach(&world))); }
    }
    Err(format!("eight months later {:.1} in 100 children have a place; {} teachers live there, {before} did before", 100.0 * most, teach(&world)))
}

/// Where there are far too few constables the laws that hang on them stop working within some months, and come back when there are
/// enough. On new land nobody upholds any law, and no tax and no pension is asked for or paid. And every question of law but the one
/// that decides who decides has a sum: what one pays another gets.
fn a_law_needs_somebody() -> Result<String, String> {
    let setup = common()?.starting(Start::Settled);
    let mut world = begun(&setup)?;
    // So many that nobody could hire them, and a people that forgets within weeks. From the first morning on, and not in the plan of the country: laid out for
    // half of its people being constables it had no town that is more than a market place.
    let day = world.today() + 1;
    let given = |key: &str, value: f64| Edit { day, what: EditWhat::Given { key: key.to_string(), value }, off: false };
    world.day(&[given("state::given::CONSTABLES", 500.0), given("state::given::COURT_YEARS", 0.1)]).map_err(|why| why_stopped(&why, &setup, world.board()))?;
    let says = |w: &World, t: TownId| w.board().effects.to(Some(t), "law.trade_open", None).unwrap_or(0.0);
    let town = world.board().towns_alive().filter(|(id, _)| world.board().councils.get(*id).is_some_and(|c| c.stands)).max_by_key(|(id, t)| (t.people, std::cmp::Reverse(*id))).map(|t| t.0).ok_or("no town has a council")?;
    if says(&world, town) > 0.5 { return Err("on the first day anybody may learn any trade".to_string()); }
    let mut gone = None;
    for month in 1..=8 {
        live(&mut world, 30, &setup)?;
        if says(&world, town) > 0.5 { gone = Some(month); break; }
    }
    let gone = gone.ok_or(format!("nobody could pay so many constables, and the law stands all the same: {:.2} of them are there, and people count on {:.2}", world.board().councils[town].watch, world.board().councils[town].order))?;
    if world.board().laws.rows().iter().all(|l| l.loose.is_empty()) { return Err("the board does not say where nobody upholds it".to_string()); }
    let day = world.today() + 1;
    world.day(&[Edit { day, what: EditWhat::Given { key: "state::given::CONSTABLES".to_string(), value: 0.7 }, off: false }]).map_err(|why| why_stopped(&why, &setup, world.board()))?;
    let mut back = None;
    for month in 1..=8 {
        live(&mut world, 30, &setup)?;
        if says(&world, town) < 0.5 { back = Some(month); break; }
    }
    let back = back.ok_or("there are constables enough again, and nobody heeds the law")?;
    // The sums. Those by which the treasury gives or takes nothing move coin from one to another, and the weights are heads.
    let mut heads = [0.0f64; board::LIVINGS.len()];
    for (_, g) in world.board().groups_alive() { heads[g.lives_on as usize] += (g.women + g.men + g.children) as f64; }
    let (mut with, mut without) = (0, Vec::new());
    for (id, l) in setup.facts.laws.iter() {
        let line = &world.board().laws[id];
        if line.would.iter().flatten().chain(&line.moves).any(|x| !x.0.is_finite()) { return Err(format!("the sum of the law {} is no number", l.name)); }
        if line.moves.iter().any(|m| m.is_some()) { with += 1 } else { without.push(l.name.as_str()) }
    }
    if with < setup.facts.laws.len() / 2 { return Err(format!("only {with} questions of law have a sum; none have {}", without.join(", "))); }

    // A government that would need a million clerks is none, and its laws on taxes go with it. When ten are enough again the
    // towns put together what they cost, and there is one.
    let clerks = |world: &mut World, many: f64| {
        let day = world.today() + 1;
        world.day(&[Edit { day, what: EditWhat::Given { key: "state::given::LEAST_CLERKS".to_string(), value: many }, off: false }]).map(|_| ()).map_err(|why| why_stopped(&why, &setup, world.board()))
    };
    clerks(&mut world, 1.0e6)?;
    live(&mut world, 35, &setup)?;
    if world.board().treasury.seat.is_some() || world.board().effects.to(None, "law.tax.sales", None).is_some() { return Err("the government cannot pay its clerks, and stands all the same".to_string()); }
    clerks(&mut world, 10.0)?;
    let mut again = None;
    for month in 1..=6 {
        live(&mut world, 30, &setup)?;
        if world.board().treasury.seat.is_some() { again = Some(month); break; }
    }
    let again = again.ok_or("the towns could pay ten clerks, and there is no government")?;

    let setup = common()?.starting(Start::NewLand);
    let mut new = begun(&setup)?;
    live(&mut new, 45, &setup)?;
    let t = &new.board().treasury;
    if t.seat.is_some() { return Err("new land has a government after a month and a half".to_string()); }
    let settled = new.board().towns_alive().next().map(|t| t.0).ok_or("nobody lives on new land")?;
    if says(&new, settled) < 0.5 { return Err("on new land only those learn a trade whom its members admit".to_string()); }
    // Each town says so for itself. Said for the region as well it would hold for ever, whoever keeps constables by then.
    if new.board().effects.to(None, "law.trade_open", None).is_none_or(|open| open > 0.5) { return Err("on new land the whole region is without the laws that each town upholds for itself".to_string()); }
    if cost_interest(&new).is_some() { return Err("on new land the law caps interest, and there is no judge".to_string()); }
    // Unless the player has them hold in any case.
    let day = new.today() + 1;
    new.day(&[Edit { day, what: EditWhat::Given { key: "state::given::LAWS_FORCED".to_string(), value: 1.0 }, off: false }]).map_err(|why| why_stopped(&why, &setup, new.board()))?;
    live(&mut new, 2, &setup)?;
    if says(&new, settled) > 0.5 || cost_interest(&new).is_none() { return Err("the player has the laws hold in any case, and on new land nobody keeps them".to_string()); }
    if new.board().laws.rows().iter().any(|l| l.kept < 1.0) { return Err("the board says that some law is not kept, though the player has them all hold".to_string()); }
    Ok(format!("without constables nobody heeds it after {gone} months, with them everybody after {back}; a government that ended was there again after {again}; {with} questions have a sum, and none yet {}", without.join(", ")))
}
fn cost_interest(w: &World) -> Option<f64> { w.board().effects.to(None, "law.interest_most", None).filter(|m| *m > 0.0) }

/// With rain that comes in bursts and beds that hold little, some river has to come over its banks.
/// What it did is on the board, and those who spread what it cost over two years only soon want a wall.
/// A cold corner of the same planet, with a river that carries boats.
const COLD: (f64, f64) = (50.0, 80.0);

fn a_frost() -> Result<String, String> {
    let mut setup = common()?.starting(Start::Settled);
    setup.region = Region::rectangle(planet::LatLon { lat: COLD.0, lon: COLD.1 }, SMALL.0, SMALL.1);
    let mut world = begun(&setup)?;
    let waters = |w: &World, shut: bool| w.ways().links.iter().filter(|(_, l)| l.closed.is_none() && l.water.is_some_and(|w| (w.today == 0) == shut)).count();
    let (mut most, mut round, mut dear) = (0, 0, 0);
    for month in 0..8 {
        live(&mut world, 30, &setup)?;
        let (board, ways) = (world.board(), world.ways());
        // Nobody sends anything over ice, a week after it came.
        let towns: Vec<TownId> = board.towns_alive().map(|t| t.0).collect();
        for (a, b) in towns.iter().flat_map(|a| towns.iter().map(move |b| (*a, *b))) {
            let Some(route) = board.load_goes(a, b) else { continue };
            if route.links.iter().any(|(l, _)| ways.links[*l].water.is_some_and(|w| w.shut.is_some_and(|d| world.today() - d > 7))) { return Err(format!("on {} the way from {} to {} leads over ice", written(world.today()), board.towns[a].name, board.towns[b].name)); }
        }
        most = most.max(waters(&world, true));
        round = round.max(board.detours.rows().iter().map(|d| d.loads.len()).sum::<usize>());
        dear = dear.max(board.ahead.len());
        if month > 2 && waters(&world, true) == 0 {
            if most == 0 { return Err("nothing froze in a cold country".to_string()); }
            if round == 0 { return Err(format!("{most} waters froze, and everybody went as ever")); }
            return Ok(format!("{most} waters shut, {round} ways from town to town that were not the usual ones, {dear} goods dear in some months; open again by {}", written(world.today())));
        }
    }
    Err(format!("{} waters are still under ice on {}", waters(&world, true), written(world.today())))
}

/// What people have dug in centuries lies there on the first evening, and those who fish find buyers.
fn old_waters() -> Result<String, String> {
    let setup = common()?.starting(Start::Settled);
    let mut world = begun(&setup)?;
    let dug = |w: &World, what: &str| w.board().towns_alive().map(|(t, _)| w.thinks(Party::Farms(t)).iter().filter(|x| x.0 == what).map(|x| x.1).sum::<f64>()).sum::<f64>();
    let (dry, wet) = (dug(&world, "ground.drained"), dug(&world, "ground.watered"));
    if dry + wet <= 0.0 { return Err("nobody has ever dug a ditch".to_string()); }
    live(&mut world, 60, &setup)?;
    let board = world.board();
    let villages: Vec<VillageId> = board.villages_alive().map(|v| v.0).collect();
    let wells = board.wells.as_ref().ok_or("nobody has looked for wells")?.len();
    if wells == 0 && !villages.is_empty() { return Err(format!("{} old villages, and none has a well", villages.len())); }
    let fish = setup.facts.good("fish").map(|g| setup.facts.ware(facts::Ware::Good(g))).ok_or("there is no fish")?;
    let sold: Vec<(TownId, f64)> = board.towns_alive().map(|(t, _)| (t, &board.wares[(t, fish)])).filter(|l| l.1.going.is_some()).map(|(t, l)| (t, l.sold.to_f64().0)).filter(|l| l.1 > 0.0).collect();
    if sold.is_empty() { return Err("no fish is sold in any town".to_string()); }
    Ok(format!("{dry:.0} ha drained and {wet:.0} watered; {wells} wells for {} villages; {:.0} t of fish sold in a month in {} towns", villages.len(), sold.iter().map(|s| s.1).sum::<f64>(), sold.len()))
}

/// Where boats have landed loads for as long as anybody remembers there is a quay on the first day, at the beach before the town and not
/// where the ground was cheap, and within weeks the loads go over it. Where the player closes one they are landed on the bare bank.
fn a_quay() -> Result<String, String> {
    let setup = common()?.starting(Start::HalfSettled);
    let mut world = begun(&setup)?;
    let water = |l: &ways::Link| l.closed.is_none() && matches!(setup.facts.way_kinds[l.kind].medium, facts::Medium::Sea | facts::Medium::River);
    let mut stand = 0;
    for _ in 0..12 {
        live(&mut world, 10, &setup)?;
        let quays: Vec<f64> = world.ways().nodes.iter().filter(|(_, n)| n.gone.is_none() && matches!(n.what, ways::NodeWhat::Quay(_))).map(|(_, n)| n.links.iter().filter_map(|l| world.ways().links.get(*l)).filter(|l| water(l)).map(|l| l.a_day()[0]).sum()).collect();
        let lands: f64 = quays.iter().sum();
        stand = quays.len();
        if lands <= 1.0 { continue; }
        let by = written(world.today());
        let (node, site) = world.ways().nodes.iter().find_map(|(id, n)| if let (ways::NodeWhat::Quay(site), None) = (n.what, n.gone) { Some((id, site)) } else { None }).ok_or("the quay is gone")?;
        let shut = Edit { day: world.today() + 1, what: EditWhat::Close { thing: board::Thing::Site(site) }, off: false };
        world.day(&[shut]).map_err(|why| why_stopped(&why, &setup, world.board()))?;
        live(&mut world, 1, &setup)?;
        let now = world.ways().nodes[node].what;
        if now != ways::NodeWhat::Landing { return Err(format!("a quay has been closed, and the boats land at {now:?}")); }
        return Ok(format!("{} quays, and {lands:.0} t a day over them by {by}; one that is closed is a bare bank", quays.len()));
    }
    Err(format!("{stand} quays stand in a country with an old harbour, and nothing goes over them in four months"))
}

fn a_flood() -> Result<String, String> {
    let mut setup = common()?.starting(Start::Settled);
    for (key, value) in [("fields::given::STORMS", 1.2), ("fields::given::BANKS_HOLD", 0.2), ("cost::given::HOUSE_WET", 0.5), ("building::given::FLOOD_YEARS", 2.0)] { setup.givens.set(key, value); }
    let mut world = begun(&setup)?;
    live(&mut world, 5, &setup)?;
    let (mut floods, mut ha, mut most) = (0, 0.0, 0.0f32);
    for _ in 0..20 {
        // A council of the first days gives away all it has before the month is out, and a wall is
        // built with coin.
        let day = world.today() + 1;
        let chests: Vec<Edit> = world.board().towns_alive().map(|(id, _)| Edit { day, what: EditWhat::GiveCoin { to: Party::Council(id), coin: Coin::from_f64(50_000.0) }, off: false }).collect();
        world.day(&chests).map_err(|why| why_stopped(&why, &setup, world.board()))?;
        for _ in 0..30 {
            live(&mut world, 1, &setup)?;
            let today = world.today();
            for f in world.board().floods.iter().filter(|f| f.over == Some(today)) {
                floods += 1;
                ha += f.ha;
                most = most.max(f.peak_m);
            }
        }
        // One before the houses of a town or a village, which its council has put up.
        let walls = &world.board().walls;
        let before = walls.iter().filter(|w| w.town.is_some()).count();
        if floods > 0 && ha > 0.0 && before > 0 { return Ok(format!("{floods} floods, up to {most:.1} m over the banks, {ha:.0} ha under water; {} walls by {}, {before} of them before houses", walls.len(), written(world.today()))); }
    }
    // What the walls wait for that somebody has begun.
    let waits: Vec<String> = world.board().projects.iter().filter(|(_, p)| matches!(p.what, board::ProjectWhat::Ground { .. }) && matches!(p.for_whom, Party::Council(_))).map(|(_, p)| format!("{:?} {:.0} in 100 done with {:.1} hands and {} of {} pounds", p.state, 100.0 * p.share_done, p.hands, p.spent.to_f64().round(), p.bill.to_f64().round())).collect();
    Err(format!("{floods} floods, {ha:.0} ha, {} walls, none of them before a house; begun: {}", world.board().walls.len(), waits.join("; ")))
}

/// Somebody points at a town and wants a lake, and then at a power dam. Where there is a valley within
/// reach there is a wall across it on the next day, and water behind it.
fn a_dam() -> Result<String, String> {
    let setup = common()?.starting(Start::Settled);
    let mut world = begun(&setup)?;
    live(&mut world, 3, &setup)?;
    let facts = setup.facts.clone();
    let build = facts.build("reservoir_dam").ok_or("nobody can build a dam")?;
    let falls = facts.recipes.iter().find(|(_, r)| r.name.starts_with("electricity.falling_water")).map(|r| r.0).ok_or("nothing is said of falling water")?;
    let towns: Vec<Spot> = world.board().towns_alive().map(|(_, t)| t.middle).chain(world.board().villages_alive().step_by(7).map(|(_, v)| v.at)).collect();
    let lakes = |w: &World| w.land().lakes.iter().filter(|(_, l)| l.dam.is_some()).map(|(_, l)| l.edge.area_m2() / 10_000.0).collect::<Vec<f64>>();
    let mut stand = [0usize; 2];
    for at in towns {
        for (n, what) in [EditWhat::Public { at, build, size: 0.2 }, EditWhat::FoundWorks { at, recipe: falls, size: 0.1 }].into_iter().enumerate() {
            if stand[n] > 0 { continue; }
            let was = lakes(&world).len();
            let day = world.today() + 1;
            world.day(&[Edit { day, what, off: false }]).map_err(|why| why_stopped(&why, &setup, world.board()))?;
            live(&mut world, 4, &setup)?;
            stand[n] = lakes(&world).len() - was;
        }
        if stand[0] > 0 && stand[1] > 0 {
            let works = |w: &World| w.board().works.iter().find(|(_, w)| w.makes.iter().any(|m| m.recipe == falls) && w.site.is_some()).map(|w| (w.1.site, w.1.power, w.0));
            let Some((Some(site), _, dam)) = works(&world) else { return Err("the power dam has a lake and no works".to_string()) };
            // A month's end, so that the ledgers of the ground are looked through.
            live(&mut world, 35, &setup)?;
            // The river turns it, by as much as the lake is deep. Until this was asked every dam that stood burnt oil, and none had more than a metre of fall.
            let land = world.land();
            let lake = land.lakes.iter().find(|(_, l)| l.dam == Some(site)).ok_or("the lake of the power dam is gone")?.1;
            let fall = cost::fall_behind(land, &land.sites[site].edge, &lake.edge, lake.level_m).map_or(0.0, |f| f.1);
            if fall < 3.0 { return Err(format!("the water of the power dam falls {fall:.1} m")); }
            if let Some((_, by, _)) = works(&world).filter(|w| w.1 != board::Power::Water) { return Err(format!("a power dam is turned by {by:?}")); }
            // All that falls there is its own, whatever the mills of that stretch have taken.
            if !world.thinks(Party::Works(dam)).iter().any(|t| t.0 == "river.kw" && t.1 > 0.0) { return Err("no river turns the power dam".to_string()); }
            // The council's lake lets water down to its works in the dry months.
            let kept = world.board().town_lakes.iter().map(|l| f64::from(l.1)).sum::<f64>();
            if kept <= 0.0 { return Err("a council has a lake, and no water works counts on it".to_string()); }
            return Ok(format!("water falls {fall:.0} m; lakes of {} ha", lakes(&world).iter().map(|ha| format!("{ha:.1}")).collect::<Vec<_>>().join(" and ")));
        }
    }
    Err(format!("{} lakes for water and {} for power, whichever town was asked", stand[0], stand[1]))
}

fn threads() -> Result<String, String> {
    let setup = &common()?.setup;
    let on = |many: usize| {
        Hands::new(many).work(|| {
            let mut world = begun_anew(setup)?;
            live(&mut world, 60, setup)?;
            Ok::<World, String>(world)
        })
    };
    let (one, eight) = (on(1)?, on(8)?);
    if one.ground().keep() != eight.ground().keep() { return Err("the land was not cut alike".to_string()); }
    alike(&one, &eight)
}

fn pictures() -> Result<String, String> {
    let setup = &common()?.setup;
    let folder = Folder::new("pictures");
    let player = Player::begin_in(game_of(setup), &folder.0);
    wait(&player, "the region", |p| p.sight())?;
    run_to(&player, Day::FIRST + 35)?;
    let sight = wait(&player, "the day", |p| p.sight().filter(|s| s.day >= Day::FIRST + 35))?;
    let mut painter = Painter::without_window(fine()).map_err(|e| e.0)?;
    let size = [960, 540];
    let camera = |words: &str| Camera::from(String::new(), &mut Args::new(words.split(' ').map(str::to_string).collect()));

    let mut stage = Stage::usual();
    let land = photograph(&mut painter, &mut stage, &player.record(), &sight, &camera("--at largest")?, size)?;
    let land = filled(land, "land.png")?;
    if stage.given_up() > 0 { return Err(format!("{} patches of the land could not be laid", stage.given_up())); }
    // The land comes in patches, the smaller the nearer. From this near the largest ones would
    // be a bare map without a tree on it, and still have colours enough.
    let finest = stage.patches().iter().map(|p| p.wide_m).fold(f32::INFINITY, f32::min);
    if finest > 2000.0 { return Err(format!("the town was painted on a patch of land {finest:.0} m wide, which is the map for far away")); }
    let page = camera("--at largest --page towns")?;
    let out = pictures_folder().join("page.png");
    // A shelf with nothing on it: behind the start page the last game of a shelf is opened,
    // and that might be this very one.
    let shelf = game::Shelf { folder: std::env::temp_dir().join("isolated-state-pages") };
    with_pages(&mut painter, Some((player, sight.clone())), shelf, &[&page], size, &|_| out.clone())?;
    let page = filled(std::fs::read(&out).map_err(|e| format!("{}: {e}", out.display()))?, "page.png")?;
    Ok(format!("{land} and {page} colours; they lie in {}", pictures_folder().display()))
}

fn an_earlier_day() -> Result<String, String> {
    let folder = Folder::new("earlier");
    let mut painter = Painter::without_window(fine()).map_err(|e| e.0)?;
    super::earlier::told_alike(&common()?.setup, &folder.0, &mut painter)
}

/// Puts a picture where it can be looked at, and says how many colours it has. A picture on
/// which nothing came out has a handful, or is of one colour nearly all over.
fn filled(bytes: Vec<u8>, name: &str) -> Result<usize, String> {
    let file = pictures_folder().join(name);
    std::fs::create_dir_all(pictures_folder()).and_then(|()| std::fs::write(&file, &bytes)).map_err(|e| format!("{}: {e}", file.display()))?;
    let on = draw::look_through(&bytes)?;
    if on.colours < 200 || on.commonest > 0.9 { return Err(format!("{} is as good as empty: {} colours, and {:.0} in a hundred of it of one", file.display(), on.colours, on.commonest * 100.0)); }
    Ok(on.colours)
}

fn game_of(setup: &Setup) -> Game { setup.game("Smoke") }

/// Beside the other pictures nobody keeps, wherever it is run from.
/// Each run has a folder of its own: several builders run these tests in the same hour.
fn pictures_folder() -> PathBuf { std::env::temp_dir().join(format!("isolated-state-smoke-{}", std::process::id())) }

/// A folder of its own for each run, gone when it is over.
struct Folder(PathBuf);
impl Folder {
    fn new(what: &str) -> Folder {
        let path = std::env::temp_dir().join(format!("isolated-state-smoke-{what}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        Folder(path)
    }
}
impl Drop for Folder {
    fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
}

/// In the made-up country of `iso-run together`: where everybody believes the prices of today nothing is ever begun, and where
/// each is wrong in a way of his own all three stand in most of the lives it could have.
fn wrong_founders() -> Result<String, String> {
    use super::made_up::{Trial, live};
    let lives = |spread: f64| {
        let mut givens = Givens::default();
        givens.set(judging::HOPES_DIFFER.key, spread);
        (1..=24).map(|n| live(&givens, &Trial::default(), Chance::new(n))).collect::<Vec<_>>()
    };
    let (sober, wrong) = (lives(0.0), lives(0.2));
    if let Some(came) = sober.iter().find(|c| c.founded > 0) { return Err(format!("{} were founded where nobody is ever wrong", came.founded)); }
    let stand = wrong.iter().filter(|c| c.all.is_some()).count();
    if stand * 2 < wrong.len() { return Err(format!("all three stood in only {stand} of {} lives", wrong.len())); }
    let mut years: Vec<usize> = wrong.iter().filter_map(|c| c.all).collect();
    years.sort_unstable();
    Ok(format!("in {stand} of {} lives all three stand, after {} years in the middle one; never without errors", wrong.len(), years[years.len() / 2]))
}
