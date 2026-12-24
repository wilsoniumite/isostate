//! Who keeps how much of what, beside what the one sum in `judging` says (design page 23): homes,
//! benches, works, merchants and their purses; and who has the food of the country.

use super::Command;
use super::args::Args;
use super::run::{begin, why_stopped};
use super::setup::{Setup, setup_help};
use base::*;
use board::LivesOn;
use std::collections::BTreeMap;
use world::World;

pub(crate) const STORES: Command = Command {
    name: "stores",
    short: "how many weeks of each good everybody keeps, beside what the sum would have, and who holds the food",
    help: concat!(
        "
iso-run stores: lives some days and prints, for homes, benches, works, merchants and purses, how many weeks' use of
each good lie there and how many the sum of `judging::keeps` would have at the prices of the day, with what stands behind
it: what a week without costs, how often it runs short in a year, for how many weeks, at how many times the
price, and what a year's waiting and a year's waste of it cost. Then who holds all that can be eaten.

  iso-run stores --number 7 --quick --cut 120,160 --before 0 --days 0,90,365

  --days LIST         looks after so many days (default 0)
  --least N           only goods of which a week's use costs N pounds in all (default 5)
  --food              only who holds the food, one line for each day, and what corn costs beside the mean of some years
  --every N           every so many days up to the last one of the list
",
        setup_help!()
    ),
    run,
};

/// Means over all who keep a thing, by the pounds that a week's use of it costs them.
#[derive(Clone, Default)]
struct Row { a_week: f64, sums: [f64; 8], who: u32, none: f64 }

const FIGURES: [&str; 8] = ["has", "would", "hurt", "times", "weeks", "dear", "waits", "wastes"];

fn run(args: &mut Args) -> Result<(), String> {
    let setup = Setup::from(args)?;
    let days = args.text("days")?.unwrap_or_else(|| "0".to_string());
    let days: Vec<i32> = days.split(',').map(|d| d.trim().parse::<i32>().map_err(|e| format!("--days {d}: {e}"))).collect::<Result<_, _>>()?;
    let least: f64 = args.number("least", 5.0)?;
    let every: i32 = args.number("every", 0)?;
    let days = if every > 0 { (0..=days.last().copied().unwrap_or(0)).step_by(every as usize).collect() } else { days };
    let food = args.flag("food");
    args.done()?;
    let mut world = begin(&setup)?;
    let begun = world.today();
    if food { world.listen(Some(world::Ear::default())); }
    if food { println!("\nMillion kilocalories a head: {}   weeks of corn   corn beside its usual price", HOLDERS.map(|h| format!("{h:>12}")).concat()); }
    // By the corn that keeps, whatever it is eaten as.
    let mut swings: Vec<f64> = Vec::new();
    for day in days {
        while world.today() - begun < day {
            world.day(&[]).map_err(|why| why_stopped(&why, &setup, world.board()))?;
        }
        let people: f64 = world.board().towns_alive().map(|t| t.1.everybody() as f64).sum();
        if !food {
            println!("\nDay {day}, {people:.0} people");
            keeps(&world, least);
        }
        holds(&world, day, people, food, &mut swings);
    }
    if food {
        let table = cost::food_in(world.facts());
        let mut why: BTreeMap<String, f64> = BTreeMap::new();
        for ((who, what, good), n) in world.sums() { if (who == "all" && what == "spoiled") || what == "eaten" { *why.entry(what).or_default() -= n * table[good.index()]; } }
        let heads: f64 = world.board().towns_alive().map(|t| t.1.everybody() as f64).sum::<f64>().max(1.0) * ((world.today() - begun).max(1) as f64 / 365.0);
        println!("a head and year, million kilocalories: {}", why.iter().map(|(what, n)| format!("{what} {:.3}", n / heads)).collect::<Vec<_>>().join(", "));
    }
    if food && swings.len() > 1 {
        let (mean, n) = (swings.iter().sum::<f64>() / swings.len() as f64, swings.len() as f64);
        println!("corn stands at {:.2} times its usual price on the mean, and swings by {:.2} (the spread of its logarithm); from one look to the next by {:.2}", mean.exp(), (swings.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / n).sqrt(), (swings.windows(2).map(|w| (w[1] - w[0]).powi(2)).sum::<f64>() / (n - 1.0)).sqrt());
    }
    Ok(())
}

