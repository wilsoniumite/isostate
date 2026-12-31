//! From the farm to the table, month by month (`iso-run chains`): what everybody ate beside the plan of the first day,
//! who made it, what became of the corn, the milk and the oilseed it is made of, and what stopped each mill, bench and
//! field. All food is told in million kilocalories a head and year, so that a tonne of oil and one of beets can be added
//! up; all hours are those of hands, a head and year at the pace of the month.

use super::Command;
use super::args::Args;
use super::run::{begin, why_stopped};
use super::setup::{Setup, setup_help};
use base::*;
use board::WorkPlace;
use facts::{Catalogue, Ware};
use std::collections::BTreeMap;
use world::World;

pub(crate) const CHAINS: Command = Command {
    name: "chains",
    short: "from the farm to the table: who makes the food, and what stops them",
    help: concat!(
        "
iso-run chains: lives a region and tells by the month what is eaten beside the plan of the first
day, who grew, ground, pressed and salted it, what rotted, and why benches, mills and fields stood
still. Food is in million kilocalories a head and year.

  iso-run chains --number 7 --quick --cut 120,160 --before 0
  iso-run chains --number 7 --quick --before 0 --goods flour,vegetable_oil --to 1751-01

  --to DAY            stops before it (default: a year after it opens)
  --every N           sums up N days each time (default 30)
  --goods LIST        whose benches, works and stalls it looks at (default: what is made of
                      something else and eaten)
  --all               every food, and not only the largest
",
        setup_help!()
    ),
    run,
};

fn run(args: &mut Args) -> Result<(), String> {
    let setup = Setup::from(args)?;
    let to = args.text("to")?.map(|t| super::names::day(&t)).transpose()?;
    let every: i32 = args.number("every", 30)?.max(1);
    let list = args.text("goods")?;
    let all = args.flag("all");
    args.done()?;
    let mut world = begin(&setup)?;
    let facts = setup.facts.clone();
    let to = to.unwrap_or(world.today() + 366);
    world.listen(Some(world::Ear::default()));
    let first: Vec<f64> = facts.goods.ids().map(|g| mean_price(&world, &facts, g)).collect();
    let food = world.food_in();
    let watched: Vec<GoodId> = match list {
        Some(list) => list.split(',').map(|n| facts.goods.iter().find(|(_, g)| g.name == n.trim()).map(|(id, _)| id).ok_or(format!("no good is called \"{n}\""))).collect::<Result<_, _>>()?,
        None => made_foods(&world, &facts, &food),
    };
    let mut whole = (Sums::default(), Hours::default());
    println!("\nPopulation {}; all that follows is a head and year", heads(&world));
    ground(&world, &facts);
    while world.today() + 1 < to {
        let mut days = 0;
        let mut hours = Hours::default();
        while days < every && world.today() + 1 < to {
            world.day(&[]).map_err(|why| why_stopped(&why, &setup, world.board()))?;
            hours.day(&world);
            days += 1;
        }
        let month = Sums::take(&mut world, f64::from(days));
        println!("\n==== {}: {} people", super::names::written(world.today()), heads(&world));
        month.table(&world, &facts, &food, all);
        for g in &watched { chain(&world, &facts, *g, first[g.index()]); }
        hours.tell(&world);
        ground(&world, &facts);
        whole.0.add(month);
        whole.1.add(&hours);
    }
    println!("\n==== the whole time");
    whole.0.table(&world, &facts, &food, all);
    whole.1.tell(&world);
    Ok(())
}

fn heads(world: &World) -> u32 { world.board().towns_alive().map(|(_, t)| t.everybody()).sum() }

fn mean_price(world: &World, facts: &Catalogue, g: GoodId) -> f64 {
    let ware = facts.ware(Ware::Good(g));
    let list: Vec<f64> = world.board().towns_alive().filter_map(|(t, _)| world.board().wares[(t, ware)].going).map(Price::to_f64).collect();
    if list.is_empty() { 0.0 } else { list.iter().sum::<f64>() / list.len() as f64 }
}

/// What the plan has made of something else and eaten, the most first.
fn made_foods(world: &World, facts: &Catalogue, food: &[f64]) -> Vec<GoodId> {
    let mut made: BTreeMap<GoodId, f64> = BTreeMap::new();
    for y in world.planned() {
        for w in y.work.iter().filter(|w| !matches!(w.place, WorkPlace::Yard { .. })) {
            for (g, n) in facts.recipes[w.recipe].makes.iter().take(1) { *made.entry(*g).or_default() += n * w.runs.0 * food[g.index()]; }
        }
    }
    let mut list: Vec<(GoodId, f64)> = made.into_iter().filter(|x| x.1 > 0.0).collect();
    list.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    list.truncate(8);
    list.into_iter().map(|x| x.0).collect()
}

