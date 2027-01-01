//! The maps, at the right edge. One click is always enough, and the finer choices wait
//! behind it: each view that is on shows its key in the column, and the key narrows it.
//!
//! "there's a lot of options there, but it seems really hard to use" (Stella, 20 Dec 2026).

use super::{Ctx, pictured, place};
use crate::act::{Act, Side};
use crate::doing::safe;
use crate::inks;
use crate::parts::*;
use crate::running::{Beside, Running};
use base::*;
use board::Thing;
use draw::Rect;
use game::Order;
use record::Figure;
use std::path::{Path, PathBuf};
use ui::{El, Place, TextLook, Words};
use views::{Asked, Chosen, Drawn, Fold, KeyCard, Needs, Range, ViewId};

/// An ink of which red, green and blue are all above this cannot be told from the paper beside it.
const PALE: f32 = 0.6;

pub(crate) fn column_of_maps(c: &Ctx) -> El<Act> {
    let run = c.run;
    let mut out = vec![row(6.0, vec![
        fill(term(c.w("maps"), TextLook::Heading, tip("maps"))),
        toggle(c.w("area"), matches!(run.placing, Some(crate::tool::Placing::Area { .. })), if run.area.is_some() && run.side != Some(Side::Area) { Act::Show(Side::Area) } else { Act::DrawArea }, Some(tip("area.draw"))),
        toggle(c.w("maps.cut"), run.cut.is_some(), Act::Slice(run.cut.is_none()), Some(tip("maps.cut"))),
        mark(c.icon("hide"), 16.0, Act::HideAll(true), tip("maps.hide")),
    ])];
    if run.cut.is_some() { out.push(cut(c)); }
    if !run.views.is_empty() {
        out.extend(run.keys.iter().enumerate().map(|(n, k)| key(c, n, k, true)));
        out.push(with_all(c));
        out.push(El::Rule);
    }
    out.push(El::Input { id: id("maps.find"), text: c.st.typed("maps.find").to_string(), hint: c.w("maps.find"), act: |t| Act::Typed("maps.find".to_string(), t) });
    let sought = c.st.typed("maps.find").trim().to_lowercase();
    if sought.is_empty() {
        out.push(of_the_good(c));
        out.push(sets(c));
        for f in Fold::ALL.into_iter().filter(|f| *f != Fold::Good) {
            let list: Vec<El<Act>> = in_fold(f).map(|v| line(c, v)).collect();
            if list.is_empty() { continue; }
            let word = f.name();
            out.push(fold(&word.0, term(c.w(&word.0), TextLook::Body, tip(word.clone())), matches!(f, Fold::Land | Fold::People), column(0.0, list)));
        }
    } else {
        let hit = |v: ViewId| c.w(&v.view().name().0).to_lowercase().contains(&sought) || c.w(&v.view().question().0).to_lowercase().contains(&sought);
        let found: Vec<El<Act>> = all().filter(|v| hit(*v)).map(|v| line(c, v)).collect();
        // A good typed here turns the maps to it.
        let goods: Vec<El<Act>> = super::find::goods(c, &sought).into_iter().take(5).map(|g| tipped(c.thing(Thing::Good(g)), Act::ChooseGood(g), super::tips::good(c, g))).collect();
        if found.is_empty() && goods.is_empty() { out.push(small(c.w("find.nothing"))); }
        out.extend(found);
        out.extend(goods);
    }
    scroll("maps", column(6.0, out))
}

fn all() -> impl Iterator<Item = ViewId> { (0..views::views().len()).map(|n| ViewId(n as u16)) }
fn in_fold(fold: Fold) -> impl Iterator<Item = ViewId> { all().filter(move |v| v.view().fold == fold) }

