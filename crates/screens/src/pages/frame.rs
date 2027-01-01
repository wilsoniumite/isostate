//! The frame of the game: a box that finds anything and a rail of pages at the left edge,
//! one panel beside them, the date and the maps at the right, the years along the foot, and
//! the names of towns over the land.

use super::{Ctx, FOOT, RAIL, State, Sure, page_word, place};
use crate::act::{Act, Side};
use crate::inks;
use crate::naming::arg_of;
use crate::parts::*;
use crate::tool::Placing;
use crate::{Page, pages};
use base::*;
use board::Thing;
use draw::Rect;
use std::collections::BTreeMap;
use ui::{El, LinkKind, Place, TextLook};

pub(crate) fn places(st: &State) -> Vec<Place<Act>> {
    let Some(run) = &st.run else { return Vec::new() };
    let Some(c) = Ctx::of(st, run) else {
        // An opened game is there before its first month has been read out.
        return vec![place(st.middle(320.0, 44.0), panel(small(st.w("loading.begins"))))];
    };
    let mut out = labels(&c);
    if run.hidden {
        // Everything but the region is away. The keys of the maps that are on stay, small.
        if !run.views.is_empty() {
            let at = st.room(false).maps;
            let high = (90.0 * run.views.len() as f32 + 24.0).min(at.h);
            out.push(place(Rect { y: 12.0, h: high, ..at }, panel(pages::maps::keys_only(&c))));
        }
        return out;
    }
    let room = st.room(run.graph_out);
    out.push(place(room.rail, El::Panel { pad: 6.0, kid: Box::new(rail(&c)) }));
    out.push(place(room.find, El::Input { id: id("find"), text: st.typed("find").to_string(), hint: st.w("find.hint"), act: Act::Find }));
    if let Some(side) = run.side { out.push(place(room.panel, panel(sidebar(&c, side)))); }
    else if pages::questions::shown(&c) { out.push(pages::questions::card(&c, room.panel)); }
    out.push(place(room.date, panel(date(&c))));
    if st.maps_shown(run) { out.push(place(room.maps, panel(pages::maps::column_of_maps(&c)))); }
    if run.graph_out { out.push(pages::timeline::grown(&c, room.graph)); }
    out.push(pages::timeline::foot(&c, room.foot));

    // Between the panel and the maps: news that slides in, a note being written, what is in
    // the hand.
    let beside = if run.side.is_some() { room.panel } else { room.rail };
    let left = beside.x + beside.w + 12.0;
    let right = room.maps.x - 12.0;
    out.extend(pages::news::slides(&c, right, 12.0));
    let middle = |high: f32, up: f32| Rect { x: (left + (right - left - 460.0).max(0.0) / 2.0).max(left), y: up - high - 10.0, w: 460.0_f32.min((right - left).max(200.0)), h: high };
    let floor = if run.graph_out { room.graph.y } else { room.foot.y };
    let mut up = floor;
    let k = st.settings.text.max(1.0);
    if run.writing.is_some() {
        let at = middle(92.0 * k, up);
        up = at.y;
        out.push(place(at, panel(pages::notes::line(&c))));
    }
    if let Some(hand) = in_the_hand(&c) {
        let at = middle(if run.preview.as_ref().is_some_and(|p| p.sketch().is_some()) { 262.0 } else { 66.0 } * k, up);
        up = at.y;
        out.push(place(at, panel(hand)));
    }
    if let Some(stopped) = &run.standing.stopped {
        let said = Said::new("stopped").with(Arg::Day(stopped.day));
        let why = stopped.faults.first().map(|f| c.w(&f.what)).or_else(|| stopped.others.first().map(|o| c.w(o))).unwrap_or_default();
        out.push(place(middle(110.0 * k, up), panel(column(4.0, vec![El::Text { text: c.say(&said), look: TextLook::Bad }, small(c.w("stopped.about")), faint(why)]))));
    } else if let Some(t) = &run.standing.trouble {
        out.push(place(middle(56.0 * k, up), panel(El::Text { text: c.say(t), look: TextLook::Bad })));
    }
    out.extend(pages::maps::pointer(&c));
    if st.put("menu") == "open" { out.push(menu(&c, room.rail)); }
    if let Some((at, el)) = pages::editing::here(&c) {
        let (w, high) = (340.0 * k, 330.0 * k);
        let y = (at[1] + 10.0).min(st.size[1] - high).max(8.0);
        out.push(place(Rect { x: (at[0] + 10.0).min(st.size[0] - w - 8.0).max(8.0), y, w, h: st.size[1] - y - 8.0 }, panel(el)));
    }
    out
}

// ---------------------------------------------------------------- the rail