/// What became of all goods in some days, by the year: by who, and whether they made it or used it.
#[derive(Default)]
struct Sums { days: f64, rows: BTreeMap<GoodId, [f64; MANY]>, heads: f64 }
const EATEN: usize = 0;
const OWN: usize = 1;
const FARMS: usize = 2;
const BENCHES: usize = 3;
const WORKS: usize = 4;
const TO_BENCHES: usize = 5;
const TO_WORKS: usize = 6;
const TO_BEASTS: usize = 7;
const ROTS: usize = 8;
const MANY: usize = 9;

impl Sums {
    fn take(world: &mut World, days: f64) -> Sums {
        let heads = f64::from(heads(world));
        let mut rows: BTreeMap<GoodId, [f64; MANY]> = BTreeMap::new();
        for ((who, why, good), n) in world.sums() {
            let made = n > 0.0;
            let at = match (who, why.as_str(), made) {
                (_, "spoiled", _) => ROTS,
                ("people", "made", true) => BENCHES,
                ("people", "made", false) => TO_BENCHES,
                ("people", _, true) => OWN,
                ("people", _, false) => EATEN,
                ("works" | "firms", _, true) => WORKS,
                ("works" | "firms", _, false) => TO_WORKS,
                ("farms", _, true) => FARMS,
                ("farms", _, false) => TO_BEASTS,
                _ => continue,
            };
            rows.entry(good).or_default()[at] += n.abs();
        }
        Sums { days, rows, heads: heads * days }
    }
    fn add(&mut self, o: Sums) {
        self.days += o.days;
        self.heads += o.heads;
        for (g, row) in o.rows { for (a, b) in self.rows.entry(g).or_default().iter_mut().zip(row) { *a += b; } }
    }
    fn table(&self, world: &World, facts: &Catalogue, food: &[f64], all: bool) {
        let by = rate::YEAR / self.heads.max(1.0);
        let people = f64::from(heads(world)).max(1.0);
        // The plan: eaten, and made by whom.
        let mut plan: BTreeMap<GoodId, [f64; MANY]> = BTreeMap::new();
        for (y, (_, t)) in world.planned().iter().zip(world.board().towns.iter()) {
            let n = f64::from(t.everybody());
            for f in &y.folk { for (g, much) in &f.uses { plan.entry(*g).or_default()[EATEN] += much.0 * f.share * n / people; } }
            for w in &y.work {
                let (takes, makes) = match w.place { WorkPlace::Home => (TO_BENCHES, BENCHES), WorkPlace::Yard { .. } => (TO_BEASTS, FARMS), _ => (TO_WORKS, WORKS) };
                for (g, x) in &w.takes { plan.entry(*g).or_default()[takes] += x * w.runs.0 / people; }
                for (g, x) in &facts.recipes[w.recipe].makes { plan.entry(*g).or_default()[makes] += x * w.runs.0 / people; }
            }
            for (g, x) in &y.makes { plan.entry(*g).or_default()[OWN] += x.0 / people; }
        }
        for row in plan.values_mut() { row[OWN] = (row[OWN] - row[BENCHES] - row[WORKS] - row[FARMS]).max(0.0); }
        // Oilseed is told by the oil in it, and a beast by its meat.
        let each = |g: GoodId| food[g.index()];
        let mut stock: BTreeMap<GoodId, f64> = BTreeMap::new();
        for (_, s) in world.books().stores() { for (g, much) in &s.goods { *stock.entry(*g).or_default() += much.to_f64(); } }
        for (t, _) in world.board().towns_alive() {
            for (name, x) in world.thinks(Party::Farms(t)) {
                let Some(key) = name.strip_prefix("ricks.").or(name.strip_prefix("small.has.")).or(name.strip_prefix("ripe.")) else { continue };
                if let Some((g, _)) = facts.goods.iter().find(|(_, g)| g.name == key) { *stock.entry(g).or_default() += x; }
            }
        }
        println!("  Mkcal a head      eaten: plan   now | grown: plan families farms | at benches: plan   now | in works: plan   now | worked up: plan   now | beasts, seed, teams | rots | lies there");
        let mut lines: Vec<(f64, String)> = Vec::new();
        let mut sum = [[0.0f64; MANY]; 2];
        let mut lies = 0.0;
        for g in facts.goods.ids().filter(|g| each(*g) > 0.0) {
            let k = each(g);
            let now = self.rows.get(&g).copied().unwrap_or_default().map(|x| x * by * k);
            let p = plan.get(&g).copied().unwrap_or_default().map(|x| x * k);
            let there = stock.get(&g).copied().unwrap_or(0.0) * k / people;
            for (s, r) in sum.iter_mut().zip([p, now]) { for (a, b) in s.iter_mut().zip(r) { *a += b; } }
            lies += there;
            let size = p.iter().chain(&now).fold(there, |a, b| a.max(*b));
            lines.push((size, row(&facts.goods[g].name, &p, &now, there)));
        }
        lines.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        for (_, l) in lines.iter().take(if all { usize::MAX } else { 26 }).filter(|l| l.0 > 0.0005) { println!("{l}"); }
        println!("{}", row("all of it", &sum[0], &sum[1], lies));
        println!("  eaten in all {:.3} where the plan has {:.3}; grown {:.3} and {:.3}; rots {:.3}", sum[1][EATEN], sum[0][EATEN], sum[1][OWN] + sum[1][FARMS], sum[0][OWN] + sum[0][FARMS], sum[1][ROTS]);
    }
}

