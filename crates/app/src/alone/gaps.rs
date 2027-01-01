//! Goods that are dear in one town and cheap in the next: how much of the price is left over when the
//! way is paid, for how long it has been so, and what each merchant who could close the gap says to it.

use super::Command;
use super::figures;
use super::names::{self, ware, written};
use super::run::{begin, why_stopped};
use super::setup::{Setup, setup_help};
use base::*;
use board::Board;
use facts::Ware;
use std::collections::BTreeMap;
use world::{Between, PriceKind, Says, World};

pub(crate) const GAPS: Command = Command {
    name: "gaps",
    short: "says where a good is dearer than bringing it from the next town would make it, and why nobody does",
    help: concat!(
        "
iso-run gaps: lives a region and looks once a week, for each good and each two neighbouring
towns, at what is left of the price in the dear one when the good has been bought in the cheap
one and freight, tolls, what spoils on the way, the waiting for the coin and the merchant's work
have been paid. Says how many weeks it has stood, how much could be had and would be taken, and
what each merchant says to it who has a desk in one of the two. At the end of every year it adds
up which answer keeps the most worth from moving.

  iso-run gaps --quick --number 7 --cut 120,160 --before 0 --to 1752
  iso-run gaps --quick --number 7 --cut 120,160 --before 0 --days 90 --top 30 --says
  iso-run gaps --quick --number 7 --cut 120,160 --before 0 --to 1751 --line maize,Marmoss,Eadhaven

  --to YEAR           lives until the end of the year before it (default 1752)
  --days N            lives so many days instead
  --top N             the largest gaps (default 12)
  --says              under each of them what every house answers
  --least X           leaves out gaps in which less than this part of the price is left (default 0.15)
  --good LIST         only these goods
  --line GOOD,TOWN,TOWN
                      a line a week for one good between two towns, bought in the first
  --watch LIST        these goods by the year and town: how many were made, came to market, were sold
                      and asked for in vain, and what one went for (default: cart,horses,oxen,cattle)
  --spread LIST       how far the prices of these goods lie apart in the towns, each year (default: ten
                      that most towns sell); `none` leaves it out
",
        setup_help!()
    ),
    run,
};

/// In words, and in the order in which they are printed.
const SAYS: [(Says, &str); 19] = [
    (Says::OtherTrade, "nobody with a desk there deals in it"),
    (Says::LooksElsewhere, "whoever deals in it does not look at that town"),
    (Says::ShelfFull, "has as much there or on the road as he sells at his price"),
    (Says::WontLast, "thinks it would not pay when it comes"),
    (Says::NoCoin, "has no coin and nobody trusts him"),
    (Says::WaitsForCarter, "waits for a carter"),
    (Says::FewCarts, "sends a part, for the carters have no room for more"),
    (Says::Outbid, "bids for it and gets none"),
    (Says::Sends, "is sending some"),
    (Says::Begins, "will begin to fetch it there when he next looks round"),
    (Says::Grows, "means to send more from week to week"),
    (Says::Busy, "has better things to begin"),
    (Says::OthersAtIt, "others have enough on the road"),
    (Says::TooLittle, "his part would not pay for the waybill"),
    (Says::NoneOffered, "none is offered where it is cheap"),
    (Says::NoPrice, "it has no price where it is dear"),
    (Says::NoDesk, "waits for his desk there to open"),
    (Says::NoWay, "knows no way there"),
    (Says::MayNot, "may not"),
];

pub(crate) fn in_words(s: Says) -> &'static str { SAYS.iter().find(|x| x.0 == s).map_or("?", |x| x.1) }

/// Those of the houses whose trade it is and who look at both towns, or the reason why there is none.
fn answers(b: &Between) -> Vec<Says> {
    let near: Vec<Says> = b.says.iter().map(|s| s.2).filter(|s| !matches!(s, Says::OtherTrade | Says::LooksElsewhere)).collect();
    if !near.is_empty() { return near; }
    if b.says.iter().any(|s| s.2 == Says::LooksElsewhere) { vec![Says::LooksElsewhere] } else { vec![Says::OtherTrade] }
}

