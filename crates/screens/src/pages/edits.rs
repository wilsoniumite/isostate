//! What have I changed? Everything done by hand, newest first, and the edits that touch the
//! whole region. Any one of them can be switched off, and the years since are lived again
//! without it.

use super::Ctx;
use crate::act::{Act, Side};
use crate::naming::{arg_of, party};
use crate::parts::*;
use crate::running::Running;
use base::*;
use board::{EditWhat, Thing};
use game::Order;
use land::Shape;
use record::Sight;
use ui::{El, TextLook};

/// What an edit is, in words. The same words stand on graphs, in the list and on stakes.
pub(crate) fn said(sight: &Sight, e: &EditWhat) -> Said {
    let name = |t: &Thing| arg_of(*t).unwrap_or(Arg::Phrase(Word::new("name.unknown")));
    let n = Arg::Number;
    let u = Unit::Count;
    match e {
        // By its name of old: what has got its new one from here would else be called that twice.
        EditWhat::Rename { thing, name: to } => {
            let of = match thing {
                Thing::Town(_) | Thing::Village(_) | Thing::Works(_) | Thing::Firm(_) => name(thing),
                other => other.name_in(&sight.land).map_or_else(|| Arg::Phrase(Word::new(super::frame::kind_word(*other))), |old| Arg::Name(old.to_string())),
            };
            Said::new("edit.rename").with(of).with(Arg::Name(to.clone()))
        }
        EditWhat::GiveCoin { to, coin } => {
            let word = if coin.0 >= 0 { "edit.give_coin" } else { "edit.take_coin" };
            let s = Said::new(word).with(Arg::Coin(Coin(coin.0.abs())));
            let who = party(*to);
            s.with(who.args.into_iter().next().unwrap_or(Arg::Phrase(who.word)))
        }
        EditWhat::GiveGoods { town, good, amount } => Said::new(if amount.0 >= 0 { "edit.give_goods" } else { "edit.take_goods" }).with(Arg::Amount(*good, Amount(amount.0.abs()))).with(Arg::Good(*good)).with(Arg::Town(*town)),
        EditWhat::People { town, people } => Said::new(if *people >= 0 { "edit.people_come" } else { "edit.people_go" }).with(n(f64::from(people.abs()), u)).with(Arg::Town(*town)),
        EditWhat::Harvest { town, times } => Said::new("edit.harvest").with(Arg::Town(*town)).with(n(*times, Unit::Ratio)),
        EditWhat::Teach { town, idea } => Said::new("edit.teach").with(Arg::Town(*town)).with(Arg::Idea(*idea)),
        EditWhat::Unteach { town, idea } => Said::new("edit.unteach").with(Arg::Town(*town)).with(Arg::Idea(*idea)),
        EditWhat::ForbidTrade { town, good, forbid } => Said::new(if *forbid { "edit.forbid_trade" } else { "edit.allow_trade" }).with(Arg::Town(*town)).with(Arg::Good(*good)),
        EditWhat::FoundTown { at, people } => Said::new("edit.found_town").with(n(f64::from(*people), u)).with(Arg::Spot(*at)),
        EditWhat::FoundWorks { at, recipe, .. } => {
            let good = sight.facts.recipes.get(*recipe).map(|r| Arg::Good(r.main())).unwrap_or(Arg::Recipe(*recipe));
            Said::new("edit.found_works").with(good).with(Arg::Spot(*at))
        }
        EditWhat::Close { thing } => Said::new("edit.close").with(name(thing)),
        EditWhat::Public { at, build, .. } => Said::new("edit.public").with(Arg::Build(*build)).with(Arg::Spot(*at)),
        EditWhat::Shape { edge, to } => Said::new(match to { Shape::Level(_) => "edit.level", Shape::Raise(m) if *m >= 0.0 => "edit.raise", Shape::Raise(_) => "edit.lower", Shape::Smooth => "edit.smooth" }).with(Arg::Spot(edge.middle())),
        EditWhat::LayOre { ore, edge, .. } => Said::new("edit.lay_ore").with(Arg::Ore(*ore)).with(Arg::Spot(edge.middle())),
        EditWhat::TakeOre { bed } => Said::new("edit.take_ore").with(Arg::Bed(*bed)),
        EditWhat::Cover { edge, .. } => Said::new("edit.cover").with(Arg::Spot(edge.middle())),
        EditWhat::Soil { edge, times } => Said::new("edit.soil").with(Arg::Spot(edge.middle())).with(n(f64::from(*times), Unit::Ratio)),
        EditWhat::Clear { site, .. } => Said::new("edit.clear").with(Arg::Site(*site)),
        EditWhat::Way { kind, from, to, offered, .. } => Said::new(if *offered { "edit.way.offered" } else { "edit.way" }).with(Arg::WayKind(*kind)).with(Arg::Spot(*from)).with(Arg::Spot(*to)),
        EditWhat::Forbid { good, recipe, forbid } => {
            let what = match (good, recipe) { (Some(g), _) => Arg::Good(*g), (_, Some(r)) => Arg::Recipe(*r), _ => Arg::Phrase(Word::new("name.unknown")) };
            Said::new(if *forbid { "edit.forbid" } else { "edit.allow" }).with(what)
        }
        EditWhat::Recipe { recipe, takes, amount } => Said::new("edit.recipe").with(Arg::Recipe(*recipe)).with(Arg::Good(*takes)).with(Arg::Amount(*takes, Amount::from_f64(*amount))),
        EditWhat::HoldIdea { idea, hold } => Said::new(if *hold { "edit.hold" } else { "edit.let_go" }).with(Arg::Idea(*idea)),
        EditWhat::IdeaYear { idea, year } => Said::new("edit.idea_year").with(Arg::Idea(*idea)).with(Arg::Year(*year)),
        EditWhat::Law { law, answer } => {
            let word = sight.facts.laws.get(*law).and_then(|l| Some(format!("law.{}.{}", l.name, l.answers.get(*answer as usize)?.name)));
            Said::new("edit.law").with(Arg::Law(*law)).with(Arg::Phrase(Word::from(word.unwrap_or_else(|| "name.unknown".to_string()))))
        }
        EditWhat::Given { key, value } => Said::new("edit.given").with(Arg::Name(super::rules::called(key))).with(n(*value, Unit::Ratio)),
        EditWhat::OneCoin { .. } => Said::new("edit.one_coin"),
        EditWhat::GiveTown { town, coin } => Said::new(if coin.0 >= 0 { "edit.give_town" } else { "edit.take_town" }).with(Arg::Coin(Coin(coin.0.abs()))).with(Arg::Town(*town)),
    }
}

