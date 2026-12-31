//! Who is paid to uphold the laws, how far they are kept, what every answer would have moved, and who buys
//! what offices make: month by month.

use super::Command;
use super::edits::Edits;
use super::names::written;
use super::run::{begin, tell, why_stopped};
use super::setup::{Setup, setup_help};
use base::*;
use board::LIVINGS;
use facts::Ware;
use world::World;

pub(crate) const UPHELD: Command = Command {
    name: "upheld",
    short: "who upholds the laws and how far they are kept, what an answer would have moved, who buys what offices make",
    help: concat!(
        "
iso-run upheld: lives a region and prints, a line for so many days each: the government with its clerks, its
judges and its chest; the councils together, their constables, clerks and coin; and what offices make, who
bought it and what an hour of it cost. At the end every law with the part of the people among whom
it is kept, and for every answer what each way of living would have paid or got, a head.

  iso-run upheld --quick --number 5 --cut 120,160 --before 0 --years 3
  iso-run upheld --quick --number 5 --cut 120,160 --before 0 --from 1900 --years 1 --councils

  --years N           lives so many years (default 3)
  --every N           a line for every so many days (default 91)
  --edits FILE        changes made on the way; `iso-run edits --help` says how they look
  --councils          at the end: every council
  --purses            at the end: the fullest purses, whose they are and, of something being built, what it is
  --hall N            with each line also what is in the mind of the council of the town of this number
  --news X            tells what happened, from this weight up, on the way
",
        setup_help!()
    ),
    run,
};

/// What offices make, and the care that belongs with them.
const OFFICES: [&str; 8] = ["office_work", "banking_insurance", "law_accounts", "doctors_visit", "treatment", "ward_care", "care", "books_newspapers"];