/// What a stretch of weeks comes to.
#[derive(Default)]
struct Sum {
    weeks: f64,
    /// Pounds a week and gaps, by what the two prices are worth.
    kinds: BTreeMap<PriceKind, (f64, f64)>,
    by_answer: BTreeMap<Says, (f64, f64)>,
    by_good: BTreeMap<GoodId, (f64, f64)>,
    /// Pounds a week by how long the gap has stood: under 4 weeks, 13, 52, and longer.
    stood: [f64; 4],
    /// Pounds a week that are sold in all towns together of everything merchants deal in, and what they send.
    sold: f64,
    sent: f64,
    /// Price over the middle one of the towns that sell, by good: weeks, dearest over cheapest, and the spread.
    apart: BTreeMap<GoodId, (f64, f64, f64, f64)>,
    /// Weeks, tonne-kilometres, fare, waiting, waiting of droves, sound, fed, hired, wanted, coin and how many times the cost, of each yard; and tonne-kilometres that
    /// found no room, and that went without a vehicle.
    yards: BTreeMap<(TownId, WayKindId), [f64; 13]>,
    /// By town: weeks, tonnes a day that went home in half empty carts, times the part of the fare that was asked, the part of the
    /// hours that paid for a better place, and of the work that was done by beasts other than horses.
    home: BTreeMap<TownId, [f64; 5]>,
    /// Weeks with a price, that price, and measures in a week made, offered, sold and lacking, by good and town.
    watched: BTreeMap<(GoodId, TownId), [f64; 6]>,
}

struct Asked { good: Vec<GoodId>, watch: Vec<GoodId>, spread: Option<Vec<GoodId>>, least: f64, top: usize, says: bool, line: Option<(GoodId, TownId, TownId)> }

fn run(args: &mut super::args::Args) -> Result<(), String> {
    let setup = Setup::from(args)?;
    let facts = setup.facts.clone();
    let goods = |text: Option<String>| -> Result<Vec<GoodId>, String> {
        text.map_or(Ok(Vec::new()), |t| {
            t.split(',').map(|n| match facts.wares[ware(&facts, n.trim())?] {
                Ware::Good(g) => Ok(g),
                _ => Err(format!("{n} is no good that is carried")),
            }).collect()
        })
    };
    let to: i32 = args.number("to", 1752)?;
    let days: Option<i32> = args.text("days")?.map(|t| t.parse().map_err(|e| format!("--days {t}: {e}"))).transpose()?;
    let spread = args.text("spread")?;
    let watch = args.text("watch")?.unwrap_or_else(|| "cart,horses,oxen,cattle".to_string());
    let line = args.text("line")?;
    let mut asked = Asked {
        good: goods(args.text("good")?)?,
        watch: if watch == "none" { Vec::new() } else { goods(Some(watch))? },
        spread: if spread.as_deref() == Some("none") { None } else { Some(goods(spread)?) },
        least: args.number("least", 0.15)?,
        top: args.number("top", 12)?,
        says: args.flag("says"),
        line: None,
    };
    args.done()?;
    let mut world = begin(&setup)?;
    if let Some(text) = line {
        let parts: Vec<&str> = text.split(',').map(str::trim).collect();
        let [good, from, to] = parts[..] else { return Err("--line wants GOOD,TOWN,TOWN".to_string()) };
        let town = |name: &str| figures::town(world.board(), name).ok_or_else(|| format!("there is no town \"{name}\""));
        asked.line = Some((goods(Some(good.to_string()))?[0], town(from)?, town(to)?));
        println!("{:<11} {:>9} {:>9} {:>8} {:>8} {:>9} {:>9} {:>9}  what the merchants say, and what each sells there in a week", "", "here", "there", "the way", "left", "offered", "wanted", "on road");
    }
    let last = days.map_or(names::day(&to.to_string()).unwrap_or(Day(0)), |n| world.today() + n + 1);
    let mut since: BTreeMap<(GoodId, TownId, TownId), Day> = BTreeMap::new();
    let mut sum = Sum::default();
    while world.today() + 1 < last {
        world.day(&[]).map_err(|why| why_stopped(&why, &setup, world.board()))?;
        let today = world.today();
        if today.of_week() == 6 {
            if let Some(line) = asked.line { one_line(&world, line); }
            look(&world, &asked, &mut since, &mut sum);
        }
        let ends = today.date().year != (today + 1).date().year || today + 1 >= last;
        if ends && sum.weeks > 0.0 {
            tell(&world, &setup, &asked, &since, &sum);
            sum = Sum::default();
        }
    }
    Ok(())
}

