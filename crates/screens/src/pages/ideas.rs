//! What is known, and what does the next thing wait for? The ideas as a tree, "flowing from
//! top to bottom, so that you can see clearly sort of precursors" (Stella, 20 Dec 2026),
//! and the same ideas as lines over time.
//!
//! Two hundred boxes do not fit a screen (design page 18, "Open"). So the tree opens on what
//! matters now: what came lately, what is within reach, and what waits, each with what it
//! grew from. Every branch can be opened whole.

use super::{Ctx, cards, tips};
use crate::act::Act;
use crate::doing::year_of;
use crate::inks;
use crate::parts::*;
use base::*;
use board::{EditWhat, Thing};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use ui::{El, TextLook, Tree, TreeBox};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum State {
    Known,
    /// Nothing is missing: it can come any day.
    Near,
    WaitsFor(Thing),
    /// Nobody in the world had it before this year.
    Early(i32),
    Held,
}

/// How an idea stands in the region.
pub(crate) struct Stand {
    pub state: State,
    /// The earliest year, with the player's own changes.
    pub year: i32,
    /// The days on which towns learnt it, the first town first, and how many towns there are. A post is none and is not counted here, as on the page of towns; where there is no town
    /// yet, the posts are.
    pub learnt: Vec<Day>,
    pub towns: usize,
    /// Of the chosen town: how well it does it, 0 where it is unknown.
    pub here: f32,
}

pub(crate) fn stands(c: &Ctx) -> Arc<Vec<Stand>> {
    let town = c.town();
    c.run.worked.ideas.get(c.number, town.map_or(0, |t| u64::from(t.0) + 1), || work_out(c, town))
}

fn work_out(c: &Ctx, town: Option<TownId>) -> Vec<Stand> {
    let (b, f) = (c.board(), c.facts());
    let towns: Vec<TownId> = b.towns_alive().map(|t| t.0).filter(|t| t.index() < b.known.rows()).collect();
    // What the player has moved or held back stands in the list of edits.
    let mut years: BTreeMap<IdeaId, i32> = BTreeMap::new();
    let mut held: BTreeSet<IdeaId> = BTreeSet::new();
    for e in c.run.edits().iter().filter(|e| !e.off && e.day <= c.day()) {
        match e.what {
            EditWhat::IdeaYear { idea, year } => { years.insert(idea, year); }
            EditWhat::HoldIdea { idea, hold } => { if hold { held.insert(idea); } else { held.remove(&idea); } }
            _ => {}
        }
    }
    let counted: Vec<TownId> = towns.iter().copied().filter(|t| b.towns[*t].is_town()).collect();
    let counted = if counted.is_empty() { &towns } else { &counted };
    // Known is what anybody knows, in a post as well.
    let known: Vec<bool> = f.ideas.ids().map(|i| towns.iter().any(|t| b.known[(*t, i)].skill > 0.0)).collect();
    let in_use = |g: GoodId| {
        let ware = f.find.good_ware[g];
        towns.iter().any(|t| { let w = &b.wares[(*t, ware)]; w.made.is_some() || w.used.is_some() })
    };
    f.ideas
        .iter()
        .map(|(id, i)| {
            let mut learnt: Vec<Day> = counted.iter().map(|t| &b.known[(*t, id)]).filter(|k| k.skill > 0.0).map(|k| k.since).collect();
            learnt.sort_unstable();
            let year = years.get(&id).copied().unwrap_or(i.year);
            let state = if known[id.index()] {
                State::Known
            } else if held.contains(&id) {
                State::Held
            } else if year > c.day().year() {
                State::Early(year)
            } else if let Some(a) = i.after.iter().find(|a| !known[a.index()]) {
                State::WaitsFor(Thing::Idea(*a))
            } else if let Some(one_of) = i.in_use.iter().find(|one_of| !one_of.iter().any(|g| in_use(*g))) {
                one_of.first().map_or(State::Near, |g| State::WaitsFor(Thing::Good(*g)))
            } else {
                State::Near
            };
            let here = town.filter(|t| t.index() < b.known.rows()).map_or(0.0, |t| b.known[(t, id)].skill);
            Stand { state, year, learnt, towns: counted.len(), here }
        })
        .collect()
}

/// The same in the few letters that a box of the tree has room for.
fn in_a_box(c: &Ctx, s: &Stand) -> String {
    let (n, all) = (Arg::Number(s.learnt.len() as f64, Unit::Count), Arg::Number(s.towns as f64, Unit::Count));
    match s.state {
        State::Known if c.town().is_some() && s.here > 0.0 => c.say(&Said::new("idea.box.here").with(Arg::Number(f64::from(s.here), Unit::Share))),
        State::Known if s.learnt.len() >= s.towns => c.w("idea.box.everywhere"),
        State::Known => c.say(&Said::new("idea.box.towns").with(n).with(all)),
        _ => standing(c, s),
    }
}

