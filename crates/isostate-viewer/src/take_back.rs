//! Taking back on screen (`docs/designs/sandbox.md` at v0.6.0, 4.4 and 6.8, stage 8c):
//! the chips that take the last edit by hand back, and what is said when
//! they are pressed and answered. The game's thread keeps one copy of the
//! island from just before the last edit (live.rs, `Back`) and says where it
//! stands and what the edit was (`Standing::back` and `Standing::last`); a
//! press sends `Cmd::TakeBack`, and back.rs forgets what came after.
//!
//! The chips: "Take back the last edit" in the tray's second row, beside Run
//! on, with a muted line under the tray's tools saying where the island would
//! go back to and what progress would be lost, and "Take it
//! back" on the cards that carry a hand's edit, while that edit is the last:
//! a town's ideas card after a discovery there (town_ideas.rs) and a rule's
//! row on the Rules tab after it was set by hand (rulebook.rs). Every one of
//! them is the same order, so a card's chip takes back exactly what the
//! tray's would. The words of the whole phrase stay on the tray's chip so that
//! a script's `click:Take back` still finds the Hand tab's smaller chip on an
//! edit that waits (which cancels that order, and is another thing).
//!
//! A press is under the tray's guards (the clock at the present, nothing out,
//! no year turning, no run on) and stops the clock; the order goes once no
//! month is on its way (`Live::stepping`), since a month asked for before it
//! would be played on the island taken back. The answer goes up as a toast in
//! the hand's ink, "Taken back to January 1791, before Melbourne's people were halved. Clock paused.",
//! and a refusal as a red one in its own words.

// see the note at the top of ui.rs
#![allow(deprecated)]

use bevy::prelude::*;
use isostate_core::edits::{Edit, PinWhen, Purse};

use crate::game::Game;
use crate::live::{Cmd, Live, Standing};
use crate::{clock, Data, Timeline, Toasts};

/// The words of the tray's chip: the whole phrase, which a script clicks by.
pub const TRAY_CHIP: &str = "Take back the last edit";
/// The words of a card's chip.
pub const CARD_CHIP: &str = "Take it back";

/// A chip that takes the last edit by hand back: the tray's or a card's.
#[derive(Component)]
pub struct TakeBackChip;

/// A take back pressed and not yet answered.
#[derive(Resource, Default)]
pub struct Undo {
    /// pressed, and to be sent once no month is on its way
    armed: bool,
    /// sent, and how many answers the game had had then (`Game::answered`)
    sent: Option<u64>,
    /// where the island goes back to ("January 1791"), and what it stands
    /// before ("Melbourne's people were halved"), for the toast
    to: String,
    before: String,
    /// the months of play the take back goes back over (`months_lost`), for the toast
    lost: usize,
    /// the card that asks first is open (`ASK_PAST`), and the answer it waits for
    asking: Option<Entity>,
    /// the card was answered Go back: `press` takes back at its next run
    confirmed: bool,
}

impl Undo {
    /// A take back is pressed and its answer has not come (a script's `settle` waits on it).
    pub fn out(&self) -> bool {
        self.armed || self.sent.is_some()
    }

    /// The card that asks before a take back over more than a year is open.
    pub fn asking(&self) -> bool {
        self.asking.is_some()
    }
}

/// The card's two answers: the safe one first.
#[derive(Component)]
struct KeepPlaying;
#[derive(Component)]
struct GoBack;

/// The words of the card's answers, which a script clicks by.
pub const KEEP_PLAYING: &str = "Keep playing";
pub const GO_BACK: &str = "Go back";

pub fn plugin(app: &mut App) {
    app.init_resource::<Undo>()
        .add_systems(
            Update,
            (
                press.before(crate::game::pump),
                answer_card.after(press).before(crate::game::pump),
                send.after(answer_card).before(crate::game::pump),
                // (after the answer is read and the island forgotten: back.rs)
                answered.after(crate::back::taken_back).before(crate::game::ask_site),
            )
                .run_if(resource_exists::<crate::sandbox::Sandbox>)
                .run_if(resource_exists::<Live>),
        )
        // the card's keys before the Esc card and the note read them
        .add_systems(PreUpdate, card_keys.after(bevy::input::InputSystems).after(crate::tips::escape).before(crate::ui::esc_card).before(crate::note::keys));
}

