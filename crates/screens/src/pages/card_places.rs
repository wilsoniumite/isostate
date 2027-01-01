//! The cards of whatever stands somewhere: a town, a works, a way, a mine, a piece of open
//! land, a street, a river; and of something on the move.

use super::cards::{from_its_part, head, story, thing_link};
use super::editing::{change, result};
use super::timeline::{Wanted, graph, town_ink};
use super::{Ctx, pictured, tips};
use crate::act::{Act, Side};
use crate::figures;
use crate::inks;
use crate::naming::{party, thing_of_party};
use crate::parts::*;
use base::*;
use board::{Power, Thing, WorksState};
use record::At;
use std::collections::BTreeMap;
use ui::{El, TextLook};

pub(crate) fn card(c: &Ctx, t: Thing) -> El<Act> {
    let mut out = Vec::new();
    if let Some(m) = &c.run.mover
        && m.of == t
    {
        out.push(on_the_move(c));
    }
    match t {
        Thing::Town(id) => town(c, id, &mut out),
        Thing::Village(id) => {
            let line = c.board().villages.get(id);
            out.push(head(c, t, line.and_then(|v| v.market.or(v.town)).map_or(Vec::new(), |t| vec![thing_link(c, Thing::Town(t))])));
        }
        Thing::Works(id) => works(c, id, &mut out),
        Thing::Link(id) => link(c, id, &mut out),
        Thing::Tract(id) => tract(c, id, &mut out),
        Thing::Bed(_) => out.push(head(c, t, Vec::new())),
        Thing::Street(id) => super::card_street::card(c, id, &mut out),
        Thing::Site(id) => site(c, id, &mut out),
        Thing::Project(id) => project(c, id, &mut out),
        Thing::Reach(id) => reach(c, id, &mut out),
        Thing::Lake(id) => lake(c, id, &mut out),
        _ => out.push(head(c, t, Vec::new())),
    }
    let has_a_part = !matches!(t, Thing::Reach(_) | Thing::Lake(_) | Thing::Region | Thing::Link(_));
    if has_a_part { out.push(from_its_part(c, t)); }
    // Where the part tells no story of its own the happenings stand here.
    if matches!(t, Thing::Reach(_) | Thing::Lake(_)) { out.push(story(c, t, 10)); }
    column(5.0, out)
}

fn line(c: &Ctx, word: &'static str, value: String, names: &[&str], at: At) -> El<Act> {
    pair(term(c.w(word), TextLook::Body, tip(word).figure(c.figure(names, at))), El::Text { text: value, look: TextLook::Number })
}

/// Of whom people here hear, how old it is when it comes, and by whom (design page 22). The two of whom most is told, and the
/// one from whom news takes longest.
fn hears(c: &Ctx, id: TownId) -> El<Act> {
    let Some(line) = c.board().hearing.towns.get(id).filter(|l| !l.from.is_empty()) else { return El::Nothing };
    // As whoever trades has it: he hears of everything first.
    let trades = board::LivesOn::Business as usize;
    let days = |e: &board::Ear| f64::from(e.days[trades]);
    let told: Vec<&board::Ear> = line.from.iter().filter(|e| days(e).is_finite()).collect();
    let Some(last) = told.iter().copied().max_by(|a, b| days(a).total_cmp(&days(b))) else { return El::Nothing };
    let by = |e: &board::Ear| match e.first {
        board::By::Passed => c.w("town.hears.passed"),
        board::By::Road => c.w("town.hears.road"),
        board::By::Trade => c.w("town.hears.trade"),
        board::By::Movers => c.w("town.hears.movers"),
        board::By::Told(g) => c.say(&Said::new("town.hears.told").with(Arg::Good(g))),
        board::By::Wire(g) => c.say(&Said::new("town.hears.wire").with(Arg::Good(g))),
    };
    let one = |e: &board::Ear| pair(thing_link(c, Thing::Town(e.town)), small(format!("{} · {}", c.num(days(e).round().max(1.0), Unit::Days), by(e))));
    let mut shown: Vec<&board::Ear> = told.iter().copied().take(2).collect();
    if !shown.iter().any(|e| e.town == last.town) { shown.push(last); }
    let mut rows = vec![pair(term(c.w("town.hears"), TextLook::Body, tip("town.hears")), small(c.num(c.board().hears_of_others(id), Unit::Share)))];
    rows.extend(shown.into_iter().map(one));
    if let Some(day) = line.wired { rows.push(faint(c.say(&Said::new("town.hears.wired").with(Arg::Year(day.year()))))); }
    column(1.0, rows)
}

// ---------------------------------------------------------------- a town

