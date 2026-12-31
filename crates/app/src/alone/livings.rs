//! Who lives from what, how people pass from one living to another, who has how much ground and how busy he is, year by year; and how each trade
//! looks to whoever chooses one.

use super::Command;
use super::counted::Counts;
use super::edits::Edits;
use super::run::{begin, why_stopped};
use super::setup::{Setup, setup_help};
use base::*;
use board::LivesOn;
use std::collections::BTreeMap;
use std::path::PathBuf;
use world::World;

pub(crate) const LIVINGS: Command = Command {
    name: "livings",
    short: "who lives from what, who goes over from one living to another and why, who has how much ground and how busy he is",
    help: concat!(
        "
iso-run livings: lives a region and says for each year how many live from the land with ground of their own (farmers)
and by hire (farmhands), and how many from anything else; how many were born, died and went over from one living
to another, and on what occasion; how many hectares a home has, whose they are, and what its hands do with their
hours month by month; and for each town how every trade looks to those who choose one.

  iso-run livings --quick --number 5 --cut 80,100 --before 0 --take-up rows-1760.world --to 1770

  --to YEAR           lives until the end of the year before it (default 1760)
  --trades N          how many trades of each town are shown, those that draw most (default 8; 0 shows none)
  --now               lives nothing and says of the evening as it stands who has what
  --out FILE          beside it FILE.vitals.csv, a line of counts for each year (`run --out` says what that is)
  --keep-at Y,Y       puts the whole country away when these years begin, as FILE-YEAR.world, for --take-up
  --edits FILE        changes made on the way; `iso-run edits --help` says how they look
",
        setup_help!()
    ),
    run,
};

const MONTHS: usize = 12;
const ON_LAND: [&str; 2] = ["farmers", "farmhands"];
/// What the hours of a day of the hands of a living go to.
const HOURS: [&str; 6] = ["able", "ground", "hire", "bench", "idle", "of her own between meals"];

fn run(args: &mut super::args::Args) -> Result<(), String> {
    let setup = Setup::from(args)?;
    let to: i32 = args.number("to", 1760)?;
    let most: usize = args.number("trades", 8)?;
    let now = args.flag("now");
    let out = args.text("out")?.map(PathBuf::from);
    let keep_at: Vec<i32> = args.numbers("keep-at")?.unwrap_or_default().into_iter().map(|y| y as i32).collect();
    if !keep_at.is_empty() && out.is_none() { return Err("--keep-at puts them beside the sheet: say --out FILE".to_string()); }
    let edits = Edits::from(args)?;
    args.done()?;
    let mut world = begin(&setup)?;
    if now {
        println!("\n==== {}", world.today().year());
        hired(&world);
        holds(&world);
        pairs(&world);
        trades(&world, most);
        return Ok(());
    }
    let prices = super::worth::prices_of(&world, &setup)?;
    let mut bore = borne(&world, &prices);
    let mut worked = [[0.0f64; 2]; MONTHS];
    let last = Day::of(to, Month(0), 1);
    let mut counts = Counts::begin(&world, out.as_ref().map(|o| o.with_extension("vitals.csv")));
    world::livings::watch(true);
    world::livings::watched();
    let mut months: BTreeMap<&'static str, Vec<[f64; HOURS.len()]>> = BTreeMap::new();
    while world.today() + 1 < last {
        let due = edits.on(world.today() + 1, &world);
        match world.day(&due) {
            Ok(done) => counts.evening(&world, done.happenings),
            Err(why) => return Err(why_stopped(&why, &setup, world.board())),
        }
        let date = world.today().date();
        if date.day == 15 { worked[date.month.0 as usize] = on_the_land(&world); }
        if date.day == 15 { for (who, hours) in hours(&world) { months.entry(who).or_insert_with(|| vec![[0.0; HOURS.len()]; MONTHS])[date.month.0 as usize] = hours; } }
        if !world.today().is_year_end() { continue; }
        println!("\n==== {}", world.today().year());
        if keep_at.contains(&(world.today().year() + 1)) && let Some(out) = &out {
            super::worth::put_away(&world, &prices, &out.with_file_name(format!("{}-{}.world", out.file_stem().map_or(String::new(), |s| s.to_string_lossy().into_owned()), world.today().year() + 1)))?;
        }
        passed(&world);
        holds(&world);
        busy(&months);
        let now = borne(&world, &prices);
        let bears: [f64; 4] = std::array::from_fn(|n| now[n] - bore[n]);
        bore = now;
        let days = books::WORKING_DAYS as f64 * rate::WEEKS_IN_MONTH;
        let hours: [f64; 2] = std::array::from_fn(|n| worked.iter().map(|w| w[n]).sum::<f64>() * days);
        println!("  the land bore, at the prices of the first day: great farms {:.0} pounds of crops and {:.0} of beasts in {:.1} million hours, families {:.0} and {:.0} in {:.1} million; {:.2} and {:.2} pounds in 1000 hours; in all {:.0} pounds, {:.2} in 1000 hours", bears[0], bears[2], hours[0] / 1e6, bears[1], bears[3], hours[1] / 1e6,
            (bears[0] + bears[2]) / hours[0].max(1.0) * 1e3, (bears[1] + bears[3]) / hours[1].max(1.0) * 1e3, bears.iter().sum::<f64>(), bears.iter().sum::<f64>() / (hours[0] + hours[1]).max(1.0) * 1e3);
        println!("  hours on the land in a day, great farms and families, by month: {}", worked.iter().map(|w| format!("{:.0}+{:.0}", w[0], w[1])).collect::<Vec<_>>().join(" "));
        if (world.today().year() + 1) % 5 == 0 || world.today() + 1 >= last { pairs(&world); trades(&world, most); }
    }
    counts.end();
    Ok(())
}