/// A view in the list: a click lays it on, a second takes it off. A ring stands before those
/// of which only one can lie over the land at a time.
fn line(c: &Ctx, v: ViewId) -> El<Act> {
    let view = v.view();
    let about = tip(view.name()).says(Said::new(view.question()));
    let on = c.run.views.iter().position(|x| x.view == v);
    // What it asks to be told first.
    let lacks = match view.needs {
        Needs::Good | Needs::GoodAndTown if c.run.choice.good.is_none() => Some("maps.needs.good"),
        Needs::Idea if c.run.choice.idea.is_none() => Some("maps.needs.idea"),
        _ => None,
    };
    let one = !matches!(view.drawn, Drawn::Flows | Drawn::Arcs | Drawn::Discs | Drawn::Squares);
    let icon = c.icon(&view.name().0);
    let check = |on: bool, off: bool, act: Act, tip: ui::Tip| {
        let el = El::Check { text: c.w(&view.name().0), on, one, off, act, tip: Some(tip) };
        if c.st.icons.is_drawn(icon) { row(4.0, vec![pictured::plain(icon, 19.0), fill(el)]) } else { el }
    };
    match (on, lacks) {
        (Some(n), _) => check(true, false, Act::Unview(n), about),
        (None, Some(why)) => check(false, true, Act::Nothing, about.says(Said::new(why))),
        (None, None) => check(false, false, Act::View(c.run.plain(v)), about),
    }
}

/// "You want to know which cities produce that good. You want to see the trade flows. You
/// want to see how much does it cost." (Stella, 20 Dec 2026). These three stand first.
fn of_the_good(c: &Ctx) -> El<Act> {
    let good = c.run.choice.good;
    let name = match good {
        Some(g) => tipped(c.thing(Thing::Good(g)), Act::Choose(Thing::Good(g)), super::tips::good(c, g)),
        None => El::Button { text: c.w("maps.pick_good"), icon: None, on: false, off: false, act: Act::Open(crate::Page::Goods), tip: Some(tip("maps.pick_good")) },
    };
    let list: Vec<ViewId> = in_fold(Fold::Good).collect();
    let (first, more) = list.split_at(list.len().min(3));
    column(2.0, vec![
        row(8.0, vec![fill(term(c.w("view.fold.good"), TextLook::Body, tip("view.fold.good"))), name]),
        column(0.0, first.iter().map(|v| line(c, *v)).collect()),
        fold("maps.good.more", small(c.w("maps.more")), false, column(0.0, more.iter().map(|v| line(c, *v)).collect())),
    ])
}

fn sets(c: &Ctx) -> El<Act> {
    let come = views::sets(c.sight);
    let n = come.len();
    let mut list: Vec<El<Act>> = come.iter().enumerate().map(|(i, s)| tipped(c.w(&s.name.0), Act::ViewSet(i), tip(s.name.clone()))).collect();
    list.extend(c.st.kept.sets.iter().enumerate().map(|(i, s)| row(4.0, vec![fill(button(s.name.0.to_string(), Act::ViewSet(n + i))), mark(c.icon("delete"), 14.0, Act::DeleteSet(i), tip("maps.set.delete"))])));
    fold("maps.sets", term(c.w("maps.sets"), TextLook::Body, tip("maps.sets")), false, column(3.0, list))
}

// ---------------------------------------------------------------- keys

/// The keys alone, while everything else is hidden.
pub(crate) fn keys_only(c: &Ctx) -> El<Act> { column(8.0, c.run.keys.iter().enumerate().map(|(n, k)| key(c, n, k, false)).collect()) }

