//! Who goes hungry, how they live, and beside whose full barn. For finding out why people starve in a country
//! that has food.

use super::Command;
use super::args::Args;
use super::follow::called;
use super::names::written;
use super::run::begin;
use super::setup::{Setup, setup_help};
use base::*;
use board::{DIES_OF, LivesOn};
use facts::Ware;
use std::collections::BTreeMap;
use world::{Ear, World, kind};

pub(crate) const HUNGRY: Command = Command {
    name: "hungry",
    short: "who starves, how they live, and who has food in the same town",
    help: concat!(
        "
iso-run hungry: lives a region and says every so many days who has too little to eat, by how they live, by
town and by how thin they are; how many of them died; and in whose barns and larders the food lies. Food is
in million kilocalories (Mkcal); the least of a grown person is 0.71 a year, and `body` 1 is just that.

  iso-run hungry --quick --number 7 --cut 120,160 --before 0 --to 1752
  iso-run hungry --quick --number 7 --cut 120,160 --before 0 --to 1751 --every 91 --worst 5

  --to YEAR           lives until the end of the year before it (default 1752)
  --every N           days between two reports (default 30)
  --worst N           names the groups of which most have died of hunger since the last report
",
        setup_help!()
    ),
    run,
};

/// What stood in the markets of a town since the last report and went home unsold, in Mkcal, by pounds for one: up to
/// [`TIERS`], and above. And what those who starve there laid out.
#[derive(Clone, Default)]
struct Stalls { unsold: [f64; 5], sold: f64, on_food: f64, on_else: f64, got: f64, days: f64, else_on: BTreeMap<GoodId, f64> }
const TIERS: [f64; 4] = [2.0, 5.0, 10.0, 20.0];

#[derive(Clone, Default)]
struct Row { heads: f64, mouths: f64, dead: f64, hunger: f64, body: f64, thin: [f64; 2], had: f64, own: f64, there: f64, coin: f64, income: f64, bare: f64, hours: [f64; 4], ha: f64, poor: f64 }

impl Row {
    fn add(&mut self, o: &Row) {
        for (a, b) in [(&mut self.heads, o.heads), (&mut self.mouths, o.mouths), (&mut self.dead, o.dead), (&mut self.hunger, o.hunger), (&mut self.body, o.body), (&mut self.had, o.had), (&mut self.own, o.own), (&mut self.there, o.there), (&mut self.coin, o.coin), (&mut self.income, o.income), (&mut self.bare, o.bare), (&mut self.ha, o.ha), (&mut self.poor, o.poor)] { *a += b; }
        for (a, b) in self.thin.iter_mut().zip(o.thin) { *a += b; }
        for (a, b) in self.hours.iter_mut().zip(o.hours) { *a += b; }
    }
    fn say(&self, name: &str) {
        let (h, m) = (self.heads.max(1e-9), self.mouths.max(1e-9));
        println!(
            "      {name:<22} {:>8.0} {:>6.0} {:>6.0}  {:>5.2} {:>5.1} {:>5.1}  {:>6.2} {:>5.2} {:>6.1}  {:>6.2} {:>6.2} {:>6.2} {:>5.0}  {:>5.2} {:>5.2} {:>5.2} {:>5.2} {:>6.2}",
            self.heads, self.dead, self.hunger, self.body / h, self.thin[0] / h * 100.0, self.thin[1] / h * 100.0, self.had / m / 0.71, self.own / h, self.there / m / 0.71 * rate::WEEKS_IN_YEAR,
            self.coin / h, self.income / h, self.bare / h, self.poor / h * 100.0, self.hours[0] / h, self.hours[1] / h, self.hours[2] / h, self.hours[3] / h, self.ha / h,
        );
    }
}

const HEAD: &str = "                                heads   dead hunger   body  <.93  <.80  had/ls   own  weeks    coin income   bare poor%  hired  own  bench  idle   ha";