fn count(world: &World) -> BTreeMap<String, f64> {
    let mut n = BTreeMap::new();
    for (_, g) in world.board().groups.iter().filter(|(_, g)| g.gone.is_none()) { *n.entry(world::livings::living(g.lives_on, g.trade)).or_default() += (g.women + g.men + g.children) as f64; }
    n
}

/// How many live how, and what the year has done to each.
fn passed(world: &World) {
    let n = count(world);
    let all: f64 = n.values().sum();
    println!("people {all:.0}: {}", n.iter().map(|(k, x)| format!("{k} {x:.0} ({:.1})", 100.0 * x / all)).collect::<Vec<_>>().join(", "));
    // By trade, and hours a working day that each trade is hired for in all, by whom.
    let (board, facts) = (world.board(), world.facts());
    let mut by: BTreeMap<&str, f64> = BTreeMap::new();
    for (_, g) in board.groups.iter().filter(|(_, g)| g.gone.is_none()) { if let Some(t) = g.trade { *by.entry(facts.trades[t].name.as_str()).or_default() += (g.women + g.men + g.children) as f64; } }
    let mut by: Vec<_> = by.into_iter().collect();
    by.sort_by(|a, b| b.1.total_cmp(&a.1));
    println!("  people by trade: {}", by.iter().take(30).map(|(k, x)| format!("{k} {x:.0}")).collect::<Vec<_>>().join(", "));
    hired(world);
    let seen = world::livings::watched();
    let land = |s: &str| ON_LAND.contains(&s);
    let of = |why: &str, on: bool| seen.iter().filter(|x| x.0 == why && land(&x.1) == on).map(|x| x.3 as f64).sum::<f64>();
    for (name, on) in [("on the land", true), ("the others", false)] {
        let heads: f64 = n.iter().filter(|x| land(x.0) == on).map(|x| x.1).sum();
        println!("  {name:<12} {heads:>8.0}: born {:.0} ({:.1} in 1000), died {:.0} ({:.1})", of("Born", on), 1e3 * of("Born", on) / heads.max(1.0), of("Dies", on), 1e3 * of("Dies", on) / heads.max(1.0));
    }
    let mut net: BTreeMap<&str, [f64; 2]> = BTreeMap::new();
    for (why, a, b, n) in seen.iter().filter(|x| land(&x.1) != land(&x.2)) { net.entry(why).or_default()[land(b) as usize] += *n as f64; let _ = a; }
    println!("  off the land and onto it: {}", net.iter().map(|(k, x)| format!("{k} {:.0} and {:.0}", x[0], x[1])).collect::<Vec<_>>().join("; "));
    let mut rows: Vec<_> = seen.iter().filter(|x| x.0 == "LeftHome" || x.1 != x.2).collect();
    rows.sort_by(|a, b| b.3.cmp(&a.3));
    for (why, a, b, n) in rows.iter().take(24) { println!("    {why:<14}{a:<12} to {b:<12}{n:>8}"); }
    for (why, x) in world::livings::whys() { println!("    {why}: {:.0} grown; idle {:.3} of their hours, a home reckons with {:.1} pounds a year where it is and {:.1} there, for which it lays out {:.1} and has {:.1} in hand on the mean; age {:.0}, skill {:.2}", x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7]); }
}

