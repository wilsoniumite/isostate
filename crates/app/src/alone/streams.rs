//! The plan of the first day beside what is lived, stream by stream (`iso-run morning --streams`).
//!
//! The plan says who uses how much of each good, who makes it, and where the hours of all hands go. Here
//! the same is added up of what is really done, so it can be seen who did not buy, make or hire what
//! the plan had, and what he did instead. Two tables for each stretch of days: the hours of a head,
//! and the goods by who uses them.

use super::setup::Setup;
use base::*;
use board::{LivesOn, TownYear, WorkPlace};
use facts::Ware;
use std::collections::BTreeMap;
use world::World;


/// Who makes or uses something, as the plan tells them apart.
const HOMES: usize = 0;
const BENCHES: usize = 1;
const WORKS: usize = 2;
const FARMS: usize = 3;
const OTHERS: usize = 4;
const MANY: usize = 5;
const WHO: [&str; MANY] = ["homes", "benches", "works", "farms", "others"];

/// Listens to nobody in particular, so that what everybody makes and uses is added up.
pub(super) fn begin(world: &mut World) { world.listen(Some(world::Ear::default())); }

/// What has been added up since it was last told, by good and by whom: made and used a year.
struct Flows { made: Vec<[f64; MANY]>, used: Vec<[f64; MANY]>, spoiled: Vec<f64> }

fn lived(world: &mut World, facts: &facts::Catalogue, days: f64) -> Flows {
    let goods = facts.goods.len();
    let mut out = Flows { made: vec![[0.0; MANY]; goods], used: vec![[0.0; MANY]; goods], spoiled: vec![0.0; goods] };
    for ((who, why, good), n) in world.sums() {
        let g = good.index();
        let a_year = n * rate::YEAR / days;
        if why == "spoiled" { out.spoiled[g] -= a_year; continue; }
        let at = match who { "people" if why.to_lowercase().starts_with("made") => BENCHES, "people" => HOMES, "works" | "firms" => WORKS, "farms" => FARMS, _ => OTHERS };
        if a_year > 0.0 { out.made[g][at] += a_year } else { out.used[g][at] -= a_year }
    }
    // A dinner at an inn and an hour of a nurse are gone when they are made, and whoever paid for them had them.
    for (g, _) in facts.goods.iter().filter(|(_, good)| good.spoils_a_day > 0.5) {
        out.used[g.index()][HOMES] += out.made[g.index()].iter().sum::<f64>();
        out.spoiled[g.index()] = 0.0;
    }
    out
}

/// The same of the plan. What the plan does not say of whom it is, the farms, the menders and the carts have.
fn planned(years: &[TownYear], heads: &[f64], facts: &facts::Catalogue) -> Flows {
    let goods = facts.goods.len();
    let mut out = Flows { made: vec![[0.0; MANY]; goods], used: vec![[0.0; MANY]; goods], spoiled: vec![0.0; goods] };
    let (mut uses, mut makes) = (vec![0.0f64; goods], vec![0.0f64; goods]);
    for (y, heads) in years.iter().zip(heads) {
        for (g, n) in &y.uses { uses[g.index()] += n.0; }
        for (g, n) in &y.makes { makes[g.index()] += n.0; }
        for f in &y.folk { for (g, n) in &f.uses { out.used[g.index()][HOMES] += n.0 * f.share * heads; } }
        for w in &y.work {
            let at = match w.place { WorkPlace::Home => BENCHES, WorkPlace::Yard { .. } => FARMS, _ => WORKS };
            for (g, n) in &w.takes { out.used[g.index()][at] += n * w.runs.0; }
            for (g, n) in &facts.recipes[w.recipe].makes { out.made[g.index()][at] += n * w.runs.0; }
        }
    }
    for g in 0..goods {
        out.used[g][FARMS] += (uses[g] - out.used[g].iter().sum::<f64>()).max(0.0);
        out.made[g][FARMS] += (makes[g] - out.made[g].iter().sum::<f64>()).max(0.0);
    }
    out
}

