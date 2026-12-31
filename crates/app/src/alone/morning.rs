//! How a country stands on its first morning and through its first month: who has no work, which
//! posts nobody fills, what is asked for in vain, and which prices have run away from where they
//! began. An old country is settled, so each of these ought to be small, and what is left of it
//! ought to have a cause.

use super::Command;
use super::args::Args;
use super::figures::short;
use super::names::{ware_name, written};
use super::run::{begin, land, why_stopped};
use super::setup::{Setup, setup_help};
use base::*;
use facts::Ware;
use std::collections::BTreeMap;
use world::World;

pub(crate) const MORNING: Command = Command {
    name: "morning",
    short: "how a country stands on its first morning and in its first month",
    help: concat!(
        "
iso-run morning: begins a region and says, on the first morning and on some days after it, how
many hands are idle and of which trade, which posts stay open, what is asked for that nobody
can bring, and which prices have left their first value.

  iso-run morning --number 7 --quick --before 0
  iso-run morning --number 7 --quick --before 0 --days 1,30 --all

  --days LIST         after how many days it looks (default 0,1,7,14,30)
  --all               every trade and good, and not only the largest
  --land              what the land is used for each time: crops, beasts, and grass for them
  --plan              first the plan of the first day: who lives by what, what a head uses in a
                      year, who makes it and where, and whether hours wanted and hours had meet
  --streams           each time what was made, used and worked since the last one beside the plan: by whom
                      each good is used and made, and where the hours of a head go
",
        setup_help!()
    ),
    run,
};

fn run(args: &mut Args) -> Result<(), String> {
    let setup = Setup::from(args)?;
    let days: Vec<i32> = match args.text("days")? {
        Some(list) => list.split(',').map(|d| d.trim().parse::<i32>().map_err(|e| format!("--days {d}: {e}"))).collect::<Result<_, _>>()?,
        None => vec![0, 1, 7, 14, 30],
    };
    let all = args.flag("all");
    let (shows_plan, shows_land) = (args.flag("plan"), args.flag("land"));
    let streams = args.flag("streams");
    args.done()?;
    let mut world = begin(&setup)?;
    if shows_plan && setup.beginning.is_later() { between(&world, &setup, all); }
    if shows_plan { plan(&world, &setup, all); }
    let first = First::of(&world);
    let begun = world.today();
    if streams { super::streams::begin(&mut world); }
    let mut told = 0;
    for day in days {
        while world.today() - begun < day {
            world.day(&[]).map_err(|why| why_stopped(&why, &setup, world.board()))?;
        }
        tell(&world, &setup, &first, all);
        holds(&world, &setup, day, all);
        if streams {
            super::streams::of_hands(&world);
            super::streams::purses(&world, &setup, &first.price);
            super::streams::between(&world, &setup, &first.price);
            super::streams::lasts(&world, &setup, &first.price);
            super::streams::houses(&world, &setup, &first.price);
        }
        if streams && day > told { super::streams::tell(&mut world, &setup, &first.price, f64::from(day - told), all); }
        told = day;
        if shows_land { land(&world, &setup); }
    }
    Ok(())
}

/// What stood on the board when the country was laid out: the price of every ware in every town.
struct First { price: Vec<Vec<f64>> }

impl First {
    fn of(world: &World) -> First {
        let wares = &world.board().wares;
        First { price: (0..wares.rows()).map(|t| wares.row(TownId::new(t)).iter().map(|l| l.price.or(l.slow).map_or(0.0, Price::to_f64)).collect()).collect() }
    }
}

#[derive(Default)]
struct Hands { heads: f64, work: f64, looking: f64, open: f64, offered: f64, ratio: (f64, f64), coin: f64 }

