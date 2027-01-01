//! Who hears whom in a region (design page 22): how much of each other town, by which way, and how old
//! it is when it comes. And what comes of it: how old each town's news of a price is, and how long new
//! ideas took from town to town.

use super::Command;
use super::edits::Edits;
use super::names::ware;
use super::run;
use super::setup::{Setup, setup_help};
use base::*;
use board::{Board, By, LivesOn};
use world::World;

pub(crate) const HEARS: Command = Command {
    name: "hears",
    short: "says who hears whom, how much and how late, and how long ideas take from town to town",
    help: concat!(
        "
iso-run hears: begins a region, lives some days and tells of whom each town hears.

  iso-run hears --quick --number 7 --days 60
  iso-run hears --quick --number 7 --from 1900 --brief
  iso-run hears --quick --number 7 --days 400 --price wheat --every 30 --edits bad_harvest.toml

  --days N            lives so many days first (default 1)
  --town NAME         only this town; its first letters are enough
  --brief             one line for all towns together, and none for each
  --price WARE        what it goes for in every town, and what a merchant in the town named (or the largest)
                      has heard of that
  --every N           says that every N days on the way
  --ideas             how many years passed from the first town to half of them and to nine in ten, for
                      ideas that came since 1750, by the years in which they came
  --towns             a line for each town: how far off the others are, how much it hears of them, how many
                      of the ideas that came since 1750 it knows, and how many years behind the first town it is with them
  --moods             a made-up fright, with the days and shares of today: in how many towns it is felt, how
                      strongly and how late; and whether the moods of the towns rise and fall together
  --edits FILE        changes made on the way
",
        setup_help!()
    ),
    run: |args| {
        let setup = Setup::from(args)?;
        let days: i32 = args.number("days", 1)?;
        let every: i32 = args.number("every", i32::MAX)?.max(1);
        let (only, price) = (args.text("town")?, args.text("price")?);
        let (brief, ideas, towns, moods) = (args.flag("brief"), args.flag("ideas"), args.flag("towns"), args.flag("moods"));
        let edits = Edits::from(args)?;
        args.done()?;
        let price = price.map(|p| ware(&setup.facts, &p)).transpose()?;
        let mut world = run::begin(&setup)?;
        for n in 1..=days {
            let today = edits.on(world.today() + 1, &world);
            world.day(&today).map_err(|why| format!("It stopped on day {}: {:?} {:?}", why.day.0, why.faults.first(), why.others.first()))?;
            if n % every == 0 && n < days { if let Some(w) = price { prices(&world, w, only.as_deref()); } }
        }
        together(&world);
        if !brief { for (t, _) in world.board().towns_alive().filter(|(t, _)| named(world.board(), *t, only.as_deref())) { of_town(&world, t); } }
        if let Some(w) = price { prices(&world, w, only.as_deref()); }
        if ideas { lags(&world); }
        if towns { each_town(&world); }
        if moods { a_fright(&world); }
        Ok(())
    },
};

fn named(board: &Board, t: TownId, only: Option<&str>) -> bool { only.is_none_or(|n| board.towns[t].name.to_lowercase().starts_with(&n.to_lowercase())) }

const ASKED: [LivesOn; 3] = [LivesOn::Business, LivesOn::Property, LivesOn::Land];

fn by(world: &World, by: By) -> String {
    match by {
        By::Road => "by the road".into(),
        By::Passed => "told on from town to town".into(),
        By::Trade => "with the goods".into(),
        By::Movers => "from those who moved".into(),
        By::Told(g) => format!("by {}", world.facts().goods[g].name),
        By::Wire(g) => format!("by wire, {}", world.facts().goods[g].name),
    }
}