/// The month the copy stands at, as the clock says it: "January 1791" for
/// the turn into 1791, "June 1791" five months into it.
pub fn date_of(back: (i64, usize)) -> String {
    clock::month_year(clock::Date { year: back.0 as i32 + 1, month: back.1.min(11), part: 0.0 })
}

/// Past how many months of play since the edit a take back asks first, and keeps the game as it
/// stands as a save before it goes back: a year (picked by hand). Within a year it acts at once,
/// as an undo should; past it a press would throw away play the player may not remember was
/// after the edit (a playtester's 25 years, 21 December 2026).
pub const ASK_PAST: usize = 12;

/// Months played from where the copy stands to the present, both as (last year played, months
/// of the next played).
pub fn months_lost(back: (i64, usize), now: (i64, usize)) -> usize {
    let at = |(y, m): (i64, usize)| y * 12 + m as i64;
    (at(now) - at(back)).max(0) as usize
}

/// Where the game stands now, as the copy's place is said: the last year played and the months of
/// the next.
pub fn present(data: &Data, live: &Live) -> (i64, usize) {
    (data.r.y0 as i64 + data.latest() as i64, live.months.min(11))
}

/// The name the game is kept under before a take back over more than a year: "Before taking
/// back, January 1875", in the Load page's list of saves.
pub fn kept_name(now: (i64, usize)) -> String {
    format!("Before taking back, {}", date_of(now))
}

/// A span of play in words: "5 months", "1 year", "25 years", "2 years and 3 months".
pub fn span_words(months: usize) -> String {
    let (y, m) = (months / 12, months % 12);
    let unit = |n: usize, one: &str| if n == 1 { format!("1 {one}") } else { format!("{n} {one}s") };
    match (y, m) {
        (0, m) => unit(m, "month"),
        (y, 0) => unit(y, "year"),
        (y, m) => format!("{} and {}", unit(y, "year"), unit(m, "month")),
    }
}

/// What becomes of the play since the edit, in one sentence; said alike on the tray, the card that
/// asks and the toast. `kept`: the name the game as it stands is kept under, when it is kept (a
/// game that is not being saved, a script's, keeps nothing). None when nothing was played since.
pub fn since_words(lost: usize, kept: Option<&str>) -> Option<String> {
    if lost == 0 {
        return None;
    }
    let span = span_words(lost);
    let are = if lost == 1 || lost == 12 { "is" } else { "are" };
    Some(match kept {
        Some(name) if lost > ASK_PAST => format!("The {span} played since {are} kept as the save \u{201c}{name}\u{201d}."),
        _ if lost > ASK_PAST => format!("The {span} played since {are} lost, since this game is not saved."),
        _ => format!("The {span} played since {are} lost."),
    })
}

/// What the tray says of a saved game's edits once it is opened, while there is nothing newer to
/// take back: a term and a number, and its tooltip. A save keeps the game, not the copy from
/// before its last edit, so those edits stand.
pub fn standing_words(n: usize) -> (String, String) {
    let edits = if n == 1 { "1 edit".to_string() } else { format!("{n} edits") };
    (
        format!("Saved game \u{b7} {edits} \u{b7} they stand"),
        format!("The saved game holds {edits} made before it was opened. They stay in force and cannot be taken back. Only an edit made since the game was opened can be taken back."),
    )
}

/// The last edit as the tray says it: the core's line, less its "By hand".
fn said_of(last: &crate::live::Last) -> String {
    // (said as the last edit's, so that it is not read as being about the tool in hand: Lexi 36)
    let said = last.said.trim_end_matches('.');
    match said.strip_prefix("Ordered by hand: ") {
        Some(order) => order.replace(", at the year's turn, in January ", " · 1 January "),
        // (as its toast says it: ui::spoken)
        None => crate::ui::spoken(said),
    }
}

/// The muted line under the tray while there is something to take back: the edit, where taking it
/// back goes, and what becomes of the play since. `now`: where the game stands; `kept`: whether
/// the game is being saved (`Live::kept`).
pub fn tray_line(s: &Standing, now: (i64, usize), kept: bool) -> Option<String> {
    let (back, last) = (s.back?, s.last.as_ref()?);
    let lost = months_lost(back, now);
    let name = kept_name(now);
    let since = since_words(lost, kept.then_some(name.as_str())).map_or(String::new(), |s| format!(" {s}"));
    Some(format!("Last edit · {}\nTaking it back restores {}.{since}", said_of(last), date_of(back)))
}

