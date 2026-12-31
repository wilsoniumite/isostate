//! `iso-run matter --beside`: goods with two ways or more side by side. Two ways to one good compete by what they
//! cost and by nothing else, since a good is only its amount (*Worth to whoever uses it*, `TREATIES.md`). So whatever
//! is worse about what one of them makes has to stand in its numbers, and here one sees where the entry only says it.

use base::*;
use facts::Catalogue;
use matter::Terms;
use std::collections::BTreeMap;

pub(super) const YEARS: [i32; 5] = [1750, 1800, 1850, 1900, 1950];

/// Words by which the note of an entry says that what it makes is worth less than its neighbour, or more.
const ADMITS: [&str; 17] = [
    "sooner", "weaker", "weak", "coarser", "coarse", "less", "poor", "poorer", "worse", "break", "breaks", "rot", "fades", "half", "not counted", "does not show", "to a proper one",
];

/// A way as it is written in the facts, with all that `matter` made of it.
struct Way<'a> {
    name: &'a str,
    makes: f64,
    /// Hours of common work for one of the good, by the year.
    costs: Vec<Option<f64>>,
    note: &'a str,
}

/// The words of a list that a text has in it as words of their own.
fn admits(text: &str) -> Vec<&'static str> {
    let plain: String = text.to_lowercase().chars().map(|c| if c.is_alphanumeric() { c } else { ' ' }).collect();
    let plain = format!(" {} ", plain.split_whitespace().collect::<Vec<_>>().join(" "));
    ADMITS.into_iter().filter(|word| plain.contains(&format!(" {word} "))).collect()
}

fn cheapest(costs: impl Iterator<Item = Option<f64>>) -> Option<usize> {
    costs.enumerate().filter_map(|(n, c)| Some((n, c?))).min_by(|a, b| a.1.total_cmp(&b.1)).map(|x| x.0)
}

/// Every good that is made in two ways or more (or only those `of` it), and every part of something built that can be made
/// of two goods with two lives. What is dug, whatever way it is dug, is the same stuff, and stays out.
pub(super) fn print(facts: &Catalogue, years: &[i32], terms: &Terms, of: &[GoodId]) {
    let ways: Vec<Table<RecipeId, Option<f64>>> = years.iter().map(|y| matter::ways_in_hours(facts, &|i| facts.ideas.get(i).is_some_and(|i| i.year <= *y), terms)).collect();
    println!("Goods with two ways or more. Hours of common work for one measure, * the cheapest of its year; `makes` is what a run counts as");
    println!("beside what the entry says goes in. ! before a note that says what the numbers may not\n");
    println!("{:<44}{:>9}{}", "", "makes", years.iter().map(|y| format!("{y:>11}")).collect::<String>());
    let (mut goods, mut noted) = (0, 0);
    for id in of {
        let mut written: BTreeMap<&str, Way> = BTreeMap::new();
        for r in &facts.find.made_by[*id] {
            let one = &facts.recipes[*r];
            if one.main() != *id || one.digs.is_some() { continue; }
            let costs: Vec<Option<f64>> = ways.iter().map(|w| w[*r]).collect();
            let way = written.entry(facts::load::plain_name(&one.name)).or_insert_with(|| Way {
                name: facts::load::plain_name(&one.name),
                makes: one.makes[0].1,
                costs: vec![None; years.len()],
                note: facts.told.get(one.told as usize).map_or("", |t| t.source.as_str()),
            });
            for (best, new) in way.costs.iter_mut().zip(costs) { *best = match (*best, new) { (Some(a), Some(b)) => Some(a.min(b)), (a, b) => a.or(b) }; }
        }
        if written.len() < 2 { continue; }
        goods += 1;
        let written: Vec<Way> = written.into_values().collect();
        let least: Vec<Option<usize>> = (0..years.len()).map(|y| cheapest(written.iter().map(|w| w.costs[y]))).collect();
        println!("{}", facts.goods[*id].name);
        for (n, w) in written.iter().enumerate() {
            let cells: String = w.costs.iter().zip(&least).map(|(c, best)| {
                let Some(h) = c else { return format!("{:>11}", "-") };
                let star = if *best == Some(n) { "*" } else { "" };
                let number = if *h >= 100.0 { format!("{h:.0}") } else { format!("{h:.3}") };
                format!("{:>11}", format!("{star}{number}"))
            }).collect();
            println!("  {:<42}{:>9.3}{cells}", w.name, w.makes);
        }
        for w in &written {
            let said = admits(w.note);
            if said.is_empty() { continue; }
            noted += 1;
            println!("  ! {} ({}): {}", w.name.split_once('.').map_or(w.name, |x| x.1), said.join(", "), w.note);
        }
    }
    println!("\n{goods} goods with two ways or more; {noted} of the ways have a note that says less, sooner or the like\n");
    println!("Parts of what is built that can be of two goods with two lives: the years, and what goes in at size 1");
    for (_, b) in facts.builds.iter() {
        for p in &b.parts {
            let plain: Vec<&facts::PartWay> = p.ways.iter().filter(|w| w.material.is_none()).collect();
            if !plain.iter().any(|w| (w.years - plain[0].years).abs() > 0.01) { continue; }
            if of.len() < facts.goods.len() && !plain.iter().flat_map(|w| &w.goods).any(|(g, _)| of.contains(g)) { continue; }
            println!("{}, {}", b.name, p.name);
            for w in plain { println!("  {:>5.0} years: {}", w.years, w.goods.iter().map(|(g, n)| format!("{} {n}", facts.goods[*g].name)).collect::<Vec<_>>().join(", ")); }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// "Stainless" and "wireless" say nothing of being less.
    #[test]
    fn a_note_is_read_by_its_words() {
        assert!(admits("stainless steel, for a wireless").is_empty());
        assert_eq!(admits("They break, and wash off sooner."), ["sooner", "break"]);
        assert_eq!(admits("a tonne of it is ten, which counting by the tonne does not show"), ["does not show"]);
    }
}