/// The whole region in a few figures.
fn together(world: &World) {
    let (board, facts) = (world.board(), world.facts());
    let towns: Vec<TownId> = board.towns_alive().map(|t| t.0).collect();
    let many = towns.len().max(1) as f64;
    let lines: Vec<_> = towns.iter().filter_map(|t| board.hearing.towns.get(*t)).collect();
    let mean = |of: &dyn Fn(&board::HearLine) -> f64| lines.iter().map(|l| of(l)).sum::<f64>() / lines.len().max(1) as f64;
    println!("{}: {} towns. Of all that somebody hears comes from other towns: {}", world.today().year(), towns.len(), ASKED.map(|l| format!("{:.0}% ({l:?})", 100.0 * mean(&|x| 1.0 - x.at_home(l)))).join(", "));
    println!("  talk of other towns in the mean town {:.2}; word gets about {:.2} times as fast as in 1750", mean(&|l| l.from.iter().map(|e| e.talk as f64).sum()), mean(&|l| l.word as f64));
    let late = |lives: LivesOn, part: f64| {
        let mut all: Vec<f64> = towns.iter().flat_map(|a| towns.iter().filter(move |b| *b != a).map(move |b| (*a, *b))).filter_map(|(a, b)| board.news_takes(a, lives, b)).collect();
        all.sort_by(f64::total_cmp);
        all.get((all.len() as f64 * part) as usize).copied().unwrap_or(f64::NAN)
    };
    for lives in ASKED {
        let next: f64 = towns.iter().filter_map(|a| towns.iter().filter(|b| *b != a).filter_map(|b| board.news_takes(*a, lives, *b)).min_by(f64::total_cmp)).sum::<f64>() / many;
        println!("  days until news comes, {lives:?}: from the next town {next:.1}, half of all pairs {:.1}, nine in ten {:.1}", late(lives, 0.5), late(lives, 0.9));
    }
    let mut hours: Vec<(GoodId, f64)> = Vec::new();
    for t in &towns {
        let Some(l) = board.living.get(*t) else { continue };
        let all: f64 = l.lives.iter().map(|n| *n as f64).sum::<f64>().max(1.0);
        for (good, by) in &l.news {
            let mean = by.iter().zip(&l.lives).map(|(h, n)| h.to_f64().0 * *n as f64).sum::<f64>() / all / many;
            match hours.iter_mut().find(|h| h.0 == *good) { Some(h) => h.1 += mean, None => hours.push((*good, mean)) }
        }
    }
    println!("  hours a head in a year by what was bought: {}", if hours.is_empty() { "none".to_string() } else { hours.iter().map(|(g, h)| format!("{} {h:.1}", facts.goods[*g].name)).collect::<Vec<_>>().join(", ") });
    let mut ways: Vec<(String, f64)> = Vec::new();
    for e in lines.iter().flat_map(|l| &l.from) {
        let word = by(world, e.by);
        match ways.iter_mut().find(|w| w.0 == word) { Some(w) => w.1 += 1.0, None => ways.push((word, 1.0)) }
    }
    ways.sort_by(|a, b| b.1.total_cmp(&a.1));
    println!("  most of it: {}", ways.iter().map(|(w, n)| format!("{w} in {n:.0} pairs")).collect::<Vec<_>>().join(", "));
    // What lies with merchants, beside what is sold of the same goods in a week.
    let ware = |g: GoodId| facts.find.good_ware[g];
    // At one price for each good, the middle one of its towns over the years: a sack that is dear today is no more goods.
    let middle: Vec<f64> = facts
        .goods
        .ids()
        .map(|g| {
            let mut all: Vec<f64> = towns.iter().filter_map(|t| { let l = &board.wares[(*t, ware(g))]; l.slow.or(l.going).map(Price::to_f64) }).collect();
            all.sort_by(f64::total_cmp);
            all.get(all.len() / 2).copied().unwrap_or(0.0)
        })
        .collect();
    let price = |_: TownId, g: GoodId| middle[g.index()];
    let lies: f64 = world.books().stores().filter(|(_, s)| matches!(s.owner, Party::Merchant(_)) && s.town.index() < board.wares.rows()).map(|(_, s)| s.goods.iter().map(|(g, n)| n.to_f64() * price(s.town, *g)).sum::<f64>()).sum();
    let sold: f64 = towns.iter().map(|t| facts.goods.ids().map(|g| board.wares[(*t, ware(g))].sold.to_f64().0 * price(*t, g)).sum::<f64>()).sum::<f64>() * rate::WEEK / rate::MONTH;
    println!("  merchants have {lies:.0} pounds of goods in store, {:.2} weeks of all that is sold; {:.0} pounds a month go from town to town", lies / sold.max(1e-9), board.flows.iter().map(|f| f.coin.to_f64().0).sum::<f64>());
    // How long they mean a shelf to last that is filled from another town, beside what is laid in for a season, each weighed by what it sells.
    let (mut means, mut sells, mut each) = (0.0, 0.0, Vec::new());
    let mut houses: Vec<Party> = world.books().stores().map(|(_, s)| s.owner).filter(|o| matches!(o, Party::Merchant(_))).collect();
    houses.sort_unstable();
    houses.dedup();
    for house in houses {
        let mind = world.thinks(house);
        for (name, want) in mind.iter().filter(|m| m.0.ends_with(".want")) {
            let of = |what: &str| { let key = name.replace(".want", what); mind.iter().find(|m| m.0 == key).map_or(0.0, |m| m.1) };
            let week = of(".sells") * of(".worth");
            if of(".buys") > 0.0 || week <= 0.0 { continue; }
            means += (want - of(".laid")).max(0.0) * of(".worth");
            sells += week;
            each.push((want - of(".laid")).max(0.0) / of(".sells"));
        }
    }
    each.sort_by(f64::total_cmp);
    println!("  what they fetch from other towns they mean to last {:.2} weeks, the middle one of {} shelves {:.2}", means / f64::max(sells, 1e-9), each.len(), each.get(each.len() / 2).copied().unwrap_or(0.0));
    println!("  oldest news anywhere {:.0} days; what each market said is kept in {} sheets", board.hearing.oldest(), board.hearing.sheets.rows().iter().map(Vec::len).sum::<usize>());
}