/// The edit that would be taken back, while there is one.
pub fn last_edit(s: &Standing) -> Option<&Edit> {
    s.back.and(s.last.as_ref()).map(|l| &l.edit)
}

/// What a factor did, in a word or two: "halved", "raised by a tenth".
fn by(f: f64) -> String {
    let near = |x: f64| (f - x).abs() < 1e-9;
    match () {
        _ if near(0.5) => "halved".to_string(),
        _ if near(2.0) => "doubled".to_string(),
        _ if near(1.1) => "raised by a tenth".to_string(),
        _ if near(1.5) => "raised by half".to_string(),
        _ if near(0.9) => "cut by a tenth".to_string(),
        _ if near(0.7) => "cut by three tenths".to_string(),
        _ => format!("multiplied by {f}"),
    }
}

/// What an edit did, in words that follow "before" ("Melbourne's people
/// were halved"), with the simulation's names: made on the game's thread
/// when the edit is given (live.rs).
pub fn before_words(s: &isostate_core::Sim, edit: &Edit) -> String {
    let town = |t: usize| s.st.town_name.get(t).cloned().unwrap_or_else(|| format!("town {t}"));
    let w = s.st.world.W.max(1);
    let at = |c: usize| format!("{}, {}", c % w, c / w);
    let near = |c: usize| s.st.catch.get(c).and_then(|&t| (t >= 0).then(|| town(t as usize)));
    let idea = |name: &str| s.content.tech_name.iter().position(|n| n == name).and_then(|i| s.content.tech_label.get(i).cloned()).unwrap_or_else(|| name.replace('_', " "));
    let way = |name: &str| s.content.method_name.iter().position(|n| n == name).and_then(|m| s.content.method_label.get(m).cloned()).unwrap_or_else(|| name.replace('_', " "));
    match edit {
        Edit::Money { purse, town: t, factor } => {
            let whose = match purse {
                Purse::Households => "households'",
                Purse::Landlords => "landlords'",
                Purse::Merchants => "merchants'",
            };
            format!("the {whose} money in {} was {}", t.map_or_else(|| "every town".to_string(), town), by(*factor))
        }
        Edit::People { town: t, factor } => format!("{}'s people were {}", town(*t), by(*factor)),
        Edit::Harvest { town: t, factor } => format!("the rest of the year's crop {} was {}", t.map_or_else(|| "in the whole region".to_string(), |t| format!("round {}", town(t))), by(*factor)),
        Edit::Discover { tech, town: t } => format!("{} was found in {} by hand", idea(tech), town(*t)),
        Edit::Rule { name, value } => format!("{} was set to {}", isostate_core::rulebook::label(name), isostate_core::rulebook::display_value(name, value)),
        Edit::FoundTown { cell } => match near(*cell) {
            Some(t) => format!("a town was ordered at {}, in {t}'s district", at(*cell)),
            None => format!("a town was ordered at {}", at(*cell)),
        },
        Edit::BuildWorks { method, cell } => {
            let label = s.content.method_name.iter().position(|n| n == method).map_or(method.clone(), |m| s.content.method_label[m].to_lowercase());
            format!("a works ({label}) was ordered at {}", at(*cell))
        }
        Edit::CloseWorks { works } => format!("{} was ordered closed", s.st.f_name.get(*works).cloned().unwrap_or_else(|| format!("works {works}"))),
        Edit::Pin { idea: name, year, when } => format!("{} was {} {year}", idea(name), if *when == PinWhen::In { "pinned to" } else { "held back until" }),
        Edit::FoundUniversity { cell } => match near(*cell) {
            Some(t) => format!("a university was founded in {t}"),
            None => "a university was founded".to_string(),
        },
        Edit::CloseUniversity { town: t } => format!("the University of {} was closed", town(*t)),
        // the hand on a town's making (town_flow.rs, edits.rs TOWN-FLOW-HAND)
        Edit::Forbid { town: t, method } => format!("{} was turned off in {} by hand", way(method), town(*t)),
        Edit::Allow { town: t, method } => format!("{} was turned on again in {} by hand", way(method), town(*t)),
        Edit::CloseKind { town: t, good } => {
            let label = s.content.good_name.iter().position(|n| n == good).map_or(good.replace('_', " "), |g| s.content.good_label[g].to_lowercase());
            format!("the works making {label} in {} were ordered closed and forbidden", town(*t))
        }
        // GROUND-BRUSH (ground.rs)
        Edit::Ground { kind, lay, squares, .. } => crate::ground::before_words(*kind, *lay, squares, &at, &near),
        // NAMES (naming.rs)
        Edit::RenameTown { town: t, name } => format!("{} was renamed {name}", town(*t)),
        Edit::NameOrderedTown { name } => format!("the town ordered was named {name}"),
    }
}