/// What corn costs at the last market beside the mean of some years, over all towns and kinds, by what was sold; as a logarithm.
fn dear(world: &World, food: &[f64]) -> Option<f64> {
    let (mut sum, mut sold) = (0.0, 0.0);
    for (good, g) in world.facts().goods.iter().filter(|(id, g)| food[id.index()] > 1.5 && g.spoils_a_day < 0.001 && world.facts().find.raw[*id]) {
        let _ = g;
        for (town, _) in world.board().towns_alive() {
            let line = &world.board().wares[(town, world.facts().ware(facts::Ware::Good(good)))];
            let (Some(now), Some(slow)) = (line.price, line.slow) else { continue };
            if now.0 <= 0 || slow.0 <= 0 { continue; }
            let much = line.sold.to_f64() * slow.to_f64();
            sum += much * (now.to_f64() / slow.to_f64()).ln();
            sold += much;
        }
    }
    (sold > 0.0).then(|| sum / sold)
}

/// Everybody who may keep something.
fn everybody(world: &World) -> Vec<Party> {
    let mut all: Vec<Party> = world.books().stores().map(|s| s.1.owner).filter(|p| matches!(p, Party::Group(_) | Party::Works(_) | Party::Merchant(_))).collect();
    all.sort();
    all.dedup();
    all
}

fn keeps(world: &World, least: f64) {
    let mut rows: BTreeMap<(String, String), Row> = BTreeMap::new();
    let mut tight: BTreeMap<&'static str, Vec<f64>> = BTreeMap::new();
    for who in everybody(world) {
        let told = world.thinks(who);
        let kind = match who { Party::Group(_) => "homes", Party::Works(_) => "works", _ => "merchants" };
        let get = |key: &str| told.iter().find(|t| t.0 == key).map(|t| t.1);
        if let Some(t) = get("keeps.tight") { tight.entry(kind).or_default().push(t); }
        let mut add = |name: (String, String), a_week: f64, figures: [f64; 8]| {
            if !(a_week > 0.0) { return; }
            let row = rows.entry(name).or_default();
            row.a_week += a_week;
            row.who += 1;
            if figures[1] <= 0.0 { row.none += a_week; }
            for (sum, x) in row.sums.iter_mut().zip(figures) { *sum += a_week * if x.is_finite() { x.min(1e6) } else { 1e6 }; }
        };
        for (n, (key, a_week)) in told.iter().enumerate().filter(|t| t.1.0.starts_with("keeps.") && t.1.0.ends_with(".week")) {
            let name: Vec<&str> = key.split('.').collect();
            let place = if name[1] == "purse" { format!("purse, {kind}") } else { name[1].to_string() };
            // The others follow in their order.
            add((place, name[2].to_string()), *a_week, std::array::from_fn(|k| told[n + 1 + k].1));
        }
        // Of a merchant: his shelves, and what they would be if a week without them cost him what he adds to the price.
        for (key, sells) in told.iter().filter(|t| t.0.ends_with(".sells")) {
            let shelf = key.trim_end_matches(".sells");
            let [has, worth, paid, want, waste] = ["has", "worth", "paid", "want", "keeping"].map(|k| get(&format!("{shelf}.{k}")).unwrap_or(0.0));
            if *sells <= 0.0 || worth <= 0.0 || paid <= 0.0 { continue; }
            let lacks = judging::Lacks::of_anything(world.givens());
            let (hurt, costs) = ((worth / paid).max(1.0), judging::Costs { waits: 0.0, wastes: waste * 52.0 });
            let would = judging::keeps(&lacks, hurt, costs).weeks;
            let good = shelf.split('@').next().unwrap_or(shelf);
            add(("merchants".into(), good.to_string()), sells * worth, [has / sells, would, hurt, lacks.times, lacks.weeks, want / sells, costs.waits, costs.wastes]);
        }
    }
    println!("{:<18}{:<18}{:>6}{:>9}{}{:>8}", "", "", "who", "a week", FIGURES.map(|f| format!("{f:>8}")).concat(), "none");
    let mut last = String::new();
    let mut lines: Vec<_> = rows.iter().filter(|r| r.1.a_week >= least).collect();
    lines.sort_by(|a, b| a.0.0.cmp(&b.0.0).then(b.1.a_week.total_cmp(&a.1.a_week)));
    for ((kind, good), row) in lines {
        let name = if *kind == last { "" } else { kind.as_str() };
        last = kind.clone();
        println!("{name:<18}{good:<18}{:>6}{:>9.0}{}{:>8.2}", row.who, row.a_week, row.sums.map(|x| format!("{:>8.2}", x / row.a_week)).concat(), row.none / row.a_week);
    }
    for (kind, mut all) in tight {
        all.sort_by(f64::total_cmp);
        let at = |p: f64| all[((all.len() - 1) as f64 * p) as usize];
        println!("what a pound more would save in a year, {kind}: a tenth of them {:.2}, the middle {:.2}, nine tenths {:.2}", at(0.1), at(0.5), at(0.9));
    }
}

