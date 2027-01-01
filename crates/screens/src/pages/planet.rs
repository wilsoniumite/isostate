//! The planet page: which world, and where on it? Making a planet, opening one, picking a
//! region and starting there are one page (Stella, 17 Dec 2026).
//!
//! Left the kept planets, in the middle the planet itself, right its settings and the card
//! of the region, and along the foot its own past, age by age.

use super::{State, place};
use crate::act::Act;
use crate::globe::{LAYERS, PRESETS};
use crate::inks;
use crate::parts::*;
use base::*;
use draw::Rect;
use planet::Group;
use scene::ball::BallLayer;
use ui::{El, Place, TextLook, Tip};

/// One function for each setting, because a slider can only hand back a number.
fn turned<const N: usize>(to: f64) -> Act { Act::PlanetSetting { knob: N, to } }
macro_rules! sliders { ($($n:literal)*) => { [$(turned::<$n>),*] } }
const SLIDERS: [fn(f64) -> Act; 32] = sliders!(0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31);

pub(crate) fn places(st: &State) -> Vec<Place<Act>> {
    let [w, h] = st.size;
    let text = st.settings.text.clamp(1.0, 2.0);
    let k = text.sqrt();
    let (gap, foot) = (12.0, 16.0 + 76.0 * text);
    let left = Rect { x: gap, y: gap, w: 236.0 * k, h: h - 3.0 * gap - foot };
    let right = Rect { x: w - gap - 320.0 * k, y: gap, w: 320.0 * k, h: h - 3.0 * gap - foot };
    // The settings, and under them the region. Once one is picked its card is what matters, and
    // has the larger part.
    let high = if st.globe.region.is_some() && st.globe.making.is_none() { right.h * 0.6 } else { 140.0 * text };
    let (upper, lower) = (Rect { h: right.h - high - 8.0, ..right }, Rect { y: right.y + right.h - high, h: high, ..right });
    let mut out = vec![
        place(left, panel(kept(st))),
        place(upper, panel(scroll("planet.right", settings(st)))),
        place(lower, panel(super::planet_card::region(st))),
        place(Rect { x: gap, y: h - gap - foot, w: w - 2.0 * gap, h: foot }, panel(ages(st))),
        place(Rect { x: left.x + left.w + gap, y: gap, w: right.x - left.x - left.w - 2.0 * gap, h: 84.0 * k }, layers(st)),
    ];
    if let Some(p) = &st.globe.place
        && st.globe.age.is_none()
        && st.globe.making.is_none()
    {
        let high = 210.0 * k;
        out.push(place(Rect { x: left.x + left.w + gap, y: h - 2.0 * gap - foot - high, w: 250.0 * k, h: high }, panel(scroll("planet.place", super::planet_card::spot(st, p)))));
    }
    out
}

// ---------------------------------------------------------------- the shelf

fn kept(st: &State) -> El<Act> {
    let g = &st.globe;
    let ready = st.facts().is_some() && !g.busy();
    let mut top = vec![
        row(6.0, vec![button(st.w("back"), Act::ToStart), spring()]),
        heading(st.w("planet.page")),
        if ready { tipped(st.w("planet.new"), Act::NewPlanet, tip("planet.new")) } else { off(st.w("planet.new"), tip("planet.new").says(Said::new("planet.busy"))) },
        faint(st.w("start.ready")),
        lines_of(4.0, 5, crate::globe::READY.iter().enumerate().map(|(n, p)| {
            let word = format!("planet.ready.{}", p.key);
            let here = g.planet.as_ref().is_some_and(|x| x.name == st.w(&word) && x.settings.seed == p.seed);
            El::Picture { picture: st.gallery.carried(p.key, p.picture), wide: 35.0, high: 28.0, on: here, tip: Some(tip(word)), act: (ready || st.facts().is_none()).then_some(Act::Ready(n)) }
        }).collect()),
        faint(st.w("planet.ready_made")),
        lines_of(5.0, 2, PRESETS.iter().enumerate().map(|(n, p)| toggle(st.w(p.0), g.is_set_as(p.1), Act::Preset(n), Some(tip(p.0).says(Said::new("planet.preset.tries"))))).collect()),
        El::Rule,
        faint(st.w("planet.kept")),
    ];
    if g.kept.is_empty() { top.push(small(st.w("planet.none_kept"))); }
    let list = g
        .kept
        .iter()
        .map(|p| {
            let here = g.path.as_ref() == Some(&p.path);
            let about = Said::new("planet.kept.about").with(Arg::Name(p.seed.to_string())).with(Arg::Number(p.games as f64, Unit::Count));
            let drop = Act::Sure(Box::new(Act::DeletePlanet(p.path.clone())), Said::new("planet.delete.sure").with(Arg::Name(p.name.clone())));
            // One that came with the game is known by the picture it had on the first page.
            let own = crate::globe::READY.iter().find(|r| r.seed == p.seed && st.w(&format!("planet.ready.{}", r.key)) == p.name).map(|r| st.gallery.carried(r.key, r.picture));
            let picture = own.or_else(|| p.picture.as_ref().map(|f| st.gallery.file(f, p.seed))).map(|picture| El::Picture { picture, wide: 58.0, high: 48.0, on: here, tip: None, act: Some(Act::OpenPlanet(p.path.clone())) });
            let told = column(2.0, vec![
                row(6.0, vec![fill(toggle(p.name.clone(), here, Act::OpenPlanet(p.path.clone()), None)), if st.shelf.is_own(&p.path) { mark(st.icons.find("delete"), 16.0, drop, tip("planet.delete")) } else { El::Nothing }]),
                faint(st.say(&about)),
            ]);
            match picture { Some(p) => row(6.0, vec![p, fill(told)]), None => told }
        })
        .collect();
    top.push(column(8.0, list));
    scroll("planet.shelf", column(8.0, top))
}