fn run(args: &mut Args) -> Result<(), String> {
    let setup = Setup::from(args)?;
    let (to, every, worst) = (args.number("to", 1752)?, args.number("every", 30)?.max(1), args.number("worst", 0)?);
    args.done()?;
    base::toll::open();
    let mut world = begin(&setup)?;
    let (mut dead, mut since): (BTreeMap<u32, (f64, f64)>, i32) = Default::default();
    let mut year = [0.0; DIES_OF.len()];
    let mut fresh = [0.0f64; 2];
    let mut stalls = [[0.0f64; 3]; 2];
    // Dead of hunger, by what was in the body: tenths of the least.
    let mut bodies = [0.0f64; 11];
    let mut markets: BTreeMap<TownId, Stalls> = BTreeMap::new();
    let mut thin: std::collections::BTreeSet<u32> = Default::default();
    let (on_table, at_home) = (world.food_in(), world.eaten_at_home());
    let mut parish: BTreeMap<TownId, [f64; 4]> = BTreeMap::new();
    while world.today() + 1 < Day::of(to, Month(0), 1) {
        // On the evening before, for whoever begins to listen forgets what was heard.
        if (world.today() + 1).0 % 7 == 0 || since == 0 {
            let groups: Vec<GroupId> = world.board().groups.iter().filter(|(_, g)| g.gone.is_none()).map(|(id, _)| id).collect();
            thin = groups.iter().filter(|g| world.thinks(Party::Group(**g)).iter().any(|t| t.0 == "body" && t.1 < 1.0)).map(|g| g.0).collect();
            let eaten: Vec<WareId> = setup.facts.goods.iter().filter(|(g, x)| on_table[g.index()] > 0.0 && at_home[g.index()] > 0.0 && x.lasts_years <= 0.0).map(|(g, _)| setup.facts.ware(Ware::Good(g))).collect();
            let booths = world.board().towns_alive().flat_map(|(t, _)| eaten.iter().map(move |w| (t, *w))).collect();
            world.listen(Some(Ear::new(groups.into_iter().map(Party::Group).collect(), booths)));
        }
        world.day(&[]).map_err(|why| super::run::why_stopped(&why, &setup, world.board()))?;
        for (what, of, list) in base::toll::take() {
            if what == "stalls" { let s = &mut stalls[usize::from(list[3] > 0.0)]; (s[0], s[1], s[2]) = (s[0] + list[0], s[1] + list[0] * list[1], s[2] + list[0] * list[2]); }
            if what == "fresh" { (fresh[0], fresh[1]) = (fresh[0] + list[0], fresh[1] + list[1]); }
            if what != "dead" { continue; }
            let e = dead.entry(of).or_default();
            *e = (e.0 + list[1..].iter().sum::<f64>(), e.1 + list[1 + 4]);
            for (y, n) in year.iter_mut().zip(&list[1..]) { *y += n; }
            bodies[((list[0] * 10.0) as usize).min(10)] += list[1 + 4];
        }
        let heard = world.heard();
        for (town, ware, a) in &heard.asks {
            let Ware::Good(g) = setup.facts.wares[*ware] else { continue };
            if at_home[g.index()] <= 0.0 || on_table[g.index()] <= 0.0 { continue; }
            let each = a.least.to_f64() / on_table[g.index()];
            markets.entry(*town).or_default().unsold[TIERS.iter().position(|t| each <= *t).unwrap_or(4)] += a.amount.to_f64() * on_table[g.index()];
        }
        for t in &heard.trades {
            let Ware::Good(g) = setup.facts.wares[t.ware] else { continue };
            let food = at_home[g.index()] > 0.0 && on_table[g.index()] > 0.0;
            let m = markets.entry(t.town).or_default();
            if food { m.sold += t.amount.to_f64() * on_table[g.index()]; }
            if let Party::Group(who) = t.buyer && thin.contains(&who.0) {
                if food { (m.on_food, m.got) = (m.on_food + t.coin.to_f64(), m.got + t.amount.to_f64() * on_table[g.index()]); } else { m.on_else += t.coin.to_f64(); *m.else_on.entry(g).or_default() += t.coin.to_f64(); }
            }
        }
        markets.values_mut().for_each(|m| m.days += 1.0);
        for (t, _) in world.board().towns_alive() {
            let Some(p) = world.board().councils.get(t).map(|c| c.poor) else { continue };
            let sum = parish.entry(t).or_default();
            for (a, b) in sum.iter_mut().zip([1.0, p.lacks as f64, p.fed as f64, p.gives.to_f64().0 / 7.0]) { *a += b; }
        }
        since += 1;
        if world.today().is_year_end() {
            println!("{}  the dead of the year: {}", written(world.today()), DIES_OF.iter().zip(year).map(|(w, n)| format!("{w} {n:.0}")).collect::<Vec<_>>().join(", "));
            println!("    of hunger by what was in the body, in tenths of the least from 0 up: {}", bodies.map(|n| format!("{n:.0}")).join(" "));
            (year, bodies) = Default::default();
        }
        if since < every { continue; }
        since = 0;
        println!("      milk, meat, fish and greens that people had bought: {:.0} Mkcal, of which {:.0} was more than they could eat that week and was thrown away", fresh[0], fresh[1]);
        let of = |s: [f64; 3]| format!("{:.0} (it means to come once in {:.1} weeks)", s[1] / s[0].max(1e-9) * 100.0, s[2] / s[0].max(1e-9));
        println!("      of 100 stalls with food that lasts somebody who starved stood at {}, and of 100 with fresh food at {}", of(stalls[0]), of(stalls[1]));
        (fresh, stalls) = ([0.0; 2], [[0.0; 3]; 2]);
        tell(&world, &setup, &std::mem::take(&mut dead), worst, &std::mem::take(&mut markets), &std::mem::take(&mut parish));
    }
    Ok(())
}