/// "Known in 12 of 40 towns", "Within reach", "Waits for good glass", "Not before 1829".
fn standing(c: &Ctx, s: &Stand) -> String {
    let said = match s.state {
        State::Known if c.town().is_some() && s.here > 0.0 => Said::new("idea.known_here").with(Arg::Number(f64::from(s.here), Unit::Share)),
        State::Known => Said::new("known_in").with(Arg::Number(s.learnt.len() as f64, Unit::Count)).with(Arg::Number(s.towns as f64, Unit::Count)),
        State::Near => Said::new("idea.near"),
        State::WaitsFor(t) => match crate::naming::arg_of(t) { Some(a) => Said::new("idea.waits").with(a), None => Said::new("idea.near") },
        State::Early(y) => Said::new("idea.early").with(Arg::Year(y)),
        State::Held => Said::new("idea.held"),
    };
    c.say(&said)
}

pub(crate) fn page(c: &Ctx) -> El<Act> {
    let f = c.facts();
    let stands = stands(c);
    let branch = c.st.put("ideas.branch").to_string();
    let lines = c.st.put("ideas.as") == "lines";
    let mut branches: Vec<String> = f.ideas.rows().iter().map(|i| i.branch.clone()).collect();
    branches.sort();
    branches.dedup();
    let mut chips = vec![(c.w("ideas.now"), Act::Put("ideas.branch".to_string(), String::new()), branch.is_empty())];
    chips.extend(branches.iter().map(|b| (c.names.key("branch", b), Act::Put("ideas.branch".to_string(), b.clone()), *b == branch)));
    // What only other towns know is not known in this one.
    let known = stands.iter().filter(|s| s.state == State::Known && (c.town().is_none() || s.here > 0.0)).count();
    let near = stands.iter().filter(|s| s.state == State::Near).count();
    let head = match c.town() { Some(t) => c.say(&Said::new("ideas.of_town").with(Arg::Town(t))), None => c.w("ideas.of_region") };
    let shown = shown(c, &stands, &branch);
    column(8.0, vec![
        row(8.0, vec![
            fill(heading(head)),
            choices("ideas.as", vec![(c.w("ideas.tree"), Act::Put("ideas.as".to_string(), String::new()), !lines), (c.w("ideas.lines"), Act::Put("ideas.as".to_string(), "lines".to_string()), lines)]),
        ]),
        row(10.0, vec![
            spoken(c.say(&Said::new("ideas.known").with(Arg::Number(known as f64, Unit::Count))), TextLook::Small, tip("ideas.known")),
            spoken(c.say(&Said::new("ideas.near").with(Arg::Number(near as f64, Unit::Count))), TextLook::Small, tip("ideas.near")),
            spring(),
            choices("ideas.branch", chips),
        ]),
        if shown.is_empty() { small(c.w("ideas.none")) } else { El::Nothing },
        fill(if lines { scroll("ideas.lines", over_time(c, &stands, &shown)) } else { tree(c, &stands, &shown, &branch) }),
    ])
}

/// So many boxes make a page.
const ENOUGH: usize = 16;

/// Which ideas are on the page: a branch with what it grew from, or what matters now.
fn shown(c: &Ctx, stands: &[Stand], branch: &str) -> Vec<IdeaId> {
    let f = c.facts();
    let now = c.day().year();
    let first = f.ideas.iter().filter(|(id, i)| {
        if !branch.is_empty() { return i.branch == branch; }
        let s = &stands[id.index()];
        match s.state {
            State::Known => s.learnt.first().is_some_and(|d| d.year() > now - 40 && d.year() > calendar::FIRST_YEAR),
            State::Near | State::WaitsFor(_) | State::Held => true,
            State::Early(y) => y < now + 15,
        }
    });
    let mut all: BTreeSet<IdeaId> = first.map(|(id, _)| id).collect();
    // In 1750 hardly anything has happened yet. Then what comes next is shown further ahead,
    // until there is something to look at.
    if branch.is_empty() && all.len() < ENOUGH {
        let mut ahead: Vec<IdeaId> = f.ideas.ids().filter(|i| matches!(stands[i.index()].state, State::Early(_)) && !all.contains(i)).collect();
        ahead.sort_by_key(|i| (stands[i.index()].year, *i));
        all.extend(ahead.into_iter().take(ENOUGH - all.len()));
    }
    let needs: Vec<IdeaId> = all.iter().flat_map(|i| f.ideas[*i].after.iter().copied()).collect();
    all.extend(needs);
    let mut all: Vec<IdeaId> = all.into_iter().collect();
    all.sort_by_key(|i| (stands[i.index()].year, *i));
    all
}

