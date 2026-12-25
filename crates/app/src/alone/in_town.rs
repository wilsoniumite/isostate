//! Who lives in the streets of the towns and who on their land, month by month, and what has changed since the last
//! count: people who came or went, streets that were let to others, and rooms that were taken elsewhere.

use super::Command;
use super::names::{self, written};
use super::run;
use super::setup::{Setup, setup_help};
use base::*;
use board::{LIVINGS, LivesOn};
use books::{Leased, Terms};
use std::collections::BTreeMap;
use world::World;

pub(crate) const STREETS: Command = Command {
    name: "streets",
    short: "who lives in the streets of the towns and who on their land, month by month, and why that changes",
    help: concat!(
        "
iso-run streets: lives a region and says at the end of every month how many people live in the streets of its
towns, by what they live on, and what the change since the last count comes from. Somebody is in town who has a
room in one of its own streets. So the number changes when people come or go, when a room of the streets is let to
somebody else, and when those who have one there take another in a village.

  iso-run streets --quick --number 7 --cut 120,160 --before 0 --to 1751
  iso-run streets --quick --number 5 --cut 120,160 --before 0 --to 1757 --every 6 --towns

  --to DAY            stops before it (default 1751-01)
  --every N           months from one count to the next (default 1). The first are after a day and a week
  --towns             a line for every town
  --makes N           at the end, for every town the N goods into which most hours go, those that are worth most of
                      what is made, and those of which most leaves for other towns beyond what comes from them
  --trades N          the N trades by which most people in the streets live, and those from which most are missing
",
        setup_help!()
    ),
    run: |args| {
        let setup = Setup::from(args)?;
        let to = args.text("to")?.map(|t| names::day(&t)).transpose()?.unwrap_or(Day::of(calendar::FIRST_YEAR + 1, Month(0), 1));
        let every: u32 = args.number("every", 1)?;
        let towns = args.flag("towns");
        let trades: usize = args.number("trades", 0)?;
        let makes: usize = args.number("makes", 0)?;
        args.done()?;
        let mut world = run::begin(&setup)?;
        let begun = world.today();
        let since = (begun + 1).year();
        let first = Count::of(&world, since);
        let mut last: Option<Count> = None;
        let mut turns = Turns::default();
        let mut months = 0;
        while world.today() + 1 < to {
            world.day(&[]).map_err(|why| run::why_stopped(&why, &setup, world.board()))?;
            turns.day(&world);
            let days = world.today() - begun;
            let month = world.today().is_month_end();
            months += month as u32;
            if !(days == 1 || days == 8 || (month && months % every == 0)) { continue; }
            let now = Count::of(&world, since);
            now.tell(&world, last.as_ref(), &turns, towns);
            turns.told = turns.days.len();
            if trades > 0 { now.trades(&world, &first, trades); }
            last = Some(now);
        }
        if makes > 0 { made(&world, makes); }
        Ok(())
    },
};

/// Came, left, by road, home again, took ship, born, died: of every town since the first day, day by day. The board has
/// them for the last year, so what there was before that is what stood here a year ago.
#[derive(Default)]
struct Turns { days: Vec<BTreeMap<TownId, [f64; 7]>>, told: usize }

impl Turns {
    fn day(&mut self, world: &World) {
        const YEAR: usize = calendar::DAYS_IN_YEAR as usize;
        let n = self.days.len() + 1;
        let mut now = BTreeMap::new();
        for (t, _) in world.board().towns_alive() {
            let Some(l) = world.board().living.get(t) else { continue };
            let y = l.in_a_year;
            let before = n.checked_sub(YEAR + 1).and_then(|n| self.days[n].get(&t).copied()).unwrap_or_default();
            let part = (n.min(YEAR) as f64 / YEAR as f64).max(7.0 / YEAR as f64);
            now.insert(t, std::array::from_fn(|k| before[k] + y[[2, 3, 7, 6, 5, 0, 1][k]] as f64 * part));
        }
        self.days.push(now);
    }
    /// Since it was last asked.
    fn since(&self, of: Option<TownId>) -> [f64; 7] {
        let sum = |n: usize| {
            let mut a = [0.0; 7];
            if n == 0 { return a; }
            for (_, x) in self.days[n - 1].iter().filter(|x| of.is_none_or(|t| t == *x.0)) { for (a, x) in a.iter_mut().zip(x) { *a += x; } }
            a
        };
        let (now, then) = (sum(self.days.len()), sum(self.told));
        std::array::from_fn(|k| (now[k] - then[k]).max(0.0))
    }
}