/// Whether the hand may act now, or the tray's refusal: the present only, and
/// one thing at a time.
fn may_take_back(tl: &Timeline, data: &Data, live: &Live, game: &Game, running: bool) -> Result<(), &'static str> {
    if (tl.t.floor() as usize) < data.latest() || data.r.filled >= data.r.ny {
        return Err(crate::sandbox::PAST);
    }
    if game.busy || live.turning() || running {
        return Err(crate::sandbox::BUSY);
    }
    Ok(())
}

/// Only the plain Undo shortcut can rewind the region. In particular,
/// Ctrl+Shift+Z and Cmd+Shift+Z are commonly used to redo an edit.
fn undo_shortcut(keys: &ButtonInput<KeyCode>) -> bool {
    keys.just_pressed(KeyCode::KeyZ)
        && (keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]) != keys.any_pressed([KeyCode::SuperLeft, KeyCode::SuperRight]))
        && !keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight, KeyCode::AltLeft, KeyCode::AltRight])
}

/// What the card that asks says: its question, then the edit, where the game returns to and how
/// much is played again, and what becomes of the game as it stands (`since_words`).
pub fn card_words(s: &Standing, now: (i64, usize), kept: bool) -> Option<(String, Vec<String>)> {
    let (back, last) = (s.back?, s.last.as_ref()?);
    let lost = months_lost(back, now);
    let span = span_words(lost);
    let name = kept_name(now);
    let mut lines = vec![format!("Edit \u{b7} {}", said_of(last)), format!("Back to {} \u{b7} {span} to play again", date_of(back))];
    lines.extend(since_words(lost, kept.then_some(name.as_str())));
    Some((format!("Take back {span} of play?"), lines))
}

/// Whether a press asks first: past `ASK_PAST` months of play since the edit.
pub fn asks_first(s: &Standing, now: (i64, usize)) -> bool {
    s.back.is_some_and(|back| months_lost(back, now) > ASK_PAST)
}

/// A take back chip pressed, or the card that asked answered: under the tray's guards, the clock
/// is stopped and the order armed, to go once no month is on its way. A press past a year of
/// play since the edit opens the card that asks first, and stops the clock while it asks.
#[allow(clippy::too_many_arguments)]
fn press(
    q: Query<&Interaction, (Changed<Interaction>, With<TakeBackChip>)>,
    keys: Res<ButtonInput<KeyCode>>,
    note: Option<Res<crate::note::NoteLine>>,
    mut undo: ResMut<Undo>,
    mut tl: ResMut<Timeline>,
    data: Res<Data>,
    live: Res<Live>,
    mut game: ResMut<Game>,
    sb: Res<crate::sandbox::Sandbox>,
    mut toasts: ResMut<Toasts>,
    time: Res<Time>,
    mut commands: Commands,
    font: Res<crate::UiFont>,
) {
    // Ctrl+Z (Cmd+Z on a Mac) is the tray's chip pressed (Lexi 23), unless a note is being typed
    let undo_key = undo_shortcut(&keys) && !note.is_some_and(|n| n.open());
    let pressed = undo_key || q.iter().any(|i| *i == Interaction::Pressed);
    // the card's Go back (answer_card) is a press that has asked already
    let confirmed = std::mem::take(&mut undo.confirmed);
    if !pressed && !confirmed {
        return;
    }
    // (a second press while the first is out, or while the card asks, is let be)
    if undo.out() || (undo.asking() && !confirmed) {
        return;
    }
    let now = time.elapsed_secs();
    if let Err(why) = may_take_back(&tl, &data, &live, &game, sb.running()) {
        toasts.say("orders_refused", why, "By hand", now);
        return;
    }
    let (Some(back), Some(last)) = (live.standing.back, live.standing.last.as_ref()) else {
        toasts.say("orders_refused", crate::live::NOTHING_TO_TAKE_BACK, "By hand", now);
        return;
    };
    let at = present(&data, &live);
    tl.playing = false;
    game.follow = None;
    if !confirmed && asks_first(&live.standing, at) {
        if let Some((title, lines)) = card_words(&live.standing, at, live.kept) {
            undo.asking = Some(spawn_card(&mut commands, &font.0, &title, &lines));
        }
        return;
    }
    (undo.to, undo.before, undo.lost) = (date_of(back), last.before.clone(), months_lost(back, at));
    undo.armed = true;
    // (nothing else may be sent until the answer comes)
    game.busy = true;
    game.note = None;
}

