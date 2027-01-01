//! Every graph there is (design page 19, "Graphs"), out of the one list that `views` keeps.
//! What a graph shows is worked out there; here it is only drawn, by its kind: lines,
//! shares laid on one another, rows of bars, dots, streams, and the rings round a town.

use super::{Ctx, cards, tips};
use crate::act::{Act, Side};
use crate::figures::Points;
use crate::inks;
use crate::parts::*;
use crate::running::Once;
use base::*;
use board::Thing;
use land::Use;
use record::{At, Figure};
use std::sync::Arc;
use ui::{El, Graph, GraphLine, Knot, Sankey, TextLook};
use views::graphs::{About, GraphKind, GraphSpec, Plotted, find, plot};

/// What a graph is asked about: whatever is chosen that it can use. None if it needs
/// something that is not chosen.
fn about(c: &Ctx, spec: &GraphSpec) -> Option<Vec<Figure>> {
    let first = spec.measures.first().copied().unwrap_or("people");
    let one = |at: At| Figure::of(first, at).or_else(|| Figure::of("people", at)).map(|f| vec![f]);
    let ware = |g: GoodId| c.facts().find.good_ware[g];
    match spec.about {
        About::Region => one(At::Region),
        About::RegionOrTown => one(c.town().map_or(At::Region, At::Town)),
        About::Town => one(At::Town(c.town()?)),
        About::Good => {
            let w = ware(c.run.choice.good?);
            one(c.town().map_or(At::Ware(w), |t| At::TownWare(t, w)))
        }
        About::Works => if let Some(Thing::Works(w)) = c.run.choice.place { one(At::Works(w)) } else { None },
        About::Land => if let Some(Thing::Tract(t)) = c.run.choice.place { one(At::Tract(t)) } else { None },
        // Several goods side by side: the chosen one, those pinned, and those with a star.
        About::Figures => {
            let mut goods: Vec<GoodId> = c.run.choice.good.into_iter().collect();
            goods.extend(c.run.pins.iter().filter_map(|p| if let Thing::Good(g) = p { Some(*g) } else { None }));
            goods.extend(c.st.kept.stars.iter().filter_map(|s| c.facts().good(s)));
            let mut seen = Vec::new();
            for g in goods { if !seen.contains(&g) && seen.len() < 8 { seen.push(g); } }
            let all: Vec<Figure> = seen.into_iter().filter_map(|g| Figure::of(first, At::Ware(ware(g)))).collect();
            (!all.is_empty()).then_some(all)
        }
    }
}

/// A graph worked out of this reading, and held until the next.
pub(crate) fn plotted(c: &Ctx, held: &Once<Plotted>, spec: &'static GraphSpec, of: &[Figure]) -> Arc<Plotted> {
    let mark = of.iter().fold(key_of(spec.key), |k, f| k.and(key_of(&format!("{:?}", f.at)).0)).and(c.run.span.unwrap_or(0) as u64).0;
    held.get(c.number, mark, || {
        let to = c.day();
        let first = c.record.first().unwrap_or(Day::FIRST);
        let from = c.run.span.map_or(first, |y| (to - y * calendar::DAYS_IN_YEAR).max(first));
        plot(spec, of, c.sight, c.record, from, to)
    })
}