fn town(c: &Ctx, id: TownId, out: &mut Vec<El<Act>>) {
    let b = c.board();
    let Some(t) = b.towns.get(id) else { return };
    let founded = Said::new("town.since").with(Arg::Year(t.founded.year()));
    out.push(head(c, Thing::Town(id), vec![small(c.say(&founded)), if t.seat { term(c.w("town.seat"), TextLook::Small, tip("town.seat")) } else { El::Nothing }, if t.harbour { small(c.w("town.harbour")) } else { El::Nothing }]));
    if let Some(gone) = t.gone { out.push(El::Text { text: c.say(&Said::new("town.gone").with(Arg::Year(gone.year()))), look: TextLook::Bad }); }
    // Why is that there? The first thing one asks.
    out.push(body(c.say(&t.why_here)));

    let people = c.figure(figures::PEOPLE, At::Town(id));
    let living = b.living.get(id);
    let poor_here = b.councils.get(id).map(|x| x.poor).filter(|p| p.lacks >= 1.0);
    // Who goes without stands before everything else.
    if let Some(l) = living.filter(|l| l.hungry > 0) {
        out.push(alert(c.say(&Said::new("town.alert.hungry").with(Arg::Number(f64::from(l.hungry), Unit::Count))), tip("term.hungry").figure(c.figure(figures::HUNGRY, At::Town(id)))));
        out.extend(hungry_since(c, id));
    }
    if let Some(p) = &poor_here { out.push(alert(c.say(&Said::new("town.alert.no_bread").with(Arg::Number(f64::from(p.lacks), Unit::Count))), tip("town.no_bread"))); }

    let at = At::Town(id);
    let ten_years = |about: ui::Tip, now: f64| match c.ago(people, 10).filter(|w| *w > 0.0) { Some(w) => about.says(Said::new("town.ten_years").with(Arg::Number(w, Unit::Count)).with(Arg::Number(now / w - 1.0, Unit::Share))), None => about };
    let one = |word: &'static str, value: String, about: ui::Tip| tile(c.w(word), value, TextLook::Heading, about);
    // People are counted one by one as long as there is room for it.
    let heads = |n: f64| if n < 99_999.5 { c.num(n, Unit::Count) } else { c.st.words.short(n, Unit::Count) };
    let mut tiles = vec![change(c, Thing::Town(id), "people", None, one("term.people", heads(f64::from(t.people)), ten_years(tip("term.people").figure(people), f64::from(t.people))))];
    // Its market serves those on its land as well.
    if t.country > 0 { tiles.push(one("town.country", heads(f64::from(t.country)), tip("town.country").number(f64::from(t.country), Unit::Count).figure(c.figure(figures::ALL_PEOPLE, at)))); }
    if let Some(l) = living {
        tiles.push(result("change.result.town", one("term.real_wage", if l.real_wage > 0.0 { c.num(f64::from(l.real_wage), Unit::Ratio) } else { "–".to_string() }, tip("term.real_wage").figure(c.figure(figures::REAL_WAGE, at)))));
        tiles.push(result("change.result.town", one("town.lives_to", c.num(f64::from(l.lives_to).round(), Unit::Count), tip("term.lives_to").figure(c.figure(figures::LIVES_TO, at)))));
    }
    out.push(row(6.0, tiles));

    let mut rows = Vec::new();
    if let Some(p) = &poor_here { rows.push(poor(c, p)); }
    if let Some(l) = living {
        if let Some((to, share)) = l.goes_to { rows.push(pair(term(c.w("town.goes_to"), TextLook::Body, tip("town.goes_to")), row(8.0, vec![thing_link(c, Thing::Town(to)), small(c.num(f64::from(share), Unit::Share))]))); }
        rows.extend(l.moved_to.iter().take(3).enumerate().map(|(n, (t, many))| pair(if n == 0 { body(c.w("town.moved_to")) } else { El::Nothing }, row(8.0, vec![thing_link(c, Thing::Town(*t)), small(c.num(many.a_year().0.round(), Unit::Count))]))));
    }
    if !rows.is_empty() { out.push(striped(rows)); }
    out.push(hears(c, id));
    if let Some(f) = people { out.push(El::Graph { graph: graph(c, vec![Wanted { name: c.w("term.people"), figure: f, ink: town_ink(c, id), behind: false }], c.run.span, c.run.by_ratio), high: 96.0, pick: Some(|d| Act::ChooseDay(Some(d))) }); }

    // The page of each thing about it, one click away.
    let to = |key: &'static str, act: Act| {
        let word = if key == "rings" { "town.rings" } else { key };
        pictured(c.icon(key), c.w(word), false, act, Some(tip(word)))
    };
    out.push(lines_of(5.0, 4, vec![
        to("page.goods", Act::Open(crate::Page::Goods)),
        to("page.people", Act::Open(crate::Page::People)),
        to("page.ideas", Act::Open(crate::Page::Ideas)),
        to("making", Act::Show(Side::Making(Some(id)))),
        to("story", Act::Show(Side::Story(Thing::Town(id)))),
        to("film", Act::Film),
        to("rings", Act::Put("town.outward".to_string(), if c.st.put("town.outward") == "on" { String::new() } else { "on".to_string() })),
    ]));
    if c.st.put("town.outward") == "on" { out.push(super::graphs::outward(c, id)); }
    out.push(trade(c, id));
    if let Some(council) = b.councils.get(id).filter(|x| x.stands) {
        let share = |w: &'static str, n: f32| pair(term(c.w(w), TextLook::Small, tip(w)), row(6.0, vec![wide(80.0, gauge(f64::from(n), inks::part(2), 6.0)), small(c.num(f64::from(n), Unit::Share))]));
        out.push(fold("town.council", term(c.w("town.council"), TextLook::Heading, tip("town.council")), false, column(3.0, vec![
            pair(term(c.w("council.rate"), TextLook::Small, tip("council.rate")), small(c.num(f64::from(council.rate), Unit::Share))),
            if council.gives_back.is_some() { pair(term(c.w("council.back"), TextLook::Small, tip("council.back")), small(c.num(council.gives_back.to_f64().0, Unit::PoundsAYear))) } else { El::Nothing },
            pair(term(c.w("council.coin"), TextLook::Small, tip("council.coin")), change(c, Thing::Town(id), "coin", Some(crate::act::Pick::Whom(0)), small(c.num(council.coin.to_f64(), Unit::Pounds)))),
            share("council.water", council.water),
            share("council.drains", council.drains),
            share("council.schools", council.schools),
            share("council.beds", council.beds),
            column(1.0, council.public.iter().take(10).map(|(build, site, year)| pair(pictured::build(c, c.facts(), *build, 17.0, El::Term { text: c.arg(Arg::Build(*build)), look: TextLook::Small, tip: tip(format!("build.{}", c.facts().builds[*build].name)), act: Some(Act::GoTo(Thing::Site(*site))) }), faint(year.to_string()))).collect()),
        ])));
    }
}

/// Who feeds those that cannot buy their bread this week, and what it costs the others.
fn poor(c: &Ctx, p: &board::PoorLine) -> El<Act> {
    let fed = if p.fed >= 1.0 {
        let of = Said::new("town.fed.of").with(Arg::Number(f64::from(p.fed.min(p.lacks)), Unit::Count)).with(Arg::Number(p.gives.to_f64().0, Unit::Pounds)).with(Arg::Number(f64::from(p.rate), Unit::Share));
        small(c.say(&of))
    } else {
        // Where the law gives everybody the same by head, that is all there is.
        let laws = &c.board().laws;
        let by_head = c.facts().laws.iter().filter_map(|(id, l)| l.answers.get(laws.get(id)?.answer as usize)).any(|a| a.effects.iter().any(|e| e.what == "law.relief.to" && e.to == Some(3.0)));
        El::Text { text: c.w(if by_head { "town.fed.by_head" } else { "town.fed.nobody" }), look: TextLook::Bad }
    };
    pair(term(c.w("town.fed"), TextLook::Body, tip("town.fed")), fed)
}

/// Since when a town goes hungry, and why, as it was told when that began. Not who died of it, nor who feeds them.
fn hungry_since(c: &Ctx, id: TownId) -> Option<El<Act>> {
    let so_far = c.so_far();
    let told = so_far.about(Thing::Town(id));
    let h = told.iter().rev().take_while(|h| c.day() - h.day < 2 * calendar::DAYS_IN_YEAR).find(|h| h.what == board::What::Hunger && !["record.died", "state.poor"].iter().any(|k| h.said.word.0.starts_with(k)))?;
    let day = El::Link { text: c.month(h.day), kind: ui::LinkKind::Term, act: Act::ChooseDay(Some(h.day)), tip: Some(tip("card.to_year")) };
    Some(row(8.0, vec![faint(c.w("hungry.told")), day, fill(h.because.as_ref().map_or(El::Nothing, |b| small(c.say(b))))]))
}