fn rail(c: &Ctx) -> El<Act> {
    let written = c.st.words_on_rail();
    let name = |word: &str| if written { c.w(word) } else { String::new() };
    let one = |(page, word): &(Page, &'static str)| pictured(c.icon(word), name(word), c.run.side == Some(Side::Page(*page)), Act::Open(*page), Some(tip(*word)));
    let mut kids: Vec<El<Act>> = RAIL.iter().map(one).collect();
    kids.push(spring());
    if c.other().is_some() || c.run.standing.compared_since.is_some() {
        kids.push(pictured(c.icon("page.compare"), name("page.compare"), c.run.side == Some(Side::Compare), Act::Show(Side::Compare), Some(tip("page.compare"))));
    }
    if c.run.surprise.is_some() { kids.push(pictured(c.icon("page.surprise"), name("page.surprise"), c.run.side == Some(Side::Surprise), Act::Show(Side::Surprise), Some(tip("page.surprise")))); }
    if !c.run.game.notes.is_empty() { kids.push(pictured(c.icon("page.notes"), name("page.notes"), c.run.side == Some(Side::Notes), Act::Show(Side::Notes), Some(tip("page.notes")))); }
    kids.extend(FOOT.iter().map(one));
    let open = c.st.put("menu") == "open";
    kids.push(pictured(c.icon("page.menu"), name("page.menu"), open, Act::Put("menu".to_string(), if open { String::new() } else { "open".to_string() }), Some(tip("page.menu"))));
    // What scrolls keeps some room free at its right, and here as much at its left.
    scroll("rail", row(0.0, vec![El::Space(9.0), fill(column(4.0, kids))]))
}

/// The menu opens beside the rail, over whatever is there.
fn menu(c: &Ctx, rail: Rect) -> Place<Act> {
    let k = c.st.settings.text.max(1.0);
    let line = |word: &'static str, icon: &str, act: Act| pictured(c.icon(icon), c.w(word), false, act, None);
    let el = column(4.0, vec![
        line("menu.save", "picture", Act::Order(game::Order::SaveNow)),
        line("menu.load", "load", Act::ToKeptGames),
        line("menu.settings", "settings", Act::ToSettings),
        line("menu.start", "back", Act::ToStart),
    ]);
    let high = 156.0 * k;
    let at = Rect { x: rail.x + rail.w + 8.0, y: (rail.y + rail.h - high).max(4.0), w: 150.0 * k, h: high };
    place(at, El::Panel { pad: 10.0, kid: Box::new(el) })
}

// ---------------------------------------------------------------- the panel and its trail

fn sidebar(c: &Ctx, side: Side) -> El<Act> {
    let body = match side {
        Side::Page(p) => match p {
            Page::Goods => pages::goods::page(c),
            Page::Towns => pages::towns::page(c),
            Page::People => pages::people::page(c),
            Page::Ideas => pages::ideas::page(c),
            Page::Money => pages::money::page(c),
            Page::Government => pages::government::page(c),
            Page::News => pages::news::page(c),
            Page::Edits => pages::edits::page(c),
            Page::Rules => pages::rules::page(c),
        },
        Side::Thing(t) => pages::cards::thing(c, t),
        Side::Story(t) => scroll("story", pages::story::of(c, t)),
        Side::Chronicle => scroll("chronicle", pages::story::chronicle(c)),
        Side::Making(t) => pages::graphs::making(c, t),
        Side::Matter(e) => pages::of_matter::page(c, e),
        Side::Graphs => pages::graphs::page(c),
        Side::Figures => pages::lookup::page(c),
        Side::Compare => scroll("compare", pages::compare::card(c)),
        Side::Notes => scroll("notes", pages::notes::page(c)),
        Side::Find => scroll("find.list", pages::find::page(c)),
        Side::Surprise => scroll("surprise", pages::surprise::card(c)),
        Side::Area => scroll("area", pages::area::page(c)),
    };
    let mut kids = vec![trail(c, side)];
    kids.extend(told_from(c));
    kids.push(fill(body));
    column(8.0, kids)
}

/// Whoever looks at an earlier day reads over every panel which month its figures are of; and as
/// long as part of it is told from the end of the year, that as well, with how far the month has come
/// that is being lived again.
fn told_from(c: &Ctx) -> Option<El<Act>> {
    let e = c.earlier()?;
    // Of years long gone only the year is written down, until a month of it has been lived again.
    let month = if e.by_year { Arg::Year(e.month.year()) } else { Arg::Name(c.month(e.month)) };
    let line = if e.state == e.month { Said::new("earlier.whole").with(month) } else { Said::new("earlier.written").with(month).with(Arg::Day(e.state)) };
    // The page under it does not move when the month has come.
    let under = high(3.0, e.coming.map_or(El::Nothing, |share| gauge(f64::from(share), inks::navy(), 3.0)));
    Some(column(3.0, vec![term(c.say(&line), TextLook::Small, tip("earlier")), under]))
}

/// "Region › Blackford › Coal", which leads back.
fn trail(c: &Ctx, side: Side) -> El<Act> {
    let step = |text: String, act: Act| El::Link { text, kind: LinkKind::Term, act, tip: None };
    let mut kids = vec![step(c.w("name.region"), Act::Choose(Thing::Region))];
    let mut add = |el: El<Act>| {
        kids.push(faint("›"));
        kids.push(el);
    };
    let here = match side { Side::Thing(t) => Some(t), _ => None };
    let told_of = if let Side::Story(t) = side { Some(t) } else { here };
    if let Some(t) = c.town() && told_of != Some(Thing::Town(t)) { add(step(c.thing(Thing::Town(t)), Act::Choose(Thing::Town(t)))); }
    match side {
        Side::Thing(t) if t != Thing::Region => add(small(c.thing(t))),
        Side::Thing(_) => {}
        Side::Page(p) => add(small(c.w(page_word(p)))),
        Side::Story(t) => {
            add(step(c.thing(t), Act::Choose(t)));
            add(small(c.w("story")));
        }
        Side::Chronicle => add(small(c.w("chronicle"))),
        Side::Making(_) => add(small(c.w("making"))),
        Side::Matter(_) => add(small(c.w("matter.page"))),
        Side::Graphs => add(small(c.w("graphs"))),
        Side::Figures => add(small(c.w("figures"))),
        Side::Compare => add(small(c.w("page.compare"))),
        Side::Notes => add(small(c.w("page.notes"))),
        Side::Find => add(small(c.w("find"))),
        Side::Surprise => add(small(c.w("page.surprise"))),
        Side::Area => add(small(c.w("area"))),
    }
    // A long trail goes on in a second line, and the two marks stay where they are.
    let back = if c.run.before.is_empty() { El::Nothing } else { mark(c.icon("back"), 16.0, Act::Back, tip("back")) };
    row(6.0, vec![fill(row(6.0, kids)), back, mark(c.icon("close"), 16.0, Act::Close, tip("close"))])
}

// ---------------------------------------------------------------- date and speed

fn date(c: &Ctx) -> El<Act> {
    let run = c.run;
    let date = run.today().date();
    let playing = run.playing();
    // Every day is lived, so the day stands there. It also shows how fast the years go by.
    let when = c.st.words.date_in_full(run.today());
    let about = tip("date").says(Said::new("date.of_year").with(Arg::Number(f64::from(run.today().of_year() + 1), Unit::Count)).with(Arg::Number(f64::from(calendar::DAYS_IN_YEAR), Unit::Count)));
    let speed = format!("speed.{}", crate::name_of_speed(run.speed));
    // By the people and not by their towns: those of a market that was given up yesterday are still somewhere.
    let [people, towns] = *run.worked.heads.get(c.number, 0, || {
        let all = c.board().groups.rows().iter().filter(|g| g.gone.is_none()).map(|g| g.women + g.men + g.children).sum();
        [all, c.board().towns_alive().map(|(_, t)| t.people).sum::<u32>().min(all)]
    });
    let mut kids = vec![
        row(8.0, vec![
            fill(El::Term { text: when, look: TextLook::Heading, tip: about, act: None }),
            row(4.0, vec![
                El::Icon { icon: c.icon("people"), size: 13.0, tip: None, act: None },
                term(c.st.words.short(f64::from(people), Unit::Count), TextLook::Small, tip("term.all_people").figure(c.figure(crate::figures::ALL_PEOPLE, record::At::Region)).part("towns.card.people.town", f64::from(towns), Unit::Count).part("towns.card.people.land", f64::from(people - towns), Unit::Count)),
            ]),
        ]),
        row(6.0, vec![
            El::Button { text: c.w(if playing { "time.pause" } else { "time.play" }), icon: Some(c.icon(if playing { "pause" } else { "play" })), on: playing, off: false, act: Act::PlayPause, tip: Some(tip("time.play")) },
            button("−", Act::Slower),
            fill(term(c.w(&speed), TextLook::Body, tip("time.speed"))),
            button("+", Act::Faster),
        ]),
    ];
    kids.extend(southern(c, date.month));
    // What is being worked out, or else the pace that is really kept, or the season.
    let wanted = run.speed.seconds_a_year();
    let really = run.standing.seconds_a_year;
    if let Some((said, share)) = &run.standing.busy {
        kids.push(small(c.say(said)));
        kids.push(gauge(f64::from(*share), inks::navy(), 4.0));
    } else if playing && wanted.is_none_or(|w| really > w * 1.3) && really > 0.0 {
        kids.push(spoken(c.say(&Said::new("time.really").with(Arg::Number(f64::from(really), Unit::Ratio))), TextLook::Faint, tip("time.really")));
    } else {
        let focus = c.st.settings.narrow_focus;
        kids.push(row(5.0, vec![
            toggle(c.w("season.hold"), run.season.is_some(), Act::Season(if run.season.is_some() { None } else { Some(run.light().season) }), Some(tip("season.hold"))),
            toggle(c.w("light.night"), run.hour.is_some(), Act::Hour(if run.hour.is_some() { None } else { Some(crate::EVENING) }), Some(tip("light.night"))),
            toggle(c.w("light.focus"), focus, Act::Setting("narrow_focus".to_string(), if focus { "no" } else { "yes" }.to_string()), Some(tip("light.focus"))),
        ]));
    }
    // What is held can be moved: the day of the year, the hour of the day.
    let word = |text: String, tip: ui::Tip| wide(64.0, term(text, TextLook::Small, tip));
    if let Some(s) = run.season {
        let month = MONTHS[(s * 12.0) as usize % 12];
        kids.push(row(6.0, vec![
            word(c.w(&format!("month.{month}")), tip("season.hold")),
            fill(El::Slider { id: id("season"), lo: 0.0, hi: 1.0, at: f64::from(s), ticks: vec![(0.45, inks::gold())], act: |s| Act::Season(Some(s as f32)) }),
        ]));
    }
    if let Some(h) = run.hour {
        let minutes = (h * 60.0).round() as u32;
        kids.push(row(6.0, vec![
            word(format!("{:02}:{:02}", minutes / 60 % 24, minutes % 60 / 15 * 15), tip("light.hour")),
            fill(El::Slider { id: id("hour"), lo: 0.0, hi: 23.75, at: f64::from(h), ticks: vec![(6.0, inks::gold()), (12.0, inks::gold()), (18.0, inks::gold())], act: |h| Act::Hour(Some((h as f32 * 4.0).round() / 4.0)) }),
        ]));
    }
    column(6.0, kids)
}

/// Where the sun stands in the north at noon the year is turned round: snow in June and sheaves in February.
/// Whoever has not looked at the planet's latitudes would take that for a fault, so it stands under the date.
fn southern(c: &Ctx, month: Month) -> Option<El<Act>> {
    /// Nearer to the equator than this no month is a winter.
    const SEASONS_FROM: f64 = 15.0;
    let lat = c.sight.land.region.middle.lat;
    if lat >= 0.0 { return None; }
    // December to February, March to May and so on, half a year on from the north.
    let season = ["summer", "autumn", "winter", "spring"][(month.0 as usize + 1) / 3 % 4];
    let word = if lat > -SEASONS_FROM { "date.south".to_string() } else { format!("date.south.{season}") };
    Some(term(c.w(&word), TextLook::Small, tip("date.south")))
}

pub(crate) const MONTHS: [&str; 12] = ["january", "february", "march", "april", "may", "june", "july", "august", "september", "october", "november", "december"];

// ---------------------------------------------------------------- names over the land

/// The numbers that the views on one side put under the names of towns.
fn figures_in(layers: &[scene::Layer]) -> BTreeMap<TownId, &String> {
    layers.iter().filter_map(|l| if let scene::Layer::Figures { figures } = l { Some(figures) } else { None }).flatten().map(|f| (f.0, &f.1)).collect()
}

/// Seconds in which a name on the land comes and goes.
const COMES_IN_S: f32 = 0.2;

/// Where each name stands. One that would hide another, or that a panel or the edge of the
/// window would cut in two, is left out. What is chosen keeps its name, at the edge of the
/// free window if it lies beyond.
fn labels(c: &Ctx) -> Vec<Place<Act>> {
    let run = c.run;
    let Some(sight) = &run.sight else { return Vec::new() };
    let [w, h] = c.st.size;
    let k = c.st.settings.text.max(1.0);
    // The panels that lie over the land just now, and the window that they leave free.
    let room = c.st.room(run.graph_out);
    let mut panels: Vec<Rect> = Vec::new();
    let free = c.st.free_window(run);
    if !run.hidden {
        panels.extend([room.find, room.rail, room.date, room.foot]);
        if run.side.is_some() { panels.push(room.panel); } else if pages::questions::shown(c) { panels.push(pages::questions::card(c, room.panel).at); }
        if c.st.maps_shown(run) { panels.push(room.maps); }
        if run.graph_out { panels.push(room.graph); }
        panels.extend(pages::news::slides(c, room.maps.x - 12.0, 12.0).iter().map(|p| p.at));
    }
    let meet = |a: &Rect, b: &Rect| a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h;
    let mut taken: Vec<Rect> = Vec::new();
    let mut out = Vec::new();
    // Where the window cuts off a wide flow, the town at its other end, beside an arrow that is drawn with the other
    // marks over the land (`pointer`). Put up once the towns in the picture have their names: a town that had to give
    // way to such a one seemed to bear the other's name.
    let leaves = |taken: &mut Vec<Rect>, out: &mut Vec<Place<Act>>| for l in c.st.leaving(run) {
        let look = TextLook::Small;
        let text = c.thing(Thing::Town(l.town));
        let (wide, high) = ((c.st.ruler.wide(&text, look) + 12.0) * k, (c.st.ruler.high(look) + 4.0) * k);
        // Inward from the arrow, whichever side that is, and above or below where a town's name stands.
        let inward = if l.out { [-l.way[0], -l.way[1]] } else { l.way };
        let at = [l.at[0] + inward[0] * (wide / 2.0 + 18.0), l.at[1] + inward[1] * (high / 2.0 + 18.0)];
        let spots = [0.0, -1.0, 1.0, -2.0, 2.0].map(|n| n * (high + 6.0)).map(|by| Rect {
            x: (at[0] - wide / 2.0).clamp(free.x, (free.x + free.w - wide).max(free.x)),
            y: (at[1] + by - high / 2.0).clamp(free.y, (free.y + free.h - high).max(free.y)),
            w: wide,
            h: high,
        });
        let Some(rect) = spots.into_iter().find(|r| !panels.iter().chain(taken.iter()).any(|o| meet(r, o))) else { continue };
        taken.push(rect);
        let about = tip(if l.out { "flow.goes_to" } else { "flow.comes_from" }).title(Arg::Town(l.town));
        let named = Some(id(&format!("flow {} {:?}", l.out, l.town)));
        out.push(Place { named, ..place(rect, El::Panel { pad: 1.0, kid: Box::new(row(0.0, vec![spring(), El::Term { text, look, tip: about, act: Some(Act::GoTo(Thing::Town(l.town))) }, spring()])) }) });
    };
    let mut to_put = true;
    let mut names = run.stage.labels(sight, &run.camera.now);
    let chosen = run.choice.place;
    names.sort_by(|a, b| (Some(b.of) == chosen).cmp(&(Some(a.of) == chosen)).then(b.weight.total_cmp(&a.weight)));
    // A view may put a number under each name; side by side there is another one beyond the
    // line.
    let parted = run.layers.iter().find_map(|l| if let scene::Layer::Parted { at, left, right } = l { Some((*at * w, left, right)) } else { None });
    let (figures, beyond) = match parted {
        Some((line, left, right)) => (figures_in(left), Some((line, figures_in(right)))),
        None => (figures_in(&run.layers), None),
    };
    // The face of a cut names its layers: these keys are of rocks and ores. They are smaller
    // than the names of towns, and go before them where both want one spot.
    let cut = run.cut.as_ref().and_then(|x| x.face.as_ref());
    // A name that was not there in the last picture comes by degrees. One that was, and has lost its place to
    // another or is left out from here, is written after all others and thinner each time, until it is gone.
    let before = std::mem::take(&mut *run.names.borrow_mut());
    // Those of the first picture are there at once, and after a slow one nothing leaps.
    let step = if before.here.is_empty() { 1.0 } else { ((c.st.clock - before.at) as f32).clamp(0.0, 0.06) / COMES_IN_S };
    let known = |l: &scene::Label| before.here.iter().find(|b| b.0.of == l.of && b.0.text == l.text).map_or(0.0, |b| b.1);
    let mut here: Vec<(scene::Label, f32)> = Vec::new();
    let goes = before.here.iter().map(|(l, shown)| (l, false, Some(shown - step)));
    for (l, on_face, left) in cut.into_iter().flat_map(|f| f.labels.iter().map(|l| (l, true, None))).chain(names.iter().map(|l| (l, false, None))).chain(goes) {
        if left.is_some_and(|left| left <= 0.0 || here.iter().any(|h| h.0.of == l.of && h.0.text == l.text)) { continue; }
        if left.is_none() && !on_face && Some(l.of) != chosen && !matches!(l.of, Thing::Town(_)) && std::mem::take(&mut to_put) { leaves(&mut taken, &mut out); }
        let at = Spot::from_m(l.at[0], l.at[1]);
        let up = l.at[2] - f64::from(sight.land.height(at));
        let Some(p) = c.st.seen(run, at, up) else { continue };
        // A works says what it makes, with the sign of it, and on another slip than a village has.
        let works = if let (Thing::Works(w), false) = (l.of, on_face) { Some(w) } else { None };
        let text = if on_face { c.w(&l.text) } else if l.lie.is_some() { c.names.lie(&l.text) } else if let Some(w) = works { c.names.works_in_full(w) } else { l.text.clone() };
        let sign = works.and_then(|w| c.names.main_good(w)).and_then(|g| super::pictured::of(c, Thing::Good(g)));
        let is_chosen = Some(l.of) == chosen;
        let look = if let Some(lie) = l.lie.filter(|_| !is_chosen) { if lie.is_water() { TextLook::OnWater } else { TextLook::OnLand } } else if is_chosen { TextLook::Title } else if l.weight > 0.6 && !on_face { TextLook::Heading } else { TextLook::Small };
        let under = l.under.as_ref().or(match l.of {
            Thing::Town(t) => match &beyond {
                Some((line, there)) if p[0] > *line => there.get(&t).copied(),
                _ => figures.get(&t).copied(),
            },
            _ => None,
        });
        const PAD: f32 = 4.0;
        /// The sign of a trade, and how far its name stands from it.
        const SIGN: f32 = 15.0;
        const SIGN_OFF: f32 = 3.0;
        let ruler = &c.st.ruler;
        let letters = ruler.wide(&text, look).max(under.map_or(0.0, |u| ruler.wide(u, TextLook::Faint)));
        let wide = (letters + 2.0 * PAD + 3.0 + if sign.is_some() { SIGN + SIGN_OFF } else { 0.0 }) * k;
        let high = (ruler.high(look) + if under.is_some() { ruler.high(TextLook::Faint) } else { 0.0 } + 2.0) * k;
        let above = if on_face { high / 2.0 } else { high + 6.0 };
        let mut rect = Rect { x: p[0] - wide / 2.0, y: p[1] - above, w: wide, h: high };
        if is_chosen {
            rect.x = rect.x.clamp(free.x, (free.x + free.w - wide).max(free.x));
            rect.y = rect.y.clamp(free.y, (free.y + free.h - high).max(free.y));
        }
        // One that is going may slip under a panel or over the edge meanwhile: the panels lie over it.
        let out_of_room = rect.x < 0.0 || rect.y < 0.0 || rect.x + wide > w || rect.y + high > h || panels.iter().any(|o| meet(&rect, o));
        if left.is_none() && out_of_room { continue; }
        let shown = match left {
            Some(left) => left,
            None => {
                if taken.iter().any(|o| meet(&rect, o)) { continue; }
                taken.push(rect);
                if on_face || is_chosen { 1.0 } else { (known(l) + step).min(1.0) }
            }
        };
        if !on_face { here.push((l.clone(), shown)); }
        // While a way is being laid from one town, the name of another is its other end.
        let act = match (&run.tool, l.of) {
            (Some(t), Thing::Town(there)) if t.what == "way" && t.thing != l.of => Act::Tool(crate::act::Pick::Town(there)),
            _ => Act::Choose(l.of),
        };
        let about = match l.of {
            _ if let Some(lie) = l.lie.and_then(|_| sight.land.names().all.iter().find(|n| n.name == l.text)) => super::card_places::lie_tip(c, lie),
            Thing::Town(t) => pages::tips::town(c, t),
            Thing::Bed(b) if on_face => bed_tip(c, b, &l.text),
            of => match arg_of(of) { Some(a) => tip(kind_word(of)).title(a), None => tip(kind_word(of)) },
        };
        let middle = |el: El<Act>| row(0.0, vec![spring(), el, spring()]);
        let name = El::Term { text, look, tip: about, act: Some(act) };
        let name = match sign { Some(icon) => row(SIGN_OFF, vec![El::Space(PAD), super::pictured::plain(icon, SIGN), name]), None => middle(name) };
        let el = match under {
            Some(u) => column(0.0, vec![name, middle(faint(u.clone()))]),
            None => name,
        };
        // The land's own names stand on the land, and all others on a slip of paper.
        let named = Some(id(&format!("{} {:?}", l.text, l.of)));
        out.push(Place { shown, named, ..place(rect, if look == TextLook::OnLand || look == TextLook::OnWater { el } else if works.is_some() && !is_chosen { El::Shade { pad: [0.0, 1.0], ink: Some(ui::Look::tan_warm()), kid: Box::new(el) } } else { El::Panel { pad: 1.0, kid: Box::new(el) } }) });
    }
    if to_put { leaves(&mut taken, &mut out); }
    // The scale of a cut: the numbers beside its marks.
    let scale = c.st.depths(run);
    let times = run.cut.as_ref().and_then(|c| c.face.as_ref()).map_or(1.0, |f| f.times);
    let about = || tip("maps.cut.scale").says(Said::new("maps.cut.times").with(Arg::Number(if times < 10.0 { (times * 10.0).round() / 10.0 } else { times.round() }, Unit::Count)));
    for (p, m) in scale.iter().take(scale.len().saturating_sub(1)).skip(1) {
        let text = c.num(*m, Unit::Metres);
        let rect = Rect { x: p[0] + 12.0, y: p[1] - 9.0 * k, w: (c.st.ruler.wide(&text, TextLook::OnLand) + 8.0) * k, h: 18.0 * k };
        if panels.iter().chain(&taken).any(|o| meet(&rect, o)) || rect.y + rect.h > h { continue; }
        out.push(place(rect, term(text, TextLook::OnLand, about())));
    }
    *run.names.borrow_mut() = crate::running::Names { here, at: c.st.clock };
    out
}

/// The pointer on a seam tells the ore, how deep, how rich, how much is left, who digs it.
fn bed_tip(c: &Ctx, bed: BedId, key: &str) -> ui::Tip {
    let about = tip(key.to_string());
    let Some(lode) = c.sight.land.beds.get(bed) else { return about };
    let left: f64 = lode.left.iter().map(|a| a.to_f64()).sum();
    let mut about = about
        .number(left, Unit::Tonnes)
        .part("planet.bed.deep_m", f64::from(lode.bed.top_m), Unit::Metres)
        .part("planet.bed.thick", f64::from(lode.bed.thick_m), Unit::Metres)
        .part("planet.bed.rich", f64::from(lode.bed.grade[0]), Unit::Share);
    for (id, w) in c.board().works.iter().filter(|(_, w)| w.lode == Some(bed)).take(2) {
        about = about.says(Said::new("bed.dug_by").with(Arg::Works(id)).with(Arg::Year(w.since.year()))).place(Thing::Works(id));
    }
    about
}

/// What kind of thing it is: "Works", "Railway", "Open land".
pub(crate) fn kind_word(thing: Thing) -> &'static str {
    match thing {
        Thing::Region => "kind.region",
        Thing::State => "kind.state",
        Thing::Town(_) => "kind.town",
        Thing::Village(_) => "kind.village",
        Thing::Tract(_) => "kind.tract",
        Thing::Site(_) => "kind.site",
        Thing::Street(_) => "kind.street",
        Thing::Link(_) => "kind.link",
        Thing::Bed(_) => "kind.bed",
        Thing::Heap(_) => "kind.heap",
        Thing::Reach(_) => "kind.reach",
        Thing::Lake(_) => "kind.lake",
        Thing::Works(_) => "kind.works",
        Thing::Firm(_) => "kind.firm",
        Thing::Group(_) => "kind.group",
        Thing::Bank(_) => "kind.bank",
        Thing::Project(_) => "kind.project",
        Thing::Good(_) => "kind.good",
        Thing::Recipe(_) => "kind.recipe",
        Thing::Idea(_) => "kind.idea",
        Thing::Law(_) => "kind.law",
        Thing::Trade(_) => "kind.trade",
        Thing::Want(_) => "kind.want",
        Thing::WayKind(_) => "kind.way_kind",
        Thing::Plant(_) => "kind.plant",
        Thing::Animal(_) => "kind.animal",
    }
}