pub(crate) fn page(c: &Ctx) -> El<Act> {
    // "Over time" and "side by side" stand on the timeline.
    let all: Vec<&'static GraphSpec> = views::graphs::graphs().iter().filter(|g| !matches!(g.kind, GraphKind::Line | GraphKind::Lines)).collect();
    let put = c.st.put("graphs.which");
    let Some(spec) = all.iter().find(|g| g.key == put).or(all.first()).copied() else { return El::Nothing };
    let list = all.iter().map(|g| (c.w(&g.name().0), Act::Put("graphs.which".to_string(), g.key.to_string()), g.key == spec.key)).collect();
    let spans = [(None, "span.all"), (Some(50), "span.50"), (Some(10), "span.10")];
    let mut out = vec![
        row(8.0, vec![choices("graphs.which", list), spring(), tipped(c.w("figures"), Act::Show(Side::Figures), tip("figures"))]),
        body(c.w(&spec.question().0)),
        about_line(c, spec),
        row(6.0, vec![
            choices("graphs.span", spans.iter().map(|s| (c.w(s.1), Act::Span(s.0), c.run.span == s.0)).collect()),
            spring(),
            // Of the graphs on this page only these have a scale that can go by ratio, and they do so to begin with.
            if spec.kind == GraphKind::FromOneStart { toggle(c.w("graph.by_ratio"), by_ratio(c, spec), Act::ByRatio(!c.run.by_ratio), Some(tip("graph.by_ratio"))) } else { El::Nothing },
        ]),
    ];
    out.push(match about(c, spec) {
        Some(of) => fill(scroll("graphs", draw(c, spec, &plotted(c, &c.run.worked.graph, spec, &of), 300.0))),
        None => small(c.w(match spec.about {
            About::Town => "graphs.needs.town",
            About::Works => "graphs.needs.works",
            About::Land => "graphs.needs.land",
            _ => "graphs.needs.good",
        })),
    });
    column(8.0, out)
}

/// Is it drawn by ratio? The button turns round what a graph is by itself.
fn by_ratio(c: &Ctx, spec: &GraphSpec) -> bool { spec.by_ratio != c.run.by_ratio }

/// What it tells of just now.
fn about_line(c: &Ctx, spec: &GraphSpec) -> El<Act> {
    let good = c.run.choice.good.map(|g| c.thing(Thing::Good(g)));
    let place = c.town().map_or_else(|| c.w("name.region"), |t| c.thing(Thing::Town(t)));
    faint(match spec.about {
        About::Good => good.map_or(place.clone(), |g| format!("{g} · {place}")),
        About::Region => c.w("name.region"),
        About::Figures => c.w("graphs.of_goods"),
        About::Works | About::Land => c.run.choice.place.map_or_else(String::new, |p| c.thing(p)),
        About::RegionOrTown | About::Town => place,
    })
}

// ---------------------------------------------------------------- drawing, by kind

pub(crate) fn draw(c: &Ctx, spec: &GraphSpec, p: &Plotted, high: f32) -> El<Act> {
    let nothing = p.lines.is_empty() && p.bars.is_empty() && p.dots.is_empty() && p.outward.is_empty() && p.flows.streams.is_empty();
    if nothing { return small(c.w("graphs.nothing")); }
    match spec.kind {
        GraphKind::Line | GraphKind::Lines | GraphKind::FromOneStart | GraphKind::SharesOverTime => over_time(c, spec, p, high),
        GraphKind::Ranking | GraphKind::Parts | GraphKind::Spread => bars(c, spec, p),
        GraphKind::Ages => ages(c, p),
        GraphKind::Dots => dots(c, p),
        GraphKind::FlowWidths => streams(c, p, high),
        GraphKind::OutwardFromTown => rings(c, p),
    }
}

fn num(c: &Ctx, n: f32, unit: Option<Unit>) -> String { c.st.words.short(f64::from(n), unit.unwrap_or(Unit::OfGood)) }

/// The ink of a thing is the same on every graph; what is no thing takes the next of the row.
fn ink(c: &Ctx, of: Option<&Option<Thing>>, n: usize) -> inks::Ink {
    match of.copied().flatten() {
        Some(Thing::Town(t)) => super::timeline::town_ink(c, t),
        Some(Thing::Good(g)) => inks::of_key(c.facts().goods[g].key),
        _ => inks::part(n),
    }
}

fn over_time(c: &Ctx, spec: &GraphSpec, p: &Plotted, high: f32) -> El<Act> {
    let stacked = spec.kind == GraphKind::SharesOverTime;
    let mut g: Graph = super::timeline::graph(c, Vec::new(), c.run.span, false);
    g.by_ratio = !stacked && by_ratio(c, spec);
    g.from_nought = spec.from_nought && !g.by_ratio;
    g.stacked = stacked;
    g.unit = p.unit;
    g.lines = p
        .lines
        .iter()
        .enumerate()
        .map(|(n, (name, points))| {
            let points: Points = points.clone();
            GraphLine { name: c.say(name), points, colour: if stacked { inks::part(n) } else { ink(c, p.line_of.get(n), n) }, dashed: false, faint: false, wide: 2.0 }
        })
        .collect();
    El::Graph { graph: g, high, pick: Some(|d| Act::ChooseDay(Some(d))) }
}