/// Name, unit, year, scale with round figures at its ends; and with `whole`, everything
/// that narrows it.
fn key(c: &Ctx, n: usize, k: &KeyCard, whole: bool) -> El<Act> {
    let Some(chosen) = c.run.views.get(n) else { return El::Nothing };
    let view = k.view.view();
    let num = |v: f32| c.st.words.short(f64::from(v), k.unit);
    // Lines and discs often count something else than the colours do.
    let sized = |v: f32| c.st.words.short(f64::from(v), k.sizes);
    let mut about = tip(view.name()).says(Said::new(view.question()));
    if let Some((_, said)) = &k.middle { about = about.says(said.clone()); }
    let when = match k.since {
        Some(since) => c.say(&Said::new("maps.since").with(Arg::Year(since.year())).with(Arg::Year(k.day.year()))),
        None => k.day.year().to_string(),
    };
    // Two histories are laid beside one another on the last day that both have come to.
    let of_two = chosen.against || view.key == "other" || c.run.beside == Some(Beside::History);
    let when = if of_two && c.day() - k.day > 31 { term(when, TextLook::Faint, tip("compare.behind")) } else { faint(when) };
    let what = narrowed(c, chosen);
    let mut out = vec![row(6.0, vec![
        fill(term(c.w(&view.name().0), TextLook::Body, about)),
        when,
        if whole { mark(c.icon("close"), 14.0, Act::Unview(n), tip("maps.take_off")) } else { El::Nothing },
    ])];
    if let Some(what) = what { out.push(small(what)); }
    if let Some(why) = &k.empty_because { out.push(El::Text { text: c.say(why), look: TextLook::Faint }); return column(3.0, out); }
    if !k.bar.is_empty() {
        out.push(El::Bar { parts: k.bar.iter().map(|ink| (1.0 / k.bar.len() as f32, *ink, None)).collect(), high: 10.0 });
        if let Some((lo, hi)) = k.ends {
            let mut ends = vec![faint(num(lo)), spring()];
            if let Some((m, _)) = &k.middle { ends.push(faint(num(*m))); ends.push(spring()); }
            ends.push(faint(num(hi)));
            out.push(row(4.0, ends));
        }
    }
    if !k.kinds.is_empty() {
        let kinds = k.kinds.iter().map(|(said, ink)| {
            let text = c.say(said);
            // Ice is as pale as the paper of the key: it has an edge on either side.
            let edge = if ink[..3].iter().all(|x| *x > PALE) { 0.1 } else { 0.0 };
            let parts = [(edge, inks::grey()), (1.0 - 2.0 * edge, *ink), (edge, inks::grey())].into_iter().filter(|p| p.0 > 0.0).map(|(part, ink)| (part, ink, None)).collect();
            (format!("{text}---"), row(4.0, vec![wide(12.0, El::Bar { parts, high: 10.0 }), small(text)]))
        });
        out.push(flowing(8.0, 38, kinds.collect()));
    }
    // As large as on the land, which does not grow with the letters, and a square where the land has squares.
    let on_land = |points: f32| points / c.st.settings.text.max(1.0);
    for (points, stands) in &k.widths { out.push(row(8.0, vec![wide(44.0, El::Bar { parts: vec![(1.0, inks::grey(), None)], high: on_land(points.max(1.0)) }), faint(sized(*stands))])); }
    if !k.discs.is_empty() {
        let mark = |across: f32| if view.drawn == Drawn::Squares { wide(across, El::Bar { parts: vec![(1.0, inks::grey(), None)], high: across }) } else { El::Icon { icon: c.icon("disc"), size: across, tip: None, act: None } };
        let discs = k.discs.iter().map(|(across, stands)| row(4.0, vec![mark(on_land(*across)), faint(sized(*stands))]));
        out.push(row(8.0, discs.collect()));
    }
    if let Some(s) = k.shown.filter(|s| *s < 0.995) { out.push(faint(c.say(&Said::new("maps.shown").with(Arg::Number(f64::from(s), Unit::Share))))); }
    if !whole { return column(3.0, out); }

    if !k.movers.is_empty() {
        let movers = k.movers.iter().map(|(t, by)| pair(place_link(c, *t), El::Text { text: c.st.words.change(f64::from(*by), k.unit), look: if *by >= 0.0 { TextLook::Good } else { TextLook::Bad } }));
        out.push(column(2.0, movers.collect()));
    }
    // By what it is large stands in the open: it says what the map is about, as the legend does.
    if !view.counts().is_empty() {
        let to = |n: views::Count| Act::Swap(Box::new(chosen.clone()), Box::new(Chosen { count: n, ..chosen.clone() }));
        let ways = view.counts().iter().map(|(n, w)| (c.w(w), to(*n), chosen.count == *n)).collect();
        out.push(row(6.0, vec![term(c.w("maps.count"), TextLook::Faint, tip("maps.count")), choices(&format!("count.{}", view.key), ways)]));
    }
    out.push(fold(&format!("key.{n}.{}", view.key), faint(c.w("maps.finer")), false, finer(c, chosen, k)));
    column(3.0, out)
}

pub(crate) fn place_link(c: &Ctx, t: Thing) -> El<Act> {
    let about = match t { Thing::Town(x) => super::tips::town(c, x), _ => crate::naming::arg_of(t).map_or_else(|| tip("name.unknown"), |a| tip(super::frame::kind_word(t)).title(a)) };
    El::Link { text: c.thing(t), kind: ui::LinkKind::Place, act: Act::GoTo(t), tip: Some(about) }
}