// ---------------------------------------------------------------- in the hand, and questions

/// What the next click puts down, or the line of a way that waits to be built.
fn in_the_hand(c: &Ctx) -> Option<El<Act>> {
    let run = c.run;
    let close = || button(c.w("place.let_go"), Act::CloseTool);
    // A film takes a while, and says how far it is.
    if let Some(film) = &c.st.shots.film {
        let (taken, all) = film.so_far();
        let said = Said::new("film.taking").with(Arg::Number(taken as f64, Unit::Count)).with(Arg::Number(all as f64, Unit::Count));
        return Some(row(8.0, vec![fill(column(5.0, vec![body(c.say(&said)), gauge(taken as f64 / all.max(1) as f64, inks::navy(), 4.0)])), button(c.w("film.stop"), Act::StopFilm)]));
    }
    if let Some(p) = &run.preview { return Some(a_way(c, p)); }
    let said = match run.placing.as_ref()? {
        Placing::Town { people } => Said::new("place.town").with(Arg::Number(f64::from(*people), Unit::Count)),
        Placing::Works { recipe, .. } => Said::new("place.works").with(Arg::Recipe(*recipe)),
        Placing::Public { build, .. } => Said::new("place.public").with(Arg::Build(*build)),
        Placing::Way { kind, points } if points.is_empty() => Said::new("place.way.first").with(Arg::WayKind(*kind)),
        Placing::Way { kind, .. } => Said::new("place.way.second").with(Arg::WayKind(*kind)),
        Placing::Area { .. } => Said::new("place.area"),
        Placing::Brush { wide_m, .. } => {
            let sizes = crate::tool::BRUSHES.iter().enumerate().map(|(n, m)| (c.num(*m, Unit::Metres), Act::Brush(Some(format!("wide.{n}"))), (m - wide_m).abs() < 1.0)).collect();
            return Some(row(8.0, vec![fill(column(4.0, vec![small(c.w("place.brush")), choices("brush.wide", sizes)])), close()]));
        }
    };
    Some(row(8.0, vec![fill(body(c.say(&said))), close()]))
}