fn tell(world: &World, setup: &Setup, first: &First, all: bool) {
    let (board, facts) = (world.board(), &setup.facts);
    let day = world.usual_day();
    let mut trades: BTreeMap<String, Hands> = BTreeMap::new();
    for (_, g) in board.groups.iter().filter(|(_, g)| g.gone.is_none()) {
        let name = g.trade.map_or(format!("({})", format!("{:?}", g.lives_on).to_lowercase()), |t| facts.trades[t].name.clone());
        let row = trades.entry(name).or_default();
        row.heads += f64::from(g.women + g.men + g.children);
        row.work += f64::from(g.at_work);
        row.looking += f64::from(g.looking);
        row.coin += g.coin.to_f64();
    }
    for (id, t) in facts.trades.iter() {
        let ware = facts.ware(Ware::Hours(id));
        let row = trades.entry(t.name.clone()).or_default();
        for (town, _) in board.towns_alive() {
            let l = &board.wares[(town, ware)];
            row.open += l.lacking().to_f64().0 * rate::WEEK / rate::MONTH / day;
            row.offered += l.offered.to_f64().0 * rate::WEEK / rate::MONTH / day;
            if let (Some(now), Some(then)) = (l.price, first.price.get(town.index()).map(|p| p[ware.index()]).filter(|p| *p > 0.0)) {
                row.ratio.0 += maths::ln(now.to_f64().max(1e-9) / then);
                row.ratio.1 += 1.0;
            }
        }
    }
    concern(world, setup, first);
    let sum = |f: fn(&Hands) -> f64| trades.values().map(f).sum::<f64>();
    let (heads, work, looking, open) = (sum(|r| r.heads), sum(|r| r.work), sum(|r| r.looking), sum(|r| r.open));
    println!("\n{}  {} people; at work {}, looking {} ({:.0} in 100); posts open {}", written(world.today()), n(heads), n(work), n(looking), 100.0 * looking / (work + looking).max(1.0), n(open));
    println!("  {:<16}{:>9}{:>9}{:>9}{:>9}{:>9}  wage x   pounds a head in the purse", "lives by", "heads", "at work", "looking", "open", "offered");
    let mut rows: Vec<_> = trades.iter().filter(|r| r.1.heads > 0.0 || r.1.open > 0.5).collect();
    rows.sort_by(|a, b| (b.1.looking + b.1.open).total_cmp(&(a.1.looking + a.1.open)).then(a.0.cmp(b.0)));
    for (name, r) in rows.iter().take(if all { usize::MAX } else { 32 }) {
        let wage = if r.ratio.1 > 0.0 { format!("{:.2}", maths::exp(r.ratio.0 / r.ratio.1)) } else { "-".to_string() };
        println!("  {name:<16}{:>9}{:>9}{:>9}{:>9}{:>9}  {wage:<7}  {:.2}", n(r.heads), n(r.work), n(r.looking), n(r.open), n(r.offered), r.coin / r.heads.max(1.0));
    }

    // Works: which stand still or nearly so, by what they make.
    const HARDLY: f32 = 0.1;
    let mut makes: BTreeMap<GoodId, [f64; 3]> = BTreeMap::new();
    for (_, w) in board.works.iter().filter(|(_, w)| !matches!(w.state, board::WorksState::Rising | board::WorksState::Gone)) {
        let Some(m) = w.makes.first() else { continue };
        let row = makes.entry(facts.recipes[m.recipe].main()).or_default();
        let many = f64::from(w.how_many.max(1));
        let runs = matches!(w.state, board::WorksState::Running | board::WorksState::Slack) && w.busy >= HARDLY;
        row[0] += many;
        if !runs { row[1] += many; }
        row[2] += f64::from(w.hands);
    }
    let (all_works, still) = makes.values().fold((0.0, 0.0), |s, r| (s.0 + r[0], s.1 + r[1]));
    let mut stand: Vec<(&GoodId, &[f64; 3])> = makes.iter().filter(|r| r.1[1] >= r.1[0] * 0.5).collect();
    stand.sort_by(|a, b| b.1[1].total_cmp(&a.1[1]).then(a.0.cmp(b.0)));
    println!("  works: {} of {} stand still or do less than a tenth of what they could; at least half of those that make {}", n(still), n(all_works), if stand.is_empty() { "nothing".to_string() } else { stand.iter().take(if all { usize::MAX } else { 40 }).map(|(g, r)| format!("{} ({:.0} of {:.0})", facts.goods[**g].name, r[1], r[0])).collect::<Vec<_>>().join(", ") });

    // Goods: what was asked for at the old price and did not come, in pounds at the first price;
    // and how far each price has gone, as a mean of the towns by what is sold and asked for there.
    struct Good { id: GoodId, vain: f64, sold: f64, none: u32, towns: u32, ratio: f64, most: f64, least: f64 }
    let mut goods: Vec<Good> = Vec::new();
    for (id, _) in facts.goods.iter() {
        let ware = facts.ware(Ware::Good(id));
        let mut g = Good { id, vain: 0.0, sold: 0.0, none: 0, towns: 0, ratio: 0.0, most: 0.0, least: f64::INFINITY };
        let mut weight = 0.0;
        for (town, _) in board.towns_alive() {
            let l = &board.wares[(town, ware)];
            let then = first.price.get(town.index()).map_or(0.0, |p| p[ware.index()]);
            if then <= 0.0 { continue; }
            let (vain, sold) = (l.lacking().to_f64().0 * then, l.sold.to_f64().0 * then);
            g.vain += vain;
            g.sold += sold;
            if vain + sold <= 0.0 { continue; }
            g.towns += 1;
            if l.offered.is_none() { g.none += 1; }
            if let Some(now) = l.price.map(|p| p.to_f64()).filter(|p| *p > 0.0) {
                let x = now / then;
                g.ratio += maths::ln(x) * (vain + sold);
                weight += vain + sold;
                (g.most, g.least) = (g.most.max(x), g.least.min(x));
            }
        }
        g.ratio = if weight > 0.0 { maths::exp(g.ratio / weight) } else { 0.0 };
        if g.towns > 0 { goods.push(g); }
    }
    let (vain, sold): (f64, f64) = goods.iter().fold((0.0, 0.0), |s, g| (s.0 + g.vain, s.1 + g.sold));
    println!("  goods in the last month, pounds at first prices: sold {}, asked for in vain {} ({:.0} in 100 of all asked for)", n(sold), n(vain), 100.0 * vain / (vain + sold).max(1.0));
    let many = if all { usize::MAX } else { 24 };
    goods.sort_by(|a, b| b.vain.total_cmp(&a.vain).then(a.id.cmp(&b.id)));
    let name = |g: &Good| ware_name(facts, facts.ware(Ware::Good(g.id)));
    println!("  in vain, most first (in vain / sold; towns where nobody offered any of those that asked):");
    for some in goods.iter().filter(|g| g.vain > 0.0).take(many).collect::<Vec<_>>().chunks(4) {
        println!("    {}", some.iter().map(|g| format!("{} {}/{} {}of{}", name(g), n(g.vain), n(g.sold), g.none, g.towns)).collect::<Vec<_>>().join("; "));
    }
    let mut far: Vec<&Good> = goods.iter().filter(|g| g.ratio > 0.0 && (g.vain + g.sold) > 0.0002 * (vain + sold)).collect();
    far.sort_by(|a, b| maths::ln(b.ratio).abs().total_cmp(&maths::ln(a.ratio).abs()).then(a.id.cmp(&b.id)));
    let gone = far.iter().filter(|g| !(0.33..=3.0).contains(&g.ratio)).count();
    println!("  prices: {gone} of {} goods that matter are more than three times over or under their first; the farthest (mean, least and most of the towns):", far.len());
    for some in far.iter().take(many).collect::<Vec<_>>().chunks(5) {
        println!("    {}", some.iter().map(|g| format!("{} x{:.2} ({:.2}..{:.2})", name(g), g.ratio, g.least, g.most)).collect::<Vec<_>>().join("; "));
    }
}

