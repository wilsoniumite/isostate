//! The account of a country's food, month by month, from the field to the mouth (`iso-run food`). What lies where, what
//! is reaped, sown, fed, brewed, spoiled and eaten, out of the books and out of the ricks that stand in no book. It has to
//! close: whatever is left over at the end of a line went a way that nobody has written down.

use super::Command;
use super::args::Args;
use super::edits::Edits;
use super::run::{begin, why_stopped};
use super::setup::{Setup, setup_help};
use base::*;
use board::WorkPlace;
use facts::Ware;
use std::collections::BTreeMap;
use world::{Ear, World};

pub(crate) const FOOD: Command = Command {
    name: "food",
    short: "the account of a country's food, month by month: what lies where, is reaped, sown, fed, spoiled and eaten",
    help: concat!(
        "
iso-run food: lives a region and draws up the account of its food, a line a month, in thousands of millions of
kilocalories, corn reckoned as the flour in it. First of all food together, then of corn alone. Beside it what the
plan of the first day has for a year, what bodies need, who is hungry and what the herds are.

  iso-run food --quick --number 7 --cut 120,160 --before 0 --months 24
  iso-run food --quick --number 7 --cut 120,160 --before 0 --months 12 --goods

  --months N          so many months (default 24)
  --goods             each good by itself as well, over the whole time and by who used it
  --brief             only who is alive at the end of each year
  --edits FILE        changes made on the way; `iso-run edits --help` says how they look
",
        setup_help!()
    ),
    run,
};

/// What kind of food something is. Seed for oil is food only for whoever has a press, and nobody makes a dinner of it.
const KINDS: [&str; 7] = ["corn", "oilseed", "oil", "roots", "sweet", "beasts", "drink"];

fn kinds(facts: &facts::Catalogue, food: &[f64]) -> Vec<Option<usize>> {
    let want = facts.want("food");
    let eaten = |g: GoodId| facts.goods[g].serves.iter().any(|s| Some(s.0) == want);
    let grown = |g: GoodId| facts.crops.iter().any(|(_, c)| c.gives.iter().any(|x| x.0 == g));
    let of = |g: GoodId, k: usize, is: &[Option<usize>]| facts.recipes.iter().any(|(_, r)| r.main() == g && r.takes.iter().max_by(|a, b| (facts.goods[a.0].weight_t * a.1).total_cmp(&(facts.goods[b.0].weight_t * b.1))).is_some_and(|t| is[t.0.index()] == Some(k)));
    let mut is: Vec<Option<usize>> = facts.goods.ids().map(|g| {
        let f = food[g.index()] / facts.goods[g].weight_t.max(1e-9);
        if f <= 0.0 { return None; }
        if !grown(g) { return if f > 8.0 { Some(2) } else { Some(5) }; }
        Some(if f > 8.0 { 2 } else if f < 1.5 { 3 } else if eaten(g) || facts.recipes.iter().any(|(_, r)| r.takes.iter().any(|t| t.0 == g) && food[r.main().index()] / facts.goods[r.main()].weight_t.max(1e-9) < 5.0 && eaten(r.main())) { 0 } else { 1 })
    }).collect();
    for _ in 0..3 { for g in facts.goods.ids() { if is[g.index()] == Some(5) && of(g, 0, &is) { is[g.index()] = Some(if food[g.index()] / facts.goods[g].weight_t.max(1e-9) < 1.0 { 6 } else { 0 }); } } }
    // Fruit, wine and sugar are liked, and nobody lives on them.
    let table = facts.want("table");
    for g in facts.goods.ids() {
        let likes = facts.goods[g].serves.iter().find(|s| Some(s.0) == table).map_or(0.0, |s| s.1);
        if is[g.index()] == Some(3) && (likes > 0.0 || !eaten(g)) || is[g.index()] == Some(5) && (of(g, 3, &is) || of(g, 4, &is)) { is[g.index()] = Some(4); }
    }
    is
}

type Lies = BTreeMap<String, Vec<f64>>;

/// Where everything lies, in measures.
fn lies(world: &World, facts: &facts::Catalogue) -> Lies {
    let mut out: Lies = BTreeMap::new();
    let goods = facts.goods.len();
    let mut put = |place: &str, g: GoodId, n: f64| out.entry(place.to_string()).or_insert_with(|| vec![0.0; goods])[g.index()] += n;
    for (_, s) in world.books().stores() { for (g, a) in &s.goods { put(world::kind(s.owner), *g, a.to_f64()); } }
    let by_name: BTreeMap<&str, GoodId> = facts.goods.iter().map(|(id, g)| (g.name.as_str(), id)).collect();
    for (t, _) in world.board().towns_alive() {
        for (name, x) in world.thinks(Party::Farms(t)) {
            let Some(rest) = name.strip_prefix("lies.") else { continue };
            for place in ["ricks", "lofts", "barn.own", "gate"] { if let Some(g) = rest.strip_prefix(place).and_then(|r| r.strip_prefix('.')).and_then(|n| by_name.get(n)) { put(place, *g, x); } }
        }
    }
    out
}

