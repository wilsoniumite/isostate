//! What one might ask first. In somebody's first game, while no page is open yet, a few questions
//! stand where the panel would be. Each is about this very region, and a click leads to where the
//! answer can be seen: a town's card with why it is there, a map, a page. There is no tutorial
//! (design page 1); these only show that everything answers.
//!
//! They go when one is closed or a page is opened, and do not come back in that evening.

use super::{Ctx, place};
use crate::act::{Act, Side};
use crate::parts::*;
use base::*;
use board::Thing;
use draw::Rect;
use ui::{El, Place, TextLook};

/// The first game somebody has, in its first years.
pub(crate) fn shown(c: &Ctx) -> bool {
    const YEARS: i32 = 6;
    let first = c.st.games.len() <= 1 && c.day() - c.run.game.beginning.first_day() < YEARS * calendar::DAYS_IN_YEAR;
    first && c.run.side.is_none() && c.run.surprise.is_none() && c.st.put("questions") != "closed"
}

/// How large it is and what it holds.
pub(crate) fn card(c: &Ctx, room: Rect) -> Place<Act> {
    let b = c.board();
    let mut towns: Vec<(u32, TownId)> = b.towns_alive().map(|(id, t)| (t.people, id)).collect();
    towns.sort_by_key(|t| (std::cmp::Reverse(t.0), t.1));
    let mut asked: Vec<(String, Act)> = Vec::new();
    let mut ask = |said: Said, act: Act| asked.push((c.say(&said), act));
    if let Some((_, t)) = towns.first() { ask(Said::new("questions.why_here").with(Arg::Town(*t)), Act::GoTo(Thing::Town(*t))); }
    // What most coin goes for, and what it costs from town to town. On the first morning nobody has
    // bought anything yet: then it is what most is laid in of, by its worth, or it is not asked yet.
    let known: Vec<TownId> = towns.iter().map(|t| t.1).filter(|t| t.index() < b.wares.rows()).collect();
    let worth = |g: GoodId| -> (usize, f64, f64) {
        let w = c.facts().find.good_ware[g];
        known.iter().filter_map(|t| { let l = &b.wares[(*t, w)]; let p = l.went_for()?.to_f64(); Some((l.sold.to_f64().0 * p, l.stored.to_f64() * p)) }).fold((0, 0.0, 0.0), |s, v| (s.0 + 1, s.1 + v.0, s.2 + v.1))
    };
    let largest = c.facts().goods.ids().map(|g| (worth(g), g)).filter(|((towns, sold, stored), _)| *towns > 1 && sold + stored > 0.0).max_by(|(a, g), (b, h)| a.1.total_cmp(&b.1).then(a.2.total_cmp(&b.2)).then(h.cmp(g)));
    if let (Some((_, good)), Some(view)) = (largest, views::find("price")) {
        let mut chosen = c.run.plain(view);
        chosen.ware = Some(c.facts().find.good_ware[good]);
        ask(Said::new("questions.price").with(Arg::Good(good)), Act::View(chosen));
    }
    ask(Said::new("questions.go_without"), Act::Put("questions.without".to_string(), String::new()));
    if let Some(view) = views::find("deposits") { ask(Said::new("questions.below"), Act::View(c.run.plain(view))); }
    // The smallest in which people have lived for a year: one that was founded last month has no story yet.
    let old = |t: TownId| c.day() - b.towns[t].founded >= calendar::DAYS_IN_YEAR;
    if let Some((_, t)) = towns.iter().rev().find(|(people, t)| *people > 0 && old(*t)).filter(|_| towns.len() > 2) { ask(Said::new("questions.smallest").with(Arg::Town(*t)), Act::Show(Side::Story(Thing::Town(*t)))); }
    ask(Said::new("questions.what_if"), Act::Put("questions".to_string(), "change".to_string()));

    let changes = c.st.put("questions") == "change";
    let mut kids = vec![row(8.0, vec![fill(term(c.w("questions"), TextLook::Heading, tip("questions"))), mark(c.icon("close"), 16.0, Act::Put("questions".to_string(), "closed".to_string()), tip("close"))])];
    kids.extend(asked.into_iter().map(|(text, act)| row(0.0, vec![fill(El::Button { text, icon: None, on: false, off: false, act, tip: None })])));
    // Nobody would guess that changes are made on the card of what they change.
    if changes { kids.push(small(c.w("questions.change"))); }
    let k = c.st.settings.text.max(1.0);
    let high = (58.0 + kids.len() as f32 * 37.0 + if changes { 50.0 } else { 0.0 }) * k;
    place(Rect { h: high.min(room.h), w: (room.w * 0.86).min(400.0 * k), ..room }, panel(column(7.0, kids)))
}

/// The keys one needs first, by what they are set to now, for the page on which one waits.
pub(crate) fn ways_about(st: &super::State) -> El<Act> {
    let key = |what: &str| st.settings.keys.get(what).map_or_else(String::new, |k| super::settings::named(st, k));
    let line = |keys: String, word: &str| row(8.0, vec![wide(150.0, body(keys)), fill(small(st.w(word)))]);
    column(3.0, vec![
        heading(st.w("ways_about")),
        line([key("north"), key("west"), key("south"), key("east")].join(" "), "ways_about.move"),
        line(st.w("ways_about.wheel"), "ways_about.zoom"),
        line(st.w("ways_about.right"), "ways_about.turn"),
        line(key("play"), "ways_about.play"),
        line(st.w("ways_about.rest"), "ways_about.ask"),
        line(st.w("ways_about.click"), "ways_about.choose"),
        line(st.w(if cfg!(target_os = "macos") { "ways_about.cmd_click" } else { "ways_about.ctrl_click" }), "ways_about.change"),
    ])
}
