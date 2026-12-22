//! The sandbox's Laws tab (docs/designs/politics.md, pieces 1 and 2;
//! docs/rules/laws.md): each law a row, its answer in force, the year it took
//! force and who put it there, and a chip for each of its answers. Resting on
//! an answer not in force opens who would have paid and who would have got,
//! had it been in force last year.
//!
//! The tab reads what the Rules tab reads (`rulebook::Known`): the game's
//! thread answers `Cmd::Rules` between months with the rules and the laws
//! together (`isostate_core::laws`), so a tooltip opens from what the view
//! holds and never waits. A chip sends `Edit::Rule` by the Rules tab's own
//! clicks (`rulebook::RuleChip`), under the same guards and toasts.

// see the note at the top of ui.rs
#![allow(deprecated)]

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use isostate_core::laws::{By, Figure, Law, Sheet, Weigh, Who};
use isostate_core::rulebook::{label as plain, Entry};

use crate::firm_card::money;
use crate::rulebook::{RuleChip, RulesParams};
use crate::sandbox::HAND_INK;
use crate::tips::{row, Tip, TipBody};
use crate::ui::{chip_button, text, INK, MUTED, RULE};
use crate::words;

/// The words over the tab.
pub const ABOUT: &str = "Rest on an answer to see who pays and who gets.";
const ASKING: &str = "Asking the simulation for its laws...";
const NO_HAND: &str = "Laws can only be changed during a live game.";
const NO_STATE: &str = "This game has no treasury, and so no laws.";

/// Money a year with its sign: `+£1.20/yr`, `−£40/yr`.
fn a_year(x: f64) -> String {
    let m = money(x);
    if x >= 0.005 { format!("+{m}/yr") } else { format!("{m}/yr") }
}

fn stand_word(s: i8) -> &'static str {
    match s {
        1 => "for",
        -1 => "against",
        _ => "neither",
    }
}

/// The chip's word: the book's answer is "Automatic", as on the Rules tab.
fn chip_word(word: &str) -> &str {
    if word == "The book" { "Automatic" } else { word }
}

/// The sentence that says what moves, by the law and by what the sheet moves.
fn how(name: &str, s: &Sheet) -> String {
    let on_rent = s.lines.iter().any(|l| l.what == "Rate on rent");
    // a programme that grows to its law: the sheet reads its full reach
    if let Some(n) = s.reach {
        return if on_rent {
            format!("The rate on rent falls on the owners first; schools grow to this over {n} years.")
        } else {
            format!("Workers pay it through the rate on pay; schools grow to this over {n} years.")
        };
    }
    match name {
        "rent_by_head" => "Rent paid by head goes from the owners to every worker through the common fund.",
        // rent paid by head bears its part of a rate on rent: the workers pay it out of
        // their dividend, and with all the rent by head they pay what they are spared
        "state.tax" if s.lines.iter().any(|l| l.who == Who::Workers && l.what == "Rate on rent") => "With rent paid by head, the rate on rent falls on the workers' dividend too.",
        "state.tax" => "The treasury's take moves between the land's rent and the workers' pay.",
        "state.relief" => "The parish raises a poor rate on each town's rent for workers short of food.",
        _ if on_rent => "The rate on rent falls on the owners first, and pay bears what rent cannot.",
        _ => "Workers pay it through the rate on pay and get it back; owners pay nothing.",
    }
    .to_string()
}

/// A figure beside a law, as a label: `Coverage 4.2%`.
fn figure_word(x: &Figure) -> String {
    let v = if !x.value.is_finite() {
        "—".to_string()
    } else if x.value.abs() < 0.0995 && x.value != 0.0 {
        format!("{:.1}%", 100.0 * x.value)
    } else {
        format!("{:.0}%", 100.0 * x.value)
    };
    format!("{} {v}", x.label)
}