/// What has gone which way on the land since the beginning, by way and good.
fn ways(world: &World, facts: &facts::Catalogue) -> BTreeMap<String, Vec<f64>> {
    let mut out: BTreeMap<String, Vec<f64>> = BTreeMap::new();
    let by_name: BTreeMap<&str, GoodId> = facts.goods.iter().map(|(id, g)| (g.name.as_str(), id)).collect();
    for (t, _) in world.board().towns.iter() {
        for (name, x) in world.thinks(Party::Farms(t)) {
            let Some(rest) = name.strip_prefix("account.") else { continue };
            // The longest name of a way first: `reaped.own.wheat` is not `reaped` of an `own.wheat`.
            for way in ["reaped.own", "herds.own", "churned.own", "sown.stacks", "sown.store", "reaped", "herds", "lent", "bin", "fed", "teams", "slops", "bucket", "drowned", "churned", "made_up"] {
                if let Some(g) = rest.strip_prefix(way).and_then(|r| r.strip_prefix('.')).and_then(|n| by_name.get(n)) {
                    out.entry(way.to_string()).or_insert_with(|| vec![0.0; facts.goods.len()])[g.index()] += x;
                    break;
                }
            }
        }
    }
    out
}

struct Month {
    name: String,
    lies: Lies,
    /// Of this month.
    ways: Went,
    sums: Sums,
    alive: f64,
    hungry: f64,
    starving: f64,
    body: f64,
    needs: f64,
    meant: f64,
    had: f64,
    herds: BTreeMap<String, f64>,
    fields: [f64; 5],
    price: f64,
}

fn heads(world: &World) -> f64 { world.board().groups.iter().filter(|(_, g)| g.gone.is_none()).map(|(_, g)| f64::from(g.women + g.men + g.children)).sum() }

fn run(args: &mut Args) -> Result<(), String> {
    let setup = Setup::from(args)?;
    let months: usize = args.number("months", 24)?;
    let (each, brief) = (args.flag("goods"), args.flag("brief"));
    let edits = Edits::from(args)?;
    args.done()?;
    let facts = setup.facts.clone();
    let mut world = begin(&setup)?;
    let first = heads(&world);
    let live = |world: &mut World| {
        let due = edits.on(world.today() + 1, world);
        world.day(&due).map_err(|why| why_stopped(&why, &setup, world.board()))
    };
    if brief {
        let mut line = vec![format!("{first:.0}")];
        // The country is laid out on the evening before the first day.
        live(&mut world)?;
        for n in 1..=months {
            let now = world.today().month_count();
            while world.today().month_count() == now { live(&mut world)?; }
            if n % 6 == 0 { line.push(format!("{:.0}", heads(&world))); }
        }
        println!("alive at the beginning and every six months: {}", line.join(" "));
        return Ok(());
    }
    // The purses and barns of an old country are opened on its first days.
    world.listen(Some(Ear::default()));
    for _ in 0..3 { live(&mut world)?; }
    world.sums();
    let food = world.food_in();
    let kinds = kinds(&facts, &food);
    let corn: Vec<bool> = kinds.iter().map(|k| *k == Some(0)).collect();
    for (n, kind) in KINDS.iter().enumerate() { println!("{kind}: {}", facts.goods.iter().filter(|(g, _)| kinds[g.index()] == Some(n)).map(|(g, x)| format!("{} {:.2}", x.name, food[g.index()])).collect::<Vec<_>>().join(", ")); }
    println!("first prices, pounds for a million kilocalories: {}", dear(&world, &facts, &food));
    println!("fields on the first morning, hectares: {}", fields(&world, &facts));
    let begin_lies = lies(&world, &facts);
    let mut was = ways(&world, &facts);
    let mut list: Vec<Month> = Vec::new();
    let mut ripened = vec![(String::new(), turned(&world))];
    for _ in 0..months {
        let (now, name) = (world.today().month_count(), format!("{} {:02}", world.today().year(), world.today().month().0 + 1));
        while world.today().month_count() == now { live(&mut world)?; }
        let is = ways(&world, &facts);
        let mut went = is.clone();
        for (k, row) in &mut went { if let Some(old) = was.get(k) { row.iter_mut().zip(old).for_each(|(a, b)| *a -= b); } }
        was = is;
        let sums = booked(&mut world, facts.goods.len());
        let mut m = Month { name, lies: lies(&world, &facts), ways: went, sums, alive: heads(&world), hungry: 0.0, starving: 0.0, body: 0.0, needs: 0.0, meant: 0.0, had: 0.0, herds: BTreeMap::new(), fields: [0.0; 5], price: 0.0 };
        for (id, g) in world.board().groups.iter().filter(|(_, g)| g.gone.is_none()) {
            let n = f64::from(g.women + g.men + g.children);
            let of: BTreeMap<String, f64> = world.thinks(Party::Group(id)).into_iter().collect();
            let get = |k: &str| of.get(k).copied().unwrap_or(0.0);
            m.body += get("body") * n;
            m.needs += get("food.least");
            m.meant += get("food.plan");
            m.had += get("food.had");
            if g.hungry_months > 0.0 { m.hungry += n; }
            if get("body") < 0.7 { m.starving += n; }
        }
        for (t, _) in world.board().towns_alive() {
            for (k, x) in world.thinks(Party::Farms(t)) {
                if let Some(h) = k.strip_prefix("heads.").filter(|h| !h.ends_with(".families")) { *m.herds.entry(h.to_string()).or_default() += x; }
                for (n, name) in ["fields.meant", "fields.stand", "fields.opened", "fields.left", "fields.wait"].iter().enumerate() { if k == *name { m.fields[n] += x; } }
            }
        }
        // What a million kilocalories of the cheapest corn cost, as a mean of the towns.
        let towns: Vec<TownId> = world.board().towns_alive().map(|t| t.0).collect();
        m.price = towns.iter().filter_map(|t| facts.goods.ids().filter(|g| corn[g.index()]).filter_map(|g| world.board().wares[(*t, facts.ware(Ware::Good(g)))].price.map(|p| p.to_f64() / food[g.index()])).min_by(f64::total_cmp)).sum::<f64>() / towns.len().max(1) as f64;
        list.push(m);
        if list.len() % 12 == 0 { ripened.push((list[list.len() - 1].name.clone(), turned(&world))); }
        if list.len() % 3 == 0 { println!("prices at the end of {}, pounds for a million kilocalories: {}", list[list.len() - 1].name, dear(&world, &facts, &food)); }
        if list.len() % 3 == 0 { println!("{}", stalls(&world, &facts, &food)); }
        if list.len() % 3 == 0 { println!("{}", tables(&world, &facts, &food, &kinds, &list[list.len() - 1].name)); }
        if list.len() % 6 == 0 { println!("fields at the end of {}, hectares: {}", list[list.len() - 1].name, fields(&world, &facts)); }
    }
    plan(&world, &facts, &food, &corn, first);
    for (n, (title, before)) in ripened.iter().enumerate() { if n > 0 { println!("{}", bore(&facts, title, before, &ripened[n - 1].1)); } }
    beside(&world, &facts, &food, &list, first);
    let all = vec![true; corn.len()];
    table(&facts, &food, &all, "ALL FOOD", &begin_lies, &list, first);
    table(&facts, &food, &corn, "CORN AND WHAT IS GROUND OF IT", &begin_lies, &list, first);
    by_kind(&facts, &food, &kinds, &begin_lies, &list);
    people(&facts, &food, &kinds, &list);
    if each { goods(&facts, &food, &begin_lies, &list, first); }
    Ok(())
}