/// So many days have passed since the last time.
pub(super) fn tell(world: &mut World, setup: &Setup, first: &[Vec<f64>], days: f64, all: bool) {
    let facts = &setup.facts;
    let lived = lived(world, facts, days);
    let heads: Vec<f64> = world.board().towns.iter().map(|(_, t)| f64::from(t.everybody())).collect();
    let plan = planned(world.planned(), &heads, facts);

    let mean = |g: usize| { let ware = facts.ware(Ware::Good(GoodId::new(g))).index(); first.iter().map(|t| t[ware]).sum::<f64>() / first.len().max(1) as f64 };
    let now = |g: usize| {
        let ware = facts.ware(Ware::Good(GoodId::new(g)));
        let list: Vec<f64> = world.board().towns_alive().filter_map(|(t, _)| world.board().wares[(t, ware)].going).map(Price::to_f64).collect();
        if list.is_empty() { 0.0 } else { list.iter().sum::<f64>() / list.len() as f64 }
    };
    let sum = |row: &[f64; MANY]| row.iter().sum::<f64>();
    let mut rows: Vec<(f64, usize)> = (0..facts.goods.len()).map(|g| (mean(g) * f64::max(sum(&plan.used[g]), sum(&lived.used[g]).min(3.0 * sum(&plan.used[g]))), g)).filter(|r| r.0 > 0.0).collect();
    rows.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    let people: f64 = heads.iter().sum::<f64>().max(1.0);
    println!("  the streams of the last {days:.0} days beside the plan; pounds a head and year at the first prices, plan>lived; and how many times its first price a thing fetches");
    println!("    {:<18}{:>7} |{:>15}{:>15}{:>15}{:>15}{:>15} |{:>15}{:>15}{:>15}{:>15}{:>15} | spoiled", "", "price x", "used homes", "benches", "works", "farms", "others", "made homes", "benches", "works", "farms", "others");
    let mut lost = [0.0f64; MANY];
    let mut whole = 0.0;
    for (_, g) in &rows {
        for (k, l) in lost.iter_mut().enumerate() { *l += mean(*g) * (plan.used[*g][k] - lived.used[*g][k]).max(0.0) / people; }
        whole += mean(*g) * sum(&plan.used[*g]) / people;
    }
    for (_, g) in rows.iter().take(if all { usize::MAX } else { 45 }) {
        let p = mean(*g) / people;
        let one = |a: &[f64; MANY], b: &[f64; MANY]| (0..MANY).map(|k| if a[k] * p < 5e-4 && b[k] * p < 5e-4 { format!("{:>15}", "-") } else { format!("{:>15}", format!("{:.3}>{:.3}", a[k] * p, b[k] * p)) }).collect::<String>();
        println!("    {:<18}{:>7.2} |{} |{} | {:.3}", facts.goods[GoodId::new(*g)].name, now(*g) / mean(*g).max(1e-12), one(&plan.used[*g], &lived.used[*g]), one(&plan.made[*g], &lived.made[*g]), lived.spoiled[*g] * p);
    }
    // What homes have of each want, whichever good it comes from.
    let had: Vec<String> = facts.wants.iter().filter_map(|(w, want)| {
        let sum = |used: &[[f64; MANY]]| facts.goods.iter().filter(|(_, g)| g.lasts_years <= 0.0).map(|(id, g)| g.serves.iter().find(|s| s.0 == w).map_or(0.0, |s| s.1 * used[id.index()][HOMES])).sum::<f64>() / people;
        let (p, l) = (sum(&plan.used), sum(&lived.used));
        (p > 0.0).then(|| format!("{} {p:.3}>{l:.3}", want.name))
    }).collect();
    println!("    what homes use up, by want, a head and year: {}", had.join("; "));
    println!("    of {whole:.2} pounds that the plan uses {} are not used", WHO.iter().zip(lost).map(|(w, l)| format!("{l:.2} by {w}")).collect::<Vec<_>>().join(", "));
}

pub(super) fn of_hands(world: &World) {
    let heads: Vec<f64> = world.board().towns.iter().map(|(_, t)| f64::from(t.everybody())).collect();
    hands(world, &heads);
}

/// What goes from town to town, in pounds a head and year at the first prices of the town that it comes to: in the plan, and
/// in the last month as the merchants' books have it.
pub(super) fn between(world: &World, setup: &Setup, first: &[Vec<f64>]) {
    let facts = &setup.facts;
    let heads: f64 = world.board().towns.iter().map(|(_, t)| f64::from(t.everybody())).sum();
    let price = |t: usize, g: GoodId| first.get(t).map_or(0.0, |p| p[facts.ware(Ware::Good(g)).index()]);
    let mut rows: BTreeMap<GoodId, [f64; 2]> = BTreeMap::new();
    for (t, y) in world.planned().iter().enumerate() {
        for (g, _, much) in &y.comes { rows.entry(*g).or_default()[0] += much.0 * price(t, *g) / heads; }
    }
    for f in &world.board().flows { rows.entry(f.good).or_default()[1] += f.a_month.to_f64().0 * 12.0 * price(f.to.index(), f.good) / heads; }
    let mut rows: Vec<(GoodId, [f64; 2])> = rows.into_iter().collect();
    rows.sort_by(|a, b| b.1[0].max(b.1[1]).total_cmp(&a.1[0].max(a.1[1])).then(a.0.cmp(&b.0)));
    let sum = |n: usize| rows.iter().map(|r| r.1[n]).sum::<f64>();
    println!("  from town to town, pounds a head and year, plan>now: {:.2}>{:.2}; {}", sum(0), sum(1), rows.iter().take(30).map(|(g, [a, b])| format!("{} {a:.2}>{b:.2}", facts.goods[*g].name)).collect::<Vec<_>>().join("; "));
}

