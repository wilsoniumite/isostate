//! Somebody's days in plain lines: what a group, the farms of a town, a works, a bank or a
//! merchant had, bid, asked, got and was paid, and what a good did at its stall. For finding
//! out why a figure of the whole region is what it is.

use super::Command;
use super::args::Args;
use super::edits::Edits;
use super::figures::{self, short};
use super::names::{self, ware, ware_name, written};
use super::run::begin;
use super::setup::{Setup, setup_help};
use base::*;
use board::{Board, LivesOn};
use facts::Ware;
use std::collections::BTreeMap;
use world::{Ear, Lent, World, kind};

pub(crate) const FOLLOW: Command = Command {
    name: "follow",
    short: "follows a few people, farms, works or banks through their days",
    help: concat!(
        "
iso-run follow: lives a region and tells, in plain lines, what some of those in it had, bid,
asked, got and paid. By the week; or by the day.

  iso-run follow --number 7 --quick --before 0 --to 1750-03 --who poor,rich,farms --good bread,flour
  iso-run follow --number 7 --quick --before 0 --to 1751 --every 30 --who works:flour,bank --loans

  --town NAME         whose people and stalls. Without it, a town of the middle size
  --who LIST          poor, rich, farmers, all (groups), farms, bank, merchants, works, council,
                      state; works:flour for those that make a thing; or G12, W3, F1, M4, B0,
                      P7 for one by its number (default: poor,rich,farmers,farms)
  --good LIST         goods, trades, rooms, loans, by the names of `iso-run figures --wares`:
                      what each did at its stall every week it met, and who stood there
  --since DAY         says nothing before it (1750-03 or 1750-03-01)
  --to DAY            stops before it (default: a quarter of a year after it opens)
  --every N           sums up N days in one paragraph (default 7)
  --acts              also everything they had done in the books
  --thinks [NAMES]    what they have in mind: figures whose names begin like this, with commas
                      between them, or `all`
  --loans             every new loan in the region, by who borrowed against what, and the largest
  --edits FILE        changes made on the way; `iso-run edits --help` says how they look. Those who
                      begin on the way are followed too, where they were asked for by a kind
  --country           a line for the whole region each time: people, hunger, work, stores
  --towns             at the end: every town, with what its land bears and its stores hold,
                      and how much the roads wind from one to the next
",
        setup_help!()
    ),
    run,
};

struct Asked {
    town: Option<String>,
    who: Vec<String>,
    goods: Vec<WareId>,
    from: Day,
    to: Day,
    every: i32,
    acts: bool,
    thinks: Option<Vec<String>>,
    loans: bool,
    country: bool,
    towns: bool,
    edits: Edits,
}

fn list(text: &str) -> Vec<String> { text.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect() }

impl Asked {
    fn from(args: &mut Args, facts: &facts::Catalogue) -> Result<Asked, String> {
        Ok(Asked {
            town: args.text("town")?,
            who: list(&args.text("who")?.unwrap_or_else(|| "poor,rich,farmers,farms".to_string())),
            goods: list(&args.text("good")?.unwrap_or_default()).iter().map(|n| ware(facts, n)).collect::<Result<_, _>>()?,
            from: args.text("since")?.map(|t| names::day(&t)).transpose()?.unwrap_or(Day(i32::MIN / 2)),
            to: args.text("to")?.map(|t| names::day(&t)).transpose()?.unwrap_or(Day(i32::MIN)),
            every: args.number("every", 7)?.max(1),
            acts: args.flag("acts"),
            thinks: args.text("thinks")?.map(|t| list(&t)),
            loans: args.flag("loans"),
            country: args.flag("country"),
            towns: args.flag("towns"),
            edits: Edits::from(args)?,
        })
    }
}

fn run(args: &mut Args) -> Result<(), String> {
    let setup = Setup::from(args)?;
    let asked = Asked::from(args, &setup.facts)?;
    args.done()?;
    let mut world = begin(&setup)?;
    // Nobody is on the board before the first night, and groups have their lines from then on.
    let town = match &asked.town {
        Some(name) => figures::town(world.board(), name).ok_or_else(|| format!("there is no town \"{name}\""))?,
        None => middling(world.board()),
    };
    let line = &world.board().towns[town];
    println!("{}: {} in the town, {} on its land", line.name, line.people, line.country);
    let mut whom = find(&world, &setup, town, &asked.who, true)?;
    let listens = |whom: &[Party]| Some(Ear::new(whom.to_vec(), asked.goods.iter().map(|g| (town, *g)).collect()));
    world.listen(listens(&whom));

    let mut notes: BTreeMap<Party, Notes> = BTreeMap::new();
    let mut loans = Loans::default();
    let mut since = 0;
    while world.today() + 1 < asked.to {
        let edits = asked.edits.on(world.today() + 1, &world);
        world.day(&edits).map_err(|why| super::run::why_stopped(&why, &setup, world.board()))?;
        let day = world.today();
        if !asked.edits.all.is_empty() && day.of_week() == 0 {
            // Somebody new, whom nobody could have named on the first day.
            let kinds: Vec<String> = asked.who.iter().filter(|w| w.starts_with("works")).cloned().collect();
            let now = find(&world, &setup, town, &kinds, false)?;
            if now.iter().any(|w| !whom.contains(w)) {
                whom.extend(now.into_iter().filter(|w| !whom.contains(w)).collect::<Vec<_>>());
                world.listen(listens(&whom));
            }
        }
        if day < asked.from { continue; }
        for who in &whom { notes.entry(*who).or_default().take(&world, *who); }
        for good in &asked.goods { stall(&world, &setup, town, *good); }
        if asked.loans { loans.take(&world); }
        since += 1;
        if since < asked.every && world.today() + 1 < asked.to { continue; }
        since = 0;
        if asked.country {
            country(&world, &setup);
            hungry(&world, &setup);
            balance(&mut world, &setup);
        }
        for who in &whom {
            tell(&world, &setup, *who, &notes.remove(who).unwrap_or_default(), &asked);
        }
        if asked.loans { std::mem::take(&mut loans).tell(&world, &setup); }
    }
    if asked.towns { towns(&world, &setup); }
    Ok(())
}