/// A figure's tooltip, with its past drawn under it.
pub fn figure_tip(x: &Figure) -> TipBody {
    // coverage above all of the living is the measure's own reading, not a fault: say it in words
    let over;
    let says = match x.label {
        "Coverage" if x.value >= 1.0 => {
            over = format!("The year's rent over a modest 1750 living for everybody: bread, meat, milk, beer, cloth, soap, light, fuel. The rent alone could have paid that living {:.1} times over. The United States was near 30% in 2025, and near 5% in the 1950s.", x.value);
            over.as_str()
        }
        "Coverage" => "The year's rent over a modest 1750 living for everybody: bread, meat, milk, beer, cloth, soap, light, fuel. Above 100%, the rent alone could pay that living. The United States was near 30% in 2025, and near 5% in the 1950s.",
        "Rate on rent" => "The share of the land's rent the treasury takes this year. Under a tax on rent it is set so that the budget balances.",
        "Rate on pay" => "The share of pay the treasury takes this year. Under a tax on rent it covers only what the rent cannot.",
        _ => "Poor relief paid last year, over the region's income. The parish gives workers short of food the money to buy it.",
    };
    let term = if x.label == "Relief" { format!("Relief in {}", x.year) } else if x.label == "Coverage" { format!("Coverage in {}", x.year) } else { format!("{} in {}", x.label, x.year) };
    TipBody { term, value: Some(figure_word(x).trim_start_matches(x.label).trim().to_string()), says: words::plain(says), ..default() }
        .with_spark(crate::spark::Spark::one(crate::spark::Src::Series(x.series.to_string(), crate::spark::Fig::Share)))
}

/// The sentence for what workers would no longer earn.
fn given_up(what: &str, more: bool) -> &'static str {
    match (what, more) {
        ("Children's wages", true) => "Children at school earn no wages, and nobody gets them.",
        ("Children's wages", false) => "Children out of school earn wages again.",
        ("Wages of the old", true) => "Pensioners leave work, and their wages go unpaid.",
        ("Wages of the old", false) => "The old work longer and earn wages again.",
        ("Students' wages", true) => "Students earn no wages while they study.",
        _ => "Former students earn wages again.",
    }
}

/// A share with its sign: `+1.2%`, `−20%`.
fn signed_share(x: f64) -> String {
    let p = 100.0 * x.abs();
    let n = if p < 9.95 { format!("{p:.1}%") } else { format!("{p:.0}%") };
    if x > 0.0 { format!("+{n}") } else if x < 0.0 { format!("−{n}") } else { "0%".to_string() }
}