fn row(name: &str, p: &[f64; MANY], n: &[f64; MANY], lies: f64) -> String {
    let x = |v: f64| if v < 0.0005 { format!("{:>6}", "-") } else { format!("{v:>6.3}") };
    format!(
        "  {name:<18}{:>12}{} |{:>12}  {}{} |{:>17}{} |{:>15}{} |{:>16}{} |{:>20} |{} |{}",
        x(p[EATEN]), x(n[EATEN]), x(p[OWN] + p[FARMS]), x(n[OWN]), x(n[FARMS]), x(p[BENCHES]), x(n[BENCHES]), x(p[WORKS]), x(n[WORKS]),
        x(p[TO_BENCHES] + p[TO_WORKS]), x(n[TO_BENCHES] + n[TO_WORKS]), x(n[TO_BEASTS]), x(n[ROTS]), x(lies)
    )
}

/// Who makes a thing, how much of what they could they do, what holds them up, and how it sells.
fn chain(world: &World, facts: &Catalogue, good: GoodId, first: f64) {
    let (board, name) = (world.board(), facts.goods[good].name.as_str());
    // At the benches.
    let (mut groups, mut seats, mut hours, mut pays) = (0, 0.0f64, 0.0f64, 0.0f64);
    let mut lacks: BTreeMap<String, f64> = BTreeMap::new();
    for (id, _) in board.groups.iter().filter(|(_, g)| g.gone.is_none()) {
        let has: BTreeMap<String, f64> = world.thinks(Party::Group(id)).into_iter().collect();
        let Some(s) = has.get(&format!("bench.seats.{name}")) else { continue };
        groups += 1;
        seats += s;
        hours += has.get(&format!("bench.at.{name}")).copied().unwrap_or(0.0);
        pays += s * (has.get(&format!("bench.{name}.ask")).copied().unwrap_or(0.0) / has.get(&format!("bench.{name}.floor")).copied().unwrap_or(1.0).max(1e-9)).min(9.0);
        for (k, x) in &has { if let Some(what) = k.strip_prefix(&format!("bench.lacks.{name}.")) { *lacks.entry(what.to_string()).or_default() += x * s; } }
    }
    let lacks: Vec<String> = lacks.iter().map(|(k, x)| format!("{k} {:.0} in 100", 100.0 * x / seats.max(1e-9))).collect();
    // In the works.
    let (mut n, mut most, mut wished, mut runs) = (0, 0.0f64, 0.0f64, 0.0f64);
    let (mut fed, mut able, mut brings, mut each) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
    let mut state: BTreeMap<String, u32> = BTreeMap::new();
    let mut without: BTreeMap<String, f64> = BTreeMap::new();
    for (id, w) in board.works.iter() {
        let has: BTreeMap<String, f64> = world.thinks(Party::Works(id)).into_iter().collect();
        for (_, recipe) in facts.recipes.iter().filter(|(_, r)| r.main() == good && r.plant.is_some()) {
            let of = |k: &str| has.get(&format!("{}.{k}", recipe.name)).copied();
            let Some(m) = of("most") else { continue };
            let per = recipe.makes[0].1;
            n += 1;
            *state.entry(format!("{:?}", w.state).to_lowercase()).or_default() += 1;
            let size = m * per;
            (most, wished, runs) = (most + size, wished + of("wished").unwrap_or(0.0) * per, runs + of("runs").unwrap_or(0.0) * per);
            fed += size * of("fed").unwrap_or(0.0);
            able += size * of("able").unwrap_or(0.0);
            brings += size * of("brings").unwrap_or(0.0);
            each += size * of("each").unwrap_or(0.0);
            // Which stuff would last the shortest.
            let short = recipe.takes.iter().filter_map(|(g, _)| Some((facts.goods[*g].name.clone(), *has.get(&format!("{}.cover", facts.goods[*g].name))?))).min_by(|a, b| a.1.total_cmp(&b.1));
            if let Some((g, _)) = short.filter(|s| s.1 < 1.0) { *without.entry(g).or_default() += size; }
        }
    }
    // At the stalls.
    let ware = facts.ware(Ware::Good(good));
    let (mut sold, mut short, mut offered, mut worth, mut stored) = (0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64);
    for (t, _) in board.towns_alive() {
        let l = &board.wares[(t, ware)];
        sold += l.sold.to_f64().0;
        short += l.lacking().to_f64().0;
        offered += l.offered.to_f64().0;
        stored += l.stored.to_f64();
        worth += l.sold.to_f64().0 * l.price.or(l.slow).map_or(0.0, Price::to_f64);
    }
    let m = most.max(1e-9);
    println!(
        "  {name}: benches {groups} groups, {:.0} h a week meant, {:.0} worked, ask over cost {:.2}, held up for {}; works {n} ({}), could {most:.1} a week, mean to {wished:.1}, do {runs:.1}, fed {:.2} able {:.2}, brings {:.2} costs {:.2}, stands without {}; stalls sold {sold:.0} a month, short {short:.0}, offered {offered:.0}, lies {stored:.0}, at {:.2} times the first price",
        seats, hours, pays / seats.max(1e-9),
        if lacks.is_empty() { "nothing".to_string() } else { lacks.join(", ") },
        state.iter().map(|(k, n)| format!("{n} {k}")).collect::<Vec<_>>().join(", "),
        fed / m, able / m, brings / m, each / m,
        if without.is_empty() { "nothing".to_string() } else { without.iter().map(|(k, x)| format!("{k} {:.0} in 100", 100.0 * x / m)).collect::<Vec<_>>().join(", ") },
        worth / sold.max(1e-9) / first.max(1e-12)
    );
}