/// What it sells and buys, with whom, and what carriage and merchants take in between.
fn trade(c: &Ctx, id: TownId) -> El<Act> {
    let b = c.board();
    if id.index() >= b.wares.rows() { return El::Nothing; }
    let side = |out: bool| -> El<Act> {
        let mut goods: BTreeMap<GoodId, (ByMonth<f64>, BTreeMap<TownId, ByMonth<f64>>)> = BTreeMap::new();
        for f in b.flows.iter().filter(|f| if out { f.from == id } else { f.to == id }) {
            let g = goods.entry(f.good).or_default();
            g.0 += f.coin.to_f64();
            *g.1.entry(if out { f.to } else { f.from }).or_default() += f.coin.to_f64();
        }
        let mut goods: Vec<_> = goods.into_iter().collect();
        goods.sort_by(|a, b| b.1.0.total_cmp(&a.1.0).then(a.0.cmp(&b.0)));
        let whole: ByMonth<f64> = goods.iter().map(|g| g.1.0).sum();
        let word = if out { "town.sells" } else { "town.buys" };
        let head = pair(term(c.w(word), TextLook::Heading, tip(word)), small(c.st.words.short(whole, Unit::Pounds)));
        let mut rows = Vec::new();
        for (g, (coin, with)) in goods.iter().take(5) {
            // With whom stands in the tooltip, the largest first.
            let mut with: Vec<_> = with.iter().collect();
            with.sort_by(|a, b| b.1.total_cmp(a.1).then(a.0.cmp(b.0)));
            let about = tip(if out { "town.sends" } else { "town.gets" }).title(Arg::Good(*g)).number(*coin, Unit::Pounds);
            let about = with.iter().take(4).fold(about, |t, w| t.place(Thing::Town(*w.0)));
            rows.push(row(6.0, vec![fill(pictured::good(c, *g)), term(c.num(*coin / whole.max(ByMonth::of(1e-9)), Unit::Share), TextLook::Small, about)]));
        }
        fill(column(2.0, vec![head, if rows.is_empty() { faint(c.w("town.no_trade")) } else { striped(rows) }]))
    };
    // The gap between what a load fetches here and where it came from, taken together.
    let gap: ByMonth<f64> = b
        .flows
        .iter()
        .filter(|f| f.to == id && f.from.index() < b.wares.rows())
        .filter_map(|f| {
            let ware = c.facts().find.good_ware[f.good];
            let (here, there) = (b.went_for(id, ware)?.to_f64(), b.went_for(f.from, ware)?.to_f64());
            Some((here - there).max(0.0) * f.a_month.to_f64())
        })
        .sum();
    let mut out = vec![El::Rule, row(12.0, vec![side(true), side(false)])];
    if gap.is_some() { out.push(pair(term(c.w("town.between"), TextLook::Body, tip("town.between")), small(c.num(gap, Unit::Pounds)))); }
    column(6.0, out)
}

// ---------------------------------------------------------------- a works

pub(crate) fn state_word(s: WorksState) -> &'static str {
    match s {
        WorksState::Rising => "state.rising",
        WorksState::Running => "state.running",
        WorksState::Slack => "state.slack",
        WorksState::Cold => "state.cold",
        WorksState::Derelict => "state.derelict",
        WorksState::Gone => "state.gone",
        WorksState::Homes => "state.homes",
    }
}
pub(crate) fn power_word(p: Power) -> &'static str {
    match p {
        Power::Hands => "power.hands",
        Power::Horses => "power.horses",
        Power::Water => "power.water",
        Power::Wind => "power.wind",
        Power::Steam => "power.steam",
        Power::Engine => "power.engine",
        Power::Wire => "power.wire",
    }
}

/// The months of the year in which a works does nearly all it does, the first and the last, if it was so in each of the last years. None for whatever
/// goes on all the year, for what has not stood for two years, and for years of which the months are gone.
fn season(line: &[(Day, Option<f32>)], today: Day) -> Option<(usize, usize)> {
    /// Months that are looked back upon.
    const BACK: usize = 36;
    let upto = line.partition_point(|p| p.0 <= today);
    // A year that is told as one point stands at its last day, and is no December.
    let months = line[..upto].windows(2).rev().take_while(|p| p[1].0 - p[0].0 < 45).map(|p| p[1]);
    let mut last: Vec<(usize, f32)> = months.take(BACK).map_while(|p| Some((p.0.date().month.0 as usize % 12, p.1?))).collect();
    last.truncate(last.len() / 12 * 12);
    if last.len() < 24 { return None; }
    let years = (last.len() / 12) as f32;
    let mut mean = [0.0f32; 12];
    for (m, busy) in &last { mean[*m] += busy / years; }
    let top = mean.iter().copied().fold(0.0, f32::max);
    let is_on: [bool; 12] = std::array::from_fn(|m| mean[m] >= top * 0.5);
    let many = is_on.iter().filter(|x| **x).count();
    // Hardly at work at all, or most of the year.
    if top < 0.1 || many > 7 { return None; }
    // One stretch of the year, which may go over New Year.
    let begins: Vec<usize> = (0..12).filter(|m| is_on[*m] && !is_on[(*m + 11) % 12]).collect();
    let [from] = begins[..] else { return None };
    let is_so = |year: &[(usize, f32)]| { let all: f32 = year.iter().map(|p| p.1).sum(); all > 0.0 && year.iter().filter(|p| is_on[p.0]).map(|p| p.1).sum::<f32>() >= all * 0.7 };
    last.chunks(12).all(is_so).then_some((from, (from + many - 1) % 12))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn year_by_year(busy: impl Fn(i32, usize) -> f32) -> Vec<(Day, Option<f32>)> {
        let first = Day::of(1750, Month(0), 1).month_count();
        (0..48).map(|n| (Day::of_month_count(first + n + 1) - 1, Some(busy(n / 12, n as usize % 12)))).collect()
    }

    #[test]
    fn a_season_is_what_comes_again_every_year() {
        let today = Day::of(1754, Month(0), 1);
        assert_eq!(season(&year_by_year(|_, m| if (8..11).contains(&m) { 0.8 } else { 0.02 }), today), Some((8, 10)));
        assert_eq!(season(&year_by_year(|_, m| if m >= 10 || m < 2 { 0.6 } else { 0.0 }), today), Some((10, 1)));
        assert_eq!(season(&year_by_year(|_, _| 0.4), today), None);
        // Idle for a while once is no season.
        assert_eq!(season(&year_by_year(|y, m| if y == 2 && m < 5 { 0.9 } else { 0.1 }), today), None);
    }

    #[test]
    fn years_without_months_have_no_season() {
        let years = |of: std::ops::Range<i32>| of.map(|y| (Day::of(y, Month(11), 31), Some(0.6)));
        assert_eq!(season(&years(1700..1750).collect::<Vec<_>>(), Day::of(1740, Month(0), 1)), None);
        // Nor have those before the months that are kept.
        let all: Vec<_> = years(1700..1750).chain(year_by_year(|_, m| if m < 3 { 0.6 } else { 0.0 })).collect();
        assert_eq!(season(&all, Day::of(1751, Month(6), 1)), None);
        assert_eq!(season(&all, Day::of(1754, Month(0), 1)), Some((0, 2)));
    }
}