/// What was reckoned to have come about between the first year of the calendar and the one in which
/// the game opens: people and what fed them, and which ideas came, how late, and which never did.
fn between(world: &World, setup: &Setup, all: bool) {
    let (past, facts) = (world.past(), &setup.facts);
    let until = setup.beginning.as_of();
    let known = |y: i32| past.ideas.iter().filter(|(_, c)| c.is_some_and(|c| c <= y)).count();
    let could = |y: i32| facts.ideas.iter().filter(|(_, i)| i.year <= y).count();
    println!("\nTHE YEARS BETWEEN");
    for (n, (people, fed)) in past.people.iter().zip(&past.fed).enumerate() {
        let year = calendar::FIRST_YEAR + n as i32;
        if year % 25 != 0 && year != until { continue; }
        println!("  {year}  {:>8} people, {:>8} could be fed; {:>3} ideas of {:>3} that somebody somewhere had by then", self::n(*people), self::n(*fed), known(year), could(year));
    }
    println!("  parents expect {:.0} in 100 children to live; the grown were {:.1} years at school; {} hidden beds found", 100.0 * past.lives, past.schooled, past.found.len());
    let mut late: Vec<i32> = facts.ideas.iter().filter(|(_, i)| i.year > calendar::FIRST_YEAR).filter_map(|(id, i)| Some(past.ideas[id]? - i.year)).collect();
    late.sort_unstable();
    if !late.is_empty() { println!("  an idea came {} years after its year on the middle, one in ten more than {}", late[late.len() / 2], late[late.len() * 9 / 10]); }
    let never: Vec<String> = facts.ideas.iter().filter(|(id, i)| past.ideas[*id].is_none() && i.year <= until).map(|(_, i)| format!("{} ({})", i.name, i.year)).collect();
    println!("  not had yet ({}): {}", never.len(), never.join(", "));
    if all { for (id, i) in facts.ideas.iter().filter(|(_, i)| i.year > calendar::FIRST_YEAR) { if let Some(c) = past.ideas[id] { println!("    {c}  {} ({})", i.name, i.year); } } }
}