/// A way that is being drawn, or that waits to be built: its line, its cost, what it would be good
/// for and who would pay for it. What is under it stays while the next line is looked for.
fn a_way(c: &Ctx, p: &crate::tool::Preview) -> El<Act> {
    let kind = Arg::WayKind(p.kind);
    let mut hand = vec![spring()];
    if !p.done && c.run.placing.as_ref().is_some_and(|x| matches!(x, Placing::Way { points, .. } if points.len() > 1)) {
        hand.push(tipped(c.w("way.end_here"), Act::Brush(Some("way.end".to_string())), tip("way.end_here")));
    }
    hand.push(button(c.w("place.let_go"), Act::CloseTool));
    let Some(s) = p.sketch() else {
        let said = if p.plan.is_some() && p.coming.is_none() { El::Text { text: c.say(&Said::new("way.none").with(kind)), look: TextLook::Bad } } else { small(c.say(&Said::new("way.looking").with(kind))) };
        return row(8.0, vec![fill(said), row(6.0, hand)]);
    };
    let of = |what: &[ways::PieceWhat]| s.line.pieces.iter().filter(|x| what.contains(&x.what)).count() as f64;
    let whole = s.cost + s.ground;
    let said = Said::new("way.plan").with(kind).with(Arg::Number(s.line.length_m / 1000.0, Unit::Kilometres)).with(Arg::Number(whole, Unit::Pounds));
    let line = tip("way.plan").title(Arg::Name(c.say(&said)))
        .part("way.climb", f64::from(s.line.climb_m[0]), Unit::Metres)
        .part("way.bridges", of(&[ways::PieceWhat::Bridge, ways::PieceWhat::Viaduct]), Unit::Count)
        .part("way.tunnels", of(&[ways::PieceWhat::Tunnel]), Unit::Count)
        .part("way.ropes", of(&[ways::PieceWhat::Rope]), Unit::Count)
        .part("way.locks", of(&[ways::PieceWhat::Lock]), Unit::Count)
        .part("way.takes", s.weeks / rate::WEEKS_IN_YEAR, Unit::Years);
    let cost = tip("way.costs")
        .part("way.costs.earth", s.parts[0], Unit::Pounds)
        .part("way.costs.over", s.parts[1], Unit::Pounds)
        .part("way.costs.surface", s.parts[2], Unit::Pounds)
        .part("way.costs.stands", s.parts[3], Unit::Pounds)
        .part("way.costs.ground", s.ground, Unit::Pounds);
    let goes = |n: [f64; 2]| c.say(&Said::new("way.goes").with(Arg::Number(n[0], Unit::Tonnes)).with(Arg::Number(n[1], Unit::Count)));
    let a_line = |word: &str, value: String, about: ui::Tip| pair(term(c.w(word), TextLook::Small, about), body(value));
    let mut kids = vec![
        term(c.say(&said), TextLook::Heading, line),
        a_line("way.costs", c.num(whole, Unit::Pounds), cost),
    ];
    if s.towns[0] == s.towns[1] {
        kids.push(faint(c.w("way.goes.nobody_knows")));
    } else {
        kids.push(a_line("way.goes.now", goes(s.now), tip("way.goes.now").part("way.pays.tonne", s.pays[0], Unit::Pounds).part("way.pays.person", s.pays[1], Unit::Pounds)));
        kids.push(a_line("way.goes.then", goes(s.then), tip("way.goes.then").part("way.pays.tonne", s.would[0], Unit::Pounds).part("way.pays.person", s.would[1], Unit::Pounds)));
        kids.push(a_line("way.tolls", c.num(s.tolls, Unit::Pounds), tip("way.tolls")));
        kids.push(a_line("way.spares", c.num(s.saves, Unit::Pounds), tip("way.spares")));
    }
    let who = match s.layer { game::Layer::Company => "way.who.company", game::Layer::County => "way.who.county", game::Layer::Nobody => "way.who.nobody" };
    kids.push(a_line("way.costs.upkeep", c.num(s.upkeep, Unit::Pounds), tip("way.costs.upkeep")));
    kids.push(a_line("way.who", c.w(who), tip("way.who").part("way.who.worth", s.worth, Unit::Pounds).part("way.costs", whole, Unit::Pounds)));
    // One word for what speaks against it, the weightiest first.
    let verdict = if s.ahead { "way.speaks.ahead" } else if s.layer == game::Layer::Nobody { "way.speaks.law" } else if !s.pays_off() { "way.speaks.too_little" } else if s.court { "way.speaks.court" } else { "way.speaks.nothing" };
    kids.push(term(c.w(verdict), if s.pays_off() { TextLook::Good } else { TextLook::Faint }, tip(verdict)));
    if p.done {
        let [first, .., last] = p.points[..] else { return column(4.0, kids) };
        let edit = |offered: bool| Act::Edit(board::EditWhat::Way { kind: p.kind, from: first, via: p.goes_by(), to: last, offered });
        let offer = if s.layer == game::Layer::Nobody || s.ahead { off(c.w("way.offer"), tip("way.offer")) } else { tipped(c.w("way.offer"), edit(true), tip("way.offer")) };
        hand.insert(1, offer);
        hand.insert(1, tipped(c.w("way.build"), edit(false), tip("way.build")));
    }
    kids.push(row(6.0, hand));
    column(4.0, kids)
}

/// A question with yes and no, in the middle of the window.
pub(crate) fn ask(st: &State, sure: &Sure) -> Place<Act> {
    let el = column(12.0, vec![
        body(st.game_ctx().map_or_else(|| st.say(&sure.asks), |c| c.say(&sure.asks))),
        row(8.0, vec![spring(), button(st.w("no"), Act::No), button(st.w("yes"), Act::Yes)]),
    ]);
    place(st.middle(400.0, 130.0 * st.settings.text.max(1.0)), panel(el))
}
