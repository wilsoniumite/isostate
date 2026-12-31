//! Hunger beside corn: month by month, in which towns people go hungry, what the cheapest food costs there and what it
//! would cost if somebody brought it from the town in reach where it lies cheapest, and how much was brought.
//!
//! Whoever is hungry where corn costs no more than bringing it would has no coin for it, and no merchant can help him. Where it
//! costs more somebody could have brought it, and that would feed those who have the coin for it at the lower price. Many have not, so
//! the hungry are counted by their purses too: half of those who starved beside dear corn in 1750 to 1752 had not a week's bread in it at either price.

use super::Command;
use super::args::Args;
use super::figures;
use super::names::{self, written};
use super::run::{begin, why_stopped};
use super::setup::{Setup, setup_help};
use base::*;
use facts::Ware;
use std::collections::BTreeMap;
use world::{Says, World};

pub(crate) const DEARTH: Command = Command {
    name: "dearth",
    short: "hunger beside corn: who is hungry in which town, and what bread costs there and in the next one",
    help: concat!(
        "
iso-run dearth: lives a region and says once a month in which towns people go hungry, what a million kilocalories
of the cheapest food cost there, and what they would cost if they were bought where they are cheapest in reach and
brought there, freight, waste, waiting and the merchant's work paid. Whoever is hungry at a price that bringing it
would not lower is short of coin and not of a merchant; and so is whoever has less than a week of bread in the purse
even at the lower price, wherever he lives: of those a line of its own tells at the end of the year. Food that comes and goes is that of merchants, in days' food of the
whole town. At the end of a year it adds up the hungry months of both kinds, and says how many merchants gave up, and why.

  iso-run dearth --quick --number 5 --cut 120,160 --before 0 --luck 2 --to 1754
  iso-run dearth --quick --number 5 --cut 120,160 --before 0 --luck 2 --to 1752 --day Cuthfork --since 1751-06

  --to YEAR           lives until the end of the year before it (default 1752)
  --least N           leaves out towns with fewer hungry people (default 200)
  --day TOWN          follows that town: a line a day, and what each merchant says on the market day of the food that
                      it would pay best to bring
  --since YEAR-MONTH  begins with that then (default: the first day)
",
        setup_help!()
    ),
    run,
};

/// By how much bread has to be dearer than bringing it would make it before anybody can say that nobody brings it: a merchant
/// adds as much for the risk.
const OPEN: f64 = 1.15;

/// Food in a town, in pounds for a million kilocalories.
pub(crate) struct Bread {
    /// The cheapest kind of which enough is sold to live on, and what that costs.
    pub here: Option<(GoodId, f64)>,
    /// What it would cost to bring, of all kinds that lie in reach: what, from where, what it costs there and landed, and how much of it
    /// a week would bring the prices together, in days' food of this town.
    pub brought: Option<(GoodId, TownId, f64, f64, f64)>,
}

pub(crate) fn bread(world: &World, food: &[f64], needs: f64, town: TownId) -> Bread {
    let (board, facts) = (world.board(), world.facts());
    let line = |t: TownId, g: GoodId| &board.wares[(t, facts.ware(Ware::Good(g)))];
    let lasting = || facts.goods.iter().filter(|(g, x)| food[g.index()] > 0.0 && x.spoils_a_day < 0.01).map(|(g, _)| g);
    // A day's food of a twentieth of the town in a week.
    let some = |t: TownId, g: GoodId| line(t, g).sold.to_f64().0 * food[g.index()] * rate::WEEK / rate::MONTH > needs * 0.05;
    let here = lasting().filter(|g| some(town, *g)).filter_map(|g| Some((g, line(town, g).price?.to_f64() / food[g.index()]))).min_by(|a, b| a.1.total_cmp(&b.1));
    let mut brought: Option<(GoodId, TownId, f64, f64, f64)> = None;
    for g in lasting() {
        for (from, _) in board.towns_alive().filter(|t| t.0 != town) {
            // Half a day's food a week has to be for sale there, and at the price of the last market if that is higher: what a crumb went for
            // that is gone feeds nobody.
            let l = line(from, g);
            if l.offered.to_f64().0 * food[g.index()] * rate::WEEK / rate::MONTH < needs * 0.5 { continue; }
            let Some(b) = world.gap_between(g, from, town) else { continue };
            let f = food[g.index()];
            let costs = l.price.map_or(b.here, |p| p.to_f64().max(b.here));
            let lands = (costs + b.way.iter().sum::<f64>()) / f;
            if lands.is_finite() && brought.is_none_or(|x| lands < x.3) { brought = Some((g, from, costs / f, lands, b.had.min(b.taken) * f / needs.max(1e-9))); }
        }
    }
    Bread { here, brought }
}