fn of_town(world: &World, t: TownId) {
    let board = world.board();
    let (town, Some(line)) = (&board.towns[t], board.hearing.towns.get(t)) else { return };
    println!("\n{} ({} in the town, {} round it), word {:.2}, at home {}", town.name, town.people, town.country, line.word, ASKED.map(|l| format!("{:.1}%", 100.0 * line.at_home(l))).join(" / "));
    println!("  {:<18} {:>6} {:>7} {:>24} {:>24}  {}", "hears of", "hours", "talk", "share B / P / L", "days B / P / L", "mostly; and first");
    for e in &line.from {
        let hours = board.person_goes(t, e.town).map_or("-".to_string(), |r| format!("{:.0}", r.hours));
        let three = |of: &[f32; 7], times: f32, n: usize| ASKED.map(|l| format!("{:.n$}", of[l as usize] * times)).join(" / ");
        println!("  {:<18} {:>6} {:>7.3} {:>24} {:>24}  {}", board.towns[e.town].name, hours, e.talk, three(&e.share, 100.0, 2), three(&e.days, 1.0, 1), if e.by == e.first { by(world, e.by) } else { format!("{}; {}", by(world, e.by), by(world, e.first)) });
    }
}

/// What a ware goes for in every town, and what is known of that in one of them.
fn prices(world: &World, ware: WareId, only: Option<&str>) {
    let board = world.board();
    let ears = board.towns_alive().filter(|(t, _)| named(board, *t, only)).max_by_key(|t| t.1.people);
    let Some((here, _)) = ears else { return };
    let d = world.today().date();
    let said: Vec<String> = board
        .towns_alive()
        .map(|(t, l)| {
            let pounds = |x: Option<Price>| x.map_or("-".to_string(), |p| format!("{:.2}", p.to_f64()));
            let now = board.wares[(t, ware)].went_for();
            let heard = board.ware_heard(here, LivesOn::Business, t, ware);
            format!("{} {}{}", l.name, pounds(now), if t == here { String::new() } else { format!(" (heard {}, {:.0} d)", pounds(heard.went_for()), board.news_takes(here, LivesOn::Business, t).unwrap_or(f64::NAN)) })
        })
        .collect();
    println!("{}-{:02}-{:02} as heard in {}: {}", d.year, d.month.0 + 1, d.day, board.towns[here].name, said.join("; "));
}