/// The town that as many people are larger than smaller.
fn middling(board: &Board) -> TownId {
    let mut all: Vec<(u32, TownId)> = board.towns_alive().map(|(id, t)| (t.everybody(), id)).collect();
    all.sort_unstable();
    all[all.len() / 2].1
}

/// Whom the words mean, among those who are there now.
fn find(world: &World, setup: &Setup, town: TownId, words: &[String], says: bool) -> Result<Vec<Party>, String> {
    let board = world.board();
    let groups = || board.groups.iter().filter(|(_, g)| g.town == town && g.gone.is_none());
    let heads = |g: &board::GroupLine| (g.women + g.men + g.children).max(1);
    let each = |g: &board::GroupLine| g.coin.to_f64() / heads(g) as f64;
    // The usual one of a kind: with the most people in it.
    let most = |kind: &dyn Fn(&board::GroupLine) -> bool| groups().filter(|(_, g)| kind(g)).max_by_key(|(id, g)| (heads(g), std::cmp::Reverse(*id))).map(|(id, _)| Party::Group(id));
    let mut out = Vec::new();
    for word in words {
        let number = || word[1..].parse::<u32>().ok();
        let first = word.chars().next().unwrap_or(' ');
        let found: Vec<Party> = match word.as_str() {
            "all" => groups().map(|(id, _)| Party::Group(id)).collect(),
            "poor" => most(&|g| g.trade.is_some_and(|t| setup.facts.trades[t].usual_for.contains(&facts::Task::Hauling))).into_iter().collect(),
            "farmers" => most(&|g| g.lives_on == LivesOn::Land).into_iter().collect(),
            "rich" => {
                let rich = groups().filter(|(_, g)| matches!(g.lives_on, LivesOn::Property)).max_by(|a, b| each(a.1).total_cmp(&each(b.1)).then(heads(a.1).cmp(&heads(b.1))).then(b.0.cmp(&a.0)));
                rich.map(|(id, _)| Party::Group(id)).into_iter().collect()
            }
            "farms" => vec![Party::Farms(town)],
            "council" => vec![Party::Council(town)],
            "state" => vec![Party::State],
            "bank" => board.banks.iter().filter(|(_, b)| b.town == town && b.gone.is_none()).map(|(id, _)| Party::Bank(id)).collect(),
            "merchants" => world.books().purses().filter(|(_, p)| p.home == town && matches!(p.owner, Party::Merchant(_))).map(|(_, p)| p.owner).collect(),
            _ if word.starts_with("works") => {
                let makes = word.split_once(':').map(|(_, good)| good);
                let good = |r: RecipeId, name: &str| setup.facts.recipes[r].makes.iter().any(|(g, _)| setup.facts.goods[*g].name == name);
                board.works.iter().filter(|(_, w)| w.town == town && makes.is_none_or(|m| w.makes.iter().any(|o| good(o.recipe, m)))).map(|(id, _)| Party::Works(id)).collect()
            }
            _ => match (first, number()) {
                ('G', Some(n)) => vec![Party::Group(GroupId(n))],
                ('W', Some(n)) => vec![Party::Works(WorksId(n))],
                ('F', Some(n)) => vec![Party::Firm(FirmId(n))],
                ('M', Some(n)) => vec![Party::Merchant(MerchantId(n))],
                ('B', Some(n)) => vec![Party::Bank(BankId(n))],
                ('P', Some(n)) => vec![Party::Project(ProjectId(n))],
                _ => return Err(format!("nobody is called \"{word}\"; `iso-run follow --help` says whom one can follow")),
            },
        };
        if found.is_empty() && says { println!("nobody here is \"{word}\""); }
        out.extend(found.into_iter().filter(|p| !out.contains(p)).collect::<Vec<_>>());
    }
    Ok(out)
}