/// Who eats how much, and how much of each kind lies in his house: by what people live on, those who hold ground apart, in
/// town and out of it alike.
fn tables(world: &World, facts: &facts::Catalogue, food: &[f64], kinds: &[Option<usize>], name: &str) -> String {
    let mut rows: BTreeMap<String, ([f64; 7], [f64; 7])> = BTreeMap::new();
    for (id, g) in world.board().groups.iter().filter(|(_, g)| g.gone.is_none()) {
        let n = f64::from(g.women + g.men + g.children);
        let of: BTreeMap<String, f64> = world.thinks(Party::Group(id)).into_iter().collect();
        let get = |k: &str| of.get(k).copied().unwrap_or(0.0);
        let who = g.trade.map_or(format!("({:?})", g.lives_on).to_lowercase(), |t| facts.trades[t].name.clone());
        let row = rows.entry(who).or_default();
        for (a, x) in row.0.iter_mut().zip([n, get("food.least"), get("food.plan"), get("food.had"), get("body") * n, if g.hungry_months > 0.0 { n } else { 0.0 }, g.coin.to_f64()]) { *a += x; }
        for s in world.books().stores_of(Party::Group(id)) { for (good, a) in &world.books().store(s).goods { if let Some(k) = kinds[good.index()] { row.1[k] += a.to_f64() * food[good.index()]; } } }
    }
    let mut rows: Vec<_> = rows.into_iter().collect();
    rows.sort_by(|a, b| b.1.0[0].total_cmp(&a.1.0[0]).then(a.0.cmp(&b.0)));
    let mut out = format!("WHO EATS, end of {name}. Million kilocalories a head and year; what lies in their houses, a head\n  {:<16}{:>8}{:>8}{:>8}{:>8}{:>8}{:>8}{:>8} |{}\n", "", "heads", "least", "meant", "had", "body", "hungry", "coin", KINDS.map(|k| format!("{k:>8}")).concat());
    for (who, (r, lies)) in rows.iter().take(18) {
        let n = r[0].max(1.0);
        out += &format!("  {who:<16}{:>8.0}{:>8.2}{:>8.2}{:>8.2}{:>8.2}{:>8.0}{:>8.2} |{}\n", r[0], r[1] / n, r[2] / n, r[3] / n, r[4] / n, r[5], r[6] / n, lies.map(|x| format!("{:>8.3}", x / n)).concat());
    }
    out
}

/// What has turned ripe since the beginning, by crop and figure.
fn turned(world: &World) -> BTreeMap<(String, String), f64> {
    let mut out: BTreeMap<(String, String), f64> = BTreeMap::new();
    for (t, _) in world.board().towns.iter() {
        for (name, x) in world.thinks(Party::Farms(t)) {
            if let Some((what, crop)) = name.strip_prefix("turned.").and_then(|r| r.split_once('.')) { *out.entry((crop.to_string(), what.to_string())).or_default() += x; }
        }
    }
    out
}