fn look(world: &World, asked: &Asked, since: &mut BTreeMap<(GoodId, TownId, TownId), Day>, sum: &mut Sum) {
    let (today, board) = (world.today(), world.board());
    let gaps: Vec<Between> = world.gaps(asked.least).into_iter().filter(|b| asked.good.is_empty() || asked.good.contains(&b.good)).collect();
    let mut now = BTreeMap::new();
    sum.weeks += 1.0;
    for b in &gaps {
        let key = (b.good, b.from, b.to);
        let from = since.get(&key).copied().unwrap_or(today);
        now.insert(key, from);
        let worth = b.worth();
        let k = sum.kinds.entry(b.kind).or_default();
        (k.0, k.1) = (k.0 + worth, k.1 + 1.0);
        if matches!(b.kind, PriceKind::NotHere | PriceKind::NotThere) { continue; }
        let g = sum.by_good.entry(b.good).or_default();
        (g.0, g.1) = (g.0 + worth, g.1 + 1.0);
        let weeks = (today - from) / 7;
        sum.stood[if weeks < 4 { 0 } else if weeks < 13 { 1 } else if weeks < 52 { 2 } else { 3 }] += worth;
        let said = answers(b);
        for s in &said {
            let a = sum.by_answer.entry(*s).or_default();
            let part = 1.0 / said.len() as f64;
            (a.0, a.1) = (a.0 + worth * part, a.1 + part);
        }
    }
    *since = now;
    let facts = world.facts();
    for (t, _) in board.towns_alive() {
        for (g, _) in facts.goods.iter().filter(|(_, g)| !matches!(g.travels, facts::Travels::Never | facts::Travels::Wire | facts::Travels::Signal | facts::Travels::Pipe)) {
            let l = &board.wares[(t, facts.ware(Ware::Good(g)))];
            sum.sold += l.sold.to_f64().0 * l.going.map_or(0.0, Price::to_f64) * rate::WEEK / rate::MONTH;
        }
    }
    sum.sent += board.flows.iter().map(|f| f.coin.to_f64().0).sum::<f64>() * rate::WEEK / rate::MONTH;
    let mut seen: Vec<TownId> = Vec::new();
    for y in world.yards() {
        let row = sum.yards.entry((y.town, y.way)).or_default();
        for (sum, x) in row.iter_mut().zip([1.0, y.km, y.asks, y.waits, y.drove_waits, y.sound, y.fed, y.hired, y.wants, y.coin, y.dear, y.lost, y.bare]) { *sum += x; }
        if !seen.contains(&y.town) {
            seen.push(y.town);
            let row = sum.home.entry(y.town).or_default();
            for (sum, x) in row.iter_mut().zip([1.0, y.homeward, y.homeward * y.home_part, y.hurried, y.others]) { *sum += x; }
        }
    }
    for g in &asked.watch {
        for (t, _) in board.towns_alive() {
            let l = &board.wares[(t, facts.ware(Ware::Good(*g)))];
            let row = sum.watched.entry((*g, t)).or_default();
            if let Some(p) = l.going { (row[0], row[1]) = (row[0] + 1.0, row[1] + p.to_f64()); }
            // The board counts by the month.
            for (sum, x) in row[2..].iter_mut().zip([l.made, l.offered, l.sold, l.lacking_here()]) { *sum += x.a_week().0; }
        }
    }
    for g in spread_of(world, asked) {
        if let Some((far, spread)) = apart(board, facts, g) {
            let a = sum.apart.entry(g).or_default();
            *a = (a.0 + 1.0, a.1 + far, a.2 + spread, a.3.max(far));
        }
    }
}

/// Those that were asked for, or ten that most towns sell in this month.
fn spread_of(world: &World, asked: &Asked) -> Vec<GoodId> {
    let Some(list) = &asked.spread else { return Vec::new() };
    if !list.is_empty() { return list.clone(); }
    const USUAL: [&str; 10] = ["wheat", "maize", "flour", "bread", "milk", "butter_cheese", "meat", "cattle", "firewood", "iron_bar"];
    USUAL.iter().filter_map(|n| world.facts().good(n)).collect()
}

