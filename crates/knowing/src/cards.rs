//! What an idea and a bed of ore say for themselves when they are pointed at.

use crate::{Knowing, coming, coming::Waits};
use base::*;
use board::{Block, Card, Fact, Look, Thing, Value};

fn fact(term: &'static str, value: Value) -> Block {
    Block::Fact(Fact { term: Word::new(term), value, parts: Vec::new(), measure: None })
}
fn number(term: &'static str, n: impl Counted, of: Unit) -> Block { fact(term, Value::number(n, of)) }

pub(crate) fn idea(k: &Knowing, look: &Look, id: IdeaId) -> Option<Card> {
    let idea = look.facts.ideas.get(id)?;
    let lore = k.ideas.get(id)?;
    let towns: Vec<TownId> = look.board.towns_alive().map(|(t, _)| t).collect();
    let mut know: Vec<(f32, TownId)> = towns.iter().map(|t| (k.skill(*t, id), *t)).filter(|s| s.0 > 0.0).collect();
    know.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));

    let mut blocks = vec![Block::Heading(Word::new("knowing.idea.stands"))];
    if know.is_empty() {
        let waits = coming::waits_for(k, look, id);
        let to: Vec<(Thing, Option<Said>)> = waits
            .iter()
            .flat_map(|w| match w {
                Waits::Idea(i) => vec![(Thing::Idea(*i), None)],
                Waits::Goods(goods) => goods.iter().map(|g| (Thing::Good(*g), Some(Said::new("knowing.idea.one_of")))).collect(),
                _ => Vec::new(),
            })
            .collect();
        for w in &waits {
            match w {
                Waits::Held => blocks.push(fact("knowing.idea.state", Value::Said(Said::new("knowing.idea.held")))),
                Waits::Never => blocks.push(fact("knowing.idea.state", Value::Said(Said::new("knowing.idea.never")))),
                Waits::Year(y) => blocks.push(fact("knowing.idea.state", Value::Said(Said::new("knowing.idea.too_early").with(Arg::Year(*y))))),
                _ => {}
            }
        }
        if let Some(odds) = coming::odds(k, look, id) {
            blocks.push(fact("knowing.idea.state", Value::Said(Said::new("knowing.idea.within_reach"))));
            // Its mean wait from here, by the rate that decides.
            let a_year = coming::how_often(k, look, &idea.branch) * odds;
            if a_year > 0.0 { blocks.push(number("knowing.idea.wait", 1.0 / a_year, Unit::Years)); }
        }
        if !to.is_empty() { blocks.push(Block::Links { term: Word::new("knowing.idea.waits_for"), to }); }
    } else {
        let said = Said::new("knowing.idea.known_in").with(Arg::Number(know.len() as f64, Unit::Count)).with(Arg::Number(towns.len() as f64, Unit::Count));
        blocks.push(fact("knowing.idea.state", Value::Said(said)));
        if let Some((day, town)) = lore.first {
            blocks.push(fact("knowing.idea.first", Value::Said(Said::new("knowing.idea.first_in").with(Arg::Town(town)).with(Arg::Year(day.year())))));
        } else {
            blocks.push(fact("knowing.idea.first", Value::Said(Said::new("knowing.idea.of_old"))));
        }
        let best = know
            .iter()
            .take(12)
            .map(|(s, t)| (Thing::Town(*t), Some(Said::new("knowing.idea.skill").with(Arg::Number(*s as f64, Unit::Share)))))
            .collect();
        blocks.push(Block::Links { term: Word::new("knowing.idea.towns"), to: best });
        let users: Vec<(Thing, Option<Said>)> = look
            .board
            .works
            .iter()
            .filter(|(_, w)| w.site.is_some() && w.makes.iter().any(|m| look.facts.recipes[m.recipe].knows.contains(&id)))
            .take(12)
            .map(|(w, _)| (Thing::Works(w), None))
            .collect();
        if !users.is_empty() { blocks.push(Block::Links { term: Word::new("knowing.idea.works"), to: users }); }
        if let Some(lost) = if_lost(look, id, know[0].1) { blocks.push(lost); }
    }
    // Who looks for the next idea, and who could read of this one.
    let mut who = [0.0f64; 4];
    let (mut heads, mut read) = (0.0, 0.0);
    for t in &towns {
        for (all, n) in who.iter_mut().zip(k.seen.who_studies(look, *t)) { *all += n; }
        let here = look.board.towns[*t].everybody() as f64;
        heads += here;
        read += here * look.board.living.get(*t).map_or(0.0, |l| l.schooled as f64);
    }
    if know.is_empty() {
        let names = ["knowing.study.paid", "knowing.study.gentlemen", "knowing.study.scholars", "knowing.study.evenings"];
        let parts: Vec<(Said, f64)> = names.into_iter().zip(who).filter(|p| p.1 >= 0.05).map(|(w, n)| (Said::new(w).with(Arg::Number(n, Unit::Count)), n)).collect();
        if !parts.is_empty() { blocks.push(Block::Shares { term: Word::new("knowing.idea.who_studies"), parts }); }
        if heads > 0.0 { blocks.push(number("knowing.idea.quicker", coming::by_study(look.givens, who.iter().sum::<f64>() / heads * 1000.0), Unit::Ratio)); }
    }
    if heads > 0.0 { blocks.push(number("knowing.idea.reads", read / heads, Unit::Share)); }
    if let Some(year) = coming::year_of(k, look, id) { blocks.push(fact("knowing.idea.year", Value::Number(year as f64, Unit::Year))); }
    if !idea.after.is_empty() {
        let to = idea.after.iter().map(|a| (Thing::Idea(*a), None)).collect();
        blocks.push(Block::Links { term: Word::new("knowing.idea.after"), to });
    }
    let next: Vec<(Thing, Option<Said>)> =
        look.facts.ideas.iter().filter(|(_, i)| i.after.contains(&id)).map(|(i, _)| (Thing::Idea(i), None)).collect();
    if !next.is_empty() { blocks.push(Block::Links { term: Word::new("knowing.idea.before"), to: next }); }
    blocks.push(Block::Story);
    Some(Card { of: Thing::Idea(id), blocks })
}