/// What a hectare of each crop bore in the twelve months until then, beside what the facts have for it, and why it was less.
fn bore(facts: &facts::Catalogue, title: &str, now: &BTreeMap<(String, String), f64>, before: &BTreeMap<(String, String), f64>) -> String {
    let get = |crop: &str, what: &str| { let k = (crop.to_string(), what.to_string()); now.get(&k).copied().unwrap_or(0.0) - before.get(&k).copied().unwrap_or(0.0) };
    let mut rows: Vec<(f64, String)> = facts.crops.iter().filter_map(|(_, c)| {
        let ha = get(&c.name, "ha");
        (ha > 50.0).then(|| (ha, format!("  {:<16}{ha:>8.0}{:>8.2}{:>8.2}{:>8.2}{:>8.2}{:>8.2}{:>8.2}", c.name, get(&c.name, "tonnes") / ha, c.yields_t_ha, get(&c.name, "soil") / ha, get(&c.name, "again") / ha, get(&c.name, "tended") / ha, get(&c.name, "sky") / ha)))
    }).collect();
    rows.sort_by(|a, b| b.0.total_cmp(&a.0));
    format!("\nWHAT A HECTARE BORE in the twelve months to the end of {title}: hectares that turned ripe, tonnes on one, tonnes by the facts, what the soil would give on clean ground in a usual year; and the part left by the same crop coming again, by weeds, by the sky\n  {:<16}{:>8}{:>8}{:>8}{:>8}{:>8}{:>8}{:>8}\n{}", "", "ha", "t/ha", "facts", "soil", "again", "tended", "sky", rows.into_iter().take(16).map(|r| r.1 + "\n").collect::<String>())
}

/// Town by town: who is there and hungry, and at the stalls of the cheapest food what it costs, how much of it was offered, sold
/// and asked for in vain in a month, in million kilocalories for a head of the town in a year.
fn stalls(world: &World, facts: &facts::Catalogue, food: &[f64]) -> String {
    let want = facts.want("food");
    let mut out = String::from("AT THE STALLS: pounds for a million kilocalories; offered, sold and asked for in vain in a month, million kilocalories a head at a year's pace\n");
    for (t, line) in world.board().towns_alive() {
        let (mut heads, mut hungry) = (0.0f64, 0.0f64);
        for (_, g) in world.board().groups.iter().filter(|(_, g)| g.gone.is_none() && g.town == t) {
            let n = f64::from(g.women + g.men + g.children);
            heads += n;
            if g.hungry_months > 0.0 { hungry += n; }
        }
        let a_head = |a: ByMonth<Amount>, g: GoodId| a.a_year().0 * food[g.index()] / heads.max(1.0);
        let mut rows: Vec<(f64, String)> = facts.goods.iter().filter(|(g, x)| food[g.index()] > 0.0 && x.serves.iter().any(|s| Some(s.0) == want)).filter_map(|(g, x)| {
            let l = &world.board().wares[(t, facts.ware(Ware::Good(g)))];
            let p = l.price?.to_f64() / food[g.index()];
            Some((p, format!("{} {p:.2}: {:.2} {:.2} {:.2}", x.name, a_head(l.offered, g), a_head(l.sold, g), a_head(l.lacking(), g))))
        }).collect();
        rows.sort_by(|a, b| a.0.total_cmp(&b.0));
        out += &format!("  {:<14}{heads:>7.0} people, {hungry:>6.0} hungry: {}\n", line.name, rows.iter().take(14).map(|r| r.1.as_str()).collect::<Vec<_>>().join("; "));
    }
    out
}

/// What a million kilocalories of each thing costs that somebody eats, as a mean of the towns that sell it.
fn dear(world: &World, facts: &facts::Catalogue, food: &[f64]) -> String {
    let want = facts.want("food");
    let mut rows: Vec<(f64, usize, &str)> = facts.goods.iter().filter(|(g, x)| food[g.index()] > 0.0 && (x.serves.iter().any(|s| Some(s.0) == want) || facts.crops.iter().any(|(_, c)| c.gives.iter().any(|y| y.0 == *g)))).filter_map(|(g, x)| {
        let list: Vec<f64> = world.board().towns_alive().filter_map(|(t, _)| world.board().wares[(t, facts.ware(Ware::Good(g)))].price).map(|p| p.to_f64() / food[g.index()]).collect();
        (!list.is_empty()).then(|| (list.iter().sum::<f64>() / list.len() as f64, list.len(), x.name.as_str()))
    }).collect();
    rows.sort_by(|a, b| a.0.total_cmp(&b.0));
    rows.iter().map(|(p, n, name)| format!("{name} {p:.2} ({n})")).collect::<Vec<_>>().join(", ")
}

/// What stands or is meant to stand on the fields.
fn fields(world: &World, facts: &facts::Catalogue) -> String {
    let mut crops: BTreeMap<CropId, f64> = BTreeMap::new();
    for (_, t) in world.board().tracts.iter() { for (c, ha) in &t.crops { *crops.entry(*c).or_default() += f64::from(*ha); } }
    let mut crops: Vec<_> = crops.into_iter().filter(|c| c.1 >= 1.0).collect();
    crops.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    crops.iter().map(|(c, ha)| format!("{} {ha:.0}", facts.crops[*c].name)).collect::<Vec<_>>().join(", ")
}