/// The dearest town over the cheapest, and the spread of the logarithm of the price, where it was paid in the last month.
fn apart(board: &Board, facts: &facts::Catalogue, good: GoodId) -> Option<(f64, f64)> {
    let ware = facts.ware(Ware::Good(good));
    // A crumb at a mad price is no price.
    let sold = |l: &board::WareLine| l.sold.to_f64().0 * facts.goods[good].weight_t >= 0.5 || l.sold.to_f64().0 * l.going.map_or(0.0, Price::to_f64) >= 5.0;
    let paid: Vec<f64> = board.towns_alive().map(|(t, _)| &board.wares[(t, ware)]).filter(|l| sold(l)).filter_map(|l| l.going).map(|p| p.to_f64().ln()).collect();
    if paid.len() < 3 { return None; }
    let (low, high) = paid.iter().fold((f64::MAX, f64::MIN), |s, p| (s.0.min(*p), s.1.max(*p)));
    let mean = paid.iter().sum::<f64>() / paid.len() as f64;
    let spread = (paid.iter().map(|p| (p - mean) * (p - mean)).sum::<f64>() / paid.len() as f64).sqrt();
    Some(((high - low).exp(), spread))
}

fn tell(world: &World, setup: &Setup, asked: &Asked, since: &BTreeMap<(GoodId, TownId, TownId), Day>, sum: &Sum) {
    let facts = &setup.facts;
    let a_week = |x: f64| x / sum.weeks;
    println!("\n{}: looked at {:.0} times", written(world.today()), sum.weeks);
    println!("  sold of everything that is carried: {:.0} pounds a week; sent from town to town: {:.0}", a_week(sum.sold), a_week(sum.sent));
    for (kind, what) in [(PriceKind::Paid, "both prices were paid"), (PriceKind::Crumb, "paid, but for less than a cartload a month in one of the two"), (PriceKind::NotThere, "nobody paid that price for a month in the dear town"), (PriceKind::NotHere, "nobody paid that price for a month in the cheap town")] {
        let (worth, many) = sum.kinds.get(&kind).copied().unwrap_or_default();
        println!("  {:>7.0} gaps, {:>9.0} pounds a week: {what}", a_week(many), a_week(worth));
    }
    let whole: f64 = sum.by_answer.values().map(|a| a.0).sum::<f64>().max(1e-9);
    println!("  what keeps the worth of those that were paid from moving:");
    let mut by: Vec<_> = sum.by_answer.iter().collect();
    by.sort_by(|a, b| b.1.0.total_cmp(&a.1.0));
    for (s, (worth, many)) in by { println!("    {:>5.1}% {:>9.0} pounds a week {:>7.1} gaps  {}", 100.0 * worth / whole, a_week(*worth), a_week(*many), in_words(*s)); }
    let stood: f64 = sum.stood.iter().sum::<f64>().max(1e-9);
    println!("  by how long they have stood: under 4 weeks {:.0}%, under 13 {:.0}%, under 52 {:.0}%, longer {:.0}%", 100.0 * sum.stood[0] / stood, 100.0 * sum.stood[1] / stood, 100.0 * sum.stood[2] / stood, 100.0 * sum.stood[3] / stood);
    let mut goods: Vec<_> = sum.by_good.iter().collect();
    goods.sort_by(|a, b| b.1.0.total_cmp(&a.1.0));
    let list: Vec<String> = goods.iter().take(14).map(|(g, (worth, many))| format!("{} {:.0} ({:.0})", facts.goods[**g].name, a_week(*worth), a_week(*many))).collect();
    println!("  by good, pounds a week (gaps): {}", list.join(", "));
    let far: Vec<String> = sum.apart.iter().map(|(g, a)| format!("{} {:.2} ({:.1}, at most {:.1})", facts.goods[*g].name, a.2 / a.0, a.1 / a.0, a.3)).collect();
    if !far.is_empty() { println!("  how far prices lie apart, spread of their logarithm (dearest over cheapest):\n    {}", far.join("\n    ")); }

    sent(world);
    println!("  the carriers, on the mean of the year:\n    {:<14} {:<12} {:>9} {:>8} {:>5} {:>10} {:>11} {:>7} {:>5} {:>7} {:>7} {:>7} {:>8} {:>7}  lacks today", "town", "way", "t km/day", "GBP/t km", "times", "waits days", "droves wait", "carts", "feed", "hired h", "wanted", "coin", "no room", "bare");
    let today = world.yards();
    for ((town, way), y) in &sum.yards {
        let now = today.iter().find(|t| (t.town, t.way) == (*town, *way));
        let lacks = now.and_then(|t| t.lacks).map_or("", |g| facts.goods[g].name.as_str());
        let by = now.and_then(|t| t.by).map_or(String::new(), |t| format!(" (goes with {})", world.board().towns[t].name));
        let m = |n: usize| y[n] / y[0];
        println!("    {:<14} {:<12} {:>9.0} {:>8.4} {:>5.1} {:>10.1} {:>11.1} {:>6.0}% {:>4.0}% {:>7.0} {:>7.0} {:>7.0} {:>8.0} {:>7.0}  {lacks}{by}", world.board().towns[*town].name, facts.way_kinds[*way].name, m(1), m(2), m(10), m(3), m(4), 100.0 * m(5), 100.0 * m(6), m(7), m(8), m(9), m(11), m(12));
    }
    // By everything on which no neighbour's cart can help out: what went there, and how much of it without a vehicle.
    let mut by_way: BTreeMap<WayKindId, [f64; 3]> = BTreeMap::new();
    for ((_, way), y) in &sum.yards { let b = by_way.entry(*way).or_default(); for (b, n) in b.iter_mut().zip([1, 11, 12]) { *b += y[n] / sum.weeks; } }
    for (way, [km, lost, bare]) in &by_way { println!("    all yards      {:<12} {km:>9.0} t km/day, {bare:.0} of them without a vehicle; {lost:.0} more found no room", facts.way_kinds[*way].name); }
    // What went over the rails and the water themselves, and how much of it was no merchant's: a works' own loads from its gate.
    let mut over: BTreeMap<WayKindId, [f64; 2]> = BTreeMap::new();
    for (_, l) in world.ways().links.iter().filter(|(_, l)| l.closed.is_none()) {
        let (o, km) = (over.entry(l.kind).or_default(), l.length_m / 1000.0);
        (o[0], o[1]) = (o[0] + (l.tonnes[0] + l.tonnes[1]) as f64 * km, o[1] + l.near[0] as f64 * km);
    }
    for (way, [all, near]) in over.iter().filter(|o| o.1[0] >= 1.0) { println!("    on the map     {:<12} {all:>9.0} t km/day, {near:.0} of them no further than to the next market", facts.way_kinds[*way].name); }
    for (town, h) in &sum.home {
        println!("    {:<14} home in half empty carts {:.1} t/day at {:.2} of the fare; {:.0} in 100 of its loads paid for a better place; {:.0} in 100 drawn by other beasts than horses", world.board().towns[*town].name, h[1] / h[0], if h[1] > 0.0 { h[2] / h[1] } else { 1.0 }, 100.0 * h[3] / h[0], 100.0 * h[4] / h[0]);
    }
    let h = world.houses();
    println!("  merchant houses: {} there and {} ended since the first day; of those there and those that ended within a year, set up on his own by a clerk {}, a carrier {}, a drover {}; a family of goods has one seller in {} cases and more in {}", h.there, h.ended, h.clerks, h.carriers, h.drovers, h.alone, h.shared);
    if !asked.watch.is_empty() { println!("  made, offered, sold and asked for in vain in these weeks, and the mean price (what is not sold is offered again every week, and the farms offer their own teams too, at what those save them):"); }
    for g in &asked.watch {
        let rows: Vec<(TownId, [f64; 6])> = sum.watched.iter().filter(|r| r.0.0 == *g).map(|r| (r.0.1, *r.1)).collect();
        let all = |n: usize| rows.iter().map(|r| r.1[n]).sum::<f64>();
        println!("    {:<14} {:>9.1} {:>9.1} {:>9.1} {:>9.1}", facts.goods[*g].name, all(2), all(3), all(4), all(5));
        for (t, r) in &rows { println!("      {:<14} {:>7.1} {:>9.1} {:>9.1} {:>9.1}  {:>10.3}", world.board().towns[*t].name, r[2], r[3], r[4], r[5], r[1] / r[0].max(1.0)); }
    }

    let mut now: Vec<Between> = world.gaps(asked.least).into_iter().filter(|b| asked.good.is_empty() || asked.good.contains(&b.good)).filter(|b| !matches!(b.kind, PriceKind::NotHere | PriceKind::NotThere)).collect();
    now.sort_by(|a, b| b.worth().total_cmp(&a.worth()));
    println!("  the largest today:\n    {:<16} {:<14} {:<14} {:>4} {:>9} {:>9} {:>8} {:>8} {:>8} {:>8} {:>8} {:>5}", "good", "from", "to", "km", "here", "there", "the way", "left", "offered", "wanted", "GBP/wk", "weeks");
    let name = |t: TownId| world.board().towns[t].name.clone();
    for b in now.iter().take(asked.top) {
        let weeks = since.get(&(b.good, b.from, b.to)).map_or(0, |d| (world.today() - *d) / 7);
        println!("    {:<16} {:<14} {:<14} {:>4.0} {:>9.4} {:>9.4} {:>8.4} {:>8.4} {:>8.2} {:>8.2} {:>8.1} {:>5}{}", facts.goods[b.good].name, name(b.from), name(b.to), b.km, b.here, b.there, b.way.iter().sum::<f64>(), b.left, b.had, b.taken, b.worth(), weeks, if b.kind == PriceKind::Crumb { "  a crumb" } else { "" });
        if asked.says { println!("        freight {:.4}, tolls {:.4}, waste {:.4}, waiting {:.4}, work {:.4}; {:.2} on the road", b.way[0], b.way[1], b.way[2], b.way[3], b.way[4], b.road); }
        if asked.says { for (house, home, says, sells) in b.says.iter().filter(|s| !matches!(s.2, Says::OtherTrade | Says::LooksElsewhere)) { println!("        M{} of {}: {}{}", house.0, name(*home), in_words(*says), if *sells > 0.0 { format!(", sells {sells:.2} there in a week") } else { String::new() }); } }
    }
}