/// The plan of the first day, over all towns.
fn plan(world: &World, setup: &Setup, all: bool) {
    let facts = &setup.facts;
    let years = world.planned();
    let heads: Vec<f64> = world.board().towns.iter().map(|(_, t)| f64::from(t.everybody())).collect();
    let whole: f64 = heads.iter().sum::<f64>().max(1.0);
    let pounds = |g: GoodId, t: usize| world.board().wares[(TownId::new(t), facts.ware(Ware::Good(g)))].price.map_or(0.0, Price::to_f64);
    println!("\nTHE PLAN  {} people in {} towns", n(whole), years.len());
    println!("  what its farmers grow is off what is wanted of them by {:.0} in 100, by worth", world.past().off * 100.0);
    let mut by: BTreeMap<String, [f64; 7]> = BTreeMap::new();
    for (t, y) in years.iter().enumerate() {
        for f in &y.folk {
            let name = f.trade.map_or(format!("({})", format!("{:?}", f.lives).to_lowercase()), |k| facts.trades[k].name.clone());
            let row = by.entry(name).or_default();
            row[0] += f.share * heads[t];
            for (sum, x) in row[4..].iter_mut().zip(f.income) { *sum += x.0 * f.share * heads[t]; }
        }
        for (k, trade) in facts.trades.iter() {
            let row = by.entry(trade.name.clone()).or_default();
            row[1] += y.wanted[k.index()].0;
            row[2] += y.had[k.index()].0;
            row[3] += y.at_home[k.index()].0;
        }
    }
    println!("  {:<16}{:>9}{:>7}{:>10}{:>10}{:>10}   pounds a head: wages, bench, owned", "lives by", "heads", "in 100", "wanted h", "had h", "at home h");
    let mut rows: Vec<_> = by.iter().filter(|r| r.1[..4].iter().any(|x| *x > 0.0)).collect();
    rows.sort_by(|a, b| b.1[0].total_cmp(&a.1[0]).then(a.0.cmp(b.0)));
    for (name, r) in rows {
        println!("  {name:<16}{:>9}{:>7.2}{:>10}{:>10}{:>10}   {:.2} {:.2} {:.2}", n(r[0]), 100.0 * r[0] / whole, n(r[1]), n(r[2]), n(r[3]), r[4] / r[0].max(1.0), r[5] / r[0].max(1.0), r[6] / r[0].max(1.0));
    }
    let sum = |f: &dyn Fn(&board::TownYear) -> f64| years.iter().map(f).sum::<f64>();
    println!("  hours a head: wanted for hire {:.0}, at home {:.0}; those who live by a trade have {:.0} in it", sum(&|y| y.wanted.iter().map(|h| h.0).sum()) / whole, sum(&|y| y.at_home.iter().map(|h| h.0).sum()) / whole, sum(&|y| y.had.iter().map(|h| h.0).sum()) / whole);
    let of = |f: &dyn Fn(&board::SpentHours) -> f64| years.iter().zip(&heads).map(|(y, n)| y.folk.iter().map(|w| w.share * f(&w.hours)).sum::<f64>() * n).sum::<f64>() / whole;
    println!("  hours of a head: on the land {:.0}, for hire {:.0}, at the bench {:.0}, in the house {:.0}, left over {:.0}", of(&|h| h.land), of(&|h| h.hire), of(&|h| h.bench), of(&|h| h.house), of(&|h| h.left));
    let folk = |f: &dyn Fn(&board::FolkYear) -> f64, is: bool| {
        let all = years.iter().zip(&heads).flat_map(|(y, n)| y.folk.iter().map(move |w| (w, w.share * n))).filter(|(w, _)| matches!(w.lives, board::LivesOn::Property | board::LivesOn::Business) == is);
        let (sum, n) = all.fold((0.0, 0.0), |s, (w, n)| (s.0 + n * f(w), s.1 + n));
        (sum / n.max(1.0), sum)
    };
    let rooms: f64 = world.board().towns.iter().map(|(_, t)| f64::from(t.rooms)).sum();
    println!("  rooms a head: those who own {:.2}, the others {:.2}; {} wanted in all, and {} stand; servants: {:.0} hours a head of those who own, {:.0} a head of all", folk(&|f| f.rooms, true).0, folk(&|f| f.rooms, false).0, n(folk(&|f| f.rooms, true).1 + folk(&|f| f.rooms, false).1), n(rooms), folk(&|f| f.servants.0, true).0, (folk(&|f| f.servants.0, true).1 + folk(&|f| f.servants.0, false).1) / whole);
    println!("  tonnes and kilometres between towns, a head: {:.1}", sum(&|y| y.hauls.0) / whole);
    balance(world, setup, years, &heads);
    // Where the purse goes, for those who earn and for those who own: by the want that a good is
    // first of all bought for, in hundredths; and the dearest goods in it.
    for (who, is) in [("those who earn", true), ("those who own", false)] {
        let mut wants: BTreeMap<String, f64> = BTreeMap::new();
        let mut goods: BTreeMap<GoodId, f64> = BTreeMap::new();
        let (mut people, mut income) = (0.0, 0.0);
        for (t, y) in years.iter().enumerate() {
            for f in y.folk.iter().filter(|f| !matches!(f.lives, board::LivesOn::Property | board::LivesOn::Business) == is) {
                let n = f.share * heads[t];
                people += n;
                income += n * f.income.iter().map(|x| x.0).sum::<f64>();
                for (g, much) in &f.uses {
                    let coin = n * much.0 * pounds(*g, t);
                    let good = &facts.goods[*g];
                    let counts = |s: &(WantId, f64)| s.1 * facts.wants[s.0].weight / facts.wants[s.0].enough;
                    let first = good.bought_for.or_else(|| good.serves.iter().max_by(|a, b| counts(a).total_cmp(&counts(b))).map(|s| s.0));
                    let want = first.map_or("else".to_string(), |w| facts.wants[w].name.clone());
                    *wants.entry(want).or_default() += coin;
                    *goods.entry(*g).or_default() += coin;
                }
            }
        }
        let goods_cost: f64 = wants.values().sum();
        let mut wants: Vec<_> = wants.into_iter().collect();
        wants.push(("rooms and waiting".to_string(), income - goods_cost));
        wants.sort_by(|a, b| b.1.total_cmp(&a.1));
        let mut goods: Vec<_> = goods.into_iter().collect();
        goods.sort_by(|a, b| b.1.total_cmp(&a.1));
        println!("  {who}: {} people, {:.2} pounds a head; in 100 of it: {}", n(people), income / people.max(1.0), wants.iter().map(|(w, c)| format!("{w} {:.1}", 100.0 * c / income)).collect::<Vec<_>>().join(", "));
        println!("    {}", goods.iter().take(30).map(|(g, c)| format!("{} {:.1}", facts.goods[*g].name, 100.0 * c / income)).collect::<Vec<_>>().join(", "));
    }
    // What a head uses, and by whom it is made.
    let (mut uses, mut makes, mut comes) = (vec![0.0f64; facts.goods.len()], vec![0.0f64; facts.goods.len()], vec![0.0f64; facts.goods.len()]);
    let mut worth = vec![0.0f64; facts.goods.len()];
    let mut own = vec![0.0f64; facts.goods.len()];
    let mut by_whom: Vec<BTreeMap<String, (f64, u32)>> = vec![BTreeMap::new(); facts.goods.len()];
    for (t, y) in years.iter().enumerate() {
        for (g, much) in &y.uses { uses[g.index()] += much.0; worth[g.index()] += much.0 * pounds(*g, t); }
        for f in &y.folk { for (g, much) in &f.uses { own[g.index()] += much.0 * f.share * heads[t]; } }
        for (g, much) in &y.makes { makes[g.index()] += much.0; }
        for (g, _, much) in &y.comes { comes[g.index()] += much.0; }
        for w in &y.work {
            let r = &facts.recipes[w.recipe];
            let place = match w.place {
                board::WorkPlace::Home => "at home".to_string(),
                board::WorkPlace::Plant { build, .. } | board::WorkPlace::Yard { build, .. } | board::WorkPlace::Pit { build, .. } | board::WorkPlace::Dam { build, .. } => facts.builds[build].name.clone(),
            };
            let row = by_whom[r.main().index()].entry(format!("{} {place}", r.name)).or_default();
            row.0 += w.runs.0 * r.makes[0].1;
            row.1 += 1;
        }
    }
    let (there, asked) = (0..uses.len()).filter(|g| uses[*g] > 0.0).fold((0.0, 0.0), |s, g| (s.0 + worth[g] * (makes[g] / uses[g]).min(1.0), s.1 + worth[g]));
    println!("  of all that is used the plan has {:.0} in 100, by worth", 100.0 * there / asked.max(1.0));
    if let Some(food) = facts.want("food") {
        let of = |g: GoodId| facts.goods[g].serves.iter().filter(|s| s.0 == food).map(|s| s.1).sum::<f64>();
        let (eats, has): (f64, f64) = facts.goods.ids().filter(|g| of(*g) > 0.0).map(|g| (own[g.index()] * of(g), own[g.index()] * of(g) * (makes[g.index()] / uses[g.index()].max(1e-9)).min(1.0))).fold((0.0, 0.0), |s, x| (s.0 + x.0, s.1 + x.1));
        let mut of_it: Vec<(GoodId, f64)> = facts.goods.ids().map(|g| (g, own[g.index()] * of(g) / whole)).filter(|x| x.1 > 0.0).collect();
        of_it.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        let most: Vec<String> = of_it.iter().take(12).map(|(g, n)| format!("{} {n:.3} at {:.3}", facts.goods[*g].name, worth[g.index()] / uses[g.index()].max(1e-9) / of(*g))).collect();
        println!("  a head means to eat {:.2} million kilocalories a year, and {:.2} of it are there; by good, and pounds for a million: {}", eats / whole, has / whole, most.join(", "));
    }
    println!("  what a head uses in a year (of that at home), what it is worth, who makes it (in how many places), share brought from other towns:");
    let mut list: Vec<GoodId> = facts.goods.ids().filter(|g| uses[g.index()] > 0.0).collect();
    list.sort_by(|a, b| worth[b.index()].total_cmp(&worth[a.index()]).then(a.cmp(b)));
    for g in list.iter().take(if all { usize::MAX } else { 90 }) {
        let k = g.index();
        let kg = facts.goods[*g].weight_t * 1000.0;
        let much = |x: f64| if kg > 0.0 { format!("{:.3} kg", x / whole * kg) } else { format!("{:.3}", x / whole) };
        let whom: Vec<String> = by_whom[k].iter().map(|(w, x)| format!("{w} x{} {:.0}%", x.1, 100.0 * x.0 / uses[k])).collect();
        println!("    {:<18}{:>14} ({:>12}) {:>7.4} pounds; {}{}{}", facts.goods[*g].name, much(uses[k]), much(own[k]), worth[k] / whole, if whom.is_empty() { "off the land".to_string() } else { whom.join(", ") },
            if comes[k] > 0.0 { format!("; {:.0}% brought", 100.0 * comes[k] / uses[k]) } else { String::new() },
            if makes[k] < 0.98 * uses[k] { format!("; ONLY {:.0}% THERE", 100.0 * makes[k] / uses[k]) } else if makes[k] > 1.1 * uses[k] { format!("; {:.1} times as much there", makes[k] / uses[k]) } else { String::new() });
    }
}