/// What crops and beasts have borne since the account began, at the prices of the first day: crops of the great farms and of families, beasts of the one
/// and of the others.
fn borne(world: &World, prices: &[f64]) -> [f64; 4] {
    let mut sums = [0.0; 4];
    for (t, _) in world.board().towns.iter() {
        for (k, x) in world.thinks(Party::Farms(t)) {
            let Some(rest) = k.strip_prefix("account.") else { continue };
            let Some((way, good)) = rest.rsplit_once('.') else { continue };
            let n = match way { "reaped" => 0, "reaped.own" => 1, "herds" => 2, "herds.own" => 3, _ => continue };
            if let Some(g) = world.facts().good(good) { sums[n] += x * prices[g.index()]; }
        }
    }
    sums
}

/// Hours of hands that the great farms and the families give to field and beast today.
fn on_the_land(world: &World) -> [f64; 2] {
    let mut sums = [0.0; 2];
    for (t, _) in world.board().towns_alive() {
        let has: BTreeMap<String, f64> = world.thinks(Party::Farms(t)).into_iter().collect();
        let of = |k: String| has.get(&k).copied().unwrap_or(0.0);
        for job in board::LAND_JOBS {
            sums[0] += of(format!("need.{job}")) * of(format!("got.{job}")) * (1.0 - of(format!("drawn.{job}")) * of(format!("meant.{job}")));
            sums[1] += of(format!("small.need.{job}")) * of(format!("small.got.{job}")) * (1.0 - of(format!("drawn.{job}")) * of(format!("meant.{job}")));
        }
    }
    sums
}

/// Hours a working day for each pair of hands that lives from the land with ground or by hire, and of all others.
fn hours(world: &World) -> Vec<(&'static str, [f64; HOURS.len()])> {
    let mut rows = [[0.0f64; HOURS.len()]; 3];
    let mut hands = [0.0f64; 3];
    for (id, g) in world.board().groups.iter().filter(|(_, g)| g.gone.is_none()) {
        let k = match (g.lives_on, g.trade) { (LivesOn::Land, None) => 0, (LivesOn::Land, _) => 1, _ => 2 };
        let has: BTreeMap<String, f64> = world.thinks(Party::Group(id)).into_iter().collect();
        let of = |k: &str| has.get(k).copied().unwrap_or(0.0);
        let bench = of("bench.hours") / books::WORKING_DAYS as f64;
        let [able, own, idle] = [of("able.own") + of("able.other"), of("own.hours"), of("own.idle")];
        hands[k] += of("able.hands");
        let hire = of("hours.own") + of("hours.other");
        for (a, b) in rows[k].iter_mut().zip([able, own, hire, bench, idle, of("kitchen")]) { *a += b; }
    }
    rows.iter().zip(hands).zip(["farmers", "farmhands", "others"]).map(|((r, n), who)| (who, r.map(|x| x / n.max(1.0)))).collect()
}

fn busy(months: &BTreeMap<&'static str, Vec<[f64; HOURS.len()]>>) {
    println!("  hours a working day for each pair of hands, month by month");
    for (who, m) in months {
        for (k, name) in HOURS.iter().enumerate() { println!("    {who:<10} {name:<26}{} | {:>5.2}", m.iter().map(|x| format!("{:>6.2}", x[k])).collect::<String>(), m.iter().map(|x| x[k]).sum::<f64>() / m.len() as f64); }
    }
}