/// The ground an edit stands on, for its stake.
pub(crate) fn where_is(run: &Running, e: &EditWhat) -> Option<Spot> {
    let town = |t: TownId| Some(run.sight.as_ref()?.board.towns.get(t)?.middle);
    match e {
        EditWhat::GiveGoods { town: t, .. } | EditWhat::People { town: t, .. } | EditWhat::Harvest { town: t, .. } | EditWhat::Teach { town: t, .. } | EditWhat::Unteach { town: t, .. } | EditWhat::ForbidTrade { town: t, .. } | EditWhat::GiveTown { town: t, .. } => town(*t),
        EditWhat::FoundTown { at, .. } | EditWhat::FoundWorks { at, .. } | EditWhat::Public { at, .. } => Some(*at),
        EditWhat::Rename { thing, .. } | EditWhat::Close { thing } => run.place_of(*thing).map(|p| p.0),
        EditWhat::Shape { edge, .. } | EditWhat::LayOre { edge, .. } | EditWhat::Cover { edge, .. } | EditWhat::Soil { edge, .. } => Some(edge.middle()),
        EditWhat::TakeOre { bed } => run.place_of(Thing::Bed(*bed)).map(|p| p.0),
        EditWhat::Clear { site, .. } => run.place_of(Thing::Site(*site)).map(|p| p.0),
        EditWhat::Way { from, to, .. } => Some(from.toward(*to, 0.5)),
        EditWhat::GiveCoin { to, .. } => crate::naming::thing_of_party(*to).and_then(|t| run.place_of(t)).map(|p| p.0),
        _ => None,
    }
}

/// Does it change the region as a whole, and no place in it?
fn whole(e: &EditWhat) -> bool { matches!(e, EditWhat::Forbid { .. } | EditWhat::Recipe { .. } | EditWhat::HoldIdea { .. } | EditWhat::IdeaYear { .. } | EditWhat::Law { .. } | EditWhat::Given { .. } | EditWhat::OneCoin { .. }) }

pub(crate) fn page(c: &Ctx) -> El<Act> {
    let edits = c.run.edits();
    let mut top = vec![fill(heading(c.w("page.edits")))];
    top.push(if edits.is_empty() { off(c.w("edits.undo"), tip("edits.undo")) } else { tipped(c.w("edits.undo"), Act::Order(Order::Undo), tip("edits.undo")) });
    let mut out = vec![row(8.0, top)];
    // Did my change do that? The region left alone can be played beside this one.
    let since = edits.iter().filter(|e| !e.off).map(|e| e.day).min();
    if let Some(day) = since {
        out.push(if c.run.standing.compared_since.is_some() {
            toggle(c.w("page.compare"), false, Act::Show(Side::Compare), Some(tip("page.compare")))
        } else {
            tipped(c.w("compare.begin"), Act::Compare(day), tip("compare.begin"))
        });
    }
    if edits.is_empty() {
        out.push(small(c.w("edits.none")));
        return column(8.0, out);
    }
    let line = |n: usize, e: &board::Edit| {
        let place = where_is(c.run, &e.what);
        let ahead = e.day > c.run.standing.day;
        row(8.0, vec![
            El::Link { text: e.day.year().to_string(), kind: ui::LinkKind::Term, act: Act::ChooseDay(Some(e.day)), tip: Some(tip("card.to_year").said(Said::new("a.name").with(Arg::Day(e.day)))) },
            fill(column(1.0, vec![
                El::Text { text: c.say(&said(c.sight, &e.what)), look: if e.off { TextLook::Faint } else { TextLook::Body } },
                if e.off { faint(c.w("edits.is_off")) } else if ahead { faint(c.w("edits.ahead")) } else { El::Nothing },
            ])),
            place.map_or(El::Nothing, |s| mark(c.icon("goto"), 14.0, Act::GoToSpot(s), tip("card.go"))),
            toggle(c.w(if e.off { "edits.on" } else { "edits.off" }), false, Act::Order(Order::Switch { edits: vec![n], off: !e.off }), Some(tip("edits.off"))),
        ])
    };
    let (region, places): (Vec<_>, Vec<_>) = edits.iter().enumerate().rev().partition(|(_, e)| whole(&e.what));
    let mut list = Vec::new();
    if !region.is_empty() {
        list.push(term(c.w("edits.whole"), TextLook::Faint, tip("edits.whole")));
        list.extend(region.into_iter().map(|(n, e)| line(n, e)));
        list.push(El::Rule);
    }
    list.extend(places.into_iter().map(|(n, e)| line(n, e)));
    out.push(fill(scroll("edits", column(8.0, list))));
    column(8.0, out)
}