/// What lies there and what is eaten by kinds of food.
fn by_kind(facts: &facts::Catalogue, food: &[f64], kinds: &[Option<usize>], begins: &Lies, list: &[Month]) {
    let _ = facts;
    let of = |rows: &mut dyn Iterator<Item = &Vec<f64>>| {
        let mut sum = [0.0f64; 7];
        for row in rows { for (g, n) in row.iter().enumerate() { if let Some(k) = kinds[g] { sum[k] += n * food[g] / 1000.0; } } }
        sum
    };
    println!("\nBY KINDS, thousand million kilocalories: what lies there at the end of the month | what was brought in from fields and herds | what was eaten | what rotted");
    println!("  {:<8}{} |{} |{} |{}", "", KINDS.map(|k| format!("{k:>8}")).concat(), KINDS.map(|k| format!("{k:>8}")).concat(), KINDS.map(|k| format!("{k:>8}")).concat(), KINDS.map(|k| format!("{k:>8}")).concat());
    let text = |s: [f64; 7]| s.map(|x| format!("{x:>8.1}")).concat();
    println!("  {:<8}{}", "begins", text(of(&mut begins.values())));
    let (mut brought, mut eaten, mut rots) = ([0.0f64; 7], [0.0f64; 7], [0.0f64; 7]);
    for (n, m) in list.iter().enumerate() {
        let comes = of(&mut m.ways.iter().filter(|w| matches!(w.0.as_str(), "reaped" | "reaped.own" | "herds" | "herds.own")).map(|w| w.1));
        let eats = of(&mut m.sums.iter().filter(|s| s.0.1 == "eaten").map(|s| s.1));
        let rot = of(&mut m.sums.iter().filter(|s| s.0.1 == "spoiled").map(|s| s.1));
        println!("  {:<8}{} |{} |{} |{}", m.name, text(of(&mut m.lies.values())), text(comes), text(eats), text(rot));
        for k in 0..7 { (brought[k], eaten[k], rots[k]) = (brought[k] + comes[k], eaten[k] + eats[k], rots[k] + rot[k]); }
        if (n + 1) % 12 == 0 {
            println!("  year {:<3}{} |{} |{} |{}", (n + 1) / 12, " ".repeat(56), text(brought), text(eaten), text(rots));
            (brought, eaten, rots) = ([0.0; 7], [0.0; 7], [0.0; 7]);
        }
    }
}

/// Good by good: what a year of the plan brings in and uses, and what the first and the second year did.
fn beside(world: &World, facts: &facts::Catalogue, food: &[f64], list: &[Month], first: f64) {
    let heads: Vec<f64> = world.board().towns.iter().map(|(_, t)| f64::from(t.everybody())).collect();
    let now: f64 = heads.iter().sum::<f64>().max(1.0);
    let goods = facts.goods.len();
    let (mut makes, mut homes) = (vec![0.0f64; goods], vec![0.0f64; goods]);
    for (y, h) in world.planned().iter().zip(&heads) {
        let h = h * first / now;
        for (g, n) in &y.makes { makes[g.index()] += n.0; }
        for f in &y.folk { for (g, n) in &f.uses { homes[g.index()] += n.0 * f.share * h; } }
    }
    let year = |from: usize, which: &dyn Fn(&str, &str, f64) -> bool, g: usize| list.iter().skip(from).take(12).flat_map(|m| &m.sums).filter(|(k, r)| which(k.0, &k.1, r[g])).map(|(_, r)| r[g]).sum::<f64>();
    println!("\nPLAN AND LIFE, thousand million kilocalories a year: what comes about (in life what came into a store), and what homes use");
    println!("  {:<18}{:>9}{:>9}{:>9} |{:>9}{:>9}{:>9}", "", "plan", "year 1", "year 2", "plan", "year 1", "year 2");
    let mut rows: Vec<(f64, String)> = Vec::new();
    for (id, good) in facts.goods.iter().filter(|(g, _)| food[g.index()] > 0.0) {
        let g = id.index();
        let k = food[g] / 1000.0;
        let comes = |from: usize| year(from, &|_, why, n| n > 0.0 && matches!(why, "grown" | "made"), g) * k;
        let eats = |from: usize| -year(from, &|who, why, n| who == "people" && n < 0.0 && matches!(why, "eaten" | "burnt" | "usedup"), g) * k;
        let row = [makes[g] * k, comes(0), comes(12), homes[g] * k, eats(0), eats(12)];
        let size = row.iter().fold(0.0, |a, b| f64::max(a, *b));
        if size > 0.3 { rows.push((size, format!("  {:<18}{:>9.1}{:>9.1}{:>9.1} |{:>9.1}{:>9.1}{:>9.1}", good.name, row[0], row[1], row[2], row[3], row[4], row[5]))); }
    }
    rows.sort_by(|a, b| b.0.total_cmp(&a.0));
    for r in rows { println!("{}", r.1); }
}