/// What the region would pay more for without it: each good it helps to make, in the town
/// that knows it best, by the cheapest way that does without, beside what it costs now.
fn if_lost(look: &Look, id: IdeaId, town: TownId) -> Option<Block> {
    let mut parts: Vec<(Word, f64)> = Vec::new();
    let mut goods: Vec<GoodId> = look.facts.ideas[id].opens_recipes.iter().filter_map(|r| look.facts.recipes[*r].makes.first()).map(|m| m.0).collect();
    goods.sort_unstable();
    goods.dedup();
    let costs = crate::row(&look.board.costs, town);
    for g in goods {
        let Some(now) = costs.get(g.index()).and_then(|c| c.cost).map(Price::to_f64).filter(|c| *c > 0.0) else { continue };
        let without = look.facts.find.made_by[g]
            .iter()
            .filter(|r| {
                let r = &look.facts.recipes[**r];
                !r.forbidden && !r.knows.contains(&id) && r.knows.iter().all(|i| look.board.knows(town, *i))
            })
            .filter_map(|r| {
                let runs = look.facts.recipes[*r].runs_a_year.max(1.0);
                let ask = cost::RunAsk { recipe: *r, town, runs_a_year: runs, size: 1.0, skill: None, but: &[], patience: look.given(&cost::WAITING), river_kw: 0.0, ground: None, only_run: false, has: &[], lacks: &[] };
                cost::run(look, &ask).map(|c| c.each)
            })
            .min_by(f64::total_cmp);
        let Some(without) = without else { continue };
        if without > now { parts.push((Word::from(format!("good.{}", look.facts.goods[g].name)), without / now)); }
    }
    if parts.is_empty() { return None; }
    parts.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    let most = parts[0].1;
    Some(Block::Fact(Fact { term: Word::new("knowing.idea.without"), value: Value::Number(most, Unit::Ratio), parts, measure: None }))
}

/// What holes in a piece of land have told, and in its neighbourhood: the last few, the latest first.
pub(crate) fn tract(k: &Knowing, look: &Look, id: TractId) -> Option<Card> {
    let edge = &look.land.tracts.get(id)?.edge;
    let around = edge.bounds();
    let blocks: Vec<Block> = k.below.sunk.iter().rev().filter(|s| around.holds(s.at) && edge.holds(s.at)).take(3).map(|s| {
        let deep = Arg::Number(s.deep_m as f64, Unit::Metres);
        let said = match s.into.first() {
            Some(ore) => Said::new("knowing.tract.bored_into").with(Arg::Year(s.day.year())).with(deep).with(Arg::Ore(*ore)),
            None => Said::new("knowing.tract.bored_dry").with(Arg::Year(s.day.year())).with(deep),
        };
        fact("knowing.tract.bored", Value::Said(said))
    }).collect();
    (!blocks.is_empty()).then_some(Card { of: Thing::Tract(id), blocks })
}

pub(crate) fn bed(k: &Knowing, look: &Look, id: BedId) -> Option<Card> {
    let lode = look.land.beds.get(id)?;
    let line = look.board.lodes.get(id).copied().unwrap_or_default();
    let ore = Said::new("knowing.bed.ore").with(Arg::Ore(lode.bed.ore));
    let mut blocks = vec![fact("knowing.bed.what", Value::Said(ore))];
    match line.found {
        Some(day) => {
            let mut said = Said::new(if line.by.is_some() { "knowing.bed.found_by" } else { "knowing.bed.found_in" }).with(Arg::Year(day.year()));
            if let Some(t) = line.by { said = said.with(Arg::Town(t)); }
            blocks.push(fact("knowing.bed.found", Value::Said(said)));
            blocks.push(number("knowing.bed.known", line.known_t, Unit::Tonnes));
            blocks.push(number("knowing.bed.dug", line.dug_t, Unit::Tonnes));
            if let Some(years) = line.years_left { blocks.push(number("knowing.bed.lasts", years as f64, Unit::Years)); }
        }
        // The land is never hidden from the player.
        None => blocks.push(fact("knowing.bed.found", Value::Said(Said::new("knowing.bed.nobody")))),
    }
    blocks.push(number("knowing.bed.top", lode.bed.top_m as f64, Unit::Metres));
    blocks.push(number("knowing.bed.thick", lode.bed.thick_m as f64, Unit::Metres));
    let words = ["knowing.bed.rich", "knowing.bed.ordinary", "knowing.bed.lean"];
    let parts = (0..3).map(|i| (Said::new(words[i]).with(Arg::Number(lode.bed.grade[i] as f64, Unit::Share)), lode.left[i].to_f64())).collect();
    blocks.push(Block::Shares { term: Word::new("knowing.bed.left"), parts });
    let mines: Vec<(Thing, Option<Said>)> = look.board.works.iter().filter(|(_, w)| w.lode == Some(id)).map(|(w, _)| (Thing::Works(w), None)).collect();
    if !mines.is_empty() { blocks.push(Block::Links { term: Word::new("knowing.bed.mines"), to: mines }); }
    let boring = k.below.boring.iter().filter(|b| b.ore == lode.bed.ore).count();
    if boring > 0 { blocks.push(number("knowing.bed.boring", boring as f64, Unit::Count)); }
    blocks.push(Block::Story);
    Some(Card { of: Thing::Bed(id), blocks })
}