/// How long what comes off the land would last, in days at which the plan uses it: in the barns of the farms, in houses,
/// with merchants and in the works.
pub(super) fn lasts(world: &World, setup: &Setup, first: &[Vec<f64>]) {
    let facts = &setup.facts;
    let heads: Vec<f64> = world.board().towns.iter().map(|(_, t)| f64::from(t.everybody())).collect();
    let people: f64 = heads.iter().sum();
    let plan = planned(world.planned(), &heads, facts);
    let mut lies: BTreeMap<GoodId, [f64; 7]> = BTreeMap::new();
    // Beside that what is still in the ricks, in the barns of families, and ripe in the field.
    let by_name: BTreeMap<&str, GoodId> = facts.goods.iter().map(|(id, g)| (g.name.as_str(), id)).collect();
    for (t, _) in world.board().towns_alive() {
        for (name, x) in world.thinks(Party::Farms(t)) {
            for (n, begins) in [(4, "ricks."), (5, "small.has."), (6, "ripe.")] {
                if let Some(g) = name.strip_prefix(begins).and_then(|k| by_name.get(k)) { lies.entry(*g).or_default()[n] += x; }
            }
        }
    }
    for (_, s) in world.books().stores() {
        let at = match s.owner { Party::Farms(_) => 0, Party::Group(_) => 1, Party::Merchant(_) => 2, _ => 3 };
        for (g, much) in &s.goods { lies.entry(*g).or_default()[at] += much.to_f64(); }
    }
    let ware = |g: GoodId| facts.ware(Ware::Good(g)).index();
    let mean = |g: GoodId| first.iter().map(|t| t[ware(g)]).sum::<f64>() / first.len().max(1) as f64;
    let mut rows: Vec<(f64, String)> = facts.goods.ids().filter(|g| plan.made[g.index()][FARMS] > 0.0).map(|g| {
        let a_day = plan.used[g.index()].iter().sum::<f64>() / rate::YEAR;
        let has = lies.get(&g).copied().unwrap_or_default().map(|x| if a_day > 0.0 { x / a_day } else { 0.0 });
        (a_day * rate::YEAR * mean(g) / people, format!("{} {:.0} ({})", facts.goods[g].name, has.iter().sum::<f64>(), has.map(|x| format!("{x:.0}")).join(" ")))
    }).collect();
    rows.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    println!("  lies there for so many days of the plan's use, all (farms, homes, merchants, works, ricks, barns of families, ripe): {}", rows.iter().take(40).map(|r| r.1.as_str()).collect::<Vec<_>>().join("; "));
}