/// Heads, hungry, starving, coin of the hungry, and what a day's least food is for all of them, in millions of kilocalories.
#[derive(Clone, Copy, Default)]
struct Folk { heads: f64, hungry: f64, starving: f64, coin: f64, needs: f64 }

fn folk(world: &World) -> BTreeMap<TownId, Folk> {
    let mut out: BTreeMap<TownId, Folk> = BTreeMap::new();
    for (id, g) in world.board().groups_alive() {
        let n = f64::from(g.women + g.men + g.children);
        let f = out.entry(g.town).or_default();
        f.heads += n;
        f.needs += n * 0.6 / rate::YEAR;
        if g.hungry_months > 0.0 {
            f.hungry += n;
            f.coin += g.coin.to_f64();
            if world.thinks(Party::Group(id)).iter().any(|t| t.0 == "body" && t.1 < 0.8) { f.starving += n; }
        }
    }
    out
}

/// How many of the hungry in a town have not a week of bread in the purse, at so many pounds for a million kilocalories.
fn penniless(world: &World, town: TownId, price: f64) -> f64 {
    let hungry = world.board().groups_alive().filter(|(_, g)| g.town == town && g.hungry_months > 0.0);
    hungry.map(|(_, g)| (f64::from(g.women + g.men + g.children), g.coin.to_f64())).filter(|(n, coin)| *coin < n * 0.6 * rate::WEEK_IN_YEARS * price).map(|x| x.0).sum()
}

/// Days of food for the town that merchants brought in the last month, and carried off; that lies in all stores, with merchants and with
/// families; and of what was sold there in a month to others than merchants, how many in 100 were only to lie in a house.
pub(crate) fn moves(world: &World, food: &[f64], town: TownId, needs: f64) -> [f64; 6] {
    let mut out = [0.0; 6];
    let (mut sold, mut kept) = (0.0, 0.0);
    for (g, _) in world.facts().goods.iter().filter(|(g, x)| food[g.index()] > 0.0 && x.spoils_a_day < 0.01) {
        let l = &world.board().wares[(town, world.facts().ware(Ware::Good(g)))];
        // Without what merchants bought: that is on its way to somebody.
        (sold, kept) = (sold + (l.sold - l.carried).at_least_none().to_f64().0 * food[g.index()], kept + (l.kept - l.carried).at_least_none().to_f64().0 * food[g.index()]);
    }
    out[5] = 100.0 * kept / f64::max(sold, 1e-9);
    for f in &world.board().flows {
        let much = f.a_month.to_f64().0 * food[f.good.index()] / needs.max(1e-9);
        if f.to == town { out[0] += much; } else if f.from == town { out[1] += much; }
    }
    for (_, s) in world.books().stores().filter(|(_, s)| s.town == town) {
        let much: f64 = s.goods.iter().map(|(g, a)| food[g.index()] * a.to_f64()).sum::<f64>() / needs.max(1e-9);
        out[2] += much;
        match s.owner { Party::Merchant(_) => out[3] += much, Party::Group(_) => out[4] += much, _ => {} }
    }
    out
}