fn works(c: &Ctx, id: WorksId, out: &mut Vec<El<Act>>) {
    let b = c.board();
    let Some(w) = b.works.get(id) else { return };
    let (t, at) = (Thing::Works(id), At::Works(id));
    let gone = matches!(w.state, WorksState::Cold | WorksState::Derelict | WorksState::Gone);
    let state = state_word(w.state);
    let mut under = vec![thing_link(c, Thing::Town(w.town)), small(c.say(&Said::new("town.since").with(Arg::Year(w.since.year()))))];
    if w.how_many > 1 { under.push(small(c.say(&Said::new("works.together").with(Arg::Number(f64::from(w.how_many), Unit::Count))))); }
    if !gone { under.push(term(c.w(state), TextLook::Small, tip(state))); }
    if !gone && let Some((from, to)) = c.figure(figures::BUSY, at).map(|f| c.line(f)).and_then(|l| season(&l, c.day())) {
        let month = |m: usize| Arg::Phrase(Word::from(format!("month.{}", super::frame::MONTHS[m])));
        under.push(small(c.say(&if from == to { Said::new("works.season.one").with(month(from)) } else { Said::new("works.season").with(month(from)).with(month(to)) })));
    }
    out.push(head(c, t, under));

    // What is wrong with it. A thing that has just closed answers as well: when, and why.
    let mut wrong = Vec::new();
    if gone {
        // That its walls were cleared away years later says nothing of why it closed.
        let closed = c.so_far().about(t).into_iter().rev().find(|h| h.what == board::What::WorksClosed && h.said.word.0 != "works.cleared").cloned();
        wrong.push(alert(closed.as_ref().map_or_else(|| c.w(state), |h| c.say(&Said::new("works.closed_on").with(Arg::Day(h.day)))), tip(state)));
        if let Some(why) = closed.and_then(|h| h.because) { wrong.push(body(c.say(&why))); }
    }
    wrong.extend(super::cards::alerts(c, t));
    if !wrong.is_empty() { out.push(column(3.0, wrong)); }

    // The four numbers by which one works is held against another, each with what it is made of in its tooltip.
    let year = super::cards::sum_of(c, t, "works.year");
    let sales = year.first().map(|l| l.1).filter(|s| *s > 0.0);
    let earns = w.earns.to_f64();
    let look = if earns < ByYear::NONE { TextLook::Bad } else { TextLook::Heading };
    let profit = year.iter().fold(tip("term.earns").figure(c.figure(figures::EARNS, at)), |t, (w, n, u)| t.part(w.clone(), *n, *u));
    let margin = tip("term.margin").part("term.earns", earns, Unit::Pounds).part("works.year.sales", sales.unwrap_or(0.0), Unit::PoundsAYear);
    out.push(row(6.0, vec![
        result("change.result.works", tile(c.w("term.earns"), c.st.words.short(earns, Unit::Pounds), look, profit)),
        result("change.result.works", tile(c.w("term.margin"), sales.map_or_else(|| "–".to_string(), |s| c.num(earns.0 / s, Unit::Share)), look, margin)),
        change(c, Thing::Town(w.town), "people", None, tile(c.w("term.hands"), c.num(f64::from(w.hands), Unit::Count), TextLook::Heading, tip("term.hands").figure(c.figure(figures::HANDS, at)))),
        result("change.result.works", tile(c.w("term.busy"), c.num(f64::from(w.busy), Unit::Share), TextLook::Heading, tip("term.busy").figure(c.figure(figures::BUSY, at)))),
    ]));

    // What goes in on the left and what comes out on the right. Where it comes from and goes to is in the tooltips.
    let mut takes: BTreeMap<GoodId, f64> = BTreeMap::new();
    for o in &w.makes {
        let Some(r) = c.facts().recipes.get(o.recipe) else { continue };
        for (g, n) in &r.takes { *takes.entry(*g).or_default() += o.a_month.a_year().0 * n / r.makes[0].1.max(1e-9); }
    }
    let kept: Vec<(Thing, Said)> = super::cards::said_of(c, t, "works.keeps");
    let amount = |g: GoodId, n: f64, about: ui::Tip| row(8.0, vec![fill(pictured::good(c, g)), change(c, Thing::Town(w.town), "goods", Some(crate::act::Pick::Good(g)), term(c.names.amount(g, n), TextLook::Number, about))]);
    let inputs: Vec<El<Act>> = takes
        .iter()
        .map(|(g, n)| {
            let from = b.flows.iter().filter(|f| f.good == *g && f.to == w.town).max_by_key(|f| f.a_month).map_or(w.town, |f| f.from);
            let mut about = tip("works.input").title(Arg::Good(*g)).says(Said::new("works.input.from").with(Arg::Town(from)));
            if let Some((_, s)) = kept.iter().find(|k| k.0 == Thing::Good(*g)) { about = about.says(Said::new("works.input.keeps").with(Arg::Name(c.say(s)))); }
            amount(*g, *n, about.place(Thing::Town(from)))
        })
        .collect();
    let mut gives: BTreeMap<GoodId, f64> = BTreeMap::new();
    for o in &w.makes { if let Some(r) = c.facts().recipes.get(o.recipe) { *gives.entry(r.main()).or_default() += o.a_month.a_year().0; } }
    let outputs: Vec<El<Act>> = gives
        .iter()
        .map(|(&good, n)| {
            let mut to: Vec<_> = b.flows.iter().filter(|f| f.good == good && f.from == w.town).collect();
            to.sort_by(|x, y| y.a_month.cmp(&x.a_month).then(x.to.cmp(&y.to)));
            let about = tip("works.output").title(Arg::Good(good));
            let about = if to.is_empty() { about.says(Said::new("works.output.here").with(Arg::Town(w.town))) } else { about.says(Said::new("works.output.to")) };
            amount(good, *n, to.iter().take(4).fold(about, |t, f| t.place(Thing::Town(f.to))))
        })
        .collect();
    let side = |word: &'static str, rows: Vec<El<Act>>| fill(column(2.0, vec![term(c.w(word), TextLook::Heading, tip(word)), if rows.is_empty() { faint(c.w("works.none")) } else { striped(rows) }]));
    if !takes.is_empty() || !outputs.is_empty() { out.push(row(12.0, vec![side("works.inputs", inputs), side("works.outputs", outputs)])); }

    let power = power_word(w.power);
    let ways: std::collections::BTreeSet<RecipeId> = w.makes.iter().map(|o| o.recipe).collect();
    let mut rows: Vec<El<Act>> = ways.into_iter().map(|recipe| pair(term(c.w("kind.recipe"), TextLook::Body, tip("kind.recipe")), thing_link(c, Thing::Recipe(recipe)))).collect();
    rows.push(pair(term(c.w("term.power"), TextLook::Body, tip("term.power")), term(c.w(power), TextLook::Body, tip(power))));
    out.push(striped(rows));
}