/// How long ideas took from the first town to the others.
fn lags(world: &World) {
    let (board, facts) = (world.board(), world.facts());
    let towns: Vec<TownId> = board.towns_alive().filter(|(t, _)| t.index() < board.known.rows()).map(|t| t.0).collect();
    let mut spans: Vec<(i32, Vec<[Option<f64>; 2]>)> = Vec::new();
    for (id, idea) in facts.ideas.iter().filter(|(_, i)| i.year > calendar::FIRST_YEAR) {
        let mut had: Vec<Day> = towns.iter().map(|t| board.known[(*t, id)]).filter(|k| k.skill > 0.0).map(|k| k.since).collect();
        had.sort_unstable();
        let Some(first) = had.first().copied() else { continue };
        // Of what came in the last twenty years nobody can say yet.
        if world.today().years_since(first) < 20.0 { continue; }
        let until = |part: f64| had.get((towns.len() as f64 * part).ceil() as usize - 1).map(|d| d.years_since(first));
        let span = first.year().div_euclid(50) * 50;
        let _ = idea;
        match spans.iter_mut().find(|s| s.0 == span) { Some(s) => s.1.push([until(0.5), until(0.9)]), None => spans.push((span, vec![[until(0.5), until(0.9)]])) }
    }
    spans.sort_by_key(|s| s.0);
    println!("\nYears from the first town to half of all and to nine in ten, the middle idea, for ideas first had here in");
    for (from, all) in spans {
        let middle = |n: usize| {
            let mut x: Vec<f64> = all.iter().map(|a| a[n].unwrap_or(f64::INFINITY)).collect();
            x.sort_by(f64::total_cmp);
            let m = x[x.len() / 2];
            if m.is_finite() { format!("{m:.1}") } else { "not yet".to_string() }
        };
        println!("  {from} to {}: {:>8} {:>8}   ({} ideas)", from + 49, middle(0), middle(1), all.len());
    }
}

/// Two towns of one size, one on a railway and one behind a range, know different things.
fn each_town(world: &World) {
    let (board, facts) = (world.board(), world.facts());
    println!("\n  {:<18} {:>8} {:>10} {:>10} {:>8} {:>8} {:>10}", "town", "people", "h to next", "h to half", "talk", "knows", "behind");
    let mut all: Vec<(f64, String)> = Vec::new();
    let towns: Vec<TownId> = board.towns_alive().filter(|(t, _)| t.index() < board.known.rows()).map(|t| t.0).collect();
    for &t in &towns {
        let Some(line) = board.hearing.towns.get(t) else { continue };
        let mut hours: Vec<f64> = towns.iter().filter(|s| **s != t).filter_map(|s| Some(board.person_goes(t, *s)?.hours as f64)).collect();
        hours.sort_by(f64::total_cmp);
        // Of what is new, how many years after the first town each was heard of here; what nobody has told them yet, as of today.
        let mut new: Vec<f64> = Vec::new();
        let mut knows = 0;
        for id in facts.ideas.iter().filter(|(_, i)| i.year > calendar::FIRST_YEAR).map(|i| i.0) {
            let Some(first) = towns.iter().map(|s| board.known[(*s, id)]).filter(|k| k.skill > 0.0).map(|k| k.since).min() else { continue };
            let here = board.known[(t, id)];
            if here.skill > 0.0 { knows += 1; }
            new.push(if here.skill > 0.0 { here.since.years_since(first) } else { world.today().years_since(first) });
        }
        let talk: f64 = line.from.iter().map(|e| e.talk as f64).sum();
        let at = |n: usize| hours.get(n).copied().unwrap_or(f64::NAN);
        all.push((talk, format!("  {:<18} {:>8} {:>10.1} {:>10.1} {:>8.2} {:>8} {:>10.1}", board.towns[t].name, board.towns[t].everybody(), at(0), at(hours.len() / 2), talk, knows, new.iter().sum::<f64>() / new.len().max(1) as f64)));
    }
    all.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (_, text) in all { println!("{text}"); }
}