/// Hours of hands that the land asked for and got, by job, the great farms' and the families'.
#[derive(Default)]
struct Hours { days: f64, jobs: BTreeMap<String, [f64; 4]>, teams: [f64; 3] }

impl Hours {
    fn add(&mut self, o: &Hours) {
        self.days += o.days;
        for (job, row) in &o.jobs { for (a, b) in self.jobs.entry(job.clone()).or_default().iter_mut().zip(row) { *a += b; } }
        for (a, b) in self.teams.iter_mut().zip(o.teams) { *a += b; }
    }
    fn day(&mut self, world: &World) {
        self.days += 1.0;
        for (t, _) in world.board().towns_alive() {
            let has: BTreeMap<String, f64> = world.thinks(Party::Farms(t)).into_iter().collect();
            // Of the ploughing of all of them, the part that teams are meant to do, and that they do.
            let of = |k: &str| has.get(k).copied().unwrap_or(0.0);
            let ploughs = of("need.plough") + of("small.need.plough");
            for (sum, x) in self.teams.iter_mut().zip([ploughs, ploughs * of("meant.plough"), ploughs * of("meant.plough") * of("drawn.plough")]) { *sum += x; }
            for (k, need) in &has {
                for (at, begins, got) in [(0, "need.", "got."), (2, "small.need.", "small.got.")] {
                    let Some(job) = k.strip_prefix(begins) else { continue };
                    let row = self.jobs.entry(job.to_string()).or_default();
                    row[at] += need;
                    row[at + 1] += need * has.get(&format!("{got}{job}")).copied().unwrap_or(0.0);
                }
            }
        }
    }
    fn tell(&self, world: &World) {
        let by = rate::YEAR / self.days.max(1.0) / f64::from(heads(world)).max(1.0);
        let of_plan = |job: &str| board::LAND_JOBS.iter().position(|n| *n == job).map_or(0.0, |n| world.planned().iter().map(|y| y.lies.jobs[n]).sum::<f64>() / f64::from(heads(world)).max(1.0));
        let mut all = [0.0f64; 5];
        let mut parts = Vec::new();
        for (job, row) in &self.jobs {
            let r = row.map(|x| x * by);
            for (a, b) in all.iter_mut().zip(r.into_iter().chain([of_plan(job)])) { *a += b; }
            parts.push(format!("{job} {:.0}: {:.0}/{:.0} {:.0}/{:.0}", of_plan(job), r[1], r[0], r[3], r[2]));
        }
        println!("  hours on the land, by hands and teams: plan of the year: great farms done/wanted, families done/wanted: {}; all {:.0}: {:.0}/{:.0} {:.0}/{:.0}", parts.join("; "), all[4], all[1], all[0], all[3], all[2]);
        let p = self.teams[0].max(1e-9) / 100.0;
        println!("  of the ploughing teams are meant to do {:.0} in 100 and do {:.0}", self.teams[1] / p, self.teams[2] / p);
    }
}