/// "Coal · Blackford's trade".
fn narrowed(c: &Ctx, v: &Chosen) -> Option<String> {
    let parts: Vec<String> = [
        v.ware.map(|w| c.arg(Arg::Ware(w))),
        v.idea.map(|i| c.thing(Thing::Idea(i))),
        v.town.map(|t| c.thing(Thing::Town(t))),
        v.way_kind.map(|k| c.thing(Thing::WayKind(k))),
        v.lives_on.map(|l| c.w(crate::naming::lives_on(l))),
    ]
    .into_iter()
    .flatten()
    .collect();
    (!parts.is_empty()).then(|| parts.join(" · "))
}

/// Everything that can be changed about a view that is on. Each choice puts the view back
/// with one thing in it changed.
fn finer(c: &Ctx, v: &Chosen, k: &KeyCard) -> El<Act> {
    let view = v.view.view();
    let with = |new: Chosen| Act::Swap(Box::new(v.clone()), Box::new(new));
    let mut out = Vec::new();
    if k.by_years {
        out.push(faint(c.w("maps.range")));
        out.push(choices(&format!("range.{}", view.key), [(Range::ThisYear, "maps.range.year"), (Range::ThirtyYears, "maps.range.thirty"), (Range::WholeGame, "maps.range.game")]
            .into_iter()
            .map(|(r, w)| (c.w(w), with(Chosen { range: r, ..v.clone() }), v.range == r))
            .collect()));
    }
    if view.measure.is_some() {
        out.push(term(c.w("maps.trend"), TextLook::Faint, tip("maps.trend")));
        let mut spans: Vec<(String, Act, bool)> = [(None, "maps.trend.off"), (Some(5), "maps.trend.5"), (Some(10), "maps.trend.10"), (Some(30), "maps.trend.30")]
            .into_iter()
            .map(|(t, w)| (c.w(w), with(Chosen { trend: t, since: None, ..v.clone() }), v.trend == t && v.since.is_none()))
            .collect();
        if let Some(d) = c.run.choice.day { spans.push((c.say(&Said::new("maps.trend.since").with(Arg::Year(d.year()))), with(Chosen { since: Some(d), trend: None, ..v.clone() }), v.since == Some(d))); }
        out.push(choices(&format!("trend.{}", view.key), spans));
    }
    let mut switches = Vec::new();
    if let Some(ratio) = k.ratio { switches.push(toggle(c.w("maps.ratio"), ratio, with(Chosen { ratio: Some(!ratio), ..v.clone() }), Some(tip("maps.ratio")))); }
    if view.drawn == Drawn::Ground { switches.push(toggle(c.w("maps.lines"), v.lines, with(Chosen { lines: !v.lines, ..v.clone() }), Some(tip("maps.lines")))); }
    if view.fold == Fold::Ground { switches.push(toggle(c.w("maps.unknown_too"), v.unknown_too, with(Chosen { unknown_too: !v.unknown_too, ..v.clone() }), Some(tip("maps.unknown_too")))); }
    if c.other().is_some() && view.measure.is_some() { switches.push(toggle(c.w("maps.against"), v.against, with(Chosen { against: !v.against, ..v.clone() }), Some(tip("maps.against")))); }
    if !switches.is_empty() { out.push(lines_of(5.0, 2, switches)); }

    // Narrowed to one good, one town's trade, one kind of way, one group of people.
    let asks = |n: Needs| view.needs == n || view.may.contains(&n) || (view.needs == Needs::GoodAndTown && matches!(n, Needs::Good | Needs::Town));
    let mut to = Vec::new();
    if asks(Needs::Good) && let Some(g) = c.run.choice.good {
        let ware = c.facts().find.good_ware[g];
        let on = v.ware == Some(ware);
        to.push(toggle(c.thing(Thing::Good(g)), on, with(Chosen { ware: if on && view.needs == Needs::Nothing { None } else { Some(ware) }, ..v.clone() }), None));
    }
    if asks(Needs::Town) && let Some(t) = c.town() {
        let on = v.town == Some(t);
        to.push(toggle(c.thing(Thing::Town(t)), on, with(Chosen { town: if on { None } else { Some(t) }, ..v.clone() }), None));
    }
    if asks(Needs::WayKind) {
        to.extend(crate::tool::buildable(c.facts()).filter(|k| c.sight.ways.links.iter().any(|(_, l)| l.kind == *k && l.closed.is_none())).map(|k| {
            let on = v.way_kind == Some(k);
            toggle(c.thing(Thing::WayKind(k)), on, with(Chosen { way_kind: if on { None } else { Some(k) }, ..v.clone() }), None)
        }));
    }
    if asks(Needs::GroupOfPeople) {
        to.extend(crate::naming::LIVINGS.into_iter().map(|l| toggle(c.w(crate::naming::lives_on(l)), v.lives_on == Some(l), with(Chosen { lives_on: Some(l), ..v.clone() }), None)));
    }
    if !to.is_empty() {
        out.push(faint(c.w("maps.narrow")));
        out.push(lines_of(5.0, 2, to));
    }
    column(5.0, out)
}