fn run(args: &mut Args) -> Result<(), String> {
    let setup = Setup::from(args)?;
    let to: i32 = args.number("to", 1752)?;
    let least: f64 = args.number("least", 200.0)?;
    let follow = args.text("day")?;
    let since = args.text("since")?.map(|t| names::day(&t).map_err(|e| format!("--since {t}: {e}"))).transpose()?.unwrap_or(Day(i32::MIN));
    args.done()?;
    let mut world = begin(&setup)?;
    let food: Vec<f64> = world.eaten_at_home().iter().zip(world.food_in()).map(|(home, table)| if *home > 0.0 { table } else { 0.0 }).collect();
    // One that is founded on the way is followed from then on.
    let mut town = None;
    let last = names::day(&to.to_string()).unwrap_or(Day(0));
    // Hungry months of the year: where bread would be cheaper if it were brought, where it would not, and where there is none in reach.
    let mut poor = 0.0f64;
    let (mut sums, mut worst, mut ended, mut sent, mut all, mut both) = ([0.0f64; 3], (0.0f64, Day(0)), BTreeMap::<String, u32>::new(), 0.0f64, [0.0f64; 4], 0.0f64);
    println!("\npounds for a million kilocalories of the cheapest food that lasts; what comes, goes and lies is in days' food of the whole town\n{:<12}{:<14}{:>8}{:>8}{:>8}{:>7} |{:>7} {:<14}|{:>7}{:>7} {:<30}{:>6} |{:>6}{:>6}{:>6}{:>6}{:>6}{:>6}", "", "town", "people", "hungry", "body.8", "coin", "costs", "", "lands", "there", "", "takes", "came", "went", "lies", "shops", "homes", "to lie");
    while world.today() + 1 < last {
        let paper = world.day(&[]).map_err(|why| why_stopped(&why, &setup, world.board()))?;
        let today = world.today();
        for h in &paper.happenings {
            if let Some(b) = h.because.as_ref().filter(|b| b.word.0.starts_with("merchant.house.ended")) { *ended.entry(b.word.0.trim_start_matches("merchant.house.ended.").to_string()).or_default() += 1; }
        }
        if let (None, Some(n)) = (town, &follow) { town = figures::town(world.board(), n); }
        if let Some(town) = town.filter(|_| today >= since) {
            one_day(&world, &food, town);
            if (today + 1).date().day == 1 { carts(&world, &food, town); }
        }
        if (today + 1).date().day != 1 { continue; }
        let folk = folk(&world);
        let hungry: f64 = folk.values().map(|f| f.hungry).sum();
        if hungry > worst.0 { worst = (hungry, today); }
        sent += world.board().flows.iter().map(|f| f.a_month.to_f64().0 * food[f.good.index()]).sum::<f64>();
        // How dear bread is for everybody, and by how much dearer than if somebody brought it.
        for (t, f) in &folk {
            let b = bread(&world, &food, f.needs, *t);
            let Some((_, here)) = b.here else { continue };
            let over = b.brought.map_or(0.0, |b| (here / b.3 - 1.0).max(0.0));
            for (sum, x) in all.iter_mut().zip([f.heads, f.heads * here, f.heads * over, if over > OPEN - 1.0 { f.heads } else { 0.0 }]) { *sum += x; }
        }
        let mut rows: Vec<_> = folk.iter().filter(|(_, f)| f.hungry >= least).collect();
        rows.sort_by(|a, b| b.1.hungry.total_cmp(&a.1.hungry));
        for (n, (t, f)) in rows.iter().enumerate() {
            let b = bread(&world, &food, f.needs, **t);
            let kind = match (&b.here, &b.brought) { (_, None) => 2, (None, Some(_)) => 0, (Some(h), Some(b)) => usize::from(h.1 <= b.3 * OPEN) };
            sums[kind] += f.hungry;
            let lowest = b.here.iter().map(|h| h.1).chain(b.brought.iter().map(|b| b.3)).fold(f64::INFINITY, f64::min);
            poor += if lowest.is_finite() { penniless(&world, **t, lowest) } else { 0.0 };
            if n >= 6 { continue; }
            let name = |g: GoodId| world.facts().goods[g].name.as_str();
            let m = moves(&world, &food, **t, f.needs);
            let here = b.here.map_or((String::from("-"), ""), |(g, p)| (format!("{p:.2}"), name(g)));
            let (lands, there, from, takes) = b.brought.map_or((String::new(), String::new(), String::from("none in reach"), String::new()), |(g, t, there, lands, takes)| (format!("{lands:.2}"), format!("{there:.2}"), format!("{} from {}", name(g), world.board().towns[t].name), format!("{takes:.1}")));
            println!("{:<12}{:<14}{:>8.0}{:>8.0}{:>8.0}{:>7.2} |{:>7} {:<14}|{:>7}{:>7} {:<30}{:>6} |{:>6.1}{:>6.1}{:>6.0}{:>6.1}{:>6.1}{:>6.0}  {}", if n == 0 { written(today) } else { String::new() }, world.board().towns[**t].name, f.heads, f.hungry, f.starving, f.coin / f.hungry.max(1.0), here.0, here.1, lands, there, from, takes, m[0], m[1], m[2], m[3], m[4], m[5], ["nobody brings it", "no coin", "none"][kind]);
        }
        // A thing that goes both ways between two towns in one month was carried for nothing.
        let flows = &world.board().flows;
        both += flows.iter().filter(|f| f.from < f.to).filter_map(|f| { let back = flows.iter().find(|b| (b.good, b.from, b.to) == (f.good, f.to, f.from))?; Some(2.0 * f.a_month.to_f64().0.min(back.a_month.to_f64().0) * food[f.good.index()]) }).sum::<f64>();
        if today.is_year_end() {
            // How much coin lies with merchants, and with such as leave alone whatever would bring them less than a quarter on it.
            let mut lies = [0.0f64; 2];
            // And how much of the food on their shelves fetches less where it lies than it cost them: that is what too many carts leave behind.
            let mut shelves = [0.0f64; 2];
            let foods: Vec<_> = world.facts().goods.iter().filter(|(g, x)| food[g.index()] > 0.0 && x.spoils_a_day < 0.01).map(|(g, x)| (food[g.index()], format!("{}@", x.name))).collect();
            for id in world.shops().iter().map(|s| s.id) {
                let of: BTreeMap<String, f64> = world.thinks(Party::Merchant(id)).into_iter().collect();
                let coin: f64 = of.iter().filter(|(k, _)| k.starts_with("desk@") && k.ends_with(".coin")).map(|x| x.1).sum();
                lies[0] += coin;
                for (worth, first) in &foods {
                    for (k, has) in of.iter().filter(|(k, has)| k.starts_with(first.as_str()) && k.ends_with(".has") && **has > 0.0) {
                        let says = |what: &str| of.get(&format!("{}{what}", k.trim_end_matches("has"))).copied().unwrap_or(0.0);
                        if says("paid") <= 0.0 { continue; }
                        shelves[0] += has * worth;
                        if says("worth") < says("paid") { shelves[1] += has * worth; }
                    }
                }
                if of.get("house.pinch").is_some_and(|p| *p > 0.25) { lies[1] += coin; }
            }
            println!("      merchants have {:.0} pounds of coin, {:.0} in 100 of it such as take themselves to be short of it; {:.1} in 100 of the food on their shelves is worth less there than they paid for it", lies[0], 100.0 * lies[1] / lies[0].max(1.0), 100.0 * shelves[1] / shelves[0].max(1e-9));
            println!("      {:.1} thousand of the {:.1} thousand months of hunger were those of people who had not a week's bread in the purse, not even at what bringing it would make it cost", poor / 1000.0, sums.iter().sum::<f64>() / 1000.0);
            poor = 0.0;
            println!("{}: {:.0} alive. Months of hunger, thousands: {:.1} where bread would cost less if somebody brought it, {:.1} where it would not, {:.1} with none in reach. Most hungry {:.0} at {}. Food sent from town to town {:.0} Mkcal, {:.0} in 100 of it to and fro. Bread cost {:.2} pounds on the mean of all people, {:.1} in 100 more than bringing it would, and {:.0} in 100 of them lived where it was {:.0} in 100 more. Merchants that gave up: {}", today.date().year, folk.values().map(|f| f.heads).sum::<f64>(), sums[0] / 1000.0, sums[1] / 1000.0, sums[2] / 1000.0, worst.0, written(worst.1), sent, 100.0 * both / sent.max(1.0), all[1] / all[0].max(1.0), 100.0 * all[2] / all[0].max(1.0), 100.0 * all[3] / all[0].max(1.0), 100.0 * (OPEN - 1.0), ended.iter().map(|(k, n)| format!("{k} {n}")).collect::<Vec<_>>().join(", "));
            (sums, worst, sent, all, both) = ([0.0; 3], (0.0, Day(0)), 0.0, [0.0; 4], 0.0);
            ended.clear();
        }
    }
    Ok(())
}