/// What those who live in one way or another pay for, in pounds a head and year: in the plan at the first prices,
/// and in the last month at those of the time. Those who live from the land are left out, since the board enters
/// what their farms buy with what they buy themselves.
pub(super) fn purses(world: &World, setup: &Setup, first: &[Vec<f64>]) {
    let facts = &setup.facts;
    let heads: Vec<f64> = world.board().towns.iter().map(|(_, t)| f64::from(t.everybody())).collect();
    let price = |t: usize, ware: WareId| first.get(t).map_or(0.0, |p| p[ware.index()]);
    for who in [LivesOn::Property, LivesOn::Business, LivesOn::Shopwork, LivesOn::Office] {
        let mut rows: BTreeMap<String, [f64; 2]> = BTreeMap::new();
        let mut people = [0.0f64; 2];
        for (t, (y, n)) in world.planned().iter().zip(&heads).enumerate() {
            for f in y.folk.iter().filter(|f| f.lives == who) {
                people[0] += f.share * n;
                for (g, much) in &f.uses { rows.entry(facts.goods[*g].name.clone()).or_default()[0] += much.0 * f.share * n * price(t, facts.ware(Ware::Good(*g))); }
                rows.entry("servants".into()).or_default()[0] += f.servants.0 * f.share * n * cost_of_a_servant(world, t);
                rows.entry("all that comes in".into()).or_default()[0] += f.income.iter().map(|x| x.0).sum::<f64>() * f.share * n;
            }
        }
        for (_, g) in world.board().groups.iter().filter(|(_, g)| g.gone.is_none() && g.lives_on == who) {
            let n = f64::from(g.women + g.men + g.children);
            people[1] += n;
            rows.entry("all that comes in".into()).or_default()[1] += g.income.iter().map(|x| x.to_f64().0).sum::<f64>() * n;
        }
        for p in world.board().paid.iter().filter(|p| p.from == board::Who::People(who)) {
            let name = match p.why {
                books::Why::Bought(ware) => match facts.wares[ware] { Ware::Good(g) => facts.goods[g].name.clone(), Ware::Hours(_) => "servants".into(), _ => "rooms".into() },
                books::Why::Wages => "servants".into(),
                why => format!("({why:?})").to_lowercase(),
            };
            rows.entry(name).or_default()[1] += p.coin.to_f64().0 * rate::MONTHS_IN_YEAR;
        }
        let mut rows: Vec<(String, f64, f64)> = rows.into_iter().map(|(k, [a, b])| (k, a / people[0].max(1.0), b / people[1].max(1.0))).collect();
        rows.sort_by(|a, b| b.1.max(b.2).total_cmp(&a.1.max(a.2)).then(a.0.cmp(&b.0)));
        println!("  {} pay, pounds a head and year, plan>now: {}", format!("{who:?}").to_lowercase(), rows.iter().take(26).map(|(k, a, b)| format!("{k} {a:.2}>{b:.2}")).collect::<Vec<_>>().join("; "));
    }
}

fn cost_of_a_servant(world: &World, t: usize) -> f64 {
    let facts = world.facts();
    let trade = facts.trades.iter().find(|(_, k)| k.usual_for.contains(&facts::Task::Tending)).map(|(id, _)| id);
    trade.and_then(|k| world.board().wares[(TownId::new(t), facts.ware(Ware::Hours(k)))].slow).map_or(0.0, Price::to_f64)
}

/// What stands in the houses and what lies in the larders, beside the plan.
pub(super) fn houses(world: &World, setup: &Setup, first: &[Vec<f64>]) {
    let facts = &setup.facts;
    let heads: Vec<f64> = world.board().towns.iter().map(|(_, t)| f64::from(t.everybody())).collect();
    let people: f64 = heads.iter().sum::<f64>().max(1.0);
    let mean = |g: GoodId| { let ware = facts.ware(Ware::Good(g)).index(); first.iter().map(|t| t[ware]).sum::<f64>() / first.len().max(1) as f64 };
    let mut rows: BTreeMap<GoodId, [f64; 2]> = BTreeMap::new();
    for (y, n) in world.planned().iter().zip(&heads) { for f in &y.folk { for (g, much) in &f.stands { rows.entry(*g).or_default()[0] += much * f.share * n / people; } } }
    for (_, s) in world.books().stores().filter(|(_, s)| matches!(s.owner, Party::Group(_))) { for (g, much) in &s.goods { if let Some(row) = rows.get_mut(g) { row[1] += much.to_f64() / people; } } }
    let mut rows: Vec<(GoodId, [f64; 2])> = rows.into_iter().collect();
    rows.sort_by(|a, b| (mean(b.0) * b.1[0]).total_cmp(&(mean(a.0) * a.1[0])).then(a.0.cmp(&b.0)));
    println!("  what stands in the houses, pounds a head at first prices, plan>now: {}", rows.iter().take(24).map(|(g, [a, b])| format!("{} {:.3}>{:.3}", facts.goods[*g].name, a * mean(*g), b * mean(*g))).collect::<Vec<_>>().join("; "));
}

