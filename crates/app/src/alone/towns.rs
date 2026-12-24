//! Towns, posts and villages: how many the sum brings out, how far it is to market, and what
//! each market saves beside what it costs.

use super::Command;
use super::run;
use super::setup::{Setup, setup_help};
use crate::pace::now;
use base::*;
use board::Market;
use world::{TownTally, World};

pub(crate) const TOWNS: Command = Command {
    name: "towns",
    short: "says how many towns, posts and villages there are, and how far it is to market",
    help: concat!(
        "
iso-run towns: begins a region and counts its markets: on the first day, and again after some
years if asked to. The number of towns is written nowhere; it comes out of what a market
saves the country in walking and carting, against the hands that keep it.

  iso-run towns --quick --number 7 --before 0
  iso-run towns --quick --number 7 --before 0 --years 1 --all

  --years N           lives so many years more and counts again (default 0)
  --all               a line for every market
",
        setup_help!()
    ),
    run: |args| {
        let setup = Setup::from(args)?;
        let years: i32 = args.number("years", 0)?;
        let all = args.flag("all");
        args.done()?;
        let mut world = run::begin(&setup)?;
        // The first day is lived, so that everybody has posted once.
        count(&world, all);
        live(&mut world, 1)?;
        count(&world, all);
        for _ in 0..years {
            live(&mut world, calendar::DAYS_IN_YEAR)?;
            println!();
            count(&world, all);
        }
        Ok(())
    },
};

fn live(world: &mut World, days: i32) -> Result<(), String> {
    let begun = now();
    for n in 1..=days {
        world.day(&[]).map_err(|why| format!("It stopped on day {}: {:?} {:?}", why.day.0, why.faults.first(), why.others.first()))?;
        // Somebody is waiting: how it gets on, every month.
        if n % 30 == 0 { eprintln!("    {n} days in {:.1} s", begun.elapsed().as_secs_f64()); }
    }
    Ok(())
}

/// What a market has to fear, if anything.
fn fate(t: &TownTally) -> String {
    let better = t.better_km.filter(|_| t.what == Market::Post).map_or(String::new(), |km| format!("a better one {km:.0} km away"));
    match t.poor_since {
        Some(d) => format!("may end, since {} {better}", d.year()),
        None => better,
    }
}

fn count(world: &World, all: bool) {
    let tally = world.tally();
    let of = |what: Market| tally.towns.iter().filter(move |t| t.what == what);
    let people: f64 = tally.towns.iter().map(|t| (t.people + t.country) as f64).sum();
    let in_towns: f64 = of(Market::Town).map(|t| t.people as f64).sum();
    let country: f64 = tally.towns.iter().map(|t| t.country as f64).sum();
    let mean = |of: &dyn Fn(&TownTally) -> Option<f64>| {
        let known: Vec<(f64, f64)> = tally.towns.iter().filter_map(|t| of(t).map(|km| (km, t.country as f64))).collect();
        known.iter().map(|k| k.0 * k.1).sum::<f64>() / known.iter().map(|k| k.1).sum::<f64>().max(1.0)
    };
    let d = world.today().date();
    println!("{}-{:02}-{:02}: {} towns, {} posts, {} villages; {:.0} people, {:.0}% of them in towns", d.year, d.month.0 + 1, d.day, of(Market::Town).count(), of(Market::Post).count(), tally.towns.iter().map(|t| t.villages).sum::<u32>(), people, 100.0 * in_towns / people.max(1.0) + 0.0);
    println!("  to market: {:.1} km with the bends of a road, {:.1} km by the ways there are", mean(&|t| Some(t.way_km)), mean(&|t| t.road_km));
    who_goes_further(world);
    let km2: f64 = tally.towns.iter().map(|t| t.km2).sum();
    let country_of = |what: Market| {
        let (n, km2, people) = of(what).fold((0.0f64, 0.0, 0.0), |s, t| (s.0 + 1.0, s.1 + t.km2, s.2 + (t.people + t.country) as f64));
        format!("{:.0} km2 and {:.0} people", km2 / n.max(1.0), people / n.max(1.0))
    };
    println!("  {km2:.0} km2 sell somewhere, {:.0} people to each; a town has {}, a post {}", people / km2.max(1.0), country_of(Market::Town), country_of(Market::Post));
    let said = |t: Option<&TownTally>| t.map_or("none".to_string(), |t| format!("{} with {} people", t.name, t.people));
    println!("  largest: {}; smallest: {}", said(of(Market::Town).next()), said(of(Market::Town).last()));
    if let Some(t) = tally.towns.first() { println!("  a full market keeps {:.0} hands", t.full_hands); }
    if let Some((mean, today)) = tally.cart_hours { println!("  carting: {mean:.2} hours of common work for a tonne and a kilometre in ordinary years, {today:.2} today"); }
    let [asked, pays, nobody, hands, coin, ready] = tally.wanted;
    println!("  a market would have paid in {asked} villages when they last asked, and would today in {pays} of them, of which {nobody} have nobody living near, {hands} too few hands for one and {coin} nobody with coin for a hall; in {ready} one is being got ready");
    let board = world.board();
    let out: Vec<_> = board.works.iter().filter(|(_, w)| w.state != board::WorksState::Gone && w.site.and_then(|s| world.land().sites.get(s)).is_some_and(|s| board.towns.get(w.town).is_some_and(|t| t.is_out(s.gate)))).collect();
    let digs = out.iter().filter(|w| w.1.lode.is_some()).count();
    let churches = world.land().sites.iter().filter(|(_, s)| s.gone.is_none() && matches!(s.what, land::SiteUse::Public(_)) && board.villages_alive().any(|(_, v)| v.at.far(s.gate) < 900.0)).count();
    let far = |town: TownId, site: Option<SiteId>| site.and_then(|s| world.land().sites.get(s)).is_some_and(|s| board.towns.get(town).is_some_and(|t| t.is_out(s.gate)));
    let plants: Vec<_> = board.projects.iter().filter(|(_, p)| matches!(p.what, board::ProjectWhat::Plant { .. }) && matches!(p.state, board::ProjectState::Waiting | board::ProjectState::Rising | board::ProjectState::Stopped) && p.site.is_some()).collect();
    let rising = plants.iter().filter(|(_, p)| far(p.town, p.site)).count();
    println!("  among the villages stand {} works that dig nothing, {digs} pits and {churches} churches; of {} plants with a gate that rise {rising} are out there", out.len() - digs, plants.len());
    println!("  a village has {:.0} people", country / tally.towns.iter().map(|t| t.villages).sum::<u32>().max(1) as f64);
    if !all { return; }
    for (_, p) in board.projects.iter().filter(|(_, p)| matches!((&p.what, p.for_whom), (board::ProjectWhat::Public { .. }, Party::Group(_)))) {
        println!("    a hall for a market, wanted since {}: {:?}, {:.0} in 100 done, {:.0} of {:.0} pounds spent, to be ready on {}", super::names::written(p.since), p.state, 100.0 * p.share_done, p.spent.to_f64(), p.bill.to_f64(), super::names::written(p.ready));
    }
    for (name, km, people, comes, [farm, others], lanes) in tally.villages.iter().take(12) { println!("    {name:<18} {km:>5.0} km to a market, {people:>5} people, {lanes} lanes; {comes:.0} would come; at its door {farm:.0} farmers, {others:.0} others"); }
    println!("\n  {:<18} {:<5} {:>7} {:>8} {:>8} {:>9} {:>7} {:>7} {:>7} {:>8} {:>8} {:>8} {:>8}  {}", "market", "kind", "people", "rooms", "country", "villages", "km2", "way km", "by road", "saves Mh", "keeps Mh", "GBP/t", "t round", "hands   dealers");
    let num = |x: Option<f64>, n: usize| x.map_or("-".to_string(), |x| format!("{x:.n$}"));
    let carters = &world.board().carters;
    for t in &tally.towns {
        // What a tonne costs out to the villages, and how many go there and back in a month. A
        // stroke where nobody carries, or not this week.
        let round = carters.get(t.id).filter(|c| c.purse.is_some());
        println!("  {:<18} {:<5} {:>7} {:>8.0} {:>8} {:>9} {:>7.0} {:>7.1} {:>7} {:>8} {:>8} {:>8} {:>8}  {}", t.name, if t.what == Market::Town { "town" } else { "post" }, t.people, t.rooms, t.country, t.villages, t.km2, t.way_km, num(t.road_km, 1), num(t.saves, 2), num(t.keep, 2), num(round.map(|c| c.tonne as f64), 3), num(round.map(|c| c.a_month as f64), 1), format!("{:>5.0} {:>6}  {}", t.keepers, t.dealers, fate(t)));
    }
    seldom(world);
}