pub(crate) fn called(world: &World, setup: &Setup, who: Party) -> String {
    let (board, facts) = (world.board(), &setup.facts);
    let town = |t: TownId| board.towns.get(t).map_or("?".to_string(), |l| l.name.clone());
    match who {
        Party::Group(id) => match board.groups.get(id) {
            Some(g) => {
                let lives = g.trade.map_or(format!("{:?}", g.lives_on).to_lowercase(), |t| facts.trades[t].name.clone());
                format!("G{} {lives} b.{} ({} women, {} men, {} children)", id.0, g.born, g.women, g.men, g.children)
            }
            None => format!("G{}", id.0),
        },
        Party::Works(id) => board.works.get(id).map_or(format!("W{}", id.0), |w| {
            let makes: Vec<&str> = w.makes.iter().map(|o| facts.recipes[o.recipe].name.as_str()).collect();
            format!("W{} {} x{} {:?} busy {:.2} hands {:.1} ({})", id.0, w.name, w.how_many, w.state, w.busy, w.hands, makes.join(", "))
        }),
        Party::Farms(t) => format!("the farms of {}", town(t)),
        Party::Council(t) => format!("the council of {}", town(t)),
        Party::Bank(id) => format!("B{} the bank of {}", id.0, board.banks.get(id).map_or("?".to_string(), |b| town(b.town))),
        Party::Merchant(id) => format!("M{} merchant", id.0),
        Party::Firm(id) => board.firms.get(id).map_or(format!("F{}", id.0), |f| format!("F{} {}", id.0, f.name)),
        // A company stands on the board as a project of its own.
        Party::Project(id) => board.projects.get(id).map_or(format!("P{}", id.0), |p| if p.for_whom == who { format!("the company P{} of {}", id.0, town(p.town)) } else { format!("P{} for {} {:?}", id.0, called(world, setup, p.for_whom), p.state) }),
        other => format!("{other:?}").to_lowercase(),
    }
}

/// Which kind somebody is, for sums.
/// Four figures that count, whatever the size.
fn n(x: f64) -> String {
    let a = x.abs();
    if a == 0.0 { "0".to_string() } else if a >= 1.0e5 { short(Some(x as f32)) } else if a >= 100.0 { format!("{x:.0}") } else if a >= 10.0 { format!("{x:.1}") } else if a >= 1.0 { format!("{x:.2}") } else if a >= 0.01 { format!("{x:.4}") } else { format!("{x:.6}") }
}

/// What one of them did in the days that are summed up.
#[derive(Default)]
struct Notes {
    /// By ware: the most that was asked for in all, the highest price named, bought, for coin.
    bids: BTreeMap<WareId, [f64; 4]>,
    /// By ware: offered, the lowest ask, sold, for coin.
    asks: BTreeMap<WareId, [f64; 4]>,
    came: BTreeMap<String, f64>,
    went: BTreeMap<String, f64>,
    /// What was made, eaten and used, by why.
    runs: BTreeMap<(String, GoodId), f64>,
    acts: Vec<String>,
}

impl Notes {
    fn take(&mut self, world: &World, who: Party) {
        let heard = world.heard();
        for (_, ware, b) in heard.bids.iter().filter(|b| b.2.who == who) {
            let e = self.bids.entry(*ware).or_default();
            e[0] += b.steps.iter().map(|s| s.1.to_f64()).sum::<f64>();
            e[1] = b.steps.iter().filter(|s| s.1.is_some()).map(|s| s.0.to_f64()).fold(e[1], f64::max);
        }
        for (_, ware, a) in heard.asks.iter().filter(|a| a.2.who == who) {
            let e = self.asks.entry(*ware).or_insert([0.0, f64::INFINITY, 0.0, 0.0]);
            e[0] += a.amount.to_f64();
            e[1] = e[1].min(a.least.to_f64());
        }
        for t in &heard.trades {
            if t.buyer == who {
                let e = self.bids.entry(t.ware).or_default();
                (e[2], e[3]) = (e[2] + t.amount.to_f64(), e[3] + t.coin.to_f64());
            }
            if t.seller == who {
                let e = self.asks.entry(t.ware).or_insert([0.0, f64::INFINITY, 0.0, 0.0]);
                (e[2], e[3]) = (e[2] + t.amount.to_f64(), e[3] + t.coin.to_f64());
            }
        }
        for r in &heard.paid {
            if r.to == who { *self.came.entry(format!("{} ({})", r.why, kind(r.from))).or_default() += r.coin.to_f64(); }
            if r.from == who { *self.went.entry(format!("{} ({})", r.why, kind(r.to))).or_default() += r.coin.to_f64(); }
        }
        for r in heard.runs.iter().filter(|r| r.who == who) {
            for (g, a) in &r.goods { *self.runs.entry((r.why.clone(), *g)).or_default() += a; }
        }
        self.acts.extend(heard.acts.iter().filter(|a| a.0 == who).map(|a| format!("{} {}", written(world.today()), a.1)));
    }
}

fn joined(some: impl Iterator<Item = String>) -> String { some.collect::<Vec<_>>().join(", ") }