// ---------------------------------------------------------------- layers and the shape of the map

fn layers(st: &State) -> El<Act> {
    let g = &st.globe;
    let mut names: Vec<(String, Act, bool)> = LAYERS.iter().enumerate().map(|(n, l)| (st.w(l.1), Act::PlanetLayer(n), g.layer == l.0)).collect();
    let mut second = vec![
        choices("planet.shape", vec![(st.w("planet.globe"), Act::PlanetFlat(false), !g.flat), (st.w("planet.flat"), Act::PlanetFlat(true), g.flat)]),
        small(st.say(&Said::new("planet.heights").with(Arg::Number(f64::from(g.heights), Unit::OfGood)))),
        button("−", Act::Heights((g.heights - 1.0).max(1.0))),
        button("+", Act::Heights((g.heights + 1.0).min(12.0))),
    ];
    // The ores of this planet, the most important first.
    if let (Some(facts), Some(p)) = (st.facts(), &g.planet) {
        let mut ores: Vec<OreId> = p.beds.rows().iter().map(|b| b.ore).collect();
        ores.sort_unstable();
        ores.dedup();
        ores.sort_by_key(|o| (!facts.ores[*o].key_ground, *o));
        let now = if let BallLayer::Ore(o) = g.layer { ores.iter().position(|x| *x == o) } else { None };
        let n = ores.len();
        if n > 0 {
            let at = |k: usize| Act::PlanetLayer(LAYERS.len() + ores[k % n].index());
            // The list has them too: otherwise it would stand there without a name while one of them is shown.
            names.push((st.w("planet.layer.ores"), at(now.unwrap_or(0)), now.is_some()));
            let name = match now { Some(k) => st.names().key("ore", &facts.ores[ores[k]].name), None => st.w("planet.layer.ores") };
            second.push(mark(st.icons.find("back"), 14.0, at(now.map_or(n - 1, |k| k + n - 1)), tip("planet.layer.ore_back")));
            second.push(toggle(name, now.is_some(), at(now.unwrap_or(0)), Some(tip("planet.layer.ores"))));
            second.push(mark(st.icons.find("on"), 14.0, at(now.map_or(0, |k| k + 1)), tip("planet.layer.ore_on")));
        }
    }
    column(6.0, vec![panel(column(6.0, vec![choices("planet.layers", names), row(8.0, second)]))])
}

// ---------------------------------------------------------------- settings