/// A name that opens its card, where it is the name of something. It stands in a place of a given width.
fn name(c: &Ctx, said: &Said, of: Option<&Option<Thing>>) -> El<Act> {
    match of.copied().flatten() {
        Some(t) if t != Thing::Region => cards::thing_link_in(c, t),
        _ => small(c.say(said)),
    }
}

/// A row for each, with a bar for each of its numbers: now, and at the beginning.
fn bars(c: &Ctx, spec: &GraphSpec, p: &Plotted) -> El<Act> {
    let most = p.bars.iter().flat_map(|b| &b.1).fold(1e-9f32, |m, n| m.max(n.abs()));
    let mut out = Vec::new();
    if p.columns.len() > 1 {
        out.push(row(10.0, p.columns.iter().enumerate().map(|(n, said)| row(4.0, vec![wide(10.0, El::Bar { parts: vec![(1.0, column_ink(n), None)], high: 10.0 }), faint(c.say(said))])).collect()));
    } else if let Some(said) = p.columns.first() {
        out.push(faint(c.say(said)));
    }
    for (n, (said, numbers)) in p.bars.iter().enumerate() {
        // The parts of a price have each an ink of their own; the rest are told by their place.
        let own = spec.kind == GraphKind::Parts;
        let lines = numbers.iter().enumerate().map(|(k, x)| {
            let share = f64::from(x.abs() / most);
            row(6.0, vec![fill(gauge(share, if *x < 0.0 { inks::falls() } else if own && k == 0 { inks::part(n) } else { column_ink(k) }, if k == 0 { 9.0 } else { 5.0 })), wide(64.0, if k == 0 { small(num(c, *x, p.unit)) } else { faint(num(c, *x, p.unit)) })])
        });
        out.push(row(8.0, vec![wide(140.0, name(c, said, p.bar_of.get(n))), fill(column(1.0, lines.collect()))]));
    }
    column(5.0, out)
}
fn column_ink(n: usize) -> inks::Ink { if n == 0 { inks::navy() } else { inks::faint(inks::grey(), 0.6) } }

/// Women to the left, men to the right, the oldest at the top.
fn ages(c: &Ctx, p: &Plotted) -> El<Act> {
    let most = p.bars.iter().flat_map(|b| &b.1).copied().fold(1.0f32, f32::max);
    let word = |n: usize| p.columns.get(n).map_or_else(String::new, |s| c.say(s));
    let mut out = vec![row(8.0, vec![wide(52.0, El::Nothing), fill(row(0.0, vec![spring(), small(word(0))])), fill(small(word(1)))])];
    for (said, n) in p.bars.iter().rev() {
        let [women, men] = [0, 1].map(|i| n.get(i).copied().unwrap_or(0.0));
        let about = tip("folk.age").title(Arg::Name(c.say(said))).part("group.women", f64::from(women), Unit::Count).part("group.men", f64::from(men), Unit::Count);
        let s = (women / most).clamp(0.0, 1.0);
        out.push(row(6.0, vec![
            wide(52.0, term(c.say(said), TextLook::Faint, about)),
            // One that grows to the left.
            fill(El::Bar { parts: vec![(1.0 - s, inks::pale(), None), (s, inks::part(4), None)], high: 9.0 }),
            fill(gauge(f64::from(men / most), inks::part(0), 9.0)),
        ]));
    }
    column(2.0, out)
}