fn tell(world: &World, setup: &Setup, who: Party, notes: &Notes, asked: &Asked) {
    let (facts, books) = (&setup.facts, world.books());
    let coin: f64 = books.purses_of(who).into_iter().map(|p| books.coin(p).to_f64()).sum();
    let mut goods: BTreeMap<GoodId, f64> = BTreeMap::new();
    for s in books.stores_of(who) {
        for (g, a) in &books.store(s).goods { *goods.entry(*g).or_default() += a.to_f64(); }
    }
    let thinks: BTreeMap<String, f64> = world.thinks(who).into_iter().collect();
    let think = |name: &str| thinks.get(name).copied().unwrap_or(0.0);
    let owes: f64 = world.owed_by(who).iter().map(|l| l.owed.to_f64()).sum();
    println!("{}  {}", written(world.today()), called(world, setup, who));
    let mut first = format!("    purse {}", n(coin));
    if owes > 0.0 { first.push_str(&format!("  owes {}", n(owes))); }
    if let Party::Group(id) = who
        && let (Some(g), Some(food)) = (world.board().groups.get(id), facts.want("food"))
    {
        let kcal: f64 = goods.iter().map(|(g, a)| facts.goods[*g].serves.iter().find(|s| s.0 == food).map_or(0.0, |s| s.1 * a)).sum();
        let week = facts.wants[food].least * think("mouths") / rate::WEEKS_IN_YEAR;
        first.push_str(&format!(
            "  saved {}  income {}/yr (bare {})  larder {:.1} weeks of the least  body {:.2}{}  hours: hired {} idle {} bench {}",
            n(g.coin.to_f64() - coin), n(think("income")), n(think("bare")), kcal / week.max(1e-9), think("body"), if think("poor") > 0.5 { " POOR" } else { "" },
            n(think("hours.own") + think("hours.other")), n(think("free.own") + think("free.other")), n(think("bench.hours") / 6.0),
        ));
    }
    println!("{first}");
    let sums = |of: &BTreeMap<String, f64>| {
        let mut all: Vec<_> = of.iter().filter(|x| *x.1 > 0.0).collect();
        all.sort_by(|a, b| b.1.total_cmp(a.1).then(a.0.cmp(b.0)));
        joined(all.into_iter().map(|(w, c)| format!("{w} {}", n(*c))))
    };
    if !notes.came.is_empty() { println!("    was paid: {}", sums(&notes.came)); }
    if !notes.went.is_empty() { println!("    paid: {}", sums(&notes.went)); }
    let trades = |of: &BTreeMap<WareId, [f64; 4]>, verb: &str, got: &str| {
        let mut all: Vec<_> = of.iter().collect();
        all.sort_by(|a, b| b.1[3].total_cmp(&a.1[3]).then(b.1[0].total_cmp(&a.1[0])).then(a.0.cmp(b.0)));
        joined(all.into_iter().take(24).map(|(w, e)| {
            let each = if e[2] > 0.0 { format!(" for {} (at {})", n(e[3]), n(e[3] / e[2])) } else { String::new() };
            format!("{} {verb} {} @{} {got} {}{each}", ware_name(facts, *w), n(e[0]), if e[1].is_finite() { n(e[1]) } else { "-".to_string() }, n(e[2]))
        }))
    };
    if !notes.bids.is_empty() { println!("    buys: {}", trades(&notes.bids, "wants", "got")); }
    if !notes.asks.is_empty() { println!("    sells: {}", trades(&notes.asks, "offers", "sold")); }
    let mut by: BTreeMap<&str, Vec<(GoodId, f64)>> = BTreeMap::new();
    for ((why, good), much) in &notes.runs { by.entry(why).or_default().push((*good, *much)); }
    for (why, mut list) in by {
        list.sort_by(|a, b| (b.1.abs() * facts.goods[b.0].weight_t.max(1e-6)).total_cmp(&(a.1.abs() * facts.goods[a.0].weight_t.max(1e-6))));
        println!("    {why}: {}", joined(list.iter().take(16).map(|(g, a)| format!("{} {}", facts.goods[*g].name, n(*a)))));
    }
    let mut there: Vec<_> = goods.into_iter().collect();
    there.sort_by(|a, b| (b.1 * facts.goods[b.0].weight_t.max(1e-6)).total_cmp(&(a.1 * facts.goods[a.0].weight_t.max(1e-6))).then(a.0.cmp(&b.0)));
    if !there.is_empty() { println!("    has: {}", joined(there.iter().take(20).map(|(g, a)| format!("{} {}", facts.goods[*g].name, n(*a))))); }
    if let Some(names) = &asked.thinks {
        let all = names.iter().any(|n| n == "all");
        println!("    thinks: {}", joined(thinks.iter().filter(|(k, _)| all || names.iter().any(|n| k.starts_with(n.as_str()))).map(|(k, v)| format!("{k} {}", n(*v)))));
    }
    if asked.acts { for a in &notes.acts { println!("    did: {a}"); } }
}

/// What a ware did at its stall today, if it met.
pub(crate) fn stall(world: &World, setup: &Setup, town: TownId, ware: WareId) {
    let l = &world.board().wares[(town, ware)];
    if l.met != world.today() { return; }
    let heard = world.heard();
    let price = |p: Option<Price>| p.map_or("-".to_string(), |p| n(p.to_f64()));
    let mut asks: BTreeMap<&str, (f64, f64, f64)> = BTreeMap::new();
    for (_, _, a) in heard.asks.iter().filter(|a| (a.0, a.1) == (town, ware)) {
        let e = asks.entry(kind(a.who)).or_insert((0.0, f64::INFINITY, 0.0));
        *e = (e.0 + a.amount.to_f64(), e.1.min(a.least.to_f64()), e.2.max(a.least.to_f64()));
    }
    let mut bids: BTreeMap<&str, (f64, f64, f64)> = BTreeMap::new();
    for (_, _, b) in heard.bids.iter().filter(|b| (b.0, b.1) == (town, ware)) {
        let e = bids.entry(kind(b.who)).or_insert((0.0, 0.0, 0.0));
        let steps = b.steps.iter().filter(|s| s.1.is_some());
        *e = (e.0 + steps.clone().map(|s| s.1.to_f64()).sum::<f64>(), steps.map(|s| s.0.to_f64()).fold(e.1, f64::max), e.2 + b.spend.to_f64());
    }
    let mut moved: BTreeMap<(&str, &str), (f64, f64)> = BTreeMap::new();
    for t in heard.trades.iter().filter(|t| (t.town, t.ware) == (town, ware)) {
        let e = moved.entry((kind(t.seller), kind(t.buyer))).or_default();
        *e = (e.0 + t.amount.to_f64(), e.1 + t.coin.to_f64());
    }
    println!("{}  [{}] price {} (slow {}, next {})  this month sold {} short {} offered {}  stored {} made {} used {}", written(world.today()), ware_name(&setup.facts, ware), price(l.price), price(l.slow), price(l.next), n(l.sold.to_f64().0), n(l.lacking().to_f64().0), n(l.offered.to_f64().0), n(l.stored.to_f64()), n(l.made.to_f64().0), n(l.used.to_f64().0));
    if !asks.is_empty() { println!("      asks: {}", joined(asks.iter().map(|(k, e)| format!("{k} {} @{}..{}", n(e.0), n(e.1), n(e.2))))); }
    if !bids.is_empty() { println!("      bids: {}", joined(bids.iter().map(|(k, e)| format!("{k} {} up to {} with {} coin", n(e.0), n(e.1), n(e.2))))); }
    if !moved.is_empty() { println!("      sold: {}", joined(moved.iter().map(|((a, b), e)| format!("{a} to {b} {} for {}", n(e.0), n(e.1))))); }
}