fn run(args: &mut super::args::Args) -> Result<(), String> {
    let setup = Setup::from(args)?;
    let years: i32 = args.number("years", 3)?;
    let every: i32 = args.number("every", 91)?.max(1);
    let edits = Edits::from(args)?;
    let towns = args.flag("councils");
    let purses = args.flag("purses");
    let hall: i64 = args.number("hall", -1)?;
    let news: Option<f32> = args.text("news")?.map(|t| t.parse().map_err(|_| format!("--news takes a number, and not {t}"))).transpose()?;
    args.done()?;
    let facts = &setup.facts;
    let goods: Vec<GoodId> = OFFICES.iter().filter_map(|n| facts.good(n)).collect();
    let mut world = begin(&setup)?;
    let mut rows = vec![Row::of(&world, &goods)];
    // Hours bought in the stretch of days, by good and by kind of buyer.
    let mut bought = vec![[0.0f64; BUYERS.len()]; goods.len()];
    let mut all_bought = Vec::new();
    let stalls = |world: &World| world.board().towns.ids().flat_map(|t| goods.iter().map(move |g| (t, *g))).map(|(t, g)| (t, facts.find.good_ware[g])).collect::<Vec<_>>();
    let mut towns_then = 0;
    for n in 1..=years * calendar::DAYS_IN_YEAR {
        // At the stalls of the towns that have come since as well.
        if world.board().towns.len() != towns_then {
            towns_then = world.board().towns.len();
            let at = stalls(&world);
            world.listen(Some(world::Ear::new(Vec::new(), at)));
        }
        let due = edits.on(world.today() + 1, &world);
        let done = world.day(&due).map_err(|why| why_stopped(&why, &setup, world.board()))?;
        if let Some(least) = news { tell(&done.happenings, least, &setup, world.board()); }
        for t in &world.heard().trades {
            let Ware::Good(g) = facts.wares[t.ware] else { continue };
            if let Some(i) = goods.iter().position(|x| *x == g) { bought[i][buyer(t.buyer)] += t.amount.to_f64(); }
        }
        if n % every == 0 || n == years * calendar::DAYS_IN_YEAR {
            rows.push(Row::of(&world, &goods));
            all_bought.push((world.today(), std::mem::replace(&mut bought, vec![[0.0; BUYERS.len()]; goods.len()])));
            if hall >= 0 { println!("{}  {}", written(world.today()), world.thinks(Party::Council(TownId(hall as u32))).iter().map(|x| format!("{} {:.1}", x.0, x.1)).collect::<Vec<_>>().join(", ")); }
        }
    }
    println!("\nThe government: does it stand, part of its dues that clerks see to, how far people count on its judges, people it pays, pounds in its chest, what it owes, taxes and all it spent in a month. Councils that stand, their people, constables on their round and how far people count on them (both by heads), pounds in their chests, how many are short");
    println!("{:<11}{:>8} {:>6}{:>7}{:>7}{:>7}{:>9}{:>9}{:>8}{:>8}  {:>8}{:>7}{:>7}{:>9}{:>9}", "", "people", "stands", "clerks", "judges", "hands", "chest", "owes", "taxes", "spent", "councils", "watch", "order", "chests", "hungry");
    for r in &rows {
        println!("{:<11}{:>8.0} {:>6}{:>7.2}{:>7.2}{:>7.0}{:>9.0}{:>9.0}{:>8.0}{:>8.0}  {:>8}{:>7.2}{:>7.2}{:>9.0}{:>9.0}", written(r.day), r.people, if r.state[0] > 0.0 { "yes" } else { "no" }, r.state[1], r.state[2], r.state[3], r.state[4], r.state[5], r.state[6], r.state[7], r.councils, r.watch, r.order, r.chests, r.hungry);
    }
    println!("\nWhere all coin lies, in thousands of pounds: {}, and the part of the families that have less than a month's bread and rent; and how much dearer a living becomes in a year, as people have come to know it, in a hundred", HOLDERS.join(", "));
    for r in &rows { println!("{:<11}{}{:>8.2}{:>8.2}", written(r.day), r.coin.iter().map(|x| format!("{:>9.1}", x / 1000.0)).collect::<String>(), r.bare, 100.0 * r.dearer); }
    println!("\nWhat offices make: hours sold in thirty days, asked for in vain, and pounds for one");
    println!("{:<11}{}", "", goods.iter().map(|g| format!("{:>30}", facts.goods[*g].name)).collect::<String>());
    for r in &rows { println!("{:<11}{}", written(r.day), r.offices.iter().map(|o| format!("{:>10.0}{:>9.0}{:>11.4}", o[0], o[1], o[2])).collect::<String>()); }
    println!("\nWho bought it, all measures in each stretch of days: {}", BUYERS.join(", "));
    for (i, g) in goods.iter().enumerate() {
        println!("  {}", facts.goods[*g].name);
        for (day, b) in &all_bought { println!("    {:<11}{}", written(*day), b[i].iter().map(|x| format!("{x:>10.0}")).collect::<String>()); }
    }
    ledgers(&world);
    laws(&world, &setup);
    if towns { councils(&world, &setup); }
    if purses { fullest(&world, &setup); }
    Ok(())
}

const BUYERS: [&str; 8] = ["people", "works", "firms", "merchants", "banks", "councils", "the state", "others"];
fn buyer(who: Party) -> usize {
    match who {
        Party::Group(_) => 0,
        Party::Works(_) => 1,
        Party::Firm(_) => 2,
        Party::Merchant(_) => 3,
        Party::Bank(_) => 4,
        Party::Council(_) => 5,
        Party::State => 6,
        _ => 7,
    }
}

const HOLDERS: [&str; 10] = ["land", "shopwork, offices", "business", "property", "savings and students", "farms", "works and firms", "merchants and banks", "building", "state and councils"];
fn holder(world: &World, who: Party) -> usize {
    match who {
        Party::Group(g) => match world.board().groups.get(g).map(|g| g.lives_on) {
            Some(board::LivesOn::Land) => 0,
            Some(board::LivesOn::Shopwork | board::LivesOn::Office) => 1,
            Some(board::LivesOn::Business) => 2,
            Some(board::LivesOn::Property) => 3,
            _ => 4,
        },
        Party::Farms(_) => 5,
        Party::Works(_) | Party::Firm(_) => 6,
        Party::Merchant(_) | Party::Bank(_) => 7,
        Party::State | Party::Council(_) => 9,
        _ => 8,
    }
}

struct Row { coin: [f64; HOLDERS.len()], bare: f64, dearer: f64, day: Day, people: f64, state: [f64; 8], councils: usize, watch: f64, order: f64, chests: f64, hungry: f64, offices: Vec<[f64; 3]> }

