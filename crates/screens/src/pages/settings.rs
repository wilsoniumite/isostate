//! Settings of the program: the language, the size of all text, the papers and inks, the
//! window, how fine the picture is, how many pictures a second, how much taller than life the
//! hills are drawn, the speed, the loudness of each kind of sound, which news slides in, and
//! every key.

use super::{State, place};
use crate::act::Act;
use crate::inks;
use crate::keys::USUAL;
use crate::parts::*;
use base::*;
use ui::{El, Place, TextLook};

/// The names that `sound` has for them; "all" goes over the others.
pub(crate) const LOUD: [&str; 6] = ["all", "nature", "town", "works", "events", "screens"];

/// One function for each kind, because a slider hands back only a number.
fn loud<const N: usize>(to: f64) -> Act { Act::Setting(format!("loud.{}", LOUD[N]), format!("{to:.2}")) }
const LOUDER: [fn(f64) -> Act; 6] = [loud::<0>, loud::<1>, loud::<2>, loud::<3>, loud::<4>, loud::<5>];

pub(crate) fn places(st: &State) -> Vec<Place<Act>> {
    let s = &st.settings;
    let k = s.text.clamp(1.0, 2.0);
    let label = |word: &'static str| fill(term(st.w(word), TextLook::Body, tip(word)));
    let set = |name: &str, value: &str| Act::Setting(name.to_string(), value.to_string());
    // One of a few, each by its value in the settings.
    let choose = |name: &'static str, word: &'static str, now: &str, all: &[&'static str]| {
        let all = all.iter().map(|v| (st.w(&format!("{word}.{v}")), set(name, v), *v == now)).collect();
        row(8.0, vec![label(word), choices(word, all)])
    };
    let yes = |on: bool| if on { "yes" } else { "no" };
    let tongues = st.spoken.iter().map(|t| (t.name.clone(), set("language", &t.key), t.key == s.language)).collect();
    let mut out = vec![
        heading(st.w("settings.reading")),
        row(8.0, vec![label("settings.language"), hanging("settings.language", tongues), tipped(st.w("settings.language.write"), Act::WriteWords, tip("settings.language.write"))]),
        if st.put("settings.language.said").is_empty() { El::Nothing } else { small(st.put("settings.language.said")) },
        row(8.0, vec![label("settings.text"), choices("settings.text", [1.0f32, 1.25, 1.5, 1.75, 2.0].iter().map(|t| (st.words.number(f64::from(*t), Unit::Share), set("text", &t.to_string()), (s.text - t).abs() < 0.01)).collect())]),
        choose("papers", "settings.papers", &s.papers, &["day", "dark"]),
        choose("apart", "settings.apart", yes(s.apart), &["no", "yes"]),
        El::Rule,
        heading(st.w("settings.picture")),
        row(8.0, vec![label("settings.window"), choices("settings.window", vec![(st.w("settings.window.window"), set("full_screen", "no"), !s.full_screen), (st.w("settings.window.full"), set("full_screen", "yes"), s.full_screen)])]),
        row(8.0, vec![label("settings.quality"), choices("settings.quality", ["plain", "usual", "fine"].iter().map(|q| (st.w(&format!("settings.quality.{q}")), set("quality", q), s.quality == *q)).collect())]),
        row(8.0, vec![label("settings.at_most"), choices("settings.at_most", [("30", Some(30)), ("60", Some(60)), ("120", Some(120)), ("", None)].iter().map(|(v, n)| (n.map_or_else(|| st.w("settings.at_most.screen"), |n: u32| n.to_string()), set("at_most", v), s.at_most == *n)).collect())]),
        pair(term(st.w("settings.hills"), TextLook::Body, tip("settings.hills")), small(st.say(&Said::new("times").with(Arg::Number(f64::from(s.hills), Unit::Ratio))))),
        El::Slider { id: id("settings.hills"), lo: 1.0, hi: 3.0, at: f64::from(s.hills), ticks: vec![(1.6, inks::gold())], act: |to| Act::Setting("hills".to_string(), format!("{to:.2}")) },
        choose("narrow_focus", "settings.focus", yes(s.narrow_focus), &["no", "yes"]),
        El::Rule,
        heading(st.w("settings.time")),
        row(8.0, vec![label("settings.speed"), choices("settings.speed", crate::SPEEDS.iter().map(|(v, _)| (st.w(&format!("speed.{v}")), set("speed", v), s.speed == *v)).collect())]),
        choose("seasons", "settings.seasons", yes(s.seasons), &["no", "yes"]),
        choose("days", "settings.days", yes(s.days), &["no", "yes"]),
        El::Rule,
        heading(st.w("settings.sound")),
    ];
    for (n, k) in LOUD.iter().enumerate() {
        let word = format!("sound.{k}");
        out.push(row(10.0, vec![
            wide(170.0, term(st.w(&word), TextLook::Body, tip(word.clone()))),
            fill(El::Slider { id: id(&word), lo: 0.0, hi: 1.0, at: f64::from(s.loud.get(*k).copied().unwrap_or(1.0)), ticks: Vec::new(), act: LOUDER[n] }),
        ]));
    }
    out.push(El::Rule);
    out.push(term(st.w("settings.news"), TextLook::Heading, tip("settings.news")));
    out.push(lines_of(6.0, 4, super::news::KINDS.iter().map(|k| toggle(st.w(&format!("news.kind.{k}")), s.news.iter().any(|n| n == k), Act::Setting("news".to_string(), k.to_string()), None)).collect()));
    out.push(El::Rule);
    out.push(row(8.0, vec![fill(term(st.w("settings.keys"), TextLook::Heading, tip("settings.keys"))), button(st.w("settings.keys.usual"), set("keys", "usual"))]));
    let keys: Vec<El<Act>> = USUAL
        .iter()
        .map(|(what, _)| {
            let waits = st.key_for.as_deref() == Some(*what);
            let key = s.keys.get(*what).filter(|k| !k.is_empty()).cloned();
            let text = if waits { st.w("settings.keys.press") } else { key.map_or_else(|| "–".to_string(), |k| named(st, &k)) };
            row(6.0, vec![fill(small(st.w(&format!("key.{what}")))), wide(118.0, toggle(text, waits, Act::KeyFor(what.to_string()), None))])
        })
        .collect();
    // Two columns of them, each read downward.
    let half = keys.len().div_ceil(2);
    let mut keys = keys.into_iter();
    let first: Vec<El<Act>> = keys.by_ref().take(half).collect();
    out.push(row(18.0, vec![fill(column(4.0, first)), fill(column(4.0, keys.collect()))]));
    let page = column(10.0, vec![row(8.0, vec![button(st.w("back"), Act::Close), fill(title(st.w("start.settings")))]), fill(scroll("settings", column(9.0, out)))]);
    vec![place(st.middle(680.0 * k.sqrt(), 680.0), panel(page))]
}

/// "Ctrl+Up" in the player's own words.
pub(crate) fn named(st: &State, key: &str) -> String {
    key.split('+').map(|part| { let word = format!("keyboard.{}", part.to_lowercase()); if st.words.has(&word) { st.w(&word) } else { part.to_string() } }).collect::<Vec<_>>().join("+")
}