/// What the plan of the first day has for a year.
fn plan(world: &World, facts: &facts::Catalogue, food: &[f64], corn: &[bool], first: f64) {
    let mut rows: BTreeMap<&str, [f64; 2]> = BTreeMap::new();
    let mut eats: BTreeMap<GoodId, f64> = BTreeMap::new();
    let mut takes: BTreeMap<String, [f64; 2]> = BTreeMap::new();
    let people: f64 = first;
    let mut put = |what: &'static str, g: GoodId, n: f64| {
        let row = rows.entry(what).or_default();
        row[0] += n * food[g.index()] / 1000.0;
        if corn[g.index()] { row[1] += n * food[g.index()] / 1000.0; }
    };
    let first_heads: Vec<f64> = world.board().towns.iter().map(|(_, t)| f64::from(t.everybody())).collect();
    let now: f64 = first_heads.iter().sum::<f64>().max(1.0);
    for (y, h) in world.planned().iter().zip(&first_heads) {
        // The towns have other numbers by now; the shares are those of the first day.
        let h = h * people / now;
        let mut homes: BTreeMap<GoodId, f64> = BTreeMap::new();
        for f in &y.folk { for (g, n) in &f.uses { *homes.entry(*g).or_default() += n.0 * f.share * h; } }
        let mut works: BTreeMap<GoodId, f64> = BTreeMap::new();
        let mut made: BTreeMap<GoodId, f64> = BTreeMap::new();
        for w in &y.work {
            let r = &facts.recipes[w.recipe];
            for (g, n) in &w.takes { *works.entry(*g).or_default() += n * w.runs.0; }
            for (g, n) in &r.makes { *made.entry(*g).or_default() += n * w.runs.0; }
            let sum: f64 = r.makes.iter().map(|(g, n)| n * w.runs.0 * food[g.index()]).sum::<f64>() - w.takes.iter().map(|(g, n)| n * w.runs.0 * food[g.index()]).sum::<f64>();
            let of_corn: f64 = w.takes.iter().filter(|t| corn[t.0.index()]).map(|(g, n)| n * w.runs.0 * food[g.index()]).sum();
            if sum.abs() + of_corn > 0.0 {
                let row = takes.entry(format!("{}{}", r.name, if w.place == WorkPlace::Home { " (home)" } else { "" })).or_default();
                (row[0], row[1]) = (row[0] + sum / 1000.0, row[1] + of_corn / 1000.0);
            }
        }
        for (g, n) in &homes { put("homes eat and burn", *g, *n); *eats.entry(*g).or_default() += n; }
        for (g, n) in &works { put("works and benches take", *g, *n); }
        for (g, n) in &made { put("works and benches make", *g, *n); }
        for (g, n) in &y.uses { put("all that is used", *g, n.0); let known = homes.get(g).copied().unwrap_or(0.0) + works.get(g).copied().unwrap_or(0.0); put("used by nobody named: teams, menders, carts", *g, (n.0 - known).max(0.0)); }
        for (g, n) in &y.makes { put("all that comes about", *g, n.0); put("off the land, seed and feed of its own beasts taken off", *g, (n.0 - made.get(g).copied().unwrap_or(0.0)).max(0.0)); }
        for (g, n) in &y.land { put("asked of the land", *g, n.0); }
    }
    println!("\nTHE PLAN OF THE FIRST DAY, a year, thousand million kilocalories (and of that corn); a head in brackets");
    for (k, [a, c]) in &rows { println!("  {k:<58}{a:>9.1} ({c:.1})   [{:.3} ({:.3})]", a * 1000.0 / people, c * 1000.0 / people); }
    let mut eats: Vec<(GoodId, f64)> = eats.into_iter().filter(|e| food[e.0.index()] > 0.0).collect();
    eats.sort_by(|a, b| (b.1 * food[b.0.index()]).total_cmp(&(a.1 * food[a.0.index()])));
    println!("  homes use, million kilocalories a head and year: {}", eats.iter().take(24).map(|(g, n)| format!("{} {:.3}", facts.goods[*g].name, n * food[g.index()] / people)).collect::<Vec<_>>().join(", "));
    let mut takes: Vec<_> = takes.into_iter().collect();
    takes.sort_by(|a, b| b.1[1].total_cmp(&a.1[1]).then(a.0.cmp(&b.0)));
    println!("  what is made of food: takes in corn, and what is left more or less: {}", takes.iter().take(24).map(|(k, [d, c])| format!("{k} {c:.1} ({d:+.1})")).collect::<Vec<_>>().join(", "));
    let lies = world.planned().iter().fold([0.0f64; 5], |a, y| { let l = &y.lies; [a[0] + l.plough, a[1] + l.sown, a[2] + l.meadow, a[3] + l.grass, a[4] + l.trees] });
    println!("  hectares: plough {:.0}, sown {:.0}, meadow {:.0}, grass {:.0}, trees {:.0}", lies[0], lies[1], lies[2], lies[3], lies[4]);
    println!("  what its farmers grow is off what is wanted of them by {:.0} in 100, by worth", world.past().off * 100.0);
}

const PLACES: [(&str, &str); 11] = [("ricks", "ricks"), ("lofts", "lofts"), ("barn.own", "stacks"), ("gate", "gate"), ("farms", "farms"), ("people", "homes"), ("merchants", "merch."), ("works", "works"), ("firms", "firms"), ("projects", "sites"), ("councils", "halls")];

