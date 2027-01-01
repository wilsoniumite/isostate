//! What is given in this world? Every number that does not come out of the rules, such as
//! patience, with its unit, its source and how sure it is, and a dot where it differs from
//! the game's own. The player can change any.

use super::{Ctx, State};
use crate::act::Act;
use crate::inks;
use crate::parts::*;
use base::*;
use board::EditWhat;
use std::collections::BTreeMap;
use ui::{El, TextLook, Words};

/// Every given of every part of the world, and behind them by how much the picture
/// exaggerates.
fn every() -> Vec<&'static Given> {
    let mut all = game::all_givens();
    if !all.iter().any(|g| is_of_the_picture(g)) { all.extend_from_slice(scene::GIVENS); }
    all
}
/// What is drawn goes by the picture's own numbers as they are written. Nobody can change
/// them, and nothing in the region goes by them.
fn is_of_the_picture(g: &Given) -> bool { g.key.starts_with("scene::") }

/// All of them by the part they belong to: "people", "works".
fn by_part() -> BTreeMap<&'static str, Vec<&'static Given>> {
    let mut out: BTreeMap<&'static str, Vec<&'static Given>> = BTreeMap::new();
    for g in every() { out.entry(g.key.split("::").next().unwrap_or(g.key)).or_default().push(g); }
    out
}

/// "people::given::PATIENCE" is "Patience".
pub(crate) fn called(key: &str) -> String { crate::naming::plain(&key.rsplit("::").next().unwrap_or(key).to_lowercase()) }

/// Its name in the words files, if somebody has given it one, or else what the builder wrote
/// over it: "The coldest month of a place without a winter" says more than "No winter c".
fn name(words: &Words, g: &Given) -> String {
    let key = word(g.key);
    if words.has(&key) { return words.get(&key).to_string(); }
    let says = g.says.trim().trim_end_matches('.');
    // The first sentence is the thing itself; what follows explains it.
    let first = says.split(". ").next().unwrap_or(says);
    if first.is_empty() { called(g.key) } else { first.to_string() }
}
fn word(key: &str) -> String { format!("given.{}", key.replace("::", ".").to_lowercase()) }

pub(crate) fn mark_word(m: Mark) -> &'static str {
    match m {
        Mark::Read => "mark.read",
        Mark::ReadBefore => "mark.read_before",
        Mark::WorkedOut => "mark.worked_out",
        Mark::Unchecked => "mark.unchecked",
        Mark::Chosen => "mark.chosen",
    }
}

/// What the source says beside the mark itself: of "a guess: twice a year" under "A guess" only the second half. None where that is nothing.
pub(crate) fn beside_the_mark<'a>(words: &Words, mark: &str, source: &'a str) -> Option<&'a str> {
    let (text, mark) = (source.trim().trim_end_matches('.'), words.get(mark));
    let same = text.get(..mark.len()).is_some_and(|begins| begins.eq_ignore_ascii_case(mark)) && !text[mark.len()..].starts_with(char::is_alphanumeric);
    let rest = if same { text[mark.len()..].trim_start_matches([':', ',', '.', ' ']) } else { text };
    (!rest.is_empty()).then_some(rest)
}

/// A year is written without a comma.
fn unit(g: &Given) -> Unit { if g.unit == "year" { Unit::Year } else { Unit::OfGood } }
fn number(words: &Words, g: &Given, n: f64) -> String { words.number(n, unit(g)) }

