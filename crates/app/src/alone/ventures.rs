//! What becomes of those who found something: who dared how much, what stands of it, who could not pay and of what.

use super::Command;
use super::args::Args;
use super::run::{begin, why_stopped};
use super::setup::{Setup, setup_help};
use base::*;
use board::{ProjectState, ProjectWhat, Thing, What, WorksState};
use std::collections::BTreeMap;
use world::World;
use world::works::{Origin, Venture};

pub(crate) const VENTURES: Command = Command {
    name: "ventures",
    short: "what was founded and by what hopes, what came of it, and what firms fail of",
    help: concat!(
        "
iso-run ventures: lives some years and follows every works that somebody founds, from his sum to its end.
A works of which only a step stands, the weaving shed of a tailor, counts as rising.
Whoever joins a row of small works that is there already founds no works of his own, and is not in the table: most of the
small ones do that. How many plants such rows and other works have added is told below it.
At the end it says how many were founded because they paid at the prices of the day, how many because their founder
makes himself what is dear, how many because he counted on others, and how many against all sums; what stands of each,
what coin was lost, and which works stand that nobody could have founded otherwise. And of the firms that could
not pay: how old they were, what they owed and to whom, and what their works lacked in that week.

  iso-run ventures --quick --number 5 --cut 120,160 --before 0 --years 10 --luck 2

  --years N        lives so many (default 10)
  --after N        counts only what happened after so many years (default 0)
  --list           every works that was founded against the sums or by somebody who saw far, one line each
  --every          the same of every works that was founded, those at the prices of the day among them
  --failed         every firm that could not pay, one line each
  --gaps           what would pay at the end if it were made in earnest, and does not at the prices of the day, in every town

To switch one of them off: --given works::given::MAKES_ITSELF=0, --given judging::HOPES_DIFFER=0, --given works::given::SEES_FAR=0;
and the memory of what was lost: --given judging::REMEMBERS=0.1
",
        setup_help!()
    ),
    run,
};

const KINDS: [&str; 4] = ["at the prices of the day", "and makes himself what is dear", "counts on others", "against the sums"];

fn kind(o: &Origin) -> usize {
    let d = o.daring;
    if d.counts_on.is_some() { 2 } else if d.against_the_sums() { 3 } else if d.makes_itself > 0 { 1 } else { 0 }
}

#[derive(Clone, Default)]
struct Story { opened: Option<Day>, shut: Option<Day>, failed: Vec<Day>, best: f64 }