/// What stands of a going concern: whose hands work for whom, who lives where, what lies in purses and on
/// shelves, what is owed.
fn concern(world: &World, setup: &Setup, first: &First) {
    let (books, board, facts) = (world.books(), world.board(), &setup.facts);
    let kind = |p: Party| match p {
        Party::Group(_) => "households",
        Party::Works(_) => "works",
        Party::Firm(_) => "firms",
        Party::Farms(_) => "farms",
        Party::Merchant(_) => "merchants, carriers",
        Party::Council(_) => "councils",
        Party::State => "the government",
        Party::Bank(_) => "banks",
        Party::Project(_) => "builders",
        _ => "others",
    };
    // Hours a day hired, coin, stock at first prices, debts and rents a year.
    let mut rows: BTreeMap<&str, [f64; 5]> = BTreeMap::new();
    for (_, p) in books.purses() { rows.entry(kind(p.owner)).or_default()[1] += p.coin.to_f64(); }
    for (_, s) in books.stores() {
        let worth: f64 = s.goods.iter().map(|(g, n)| n.to_f64() * first.price.get(s.town.index()).map_or(0.0, |p| p[facts.ware(Ware::Good(*g)).index()])).sum();
        rows.entry(kind(s.owner)).or_default()[2] += worth;
    }
    for (_, d) in books.deals() {
        let row = rows.entry(kind(d.from)).or_default();
        match &d.terms {
            books::Terms::Job { hours_a_day, .. } => row[0] += hours_a_day.to_f64(),
            books::Terms::Loan { owed, .. } => row[3] += owed.to_f64(),
            books::Terms::Lease { a_month, .. } => row[4] += a_month.to_f64().0 * 12.0,
            _ => {}
        }
    }
    let rooms = board.towns.iter().fold([0.0; 2], |s, (_, t)| [s[0] + f64::from(t.rooms), s[1] + f64::from(t.rooms_empty)]);
    println!("\n{}  rooms {}, empty {} ({:.0} in 100); projects under way {}", written(world.today()), n(rooms[0]), n(rooms[1]), 100.0 * rooms[1] / rooms[0].max(1.0), board.projects.iter().filter(|(_, p)| !matches!(p.state, board::ProjectState::Finished | board::ProjectState::GivenUp)).count());
    // Where the coin of the builders lies: what is being built for whom, how many, what the bills come to, what is spent, and
    // the coin that waits in their purses.
    let mut rising: BTreeMap<String, [f64; 5]> = BTreeMap::new();
    for (id, p) in board.projects.iter().filter(|(_, p)| !matches!(p.state, board::ProjectState::Finished | board::ProjectState::GivenUp)) {
        use board::ProjectWhat as What;
        let build = match &p.what {
            What::Plant { build, .. } | What::Homes { build, .. } | What::Farmhouse { build, .. } | What::Public { build, .. } | What::Ground { build, .. } | What::Dam { build, .. } | What::Net { build, .. } => facts.builds[*build].name.clone(),
            What::Way { .. } => "way".to_string(),
            What::Bore { .. } => "bore".to_string(),
        };
        let row = rising.entry(format!("{build} for {}", world::kind(p.for_whom))).or_default();
        let lies: f64 = world.books().purses_of(Party::Project(id)).into_iter().map(|q| world.books().coin(q).to_f64()).sum();
        for (a, x) in row.iter_mut().zip([1.0, p.bill.to_f64(), p.spent.to_f64(), lies, f64::from(p.hands)]) { *a += x; }
    }
    let mut rising: Vec<_> = rising.into_iter().collect();
    rising.sort_by(|a, b| b.1[3].total_cmp(&a.1[3]).then(a.0.cmp(&b.0)));
    println!("  being built (how many, bills, spent, coin that waits, hands): {}", rising.iter().take(14).map(|(k, [a, b, c, d, e])| format!("{k} {a:.0} {} {} {} {e:.0}", n(*b), n(*c), n(*d))).collect::<Vec<_>>().join("; "));
    // And how far they are: on paper, at work or at a stand, and for want of what.
    let mut stands: BTreeMap<String, [f64; 2]> = BTreeMap::new();
    for (id, p) in board.projects.iter().filter(|(_, p)| !matches!(p.state, board::ProjectState::Finished | board::ProjectState::GivenUp)) {
        let lies: f64 = world.books().purses_of(Party::Project(id)).into_iter().map(|q| world.books().coin(q).to_f64()).sum();
        let why = world.why_waits(id).map_or(String::new(), |w| format!(" for {}", w.args.iter().find_map(|a| if let Arg::Good(g) = a { Some(facts.goods[*g].name.clone()) } else { None }).unwrap_or_else(|| w.word.0.to_string())));
        let row = stands.entry(format!("{}{why}", format!("{:?}", p.state).to_lowercase())).or_default();
        for (a, x) in row.iter_mut().zip([1.0, lies]) { *a += x; }
    }
    let mut stands: Vec<_> = stands.into_iter().collect();
    stands.sort_by(|a, b| b.1[1].total_cmp(&a.1[1]).then(a.0.cmp(&b.0)));
    println!("  how far they are (how many, coin that waits): {}", stands.iter().take(16).map(|(k, [a, b])| format!("{k} {a:.0} {}", n(*b))).collect::<Vec<_>>().join("; "));
    println!("  {:<22}{:>12}{:>12}{:>12}{:>12}{:>12}", "", "hands", "coin", "stock", "owe", "rent a year");
    // What households have in a year, a head, by how they live.
    let mut lives: BTreeMap<String, ([f64; 5], f64, f64)> = BTreeMap::new();
    let mut coin: BTreeMap<String, f64> = BTreeMap::new();
    for (_, g) in board.groups.iter().filter(|(_, g)| g.gone.is_none()) {
        let name = if g.lives_on == board::LivesOn::Land { if g.trade.is_some() { "land, for hire" } else { "land, a farm" }.to_string() } else { format!("{:?}", g.lives_on).to_lowercase() };
        let heads = f64::from(g.women + g.men + g.children);
        let row = lives.entry(name).or_default();
        for (a, x) in row.0.iter_mut().zip(g.income) { *a += x.to_f64().0 * heads; }
        row.1 += heads;
        row.2 += f64::from(g.rooms);
        *coin.entry(if g.lives_on == board::LivesOn::Land && g.trade.is_none() { "land, a farm".to_string() } else { format!("{:?}", g.lives_on).to_lowercase() }).or_default() += g.coin.to_f64();
    }
    println!("  pounds in the purses of all of them: {}", coin.iter().map(|(k, x)| format!("{k} {}", n(*x))).collect::<Vec<_>>().join("; "));
    println!("  pounds a head and year (wages, sales, rents, shares, relief): {}", lives.iter().map(|(k, (i, n, _))| format!("{k} {}", i.iter().map(|x| format!("{:.2}", x / n.max(1.0))).collect::<Vec<_>>().join(" "))).collect::<Vec<_>>().join("; "));
    for (who, r) in rows { println!("  {who:<22}{:>12}{:>12}{:>12}{:>12}{:>12}", n(r[0] / world.usual_day()), n(r[1]), n(r[2]), n(r[3]), n(r[4])); }
}