const HOLDERS: [&str; 9] = ["fields own", "crafts", "well-off", "others", "farms", "merchants", "works", "rest", "all"];

/// Who has what can be eaten, and what of it is made up for the table.
fn holds(world: &World, day: i32, people: f64, short: bool, swings: &mut Vec<f64>) {
    let food = cost::food_in(world.facts());
    let mut sums = [0.0f64; 9];
    let mut goods: Vec<[f64; 9]> = vec![[0.0; 9]; food.len()];
    for (_, s) in world.books().stores() {
        let n = match s.owner {
            Party::Group(g) => match world.board().groups.get(g).map(|g| g.lives_on) {
                Some(LivesOn::Land) => 0,
                Some(LivesOn::Shopwork) => 1,
                Some(LivesOn::Property | LivesOn::Business) => 2,
                _ => 3,
            },
            Party::Farms(_) => 4,
            Party::Merchant(_) => 5,
            Party::Works(_) => 6,
            _ => 7,
        };
        for (good, amount) in &s.goods {
            let much = amount.to_f64() * food[good.index()];
            for k in [n, 8] { sums[k] += much; goods[good.index()][k] += much; }
        }
    }
    let each = |x: &[f64; 9]| x.map(|x| format!("{:>12.3}", x / people.max(1.0))).concat();
    if short {
        let dear = dear(world, &food);
        swings.extend(dear);
        // Weeks for which all corn and flour would keep everybody alive who is there.
        let corn: f64 = world.facts().goods.iter().filter(|(id, g)| food[id.index()] > 1.5 && g.spoils_a_day < 0.002 && g.serves.iter().all(|s| world.facts().wants[s.0].name == "food")).map(|(id, _)| goods[id.index()][8]).sum();
        println!("day {day:>4}, {people:>7.0} people {}{:>12.1}{}", each(&sums), corn / people.max(1.0) / (0.71 / 52.0), dear.map_or(String::new(), |d| format!("{:>12.2}", d.exp())));
        return;
    }
    println!("\nWho holds what can be eaten, million kilocalories a head (a grown person needs 0.71 a year at the least)\n{:<18}{}", "", HOLDERS.map(|h| format!("{h:>12}")).concat());
    println!("{:<18}{}", "all of it", each(&sums));
    let mut order: Vec<usize> = (0..goods.len()).filter(|g| goods[*g][8] > 0.004 * sums[8]).collect();
    order.sort_by(|a, b| goods[*b][8].total_cmp(&goods[*a][8]));
    for g in order { println!("{:<18}{}", world.facts().goods[GoodId::new(g)].name, each(&goods[g])); }
}