fn table(facts: &facts::Catalogue, food: &[f64], which: &[bool], title: &str, begins: &Lies, list: &[Month], first: f64) {
    let _ = facts;
    let kcal = |row: &[f64]| row.iter().zip(food).zip(which).filter(|x| *x.1).map(|((n, f), _)| n * f).sum::<f64>() / 1000.0;
    let lie = |l: &Lies, place: &str| l.get(place).map_or(0.0, |r| kcal(r));
    let whole = |l: &Lies| l.values().map(|r| kcal(r)).sum::<f64>();
    println!("\n{title}, thousand million kilocalories. What lies there at the end of the month ({:.0} people at first; 1 is {:.4} million kilocalories a head of them)", first, 1000.0 / first);
    println!("  {:<8}{:>8}{}", "", "all", PLACES.map(|p| format!("{:>8}", p.1)).concat());
    let line = |name: &str, l: &Lies| println!("  {name:<8}{:>8.1}{}", whole(l), PLACES.map(|p| format!("{:>8.1}", lie(l, p.0))).concat());
    line("begins", begins);
    for m in list { line(&m.name, &m.lies); }
    println!("{title}: what came and went. `off`: what the account does not explain, on the land and in the stores");
    println!("  {:<8}{:>8}{:>8}{:>8}{:>8} |{:>8}{:>8}{:>8}{:>8}{:>8} |{:>8}{:>8}{:>8}{:>8} |{:>8}{:>8}{:>8}{:>8} |{:>8}{:>8}{:>8}", "", "reaped", "ownrpd", "herds", "yards", "sown", "beasts", "ownbst", "teams", "slops", "dairy", "works", "benches", "others", "rotfarm", "rothome", "rotmrch", "rotwork", "eaten", "offland", "offbook");
    let mut before = begins;
    let mut total = [0.0f64; 20];
    let mut half = [0.0f64; 20];
    for (n, m) in list.iter().enumerate() {
        let way = |k: &str| m.ways.get(k).map_or(0.0, |r| kcal(r));
        let sum = |f: &dyn Fn(&str, &str) -> bool| m.sums.iter().filter(|(k, _)| f(k.0, &k.1)).map(|(_, r)| kcal(r)).sum::<f64>();
        let eaten = sum(&|_, why| why == "eaten");
        let grown = sum(&|_, why| why == "grown");
        let rot = |who: &str| sum(&|w, why| w == who && why == "spoiled");
        let rots: [f64; 3] = [rot("farms"), rot("people"), rot("merchants")];
        let rest = sum(&|_, why| why == "spoiled") - rots.iter().sum::<f64>();
        let farms_made = sum(&|who, why| who == "farms" && why == "made");
        let works = sum(&|who, why| matches!(who, "works" | "firms") && why != "spoiled" && why != "eaten");
        let benches = sum(&|who, why| who == "people" && why == "made");
        let farms_used = sum(&|who, why| who == "farms" && why == "usedup");
        let explained = way("sown.store") + way("lent") + way("fed") + way("teams") + way("slops") + way("churned");
        let [offland, offbook] = off(&m.ways, &m.sums, before, &m.lies, &kcal);
        let books = sum(&|_, _| true);
        let known = eaten + grown + sum(&|_, why| why == "spoiled") + farms_made + works + benches + farms_used;
        let others = books - known - (farms_used + explained) * 0.0;
        let row = [
            way("reaped"), way("reaped.own"), way("herds") + way("herds.own"), farms_made,
            -(way("sown.stacks") + way("sown.store")), -way("fed"), -way("bin"), -way("teams"), -way("slops"),
            way("made_up") - way("churned") + way("churned.own"), works, benches, others + farms_used + explained,
            rots[0] - way("drowned"), rots[1], rots[2], rest, eaten, offland, offbook,
        ];
        show(&m.name, &row);
        for (k, x) in row.iter().enumerate() { total[k] += x; half[k] += x; }
        if (n + 1) % 12 == 0 { show(&format!("year {}", (n + 1) / 12), &half); half = [0.0; 20]; }
        before = &m.lies;
    }
    let change = list.last().map_or(0.0, |m| whole(&m.lies)) - whole(begins);
    println!("  all together {:+.1}, and there is {change:+.1} more than at first", total.iter().sum::<f64>());
}