/// What goes from town to town this month: how much dearer it is where it goes, and how it thins out with the way. For
/// laying beside `comparison/reading/markets.md`.
fn sent(world: &World) {
    let (board, facts) = (world.board(), world.facts());
    let (mut there, mut here) = (0.0, 0.0);
    let mut pairs: BTreeMap<(TownId, TownId), f64> = BTreeMap::new();
    for f in &board.flows {
        let line = |t: TownId| board.wares[(t, facts.ware(Ware::Good(f.good)))].going.map(Price::to_f64);
        *pairs.entry((f.from.min(f.to), f.from.max(f.to))).or_default() += f.a_month.to_f64().0 * facts.goods[f.good].weight_t;
        if let (Some(a), Some(b)) = (line(f.from), line(f.to)) { (here, there) = (here + a * f.a_month.to_f64().0, there + b * f.a_month.to_f64().0); }
    }
    // Tonnes over the people at both ends against the way, by ratio.
    let points: Vec<(f64, f64)> = pairs.iter().filter_map(|((a, b), tonnes)| {
        let km = board.routes.get(*a)?.loads.get(*b)?.as_ref()?.km as f64;
        let people = |t: TownId| board.towns[t].everybody().max(1) as f64;
        (km > 1.0 && *tonnes > 0.0).then(|| (km.ln(), (tonnes / people(*a) / people(*b)).ln()))
    }).collect();
    let n = points.len() as f64;
    let (x, y) = points.iter().fold((0.0, 0.0), |s, p| (s.0 + p.0 / n, s.1 + p.1 / n));
    let (xy, xx) = points.iter().fold((0.0, 0.0), |s, p| (s.0 + (p.0 - x) * (p.1 - y), s.1 + (p.0 - x) * (p.0 - x)));
    let tonnes: f64 = pairs.values().sum();
    println!("  sent this month: {tonnes:.0} t between {} pairs of towns. Of what it fetches there {:.0} in 100 is more than it costs where it is bought. One in a hundred further, {:.1} in a hundred fewer tonnes", points.len(), 100.0 * (1.0 - here / there.max(1e-9)), -xy / xx.max(1e-9));
}

fn one_line(world: &World, (good, from, to): (GoodId, TownId, TownId)) {
    let Some(b) = world.gap_between(good, from, to) else { return println!("{:<11} no price in one of the two", names::written(world.today())) };
    let mark = match b.kind { PriceKind::Paid => "", PriceKind::Crumb => " (a crumb)", PriceKind::NotHere => " (none sold here)", PriceKind::NotThere => " (none sold there)" };
    let says: Vec<String> = b.says.iter().filter(|s| !matches!(s.2, Says::OtherTrade | Says::LooksElsewhere)).map(|(h, _, s, n)| format!("M{} {} ({n:.2})", h.0, in_words(*s))).collect();
    println!("{:<11} {:>9.4} {:>9.4} {:>8.4} {:>8.4} {:>9.2} {:>9.2} {:>9.2}  {}{mark}", names::written(world.today()), b.here, b.there, b.way.iter().sum::<f64>(), b.left, b.had, b.taken, b.road, says.join("; "));
}