/// What has become of the plan: how much of each good is made and used in a month beside what the plan has,
/// and how many live by each trade. An old country goes on as it was.
fn holds(world: &World, setup: &Setup, days: i32, all: bool) {
    let (board, facts, years) = (world.board(), &setup.facts, world.planned());
    if days < 7 { return; }
    let mut rows: Vec<(f64, String)> = Vec::new();
    let (mut kept, mut whole) = (0.0, 0.0);
    for g in facts.goods.ids() {
        let of = |list: &[(GoodId, ByYear<f64>)]| list.iter().filter(|x| x.0 == g).map(|x| x.1).sum::<ByYear<f64>>().a_month().0;
        let ware = facts.ware(Ware::Good(g));
        let (mut plan, mut now, mut price) = ([0.0; 2], [0.0; 2], 0.0);
        for (t, y) in years.iter().enumerate() {
            let l = &board.wares[(TownId::new(t), ware)];
            let (makes, uses) = (of(&y.makes), of(&y.uses));
            plan = [plan[0] + makes, plan[1] + uses.min(makes + of(&y.comes.iter().map(|c| (c.0, c.2)).collect::<Vec<_>>()))];
            now = [now[0] + l.made.to_f64().0, now[1] + l.used.to_f64().0];
            price += uses * l.slow.map_or(0.0, Price::to_f64);
        }
        // Less than anybody could buy is no use that a month could be held against.
        if Amount::from_f64(plan[1]).is_none() || price <= 0.0 { continue; }
        let worth = price;
        whole += worth;
        kept += worth * (now[1] / plan[1]).min(1.0);
        rows.push((worth, format!("{} {:.0}/{:.0}", facts.goods[g].name, 100.0 * now[0] / plan[0].max(1e-9), 100.0 * now[1] / plan[1])));
    }
    rows.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    println!("  of what the plan uses in a month {:.0} in 100 is used, by worth; made / used of each, in 100 of the plan:", 100.0 * kept / whole.max(1.0));
    for some in rows.iter().take(if all { usize::MAX } else { 60 }).collect::<Vec<_>>().chunks(8) { println!("    {}", some.iter().map(|r| r.1.as_str()).collect::<Vec<_>>().join("; ")); }
}