/// What can be done with all the views that are on: kept, compared, kept as a sheet.
fn with_all(c: &Ctx) -> El<Act> {
    let run = c.run;
    let name = c.st.typed("set.name").to_string();
    let mut beside = vec![(c.w("maps.beside.none"), Act::Compare2(None), run.beside.is_none())];
    // Looking back, the present lies beside it. Otherwise a day that was picked, or a year so long ago
    // that much has changed, or the first one there is.
    let first = c.record.first();
    let there = |d: &Day| first.is_some_and(|f| *d > f) && (*d - run.day()).abs() > 31;
    let ago = |years: i32| run.standing.day - years * calendar::DAYS_IN_YEAR;
    let mut days: Vec<Day> = Vec::new();
    if run.standing.looking_at.is_some() { days.extend(c.record.last()); }
    days.extend(run.choice.day.or([30, 10, 3].map(ago).into_iter().find(|d| there(d))).or(first.map(|f| f + 1)));
    if let Some(Beside::Year(d)) = run.beside { days.insert(0, d); }
    days.retain(|d| there(d));
    days.dedup();
    for d in days.into_iter().take(2) { beside.push((c.month(d), Act::Compare2(Some(d)), run.beside == Some(Beside::Year(d)))); }
    // The good that was chosen before this one.
    let last_good = run.before.iter().rev().filter_map(|b| b.1.good).find(|g| Some(*g) != run.choice.good);
    if let Some(g) = last_good { beside.push((c.thing(Thing::Good(g)), Act::BesideGood(g), run.beside == Some(Beside::Good(g)))); }
    if c.other().is_some() { beside.push((c.w("maps.beside.history"), Act::BesideHistory, run.beside == Some(Beside::History))); }
    let keep = if name.trim().is_empty() { off(c.w("maps.set.keep"), tip("maps.set.keep")) } else { tipped(c.w("maps.set.keep"), Act::KeepSet(name.trim().to_string()), tip("maps.set.keep")) };
    column(5.0, vec![
        // With nothing that could stand beside it there is no question.
        if beside.len() > 1 { row(6.0, vec![term(c.w("maps.beside"), TextLook::Faint, tip("maps.beside")), fill(choices("maps.beside", beside))]) } else { El::Nothing },
        fold("maps.with_all", faint(c.w("maps.with_all")), false, column(5.0, vec![
            row(6.0, vec![fill(El::Input { id: id("set.name"), text: name, hint: c.w("maps.set.name"), act: |t| Act::Typed("set.name".to_string(), t) }), keep]),
            row(6.0, vec![tipped(c.w("maps.sheet"), Act::PictureSheet, tip("maps.sheet")), tipped(c.w("maps.picture"), Act::Picture, tip("maps.picture"))]),
        ])),
    ])
}

/// The switches of the cut through the ground, and how many times too deep it is drawn.
fn cut(c: &Ctx) -> El<Act> {
    let Some(cut) = &c.run.cut else { return El::Nothing };
    let times = [0.0f32, 1.0, 5.0].map(|t| (if t == 0.0 { c.w("maps.cut.fitted") } else { c.say(&Said::new("maps.cut.times").with(Arg::Number(f64::from(t), Unit::Count))) }, Act::Put("cut.times".to_string(), t.to_string()), (cut.times - t).abs() < 0.01));
    column(4.0, vec![
        term(c.w("maps.cut.under"), TextLook::Small, tip("maps.cut.under")),
        row(6.0, vec![
            choices("cut.times", times.to_vec()),
            toggle(c.w("maps.unknown_too"), cut.unknown_too, Act::Put("cut.unknown".to_string(), if cut.unknown_too { "no" } else { "yes" }.to_string()), Some(tip("maps.unknown_too"))),
        ]),
        if cut.face.is_none() { faint(c.w("maps.cut.coming")) } else { El::Nothing },
        El::Rule,
    ])
}