// ---------------------------------------------------------------- ways

/// What a way is laid on where it cannot lie on the ground, and its words.
pub(crate) const PIECES: [(ways::PieceWhat, &str); 9] = [(ways::PieceWhat::Rope, "ways.piece.rope"), (ways::PieceWhat::Bridge, "ways.piece.bridge"), (ways::PieceWhat::Viaduct, "ways.piece.viaduct"), (ways::PieceWhat::Tunnel, "ways.piece.tunnel"), (ways::PieceWhat::Lock, "ways.piece.lock"), (ways::PieceWhat::Cutting, "ways.piece.cutting"), (ways::PieceWhat::Bank, "ways.piece.bank"), (ways::PieceWhat::Ferry, "ways.piece.ferry"), (ways::PieceWhat::Ford, "ways.piece.ford")];

/// A road from town to town as one thing, and under it the stretch that was clicked. A lane that no
/// trade between towns goes by has only itself to tell of.
fn link(c: &Ctx, id: LinkId, out: &mut Vec<El<Act>>) {
    if !super::card_way::whole(c, id, out) {
        stretch(c, id, true, out);
        out.push(from_its_part(c, Thing::Link(id)));
        out.push(story(c, Thing::Link(id), 10));
        return;
    }
    let mut here = Vec::new();
    stretch(c, id, false, &mut here);
    here.push(from_its_part(c, Thing::Link(id)));
    here.push(story(c, Thing::Link(id), 10));
    out.push(fold("way.stretch", term(c.w("way.stretch"), TextLook::Heading, tip("way.stretch")), false, column(5.0, here)));
}

fn stretch(c: &Ctx, id: LinkId, alone: bool, out: &mut Vec<El<Act>>) {
    let ways = &c.sight.ways;
    let Some(l) = ways.links.get(id) else { return };
    let kind = ways.kind_on(id, c.day()).unwrap_or(l.kind);
    if alone { out.push(head(c, Thing::Link(id), vec![thing_link(c, Thing::WayKind(kind))])); } else { out.push(thing_link(c, Thing::WayKind(kind))); }
    if let Some(d) = l.closed { out.push(El::Text { text: c.say(&Said::new("way.closed_on").with(Arg::Day(d))), look: TextLook::Bad }); }
    out.push(pair(small(c.w("way.length")), small(c.num(l.length_m / 1000.0, Unit::Kilometres))));
    if !ways.is_natural(id) {
        out.push(pair(term(c.w("way.opened"), TextLook::Body, tip("way.opened")), body(l.opened.year().to_string())));
        out.push(pair(small(c.w("way.owner")), thing_of_party(l.owner).map_or_else(|| small(c.say(&party(l.owner))), |t| thing_link(c, t))));
        out.push(pair(term(c.w("way.sound"), TextLook::Small, tip("way.sound")), wide(90.0, gauge(f64::from(l.sound), inks::part(2), 6.0))));
    }
    if let Some(w) = l.water { boats(c, &w, out); }
    // What passes, each way. Most stretches have one town that is the nearest to both of their ends: they lead toward it the one way, and away from it the other.
    let ends = l.ends.map(|n| ways.nodes.get(n).and_then(|n| Some((n.at, crate::naming::nearest_town(c.sight, n.at)?))));
    for (n, [from, to]) in [ends, [ends[1], ends[0]]].into_iter().enumerate() {
        let Some((at, to)) = to else { continue };
        let middle = c.board().towns[to].middle;
        let leaves = from.is_some_and(|f| f.1 == to && f.0.far(middle) < at.far(middle));
        let word = if leaves { "way.away" } else { "way.toward" };
        out.push(pair(
            row(6.0, vec![term(c.w(word), TextLook::Body, tip("way.toward").title(Arg::Phrase(Word::new(word))).figure(c.figure(figures::TRAFFIC, At::Link(id)))), thing_link(c, Thing::Town(to))]),
            small(c.say(&Said::new("way.passes").with(Arg::Number(f64::from(l.tonnes[n]) * f64::from(calendar::DAYS_IN_YEAR), Unit::Tonnes)).with(Arg::Number(f64::from(l.people[n]).round(), Unit::Count)))),
        ));
    }
    let full = ways.full_by(id, &c.board().rates);
    out.push(pair(term(c.w("way.full"), TextLook::Body, tip("way.full").figure(c.figure(figures::FULL, At::Link(id)))), row(6.0, vec![wide(90.0, gauge(full, if full > 0.9 { inks::falls() } else { inks::navy() }, 7.0)), small(c.num(full, Unit::Share))])));
    if l.toll[0].0 > 0 { out.push(pair(term(c.w("way.toll"), TextLook::Body, tip("way.toll")), small(c.num(l.toll[0].to_f64(), Unit::PoundsATonneKm)))); }
    if alone { out.push(saves(c, id)); }
    let bridges = |w: ways::PieceWhat| l.pieces.iter().filter(move |p| p.what == w).count();
    let mut pieces = Vec::new();
    for (what, word) in PIECES {
        let n = bridges(what);
        if n == 0 { continue; }
        let long: f64 = l.pieces.iter().filter(|p| p.what == what).map(|p| f64::from(p.to_m - p.from_m)).sum();
        let high = l.pieces.iter().filter(|p| p.what == what).map(|p| p.high_m).fold(0.0, f32::max);
        pieces.push(pair(term(c.w(word), TextLook::Small, tip(word).part("way.piece.high", f64::from(high), Unit::Metres)), small(c.say(&Said::new("way.piece.so_many").with(Arg::Number(n as f64, Unit::Count)).with(Arg::Number(long, Unit::Metres))))));
    }
    if !pieces.is_empty() { out.push(column(2.0, pieces)); }
    if !l.was.is_empty() {
        out.push(faint(c.w("way.was")));
        out.push(column(1.0, l.was.iter().map(|(until, kind)| pair(thing_link(c, Thing::WayKind(*kind)), faint(c.say(&Said::new("way.until").with(Arg::Year(until.year())))))).collect()));
    }
    if alone { out.push(loads(c, id)); }
}