/// New loans, by who borrowed and against what.
#[derive(Default)]
struct Loans { by: BTreeMap<(&'static str, &'static str), (u32, f64)>, large: Vec<Lent> }

impl Loans {
    fn take(&mut self, world: &World) {
        for l in world.lent_today() {
            let e = self.by.entry((kind(l.to), l.against)).or_default();
            *e = (e.0 + 1, e.1 + l.coin.to_f64());
            self.large.push(l);
        }
    }
    fn tell(mut self, world: &World, setup: &Setup) {
        let all: f64 = world.board().banks.iter().map(|(_, b)| b.lent.to_f64()).sum();
        println!("{}  new loans: {}; lent by all banks {}", written(world.today()), joined(self.by.iter().map(|((who, what), (many, coin))| format!("{many} to {who} against {what} {}", n(*coin)))), n(all));
        self.large.sort_by(|a, b| b.coin.cmp(&a.coin).then(a.deal.cmp(&b.deal)));
        for l in self.large.iter().take(3) {
            println!("      {} to {} at {} for {} days against {}, from {}", n(l.coin.to_f64()), called(world, setup, l.to), n(l.rate.to_f64()), l.days, l.against, called(world, setup, l.by));
        }
    }
}

/// The whole region in one line, and what it has to eat.
/// Pounds for a million kilocalories of the cheapest thing for sale in a town that can be eaten
/// as it is. Wheat in a barn is no meal.
fn meal(world: &World, facts: &facts::Catalogue, town: TownId) -> f64 {
    let Some(want) = facts.want("food") else { return f64::INFINITY };
    let of = |g: &facts::Good| g.serves.iter().find(|s| s.0 == want).map_or(0.0, |s| s.1);
    facts.goods.iter().filter(|(_, g)| of(g) > 0.0).filter_map(|(id, g)| {
        let l = &world.board().wares[(town, facts.ware(Ware::Good(id)))];
        Some(l.price.or(l.next)?.to_f64() / of(g))
    }).fold(f64::INFINITY, f64::min)
}

