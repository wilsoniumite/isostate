//! Where a country's matter is (`iso-run matter --ledger`): what lay in the ground, in goods, walls, heaps, water and
//! air when the counting began, and what lies there now, element by element. It has to close: nothing is ever made
//! or lost, it only goes from one place to another.

use super::args::Args;
use super::edits::Edits;
use super::run::{begin, why_stopped};
use super::setup::Setup;
use base::*;
use facts::stuffs::{Bare, ELEMENTS, REST, WATCHED};
use world::World;
use world::weighed::Balance;

/// Of all that was ever handled of an element, or lies above the ground, the part that may be missing at the end.
pub(crate) const CLOSES: f64 = 1.0e-3;

pub(crate) fn run(args: &mut Args) -> Result<(), String> {
    let setup = Setup::from(args)?;
    let months: usize = args.number("months", 12)?;
    let edits = Edits::from(args)?;
    let (stuffs, goods) = (args.flag("stuffs"), args.flag("goods"));
    args.done()?;
    let mut world = begin(&setup)?;
    for _ in 0..3 + (months as f64 * rate::MONTH).round() as usize {
        let due = edits.on(world.today() + 1, &world);
        world.day(&due).map_err(|why| why_stopped(&why, &setup, world.board()))?;
    }
    let b = world.matter().ok_or("the counting has not begun yet: it needs some days")?;
    let on = |d: Day| { let d = d.date(); format!("{}-{:02}-{:02}", d.year, d.month.0, d.day) };
    println!("counted from {} to {}, tonnes", on(b.since), on(world.today()));
    for (title, which) in [("at the beginning", 0), ("now", 1)] {
        println!("\n{title}\n{:<10}{}{:>11}", "", WATCHED.map(|e| format!("{e:>11}")).concat(), "all else");
        for (place, was, is) in &b.elements {
            let row = if which == 0 { was } else { is };
            if row.iter().any(|x| x.abs() >= 0.5e-3) { println!("{place:<10}{}", row.map(short).concat()); }
        }
        println!("{:<10}{}", "all", total(&b, which).map(short).concat());
    }
    let (gap, over) = gaps(&b);
    println!("\nmissing   {}", gap.map(short).concat());
    println!("of what is above the ground or moved, in a million {}", (0..ELEMENTS).map(|e| format!("{:.1}", 1.0e6 * gap[e].abs() / over[e].max(1e-9))).collect::<Vec<_>>().join(" "));
    println!("\n{:.0} tonnes went over the scales; {} heaps, {} lodes in them", b.moved, b.heaps, world.land().beds.rows().iter().filter(|l| l.heap.is_some()).count());
    if !b.unseen.is_empty() {
        println!("\nin the stores and never weighed (tonnes, of so many there): {}", b.unseen.iter().take(20).map(|(g, x, all)| format!("{g} {x:.3} of {all:.1}")).collect::<Vec<_>>().join(", "));
    }
    let mut faults = b.faults.clone();
    faults.sort_by(|a, b| b.1.total_cmp(&a.1));
    if !faults.is_empty() { println!("\nout of nothing, by what was made: {}", faults.iter().take(14).map(|(g, t)| format!("{g} {t:.1}")).collect::<Vec<_>>().join(", ")); }
    let names: Vec<&str> = setup.facts.stuffs.all.rows().iter().map(|s| s.name.as_str()).collect();
    if stuffs {
        for (place, was, is) in &b.stuffs {
            let list: Vec<String> = names.iter().zip(was.iter().zip(is)).filter(|(_, (a, b))| a.abs().max(b.abs()) > 0.5).map(|(n, (a, b))| format!("{n} {} to {}", short(*a).trim(), short(*b).trim())).collect();
            println!("\n{place}: {}", list.join(", "));
            if *place == "walls" { println!("  by the bills of what stands: {}", names.iter().zip(&b.by_bill).filter(|x| x.1.abs() > 0.5).map(|(n, x)| format!("{n} {}", short(*x).trim())).collect::<Vec<_>>().join(", ")); }
        }
    }
    let mut won = b.won.clone();
    won.sort_by(|a, b| b.2.total_cmp(&a.2));
    println!("\nwon out of heaps: {}", if won.is_empty() { "nothing yet".to_string() } else { won.iter().map(|(g, n, t)| format!("{g} {n:.1} ({t:.1} t)")).collect::<Vec<_>>().join(", ") });
    largest(&world, &setup.facts);
    if goods {
        let mut there: Vec<f64> = vec![0.0; setup.facts.goods.len()];
        for (_, s) in world.books().stores() { for (g, a) in &s.goods { there[g.index()] += a.to_f64() * setup.facts.goods[*g].weight_t; } }
        let tally = world.books().tally();
        let mut list: Vec<(f64, f64, GoodId)> = setup.facts.goods.ids().map(|g| (there[g.index()], tally.goods.get(g).map_or(0.0, |t| t.came.to_f64() * setup.facts.goods[g].weight_t), g)).filter(|x| x.0 > 1.0).collect();
        list.sort_by(|a, b| b.0.total_cmp(&a.0));
        println!("\ntonnes in the stores, and made ever since: {}", list.iter().take(40).map(|(t, c, g)| format!("{} {} ({})", setup.facts.goods[*g].name, short(*t).trim(), short(*c).trim())).collect::<Vec<_>>().join(", "));
        let old = &world.board().matter.old;
        println!("\nof what lies there of a good, the part that had been something else before");
        for (id, g) in setup.facts.goods.iter() { if let Some(x) = old.get(id.index()).filter(|x| **x > 0.001) { println!("  {:<24}{:>6.1} in a hundred", g.name, x * 100.0); } }
    }
    let closes = (0..ELEMENTS).all(|e| gap[e].abs() <= CLOSES * over[e].max(1.0));
    if closes { Ok(()) } else { Err("\nthe ledger does not close".to_string()) }
}