/// Where the hours of a head go: in the plan, and in the year that a day like today would make.
fn hands(world: &World, heads: &[f64]) {
    let board = world.board();
    let people: f64 = heads.iter().sum::<f64>().max(1.0);
    let days = books::WORKING_DAYS as f64 * rate::WEEKS_IN_YEAR;
    // The plan.
    let years = world.planned();
    let mut plan: BTreeMap<&str, f64> = BTreeMap::new();
    let mut put = |what: &'static str, n: f64| *plan.entry(what).or_default() += n / people;
    for (y, heads) in years.iter().zip(heads) {
        for f in &y.folk {
            let n = f.share * heads;
            let own = f.lives == LivesOn::Land && f.trade.is_none();
            put(if own { "ground of their own" } else { "hired by farms" }, f.hours.land * n);
            put("hired by others", f.hours.hire * n);
            put("at the bench", f.hours.bench * n);
            put("left over", f.hours.left * n);
        }
    }
    // As it is.
    let mut now: BTreeMap<&str, f64> = BTreeMap::new();
    // At which benches they sit, and what those lack.
    let mut benches: BTreeMap<String, [f64; 3]> = BTreeMap::new();
    let mut lacks: BTreeMap<String, f64> = BTreeMap::new();
    let mut put = |what: &'static str, n: f64| *now.entry(what).or_default() += n * days / people;
    for (id, _) in board.groups.iter().filter(|(_, g)| g.gone.is_none()) {
        let has: BTreeMap<String, f64> = world.thinks(Party::Group(id)).into_iter().collect();
        let of = |name: &str| has.get(name).copied().unwrap_or(0.0);
        put("ground of their own", of("own.hours"));
        for (k, x) in &has {
            if let Some(good) = k.strip_prefix("bench.at.") {
                let row = benches.entry(good.to_string()).or_default();
                (row[1], row[2]) = (row[1] + x * 52.1 / people, row[2] + of("bench.spare") * 52.1 / people);
            }
            if let Some(both) = k.strip_prefix("bench.lacks.") { *lacks.entry(both.replace('.', " for ")).or_default() += x * of("bench.spare") * 52.1 / people; }
        }
        let week = books::WORKING_DAYS as f64;
        let (bench, ground) = (of("bench.hours") / week, of("own.hours"));
        let free = of("free.own") + of("free.other") + of("kitchen") - ground;
        put("at the bench", bench.min(free.max(0.0)));
        put("left over", (free - bench).max(0.0));
    }
    for (_, d) in world.books().deals().filter(|(_, d)| d.ended.is_none()) {
        if let books::Terms::Job { hours_a_day, .. } = d.terms { put(if matches!(d.from, Party::Farms(_)) { "hired by farms" } else { "hired by others" }, hours_a_day.to_f64()); }
    }
    println!("  hours of a head and year, plan>now: {}", plan.iter().map(|(k, n)| format!("{k} {n:.0}>{:.0}", now.get(k).copied().unwrap_or(0.0))).collect::<Vec<_>>().join("; "));
    let facts = world.facts();
    for y in years { for w in y.work.iter().filter(|w| w.place == WorkPlace::Home) { benches.entry(facts.goods[facts.recipes[w.recipe].main()].name.clone()).or_default()[0] += w.runs.0 * w.hours.iter().map(|h| h.1).sum::<f64>() / people; } }
    let mut list: Vec<_> = benches.into_iter().collect();
    list.sort_by(|a, b| b.1[0].total_cmp(&a.1[0]).then(a.0.cmp(&b.0)));
    println!("  at the bench, hours a head and year, plan>now of hours that those who sit there have: {}", list.iter().take(32).map(|(k, [a, b, c])| format!("{k} {a:.1}>{b:.1} of {c:.0}")).collect::<Vec<_>>().join("; "));
    let mut lacks: Vec<_> = lacks.into_iter().collect();
    lacks.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    println!("  held up for want of stuff, hours a head and year: {}", lacks.iter().take(16).map(|(k, x)| format!("{k} {x:.1}")).collect::<Vec<_>>().join("; "));
    // What is done on the land with them, by hands and teams.
    let mut jobs: BTreeMap<String, [f64; 2]> = BTreeMap::new();
    let mut clears = 0.0;
    for (t, _) in board.towns_alive() {
        let has: BTreeMap<String, f64> = world.thinks(Party::Farms(t)).into_iter().collect();
        clears += ["small.clears", "small.breaks", "small.claims"].iter().filter_map(|k| has.get(*k)).sum::<f64>();
        for (name, need) in &has {
            for (n, begins) in [(0, "need."), (1, "small.need.")] {
                let Some(job) = name.strip_prefix(begins) else { continue };
                jobs.entry(job.to_string()).or_default()[n] += need * has.get(&name.replace("need", "got")).copied().unwrap_or(0.0) * rate::YEAR / people;
            }
        }
    }
    let of_plan = |job: &str| board::LAND_JOBS.iter().position(|n| *n == job).map_or(0.0, |n| world.planned().iter().map(|y| y.lies.jobs[n]).sum::<f64>() / people);
    println!("  done on the land by hands and teams, hours a head and year in the plan > as today, great farms and families: {}; {:.0} hours a head of clearing wait", jobs.iter().map(|(j, [a, b])| format!("{j} {:.0}>{a:.0} {b:.0}", of_plan(j))).collect::<Vec<_>>().join("; "), clears / people);
}