/// Who is hungry in the whole country, by trade, and whether it is coin that is lacking or food:
/// the last three columns say for how long their coin would buy the least a body needs, at what
/// the cheapest meal costs in their town.
fn hungry(world: &World, setup: &Setup) {
    let (board, facts) = (world.board(), &setup.facts);
    let Some(food) = facts.want("food") else { return };
    let least = facts.wants[food].least;
    let meals: Vec<f64> = (0..board.towns.len()).map(|t| meal(world, facts, TownId::new(t))).collect();
    let mut by: BTreeMap<String, [f64; 7]> = BTreeMap::new();
    for (_, g) in board.groups.iter().filter(|(_, g)| g.gone.is_none()) {
        let heads = (g.women + g.men + g.children) as f64;
        if heads <= 0.0 { continue; }
        let who = g.trade.map_or(format!("{:?}", g.lives_on).to_lowercase(), |t| facts.trades[t].name.clone());
        let row = by.entry(who).or_default();
        row[0] += heads;
        if g.hungry_months <= 0.0 { continue; }
        row[1] += heads;
        row[2] += g.income.iter().map(|x| x.to_f64().0).sum::<f64>() * heads;
        row[3] += g.at_work as f64;
        let weeks = g.coin.to_f64() / (heads * least * 0.85 * meals[g.town.index()] / rate::WEEKS_IN_YEAR).max(1e-9);
        row[if weeks < 1.0 { 4 } else if weeks < 8.0 { 5 } else { 6 }] += heads;
    }
    // Works by what they make, and how busy they are.
    let mut works: BTreeMap<String, (u32, f64, f64)> = BTreeMap::new();
    for (_, w) in board.works.iter().filter(|(_, w)| !matches!(w.state, board::WorksState::Gone | board::WorksState::Cold)) {
        for o in &w.makes {
            let row = works.entry(facts.recipes[o.recipe].name.clone()).or_default();
            row.0 += 1;
            row.1 += w.busy as f64;
            row.2 += o.a_month.to_f64().0;
        }
    }
    println!("      works running (busy): {}", joined(works.iter().map(|(name, w)| format!("{name} {} ({:.2})", w.0, w.1 / w.0 as f64))));
    // What is wanted most in vain beside food, by how much dearer it is than it used to be.
    let mut dear: BTreeMap<GoodId, (f64, f64, f64)> = BTreeMap::new();
    for (t, _) in board.towns_alive() {
        for (g, _) in facts.goods.iter() {
            let l = &board.wares[(t, facts.ware(Ware::Good(g)))];
            let Some(p) = l.price.or(l.turned_away) else { continue };
            let row = dear.entry(g).or_default();
            row.0 += p.to_f64().max(1e-9).ln();
            row.1 += 1.0;
            row.2 += l.lacking().to_f64().0;
        }
    }
    let first = world.first_worth();
    let mut dear: Vec<_> = dear.into_iter().filter(|(g, d)| d.1 >= 5.0 && first[g.index()] > 0.0).map(|(g, d)| ((d.0 / d.1).exp() / first[g.index()], g, d)).collect();
    dear.sort_by(|a, b| b.0.total_cmp(&a.0));
    println!("      dearest beside the first price: {}", joined(dear.iter().take(24).map(|(x, g, d)| format!("{} x{} (short {})", facts.goods[*g].name, n(*x), n(d.2)))));
    // A debt that grows faster than anybody could pay shows here first.
    let debts = world.most_owed(4).into_iter().map(|l| format!("{} lent {} owes {} at {:.0} % against {}", kind(l.to), n(l.coin.to_f64()), n(l.owed.to_f64()), l.rate.to_f64() * 100.0, l.against));
    println!("      largest debts: {}", joined(debts));
    // Where all coin lies: whoever has too little of it stops paying wages.
    let mut coin: BTreeMap<String, (f64, f64)> = BTreeMap::new();
    for (_, p) in world.books().purses().filter(|(_, p)| !p.closed) {
        let who = match p.owner {
            Party::Group(g) => format!("people on {:?}", board.groups[g].lives_on).to_lowercase(),
            other => kind(other).to_string(),
        };
        coin.entry(who).or_default().0 += p.coin.to_f64();
    }
    for (_, g) in board.groups.iter().filter(|(_, g)| g.gone.is_none()) {
        coin.entry(format!("people on {:?}", g.lives_on).to_lowercase()).or_default().1 += g.income.iter().map(|x| x.to_f64().0).sum::<f64>() * (g.women + g.men + g.children) as f64;
    }
    let mut coin: Vec<_> = coin.into_iter().collect();
    coin.sort_by(|a, b| b.1.0.total_cmp(&a.1.0));
    println!("      coin in purses (income a year): {}", joined(coin.iter().map(|(who, c)| if c.1 > 0.0 { format!("{who} {} ({})", n(c.0), n(c.1)) } else { format!("{who} {}", n(c.0)) })));
    println!("      {:<14} {:>8} {:>8} {:>10} {:>8}   coin for: {:>8} {:>8} {:>8}", "hungry", "heads", "hungry", "pounds/yr", "at work", "<1 week", "1 to 8", "more");
    let mut rows: Vec<_> = by.into_iter().collect();
    rows.sort_by(|a, b| b.1[1].total_cmp(&a.1[1]).then(a.0.cmp(&b.0)));
    for (who, r) in rows.iter().filter(|r| r.1[1] > 0.0).take(12) {
        println!("      {who:<14} {:>8.0} {:>8.0} {:>10.2} {:>8.0}   {:>18.0} {:>8.0} {:>8.0}", r[0], r[1], r[2] / r[1], r[3], r[4], r[5], r[6]);
    }
}