/// The card that asks, in the middle of the screen, as the card that asks before quitting is
/// (window_memory.rs): the question, its lines, and the two answers, the safe one first.
#[allow(deprecated)]
fn spawn_card(commands: &mut Commands, f: &Handle<Font>, title: &str, lines: &[String]) -> Entity {
    commands
        .spawn((
            Node { position_type: PositionType::Absolute, left: Val::Px(0.0), right: Val::Px(0.0), top: Val::Px(0.0), bottom: Val::Px(0.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
            GlobalZIndex(70),
        ))
        .with_children(|w| {
            w.spawn(crate::ui::card(Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(8.0), padding: UiRect::axes(Val::Px(22.0), Val::Px(16.0)), max_width: Val::Px(460.0), border_radius: BorderRadius::all(Val::Px(14.0)), ..default() }))
                .insert((Interaction::default(), bevy::ui::FocusPolicy::Block))
                .with_children(|c| {
                    c.spawn(crate::ui::text(f, title, 18.0, crate::ui::INK));
                    for line in lines {
                        c.spawn(crate::ui::text(f, line, 13.5, crate::ui::MUTED));
                    }
                    c.spawn(Node { justify_content: JustifyContent::End, column_gap: Val::Px(8.0), margin: UiRect::top(Val::Px(4.0)), ..default() }).with_children(|row| {
                        crate::ui::small_button(row, f, KEEP_PLAYING, KeepPlaying);
                        crate::ui::small_button(row, f, GO_BACK, GoBack);
                    });
                });
        })
        .id()
}

/// The card answered: Keep playing shuts it and changes nothing; Go back shuts it and takes back
/// (`press`, which looks at the guards again).
#[allow(deprecated)]
fn answer_card(keep: Query<&Interaction, (Changed<Interaction>, With<KeepPlaying>)>, go: Query<&Interaction, (Changed<Interaction>, With<GoBack>)>, mut undo: ResMut<Undo>, mut commands: Commands) {
    let kept = keep.iter().any(|i| *i == Interaction::Pressed);
    let gone = go.iter().any(|i| *i == Interaction::Pressed);
    if kept || gone {
        undo.answer(&mut commands, gone);
    }
}

/// While the card asks, Escape keeps playing and Enter goes back, and no other key is seen.
fn card_keys(mut keys: ResMut<ButtonInput<KeyCode>>, mut undo: ResMut<Undo>, mut commands: Commands) {
    if !undo.asking() {
        return;
    }
    if keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::NumpadEnter) {
        undo.answer(&mut commands, true);
    } else if keys.just_pressed(KeyCode::Escape) {
        undo.answer(&mut commands, false);
    }
    keys.reset_all();
}

impl Undo {
    /// The card shut, and with `go` the take back pressed again as one that has asked.
    fn answer(&mut self, commands: &mut Commands, go: bool) {
        if let Some(card) = self.asking.take() {
            commands.entity(card).despawn();
        }
        self.confirmed = go;
    }
}

/// The armed take back goes once no month is on its way.
fn send(mut undo: ResMut<Undo>, live: Res<Live>, game: Res<Game>) {
    if !undo.armed || live.stepping() {
        return;
    }
    undo.armed = false;
    undo.sent = Some(game.answered);
    live.send(Cmd::TakeBack);
}