/// Rows of a part. `now` is what holds today, `set` makes the act that changes one.
fn rows(st: &State, list: &[&'static Given], now: &dyn Fn(&Given) -> f64, set: &dyn Fn(&'static Given, f64) -> Act) -> Vec<El<Act>> {
    let words = &st.words;
    let open = st.put("rules.open");
    let mut out = Vec::new();
    for g in list.iter().copied() {
        let value = now(g);
        let differs = (value - g.value).abs() > 1e-9 * g.value.abs().max(1.0);
        let key = word(g.key);
        let mut about = tip(key.clone()).title(Arg::Name(name(words, g))).said(Said::new("rules.value").with(Arg::Number(value, unit(g))).with(Arg::Name(g.unit.to_string())));
        // Where nobody has written a sentence for the player, the builder's own stands in.
        if !words.has(&format!("tip.{key}")) && g.says.trim().trim_end_matches('.') != name(words, g) { about = about.says(Said::new("a.name").with(Arg::Name(g.says.trim().to_string()))); }
        let mark = mark_word(g.mark);
        about = about.says(match beside_the_mark(words, mark, g.source) {
            Some(source) => Said::new("rules.source").with(Arg::Phrase(Word::new(mark))).with(Arg::Name(source.to_string())),
            None => Said::new("recipe.source").with(Arg::Phrase(Word::new(mark))),
        });
        if differs { about = about.says(Said::new("rules.own").with(Arg::Number(g.value, unit(g)))); }
        let is_open = open == g.key;
        out.push(row(6.0, vec![
            wide(8.0, if differs { El::Bar { parts: vec![(1.0, inks::orange(), None)], high: 8.0 } } else { El::Nothing }),
            fill(El::Term { text: name(words, g), look: TextLook::Small, tip: about, act: Some(Act::Put("rules.open".to_string(), if is_open { String::new() } else { g.key.to_string() })) }),
            El::Text { text: number(words, g, value), look: if differs { TextLook::Number } else { TextLook::Small } },
            wide(86.0, faint(g.unit)),
        ]));
        if is_open && is_of_the_picture(g) {
            out.push(term(st.w("rules.fixed"), TextLook::Faint, tip("rules.fixed")));
        } else if is_open {
            let typed = st.typed("rules.value").to_string();
            let meant = typed.trim().replace(',', "").parse::<f64>().ok().filter(|n| n.is_finite());
            let mut kids: Vec<El<Act>> = [("amount.tenth_more", 1.1), ("amount.double", 2.0), ("amount.tenth_less", 0.9), ("amount.half", 0.5)].iter().map(|(w, t)| button(st.w(w), set(g, value * t))).collect();
            kids.push(wide(80.0, El::Input { id: id("rules.value"), text: typed, hint: number(words, g, value), act: |t| Act::Typed("rules.value".to_string(), t) }));
            kids.push(match meant { Some(n) => button(st.w("rules.set"), set(g, n)), None => off(st.w("rules.set"), tip("rules.set")) });
            if differs { kids.push(tipped(st.w("rules.put_back"), set(g, g.value), tip("rules.put_back"))); }
            out.push(lines_of(4.0, 4, kids));
        }
    }
    out
}

fn list(st: &State, now: &dyn Fn(&Given) -> f64, set: &dyn Fn(&'static Given, f64) -> Act) -> El<Act> {
    let sought = st.typed("rules.find").trim().to_lowercase();
    let mut out = vec![El::Input { id: id("rules.find"), text: st.typed("rules.find").to_string(), hint: st.w("rules.find"), act: |t| Act::Typed("rules.find".to_string(), t) }];
    for (part, all) in by_part() {
        let hit = |g: &&&'static Given| sought.is_empty() || name(&st.words, g).to_lowercase().contains(&sought) || g.says.to_lowercase().contains(&sought);
        let shown: Vec<&'static Given> = all.iter().filter(hit).copied().collect();
        if shown.is_empty() { continue; }
        let changed = shown.iter().filter(|g| (now(g) - g.value).abs() > 1e-9 * g.value.abs().max(1.0)).count();
        let word = format!("rules.part.{part}");
        let head = row(6.0, vec![
            fill(body(if st.words.has(&word) { st.w(&word) } else { crate::naming::plain(part) })),
            if changed > 0 { El::Text { text: changed.to_string(), look: TextLook::Bad } } else { El::Nothing },
            faint(shown.len().to_string()),
        ]);
        out.push(fold(&format!("rules {part} {}", sought.is_empty()), head, !sought.is_empty(), column(3.0, rows(st, &shown, now, set))));
    }
    column(6.0, out)
}

/// Among the choices before the first day.
pub(crate) fn before(st: &State) -> El<Act> {
    let givens = &st.begin.givens;
    list(st, &|g| givens.get(g), &|g, n| Act::BeginSetting(g.key.to_string(), n))
}

/// What the game began with, and every change since, up to the day on show.
fn in_force(c: &Ctx) -> Givens { c.run.game.givens_on(c.run.standing.played, c.day()) }

/// A number that another part goes by ("cost::given::NOVICE"), for a page that has to reckon
/// as that part does. None if no part has one of that name.
pub(crate) fn given(c: &Ctx, key: &str) -> Option<f64> {
    let given = game::all_givens().into_iter().find(|g| g.key == key)?;
    Some(in_force(c).get(given))
}

pub(crate) fn page(c: &Ctx) -> El<Act> {
    let givens = in_force(c);
    let mut marks: BTreeMap<Mark, usize> = BTreeMap::new();
    for g in every() { *marks.entry(g.mark).or_default() += 1; }
    let inks = [inks::rises(), inks::part(1), inks::part(2), inks::gold(), inks::orange()];
    column(8.0, vec![
        heading(c.w("page.rules")),
        // How many of the numbers are read, worked out, remembered and guessed.
        bar([Mark::Read, Mark::ReadBefore, Mark::WorkedOut, Mark::Unchecked, Mark::Chosen].iter().zip(inks).map(|(m, ink)| (marks.get(m).copied().unwrap_or(0) as f64, ink, Some(tip(mark_word(*m)).number(marks.get(m).copied().unwrap_or(0) as f64, Unit::Count)))).collect(), 8.0),
        fill(scroll("rules", list(c.st, &|g| givens.get(g), &|g, n| Act::Edit(EditWhat::Given { key: g.key.to_string(), value: n })))),
    ])
}