fn settings(st: &State) -> El<Act> {
    let g = &st.globe;
    let mut out = vec![];
    let named = g.planet.is_some() && g.making.is_none();
    if named {
        let hint = st.say(&Said::new("planet.unnamed").with(Arg::Name(g.settings.seed.to_string())));
        let name = if st.typed.contains_key("planet.name") { st.typed("planet.name").to_string() } else { g.name.clone() };
        let keep = if g.keeping() || name.trim().is_empty() {
            off(st.w("planet.keep"), tip("planet.keep"))
        } else {
            tipped(st.w("planet.keep"), Act::KeepPlanet(name.trim().to_string()), tip("planet.keep"))
        };
        out.push(row(6.0, vec![fill(El::Input { id: id("planet.name"), text: name, hint, act: |t| Act::Typed("planet.name".to_string(), t) }), keep]));
        if let Some(from) = g.planet.as_ref().and_then(|p| p.from.clone()) { out.push(faint(st.say(&Said::new("planet.from").with(Arg::Name(from))))); }
    }
    if let Some(t) = &g.trouble { out.push(El::Text { text: st.w(t), look: TextLook::Bad }); }

    // The number is a name: whoever types the same one gets the same planet.
    let number = if st.typed.contains_key("planet.number") { st.typed("planet.number").to_string() } else { g.settings.seed.to_string() };
    out.push(row(8.0, vec![term(st.w("planet.number"), TextLook::Body, tip("planet.number")), fill(El::Input { id: id("planet.number"), text: number, hint: String::new(), act: Act::PlanetNumber })]));

    out.push(making(st));
    for group in [Group::Crust, Group::Water, Group::Ground] {
        let (word, first) = match group {
            Group::Crust => ("planet.group.crust", true),
            Group::Water => ("planet.group.water", false),
            Group::Ground => ("planet.group.ground", false),
        };
        let rows = planet::knobs().iter().enumerate().filter(|(_, k)| k.group == group).map(|(n, k)| knob(st, n, k)).collect();
        out.push(fold(word, term(st.w(word), TextLook::Heading, tip(word)), first, column(8.0, rows)));
    }
    column(8.0, out)
}

/// A setting: its name, its value, a slider with a mark at the usual, and what either end
/// does to a planet.
fn knob(st: &State, n: usize, k: &planet::Knob) -> El<Act> {
    let now = (k.get)(&st.globe.settings);
    let word = format!("planet.knob.{}", k.name);
    let differs = (now - k.usual).abs() > (k.hi - k.lo) * 1e-6;
    let value = match k.name {
        "radius_km" | "spacing_km" => st.words.number(now, Unit::Kilometres),
        "sea_fall_m" => st.words.number(now, Unit::Metres),
        "land" | "continents" => st.words.number(now, Unit::Share),
        "supercontinents" if now < 0.5 => st.w("planet.knob.by_chance"),
        "plates" | "ages" | "supercontinents" | "ice_cycles" => st.words.number(now.round(), Unit::Count),
        _ => st.words.number(now, Unit::Ratio),
    };
    let about = tip(word.clone())
        .number(now, Unit::Ratio)
        .says(Said::new("planet.knob.low").with(Arg::Phrase(Word::from(format!("planet.low.{}", k.name)))))
        .says(Said::new("planet.knob.high").with(Arg::Phrase(Word::from(format!("planet.high.{}", k.name)))));
    // The small pictures beside a setting: the same planet from its lowest value to its
    // highest, under the slider that says where it stands now. None is drawn larger than another:
    // of the size of a planet that would say something wrong. Where there are none the value stands
    // alone.
    let slide = SLIDERS.get(n).copied().unwrap_or(|_| Act::Nothing);
    const STEPS: usize = 5;
    let strip: Vec<El<Act>> = (0..STEPS)
        .map(|i| (i, st.icons.find(&format!("planet.strip.{}.{i}", k.name))))
        .filter(|(_, icon)| st.icons.is_drawn(*icon))
        .map(|(i, icon)| El::Icon { icon, size: 46.0, tip: None, act: Some(slide(k.lo + (k.hi - k.lo) * i as f64 / (STEPS - 1) as f64)) })
        .collect();
    let mut out = vec![
        pair(term(st.w(&word), TextLook::Small, about), El::Text { text: value, look: if differs { TextLook::Number } else { TextLook::Faint } }),
        El::Slider { id: id(&word), lo: k.lo, hi: k.hi, at: now, ticks: vec![(k.usual, inks::gold())], act: slide },
    ];
    if !strip.is_empty() { out.push(row(4.0, strip)); }
    column(2.0, out)
}

/// Make, try and stop, and how far the work has come.
fn making(st: &State) -> El<Act> {
    let g = &st.globe;
    if let Some(m) = &g.making {
        let (said, share) = m.said().unwrap_or((Said::new("planet.stage.begins"), 0.0));
        let stop = if m.stopping() { off(st.w("planet.stopping"), tip("planet.stop")) } else { tipped(st.w("planet.stop"), Act::StopMaking, tip("planet.stop")) };
        return column(6.0, vec![small(st.say(&said)), gauge(f64::from(share), inks::navy(), 6.0), stop]);
    }
    if g.opening() { return small(st.w("planet.opening")); }
    if st.facts().is_none() { return small(st.w("start.physics")); }
    let changed = g.planet.as_ref().is_none_or(|p| p.settings != g.settings);
    let mut kids = vec![tipped(st.w("planet.make"), Act::MakePlanet, tip("planet.make")), tipped(st.w("planet.try"), Act::TryPlanet, tip("planet.try"))];
    if let (Some(age), true) = (g.age, changed) { kids.push(tipped(st.w("planet.run_on"), Act::RemakeFrom(age), tip("planet.run_on"))); }
    let mut out = vec![row(6.0, kids)];
    if g.is_trial() { out.push(small(st.w("planet.trial"))); } else if changed && g.planet.is_some() { out.push(faint(st.w(moves(st)))); }
    column(6.0, out)
}