/// A whole number with its thousands separated: `163,649`.
fn thousands(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// The weighing's rows under laws by voice: each group's voice and the share of
/// its income the answer moves, then the support and the years it has held.
fn weigh_rows(s: &Sheet, w: &Weigh, held: Option<u32>) -> Vec<(Vec<words::Piece>, Vec<words::Piece>)> {
    let mut rows = Vec::new();
    for (k, who) in [Who::Workers, Who::Owners].into_iter().enumerate() {
        rows.push(row(format!("{} · voice {:.0}%", who.word(), 100.0 * w.voices[k]), format!("{} of income", signed_share(s.share(who)))));
    }
    let support = isostate_core::voice::support(s, w.voices);
    let years = match held {
        Some(h) if support > 0.0 => format!(" · {} of {} yr", h.min(w.span), w.span),
        Some(_) => String::new(),
        None => " · not weighed".to_string(),
    };
    let n = support.abs();
    let n = if n >= 100.0 { thousands(n.round() as u64) } else if n >= 1.0 { format!("{n:.1}") } else { format!("{n:.3}") };
    rows.push(row("Support".to_string(), format!("{}{n}{years}", if support > 0.0 { "+" } else if support < 0.0 { "−" } else { "" })));
    rows
}

/// The tooltip of an answer not in force: what last year's books say it would have moved,
/// and under laws by voice the weighing's rows.
pub fn sheet_tip(law: &str, word: &str, sheet: Option<&Sheet>, weigh: Option<(&Weigh, Option<u32>)>) -> TipBody {
    let term = format!("{}: {}", plain(law), chip_word(word));
    let Some(s) = sheet else {
        return TipBody { term, says: words::plain("No year has closed yet. The books of a whole year are needed."), ..default() };
    };
    let mut says = format!("Last year's books, {}, read as if this answer had been in force.", s.year);
    if let Some(idle) = s.idle {
        says.push(' ');
        says.push_str(idle);
    } else if !s.lines.is_empty() || s.given_up != 0.0 {
        says.push(' ');
        says.push_str(&how(law, s));
        if s.given_up.abs() >= 0.005 {
            says.push(' ');
            says.push_str(given_up(s.given_up_what, s.given_up > 0.0));
        }
    } else {
        says.push_str(" Nothing would have moved.");
    }
    // what moves between hands first: a group can pay and be paid the same sum, and then
    // its net alone would read the same under every answer
    let mut rows = vec![row("Moves".to_string(), format!("{}/yr", money(s.moved())))];
    for who in [Who::Workers, Who::Owners] {
        rows.push(row(format!("{} · {}", who.word(), stand_word(s.stand(who))), format!("{} per head", a_year(s.per_head(who)))));
    }
    for l in &s.lines {
        rows.push(row(format!("{} · {}", l.who.word(), l.what.to_lowercase()), a_year(l.total)));
    }
    if s.given_up.abs() >= 0.005 {
        rows.push(row(format!("Workers · {}", s.given_up_what.to_lowercase()), a_year(-s.given_up)));
    }
    if let Some((w, held)) = weigh {
        says = format!("Last year's books, {}, read as if this answer had been in force. Support is each group's voters times the share of income moved. A step with support above nothing for {} years is made.", s.year, w.span);
        rows.extend(weigh_rows(s, w, held));
    }
    TipBody { term, says: words::plain(&says), rows, ..default() }
}

/// The tooltip of the year and who: who put the answer in force.
fn since_tip(law: &Law) -> TipBody {
    let says = match &law.by {
        By::Start => "This answer has held since the game began.".to_string(),
        By::Book(why) => format!("The book of acts put this answer in force on 1 January {}. {why}", law.since),
        By::Edit if law.name == "rent_by_head" => format!("An edit put this answer in force in {}.", law.since),
        By::Edit => format!("An edit put this answer in force on 1 January {}.", law.since),
        By::Voice(why) => format!("A vote put this answer in force on 1 January {}. {why}", law.since),
    };
    TipBody { term: format!("{} since {}", plain(&law.name), law.since), says: words::plain(&says), ..default() }
}

fn by_word(by: &By) -> &'static str {
    match by {
        By::Start => "Start",
        By::Book(_) => "Book",
        By::Edit => "Edit",
        By::Voice(_) => "By voice",
    }
}