/// How far it would be if everybody went to the nearest market, and to which towns those come who do not.
fn who_goes_further(world: &World) {
    let board = world.board();
    let (mut all, mut near_km, mut past, mut past_km) = (0.0, 0.0, 0.0, 0.0);
    let mut to: std::collections::BTreeMap<TownId, f64> = Default::default();
    for (id, l) in board.tracts.iter() {
        let (Some(market), Some(r)) = (l.market, board.reach.get(id)) else { continue };
        let Some((near, _)) = r.near else { continue };
        let heads = board.live.get(id).map_or(0.0, |l| (l[0] + l[1]) as f64);
        if heads <= 0.0 { continue; }
        (all, near_km) = (all + heads, near_km + heads * r.km as f64);
        if market != near {
            past += heads;
            past_km += heads * (board.towns[market].middle.far(board.towns[near].middle) / 1000.0);
            *to.entry(market).or_default() += heads;
        }
    }
    if all <= 0.0 { return; }
    let mut to: Vec<_> = to.into_iter().collect();
    to.sort_by(|a, b| b.1.total_cmp(&a.1));
    let list: Vec<String> = to.iter().take(5).map(|(t, n)| format!("{} {:.0}", board.towns[*t].name, n)).collect();
    println!("  the nearest market is {:.1} km away by the road; {:.0} in 100 go past it, to one that lies {:.0} km from it: {}", near_km / all, 100.0 * past / all, past_km / past.max(1.0), list.join(", "));
}

/// What is bought once a year or once in a life: how much of it each town sells, and where its people go for it.
fn seldom(world: &World) {
    let (board, facts) = (world.board(), world.facts());
    let lasts: Vec<_> = facts.goods.iter().filter(|(_, g)| !g.serves.is_empty() && g.lasts_years >= 1.0).map(|(id, _)| facts.ware(facts::Ware::Good(id))).collect();
    println!("\n  {:<18} {:>12} {:>14} {:>14}  their people go for it to", "what is seldom", "kinds sold", "pounds a month", "a head");
    for (id, t) in board.towns_alive() {
        let sold = lasts.iter().map(|w| &board.wares[(id, *w)]).filter(|l| l.sold.is_some());
        let (kinds, pounds) = sold.fold((0, 0.0), |(n, p), l| (n + 1, p + l.sold.to_f64() * l.going.or(l.price).map_or(0.0, |p| p.to_f64())));
        let to = board.living.get(id).and_then(|l| l.goes_to).map_or("nowhere".to_string(), |(to, share)| format!("{} from {:.1} homes in 100", board.towns[to].name, share * 100.0));
        println!("  {:<18} {kinds:>12} {pounds:>14.0} {:>14.4}  {to}", t.name, pounds / t.everybody().max(1) as f64);
    }
}