// ---------------------------------------------------------------- under the pointer

/// The ground under the pointer, while it lies on the map.
fn pointed(c: &Ctx) -> Option<Spot> {
    if c.st.over || !c.st.mouse.there { return None; }
    let g = crate::camera::ground(&c.run.camera.now, c.st.share(c.st.mouse.at))?;
    let at = Spot::from_m(g[0], g[1]);
    c.sight.land.tract_at(at).map(|_| at)
}

/// Is the pointer beyond the line between two maps, and what lies there?
fn beyond(c: &Ctx) -> Option<Beside> { c.run.beside.filter(|_| c.st.share(c.st.mouse.at)[0] > c.run.parted) }

/// The views as they lie under the pointer: beyond the line they may be about another good.
fn views_there(c: &Ctx) -> Vec<Chosen> {
    let other = match beyond(c) { Some(Beside::Good(g)) => Some(c.facts().find.good_ware[g]), _ => None };
    c.run.views.iter().map(|v| Chosen { ware: other.filter(|_| v.ware.is_some()).or(v.ware), ..v.clone() }).collect()
}

/// What is asked of the map under the pointer: of the day and the history that lie there.
fn asked<'b>(c: &'b Ctx, chosen: &'b Chosen) -> Asked<'b> {
    let metres_a_point = c.run.laid_by;
    match (beyond(c), c.other()) {
        (Some(Beside::Year(day)), other) => return Asked { chosen, sight: c.run.sight_beyond().unwrap_or(c.sight), record: c.record, other: other.map(|o| (&*o.sight, &*o.record)), day, metres_a_point },
        (Some(Beside::History), Some(o)) => return Asked { chosen, sight: &o.sight, record: &o.record, other: Some((c.sight, c.record)), day: c.day().min(o.sight.day), metres_a_point },
        _ => {}
    }
    Asked { chosen, sight: c.sight, record: c.record, other: c.other().map(|o| (&*o.sight, &*o.record)), day: c.day(), metres_a_point }
}

/// "Coal £0.41 · 12 km to market", for every view that is on.
pub(crate) fn pointer(c: &Ctx) -> Option<Place<Act>> {
    if c.run.views.is_empty() || c.run.camera.follow.is_some() { return None; }
    // A view may have to be worked out over all the land for this, so it is asked once for
    // each place where the pointer comes to rest, and not on the way there.
    if c.st.clock - c.st.mouse.still < 0.06 || c.run.camera.now != c.run.camera.to { return None; }
    let at = pointed(c)?;
    let views = views_there(c);
    let side = beyond(c).map_or(0, |b| key_of(&format!("{b:?}")).0);
    let asked_at = views.iter().fold(key_of("pointed").and(side).and(at.x as u32 as u64).and(at.y as u32 as u64).and(c.run.laid_by.to_bits()), |k, v| k.and(key_of(&format!("{v:?}")).0)).0;
    let says = c.run.worked.pointed.get(c.number, asked_at, || views.iter().filter_map(|v| views::says(&asked(c, v), at)).map(|s| c.say(&s)).collect());
    if says.is_empty() { return None; }
    let k = c.st.settings.text.max(1.0);
    let long = says.iter().map(|s| c.st.ruler.wide(s, TextLook::Small)).fold(0.0, f32::max);
    // The ruler adds up single letters, and of a long sentence it is some points short: a box as narrow as that breaks the sentence in two.
    let (w, h) = ((long * 1.03 + 13.0) * k, (says.len() as f32 * 17.0 + 10.0) * k);
    let [x, y] = c.st.mouse.at;
    let rect = Rect { x: (x + 18.0).min(c.st.size[0] - w - 4.0), y: (y + 16.0).min(c.st.size[1] - h - 4.0), w, h };
    Some(place(rect, El::Panel { pad: 5.0, kid: Box::new(column(1.0, says.iter().map(|s| small(s.clone())).collect())) }))
}