/// One law's row: its question and answer in force, the year and who, and its chips.
fn law_row(p: &mut ChildSpawnerCommands, f: &Handle<Font>, law: &Law, e: Option<&Entry>, undo: Option<&(String, String)>) {
    p.spawn((Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(4.0), padding: UiRect::axes(Val::Px(8.0), Val::Px(8.0)), border: UiRect::bottom(Val::Px(1.0)), ..default() }, BorderColor::all(RULE))).with_children(|col| {
        col.spawn(Node { flex_direction: FlexDirection::Row, justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, column_gap: Val::Px(8.0), ..default() }).with_children(|line| {
            line.spawn(text(f, plain(&law.name), 14.0, INK));
            line.spawn(text(f, &law.now, 14.0, HAND_INK));
        });
        col.spawn((
            Node { align_self: AlignSelf::FlexStart, ..default() },
            Interaction::default(),
            Tip { body: std::sync::Arc::new(since_tip(law)), label: format!("{} since", plain(&law.name)), id: format!("law:{}:since", law.name) },
        ))
        .with_children(|t| {
            t.spawn(text(f, &format!("Since {} · {}", law.since, by_word(&law.by)), 11.5, MUTED));
        });
        if !law.figures.is_empty() {
            col.spawn(Node { flex_direction: FlexDirection::Row, column_gap: Val::Px(12.0), ..default() }).with_children(|line| {
                for x in &law.figures {
                    let tip = Tip { body: std::sync::Arc::new(figure_tip(x)), label: x.label.to_string(), id: format!("law:{}:{}", law.name, x.label) };
                    line.spawn((Node::default(), Interaction::default(), tip)).with_children(|t| {
                        t.spawn(text(f, &figure_word(x), 11.5, INK));
                    });
                }
            });
        }
        if let Some((word, year)) = &law.pending {
            let body = TipBody { term: format!("{} from {year}", plain(&law.name)), says: words::plain(&format!("An edit sets this law to {word} on 1 January {year}. Until then the answer above holds.")), ..default() };
            col.spawn((Node { align_self: AlignSelf::FlexStart, ..default() }, Interaction::default(), Tip { body: std::sync::Arc::new(body), label: format!("{} from", plain(&law.name)), id: format!("law:{}:from", law.name) }))
                .with_children(|t| {
                    t.spawn(text(f, &format!("From {year} · {word}"), 11.5, HAND_INK));
                });
        }
        // Take back, under the law the last edit by hand set, as the Rules tab has it under a rule's
        // row (21 December 2026: an edit made here could be taken back only from the Edit tab)
        crate::rulebook::back_row(col, f, &law.name, undo);
        let Some(e) = e else { return };
        col.spawn(Node { flex_direction: FlexDirection::Row, flex_wrap: FlexWrap::Wrap, column_gap: Val::Px(4.0), row_gap: Val::Px(4.0), ..default() }).with_children(|chips| {
            for o in &e.offers {
                let v = o.value.as_f64().unwrap_or(f64::NAN);
                let on = v == law.value;
                if o.refused.is_some() && !on {
                    continue;
                }
                let word = chip_word(&o.word);
                let chip = RuleChip::new(&law.name, &o.word, o.value.clone(), !on);
                if on {
                    chip_button(chips, f, word, true, HAND_INK, chip);
                } else {
                    let at = law.answers.iter().position(|a| a.0 == v);
                    let sheet = at.and_then(|i| law.answers[i].1.as_ref());
                    let weigh = law.weigh.as_ref().filter(|_| v >= 0.0).map(|w| (w, at.and_then(|i| w.held.get(i).copied()).flatten()));
                    let label = format!("{}: {word}", plain(&law.name));
                    let tip = Tip { body: std::sync::Arc::new(sheet_tip(&law.name, &o.word, sheet, weigh)), id: format!("law:{}:{}", law.name, o.word), label };
                    chip_button(chips, f, word, false, HAND_INK, (chip, tip));
                }
            }
        });
    });
}

/// The setting over the laws: how the laws left to Automatic come.
fn setting_row(p: &mut ChildSpawnerCommands, f: &Handle<Font>, e: &Entry, undo: Option<&(String, String)>) {
    let now = e.value.as_f64().unwrap_or(0.0);
    let body = TipBody {
        term: "Laws come".to_string(),
        value: Some(if now >= 1.0 { "By voice" } else { "By the book" }.to_string()),
        says: words::plain(VOICE_SAYS),
        ..default()
    };
    p.spawn((Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(4.0), padding: UiRect::axes(Val::Px(8.0), Val::Px(8.0)), border: UiRect::bottom(Val::Px(1.0)), ..default() }, BorderColor::all(RULE))).with_children(|col| {
        col.spawn((Node { align_self: AlignSelf::FlexStart, ..default() }, Interaction::default(), Tip { body: std::sync::Arc::new(body), label: "Laws come".to_string(), id: "law:state.voice".to_string() })).with_children(|t| {
            t.spawn(text(f, "Laws come", 14.0, INK));
        });
        col.spawn(Node { flex_direction: FlexDirection::Row, flex_wrap: FlexWrap::Wrap, column_gap: Val::Px(4.0), row_gap: Val::Px(4.0), ..default() }).with_children(|chips| {
            for o in &e.offers {
                let v = o.value.as_f64().unwrap_or(f64::NAN);
                let on = v == now;
                if o.refused.is_some() && !on {
                    continue;
                }
                chip_button(chips, f, &o.word, on, HAND_INK, RuleChip::new("state.voice", &o.word, o.value.clone(), !on));
            }
        });
        crate::rulebook::back_row(col, f, "state.voice", undo);
    });
}

/// The tooltip of the setting.
const VOICE_SAYS: &str = "By the book, laws left to Automatic follow fixed conditions and dates. By voice, each group weighs last year's gains and losses by its vote. A step that keeps its support for some years is made.";