/// What boats find there today, and in which months of a usual year ice stops them.
fn boats(c: &Ctx, w: &ways::Water, out: &mut Vec<El<Act>>) {
    let month = |m: usize| c.names.words.month(Month(m as u8)).to_string();
    let look = tip("way.boats");
    if let Some(since) = w.shut {
        out.push(El::Text { text: c.say(&Said::new("way.ice.since").with(Arg::Day(since))), look: TextLook::Bad });
    } else {
        out.push(pair(term(c.w("way.boats"), TextLook::Body, look), small(c.num(f64::from(w.today) / 255.0, Unit::Share))));
    }
    // Shut for most of a month, from the first such month to the last, over the turn of the year.
    let shut: Vec<bool> = w.open.iter().map(|m| *m < 128).collect();
    let (Some(first), Some(last)) = ((0..12).find(|m| shut[*m] && !shut[(*m + 11) % 12]), (0..12).find(|m| shut[*m] && !shut[(*m + 1) % 12])) else { return };
    out.push(pair(term(c.w("way.ice"), TextLook::Body, tip("way.ice")), small(if first == last { month(first) } else { format!("{} \u{2013} {}", month(first), month(last)) })));
}

/// What a lane saves that joins no two towns: beside a pack horse over open ground, which is always
/// possible. A way between towns is set beside the way that would be taken without it (`card_way`).
fn saves(c: &Ctx, id: LinkId) -> El<Act> {
    let rates = &c.board().rates;
    let Some(l) = c.sight.ways.links.get(id) else { return El::Nothing };
    let Some(rate) = rates.by_kind.get(l.kind) else { return El::Nothing };
    let km = l.length_m / 1000.0;
    let climb = f64::from(l.climb_m[0]);
    let by = |r: &ways::Rate| km * r.tonne_km + climb * r.tonne_m_up;
    let (here, open) = (by(rate), by(&rates.open));
    if here <= 0.0 || open <= here { return El::Nothing; }
    let tonnes = ByDay::of(l.tonnes[0] + l.tonnes[1]).a_year();
    let about = tip("way.saves").part("way.saves.here", here, Unit::Pounds).part("way.saves.open", open, Unit::Pounds);
    pair(term(c.w("way.saves"), TextLook::Body, about), small(c.num((open - here) * tonnes, Unit::Pounds)))
}

/// The goods whose way this is: every flow from town to town that is routed over it.
fn loads(c: &Ctx, id: LinkId) -> El<Act> {
    let list = passing(c, id, None);
    let whole: f64 = list.iter().map(|l| l.2).sum();
    if whole <= 0.0 { return El::Nothing; }
    let mut goods: BTreeMap<GoodId, f64> = BTreeMap::new();
    for l in &list { *goods.entry(l.0.good).or_default() += l.2; }
    let mut goods: Vec<_> = goods.into_iter().collect();
    goods.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    let mut out = vec![term(c.w("way.carries"), TextLook::Heading, tip("way.carries"))];
    out.push(bar(goods.iter().take(8).enumerate().map(|(i, (g, n))| (*n, inks::part(i), Some(tips::good(c, *g)))).collect(), 9.0));
    out.extend(goods.iter().take(6).map(|(g, n)| pair(thing_link(c, Thing::Good(*g)), small(c.num(n / whole, Unit::Share)))));
    column(2.0, out)
}

/// Flows that take a link, whether from its first end to its second, and their tonnes a year.
fn passing<'a>(c: &Ctx<'a>, id: LinkId, forth: Option<bool>) -> Vec<(&'a board::Flow, bool, f64)> {
    let b = c.board();
    b.flows
        .iter()
        .filter_map(|f| {
            let route = b.load_goes(f.from, f.to)?;
            let (_, way) = route.links.iter().find(|l| l.0 == id)?;
            if forth.is_some_and(|x| x != *way) { return None; }
            Some((f, *way, f.a_month.a_year().0 * c.facts().goods[f.good].weight_t))
        })
        .collect()
}

/// A train, a cart, a boat, a herd: what it is, what goes that way, from where to where. The
/// view follows it until it is let go.
fn on_the_move(c: &Ctx) -> El<Act> {
    let Some(m) = &c.run.mover else { return El::Nothing };
    let follows = c.run.camera.follow.is_some();
    let mut out = vec![row(8.0, vec![
        fill(term(c.w("mover"), TextLook::Heading, tip("mover"))),
        toggle(c.w(if follows { "mover.let_go" } else { "mover.follow" }), follows, Act::Follow(m.of), Some(tip("mover.follow"))),
    ])];
    if let Thing::Link(id) = m.of
        && let Some(l) = c.sight.ways.links.get(id)
    {
        let carrier = c.board().rates.by_kind.get(l.kind).and_then(|r| c.facts().way_kinds[l.kind].carriers.get(r.carrier as usize));
        if let Some(k) = carrier { out.push(pair(term(c.names.key("carrier", &k.name), TextLook::Body, tip(format!("carrier.{}", k.name))), small(c.say(&Said::new("mover.carries").with(Arg::Number(k.carries_t, Unit::Tonnes)).with(Arg::Number(k.km_an_hour, Unit::Kilometres)))))); }
        let ends = m.ends(c.st.moves);
        let forth = l.line.0.first().is_some_and(|a| a.far(ends[0]) <= a.far(ends[1]));
        let mut list = passing(c, id, Some(forth));
        list.sort_by(|a, b| b.2.total_cmp(&a.2));
        for (f, _, t) in list.into_iter().take(3) {
            out.push(row(6.0, vec![thing_link(c, Thing::Good(f.good)), faint(c.names.amount(f.good, t / c.facts().goods[f.good].weight_t.max(1e-9))), spring(), thing_link(c, Thing::Town(f.from)), faint("›"), thing_link(c, Thing::Town(f.to))]));
        }
    }
    out.push(El::Rule);
    column(4.0, out)
}