/// What a change moves, and what it leaves.
fn moves(st: &State) -> &'static str {
    let Some(p) = &st.globe.planet else { return "planet.moves.all" };
    let differs = |g: Group| planet::knobs().iter().any(|k| k.group == g && (k.get)(&p.settings) != (k.get)(&st.globe.settings));
    if p.settings.seed != st.globe.settings.seed || differs(Group::Crust) {
        "planet.moves.all"
    } else if differs(Group::Water) {
        "planet.moves.water"
    } else {
        "planet.moves.ground"
    }
}

// ---------------------------------------------------------------- the planet's own past

fn ages(st: &State) -> El<Act> {
    let g = &st.globe;
    if let Some(m) = &g.making {
        let (said, share) = m.said().unwrap_or((Said::new("planet.stage.begins"), 0.0));
        return column(6.0, vec![
            row(10.0, vec![heading(st.say(&said)), fill(small(st.w(if m.trial { "planet.making.trial" } else { "planet.making.now" })))]),
            gauge(f64::from(share), inks::navy(), 8.0),
        ]);
    }
    let Some(p) = &g.planet else { return small(st.w(if g.wanted.is_some() { "start.physics" } else { "planet.nothing_yet" })) };
    let n = p.ages.len();
    if n == 0 { return small(st.w("planet.no_ages")); }
    let (when, what) = match g.age.and_then(|a| p.ages.get(a).map(|age| (a, age))) {
        Some((a, age)) => {
            let ago = Said::new("planet.age").with(Arg::Number(a as f64 + 1.0, Unit::Count)).with(Arg::Number(n as f64, Unit::Count)).with(Arg::Number(f64::from(age.million_years_ago), Unit::Count));
            let mut happened: Vec<String> = age.said.iter().map(|s| st.say(s)).collect();
            happened.dedup();
            (st.say(&ago), happened.join(" · "))
        }
        None => (st.w("planet.today"), st.w("planet.today.said")),
    };
    // A film of it is made before it begins, and that is said as long as it takes.
    let what = match g.film.as_ref().and_then(|f| f.being_made()) {
        Some((made, all)) => st.say(&Said::new("planet.film.making").with(Arg::Number(made as f64, Unit::Count)).with(Arg::Number(all as f64, Unit::Count))),
        None => what,
    };
    let plays = g.film.is_some();
    let play = El::Button { text: st.w(if plays { "time.pause" } else { "time.play" }), icon: Some(st.icons.find(if plays { "pause" } else { "play" })), on: plays, off: false, act: Act::PlayAges, tip: Some(tip("planet.play")) };
    // Its last stop is today.
    let at = g.film.as_ref().map_or_else(|| g.age.map_or(n as f64, |a| a as f64), |f| f64::from(f.at()));
    let ticks = (0..=n).map(|i| (i as f64, if i == n { inks::navy() } else { inks::gold() })).collect();
    let step = |by: i64| {
        let to = (at as i64 + by).clamp(0, n as i64) as usize;
        Act::PlanetAge((to < n).then_some(to))
    };
    let facts = |a: usize| -> Tip {
        let age = &p.ages[a.min(n - 1)];
        tip("planet.age.about").part("planet.age.sea", f64::from(age.sea_m), Unit::Metres).part("planet.age.warmer", f64::from(age.warmer_c), Unit::Degrees)
    };
    column(6.0, vec![
        row(10.0, vec![play, term(when, TextLook::Heading, facts(g.age.unwrap_or(n - 1))), fill(small(what)), button("‹", step(-1)), button("›", step(1)), toggle(st.w("planet.today"), g.age.is_none(), Act::PlanetAge(None), None)]),
        El::Slider { id: id("planet.ages"), lo: 0.0, hi: n as f64, at, ticks, act: |to| Act::PlanetAge(Some(to.round().max(0.0) as usize)) },
    ])
}