/// Who has how many hectares, by town and by how much a home has.
fn holds(world: &World) {
    let board = world.board();
    println!("  town                families ha  great farm ha  own of families'  wish  open  free ha | farmers: homes, ha a home, own, brings, income a home | farmhands: the same | an hour brings them elsewhere, wage of a farm hand");
    let mut homes_by: Vec<(f64, f64, f64)> = Vec::new();
    let mut all = [0.0f64; 5];
    let mut rents = 0.0;
    let (mut ground, mut begins): (Vec<String>, Vec<String>) = (Vec::new(), Vec::new());
    let field = world.facts().trade("farmhand");
    for (t, line) in board.towns_alive() {
        let has: BTreeMap<String, f64> = world.thinks(Party::Farms(t)).into_iter().collect();
        let of = |k: &str| has.get(k).copied().unwrap_or(0.0);
        let mut rows = [[0.0f64; 5]; 2];
        rents += of("small.pays");
        for (id, g) in board.groups_in(t) {
            if g.lives_on != LivesOn::Land { continue; }
            let (homes, h) = ((g.women + g.men) as f64 / 2.0, board.holds(id));
            let (ha, owned, brings) = h.map_or((0.0, 0.0, 0.0), |h| (h.ha as f64, h.owned as f64, h.brings.to_f64().0));
            let heads = (g.women + g.men + g.children) as f64;
            for (a, b) in rows[g.trade.is_some() as usize].iter_mut().zip([homes, ha, owned, brings, g.income.iter().map(|x| x.to_f64().0).sum::<f64>() * heads]) { *a += b; }
            homes_by.push((ha / homes.max(0.1), homes, owned / homes.max(0.1)));
        }
        let great = of("farmed_ha") - of("small.ha");
        for (a, b) in all.iter_mut().zip([of("small.ha"), great, rows[0][0], rows[1][0], rows[0][1] + rows[1][1]]) { *a += b; }
        let told = |r: &[f64; 5]| { let n = r[0].max(0.1); format!("{:>6.0} {:>5.2} {:>5.2} {:>6.2} {:>6.2}", r[0], r[1] / n, r[2] / n, r[3] / n, r[4] / n) };
        let wage = field.map_or(0.0, |f| board.wares[(t, world.facts().ware(facts::Ware::Hours(f)))].price.map_or(0.0, Price::to_f64));
        let let_ha = (of("small.ha") - of("small.owned")).max(0.1);
        ground.push(format!("{}: hoped {:.2}, left of late {:.2}, families pay {:.2} for {:.0} ha, a hectare sells for {:.2}", line.name, of("rent"), of("left_a_year") / (of("farmed_ha") - of("small.owned") - of("small.common")).max(1.0), of("small.pays") / let_ha, let_ha, of("land_rent") * of("land_years")));
        if let Some(f) = board.to_farm.get(t) { begins.push(format!("{}: {:.2} for beasts and seed, brings {:.2} for {:.0} hours, rent {:.2}, {:.0} in 100 who ask find some; beasts worth {:.0}, of that {:.0} the great farm's", line.name, f.stock, f.brings, f.hours, f.rent, 100.0 * f.place, of("small.worth.beasts"), of("small.turned"))); }
        println!("  {:<18}{:>12.0}{:>14.0}{:>16.0}{:>8.0}{:>6.0}{:>8.0} | {} | {} | {:.5} {:.5}", line.name, of("small.ha"), great, of("small.owned"), of("small.wish"), of("small.open"), of("small.free"), told(&rows[0]), told(&rows[1]), of("small.hour"), wage);
    }
    println!("  in all: families {:.0} ha, great farms {:.0} ha; {:.0} homes of farmers and {:.0} of farmhands have {:.2} ha each and pay {:.2} pounds for it", all[0], all[1], all[2], all[3], all[4] / (all[2] + all[3]).max(1.0), rents / (all[2] + all[3]).max(1.0));
    println!("  pounds a hectare and year that ground leaves: {}", ground.join("; "));
    println!("  whoever begins on a farm, by the hectare: {}", begins.join("; "));
    homes_by.sort_by(|a, b| a.0.total_cmp(&b.0));
    let whole: f64 = homes_by.iter().map(|h| h.1).sum();
    for (from, to) in [(0.0, 0.5), (0.5, 1.0), (1.0, 2.0), (2.0, 4.0), (4.0, 8.0), (8.0, 16.0), (16.0, f64::INFINITY)] {
        let some: Vec<_> = homes_by.iter().filter(|h| h.0 >= from && h.0 < to).collect();
        let n: f64 = some.iter().map(|h| h.1).sum();
        print!("   {from}-{to} ha: {:.0} in 100 of homes, {:.0} of ground;", 100.0 * n / whole.max(1.0), 100.0 * some.iter().map(|h| h.0 * h.1).sum::<f64>() / all[4].max(1.0));
    }
    println!();
}