/// The answer: a toast in the hand's ink, or the refusal in red.
#[allow(clippy::too_many_arguments)]
fn answered(mut undo: ResMut<Undo>, game: Res<Game>, data: Res<Data>, live: Res<Live>, mut toasts: ResMut<Toasts>, time: Res<Time>, mut picked: ResMut<crate::Picked>) {
    let Some(at) = undo.sent else { return };
    if game.busy || game.answered <= at {
        return;
    }
    undo.sent = None;
    let when = clock::month_year(clock::date(data.r.y0, clock::at(data.latest(), live.months.min(11))));
    match &game.note {
        Some((true, line)) if line.starts_with("Taken back") => {
            let said = taken_back_words(&undo.to, &undo.before, undo.lost, live.kept_as.as_deref());
            toasts.say("hand", &said, &when, time.elapsed_secs());
            // the ring of the last click, which was very likely where the edit was made, goes with
            // it: it no longer marks anything done (Lexi 24)
            (picked.what, picked.at) = (None, None);
            println!("sandbox: {when}: {said}");
        }
        Some((_, why)) => {
            toasts.say("orders_refused", why, "By hand", time.elapsed_secs());
            println!("sandbox: refused, {when}: {why}");
        }
        None => {}
    }
}

/// The toast of an edit taken back: where the game went back to, before what, and what became of
/// the play since, in the tray's words (`since_words`). `kept`: the name the game was kept under.
pub fn taken_back_words(to: &str, before: &str, lost: usize, kept: Option<&str>) -> String {
    let since = since_words(lost, kept).map_or(String::new(), |s| format!(" {s}"));
    format!("Taken back to {to}, before {before}.{since} Clock paused.")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::live::Last;

    #[test]
    fn undo_never_rewinds_the_region_for_a_redo_shortcut() {
        let mut keys = ButtonInput::default();
        keys.press(KeyCode::KeyZ);
        assert!(!undo_shortcut(&keys));
        for modifier in [KeyCode::ControlLeft, KeyCode::ControlRight, KeyCode::SuperLeft, KeyCode::SuperRight] {
            keys.press(modifier);
            assert!(undo_shortcut(&keys));
            for extra in [KeyCode::ShiftLeft, KeyCode::ShiftRight, KeyCode::AltLeft, KeyCode::AltRight] {
                keys.press(extra);
                assert!(!undo_shortcut(&keys));
                keys.release(extra);
            }
            keys.release(modifier);
        }
        keys.press(KeyCode::ControlLeft);
        keys.press(KeyCode::SuperLeft);
        assert!(!undo_shortcut(&keys));
        keys.release(KeyCode::SuperLeft);
        keys.clear_just_pressed(KeyCode::KeyZ);
        assert!(!undo_shortcut(&keys), "holding the keys down is not a second press");
    }

    #[test]
    fn the_tray_says_where_the_island_goes_back_to_and_before_what() {
        let mut s = Standing::default();
        let now = (1790, 3);
        assert_eq!((tray_line(&s, now, true), last_edit(&s)), (None, None), "nothing to take back");
        let edit = Edit::People { town: 3, factor: 0.5 };
        s.back = Some((1790, 0));
        s.last = Some(Last { edit: edit.clone(), said: "By hand: Melbourne's people, 19,380 to 9,690".into(), before: "Melbourne's people were halved".into() });
        assert_eq!(tray_line(&s, now, true).unwrap(), "Last edit · Melbourne's people changed from 19,380 to 9,690\nTaking it back restores January 1791. The 3 months played since are lost.");
        // made this very month: nothing is played since
        assert_eq!(tray_line(&s, (1790, 0), true).unwrap(), "Last edit · Melbourne's people changed from 19,380 to 9,690\nTaking it back restores January 1791.");
        assert_eq!(last_edit(&s), Some(&edit));
        // five months into 1791, and an answer that ends in a full stop already
        s.back = Some((1790, 5));
        s.last.as_mut().unwrap().said = "Ordered by hand: a works (brickworks) at 31, 40, at the year's turn, in January 1792.".into();
        assert_eq!(tray_line(&s, (1790, 5), true).unwrap(), "Last edit · a works (brickworks) at 31, 40 · 1 January 1792\nTaking it back restores June 1791.");
        assert_eq!(taken_back_words("January 1791", "Melbourne's people were halved", 0, None), "Taken back to January 1791, before Melbourne's people were halved. Clock paused.");
        // with no copy the edit is not offered, whatever was last said
        s.back = None;
        assert_eq!((tray_line(&s, now, true), last_edit(&s)), (None, None));
        assert_eq!([by(0.5), by(2.0), by(1.1), by(0.9), by(1.25)], ["halved", "doubled", "raised by a tenth", "cut by a tenth", "multiplied by 1.25"]);
    }

    /// A playtester set the Rent dividend in 1850, played to 1875 and pressed Take back (21
    /// December 2026): it asks first, says where it goes, how much is played again and the name the
    /// game is kept under, and the toast afterward says the same in the same words.
    #[test]
    fn a_take_back_over_25_years_asks_and_says_what_is_kept_and_within_a_year_does_not() {
        let mut s = Standing::default();
        s.back = Some((1849, 0));
        s.last = Some(Last { edit: Edit::Rule { name: "rent_dividend".into(), value: 0.25.into() }, said: "By hand: Rent dividend, none to 25%".into(), before: "the Rent dividend was set to 25%".into() });
        let now = (1874, 0);
        assert_eq!(months_lost((1849, 0), now), 300);
        assert!(asks_first(&s, now));
        let (title, lines) = card_words(&s, now, true).unwrap();
        assert_eq!(title, "Take back 25 years of play?");
        assert_eq!(lines, ["Edit · Rent dividend changed from none to 25%", "Back to January 1850 · 25 years to play again", "The 25 years played since are kept as the save “Before taking back, January 1875”."]);
        let kept = "The 25 years played since are kept as the save “Before taking back, January 1875”.";
        assert_eq!(tray_line(&s, now, true).unwrap(), format!("Last edit · Rent dividend changed from none to 25%\nTaking it back restores January 1850. {kept}"));
        assert_eq!(taken_back_words("January 1850", "the Rent dividend was set to 25%", 300, Some("Before taking back, January 1875")), format!("Taken back to January 1850, before the Rent dividend was set to 25%. {kept} Clock paused."));
        // a game that is not being saved says so, and keeps nothing
        assert_eq!(card_words(&s, now, false).unwrap().1[2], "The 25 years played since are lost, since this game is not saved.");
        // a year to the month is within a year: it acts at once, as before
        for (now, asks) in [((1850, 0), false), ((1849, 7), false), ((1850, 1), true)] {
            assert_eq!(asks_first(&s, now), asks, "{now:?}");
        }
        assert_eq!(since_words(12, None).unwrap(), "The 1 year played since is lost.");
        assert_eq!([span_words(1), span_words(5), span_words(12), span_words(27), span_words(300)], ["1 month", "5 months", "1 year", "2 years and 3 months", "25 years"]);
        assert_eq!(kept_name((1874, 5)), "Before taking back, June 1875");
    }

    /// The toasts of edits read as a person would say them (21 December 2026: a playtester read
    /// "By hand: Rent dividend, its default to 25%").
    #[test]
    fn an_edits_toast_says_what_changed_from_what_to_what() {
        use crate::ui::spoken;
        assert_eq!(spoken("By hand: Rent dividend, none to 25%"), "Rent dividend changed from none to 25%");
        assert_eq!(spoken("By hand: Melbourne's people, 19,380 to 9,690"), "Melbourne's people changed from 19,380 to 9,690");
        assert_eq!(spoken("By hand: households' money in every town, 1,204 to 1,324"), "Households' money in every town changed from 1,204 to 1,324");
        assert_eq!(spoken("By hand: the rest of 1850's harvest round Ely, 100% to 90% of an ordinary year"), "The rest of 1850's harvest round Ely changed from 100% to 90% of an ordinary year");
        // a line of another shape keeps its words
        assert_eq!(spoken("By hand: Coke smelting found in Ely in 1790"), "Coke smelting found in Ely in 1790");
        assert_eq!(spoken("By hand: Ely is now called Wells"), "Ely is now called Wells");
        assert_eq!(spoken("By hand: Ely ironworks (bloomery) at 31, 40, in Ely's district, built for 1,200"), "Ely ironworks (bloomery) at 31, 40, in Ely's district, built for 1,200");
        assert_eq!(spoken("Coal found at Ely"), "Coal found at Ely");
    }
}