impl Row {
    fn of(world: &World, goods: &[GoodId]) -> Row {
        let (board, t) = (world.board(), &world.board().treasury);
        let month = |l: &[(books::Why, ByMonth<Coin>)]| l.iter().map(|x| x.1.to_f64().0).sum::<f64>();
        let taxes = t.took.iter().filter(|x| x.0 == books::Why::Tax).map(|x| x.1.to_f64().0).sum::<f64>();
        let mut r = Row { coin: [0.0; HOLDERS.len()], bare: 0.0, dearer: board.dearer as f64, day: world.today(), people: 0.0, state: [f64::from(u8::from(t.seat.is_some())), t.clerks as f64, t.court as f64, t.hands as f64, t.coin.to_f64(), t.owes.to_f64(), taxes, month(&t.spent)], councils: 0, watch: 0.0, order: 0.0, chests: 0.0, hungry: 0.0, offices: Vec::new() };
        for (id, line) in board.towns_alive() {
            let n = line.everybody() as f64;
            r.people += n;
            r.hungry += board.living.get(id).map_or(0.0, |l| l.hungry as f64);
            let Some(c) = board.councils.get(id) else { continue };
            r.order += n * c.order as f64;
            if !c.stands { continue; }
            r.councils += 1;
            r.watch += n * c.watch as f64;
            r.chests += c.coin.to_f64();
        }
        (r.watch, r.order) = (r.watch / r.people.max(1.0), r.order / r.people.max(1.0));
        for (_, p) in world.books().purses() { r.coin[holder(world, p.owner)] += p.coin.to_f64(); }
        let (mut poor, mut all) = (0.0, 0.0);
        for (id, g) in board.groups_alive() {
            let n = (g.women + g.men + g.children) as f64;
            let has: f64 = world.books().purses_of(Party::Group(id)).into_iter().map(|p| world.books().coin(p).to_f64()).sum();
            all += n;
            if has < g.income.iter().map(|x| x.at_least_none().to_f64().0).sum::<f64>() * n / 12.0 { poor += n; }
        }
        r.bare = poor / f64::max(all, 1.0);
        for g in goods {
            let mut o = [0.0; 3];
            for (town, _) in board.towns_alive().filter(|t| t.0.index() < board.wares.rows()) {
                let line = &board.wares[(town, world.facts().find.good_ware[*g])];
                o[0] += line.sold.to_f64().0;
                o[1] += line.lacking().to_f64().0;
                o[2] += line.sold.to_f64().0 * line.going.or(line.slow).map_or(0.0, |p| p.to_f64());
            }
            if o[0] > 0.0 { o[2] /= o[0]; }
            r.offices.push(o);
        }
        r
    }
}

/// What came into the public chests in a month and went out of them, by reason.
fn ledgers(world: &World) {
    let t = &world.board().treasury;
    let say = |l: &[(books::Why, ByMonth<Coin>)]| {
        let mut l: Vec<(String, f64)> = l.iter().map(|x| (format!("{:?}", x.0), x.1.to_f64().0)).collect();
        l.sort_by(|a, b| b.1.total_cmp(&a.1));
        l.iter().take(8).map(|x| format!("{} {:.0}", x.0, x.1)).collect::<Vec<_>>().join(", ")
    };
    println!("\nThe government took in a month: {}\n  and spent: {}", say(&t.took), say(&t.spent));
    println!("Coin in all purses of the region: {:.0}", world.books().purses().map(|p| p.1.coin.to_f64()).sum::<f64>());
}

fn laws(world: &World, setup: &Setup) {
    println!("\nThe laws: the answer in force, the part of the people among whom it is kept, the towns where nobody upholds it");
    println!("  and under it each answer: pounds a year that would have changed hands, and what each way of living pays (below nought) or gets, a head: {}", LIVINGS.map(|l| format!("{l:?}")).join(", "));
    for (id, l) in setup.facts.laws.iter() {
        let Some(line) = world.board().laws.get(id) else { continue };
        let towns: Vec<&str> = line.loose.iter().filter_map(|t| world.board().towns.get(*t)).map(|t| t.name.as_str()).collect();
        println!("{:<20}{:<28}{:>5.2}  {}", l.name, l.answers.get(line.answer as usize).map_or("", |a| a.name.as_str()), line.kept, towns.join(", "));
        for (n, a) in l.answers.iter().enumerate() {
            let heads = line.would.get(n).map_or(String::new(), |w| w.iter().map(|x| format!("{x:>9.4}")).collect::<String>());
            println!("    {:<28}{:>12.0} {heads}", a.name, line.moves.get(n).copied().unwrap_or_default());
        }
    }
}