/// Who has hired how many hours a day.
fn hired(world: &World) {
    let mut hired: BTreeMap<String, f64> = BTreeMap::new();
    for (_, d) in world.books().deals() {
        let books::Terms::Job { hours_a_day, .. } = d.terms else { continue };
        *hired.entry(format!("{:?}", d.from).split('(').next().unwrap_or("").to_lowercase()).or_default() += hours_a_day.to_f64();
    }
    println!("  hours a day hired by: {}", hired.iter().map(|(k, x)| format!("{k} {x:.0}")).collect::<Vec<_>>().join(", "));
}

/// What a pair of grown people of each living and age has in a year, whence it comes and what it does for it; and what the beasts are worth that the
/// families of a town keep, which nobody pays for who comes to have a part of them.
fn pairs(world: &World) {
    let (board, books) = (world.board(), world.books());
    let mut rows: BTreeMap<(String, i32), [f64; 16]> = BTreeMap::new();
    let year = world.today().year();
    for (id, g) in board.groups.iter().filter(|(_, g)| g.gone.is_none()) {
        let has: BTreeMap<String, f64> = world.thinks(Party::Group(id)).into_iter().collect();
        let of = |k: &str| has.get(k).copied().unwrap_or(0.0);
        let heads = (g.women + g.men + g.children) as f64;
        let hold = board.holds(id);
        let pays: f64 = books.owes(Party::Group(id)).into_iter().map(|d| books.deal(d)).filter(|d| matches!(d.terms, books::Terms::Lease { what: books::Leased::Farm { .. }, .. })).map(|d| d.a_year().0).sum();
        let age = (year - g.born as i32 - 5) / 10 * 10;
        for key in [(world::livings::living(g.lives_on, g.trade), age), (world::livings::living(g.lives_on, g.trade), 999)] {
            let row = rows.entry(key).or_default();
            let i = g.income.map(|x| x.to_f64().0 * heads);
            for (a, b) in row.iter_mut().zip([(g.women + g.men) as f64 / 2.0, g.children as f64, i[0], i[1], i[2] + i[3], i[4], hold.map_or(0.0, |h| h.brings.to_f64().0), pays, hold.map_or(0.0, |h| h.ha as f64), of("own.hours"), of("hours.own") + of("hours.other"), of("bench.hours") / books::WORKING_DAYS as f64, of("own.idle"), of("life") * heads, heads, g.coin.to_f64()]) { *a += b; }
        }
    }
    println!("  each pair of grown people: living and age, pairs | children | pounds a year: wages, sold and grown, rents and shares, relief | of what is grown on its ground, rent for that | ha | hours a working day: own ground, hire, bench, idle | how well they live | pounds in hand");
    for ((who, age), r) in rows.iter().filter(|r| r.1[0] >= 20.0) {
        let n = r[0];
        println!("    {who:<10} {:<4}{n:>7.0} |{:>5.2} |{:>7.2}{:>7.2}{:>7.2}{:>6.2} |{:>7.2}{:>6.2} |{:>6.2} |{:>6.2}{:>6.2}{:>6.2}{:>6.2} |{:>6.2} |{:>7.2}", if *age == 999 { "all".to_string() } else { age.to_string() }, r[1] / n, r[2] / n, r[3] / n, r[4] / n, r[5] / n, r[6] / n, r[7] / n, r[8] / n, r[9] / n, r[10] / n, r[11] / n, r[12] / n, r[13] / r[14].max(1.0), r[15] / n);
    }
    let all = |n: usize| rows.iter().filter(|r| r.0.1 == 999).map(|r| r.1[n]).sum::<f64>();
    let farms: f64 = world.books().deals().filter(|(_, d)| matches!(d.from, Party::Farms(_))).map(|(_, d)| if let books::Terms::Job { hours_a_day, .. } = d.terms { hours_a_day.to_f64() } else { 0.0 }).sum();
    let on_land = |n: usize| rows.iter().filter(|r| r.0.1 == 999 && ON_LAND.contains(&r.0.0.as_str())).map(|r| r.1[n]).sum::<f64>();
    let work = all(9) + all(10) + all(11);
    println!("  of {work:.0} hours of work a day {:.0} go to ground of one's own and {farms:.0} are hired by farms: farm work is {:.1} in 100 of all. Those who live from the land do {:.0} of all, of that {:.1} in 100 at benches; {:.0} of theirs are idle", all(9), 100.0 * (all(9) + farms) / work.max(1.0), on_land(9) + on_land(10) + on_land(11), 100.0 * on_land(11) / (on_land(9) + on_land(10) + on_land(11)).max(1.0), on_land(12));
    let facts = world.facts();
    let (mut worth, mut land) = (0.0, 0.0);
    let mut kinds: BTreeMap<String, f64> = BTreeMap::new();
    for (t, _) in board.towns_alive() {
        let has: BTreeMap<String, f64> = world.thinks(Party::Farms(t)).into_iter().collect();
        for (_, h) in facts.herds.iter() {
            let n = has.get(&format!("heads.{}.families", h.name)).copied().unwrap_or(0.0);
            let l = &board.wares[(t, facts.ware(facts::Ware::Good(h.good)))];
            let pounds = n * l.slow.or(l.price).map_or(0.0, Price::to_f64);
            worth += pounds;
            *kinds.entry(h.name.clone()).or_default() += pounds;
        }
        land += has.get("small.ha").copied().unwrap_or(0.0);
    }
    let homes: f64 = rows.iter().filter(|r| r.0.1 == 999 && ON_LAND.contains(&r.0.0.as_str())).map(|r| r.1[0]).sum();
    println!("  the beasts of families are worth {worth:.0} pounds, {:.2} a hectare of theirs and {:.2} for each pair on the land: {}", worth / land.max(1.0), worth / homes.max(1.0), kinds.iter().filter(|k| *k.1 > 0.02 * worth).map(|(k, x)| format!("{k} {x:.0}")).collect::<Vec<_>>().join(", "));
}