fn run(args: &mut Args) -> Result<(), String> {
    let setup = Setup::from(args)?;
    let years: i32 = args.number("years", 10)?;
    let after: i32 = args.number("after", 0)?;
    let every = args.flag("every");
    let (list, each_failed) = (args.flag("list") || every, args.flag("failed"));
    let gaps = args.flag("gaps");
    args.done()?;
    let mut world = begin(&setup)?;
    let first = world.today();
    let last = first + years * calendar::DAYS_IN_YEAR;
    let from = first + after * calendar::DAYS_IN_YEAR;
    let mut stories: BTreeMap<WorksId, Story> = BTreeMap::new();
    let mut was: Vec<Venture> = world.ventures();
    let mut told: BTreeMap<(i32, String), u32> = BTreeMap::new();
    let mut reasons: Reasons = BTreeMap::new();
    let mut failed: Vec<(Day, Vec<Venture>, f64)> = Vec::new();
    let mut counts = super::counted::Counts::begin(&world, None);
    while world.today() < last {
        let paper = world.day(&[]).map_err(|why| why_stopped(&why, &setup, world.board()))?;
        let day = world.today();
        for h in paper.happenings.iter().filter(|h| h.what == What::ProjectStopped) {
            let good = h.because.as_ref().and_then(|b| b.args.iter().find_map(|a| if let Arg::Good(g) = a { Some(*g) } else { None }));
            if let (Some(p), Some(why)) = (h.of.iter().find_map(|t| if let Thing::Project(p) = t { Some(*p) } else { None }), &h.because) { reasons.insert(p, (why.word.0.to_string(), good)); }
        }
        for h in paper.happenings.iter().filter(|h| matches!(h.what, What::FirmFailed | What::FollyFed | What::WorksClosed | What::FirmFounded | What::WorksOpened)) {
            let word = h.said.word.0.to_string();
            let failed_firm = word == "works.firm_failed";
            *told.entry((day.year(), word)).or_default() += 1;
            if !failed_firm { continue; }
            // As they stood at the end of last week: today they are written down already.
            let works: Vec<Venture> = h.of.iter().filter_map(|t| if let Thing::Works(w) = t { was.get(w.index()).cloned() } else { None }).collect();
            for w in &works { let s = stories.entry(w.works).or_default(); s.failed.push(day); }
            let firm = h.of.iter().find_map(|t| if let Thing::Firm(f) = t { Some(*f) } else { None });
            let age = firm.and_then(|f| world.board().firms.get(f)).map_or(0.0, |f| day.years_since(f.founded));
            failed.push((day, works, age));
        }
        counts.evening(&world, paper.happenings);
        if day.0 % 7 != 0 { continue; }
        was = world.ventures();
        for v in &was {
            let s = stories.entry(v.works).or_default();
            match v.state {
                WorksState::Running | WorksState::Slack => { s.opened.get_or_insert(day); s.shut = None; }
                WorksState::Cold | WorksState::Derelict | WorksState::Gone => { if s.shut.is_none() { s.shut = Some(day); } }
                _ => {}
            }
            s.best = s.best.max(v.standing);
        }
    }

    counts.end();
    let facts = world.facts().clone();
    let good = |g: GoodId| facts.goods[g].name.as_str();
    println!("\nWhat was founded from {} on, by why its founder thought that it would pay", from.year());
    println!("{:<34}{:>8}{:>9}{:>9}{:>9}{:>9}{:>9}{:>11}{:>11}{:>10}", "", "founded", "at work", "rising", "shut", "nothing", "ruined", "outlay", "gone cold", "earns now");
    for (k, name) in KINDS.iter().enumerate() {
        let of: Vec<&Venture> = was.iter().filter(|v| v.origin.is_some_and(|o| o.on >= from && kind(&o) == k)).collect();
        let story = |v: &Venture| stories.get(&v.works).cloned().unwrap_or_default();
        let runs = |v: &Venture| matches!(v.state, WorksState::Running | WorksState::Slack);
        let at_work = |v: &Venture| runs(v) && v.whole;
        let count = |f: &dyn Fn(&Venture) -> bool| of.iter().filter(|v| f(v)).count();
        let nothing = |v: &Venture| v.state == WorksState::Gone && story(v).opened.is_none();
        println!(
            "{name:<34}{:>8}{:>9}{:>9}{:>9}{:>9}{:>9}{:>11.0}{:>11.0}{:>10.0}",
            of.len(), count(&at_work), count(&|v| v.state == WorksState::Rising || runs(v) && !v.whole), count(&|v| !runs(v) && v.state != WorksState::Rising && !nothing(v)), count(&nothing), count(&|v| !story(v).failed.is_empty()),
            of.iter().map(|v| v.origin.map_or(0.0, |o| o.outlay)).sum::<f64>(),
            of.iter().filter(|v| story(v).shut.is_some()).map(|v| story(v).best).sum::<f64>(),
            of.iter().filter(|v| at_work(v)).map(|v| v.earns).sum::<f64>()
        );
    }
    where_they_are(&world, &was, from, &reasons);
    let hopes: Vec<f64> = was.iter().filter_map(|v| v.origin).filter(|o| o.on >= from).map(|o| maths::ln(o.daring.hopes.max(1e-9))).collect();
    if !hopes.is_empty() { println!("Whoever founded something hoped for {:.2} times what his sums said, on the mean", maths::exp(hopes.iter().sum::<f64>() / hopes.len() as f64)); }
    all_hopes(&world);

    if list {
        println!("\n{:<11}{:>6} {:<22}{:<14}{:>7}{:>10}{:>10}{:>9}{:>9}{:>10}{:>9}  {}", "day", "number", "makes", "in", "hopes", "plain", "outlay", "price", "a run", "earns", "state", "");
        for v in was.iter().filter(|v| v.origin.is_some_and(|o| o.on >= from && (every || kind(&o) != 0))) {
            let (o, s) = (v.origin.unwrap_or_else(|| unreachable!()), stories.get(&v.works).cloned().unwrap_or_default());
            let [price, each, _] = v.told.unwrap_or_default();
            println!(
                "{:<11}{:>6} {:<22}{:<14}{:>7.2}{:>10.0}{:>10.0}{:>9.3}{:>9.3}{:>10.0}{:>9}  {}{}{}{}",
                super::names::written(o.on), v.works.0, good(v.good), world.board().towns[v.town].name, o.daring.hopes, o.daring.plain, o.outlay, price, each, v.earns, format!("{:?}", v.state), KINDS[kind(&o)],
                o.daring.counts_on.map_or(String::new(), |g| format!(" ({})", good(g))), s.failed.first().map_or(String::new(), |d| format!(", ruined {}", d.year())),
                if v.beside.is_empty() { String::new() } else { format!("; under its roof {}", v.beside.iter().map(|r| facts.recipes[*r].name.as_str()).collect::<Vec<_>>().join(", ")) }
            );
        }
    }

    if gaps {
        // Whoever has never seen a price for a thing can still know what it would cost.
        let (board, mut n) = (world.board(), [0usize; 4]);
        for g in facts.goods.ids() {
            let lines: Vec<&board::WareLine> = board.towns_alive().filter(|(t, _)| t.index() < board.wares.rows()).map(|(t, _)| &board.wares[(t, facts.find.good_ware[g])]).collect();
            let costs = board.towns_alive().any(|(t, _)| t.index() < board.costs.rows() && board.costs[(t, g)].earnest.is_some());
            n[if lines.iter().any(|l| l.price.is_some()) { 0 } else if lines.iter().any(|l| l.unmet.is_some()) { 1 } else if costs { 2 } else { 3 }] += 1;
        }
        println!("\nOf {} goods {} are sold somewhere, {} asked for in vain, {} neither, though everybody can work out what they would cost, and {} have no cost: nobody knows how, or what goes into them is not to be had", facts.goods.len(), n[0], n[1], n[2], n[3]);
        for (id, t) in world.board().towns_alive() {
            let mut hours: Vec<(f32, GoodId)> = facts.goods.ids().map(|g| (world.board().costs[(id, g)].hours, g)).collect();
            hours.sort_by(|a, b| b.0.total_cmp(&a.0));
            println!("\nMost hours in {}: {}", t.name, hours.iter().take(8).map(|(h, g)| format!("{} {h:.3e} by {}", good(*g), world.board().costs[(id, *g)].recipe.map_or("land", |r| facts.recipes[r].name.as_str()))).collect::<Vec<_>>().join("; "));
            println!("\nWould pay in {} if it were made in earnest", t.name);
            for line in world.gaps_in_earnest(id) { println!("  {line}"); }
        }
    }

    println!("\nWhat the papers told, by year");
    let words: std::collections::BTreeSet<String> = told.keys().map(|k| k.1.clone()).collect();
    println!("{:<34}{}", "", (first.year() + 1..=last.year()).map(|y| format!("{y:>7}")).collect::<String>());
    for w in words { println!("{w:<34}{}", (first.year() + 1..=last.year()).map(|y| format!("{:>7}", told.get(&(y, w.clone())).copied().unwrap_or(0))).collect::<String>()); }
    let often = |n: usize| stories.values().filter(|s| s.failed.iter().filter(|d| **d >= from).count() == n).count();
    let many = stories.values().filter(|s| s.failed.iter().any(|d| *d >= from)).count();
    println!("\n{many} works could not pay at least once: {} once, {} twice, {} three times, {} more often", often(1), often(2), often(3), many - often(1) - often(2) - often(3));
    of_what(&failed.into_iter().filter(|f| f.0 >= from).collect::<Vec<_>>(), each_failed, &world);
    Ok(())
}