/// The Laws tab's body.
pub fn panel(p: &mut ChildSpawnerCommands, f: &Handle<Font>, rules: &RulesParams) {
    if rules.sandbox.is_none() {
        p.spawn(text(f, NO_HAND, 14.0, MUTED));
        return;
    }
    let Some(known) = rules.known.as_ref().filter(|k| !k.entries().is_empty()) else {
        p.spawn(text(f, ASKING, 14.0, MUTED));
        return;
    };
    if known.laws().is_empty() {
        p.spawn(text(f, NO_STATE, 14.0, MUTED));
        return;
    }
    p.spawn(text(f, ABOUT, 12.5, MUTED));
    let undo = crate::rulebook::set_last(rules);
    if let Some(e) = known.entry("state.voice") {
        setting_row(p, f, e, undo.as_ref());
    }
    for law in known.laws() {
        law_row(p, f, law, known.entry(&law.name), undo.as_ref());
    }
}

/// The tab in lines for a scripted run's `print`: each law, its answer, since when and
/// by whom, and each other answer's net per head to the workers and the owners.
pub fn said(world: &World) -> Vec<String> {
    let Some(known) = world.get_resource::<crate::rulebook::Known>() else { return Vec::new() };
    let mut out = Vec::new();
    for law in known.laws() {
        let others: Vec<String> = law
            .answers
            .iter()
            .filter_map(|(v, s)| {
                let s = s.as_ref()?;
                Some(format!("{v}: moves {}/yr, workers {} {}, owners {} {}", money(s.moved()), a_year(s.per_head(Who::Workers)), stand_word(s.stand(Who::Workers)), a_year(s.per_head(Who::Owners)), stand_word(s.stand(Who::Owners))))
            })
            .collect();
        let mut pending = law.pending.as_ref().map_or(String::new(), |(w, y)| format!(", {w} from {y}"));
        for x in &law.figures {
            pending.push_str(&format!(", {}", figure_word(x)));
        }
        out.push(format!("law {}: {} since {} by {}{pending}; {}", law.name, law.now, law.since, by_word(&law.by), if others.is_empty() { "no sheets".to_string() } else { others.join("; ") }));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use isostate_core::laws::Line;

    fn sheet() -> Sheet {
        Sheet {
            year: 1949,
            lines: vec![
                Line { who: Who::Workers, what: "Rate on pay", total: -1200.0 },
                Line { who: Who::Treasury, what: "Rate on pay", total: 1200.0 },
                Line { who: Who::Treasury, what: "Teachers' pay", total: -1200.0 },
                Line { who: Who::Workers, what: "Teachers' pay", total: 1200.0 },
            ],
            given_up: 300.0,
            given_up_what: "Children's wages",
            people: [990.0, 10.0],
            income: [99000.0, 5000.0],
            idle: None,
            reach: None,
        }
    }

    #[test]
    fn an_answers_tooltip_keeps_the_rules_of_words() {
        let body = sheet_tip("state.school_years", "9 years", Some(&Sheet { reach: Some(7), ..sheet() }), None);
        let said = body.words();
        assert!(said.contains("grow to this over 7 years"), "{said}");
        assert!(said.contains("Workers · against") && said.contains("Owners · neither"), "{said}");
        assert!(said.contains("Workers · children's wages: −£300.00/yr"), "{said}");
        let sentences: String = body.says.iter().map(|p| p.text()).collect();
        let parts: Vec<&str> = sentences.split(". ").collect();
        assert!(parts.len() <= 3, "{sentences}");
        for s in parts {
            assert!(s.split_whitespace().count() <= 18, "{s}");
        }
        for banned in ["a head", "by hand", "hand"] {
            assert!(!said.to_lowercase().contains(banned), "{banned}: {said}");
        }
    }

    #[test]
    fn a_weighed_tooltip_shows_each_voice_and_the_support() {
        let w = Weigh { voices: [2.0 / 3.0, 1.0], held: Vec::new(), span: 4 };
        let body = sheet_tip("state.school_years", "9 years", Some(&sheet()), Some((&w, Some(2))));
        assert_eq!(thousands(163649), "163,649");
        assert_eq!(thousands(999), "999");
        let said = body.words();
        assert!(said.contains("Workers · voice 67%: −0.3% of income") && said.contains("Owners · voice 100%: 0% of income"), "{said}");
        assert!(said.contains("Support: −"), "{said}");
        let sentences: String = body.says.iter().map(|p| p.text()).collect();
        let parts: Vec<&str> = sentences.split(". ").collect();
        assert!(parts.len() <= 3, "{sentences}");
        for s in parts {
            assert!(s.split_whitespace().count() <= 18, "{s}");
        }
    }

    /// A pension under the rate on pay: the workers pay it and get it, so their net
    /// is the same at every share (laws-truth, fault 1). The tooltip and the
    /// print must still move with the answer.
    #[test]
    fn a_pensions_tooltip_moves_with_its_share() {
        let at = |cost: f64| Sheet {
            lines: vec![
                Line { who: Who::Workers, what: "Rate on pay", total: -cost },
                Line { who: Who::Treasury, what: "Rate on pay", total: cost },
                Line { who: Who::Treasury, what: "Pensions", total: -cost },
                Line { who: Who::Workers, what: "Pensions", total: cost },
            ],
            given_up: 80.0,
            given_up_what: "Wages of the old",
            ..sheet()
        };
        let (low, high) = (at(1000.0), at(2000.0));
        assert_eq!(low.per_head(Who::Workers), high.per_head(Who::Workers));
        let (a, b) = (sheet_tip("state.pension_share", "20%", Some(&low), None).words(), sheet_tip("state.pension_share", "40%", Some(&high), None).words());
        assert!(a.contains("Moves: £1,000/yr"), "{a}");
        assert_ne!(a.replace("20%", ""), b.replace("40%", ""));
    }

    /// A tax on rent with all the rent paid by head: the workers are spared the
    /// rate on pay and pay the rate on rent out of their dividend, so both sides
    /// net nothing (laws-truth, fault 2: "Rent reads £0.00 on both sides"). The
    /// tooltip says why, and what moves.
    #[test]
    fn a_tax_on_rent_paid_by_head_says_the_workers_pay_it() {
        let s = Sheet {
            lines: vec![
                Line { who: Who::Workers, what: "Rate on pay", total: 600.0 },
                Line { who: Who::Treasury, what: "Rate on pay", total: -600.0 },
                Line { who: Who::Owners, what: "Rate on rent", total: 0.0 },
                Line { who: Who::Workers, what: "Rate on rent", total: -600.0 },
                Line { who: Who::Treasury, what: "Rate on rent", total: 600.0 },
            ],
            given_up: 0.0,
            given_up_what: "",
            ..sheet()
        };
        assert_eq!((s.stand(Who::Workers), s.stand(Who::Owners)), (0, 0));
        let said = sheet_tip("state.tax", "Rent", Some(&s), None).words();
        assert!(said.contains("Moves: £600.00/yr") && said.contains("workers' dividend"), "{said}");
    }

    /// Coverage above all of the living is said in a sentence, with how many times over (fault 3).
    #[test]
    fn coverage_above_the_whole_living_says_so() {
        let body = figure_tip(&Figure { label: "Coverage", value: 2.32, year: 1924, series: "state_coverage" });
        let said = body.words();
        assert!(said.contains("2.3 times over"), "{said}");
    }

    #[test]
    fn a_figures_tooltip_keeps_the_rules_of_words() {
        for label in ["Coverage", "Rate on rent", "Rate on pay", "Relief"] {
            let body = figure_tip(&Figure { label, value: 0.042, year: 1850, series: "state_coverage" });
            let said = body.words();
            assert!(said.contains("4.2%"), "{said}");
            let sentences: String = body.says.iter().map(|p| p.text()).collect();
            let parts: Vec<&str> = sentences.split(". ").collect();
            assert!(parts.len() <= 3, "{sentences}");
            for s in parts {
                assert!(s.split_whitespace().count() <= 18, "{s}");
            }
            for banned in ["a head", "by hand", "hand", "stood", "kept", "there is no"] {
                assert!(!said.to_lowercase().contains(banned), "{banned}: {said}");
            }
        }
    }
}
