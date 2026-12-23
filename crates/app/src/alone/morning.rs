//! How a country stands on its first morning and through its first month: who has no work, which
//! posts nobody fills, what is asked for in vain, and which prices have run away from where they
//! began. An old country is settled, so each of these ought to be small, and what is left of it
//! ought to have a cause.

use super::Command;
use super::args::Args;
use super::figures::short;
use super::names::{ware_name, written};
use super::run::{begin, why_stopped};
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
    args.done()?;
    let mut world = begin(&setup)?;
    let first = First::of(&world);
    let begun = world.today();
    for day in days {
        while world.today() - begun < day {
            world.day(&[]).map_err(|why| why_stopped(&why, &setup, world.board()))?;
        }
        tell(&world, &setup, &first, all);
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
struct Hands { heads: f64, work: f64, looking: f64, open: f64, offered: f64, ratio: (f64, f64) }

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
    }
    for (id, t) in facts.trades.iter() {
        let ware = facts.ware(Ware::Hours(id));
        let row = trades.entry(t.name.clone()).or_default();
        for (town, _) in board.towns_alive() {
            let l = &board.wares[(town, ware)];
            row.open += l.lacking().to_f64() * 7.0 / 30.0 / day;
            row.offered += l.offered.to_f64() * 7.0 / 30.0 / day;
            if let (Some(now), Some(then)) = (l.price, first.price.get(town.index()).map(|p| p[ware.index()]).filter(|p| *p > 0.0)) {
                row.ratio.0 += maths::ln(now.to_f64().max(1e-9) / then);
                row.ratio.1 += 1.0;
            }
        }
    }
    let sum = |f: fn(&Hands) -> f64| trades.values().map(f).sum::<f64>();
    let (heads, work, looking, open) = (sum(|r| r.heads), sum(|r| r.work), sum(|r| r.looking), sum(|r| r.open));
    println!("\n{}  {} people; at work {}, looking {} ({:.0} in 100); posts open {}", written(world.today()), n(heads), n(work), n(looking), 100.0 * looking / (work + looking).max(1.0), n(open));
    println!("  {:<16}{:>9}{:>9}{:>9}{:>9}{:>9}  wage x", "lives by", "heads", "at work", "looking", "open", "offered");
    let mut rows: Vec<_> = trades.iter().filter(|r| r.1.heads > 0.0 || r.1.open > 0.5).collect();
    rows.sort_by(|a, b| (b.1.looking + b.1.open).total_cmp(&(a.1.looking + a.1.open)).then(a.0.cmp(b.0)));
    for (name, r) in rows.iter().take(if all { usize::MAX } else { 32 }) {
        let wage = if r.ratio.1 > 0.0 { format!("{:.2}", maths::exp(r.ratio.0 / r.ratio.1)) } else { "-".to_string() };
        println!("  {name:<16}{:>9}{:>9}{:>9}{:>9}{:>9}  {wage}", n(r.heads), n(r.work), n(r.looking), n(r.open), n(r.offered));
    }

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
            let (vain, sold) = (l.lacking().to_f64() * then, l.sold.to_f64() * then);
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

fn n(x: f64) -> String { if x.abs() >= 1.0e5 { short(Some(x as f32)) } else { format!("{x:.0}") } }