// ---------------------------------------------------------------- land and water

fn tract(c: &Ctx, id: TractId, out: &mut Vec<El<Act>>) {
    let land = &c.sight.land;
    let Some(t) = land.tracts.get(id) else { return };
    let b = c.board().tracts.get(id);
    let spot = c.run.spot.filter(|s| land.tract_at(*s) == Some(id)).unwrap_or(t.middle);
    out.push(head(c, Thing::Tract(id), vec![small(c.num(t.area_m2 as f64 / 10_000.0, Unit::Hectares))]));
    let used = |u: land::Use| match u {
        land::Use::Wild => "use.wild",
        land::Use::Idle => "use.idle",
        land::Use::Plough => "use.plough",
        land::Use::Meadow => "use.meadow",
        land::Use::Pasture => "use.pasture",
        land::Use::Orchard => "use.orchard",
        land::Use::Wood => "use.wood",
        land::Use::Planted => "use.planted",
        land::Use::Common => "use.common",
        land::Use::Town => "use.town",
        land::Use::Site => "use.site",
        land::Use::Way => "use.way",
        land::Use::Water => "use.water",
    };
    // The summit that stands on it, the country it lies in, and the island if it is one.
    let names = land.names();
    for lie in [names.point(land, id), names.country(land, id), names.island(land, id)].into_iter().flatten() { out.push(pair(small(c.w(lie.kind.word())), term(c.names.lie(&lie.name), TextLook::Small, lie_tip(c, lie)))); }
    let mut held: Vec<_> = t.held.iter().filter(|h| h.m2 > 0).collect();
    held.sort_by_key(|h| std::cmp::Reverse(h.m2));
    // What has been so for longer than anybody remembers has no year.
    let since = |about: ui::Tip, day: Day| if day <= land::LONG_AGO { about } else { about.says(Said::new("tract.since").with(Arg::Year(day.year()))) };
    out.push(bar(held.iter().enumerate().map(|(i, h)| (h.m2 as f64, inks::part(i), Some(tip(used(h.what)).number(h.m2 as f64 / t.area_m2.max(1) as f64, Unit::Share)))).collect(), 12.0));
    // Whose it is, and since when.
    out.extend(held.iter().take(5).map(|h| pair(term(c.w(used(h.what)), TextLook::Body, since(tip(used(h.what)), h.since)), row(8.0, vec![thing_of_party(h.holder).map_or_else(|| faint(c.say(&party(h.holder))), |p| thing_link(c, p)), small(c.num(h.m2 as f64 / t.area_m2.max(1) as f64, Unit::Share))]))));
    let under = land.under(spot);
    out.push(pair(term(c.w("tract.height"), TextLook::Small, tip("tract.height")), small(c.num(under.map_or(f64::from(t.height_m), |u| f64::from(u.height_m)), Unit::Metres))));
    out.push(pair(term(c.w("tract.slope"), TextLook::Small, tip("tract.slope")), small(c.num(under.map_or(f64::from(t.slope), |u| f64::from(u.slope)), Unit::Share))));
    let rock = &c.facts().rocks[t.rock];
    out.push(pair(term(c.w("tract.rock"), TextLook::Small, tip("tract.rock")), term(c.names.key("rock", &rock.name), TextLook::Small, tip(format!("rock.{}", rock.name)))));
    // The sea has no soil and pays no rent.
    let wet: i64 = t.held.iter().filter(|h| h.what == land::Use::Water).map(|h| h.m2).sum();
    if let Some(b) = b.filter(|_| wet * 2 <= t.area_m2) {
        out.push(pair(term(c.w("tract.soil"), TextLook::Small, tip("tract.soil").figure(c.figure(figures::SOIL, At::Tract(id)))), wide(90.0, gauge(f64::from(b.soil), inks::part(2), 6.0))));
        out.push(pair(term(c.w("tract.rent"), TextLook::Body, tip("tract.rent").figure(c.figure(figures::RENT, At::Tract(id)))
            .part("tract.rent.sales", b.rent_parts[0].to_f64().0, Unit::PoundsAHectare)
            .part("tract.rent.work", b.rent_parts[1].to_f64().0, Unit::PoundsAHectare)
            .part("tract.rent.carriage", b.rent_parts[2].to_f64().0, Unit::PoundsAHectare)
            .part("tract.rent.else", b.rent_parts[3].to_f64().0, Unit::PoundsAHectare)), El::Text { text: c.num(b.rent.to_f64().0, Unit::PoundsAHectare), look: TextLook::Number }));
        if b.crops.iter().any(|x| x.1 > 0.0) {
            if b.harvest > 0.0 { out.push(line(c, "tract.harvest", c.num(f64::from(b.harvest), Unit::Share), figures::HARVEST, At::Tract(id))); }
            if b.field_ha > 0.0 { out.push(line(c, "tract.field", c.num(f64::from(b.field_ha), Unit::Hectares), figures::FIELD_SIZE, At::Tract(id))); }
        }
        if b.own > 0.0 { out.push(line(c, "tract.own", c.num(f64::from(b.own), Unit::Share), figures::OWN_GROUND, At::Tract(id))); }
        if let Some(m) = b.market { out.push(pair(term(c.w("tract.market"), TextLook::Body, tip("tract.market")), row(6.0, vec![thing_link(c, Thing::Town(m)), small(c.num(f64::from(b.reach), Unit::Pounds))]))); }
    }
    // Warmth and rain, month by month.
    let wettest = t.rain_mm.iter().copied().fold(1.0, f32::max);
    let (hot, cold) = t.warmth_c.iter().fold((f32::MIN, f32::MAX), |(a, b), x| (a.max(*x), b.min(*x)));
    out.push(pair(term(c.w("tract.weather"), TextLook::Small, tip("tract.weather")), small(c.say(&Said::new("tract.warmth").with(Arg::Number(f64::from(cold), Unit::Degrees)).with(Arg::Number(f64::from(hot), Unit::Degrees)).with(Arg::Number(f64::from(t.rain_mm.iter().sum::<f32>()), Unit::Millimetres))))));
    out.push(El::Bar { parts: (0..12).map(|m| (1.0 / 12.0, inks::shade(inks::navy(), t.rain_mm[m] / wettest), Some(tip(format!("month.{}", super::frame::MONTHS[m])).part("tract.rain", f64::from(t.rain_mm[m]), Unit::Millimetres).part("tract.warm", f64::from(t.warmth_c[m]), Unit::Degrees)))).collect(), high: 8.0 });
    // What lies below, where somebody knows of it.
    let beds: Vec<El<Act>> = land.beds.iter().filter(|(id, l)| l.heap.is_none() && l.edge.holds(spot) && c.board().lodes.get(*id).is_some_and(|x| x.found.is_some())).map(|(id, _)| thing_link(c, Thing::Bed(id))).collect();
    if !beds.is_empty() { out.push(faint(c.w("tract.below"))); out.push(column(1.0, beds)); }
}