fn tree(c: &Ctx, stands: &[Stand], shown: &[IdeaId], branch: &str) -> El<Act> {
    let f = c.facts();
    let town = c.town();
    // The years run down the side. A row holds about ten of them, and never an idea together
    // with one that it needs.
    let mut row_of: BTreeMap<IdeaId, usize> = BTreeMap::new();
    let mut rows: Vec<(i32, String)> = Vec::new();
    for id in shown {
        let year = stands[id.index()].year.max(calendar::FIRST_YEAR);
        let below = f.ideas[*id].after.iter().filter_map(|a| row_of.get(a)).max().map_or(0, |r| r + 1);
        let last = rows.len();
        let fits = last > 0 && year - rows[last - 1].0 < 10 && below < last;
        if !fits { rows.push((year, if year <= calendar::FIRST_YEAR { c.w("ideas.of_old") } else { year.to_string() })); }
        row_of.insert(*id, rows.len() - 1);
    }
    let place: BTreeMap<IdeaId, usize> = shown.iter().enumerate().map(|(n, i)| (*i, n)).collect();
    let boxes = shown
        .iter()
        .map(|id| {
            let (i, s) = (&f.ideas[*id], &stands[id.index()]);
            let share = match town { Some(_) => s.here, None => s.learnt.len() as f32 / s.towns.max(1) as f32 };
            TreeBox {
                icon: Some(picture(c, i)),
                text: c.thing(Thing::Idea(*id)),
                under: in_a_box(c, s),
                row: row_of[id],
                fill: share,
                near: s.state == State::Near || (town.is_some() && s.here <= 0.0 && s.state == State::Known),
                faint: matches!(s.state, State::Early(_) | State::Held) || (!branch.is_empty() && i.branch != branch),
                act: Act::ChooseIdea(*id),
                tip: Some(about(c, *id, s)),
                // In a town it is taught or taken away at once, for that is all there is to say; elsewhere its form opens.
                change: Some(match town {
                    Some(town) if s.here > 0.0 => (Act::Edit(EditWhat::Unteach { town, idea: *id }), tip("change.unteach").says(Said::new("change.unteach.it").with(Arg::Town(town)).with(Arg::Idea(*id)))),
                    Some(town) => (Act::Edit(EditWhat::Teach { town, idea: *id }), tip("change.teach").says(Said::new("change.teach.it").with(Arg::Town(town)).with(Arg::Idea(*id)))),
                    None => (Act::ChangeHere(Thing::Idea(*id), "", None), tip("tools").title(Arg::Idea(*id))),
                }),
            }
        })
        .collect();
    let joins = shown.iter().flat_map(|id| f.ideas[*id].after.iter().filter_map(|a| Some((*place.get(a)?, place[id])))).collect();
    El::Tree(Tree { id: id(&format!("ideas {branch}")), boxes, joins, rows: rows.into_iter().map(|r| r.1).collect() })
}

/// An idea has a picture of its own, or else that of its branch.
pub(crate) fn picture(c: &Ctx, i: &facts::Idea) -> ui::Icon {
    let own = c.icon(&format!("idea.{}", i.name));
    if c.st.icons.is_drawn(own) { own } else { c.icon(&format!("branch.{}", i.branch)) }
}

fn about(c: &Ctx, id: IdeaId, s: &Stand) -> ui::Tip {
    let mut t = tips::idea(c, id).said(Said::new("a.name").with(Arg::Name(standing(c, s))));
    // For a town that lacks it: where the nearest that knows it lies, and what is not in use.
    if let (Some(town), true) = (c.town(), s.here <= 0.0 && s.state == State::Known) {
        let b = c.board();
        let from = b.towns[town].middle;
        let near = b.towns_alive().filter(|(t, _)| t.index() < b.known.rows() && b.knows(*t, id)).min_by(|x, y| x.1.middle.far(from).total_cmp(&y.1.middle.far(from)));
        if let Some((who, l)) = near {
            t = t.says(Said::new("idea.known_near").with(Arg::Town(who)).with(Arg::Number(l.middle.far(from) / 1000.0, Unit::Kilometres))).place(Thing::Town(who));
        }
        // One of each lot has to be in use here before it can take hold.
        for one_of in c.facts().ideas[id].in_use.iter().filter(|_| town.index() < b.wares.rows()) {
            let used = |g: &GoodId| { let w = &b.wares[(town, c.facts().find.good_ware[*g])]; w.made.is_some() || w.used.is_some() };
            if !one_of.iter().any(used) && let Some(g) = one_of.first() { t = t.says(Said::new("idea.not_used_here").with(Arg::Good(*g))); }
        }
    }
    t
}

// ---------------------------------------------------------------- as lines over time