/// A mark for each town: one number runs downward in steps, the other from left to right.
/// So a slope that would lean across a field of dots leans across these rows.
fn dots(c: &Ctx, p: &Plotted) -> El<Act> {
    const ROWS: usize = 12;
    const MARK: f32 = 0.012;
    let across: Vec<f32> = p.dots.iter().map(|d| d.1).filter(|x| *x > 0.0).collect();
    let (lo, hi) = across.iter().fold((f32::MAX, f32::MIN), |(a, b), x| (a.min(*x), b.max(*x)));
    let (low, top) = p.dots.iter().fold((f32::MAX, f32::MIN), |(a, b), d| (a.min(d.2), b.max(d.2)));
    if across.is_empty() || hi <= lo || top <= low { return small(c.w("graphs.nothing")); }
    let step = (hi / lo).ln() / ROWS as f32;
    let mut rows: Vec<Vec<(f32, usize)>> = vec![Vec::new(); ROWS];
    for (n, d) in p.dots.iter().enumerate().filter(|(_, d)| d.1 > 0.0) {
        let r = (((d.1 / lo).ln() / step) as usize).min(ROWS - 1);
        rows[r].push(((d.2 - low) / (top - low), n));
    }
    let mut out = vec![row(8.0, vec![wide(76.0, El::Nothing), faint(num(c, low, p.unit)), spring(), faint(num(c, top, p.unit))])];
    for (r, mut marks) in rows.into_iter().enumerate() {
        marks.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut parts = Vec::new();
        let mut at = 0.0f32;
        for (y, n) in marks {
            let y = (y * (1.0 - MARK)).max(at);
            if y + MARK > 1.0 { continue; }
            if y > at { parts.push((y - at, inks::pale(), None)); }
            let d = &p.dots[n];
            let of = p.dot_of.get(n).copied().flatten();
            let about = match of { Some(Thing::Town(t)) => tips::town(c, t), _ => tip("graphs").title(Arg::Name(c.say(&d.0))) };
            let about = about.part("graphs.down", f64::from(d.1), p.across.unwrap_or(Unit::OfGood)).part("graphs.across", f64::from(d.2), p.unit.unwrap_or(Unit::OfGood));
            parts.push((MARK, ink(c, p.dot_of.get(n), n), Some(about)));
            at = y + MARK;
        }
        if at < 1.0 { parts.push((1.0 - at, inks::pale(), None)); }
        let from = lo * (step * r as f32).exp();
        out.push(row(8.0, vec![wide(76.0, row(0.0, vec![spring(), faint(num(c, from, p.across))])), fill(El::Bar { parts, high: 13.0 })]));
    }
    column(3.0, out)
}

/// Flows as wide as their value. The foot says how much of the whole is drawn.
pub(crate) fn streams(c: &Ctx, p: &Plotted, high: f32) -> El<Act> {
    let f = &p.flows;
    let knots = |list: &[views::graphs::FlowKnot]| -> Vec<Knot<Act>> {
        list.iter()
            .map(|k| {
                let about = match k.of {
                    Some(Thing::Good(g)) => tips::good(c, g),
                    Some(Thing::Town(t)) => tips::town(c, t),
                    _ => tip("making").title(Arg::Name(c.say(&k.name))),
                };
                Knot { text: c.say(&k.name), value: f64::from(k.pounds), act: k.of.map(Act::Choose), tip: Some(about.number(f64::from(k.pounds), Unit::PoundsAYear)) }
            })
            .collect()
    };
    // A stream has the ink of the works it goes into or comes out of.
    let (first, last) = (f.left.len(), f.left.len() + f.middle.len());
    let ink_of = |a: usize, b: usize| {
        let middle = if (first..last).contains(&b) { b } else { a };
        inks::faint(inks::part(middle.saturating_sub(first)), 0.55)
    };
    let sankey = Sankey { left: knots(&f.left), middle: knots(&f.middle), right: knots(&f.right), streams: f.streams.iter().map(|(a, b, n)| (*a, *b, f64::from(*n), ink_of(*a, *b))).collect() };
    let foot = Said::new("making.drawn").with(Arg::Number(f.drawn as f64, Unit::Count)).with(Arg::Number(f.all as f64, Unit::Count)).with(Arg::Number(f64::from(f.value), Unit::Share));
    column(6.0, vec![El::Flows { flows: sankey, high }, faint(c.say(&foot))])
}