/// The fullest purses, and what all sites together mean to pay for beside what they hold.
fn fullest(world: &World, setup: &Setup) {
    let board = world.board();
    let mut all: Vec<(Coin, Party)> = world.books().purses().map(|(_, p)| (p.coin, p.owner)).collect();
    all.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    println!("\nThe fullest purses: pounds, whose, and of something being built its state, bill, what was spent, the share done and for whom");
    let what = |who: Party| match who {
        Party::Project(id) => board.projects.get(id).map_or(String::new(), |p| {
            let build = match &p.what { board::ProjectWhat::Plant { build, .. } | board::ProjectWhat::Homes { build, .. } | board::ProjectWhat::Public { build, .. } | board::ProjectWhat::Net { build, .. } | board::ProjectWhat::Dam { build, .. } | board::ProjectWhat::Ground { build, .. } => setup.facts.builds[*build].name.clone(), board::ProjectWhat::Way { .. } => "a way".to_string(), _ => "a bore".to_string() };
            format!("{build} {:?} bill {:.0} spent {:.0} done {:.2} for {:?} since {}", p.state, p.bill.to_f64(), p.spent.to_f64(), p.share_done, p.for_whom, written(p.since))
        }),
        _ => String::new(),
    };
    for (coin, who) in all.iter().take(25) { println!("{:>10.0}  {who:?}  {}", coin.to_f64(), what(*who)); }
    let (mut holds, mut wants, mut many) = (0.0, 0.0, 0);
    // By what is built and how it stands: how many, what they hold and want, and the days since they were begun.
    let mut kinds: std::collections::BTreeMap<String, [f64; 4]> = std::collections::BTreeMap::new();
    for (id, p) in board.projects_alive() {
        let coin: f64 = world.books().purses_of(Party::Project(id)).into_iter().map(|x| world.books().coin(x).to_f64()).sum();
        let want = (p.bill - p.spent).to_f64().max(0.0);
        (holds, wants, many) = (holds + coin, wants + want, many + 1);
        let of = what(Party::Project(id));
        let key = of.split(" bill").next().unwrap_or_default().to_string();
        let k = kinds.entry(key).or_default();
        for (sum, x) in k.iter_mut().zip([1.0, coin, want, (world.today() - p.since) as f64]) { *sum += x; }
    }
    let mut kinds: Vec<(String, [f64; 4])> = kinds.into_iter().collect();
    kinds.sort_by(|a, b| b.1[1].total_cmp(&a.1[1]));
    println!("What is being built, by kind and state: how many, pounds they hold, pounds still wanted, days since they were begun on the mean");
    for (k, x) in kinds.iter().take(18) { println!("  {k:<44}{:>7.0}{:>10.0}{:>10.0}{:>7.0}", x[0], x[1], x[2], x[3] / x[0]); }
    println!("{many} things are being built. They hold {holds:.0} and still want {wants:.0} by their bills");
    let banks: f64 = all.iter().filter(|x| matches!(x.1, Party::Bank(_))).map(|x| x.0.to_f64()).sum();
    println!("The banks hold {banks:.0}");
    for (id, b) in board.banks.iter().filter(|(_, b)| b.gone.is_none()) {
        let there: Vec<String> = world.books().purses_of(Party::Bank(id)).into_iter().map(|p| world.books().purse(p)).filter(|p| p.home != b.town).map(|p| format!("{} {:.0}", board.towns[p.home].name, p.coin.to_f64())).collect();
        println!("  bank in {} {}: own {:.0}, lent {:.0}, till {:.0}, notes {:.0}, owes savers {:.0}; asks {:.3} and {:.3}; with somebody in {}", board.towns[b.town].name, if b.serves() { "open" } else { "shut" }, b.own.to_f64(), b.lent.to_f64(), b.till.to_f64(), b.notes.to_f64(), b.owes_savers.to_f64(), b.asks[0], b.asks[1], there.join(", "));
    }
    // Families with ground of their own: how many hectares, how many of them went hungry lately, what they have in the purse a head,
    // and who has borrowed on what.
    let own = |g: GroupId| board.holds(g).map_or(0.0, |h| h.owned.max(0.0) as f64);
    let holders: Vec<_> = board.groups_alive().filter(|(id, _)| own(*id) > 0.0).collect();
    let hungry = holders.iter().filter(|(_, g)| g.hungry_months > 0.0).count();
    let mut purse: Vec<f64> = holders.iter().map(|(_, g)| g.coin.to_f64() / (g.women + g.men + g.children).max(1) as f64).collect();
    purse.sort_by(f64::total_cmp);
    let part = |x: f64| purse.get((purse.len() as f64 * x) as usize).copied().unwrap_or(0.0);
    let mut on: std::collections::BTreeMap<&str, (usize, f64)> = std::collections::BTreeMap::new();
    for (_, d) in world.books().deals() {
        let (books::Terms::Loan { owed, against, .. }, Party::Group(_)) = (&d.terms, d.from) else { continue };
        let word = match against { books::Pledge::Ground(_) => "ground", books::Pledge::Houses(_) => "a house", books::Pledge::Goods(_) => "goods", books::Pledge::Taxes => "taxes", books::Pledge::Project(_) => "a plan", _ => "something else" };
        let line = on.entry(word).or_default();
        *line = (line.0 + 1, line.1 + owed.to_f64());
    }
    println!("{} groups have {:.0} ha of their own, {hungry} of them went hungry lately; pounds in the purse a head of the poorest tenth, of one in the middle and of the richest tenth: {:.2}, {:.2}, {:.2}. Loans to groups: {on:?}", holders.len(), holders.iter().map(|(id, _)| own(*id)).sum::<f64>(), part(0.1), part(0.5), part(0.9));
    // What a bank has lent through a purse of its own in another town, and how many banks stand behind one borrower.
    let mut behind: std::collections::BTreeMap<Party, (std::collections::BTreeSet<BankId>, f64, usize)> = std::collections::BTreeMap::new();
    let (mut away, mut pounds) = (0, 0.0);
    for (_, d) in world.books().deals() {
        let (books::Terms::Loan { owed, .. }, Party::Bank(bank)) = (&d.terms, d.to) else { continue };
        let b = behind.entry(d.from).or_default();
        b.0.insert(bank);
        b.1 += owed.to_f64();
        if board.banks.get(bank).is_some_and(|b| world.books().get_purse(d.to_purse).is_some_and(|p| p.home != b.town)) {
            (away, pounds) = (away + 1, pounds + owed.to_f64());
            b.2 += 1;
        }
    }
    println!("{away} loans of {pounds:.0} together were made by banks in towns that are not theirs");
    println!("{} borrowers owe to more than one bank. Those who owe banks most:", behind.values().filter(|b| b.0.len() > 1).count());
    let mut most: Vec<_> = behind.into_iter().collect();
    most.sort_by(|a, b| (b.1.0.len() > 1).cmp(&(a.1.0.len() > 1)).then(b.1.1.total_cmp(&a.1.1)));
    for (who, (by, much, from_afar)) in most.iter().take(12) { println!("  {} banks have lent {much:.0} to {who:?}  {}, {from_afar} loans of them from other towns", by.len(), what(*who)); }
}

fn councils(world: &World, setup: &Setup) {
    println!("\nThe government: {}", world.thinks(Party::State).iter().map(|x| format!("{} {:.1}", x.0, x.1)).collect::<Vec<_>>().join(", "));
    println!("\nEvery council: people of the town, rate, coin, constables, order, what is in its mind");
    for (t, c) in world.board().councils.iter().filter(|(_, c)| c.stands) {
        let Some(town) = world.board().towns.get(t).filter(|t| t.gone.is_none()) else { continue };
        let thinks = world.thinks(Party::Council(t));
        println!("{:<16}{:>7}{:>7.3}{:>9.0}{:>6.2}{:>6.2}  {}", town.name, town.people, c.rate, c.coin.to_f64(), c.watch, c.order, thinks.iter().map(|x| format!("{} {:.1}", x.0, x.1)).collect::<Vec<_>>().join(", "));
    }
    let _ = setup;
}