/// Asks the page as fear or hope would: each feels partly what he has lived through, which fades in ten years, and
/// partly the mean of what he hears. Nothing of the game is changed by it.
fn a_fright(world: &World) {
    /// The part of what somebody feels that is what he hears; months until what was lived through has faded to a third; months lived.
    const HEARD: f64 = 0.4;
    const FADES: f64 = 120.0;
    const MONTHS: usize = 1200;
    let board = world.board();
    let towns: Vec<TownId> = board.towns_alive().map(|t| t.0).collect();
    let lives = LivesOn::Land;
    // What is felt month by month, for shocks that are given: each town is told what the others felt when the news left.
    let feel = |shock: &dyn Fn(usize, usize) -> f64, months: usize| {
        let mut own = vec![0.0f64; towns.len()];
        let mut felt: Vec<Vec<f64>> = Vec::with_capacity(months);
        for m in 0..months {
            for (n, o) in own.iter_mut().enumerate() { *o = *o * maths::exp(-1.0 / FADES) + shock(n, m); }
            let now: Vec<f64> = towns
                .iter()
                .enumerate()
                .map(|(n, t)| {
                    let says = |s: TownId, _: LivesOn, day: Day| {
                        let at = towns.iter().position(|x| *x == s)?;
                        // Of one's own town and of today everybody has only what was felt the month before.
                        let ago = ((board.day - day) as f64 / 30.0).ceil().max(1.0) as usize;
                        Some(if ago <= felt.len() { felt[felt.len() - ago][at] } else { 0.0 })
                    };
                    (1.0 - HEARD) * own[n] + HEARD * board.on_the_mean(*t, lives, says).unwrap_or(0.0)
                })
                .collect();
            felt.push(now);
        }
        felt
    };
    // One hunger in the largest town, and nothing else for ten years.
    let first = towns.iter().enumerate().max_by_key(|t| board.towns[*t.1].people).map_or(0, |t| t.0);
    let once = feel(&|n, m| if n == first && m == 0 { 1.0 } else { 0.0 }, 120);
    let mut most: Vec<(f64, usize, usize)> = (0..towns.len()).filter(|n| *n != first).map(|n| { let (m, x) = (0..once.len()).map(|m| (m, once[m][n])).fold((0, 0.0), |a, b| if b.1 > a.1 { b } else { a }); (x, m, n) }).collect();
    most.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.2.cmp(&b.2)));
    println!("\nA fright of 1 in {}: felt there {:.2}, elsewhere at the most {}", board.towns[towns[first]].name, once[0][first], most.iter().take(3).map(|(x, m, n)| format!("{:.4} in {} after {} months", x, board.towns[towns[*n]].name, m)).collect::<Vec<_>>().join(", "));
    println!("  in the middle town {:.5}, in the last {:.5}; after ten years {:.3} is left where it was", most.get(most.len() / 2).map_or(0.0, |x| x.0), most.last().map_or(0.0, |x| x.0), once[119][first]);
    // A hunger of its own in each town once in fifteen years, at random.
    let luck = Chance::new(7).why("a fright");
    let many = feel(&|n, m| if luck.nth(n as i64).nth(m as i64).happens(1.0 / 180.0) { 1.0 } else { 0.0 }, MONTHS);
    let of = |n: usize| -> Vec<f64> { many[240..].iter().map(|x| x[n]).collect() };
    let alike = |a: &[f64], b: &[f64]| {
        let mean = |x: &[f64]| x.iter().sum::<f64>() / x.len() as f64;
        let (ma, mb) = (mean(a), mean(b));
        let sum = |f: &dyn Fn(f64, f64) -> f64| a.iter().zip(b).map(|(x, y)| f(x - ma, y - mb)).sum::<f64>();
        sum(&|x, y| x * y) / maths::sqrt(sum(&|x, _| x * x) * sum(&|_, y| y * y)).max(1e-12)
    };
    let mut pairs = Vec::new();
    for a in 0..towns.len() { for b in a + 1..towns.len() { pairs.push(alike(&of(a), &of(b))); } }
    println!("  with a hunger in each town once in fifteen years the moods of two towns go together by {:.2} on the mean (1: always, 0: never)", pairs.iter().sum::<f64>() / pairs.len().max(1) as f64);
}