/// The twelve largest heaps and what lies in them.
fn largest(world: &World, facts: &facts::Catalogue) {
    let weighs = |g: GoodId| facts.goods[g].weight_t;
    let mut all: Vec<_> = world.land().heaps.rows().iter().map(|h| (h.tonnes(&weighs), h)).filter(|x| x.0 > 0.0).collect();
    all.sort_by(|a, b| b.0.total_cmp(&a.0));
    println!("\nthe largest heaps");
    for (t, h) in all.iter().take(12) {
        let mut of: Vec<(f64, &str)> = h.stuffs.iter().zip(facts.stuffs.all.rows()).map(|(x, s)| (*x, s.name.as_str())).collect();
        of.sort_by(|a, b| b.0.total_cmp(&a.0));
        let whole: Vec<String> = h.whole.iter().filter(|w| w.1 > 0.05).map(|(g, n)| format!("{n:.1} {}", facts.goods[*g].name)).collect();
        println!("  {:>10} t  {:<28} at {:.2},{:.2}  {:?}: {}{}", short(*t).trim(), format!("{:?}", h.place), h.at.km().0, h.at.km().1, h.owner, of.iter().take(5).map(|(x, n)| format!("{n} {:.0}%", 100.0 * x / t)).collect::<Vec<_>>().join(", "), if whole.is_empty() { String::new() } else { format!("; whole: {}", whole.join(", ")) });
    }
}

fn total(b: &Balance, which: usize) -> Bare {
    let mut sum = [0.0; ELEMENTS];
    for (_, was, is) in &b.elements { for (s, x) in sum.iter_mut().zip(if which == 0 { was } else { is }) { *s += x; } }
    sum
}

/// What is missing of each element, and what there is to hold it against: all that lies above the ground, and
/// all that has changed its place. A part in a thousand of the coal under a county is more than a town burns.
pub(crate) fn gaps(b: &Balance) -> (Bare, Bare) {
    let (was, is) = (total(b, 0), total(b, 1));
    let mut gap = [0.0; ELEMENTS];
    let mut over = [0.0; ELEMENTS];
    for e in 0..ELEMENTS {
        gap[e] = is[e] - was[e];
        over[e] = b.elements.iter().map(|(place, a, z)| (z[e] - a[e]).abs() + if ["ground", "soil", "air", "water"].contains(place) { 0.0 } else { z[e].abs() }).sum();
    }
    (gap, over)
}

/// What came out of recipes and had never gone in, as a part of all that was handled.
pub(crate) fn out_of_nothing(b: &Balance) -> Vec<(&'static str, f64)> {
    let (_, over) = gaps(b);
    let Some((_, _, now)) = b.elements.iter().find(|x| x.0 == "nowhere") else { return Vec::new() };
    (0..REST).map(|e| (WATCHED[e], now[e] / over[e].max(1e-9))).collect()
}

fn short(x: f64) -> String {
    let (n, unit) = match x.abs() { a if a >= 1.0e9 => (x / 1.0e9, "G"), a if a >= 1.0e6 => (x / 1.0e6, "M"), a if a >= 1.0e4 => (x / 1.0e3, "k"), _ => (x, "") };
    if x == 0.0 { format!("{:>11}", "-") } else if n.abs() < 1.0 && unit.is_empty() { format!("{n:>11.4}") } else { format!("{:>11}", format!("{n:.2}{unit}")) }
}