/// One group: where it lives.
#[derive(Clone, Copy, Default)]
struct Lives { town: Option<TownId>, lives: LivesOn, trade: Option<TradeId>, heads: f64, roofless: f64, street: f64, lane: f64, farm: f64, spare: f64, serves: f64, with: f64, at: [f64; 2] }

impl Lives {
    fn rooms(&self) -> f64 { self.street + self.lane + self.farm }
    /// Those who sleep in rooms of their group, and those who live in where they serve, by where these houses are.
    fn sleeps(&self) -> f64 { (self.heads * (1.0 - self.serves) - self.roofless).max(0.0) }
    fn inside(&self) -> f64 { self.heads * self.serves * self.with + if self.rooms() > 0.0 { self.sleeps() * self.street / self.rooms() } else { 0.0 } }
}

struct Count {
    groups: BTreeMap<GroupId, Lives>,
    /// Rooms of its own streets that are let to somebody who is no family, by town: shops.
    shops: BTreeMap<TownId, f64>,
    /// Hours a day for which somebody is hired, by the town he lives in and by who hires him: where his work is, in the town, on its
    /// land, or in another town.
    work: BTreeMap<(TownId, &'static str), [f64; 3]>,
    /// Pounds a month and rooms, of streets and of lanes.
    rents: [[f64; 2]; 2],
    /// The year in which the game began.
    since: i32,
}

impl Count {
    fn of(world: &World, since: i32) -> Count {
        let (board, land, books, facts) = (world.board(), world.land(), world.books(), world.facts());
        let mut groups: BTreeMap<GroupId, Lives> = board
            .groups_alive()
            .map(|(id, g)| (id, Lives { town: Some(g.town), lives: g.lives_on, trade: g.trade, heads: (g.women + g.men + g.children) as f64, roofless: g.roofless as f64, farm: g.farm_rooms as f64, spare: g.spare_hours as f64, serves: g.serves as f64, at: g.works_at.map(|n| n as f64), ..Lives::default() }))
            .collect();
        let is_lane = |s: StreetId| board.lane_of.get(s).copied().flatten().is_some();
        let (mut shops, mut rents) = (BTreeMap::new(), [[0.0; 2]; 2]);
        let mut work: BTreeMap<(TownId, &'static str), [f64; 3]> = BTreeMap::new();
        for (_, d) in books.deals() {
            if let (Terms::Job { hours_a_day, .. }, Party::Group(g)) = (&d.terms, d.to) {
                let (Some(l), Some(p)) = (board.groups.get(g), books.get_purse(d.from_purse)) else { continue };
                let by = match d.from {
                    Party::Farms(_) => "farms",
                    Party::Group(_) => "households",
                    Party::Works(w) => if board.works.get(w).is_some_and(|w| w.site.is_some()) { "works with a gate" } else { "small works" },
                    Party::Merchant(_) => "merchants",
                    Party::Project(_) => "building",
                    Party::Council(_) | Party::State => "council and state",
                    _ => "others",
                };
                let row = work.entry((l.town, by)).or_default();
                let out = board.out_there(d.from, land);
                let n = hours_a_day.to_f64();
                if p.home != l.town { row[2] += n } else { *row = [row[0] + n * (1.0 - out), row[1] + n * out, row[2]]; }
                continue;
            }
            let Terms::Lease { what: Leased::Rooms { street, rooms }, a_month } = d.terms else { continue };
            let Some(s) = land.streets.get(street) else { continue };
            let lane = is_lane(street);
            let n = rooms as f64;
            match d.from {
                Party::Group(g) => {
                    let Some(l) = groups.get_mut(&g) else { continue };
                    if lane { l.lane += n } else { l.street += n }
                    let r = &mut rents[lane as usize];
                    *r = [r[0] + a_month.to_f64(), r[1] + n];
                }
                _ if !lane => *shops.entry(s.town).or_insert(0.0) += n,
                _ => {}
            }
        }
        for (id, s) in land.streets.iter().filter(|(_, s)| s.gone.is_none()) {
            for h in s.houses.iter().filter(|h| h.own > 0) {
                let Party::Group(g) = h.owner else { continue };
                let Some(l) = groups.get_mut(&g) else { continue };
                let n = cost::rooms_in(facts, h.build, h.storeys) * h.own as f64;
                if is_lane(id) { l.lane += n } else { l.street += n }
            }
        }
        let houses: BTreeMap<GroupId, f64> = groups.iter().map(|(g, l)| (*g, if l.rooms() > 0.0 { l.street / l.rooms() } else { 0.0 })).collect();
        for (id, l) in groups.iter_mut().filter(|(_, l)| l.serves > 0.0) {
            let (mut hours, mut inside) = (0.0, 0.0);
            for d in books.is_owed(Party::Group(*id)).into_iter().map(|d| books.deal(d)) {
                let (Party::Group(of), Terms::Job { hours_a_day, .. }) = (d.from, &d.terms) else { continue };
                (hours, inside) = (hours + hours_a_day.to_f64(), inside + hours_a_day.to_f64() * houses.get(&of).copied().unwrap_or(0.0));
            }
            if hours > 0.0 { l.with = inside / hours; }
        }
        Count { groups, shops, work, rents, since }
    }

    fn sum(&self, of: impl Fn(&Lives) -> bool, what: impl Fn(&Lives) -> f64) -> f64 { self.groups.values().filter(|l| of(l)).map(what).sum() }

    fn tell(&self, world: &World, last: Option<&Count>, turns: &Turns, towns: bool) {
        let board = world.board();
        let ours = |t: Option<TownId>| move |l: &Lives| t.is_none() || l.town == t;
        let line = |name: &str, t: Option<TownId>| {
            let is = ours(t);
            let (all, inside, street) = (self.sum(is, |l| l.heads), self.sum(is, Lives::inside), self.sum(is, |l| l.street));
            let counted: f64 = board.towns_alive().filter(|x| t.is_none_or(|t| t == x.0)).map(|x| x.1.people as f64).sum();
            let (rooms, empty) = streets(world, t);
            let turn = turns.since(t);
            let mut out = format!("{name:<16} {all:>8.0} {inside:>8.0} {:>5.1} {counted:>8.0} | {rooms:>7.0} {empty:>6.0} {:>5.2} {:>5.2} {:>6.0}", 100.0 * inside / all.max(1.0), inside / street.max(1.0), (all - inside) / self.sum(is, |l| l.lane + l.farm).max(1.0), self.shops.iter().filter(|x| t.is_none_or(|t| t == *x.0)).map(|x| x.1).sum::<f64>());
            // What the change comes from: first the heads, then the rooms in the streets, then those elsewhere.
            if let Some(last) = last {
                let ids: std::collections::BTreeSet<GroupId> = self.groups.keys().chain(last.groups.keys()).copied().collect();
                let mut by = [0.0f64; 3];
                for id in ids {
                    let (a, b) = (last.groups.get(&id).copied(), self.groups.get(&id).copied());
                    let town = b.or(a).and_then(|l| l.town);
                    if t.is_some() && town != t { continue; }
                    let (a, b) = (a.unwrap_or_default(), b.unwrap_or_default());
                    let share = |s: f64, o: f64| if s + o > 0.0 { s / (s + o) } else { 0.0 };
                    let (had, has) = (a.sleeps(), b.sleeps());
                    let (oa, ob) = (a.lane + a.farm, b.lane + b.farm);
                    let (one, two, three, four) = (had * share(a.street, oa), has * share(a.street, oa), has * share(b.street, oa), has * share(b.street, ob));
                    by[0] += two - one;
                    by[1] += three - two;
                    by[2] += four - three;
                }
                out += &format!(" | {:>7.0} {:>7.0} {:>7.0}", by[0], by[1], by[2]);
            } else { out += &format!(" | {:>7} {:>7} {:>7}", "", "", ""); }
            out += &format!(" | {:>6.0} {:>6.0} {:>5.0} {:>5.0} {:>5.0} {:>5.0} {:>5.0}", turn[0], turn[1], turn[2], turn[3], turn[4], turn[5], turn[6]);
            println!("{out}");
        };
        println!("\n{}", written(world.today()));
        println!("{:<16} {:>8} {:>8} {:>5} {:>8} | {:>7} {:>6} {:>5} {:>5} {:>6} | {:>7} {:>7} {:>7} | {:>6} {:>6} {:>5} {:>5} {:>5} {:>5} {:>5}", "", "people", "inside", "in100", "counted", "rooms", "empty", "each", "out", "shops", "heads", "streets", "land", "came", "left", "road", "home", "ship", "born", "died");
        line("all", None);
        if towns { for (id, t) in board.towns_alive() { line(&t.name, Some(id)); } }
        let rent = |n: usize| self.rents[n][0] / self.rents[n][1].max(1.0);
        println!("  rent of a room for a month {:.3} in the streets, {:.3} in the lanes", rent(0), rent(1));
        let (mut new, mut rising) = ([0.0f64; 2], [0.0f64; 2]);
        for (id, x) in world.land().streets.iter().filter(|(_, x)| x.gone.is_none()) {
            let lane = board.lane_of.get(id).copied().flatten().is_some() as usize;
            for h in x.houses.iter().filter(|h| h.built >= self.since) { new[lane] += cost::rooms_in(world.facts(), h.build, h.storeys) * h.count as f64; }
        }
        for (_, p) in board.projects_alive().filter(|(_, p)| !p.is_over()) {
            let board::ProjectWhat::Homes { build, street, count, storeys, .. } = p.what else { continue };
            rising[street.and_then(|s| board.lane_of.get(s).copied().flatten()).is_some() as usize] += cost::rooms_in(world.facts(), build, storeys) * count as f64;
        }
        println!("  rooms in houses of this game: {:.0} in the streets and {:.0} in the lanes; rising or waiting: {:.0} and {:.0}", new[0], new[1], rising[0], rising[1]);
        let year = |t: Option<TownId>| board.towns_alive().filter(|x| t.is_none_or(|t| t == x.0)).filter_map(|x| Some((board.living.get(x.0)?.in_streets, x.1.people as f64))).fold([0.0; 3], |s, (n, p)| [s[0] + n[0] as f64, s[1] + n[1] as f64, s[2] + p]);
        let say = |[born, died, people]: [f64; 3]| format!("{:.0} born and {:.0} dead", 1000.0 * born / people.max(1.0), 1000.0 * died / people.max(1.0));
        let whole = board.towns_alive().filter_map(|x| Some((board.living.get(x.0)?.in_a_year, x.1.everybody() as f64))).fold([0.0; 3], |s, (n, p)| [s[0] + n[0] as f64, s[1] + n[1] as f64, s[2] + p]);
        let mine = year(None);
        println!("  of a thousand in the streets in a year {}; out on the land {}", say(mine), say([whole[0] - mine[0], whole[1] - mine[1], whole[2] - mine[2]]));
        if towns { println!("    {}", board.towns_alive().map(|(id, t)| format!("{}: {}", t.name, say(year(Some(id))))).collect::<Vec<_>>().join("; ")); }
        println!("  {:<9} {:>8} {:>8} {:>6} {:>7} {:>7} {:>8} {:>8} {:>8}", "lives by", "people", "inside", "in100", "rooms", "street", "lane", "farm", "idle h");
        for k in LIVINGS {
            let is = |l: &Lives| l.lives == k;
            let all = self.sum(is, |l| l.heads);
            if all <= 0.0 { continue; }
            let inside = self.sum(is, Lives::inside);
            let each = |f: &dyn Fn(&Lives) -> f64| self.sum(is, f) / all;
            println!("  {:<9} {all:>8.0} {inside:>8.0} {:>6.1} {:>7.2} {:>7.2} {:>8.2} {:>8.2} {:>8.2}", format!("{k:?}"), 100.0 * inside / all, each(&Lives::rooms), each(&|l| l.street), each(&|l| l.lane), each(&|l| l.farm), each(&|l| l.spare));
        }
        let mut by: BTreeMap<&str, [f64; 3]> = BTreeMap::new();
        for ((_, who), h) in &self.work { let x = by.entry(who).or_default(); for (x, h) in x.iter_mut().zip(h) { *x += h; } }
        println!("  hired, hours a day:  {:>10} {:>10} {:>10}", "in town", "outside", "elsewhere");
        for (who, h) in &by { println!("    {who:<18} {:>10.0} {:>10.0} {:>10.0}", h[0], h[1], h[2]); }
    }

    /// The trades by which most of the people in the streets live, and those that have lost most of them since the first count.
    fn trades(&self, world: &World, first: &Count, n: usize) {
        let facts = world.facts();
        let by = |c: &Count| {
            let mut of: BTreeMap<(LivesOn, Option<TradeId>), [f64; 6]> = BTreeMap::new();
            for l in c.groups.values() { let x = of.entry((l.lives, l.trade)).or_default(); for (x, n) in x.iter_mut().zip([l.inside(), l.heads, l.heads * l.at[0], l.heads * l.at[1], l.street, l.lane + l.farm]) { *x += n; } }
            of
        };
        let (was, is) = (by(first), by(self));
        let said = |k: &(LivesOn, Option<TradeId>)| k.1.map_or(format!("{:?}", k.0), |t| facts.trades[t].name.clone());
        let mut list: Vec<_> = is.iter().map(|(k, x)| (*k, *x, was.get(k).copied().unwrap_or_default())).chain(was.iter().filter(|(k, _)| !is.contains_key(k)).map(|(k, x)| (*k, [0.0; 6], *x))).collect();
        let tell = |x: &((LivesOn, Option<TradeId>), [f64; 6], [f64; 6])| println!("      {:<28} {:>7.0} in the streets of {:>7.0}, {:>3.0} in 100 work there and {:>3.0} out on the land, {:.2} rooms a head in the streets and {:.2} elsewhere; on the first evening {:>7.0} of {:>7.0}", said(&x.0), x.1[0], x.1[1], 100.0 * x.1[2] / x.1[1].max(1.0), 100.0 * x.1[3] / x.1[1].max(1.0), x.1[4] / x.1[1].max(1.0), x.1[5] / x.1[1].max(1.0), x.2[0], x.2[1]);
        list.sort_by(|a, b| b.1[0].total_cmp(&a.1[0]).then(a.0.cmp(&b.0)));
        println!("    most in the streets");
        list.iter().take(n).for_each(tell);
        list.sort_by(|a, b| (a.1[0] - a.2[0]).total_cmp(&(b.1[0] - b.2[0])).then(a.0.cmp(&b.0)));
        println!("    fewer than on the first evening");
        list.iter().take(n).for_each(tell);
    }
}

/// Rooms in the streets of the towns or of one, and those in which nobody lives.
fn streets(world: &World, of: Option<TownId>) -> (f64, f64) {
    let (board, facts) = (world.board(), world.facts());
    let mut sum = (0.0, 0.0);
    for (id, s) in world.land().streets.iter().filter(|(_, s)| s.gone.is_none() && of.is_none_or(|t| s.town == t)) {
        if board.lane_of.get(id).copied().flatten().is_some() { continue; }
        for h in &s.houses {
            let each = cost::rooms_in(facts, h.build, h.storeys);
            sum = (sum.0 + each * h.count as f64, sum.1 + each * h.empty as f64);
        }
    }
    sum
}

/// What the people of each town do, by the hours, by what it is worth, and by what they live on: what leaves the town beyond
/// what comes.
fn made(world: &World, n: usize) {
    let (board, facts) = (world.board(), world.facts());
    let mut hours: BTreeMap<(TownId, GoodId), f64> = BTreeMap::new();
    for s in world.seats() { if let Some(g) = s.makes { *hours.entry((s.town, g)).or_default() += s.worked / 7.0; } }
    for (_, w) in board.works.iter().filter(|(_, w)| w.hands > 0.0) {
        if let Some(o) = w.makes.first() { *hours.entry((w.town, facts.recipes[o.recipe].main())).or_default() += w.hands as f64 * w.busy as f64 * 9.0; }
    }
    println!("\n  What they do: hours a day; pounds a month that it is worth; pounds a month that leave beyond what comes");
    for (id, t) in board.towns_alive() {
        let line = |g: GoodId| &board.wares[(id, facts.find.good_ware[g])];
        let price = |g: GoodId| line(g).going.or(line(g).price).map_or(0.0, |p| p.to_f64());
        let best = |of: &dyn Fn(GoodId) -> f64| {
            let mut all: Vec<(f64, GoodId)> = facts.goods.ids().map(|g| (of(g), g)).filter(|x| x.0 > 0.5).collect();
            all.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
            all.into_iter().take(n).map(|(v, g)| format!("{} {v:.0}", facts.goods[g].name)).collect::<Vec<_>>().join(", ")
        };
        println!("  {:<16} hours: {}", t.name, best(&|g| hours.get(&(id, g)).copied().unwrap_or(0.0)));
        println!("  {:<16} worth: {}", "", best(&|g| line(g).made.to_f64() * price(g)));
        let value = |t: TownId, g: GoodId| { let l = &board.wares[(t, facts.find.good_ware[g])]; l.made.to_f64() * l.going.or(l.price).map_or(0.0, |p| p.to_f64()) };
        let whole = |g: GoodId| board.towns_alive().map(|(t, _)| value(t, g)).sum::<f64>();
        let trade = |g: GoodId| facts.goods[g].weight_t > 0.0 && facts.find.made_by[g].iter().any(|r| facts.recipes[*r].main() == g);
        let part = facts.goods.ids().filter(|g| trade(*g)).map(|g| value(id, g)).sum::<f64>() / facts.goods.ids().filter(|g| trade(*g)).map(whole).sum::<f64>().max(1e-9);
        println!("  {:<16} known for: {}", "", best(&|g| if trade(g) { value(id, g) - whole(g) * part } else { 0.0 }));
        println!("  {:<16} sends: {}", "", best(&|g| (line(g).went - line(g).came).to_f64() * price(g)));
    }
}