/// Why a building stopped the last time, and for want of what.
type Reasons = BTreeMap<ProjectId, (String, Option<GoodId>)>;

/// What became of the plans for works that have never opened: whether the list ever filled, and how the builders are getting on.
fn where_they_are(world: &World, was: &[Venture], from: Day, reasons: &Reasons) {
    let (board, day) = (world.board(), world.today());
    let mut of: BTreeMap<WorksId, Vec<ProjectId>> = BTreeMap::new();
    for (id, p) in board.projects.iter().filter(|(_, p)| matches!(p.what, ProjectWhat::Plant { .. })) {
        if let Party::Works(w) = p.for_whom { of.entry(w).or_default().push(id); }
    }
    let new: Vec<&Venture> = was.iter().filter(|v| v.origin.is_some_and(|o| o.on >= from)).collect();
    // Of works that nobody new has founded: how many plants were begun in rows of small ones and in others, and how many of them finished.
    let mut added = [[0u32; 2]; 2];
    for (w, plants) in of.iter().filter(|(w, _)| !new.iter().any(|v| v.works == **w)) {
        let kind = &mut added[!was.get(w.index()).is_some_and(|v| v.small) as usize];
        for p in plants.iter().map(|p| &board.projects[*p]).filter(|p| p.since >= from) {
            kind[0] += 1;
            kind[1] += (p.state == ProjectState::Finished) as u32;
        }
    }
    let [rows, others] = added;
    println!("Beside these {} plants were begun in rows of small works that nobody new had founded, {} of them finished, and {} in other works, {} finished", rows[0], rows[1], others[0], others[1]);
    let none = new.iter().filter(|v| !of.contains_key(&v.works));
    let gone = none.clone().filter(|v| v.state == WorksState::Gone).count();
    println!("Of all of them the list never filled for {gone}, and is open for {}; with the builders:", none.count() - gone);
    println!("  {:<12}{:>8}{:>10}{:>12}{:>12}{:>10}", "", "plants", "years", "bill", "spent", "done");
    for state in [ProjectState::Finished, ProjectState::Rising, ProjectState::Waiting, ProjectState::Stopped, ProjectState::GivenUp] {
        let ids: Vec<ProjectId> = new.iter().filter_map(|v| of.get(&v.works)).flatten().copied().filter(|p| board.projects[*p].state == state).collect();
        let these: Vec<&board::ProjectLine> = ids.iter().map(|p| &board.projects[*p]).collect();
        if these.is_empty() { continue; }
        let mean = |x: &dyn Fn(&board::ProjectLine) -> f64| these.iter().map(|p| x(p)).sum::<f64>() / these.len() as f64;
        println!("  {:<12}{:>8}{:>10.1}{:>12.0}{:>12.0}{:>10.2}", format!("{state:?}"), these.len(), mean(&|p| (if state == ProjectState::Finished { p.ready } else { day }).years_since(p.since)), mean(&|p| p.bill.to_f64()), mean(&|p| p.spent.to_f64()), mean(&|p| p.share_done as f64));
        if !matches!(state, ProjectState::Stopped | ProjectState::GivenUp) { continue; }
        let (mut why, mut goods): (BTreeMap<&str, u32>, BTreeMap<GoodId, u32>) = Default::default();
        for (word, good) in ids.iter().filter_map(|p| reasons.get(p)) {
            *why.entry(word).or_default() += 1;
            if let Some(g) = good { *goods.entry(*g).or_default() += 1; }
        }
        let mut goods: Vec<(u32, GoodId)> = goods.into_iter().map(|(g, n)| (n, g)).collect();
        goods.sort_by(|a, b| b.cmp(a));
        println!("               {}", why.iter().map(|(w, n)| format!("{w} {n}")).collect::<Vec<_>>().join(", "));
        println!("               for want of: {}", goods.iter().take(12).map(|(n, g)| format!("{} {n}", world.facts().goods[*g].name)).collect::<Vec<_>>().join(", "));
    }
}