type Went = BTreeMap<String, Vec<f64>>;
type Sums = BTreeMap<(&'static str, String), Vec<f64>>;

/// What the account does not explain of the change between two days: of what lies on the land, in no book, and of what lies in
/// the stores.
fn off(ways: &Went, sums: &Sums, before: &Lies, after: &Lies, kcal: &dyn Fn(&[f64]) -> f64) -> [f64; 2] {
    let way = |k: &str| ways.get(k).map_or(0.0, |r| kcal(r));
    let grown: f64 = sums.iter().filter(|(k, _)| k.1 == "grown").map(|(_, r)| kcal(r)).sum();
    let books: f64 = sums.values().map(|r| kcal(r)).sum();
    let whole = |l: &Lies| l.values().map(|r| kcal(r)).sum::<f64>();
    let outside = |l: &Lies| ["ricks", "lofts", "barn.own", "gate"].iter().map(|p| l.get(*p).map_or(0.0, |r| kcal(r))).sum::<f64>();
    let (land, stores) = (outside(after) - outside(before), whole(after) - outside(after) - whole(before) + outside(before));
    let came = way("reaped") + way("reaped.own") + way("herds") + way("herds.own") + way("made_up") + way("churned.own") + way("lent") - way("sown.stacks") - way("bin") - way("drowned") - grown;
    [land - came, stores - books]
}

fn booked(world: &mut World, goods: usize) -> Sums {
    let mut sums: Sums = BTreeMap::new();
    for ((who, why, g), n) in world.sums() { sums.entry((who, why)).or_insert_with(|| vec![0.0; goods])[g.index()] += n; }
    sums
}

/// Lives so many days and draws up the account of all food in them: what was eaten, and what nobody can say of it where it
/// went, in million kilocalories. For the smoke tests.
pub(super) fn drawn_up(world: &mut World, facts: &facts::Catalogue, days: i32) -> Result<[f64; 3], String> {
    let food = world.food_in();
    let kcal = |row: &[f64]| row.iter().zip(&food).map(|(n, f)| n * f).sum::<f64>();
    world.sums();
    let (lay, had) = (lies(world, facts), ways(world, facts));
    for _ in 0..days { world.day(&[]).map_err(|why| format!("{why:?}"))?; }
    let mut went = ways(world, facts);
    for (k, row) in &mut went { if let Some(old) = had.get(k) { row.iter_mut().zip(old).for_each(|(a, b)| *a -= b); } }
    let sums = booked(world, facts.goods.len());
    let eaten: f64 = sums.iter().filter(|(k, _)| k.1 == "eaten").map(|(_, r)| -kcal(r)).sum();
    let [land, stores] = off(&went, &sums, &lay, &lies(world, facts), &kcal);
    Ok([eaten, land, stores])
}

fn show(name: &str, r: &[f64; 20]) {
    let c = |x: f64| format!("{x:>8.1}");
    println!("  {name:<8}{}{}{}{} |{}{}{}{}{} |{}{}{}{} |{}{}{}{} |{}{}{}", c(r[0]), c(r[1]), c(r[2]), c(r[3]), c(r[4]), c(r[5]), c(r[6]), c(r[7]), c(r[8]), c(r[9]), c(r[10]), c(r[11]), c(r[12]), c(r[13]), c(r[14]), c(r[15]), c(r[16]), c(r[17]), c(r[18]), c(r[19]));
}

/// Mouths, what they need, mean and have, by kinds of food.
fn people(facts: &facts::Catalogue, food: &[f64], kinds: &[Option<usize>], list: &[Month]) {
    println!("\nPEOPLE. Million kilocalories a head at a year's pace: `least` that keeps a body, `meant` by the purses, `had` as they felt it, `eaten` out of the books, and of that by kinds. `body` 1 is the least; `thin` under 0.7; pounds for a million kilocalories of the cheapest corn");
    println!("  {:<8}{:>9}{:>9}{:>9}{:>7}{:>7}{:>7}{:>7}{:>7} |{}{:>9} | hectares meant, stand, left; heads", "", "alive", "hungry", "thin", "body", "least", "meant", "had", "eaten", KINDS.map(|k| format!("{k:>8}")).concat(), "lb/Mkcal");
    for m in list {
        let pace = rate::MONTHS_IN_YEAR / m.alive.max(1.0);
        let mut by = [0.0f64; 7];
        for (_, row) in m.sums.iter().filter(|s| s.0.1 == "eaten") { for (g, _) in facts.goods.iter() { if let Some(k) = kinds[g.index()] { by[k] -= row[g.index()] * food[g.index()] * pace; } } }
        let mut herds: Vec<_> = m.herds.iter().filter(|h| !h.0.contains('.')).collect();
        herds.sort_by(|a, b| b.1.total_cmp(a.1));
        println!("  {:<8}{:>9.0}{:>9.0}{:>9.0}{:>7.2}{:>7.2}{:>7.2}{:>7.2}{:>7.2} |{}{:>9.2} | {:.0} {:.0} {:.0}; {}", m.name, m.alive, m.hungry, m.starving, m.body / m.alive.max(1.0), m.needs / m.alive.max(1.0), m.meant / m.alive.max(1.0), m.had / m.alive.max(1.0), by.iter().sum::<f64>(), by.map(|x| format!("{x:>8.3}")).concat(), m.price, m.fields[0], m.fields[1], m.fields[3], herds.iter().map(|(k, x)| format!("{k} {x:.0}")).collect::<Vec<_>>().join(", "));
    }
}

/// Each good over the whole time.
fn goods(facts: &facts::Catalogue, food: &[f64], begins: &Lies, list: &[Month], first: f64) {
    for (from, to) in (0..list.len()).step_by(12).map(|n| (n, (n + 12).min(list.len()))) {
        println!("\nEACH GOOD, {} to {}, thousand million kilocalories: lay there > lies there; and what came and went (bucket: of what spoiled, that which beasts still ate)", list[from].name, list[to - 1].name);
        let mut rows: Vec<(f64, String)> = Vec::new();
        for (g, good) in facts.goods.iter().filter(|(g, _)| food[g.index()] > 0.0) {
            let k = food[g.index()] / 1000.0;
            let lay = |l: &Lies| l.values().map(|r| r[g.index()]).sum::<f64>() * k;
            let a = if from == 0 { lay(begins) } else { lay(&list[from - 1].lies) };
            let mut by: BTreeMap<String, f64> = BTreeMap::new();
            for m in &list[from..to] {
                for (way, r) in &m.ways { *by.entry(way.clone()).or_default() += r[g.index()] * k; }
                for ((who, why), r) in &m.sums { *by.entry(format!("{who} {why}")).or_default() += r[g.index()] * k; }
            }
            let size = by.values().map(|x| x.abs()).fold(a, f64::max);
            let mut by: Vec<_> = by.into_iter().filter(|x| x.1.abs() > 0.05).collect();
            by.sort_by(|a, b| b.1.abs().total_cmp(&a.1.abs()).then(a.0.cmp(&b.0)));
            if size > 0.05 { rows.push((size, format!("  {:<18}{a:>8.1} >{:>8.1}  {}", good.name, lay(&list[to - 1].lies), by.iter().map(|(k, x)| format!("{k} {x:+.1}")).collect::<Vec<_>>().join(", ")))); }
        }
        rows.sort_by(|a, b| b.0.total_cmp(&a.0));
        for r in rows { println!("{}", r.1); }
    }
    let _ = first;
}
