//! The box that finds anything by its name: a good, a town, a works, an idea, a law, a map
//! view, a term.

use super::{Ctx, cards, pictured, tips};
use crate::act::Act;
use crate::parts::*;
use base::*;
use board::Thing;
use ui::{El, LinkKind, TextLook};
use views::ViewId;

/// How well a name fits what was typed: at its beginning, at the beginning of a word, or
/// somewhere. None if it does not.
fn fits(name: &str, sought: &str) -> Option<u8> {
    let name = name.to_lowercase();
    if name == sought { return Some(0); }
    if name.starts_with(sought) { return Some(1); }
    if name.split_whitespace().any(|w| w.starts_with(sought)) { return Some(2); }
    name.contains(sought).then_some(3)
}

struct Hit { rank: u8, weight: f64, name: String, kind: &'static str, act: Act, tip: ui::Tip }

fn hits(c: &Ctx, sought: &str) -> Vec<Hit> {
    let (b, f) = (c.board(), c.facts());
    let mut out: Vec<Hit> = Vec::new();
    let mut add = |name: String, weight: f64, kind: &'static str, act: Act, tip: &dyn Fn() -> ui::Tip| {
        if let Some(rank) = fits(&name, sought) { out.push(Hit { rank, weight, name, kind, act, tip: tip() }); }
    };
    for (t, l) in b.towns.iter() { add(l.name.clone(), f64::from(l.people) + 1.0, if l.is_town() { "kind.town" } else { "kind.post" }, Act::GoTo(Thing::Town(t)), &|| tips::town(c, t)); }
    for g in f.goods.ids() { add(c.thing(Thing::Good(g)), 1000.0, "kind.good", Act::ChooseGood(g), &|| tips::good(c, g)); }
    for i in f.ideas.ids() { add(c.thing(Thing::Idea(i)), 800.0, "kind.idea", Act::ChooseIdea(i), &|| tips::idea(c, i)); }
    for (l, law) in f.laws.iter() { add(c.thing(Thing::Law(l)), 700.0, "kind.law", Act::Choose(Thing::Law(l)), &|| tip(format!("law.{}", law.name))); }
    for (t, trade) in f.trades.iter() { add(c.thing(Thing::Trade(t)), 600.0, "kind.trade", Act::Choose(Thing::Trade(t)), &|| tip(format!("trade.{}", trade.name))); }
    for (w, want) in f.wants.iter() { add(c.thing(Thing::Want(w)), 600.0, "kind.want", Act::Choose(Thing::Want(w)), &|| tip(format!("want.{}", want.name))); }
    for (k, kind) in f.way_kinds.iter() { add(c.thing(Thing::WayKind(k)), 500.0, "kind.way_kind", Act::Choose(Thing::WayKind(k)), &|| tip(format!("way.{}", kind.name))); }
    for (n, v) in views::views().iter().enumerate() { add(c.w(&v.name().0), 550.0, "kind.view", Act::View(c.run.plain(ViewId(n as u16))), &|| tip(v.name()).says(Said::new(v.question()))); }
    let land = &c.sight.land;
    for lie in &land.names().all {
        let Some(at) = lie.at.get(lie.at.len() / 2).copied() else { continue };
        let to = if lie.kind == land::name::LieKind::River { land.river_from(at).map(|r| Thing::Reach(r.0)) } else { None };
        if let Some(to) = to.or_else(|| land.tract_at(at).map(Thing::Tract)) { add(c.names.lie(&lie.name), lie.km, lie.kind.word(), Act::GoTo(to), &|| super::card_places::lie_tip(c, lie)); }
    }
    // Works and firms by their names, once two letters are there: there are many of them.
    if sought.chars().count() > 1 {
        for (v, l) in b.villages_alive() { add(l.name.clone(), f64::from(l.people) / 10.0, "kind.village", Act::GoTo(Thing::Village(v)), &|| tip("kind.village").title(Arg::Village(v))); }
        for (w, l) in b.works.iter().filter(|(_, l)| !l.name.is_empty()) { add(l.name.clone(), f64::from(l.hands), "kind.works", Act::GoTo(Thing::Works(w)), &|| tip("kind.works").title(Arg::Works(w))); }
        for (x, l) in b.firms.iter().filter(|(_, l)| !l.name.is_empty()) { add(l.name.clone(), l.worth.to_f64() / 100.0, "kind.firm", Act::Choose(Thing::Firm(x)), &|| tip("kind.firm").title(Arg::Firm(x))); }
        // The terms of the screens themselves.
        for (key, name) in c.st.words.under("term.") { add(name.to_string(), 300.0, "kind.term", Act::Nothing, &|| tip(key.to_string())); }
    }
    out.sort_by(|x, y| x.rank.cmp(&y.rank).then(y.weight.total_cmp(&x.weight)).then_with(|| x.name.cmp(&y.name)));
    out
}

/// What Enter does: the first that is found.
pub(crate) fn first(c: &Ctx) -> Option<Act> {
    let sought = c.st.typed("find").trim().to_lowercase();
    if sought.is_empty() { return None; }
    hits(c, &sought).into_iter().next().map(|h| h.act)
}

/// Goods alone, for the box over the maps and the tools on cards.
pub(crate) fn goods(c: &Ctx, sought: &str) -> Vec<GoodId> {
    let mut all: Vec<(u8, String, GoodId)> = c.facts().goods.ids().filter_map(|g| { let n = c.thing(Thing::Good(g)); Some((fits(&n, sought)?, n, g)) }).collect();
    all.sort();
    all.into_iter().map(|x| x.2).collect()
}

pub(crate) fn page(c: &Ctx) -> El<Act> {
    let sought = c.st.typed("find").trim().to_lowercase();
    if sought.is_empty() {
        // Nothing typed yet: what was looked at last.
        let mut seen: Vec<Thing> = Vec::new();
        for (side, _) in c.run.before.iter().rev() {
            if let Some(crate::act::Side::Thing(t)) = side && !seen.contains(t) { seen.push(*t); }
        }
        let mut out = vec![term(c.w("find"), TextLook::Heading, tip("find"))];
        if !seen.is_empty() { out.push(faint(c.w("find.last"))); }
        out.extend(seen.into_iter().take(14).map(|t| cards::thing_link(c, t)));
        return column(5.0, out);
    }
    let all = hits(c, &sought);
    if all.is_empty() { return small(c.w("find.nothing")); }
    let more = all.len().saturating_sub(40);
    let mut out: Vec<El<Act>> = all
        .into_iter()
        .take(40)
        .map(|h| {
            let kind = if h.kind == "kind.town" || h.kind == "kind.post" || h.kind == "kind.works" { LinkKind::Place } else { LinkKind::Term };
            let of = pictured::goes_to(&h.act);
            let text = if let Some(Thing::Works(w)) = of { c.names.works_in_full(w) } else { h.name };
            let name = El::Link { text, kind, act: h.act, tip: Some(h.tip) };
            pair(match of { Some(t) => pictured::before(c, t, 17.0, name), None => name }, faint(c.w(h.kind)))
        })
        .collect();
    if more > 0 { out.push(faint(c.say(&Said::new("and_more").with(Arg::Number(more as f64, Unit::Count))))); }
    column(4.0, out)
}