/// Rent and the use of the land by distance from the market: the picture in the book that
/// gave the game its name. Under it, how far out each crop and herd is found.
pub(crate) fn rings(c: &Ctx, p: &Plotted) -> El<Act> {
    let kinds = [(Use::Orchard, "use.orchard"), (Use::Plough, "use.plough"), (Use::Meadow, "use.meadow"), (Use::Pasture, "use.pasture"), (Use::Common, "use.common"), (Use::Wood, "use.wood"), (Use::Planted, "use.planted"), (Use::Idle, "use.idle"), (Use::Wild, "use.wild")];
    let place = |u: Use| kinds.iter().position(|k| k.0 == u);
    // There are nine of them and eight inks. What nobody uses has none of those.
    let ink = |i: usize| if kinds[i].0 == Use::Wild { inks::faint(inks::grey(), 0.35) } else { inks::part(i) };
    let dearest = p.outward.iter().map(|r| r.1).fold(1e-9f32, f32::max);
    let mut out = vec![flowing(8.0, 54, kinds.iter().enumerate().map(|(i, k)| {
        let text = c.w(k.1);
        (format!("{text}--"), row(4.0, vec![wide(10.0, El::Bar { parts: vec![(1.0, ink(i), None)], high: 10.0 }), small(text)]))
    }).collect())];
    for (km, rent, uses) in &p.outward {
        let parts = uses.iter().filter_map(|(u, share)| { let i = place(*u)?; Some((f64::from(*share), ink(i), Some(tip(kinds[i].1).number(f64::from(*share), Unit::Share)))) }).collect();
        out.push(row(6.0, vec![
            wide(46.0, faint(num(c, *km, Some(Unit::Kilometres)))),
            fill(bar(parts, 11.0)),
            wide(56.0, gauge(f64::from(rent / dearest), inks::gold(), 8.0)),
            wide(58.0, small(num(c, *rent, Some(Unit::PoundsAHectare)))),
        ]));
    }
    // From, middle and to, in kilometres: how far out each thing is grown.
    let far = p.outward.last().map_or(1.0, |r| r.0).max(1e-6);
    if !p.bars.is_empty() { out.push(term(c.w("graphs.how_far"), TextLook::Faint, tip("graphs.how_far"))); }
    for (n, (said, x)) in p.bars.iter().enumerate() {
        let [from, middle, to] = [0, 1, 2].map(|i| (x.get(i).copied().unwrap_or(0.0) / far).clamp(0.0, 1.0));
        let (middle, to) = (middle.max(from), to.max(middle).max(from));
        let parts = vec![(from, inks::pale(), None), (middle - from, inks::shade(inks::part(2), 0.5), None), (to - middle, inks::shade(inks::part(2), 1.0), None), (1.0 - to, inks::pale(), None)];
        out.push(row(6.0, vec![wide(110.0, name(c, said, p.bar_of.get(n))), fill(El::Bar { parts, high: 8.0 }), wide(58.0, small(num(c, x.get(1).copied().unwrap_or(0.0), Some(Unit::Kilometres))))]));
    }
    column(2.0, out)
}

/// The rings round one town, for its card.
pub(crate) fn outward(c: &Ctx, town: TownId) -> El<Act> {
    let (Some(spec), Some(of)) = (find("outward"), Figure::of("people", At::Town(town))) else { return El::Nothing };
    let p = plotted(c, &c.run.worked.outward, spec, &[of]);
    column(4.0, vec![term(c.w("town.rings"), TextLook::Heading, tip("town.rings")), draw(c, spec, &p, 0.0)])
}

/// What goes into a town, what is made of it, and where it goes; and the same for the region.
pub(crate) fn making(c: &Ctx, town: Option<TownId>) -> El<Act> {
    let head = match town { Some(t) => c.say(&Said::new("making.of_town").with(Arg::Town(t))), None => c.w("making.of_region") };
    let top = row(8.0, vec![
        fill(term(head, TextLook::Heading, tip("making"))),
        if town.is_some() { button(c.w("name.region"), Act::Show(Side::Making(None))) } else { El::Nothing },
    ]);
    let spec = find(if town.is_some() { "making_of_town" } else { "making_of_region" });
    let (Some(spec), Some(of)) = (spec, Figure::of("people", town.map_or(At::Region, At::Town))) else { return top };
    let p = plotted(c, &c.run.worked.making, spec, &[of]);
    let high = (c.st.size[1] - 260.0).clamp(280.0, 900.0) / c.st.settings.text.max(1.0);
    scroll("making", column(8.0, vec![top, draw(c, spec, &p, high)]))
}