fn tell(world: &World, setup: &Setup, dead: &BTreeMap<u32, (f64, f64)>, worst: i32, markets: &BTreeMap<TownId, Stalls>, parish: &BTreeMap<TownId, [f64; 4]>) {
    let (board, facts, books) = (world.board(), &setup.facts, world.books());
    let (on_table, at_home) = (world.food_in(), world.eaten_at_home());
    let as_it_is = |g: GoodId| at_home[g.index()] > 0.0;
    let (mut by, mut towns, mut lots): (BTreeMap<String, Row>, BTreeMap<TownId, Row>, Vec<(f64, f64, Row)>) = Default::default();
    let mut all = Row::default();
    for (id, g) in board.groups.iter().filter(|(_, g)| g.gone.is_none()) {
        let heads = (g.women + g.men + g.children) as f64;
        if heads <= 0.0 { continue; }
        let t: BTreeMap<String, f64> = world.thinks(Party::Group(id)).into_iter().collect();
        let is = |n: &str| t.get(n).copied().unwrap_or(0.0);
        let homes = (g.women.max(g.men) as f64).max(1.0);
        let there: f64 = books.stores_of(Party::Group(id)).into_iter().flat_map(|s| books.store(s).goods.iter()).filter(|(g, _)| as_it_is(*g)).map(|(g, a)| on_table[g.index()] * a.to_f64()).sum();
        let (d, h) = dead.get(&id.0).copied().unwrap_or_default();
        let body = is("body");
        let row = Row {
            heads, mouths: is("mouths"), dead: d, hunger: h, body: body * heads, thin: [heads * f64::from(u8::from(body < 0.93)), heads * f64::from(u8::from(body < 0.8))],
            had: is("had.food"), own: is("own.food") * heads, there, coin: g.coin.to_f64(), income: is("income"), bare: is("bare") + is("rent"),
            hours: [is("hours.own") + is("hours.other"), is("own.hours"), is("bench.hours") / 6.0, is("own.idle")], ha: is("own.ha"), poor: is("poor") * heads,
        };
        let ha = is("own.ha") / homes;
        let trade = g.trade.map(|t| facts.trades[t].name.as_str());
        let name = match (g.lives_on, trade) {
            (LivesOn::Land, _) => format!("land, {}", if ha < 0.05 { "no ground" } else if ha < 1.0 { "under 1 ha" } else if ha < 3.0 { "1 to 3 ha" } else { "over 3 ha" }),
            (LivesOn::Shopwork, Some(t)) => t.to_string(),
            (l, _) => format!("{l:?}").to_lowercase(),
        };
        by.entry(name).or_default().add(&row);
        towns.entry(g.town).or_default().add(&row);
        all.add(&row);
        lots.push((body, h, row));
    }
    println!("{}  {:.0} people; {:.0} died, {:.0} of hunger", written(world.today()), all.heads, all.dead, all.hunger);
    println!("{HEAD}");
    let mut by: Vec<_> = by.into_iter().collect();
    by.sort_by(|a, b| b.1.heads.total_cmp(&a.1.heads));
    let mut rest = Row::default();
    for (n, (name, row)) in by.iter().enumerate() { if n < 18 { row.say(name) } else { rest.add(row) } }
    rest.say("the others");
    all.say("ALL");
    println!("      by how much is in the body, a tenth of all people in each line:");
    lots.sort_by(|a, b| a.0.total_cmp(&b.0));
    let (mut row, mut n, mut so_far) = (Row::default(), 1, 0.0);
    for (_, _, r) in &lots {
        row.add(r);
        so_far += r.heads;
        if so_far >= all.heads * n as f64 / 10.0 - 1.0 { row.say(&format!("tenth {n}")); row = Row::default(); n = (so_far / all.heads * 10.0) as i32 + 1; }
    }
    // Town by town, and whose barns are full there.
    let mut barns: BTreeMap<(TownId, &'static str), [f64; 2]> = BTreeMap::new();
    for (_, s) in books.stores() {
        for (g, a) in &s.goods { barns.entry((s.town, kind(s.owner))).or_default()[usize::from(!as_it_is(*g))] += on_table[g.index()] * a.to_f64(); }
    }
    println!("      in store, weeks of the least of the whole town, as it is (and what has first to be pressed, killed or boiled); what a year of the least costs a grown person");
    for (id, row) in &towns {
        row.say(&board.towns[*id].name);
        let week = row.mouths * 0.71 / rate::WEEKS_IN_YEAR;
        let whose = barns.iter().filter(|b| b.0.0 == *id).map(|((_, who), [a, b])| format!("{who} {:.1} ({:.1})", a / week, b / week)).collect::<Vec<_>>().join(", ");
        // The cheapest things there, by what fills.
        let mut dear: Vec<(f64, &str, f64)> = facts.goods.iter().filter(|(g, _)| as_it_is(*g)).filter_map(|(g, good)| {
            let l = &board.wares[(*id, facts.ware(Ware::Good(g)))];
            Some((l.price.or(l.next)?.to_f64() / on_table[g.index()].max(1e-9), good.name.as_str(), l.sold.to_f64().0 * on_table[g.index()] / week * rate::WEEK / rate::MONTH))
        }).filter(|x| x.0.is_finite()).collect();
        dear.sort_by(|a, b| a.0.total_cmp(&b.0));
        if let Some(m) = markets.get(id) {
            let per = 7.0 / m.days.max(1.0) / week;
            let mut on: Vec<_> = m.else_on.iter().collect();
            on.sort_by(|a, b| b.1.total_cmp(a.1));
            println!("          in weeks of the least of the town, a week: sold {:.2}; offered at up to 2, 5, 10, 20 pounds a Mkcal and above: {}. Those who starve laid out {:.0} pounds on {:.0} Mkcal and {:.0} on other things ({})", m.sold * per, m.unsold.map(|x| format!("{:.2}", x * per)).join(" "), m.on_food, m.got, m.on_else, on.iter().take(5).map(|(g, x)| format!("{} {x:.0}", facts.goods[**g].name)).collect::<Vec<_>>().join(", "));
        }
        if let Some([days, lacks, fed, gave]) = parish.get(id) {
            println!("          the overseers found {:.0} without bread and fed {:.0}, on the mean of the time, for {:.3} pounds a head of the town and year; the rate is {:.1} in 100", lacks / days, fed / days, gave / days * rate::YEAR / row.heads.max(1.0), board.councils[*id].poor.rate * 100.0);
        }
        println!("          {whose}\n          pounds a Mkcal (weeks of all food sold in a week): {}", dear.iter().filter(|d| d.2 > 0.001).take(16).map(|d| format!("{} {:.2} ({:.2})", d.1, d.0, d.2)).collect::<Vec<_>>().join(", "));
    }
    if worst > 0 {
        let mut list: Vec<_> = dead.iter().collect();
        list.sort_by(|a, b| b.1.1.total_cmp(&a.1.1));
        for (id, (d, h)) in list.into_iter().take(worst as usize) {
            let id = GroupId(*id);
            println!("      {} of {}: {d:.0} died, {h:.0} of hunger", called(world, setup, Party::Group(id)), board.groups.get(id).map_or("?", |g| board.towns[g.town].name.as_str()));
        }
    }
}