/// Each idea as a line that begins where it was first had and darkens as it spreads, with a
/// red mark at our own history's year.
fn over_time(c: &Ctx, stands: &[Stand], shown: &[IdeaId]) -> El<Act> {
    const STEPS: i32 = 30;
    let (lo, hi) = (f64::from(calendar::FIRST_YEAR), year_of(super::last_day()).max(year_of(c.day())));
    let now = year_of(c.day());
    let share = |y: f64| ((y - lo) / (hi - lo)).clamp(0.0, 1.0);
    let mut out = vec![row(8.0, vec![wide(140.0, El::Nothing), faint(calendar::FIRST_YEAR.to_string()), spring(), faint((hi as i32 - 1).to_string())])];
    for id in shown {
        let (i, s) = (&c.facts().ideas[*id], &stands[id.index()]);
        // The shares of thirty stretches of time, and the thin red mark laid among them.
        let red = share(f64::from(i.year));
        let mut parts: Vec<(f32, inks::Ink, Option<ui::Tip>)> = Vec::new();
        for n in 0..STEPS {
            let (a, b) = (f64::from(n) / f64::from(STEPS), f64::from(n + 1) / f64::from(STEPS));
            let until = crate::doing::day_of(lo + (hi - lo) * b);
            let towns = s.learnt.iter().take_while(|d| **d <= until).count();
            let passed = lo + (hi - lo) * a <= now;
            let ink = if towns == 0 || !passed { inks::NONE } else { inks::shade(inks::part(3), towns as f32 / s.towns.max(1) as f32) };
            if red >= a && red < b && i.year > calendar::FIRST_YEAR {
                let mark = 0.006;
                parts.push(((red - a) as f32, ink, None));
                parts.push((mark, inks::falls(), Some(tip("idea.history").number(f64::from(i.year), Unit::Year))));
                parts.push((((b - red) as f32 - mark).max(0.0), ink, None));
            } else {
                parts.push(((b - a) as f32, ink, None));
            }
        }
        let name = El::Term { text: c.thing(Thing::Idea(*id)), look: if s.learnt.is_empty() { TextLook::Faint } else { TextLook::Small }, tip: about(c, *id, s), act: Some(Act::ChooseIdea(*id)) };
        out.push(row(8.0, vec![wide(140.0, name), fill(El::Bar { parts, high: 10.0 })]));
    }
    column(3.0, out)
}

// ---------------------------------------------------------------- one idea

pub(crate) fn card(c: &Ctx, id: IdeaId) -> El<Act> {
    let f = c.facts();
    let Some(i) = f.ideas.get(id) else { return El::Nothing };
    let stands = stands(c);
    let s = &stands[id.index()];
    let t = Thing::Idea(id);
    let mut out = vec![
        cards::head(c, t, vec![small(c.names.key("branch", &i.branch))]),
        term(standing(c, s), if s.state == State::Near { TextLook::Good } else { TextLook::Body }, about(c, id, s)),
    ];
    if s.state == State::Known { out.push(gauge(s.learnt.len() as f64 / s.towns.max(1) as f64, inks::part(3), 8.0)); }
    let key = format!("tip.idea.{}", i.name);
    if c.st.words.has(&key) { out.push(body(c.w(&key))); }
    if s.state == State::Known { out.extend(super::uptake::blocks(c, id)); }
    // What it gives: ways of making, and things that can be built.
    if !i.opens_recipes.is_empty() || !i.opens_builds.is_empty() || !i.effects.is_empty() {
        out.push(term(c.w("idea.gives"), TextLook::Heading, tip("idea.gives")));
        let mut goods: Vec<GoodId> = i.opens_recipes.iter().filter_map(|r| f.recipes[*r].makes.first()).map(|m| m.0).collect();
        goods.sort_unstable();
        goods.dedup();
        let mut rows: Vec<El<Act>> = goods.iter().take(10).map(|g| cards::thing_link(c, Thing::Good(*g))).collect();
        rows.extend(i.opens_builds.iter().take(6).map(|b| term(c.arg(Arg::Build(*b)), TextLook::Body, tip(format!("build.{}", f.builds[*b].name)))));
        if rows.is_empty() { rows.push(small(c.w("idea.changes"))); }
        out.push(lines_of(10.0, 2, rows));
    }
    // The maps of an idea: when each town learnt it, how many go by it, and who had it from whom.
    let maps = ["known", "used", "taught"].iter().filter_map(|k| views::find(k)).map(|v| {
        let chosen = views::Chosen { idea: Some(id), ..c.run.plain(v) };
        toggle(c.w(&v.view().name().0), c.run.views.contains(&chosen), Act::View(chosen), Some(tip(v.view().name())))
    });
    out.push(row(6.0, maps.collect()));
    out.push(cards::from_its_part(c, t));
    column(8.0, out)
}