/// What food merchants brought to a town in the last month and what they carried off, from where and to where, the most first.
fn carts(world: &World, food: &[f64], town: TownId) {
    let needs = folk(world).get(&town).map_or(1.0, |f| f.needs).max(1e-9);
    for (what, there) in [("came", true), ("went", false)] {
        let mut rows: Vec<(f64, String)> = world.board().flows.iter().filter(|f| food[f.good.index()] > 0.0 && if there { f.to == town } else { f.from == town }).map(|f| {
            let much = f.a_month.to_f64().0 * food[f.good.index()] / needs;
            (much, format!("{} {much:.1} {} {} at {:.2}", world.facts().goods[f.good].name, if there { "from" } else { "to" }, world.board().towns[if there { f.from } else { f.to }].name, f.coin.to_f64().0 / (f.a_month.to_f64().0 * food[f.good.index()]).max(1e-9)))
        }).collect();
        rows.sort_by(|a, b| b.0.total_cmp(&a.0));
        println!("      {what} in the month, days' food of the town, and pounds a Mkcal that it had cost: {}", rows.iter().take(8).map(|r| r.1.as_str()).collect::<Vec<_>>().join("; "));
    }
}

/// One day of a town: its hungry, the three cheapest foods, and on the market day of the one that it would pay best to bring what
/// every house says that has a desk in one of the two towns.
fn one_day(world: &World, food: &[f64], town: TownId) {
    let (board, facts) = (world.board(), world.facts());
    let folk = folk(world).get(&town).copied().unwrap_or_default();
    let per = |a: ByMonth<Amount>, g: GoodId| a.a_week().0 * food[g.index()] / folk.needs.max(1e-9);
    let mut rows: Vec<(f64, String)> = facts.goods.iter().filter(|(g, x)| food[g.index()] > 0.0 && x.spoils_a_day < 0.01).filter_map(|(g, x)| {
        let l = &board.wares[(town, facts.ware(Ware::Good(g)))];
        let p = l.price?.to_f64() / food[g.index()];
        Some((p, format!("{} {p:.2} (offered {:.1}, sold {:.1}, lacking {:.1})", x.name, per(l.offered, g), per(l.sold, g), per(l.lacking_here(), g))))
    }).collect();
    rows.sort_by(|a, b| a.0.total_cmp(&b.0));
    println!("  {} hungry {:.0}: {}", written(world.today()), folk.hungry, rows.iter().take(3).map(|r| r.1.as_str()).collect::<Vec<_>>().join("; "));
    let Some((good, from, _, lands, _)) = bread(world, food, folk.needs, town).brought else { return };
    if !(0..7).any(|n| n == 0 && board.today.weekdays.get(town.index()).and_then(|w| w.get(facts.ware(Ware::Good(good)).index())).is_some_and(|d| *d as i32 == world.today().of_week())) { return; }
    let Some(b) = world.gap_between(good, from, town) else { return };
    let t = food[good.index()] / folk.needs.max(1e-9);
    // How many houses have a shelf for it here, how many of them sell any, and how much in a week.
    let (mut shelves, mut sell, mut much) = (0, 0, 0.0);
    for h in &b.says {
        let key = format!("{}@{}.sells", facts.goods[good].name, board.towns[town].name);
        let Some((_, x)) = world.thinks(Party::Merchant(h.0)).into_iter().find(|t| t.0 == key) else { continue };
        (shelves, sell, much) = (shelves + 1, sell + usize::from(x > 0.0), much + x * t);
    }
    println!("      {shelves} houses have a shelf for it here, {sell} of them sell some, {much:.2} days' food a week");
    println!("      {} from {}: {:.4} there and {:.4} here, the way {:.4}, lands at {lands:.2} a Mkcal; days' food a week: offered there {:.1}, would close the gap {:.1}; on the road {:.1}", facts.goods[good].name, board.towns[from].name, b.here, b.there, b.way.iter().sum::<f64>(), b.had * t, b.taken * t, b.road * t);
    for (house, home, says, sells) in b.says.iter().filter(|s| !matches!(s.2, Says::OtherTrade | Says::LooksElsewhere)) {
        let of: BTreeMap<String, f64> = world.thinks(Party::Merchant(*house)).into_iter().collect();
        let shelf = |t: TownId, k: &str| of.get(&format!("{}@{}.{k}", facts.goods[good].name, board.towns[t].name)).copied().unwrap_or(0.0);
        let coin: f64 = of.iter().filter(|(k, _)| k.starts_with("desk@") && k.ends_with(".coin")).map(|x| x.1).sum();
        println!("        M{} of {}: {}; coin {coin:.0}, worth {:.0}; here sells {:.2} a week, wants {:.2}, has {:.2}, on the road {:.2}, thinks it worth {:.3} and paid {:.3}; there it has {:.2} and wants {:.2}", house.0, board.towns[*home].name, super::gaps::in_words(*says), of.get("house.worth").copied().unwrap_or(0.0), sells * t, shelf(town, "want") * t, shelf(town, "has") * t, shelf(town, "road") * t, shelf(town, "worth"), shelf(town, "paid"), shelf(from, "has") * t, shelf(from, "want") * t);
    }
}