/// The plan as a sum: hours that are there and hours that somebody has a use for, by season; and where
/// a pound goes that is paid for something. Beside it what is known of England about 1750.
fn balance(world: &World, setup: &Setup, years: &[board::TownYear], heads: &[f64]) {
    let facts = &setup.facts;
    let whole: f64 = heads.iter().sum::<f64>().max(1.0);
    let price = |ware: WareId, t: usize| world.board().wares[(TownId::new(t), ware)].price.map_or(0.0, Price::to_f64);
    let mut lies = board::LiesYear::default();
    years.iter().for_each(|y| lies.add(&y.lies, 1.0));
    let field: f64 = lies.months.iter().sum::<f64>() - lies.beasts;
    println!("  the land, a head: ploughed {:.2} ha and sown {:.2}, meadow {:.2}, pasture and common {:.2}, trees {:.3}", lies.plough / whole, lies.sown / whole, lies.meadow / whole, lies.grass / whole, lies.trees / whole);
    println!(
        "  hours of hands on it, a head: fields and meadows {:.0}, beasts {:.0}; a hectare of ploughland {:.0} (England 1750: 331), of grass {:.0} (160, hay with it)",
        field / whole, lies.beasts / whole, field / lies.plough.max(1.0), lies.beasts / (lies.grass + lies.meadow).max(1.0)
    );
    // Hours of those who live from the land, on a day like any other, beside what it asks for.
    let theirs: f64 = years.iter().zip(heads).map(|(y, n)| y.folk.iter().filter(|f| f.lives == board::LivesOn::Land).map(|f| f.share * (f.hours.land + f.hours.hire + f.hours.bench + f.hours.left)).sum::<f64>() * n).sum();
    println!("  of the hoeing {:.0} in 100 is done; by month what there would be to hoe, in 100 of the same hours: {}", 100.0 * lies.hoed.iter().sum::<f64>() / lies.hoes.iter().sum::<f64>().max(1.0), lies.hoes.iter().map(|m| format!("{:.0}", 100.0 * m / (theirs / 12.0).max(1.0))).collect::<Vec<_>>().join(" "));
    println!("  by month, in 100 of the hours of those who live from it: {}", lies.months.iter().map(|m| format!("{:.0}", 100.0 * m / (theirs / 12.0).max(1.0))).collect::<Vec<_>>().join(" "));
    // Pounds.
    let home = world::all_givens().into_iter().find(|g| g.key == "people.HOME_HOUR").map_or(1.0, |g| setup.givens.get(g));
    let common = facts.trades.iter().find(|t| t.1.usual_for.contains(&facts::Task::Hauling)).map(|t| t.0);
    let hour = |t: usize| common.map_or(0.0, |k| price(facts.ware(Ware::Hours(k)), t));
    let (mut hire, mut bench, mut earners, mut owners, mut buys, mut owners_buy, mut rent) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    for (t, y) in years.iter().enumerate() {
        for (k, _) in facts.trades.iter() {
            hire += y.wanted[k.index()].0 * price(facts.ware(Ware::Hours(k)), t);
            bench += y.at_home[k.index()].0 * hour(t) * home;
        }
        for f in &y.folk {
            let n = f.share * heads[t];
            let all: f64 = n * f.uses.iter().map(|(g, much)| much.0 * price(facts.ware(Ware::Good(*g)), t)).sum::<f64>();
            let has = n * f.income.iter().map(|x| x.0).sum::<f64>();
            if matches!(f.lives, board::LivesOn::Property | board::LivesOn::Business) { owners += has; owners_buy += all; } else { earners += has; buys += all; }
        }
        rent += y.rent.0;
    }
    println!("  pounds a head: work for hire {:.2}, at home {:.2}; those who earn are thought to have {:.2} and buy goods for {:.2}; those who own {:.2} and {:.2}; the land leaves {:.2}, {:.0} hours a hectare farmed", hire / whole, bench / whole, earners / whole, buys / whole, owners / whole, owners_buy / whole, rent / whole, rent / (lies.plough + lies.meadow + lies.grass + lies.trees).max(1.0) / hour(0).max(1e-9));
}

fn n(x: f64) -> String { if x.abs() >= 1.0e5 { short(Some(x as f32)) } else { format!("{x:.0}") } }