/// What the ploughland bears, by what it is for, and how much of it was left unsown.
fn ground(world: &World, facts: &Catalogue) {
    let food = world.food_in();
    let mut uses: BTreeMap<&str, f64> = BTreeMap::new();
    let mut most: BTreeMap<&str, f64> = BTreeMap::new();
    for (_, t) in world.board().tracts.iter() {
        for (c, ha) in &t.crops {
            let crop = &facts.crops[*c];
            let gives = crop.gives[0].0;
            // Corn is what a dinner can be made of; of oil and sugar nobody makes one.
            let eaten = |g: GoodId| facts.goods[g].at_most >= 1.0 && facts.goods[g].serves.iter().any(|(w, _)| facts.wants[*w].least > 0.0 && food[g.index()] > 0.0);
            let bread = eaten(gives) || facts.recipes.iter().any(|(_, r)| r.at_home && r.takes.first().is_some_and(|t| t.0 == gives) && eaten(r.main()));
            let what = if bread { "corn, roots and fruit" } else if food[gives.index()] > 0.0 { "oil and sugar" } else if facts.goods[gives].serves.is_empty() { "fodder, fibres, dyes" } else { "tobacco, tea and the like" };
            *uses.entry(what).or_default() += *ha as f64;
            *most.entry(crop.name.as_str()).or_default() += *ha as f64;
        }
    }
    let mut whole: BTreeMap<String, f64> = BTreeMap::new();
    for (id, _) in world.board().tracts.iter().filter(|(_, t)| t.market.is_some()) {
        for h in world.land().tracts.get(id).into_iter().flat_map(|t| &t.held).filter(|h| matches!(h.holder, Party::Farms(_))) { *whole.entry(format!("{:?}", h.what).to_lowercase()).or_default() += h.m2 as f64 / 1.0e4; }
    }
    let mut field = [0.0f64; 5];
    let (mut backlog, mut clears) = (0.0, 0.0);
    for (t, _) in world.board().towns_alive() {
        for (k, x) in world.thinks(Party::Farms(t)) {
            for (n, what) in ["fields.meant", "fields.stand", "fields.opened", "fields.left", "fields.wait"].iter().enumerate() { if k == *what { field[n] += x; } }
            if k == "backlog" || k == "breaks" { backlog += x; }
            if ["small.clears", "small.breaks", "small.claims"].contains(&k.as_str()) { clears += x; }
        }
    }
    let mut most: Vec<(&str, f64)> = most.into_iter().collect();
    most.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(b.0)));
    println!(
        "  the land, hectares: plough {:.0}, pasture {:.0}, orchard {:.0}; for {}; meant {:.0}, stands {:.0}, left unsown {:.0}, waits {:.0}; hours of clearing and the like that wait: {backlog:.0} at the farms, {clears:.0} at the families; {}",
        whole.get("plough").copied().unwrap_or(0.0), whole.get("pasture").copied().unwrap_or(0.0), whole.get("orchard").copied().unwrap_or(0.0),
        uses.iter().map(|(k, x)| format!("{k} {x:.0}")).collect::<Vec<_>>().join(", "),
        field[0], field[1], field[3], field[4],
        most.iter().take(9).map(|(k, x)| format!("{k} {x:.0}")).collect::<Vec<_>>().join(", ")
    );
}