/// The past of the place under the pointer, once it lies still, for the graph.
pub(crate) fn past_under_pointer(c: &Ctx) -> Option<(String, Figure)> {
    if c.st.clock - c.st.mouse.still < 0.35 { return None; }
    // The line would be of this history, in which another town may have that number.
    if beyond(c) == Some(Beside::History) { return None; }
    let at = pointed(c)?;
    let views = views_there(c);
    let (figure, _) = views::under(&asked(c, views.first()?), at)?;
    let name = match figure.at { record::At::Town(t) | record::At::TownWare(t, _) => c.thing(Thing::Town(t)), _ => c.w("graph.here") };
    Some((name, figure))
}

// ---------------------------------------------------------------- the same view in many years

/// Twelve pictures of one view, a few decades apart, taken one after another as the years
/// are fetched. They are kept as pictures with a page that shows them side by side.
pub(crate) struct Sheets {
    folder: PathBuf,
    name: String,
    days: Vec<Day>,
    taken: Vec<(i32, String)>,
    waited: u32,
    back_to: Option<Day>,
    /// The views as the player had them. For the sheet all of them take the scale of the
    /// whole game, or one year could not be laid beside another.
    views: Vec<Chosen>,
}

const PICTURES: usize = 12;

impl Sheets {
    pub fn begin(run: &mut Running, folder: &Path) -> Option<Sheets> {
        let (first, last) = (run.read.as_ref()?.record.first()?, run.standing.day);
        let years = (last - first) / calendar::DAYS_IN_YEAR;
        let n = PICTURES.min(years.max(1) as usize);
        let days = (0..n).map(|i| first + (years * (i as i32 + 1) / n as i32) * calendar::DAYS_IN_YEAR).collect();
        let name = safe(&format!("{} {}-{}", run.game.name, first.year(), last.year()));
        if run.playing() { run.order(Order::Pause); }
        let views = run.views.clone();
        for v in &mut run.views { v.range = Range::WholeGame; }
        Some(Sheets { folder: folder.join("pictures").join(&name), name, days, taken: Vec::new(), waited: 0, back_to: run.standing.looking_at, views })
    }

    fn page(&self, about: &str) -> String {
        let boxes: String = self.taken.iter().map(|(year, file)| format!("<figure><img src=\"{file}\"><figcaption>{year}</figcaption></figure>")).collect();
        let clean = |s: &str| s.replace('&', "&amp;").replace('<', "&lt;");
        format!(
            "<!doctype html><meta charset=\"utf-8\"><title>{0}</title><style>body{{background:#fbf7eb;color:#3e362b;font:16px sans-serif;margin:24px}}div{{display:grid;grid-template-columns:repeat(4,1fr);gap:12px}}figure{{margin:0}}img{{width:100%;border-radius:6px}}</style><h1>{0}</h1><p>{1}</p><div>{boxes}</div>",
            clean(&self.name),
            clean(about)
        )
    }
}

/// Takes the next picture once its year is on show. True while there are more to come.
pub(crate) fn next_of_sheet(sheet: &mut Option<Sheets>, run: &mut Running, words: &Words, shoot: &mut dyn FnMut(&Running, u32, u32) -> Vec<u8>) -> bool {
    let Some(s) = sheet else { return false };
    let Some(day) = s.days.get(s.taken.len()).copied() else {
        let about = run.views.iter().map(|v| words.get(&v.view.view().name().0).to_string()).collect::<Vec<_>>().join(" · ");
        let _ = std::fs::write(s.folder.join("sheet.html"), s.page(&about));
        run.look_at(s.back_to);
        run.views = std::mem::take(&mut s.views);
        *sheet = None;
        return true;
    };
    run.look_at(Some(day).filter(|d| *d < run.standing.day));
    // The land of that year has to stand, and the view to lie over it. A year that does not
    // come is passed over after a while.
    let there = (run.day() - day).abs() <= calendar::DAYS_IN_YEAR && run.stage.waiting() == 0;
    s.waited += 1;
    if (!there || s.waited < 20) && s.waited < 900 { return true; }
    let file = format!("{}.png", day.year());
    let _ = std::fs::create_dir_all(&s.folder);
    let _ = std::fs::write(s.folder.join(&file), shoot(run, 640, 400));
    s.taken.push((day.year(), file));
    s.waited = 0;
    true
}