/// Where the food of the whole country came from and went since the last report: thousands of
/// millions of kilocalories, corn reckoned as the flour in it.
fn balance(world: &mut World, setup: &Setup) {
    let on_table = world.food_in();
    let sums = world.sums();
    let mut by: BTreeMap<(&str, &str), (f64, BTreeMap<GoodId, f64>)> = BTreeMap::new();
    for ((who, why, good), much) in &sums {
        let food = much * on_table[good.index()] / 1000.0;
        if food == 0.0 { continue; }
        let row = by.entry((*who, why.as_str())).or_default();
        row.0 += food;
        *row.1.entry(*good).or_default() += food;
    }
    let mut rows: Vec<_> = by.into_iter().filter(|r| r.1.1.values().any(|x| x.abs() > 0.05)).collect();
    rows.sort_by(|a, b| b.1.0.total_cmp(&a.1.0).then(a.0.cmp(&b.0)));
    let lies: f64 = world.books().stores().flat_map(|(_, s)| s.goods.iter()).map(|(g, a)| a.to_f64() * on_table[g.index()]).sum::<f64>() / 1000.0;
    // In whose barns and larders, and what it is.
    let mut whose: BTreeMap<(&'static str, String), f64> = BTreeMap::new();
    for (_, s) in world.books().stores() {
        let who = world::kind(s.owner);
        for (g, a) in &s.goods { *whose.entry((who, setup.facts.goods[*g].name.clone())).or_default() += a.to_f64() * on_table[g.index()] / 1000.0; }
    }
    let mut whose: Vec<_> = whose.into_iter().filter(|x| x.1 >= 0.05).collect();
    whose.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    println!("      food, thousand Mkcal: {:.1} in all stores: {}", lies, whose.iter().take(16).map(|((who, good), n)| format!("{who} {good} {n:.1}")).collect::<Vec<_>>().join(", "));
    for ((who, why), (sum, goods)) in rows {
        let mut goods: Vec<_> = goods.into_iter().collect();
        goods.sort_by(|a, b| b.1.abs().total_cmp(&a.1.abs()).then(a.0.cmp(&b.0)));
        println!("        {:>8.1}  {who} {why}: {}", sum, joined(goods.iter().take(7).map(|(g, x)| format!("{} {x:.1}", setup.facts.goods[*g].name))));
    }
}

fn country(world: &World, setup: &Setup) {
    let (board, facts, books) = (world.board(), &setup.facts, world.books());
    let (mut heads, mut work, mut looking, mut coin) = (0u64, 0u64, 0u64, 0.0);
    for (_, g) in board.groups.iter().filter(|(_, g)| g.gone.is_none()) {
        heads += u64::from(g.women + g.men + g.children);
        work += u64::from(g.at_work);
        looking += u64::from(g.looking);
        coin += g.coin.to_f64();
    }
    let sum = |f: &dyn Fn(&board::LivingLine) -> f32| board.living.iter().map(|(_, l)| f(l) as f64).sum::<f64>();
    println!("{}  THE REGION  {heads} people, hungry {}, born {} died {} in a month; at work {work}, looking {looking}; coin of households {}", written(world.today()), n(sum(&|l| l.hungry as f32)), n(sum(&|l| l.born.0)), n(sum(&|l| l.died.0)), n(coin));
    let Some(food) = facts.want("food") else { return };
    let mut there: BTreeMap<GoodId, BTreeMap<&str, f64>> = BTreeMap::new();
    for (_, s) in books.stores() {
        for (g, a) in &s.goods {
            if facts.goods[*g].serves.iter().any(|s| s.0 == food) || facts.find.used_by.get(*g).into_iter().flatten().any(|r| facts.recipes[*r].makes.iter().any(|(m, _)| facts.goods[*m].serves.iter().any(|s| s.0 == food))) {
                *there.entry(*g).or_default().entry(kind(s.owner)).or_default() += a.to_f64();
            }
        }
    }
    let mut lines: Vec<(f64, String)> = there.iter().map(|(g, by)| {
        let all: f64 = by.values().sum();
        (all * facts.goods[*g].weight_t.max(0.0), format!("{} {} ({})", facts.goods[*g].name, n(all), joined(by.iter().map(|(k, a)| format!("{k} {}", n(*a))))))
    }).collect();
    lines.sort_by(|a, b| b.0.total_cmp(&a.0));
    for l in lines.iter().take(14) { println!("      {}", l.1); }
    // What stands or is meant to stand on the fields, in hectares.
    let mut crops: BTreeMap<CropId, f64> = BTreeMap::new();
    let mut herds: BTreeMap<HerdId, f64> = BTreeMap::new();
    let mut hands = 0.0;
    for (_, t) in board.tracts.iter() {
        for (c, ha) in &t.crops { *crops.entry(*c).or_default() += *ha as f64; }
        for (h, heads) in &t.herds { *herds.entry(*h).or_default() += *heads as f64; }
        hands += t.hands as f64;
    }
    let mut uses: BTreeMap<String, f64> = BTreeMap::new();
    for h in world.land().tracts.iter().flat_map(|(_, t)| t.held.iter().filter(|_| t.into.is_empty())) { *uses.entry(format!("{:?}", h.what).to_lowercase()).or_default() += h.m2 as f64 / 10_000.0; }
    println!("      ground, ha: {}", joined(uses.iter().map(|(u, ha)| format!("{u} {}", n(*ha)))));
    let mut crops: Vec<_> = crops.into_iter().collect();
    crops.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    println!("      fields, ha: {}; hands on the land {}; herds: {}", joined(crops.iter().map(|(c, ha)| format!("{} {}", facts.crops[*c].name, n(*ha)))), n(hands), joined(herds.iter().map(|(h, x)| format!("{} {}", facts.herds[*h].name, n(*x)))));
    // The work of all farms on one day: hours of hands it asks for, and the part that was done.
    let mut work: BTreeMap<String, [f64; 2]> = BTreeMap::new();
    let (mut hands, mut lacks) = (0.0, 0.0);
    for (t, _) in board.towns_alive() {
        let thinks: BTreeMap<String, f64> = world.thinks(Party::Farms(t)).into_iter().collect();
        for (job, need) in thinks.iter().filter_map(|(k, x)| Some((k.strip_prefix("need.")?, x))) {
            let row = work.entry(job.to_string()).or_default();
            row[0] += need;
            row[1] += need * thinks.get(&format!("got.{job}")).copied().unwrap_or(0.0);
        }
        hands += thinks.get("hands").copied().unwrap_or(0.0);
        lacks += thinks.get("lacks_beasts").copied().unwrap_or(0.0);
    }
    println!("      farm work, hours a day (part done): {}; hands hired {}, beasts lacking {}", joined(work.iter().map(|(job, w)| format!("{job} {} ({:.2})", n(w[0]), w[1] / w[0].max(1e-9)))), n(hands), n(lacks));
    // What merchants took from town to town.
    let mut carried: BTreeMap<GoodId, f64> = BTreeMap::new();
    for f in &board.flows { *carried.entry(f.good).or_default() += f.a_month.to_f64().0; }
    let mut carried: Vec<_> = carried.into_iter().map(|(g, a)| (a * facts.goods[g].weight_t.max(0.0), g, a)).collect();
    carried.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    println!("      between towns in a month: {}", joined(carried.iter().take(16).map(|(_, g, a)| format!("{} {}", facts.goods[*g].name, n(*a)))));
    let mut sales = Vec::new();
    for (ware, w) in facts.wares.iter() {
        let Ware::Good(g) = w else { continue };
        if !facts.goods[*g].serves.iter().any(|s| s.0 == food) { continue; }
        let (mut sold, mut short, mut coin) = (0.0, 0.0, 0.0);
        for (t, _) in board.towns_alive() {
            let l = &board.wares[(t, ware)];
            sold += l.sold.to_f64().0;
            short += l.lacking().to_f64().0;
            coin += l.sold.to_f64().0 * l.price.or(l.slow).map_or(0.0, Price::to_f64);
        }
        if sold > 0.0 || short > 0.0 { sales.push((coin, format!("{} {} short {} at {}", facts.goods[*g].name, n(sold), n(short), n(coin / sold.max(1e-9))))); }
    }
    sales.sort_by(|a, b| b.0.total_cmp(&a.0));
    println!("      food sold in a month: {}", joined(sales.into_iter().take(16).map(|s| s.1)));
}

/// Every town in one line: its people, what its land bears, what lies in its stores, and
/// what a body's food costs there.
/// How far it is by the ways from each town to the nearest three, against the straight line.
/// Twice as far is a mountain; ten times as far is a fault.
fn winding(world: &World, facts: &facts::Catalogue) {
    let all: Vec<(&str, Spot)> = world.board().towns_alive().map(|(_, t)| (t.name.as_str(), t.middle)).collect();
    let mut winds: Vec<(f64, f64, &str, &str)> = Vec::new();
    let mut none = 0;
    for (i, a) in all.iter().enumerate() {
        let mut near: Vec<(f64, usize)> = all.iter().enumerate().filter(|(j, _)| *j != i).map(|(j, b)| (a.1.far(b.1) / 1000.0, j)).collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        for (km, j) in near.into_iter().take(3) {
            match world.ways().route(world.land(), a.1, all[j].1, &world.board().rates, facts::Travels::Loose, facts) {
                Some(r) => winds.push((r.km as f64 / km.max(0.1), r.km as f64, a.0, all[j].0)),
                None => none += 1,
            }
        }
    }
    if winds.is_empty() { return; }
    winds.sort_by(|a, b| a.0.total_cmp(&b.0));
    let at = |share: f64| winds[((winds.len() - 1) as f64 * share) as usize].0;
    println!("roads to the nearest three towns, times the straight line: half under {:.2}, nine in ten under {:.2}, no way {none}", at(0.5), at(0.9));
    for w in winds.iter().rev().take(5) { println!("  {} to {}: {:.0} km, {:.1} times", w.2, w.3, w.1, w.0); }
}

fn towns(world: &World, setup: &Setup) {
    winding(world, &setup.facts);
    let (board, facts, books) = (world.board(), &setup.facts, world.books());
    let on_table = world.food_in();
    let many = board.towns.len();
    let (mut plough, mut grows, mut stores, mut coin) = (vec![0.0; many], vec![0.0; many], vec![0.0; many], vec![0.0; many]);
    for (id, t) in board.tracts.iter() {
        let Some(m) = t.market.map(|m| m.index()) else { continue };
        plough[m] += world.land().tracts[id].held.iter().filter(|h| h.what == land::Use::Plough).map(|h| h.m2 as f64 / 1.0e4).sum::<f64>();
        for (c, ha) in &t.crops {
            let crop = &facts.crops[*c];
            // At its best yield, so what it says is a measure of what was sown and no forecast.
            grows[m] += *ha as f64 * crop.leaves(crop.yields_t_ha).iter().map(|(g, n)| on_table[g.index()] * n).sum::<f64>();
        }
    }
    for (_, s) in books.stores() { stores[s.town.index()] += s.goods.iter().map(|(g, a)| on_table[g.index()] * a.to_f64()).sum::<f64>(); }
    for (_, g) in board.groups.iter().filter(|(_, g)| g.gone.is_none()) { coin[g.town.index()] += g.coin.to_f64(); }
    println!("\n{:<20} {:>9} {:>8} {:>8} {:>8} {:>9} {:>11} {:>11} {:>9} {:>9} {:>9}", "town", "km e,n", "people", "on land", "hungry", "plough ha", "sown Mkcal/h", "store Mkcal/h", "coin/head", "wage", "food");
    for (id, t) in board.towns_alive() {
        let (n, heads) = (id.index(), t.everybody().max(1) as f64);
        let hungry = board.living.get(id).map_or(0, |l| l.hungry);
        let wage = facts.trades.iter().find(|(_, t)| t.usual_for.contains(&facts::Task::Hauling)).and_then(|(id, _)| board.wares[(TownId::new(n), facts.ware(Ware::Hours(id)))].slow).map_or(0.0, |p| p.to_f64());
        let meal = meal(world, facts, id);
        let (x, y) = t.middle.km();
        println!("{:<20} {:>9} {:>8} {:>8} {:>8} {:>9.0} {:>11.2} {:>11.2} {:>9.2} {:>9.5} {:>9.3}", t.name, format!("{x:.0},{y:.0}"), t.people, t.country, hungry, plough[n], grows[n] / heads, stores[n] / heads, coin[n] / heads, wage, meal);
    }
}