fn site(c: &Ctx, id: SiteId, out: &mut Vec<El<Act>>) {
    let Some(s) = c.sight.land.sites.get(id) else { return };
    out.push(head(c, Thing::Site(id), s.town.map_or(Vec::new(), |t| vec![thing_link(c, Thing::Town(t))])));
    if let Some(d) = s.gone { out.push(El::Text { text: c.say(&Said::new("site.gone").with(Arg::Day(d))), look: TextLook::Bad }); }
    out.push(pair(small(c.w("site.since")), small(s.since.year().to_string())));
    out.push(pair(small(c.w("site.holder")), thing_of_party(s.holder).map_or_else(|| small(c.say(&party(s.holder))), |t| thing_link(c, t))));
    out.push(pair(small(c.w("site.area")), small(c.num(s.edge.area_m2() / 10_000.0, Unit::Hectares))));
}

fn project(c: &Ctx, id: ProjectId, out: &mut Vec<El<Act>>) {
    let Some(p) = c.board().projects.get(id) else { return };
    out.push(head(c, Thing::Project(id), vec![thing_link(c, Thing::Town(p.town))]));
    // A shop that mends is never finished, and nobody begins it.
    if c.board().menders.binary_search(&id).is_ok() { return; }
    let state = match p.state {
        board::ProjectState::Waiting => "project.waiting",
        board::ProjectState::Rising => "project.rising",
        board::ProjectState::Stopped => "project.stopped",
        board::ProjectState::Finished => "project.finished",
        board::ProjectState::GivenUp => "project.given_up",
    };
    out.push(row(8.0, vec![term(c.w(state), TextLook::Body, tip(state)), fill(gauge(f64::from(p.share_done), inks::orange(), 8.0)), small(c.num(f64::from(p.share_done), Unit::Share))]));
    let (word, day) = p.risen.map_or(("project.planned", p.since), |d| ("project.begun", d));
    out.push(pair(small(c.w(word)), small(c.arg(Arg::Day(day)))));
    if matches!(p.state, board::ProjectState::Rising | board::ProjectState::Waiting) { out.push(pair(term(c.w("project.ready"), TextLook::Small, tip("project.ready")), small(c.arg(Arg::Day(p.ready))))); }
    out.push(pair(small(c.w("term.hands")), small(c.num(f64::from(p.hands), Unit::Count))));
}

/// What a name on the land stands for, and how large or how high it is.
pub(crate) fn lie_tip(c: &Ctx, lie: &land::name::Lie) -> ui::Tip {
    use land::name::LieKind::*;
    let about = tip(lie.kind.word()).title(Arg::Name(c.names.lie(&lie.name)));
    match lie.kind {
        River => about.number(lie.km, Unit::Kilometres),
        Summit => about.number(f64::from(lie.high_m), Unit::Metres),
        Head => about,
        _ => about.number(lie.km * lie.km, Unit::SquareKm),
    }
    .says(Said::new(if lie.kind == River { "land.named.river" } else { "land.named" }).with(Arg::Name(c.names.lie(&c.sight.land.names().region))))
}

fn reach(c: &Ctx, id: ReachId, out: &mut Vec<El<Act>>) {
    let Some(r) = c.sight.land.reaches.get(id) else { return };
    out.push(head(c, Thing::Reach(id), Vec::new()));
    if let Some(river) = c.sight.land.names().river(id) { out.push(pair(small(c.w("river.long")), small(c.num(river.km, Unit::Kilometres)))); }
    let mean: f32 = r.flow.iter().sum::<f32>() / 12.0;
    out.push(pair(term(c.w("river.flow"), TextLook::Body, tip("river.flow")), body(c.num(f64::from(mean), Unit::CubicMetresASecond))));
    let most = r.flow.iter().copied().fold(1e-6, f32::max);
    out.push(El::Bar { parts: (0..12).map(|m| (1.0 / 12.0, inks::shade(inks::navy(), r.flow[m] / most), Some(tip(format!("month.{}", super::frame::MONTHS[m])).number(f64::from(r.flow[m]), Unit::CubicMetresASecond)))).collect(), high: 10.0 });
    out.push(pair(small(c.w("river.wide")), small(c.num(f64::from(r.wide_m), Unit::Metres))));
    out.push(pair(small(c.w("river.deep")), small(c.num(f64::from(r.deep_m), Unit::Metres))));
    // Falling water: a cubic metre a second that drops a metre is ten kilowatts.
    out.push(pair(term(c.w("river.fall"), TextLook::Body, tip("river.fall")), row(6.0, vec![small(c.num(f64::from(r.fall_m), Unit::Metres)), small(c.num(f64::from(mean * r.fall_m) * 9.81, Unit::Kilowatts))])));
    if r.tidal { out.push(small(c.w("river.tidal"))); }
    // Past all of its own stretches, to the river it ends in.
    let (names, reaches) = (c.sight.land.names(), &c.sight.land.reaches);
    let own = names.river(id).map(|l| &l.name);
    let mut down = r.down;
    for _ in 0..reaches.len() {
        match down { Some(d) if own.is_some() && names.river(d).map(|l| &l.name) == own => down = reaches.get(d).and_then(|r| r.down), _ => break }
    }
    if let Some(d) = down { out.push(pair(small(c.w("river.down")), thing_link(c, Thing::Reach(d)))); }
}

fn lake(c: &Ctx, id: LakeId, out: &mut Vec<El<Act>>) {
    let Some(l) = c.sight.land.lakes.get(id) else { return };
    out.push(head(c, Thing::Lake(id), Vec::new()));
    out.push(pair(small(c.w("lake.area")), small(c.num(l.edge.area_m2() / 1.0e6, Unit::SquareKm))));
    out.push(pair(small(c.w("lake.level")), small(c.num(f64::from(l.level_m), Unit::Metres))));
    if l.salt { out.push(small(c.w("lake.salt"))); }
    if let Some(d) = l.dam { out.push(pair(small(c.w("lake.dam")), thing_link(c, Thing::Site(d)))); }
}