/// How much families hope: all of them, by heads, and those whose coin is out in shares.
fn all_hopes(world: &World) {
    let (mut all, mut owners, mut n, mut coin) = (0.0, 0.0, 0.0, 0.0);
    for (_, g) in world.board().groups_alive().filter(|(_, g)| g.gone.is_none() && g.temper.hopes > 0.0) {
        let (h, heads, shares) = (maths::ln(g.temper.hopes), (g.women + g.men) as f64, g.income[3].at_least_none().to_f64().0 * (g.women + g.men) as f64);
        (all, n) = (all + h * heads, n + heads);
        (owners, coin) = (owners + h * shares, coin + shares);
    }
    println!("All grown people hope for {:.3} times what the sums say, and those who own works, by what these pay them, for {:.3}", maths::exp(all / f64::max(n, 1.0)), maths::exp(owners / f64::max(coin, 1e-9)));
}

/// What firms that could not pay lacked, and whom they owed.
fn of_what(failed: &[(Day, Vec<Venture>, f64)], each: bool, world: &World) {
    let facts = world.facts();
    const LACKED: [&str; 6] = ["its plant still rising", "a price that pays a run", "stuff to work up", "orders", "coin", "nothing of these"];
    let lacks = |v: &Venture| {
        if v.rising && !matches!(v.state, WorksState::Running | WorksState::Slack) { 0 } else if v.each > 0.0 && v.brings < v.each { 1 } else if v.fed < 0.5 && v.wants { 2 } else if !v.wants || v.busy < 0.2 && v.able > 0.8 { 3 } else if v.coin < 0.15 * v.keeps { 4 } else { 5 }
    };
    println!("\n{} times a firm of works could not pay", failed.len());
    let ages = [("in its first year", 0.0, 1.0), ("in the second", 1.0, 2.0), ("to the fifth", 2.0, 5.0), ("later", 5.0, 1e9)];
    let since = |f: &(Day, Vec<Venture>, f64)| f.1.iter().any(|v| v.origin.is_some());
    println!("  {:<26}{:>12}{:>18}", "", "of old", "founded since");
    for (name, lo, hi) in ages {
        let n = |new: bool| failed.iter().filter(|f| since(f) == new && f.2 >= lo && f.2 < hi).count();
        println!("  {name:<26}{:>12}{:>18}", n(false), n(true));
    }
    println!("  {:<26}{:>12}{:>18}{:>10}{:>10}{:>10}{:>10}{:>10}{:>10}", "its largest works lacked", "of old", "founded since", "loans", "trust", "wages", "coin", "standing", "sales");
    let largest = |f: &(Day, Vec<Venture>, f64)| f.1.iter().max_by(|a, b| a.paid.total_cmp(&b.paid)).cloned();
    for (k, name) in LACKED.iter().enumerate() {
        let of: Vec<Venture> = failed.iter().filter_map(largest).filter(|v| lacks(v) == k).collect();
        let mean = |x: &dyn Fn(&Venture) -> f64| of.iter().map(x).sum::<f64>() / of.len().max(1) as f64;
        let n = |new: bool| of.iter().filter(|v| v.origin.is_some() == new).count();
        println!("  {name:<26}{:>12}{:>18}{:>10.0}{:>10.0}{:>10.0}{:>10.0}{:>10.0}{:>10.0}", n(false), n(true), mean(&|v| v.owes[0]), mean(&|v| v.owes[1]), mean(&|v| v.owes[2]), mean(&|v| v.coin), mean(&|v| v.standing), mean(&|v| v.sales));
    }
    let mut goods: BTreeMap<GoodId, u32> = BTreeMap::new();
    for v in failed.iter().filter_map(largest) { *goods.entry(v.good).or_default() += 1; }
    let mut goods: Vec<(u32, GoodId)> = goods.into_iter().map(|(g, n)| (n, g)).collect();
    goods.sort_by(|a, b| b.cmp(a));
    println!("  they made: {}", goods.iter().take(16).map(|(n, g)| format!("{} {n}", facts.goods[*g].name)).collect::<Vec<_>>().join(", "));
    if !each { return; }
    println!("\n{:<11}{:<20}{:>6}{:>7}{:>8}{:>8}{:>8}{:>8}{:>6}{:>6}{:>6}{:>9}{:>9}{:>9}{:>9}{:>9}{:>9}", "day", "makes", "small", "years", "price", "a run", "thought", "a run", "busy", "able", "fed", "coin", "loans", "trust", "wages", "stands", "sales");
    for (day, works, age) in failed {
        for v in works {
            let [price, run, _] = v.told.unwrap_or_default();
            println!(
                "{:<11}{:<20}{:>6}{:>7.1}{:>8.3}{:>8.3}{price:>8.3}{run:>8.3}{:>6.2}{:>6.2}{:>6.2}{:>9.1}{:>9.0}{:>9.1}{:>9.1}{:>9.0}{:>9.0} {}",
                super::names::written(*day), facts.goods[v.good].name, if v.small { "yes" } else { "" }, age, v.brings, v.each, v.busy, v.able, v.fed, v.coin, v.owes[0], v.owes[1], v.owes[2], v.standing, v.sales, LACKED[lacks(v)]
            );
        }
    }
}