/// How each trade looks to whoever chooses one.
fn trades(world: &World, most: usize) {
    if most == 0 { return; }
    let (board, facts) = (world.board(), world.facts());
    println!("  trades as they look: pounds an hour for hire, and at a bench; hours a day with a place, of them hired, of those who know it, who learn it, lacking; the part with a place; pounds a year of a couple; of 100 children of the land and of 100 others who take one up");
    for (t, line) in board.towns_alive() {
        let mut list = world.trades_seen(t);
        list.sort_by(|a, b| (b.draws[0] + b.draws[1]).total_cmp(&(a.draws[0] + a.draws[1])));
        println!("  {}", line.name);
        for s in list.iter().take(most) {
            println!("    {:<16}{:>9.5}{:>9.5} |{:>9.0}{:>9.0}{:>9.0}{:>9.0}{:>8.0} |{:>6.2} |{:>8.3} |{:>6.1}{:>6.1}", facts.trades[s.trade].name, s.hour, s.bench, s.jobs, s.hired, s.hands, s.learners, s.short, s.place, s.couple, s.draws[0], s.draws[1]);
        }
        // Beside what those who live so really had.
        let mut had: BTreeMap<String, [f64; 2]> = BTreeMap::new();
        for (_, g) in board.groups_in(t) {
            let row = had.entry(world::livings::living(g.lives_on, g.trade)).or_default();
            let heads = (g.women + g.men + g.children) as f64;
            (row[0], row[1]) = (row[0] + (g.women + g.men) as f64 / 2.0, row[1] + g.income.iter().map(|x| x.to_f64().0).sum::<f64>() * heads);
        }
        println!("    pounds a year of a home as it was: {}", had.iter().map(|(k, x)| format!("{k} {:.2}", x[1] / x[0].max(0.1))).collect::<Vec<_>>().join(", "));
    }
}
