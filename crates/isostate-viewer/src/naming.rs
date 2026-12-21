//! NAMES (Lexi's notes 22 and 25, on her branch `contrib/lexi`): a town
//! given another name, the town ordered by hand given its name before it is
//! founded, and the saved game given a name of its own.
//!
//! A town's name is the simulation's (`State::town_name`), so a new one is an
//! edit by hand like any other (`Edit::RenameTown`, `Edit::NameOrderedTown`):
//! carried out at once, kept in the save with the game's edits, listed on the
//! Hand tab and taken back as any edit is. News written before it keeps the
//! name the town had then.
//!
//! The way in: a click on a town's name at the top of its note, which is then
//! typed in its place, as a number on the start page is (Lexi 68); a click on
//! the saved game's name on the card at the top left, typed in its place in
//! the same way; and, after the Town tool's order is taken, the card opens by
//! itself to name the town to be (Escape lets the island name it). The card
//! stands under the clock with the name as typed; its Ok or Enter puts it in,
//! Escape lets it go (Lexi 144). While it is open the keyboard is the card's:
//! nothing else in the game sees a key.
//!
//! What the viewer shows follows the simulation: the game's thread sends the
//! names with every answer (`Standing::town_names`), and they are written
//! into the run's list of towns here (`take_names`), once nothing else holds
//! the run.

// see the note at the top of ui.rs
#![allow(deprecated)]

use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;
use isostate_core::edits::Edit;

use crate::game::Game;
use crate::live::{Cmd, Live};
use crate::ui::{card, text, UiState, INK, MUTED};
use crate::{Data, Timeline, Toasts, UiFont};

/// What is being named.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Town(usize),
    /// the town ordered by hand this year, to be founded at the year's end
    Ordered,
    /// the saved game itself, by its name on the card at the top left (Lexi 106, 107): kept beside
    /// the saves (`saves::names_in`), not an edit of the island's
    Save,
}

/// The card: what is being named and the name as typed.
#[derive(Resource, Default)]
pub struct Naming {
    target: Option<Target>,
    typed: String,
    /// raised whenever the card is to be drawn again
    version: u64,
    /// an edit sent and not yet answered
    sent: bool,
    /// the name is typed in the note's title, not on the card
    inline: bool,
    /// the name is typed in place on the card at the top left
    on_card: bool,
}

impl Naming {
    /// Open the card to name `target`, beginning from `from`.
    pub fn open(&mut self, target: Target, from: &str) {
        self.target = Some(target);
        self.typed = from.to_string();
        self.inline = false;
        self.on_card = false;
        self.version += 1;
    }

    /// The name as typed in place on the card at the top left, while it is: the saved game's.
    pub fn card_typed(&self) -> Option<&str> {
        (self.on_card && self.target.is_some()).then_some(self.typed.as_str())
    }

    /// Open a name for typing in place: a town's in its note's title, the game's on its card.
    pub fn open_inline(&mut self, target: Target, from: &str) {
        self.open(target, from);
        self.inline = true;
    }

    /// The card is open: the keyboard is its.
    pub fn typing(&self) -> bool {
        self.target.is_some()
    }
}

/// The card's root.
#[derive(Component)]
struct NamingCard;
#[derive(Component)]
struct NamingTitle;
#[derive(Component)]
struct NamingField;
#[derive(Component)]
struct NamingFoot;
/// The card's Ok, which does what Enter does (Lexi 144).
#[derive(Component)]
struct NamingOk;

/// The title of the note on what was clicked (main.rs): a town's name there is typed in place.
#[derive(Component)]
pub struct RenameTitle;

pub fn plugin(app: &mut App) {
    app.init_resource::<Naming>().init_resource::<Outgoing>().init_resource::<SaveName>()
        .add_systems(Update, keep_save_name)
        .add_systems(PostStartup, spawn_card)
        .add_systems(PreUpdate, keys.after(bevy::input::InputSystems).after(crate::tips::escape).before(crate::ui::esc_card).before(crate::note::keys))
        .add_systems(Update, (ok_clicks, open_from_buttons, draw, title_in_place, answered, take_names).chain().after(crate::game::pump));
}

fn spawn_card(mut commands: Commands, font: Res<UiFont>) {
    let f = &font.0;
    commands
        .spawn((crate::window_memory::HudTop::default(), Node { position_type: PositionType::Absolute, top: Val::Px(150.0), left: Val::Px(0.0), right: Val::Px(0.0), justify_content: JustifyContent::Center, ..default() }, Visibility::Hidden, NamingCard, GlobalZIndex(40)))
        .with_children(|row| {
            row.spawn(card(Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(6.0), padding: UiRect::axes(Val::Px(18.0), Val::Px(12.0)), min_width: Val::Px(380.0), border_radius: BorderRadius::all(Val::Px(14.0)), ..default() }))
                .with_children(|c| {
                    c.spawn((text(f, "", 17.0, INK), NamingTitle));
                    c.spawn((Node { padding: UiRect::axes(Val::Px(10.0), Val::Px(5.0)), border: UiRect::all(Val::Px(2.0)), border_radius: BorderRadius::all(Val::Px(8.0)), ..default() }, BorderColor::all(INK), BackgroundColor(Color::WHITE)))
                        .with_children(|b| {
                            b.spawn((text(f, "", 20.0, INK), NamingField));
                        });
                    c.spawn((text(f, "", 12.0, MUTED), NamingFoot));
                    c.spawn(Node { justify_content: JustifyContent::End, margin: UiRect::top(Val::Px(2.0)), ..default() }).with_children(|row| {
                        crate::ui::small_button(row, f, "Ok", NamingOk);
                    });
                });
        });
}

/// The keyboard while the card is open: letters, spaces, hyphens and
/// apostrophes; Backspace; Enter puts the name in; Escape lets it go. Every
/// key is then hidden from the rest of the game for the frame.
fn keys(mut typed: MessageReader<KeyboardInput>, mut keys: ResMut<ButtonInput<KeyCode>>, mut naming: ResMut<Naming>, mut out: ResMut<Outgoing>) {
    let pressed: Vec<Key> = typed.read().filter(|k| k.state.is_pressed()).map(|k| k.logical_key.clone()).collect();
    if naming.target.is_none() {
        return;
    }
    // a script presses keys without the keyboard's messages (script.rs, `key:`), as note.rs reads them
    let mut pressed = pressed;
    for (code, key) in [(KeyCode::Backspace, Key::Backspace), (KeyCode::Enter, Key::Enter), (KeyCode::Escape, Key::Escape)] {
        if keys.just_pressed(code) && !pressed.contains(&key) {
            pressed.push(key);
        }
    }
    for k in pressed {
        match k {
            Key::Character(c) => {
                // (a saved game's name may have figures and a few marks in it too: "Planet 7, rivers")
                let save = naming.target == Some(Target::Save);
                let longest = if save { crate::saves::NAME_LONGEST } else { isostate_core::edits::NAME_LONGEST };
                for ch in c.chars().filter(|ch| ch.is_alphabetic() || matches!(ch, ' ' | '-' | '\'' | '.') || (save && (ch.is_alphanumeric() || ",&!?()".contains(*ch)))) {
                    if naming.typed.chars().count() < longest {
                        naming.typed.push(ch);
                    }
                }
                naming.version += 1;
            }
            Key::Space => {
                naming.typed.push(' ');
                naming.version += 1;
            }
            Key::Backspace => {
                naming.typed.pop();
                naming.version += 1;
            }
            Key::Enter => {
                put_in(&mut naming, &mut out);
                break;
            }
            Key::Escape => {
                naming.target = None;
                naming.version += 1;
                break;
            }
            _ => {}
        }
    }
    keys.reset_all();
}

/// The name as typed put in, by Enter or the card's Ok, and the card closed: nothing is put in
/// for a name left empty.
fn put_in(naming: &mut Naming, out: &mut Outgoing) {
    let name = naming.typed.trim().to_string();
    if let Some(target) = naming.target.take() {
        if !name.is_empty() {
            match target {
                Target::Town(town) => out.0 = Some(Edit::RenameTown { town, name }),
                Target::Ordered => out.0 = Some(Edit::NameOrderedTown { name }),
                Target::Save => out.1 = Some(name),
            }
        }
    }
    naming.version += 1;
}

/// The card's Ok does what Enter does.
fn ok_clicks(q: Query<&Interaction, (Changed<Interaction>, With<NamingOk>)>, mut naming: ResMut<Naming>, mut out: ResMut<Outgoing>) {
    if q.iter().any(|i| *i == Interaction::Pressed) && naming.target.is_some() && !naming.inline {
        put_in(&mut naming, &mut out);
    }
}

/// A name put in: an edit to be sent to the game's thread, or the saved game's name to be kept.
#[derive(Resource, Default)]
pub struct Outgoing(Option<Edit>, Option<String>);

/// The saved game's name as the player gave it, if they did (`saves::name_given`), read once the
/// game is there; None for its own name ("Planet 7": `saves::save_name`).
#[derive(Resource, Default)]
pub struct SaveName {
    pub given: Option<String>,
    read: bool,
}

/// A click on a town's name opens it for typing in its place, and so does a click on the saved
/// game's name on the card at the top left.
#[allow(clippy::too_many_arguments)]
fn open_from_buttons(
    card: Query<&Interaction, (Changed<Interaction>, With<crate::ui::CardNameText>)>,
    town: Query<&Interaction, (Changed<Interaction>, With<RenameTitle>)>,
    picked: Res<crate::Picked>,
    data: Res<Data>,
    live: Option<Res<Live>>,
    tl: Res<Timeline>,
    mut naming: ResMut<Naming>,
) {
    let present = live.is_some() && (tl.t.floor() as usize) >= data.latest();
    // a click on the name on the card at the top left: the saved game's, whatever year the clock
    // is on (the name is not the island's)
    if card.iter().any(|i| *i == Interaction::Pressed) && live.is_some() && naming.target.is_none() {
        naming.open_inline(Target::Save, "");
        naming.on_card = true;
    }
    // a click on a town's name in its note, in a game at the present
    if town.iter().any(|i| *i == Interaction::Pressed) && present && naming.target.is_none() {
        // (begun empty, as a number typed on the start page is: Enter with nothing typed leaves the name)
        if let Some(crate::Pick::Town(t)) = picked.what {
            naming.open_inline(Target::Town(t), "");
        }
    }
    // a town's name typed in place is let go when another thing is picked
    let gone = match naming.target.filter(|_| naming.inline) {
        Some(Target::Town(t)) => picked.what != Some(crate::Pick::Town(t)),
        _ => false,
    };
    if gone {
        naming.target = None;
        naming.inline = false;
        naming.version += 1;
    }
}

/// The card drawn as the name is typed.
#[allow(clippy::type_complexity)]
fn draw(
    naming: Res<Naming>,
    data: Res<Data>,
    mut root: Query<&mut Visibility, With<NamingCard>>,
    mut title: Query<&mut Text, (With<NamingTitle>, Without<NamingField>, Without<NamingFoot>)>,
    mut field: Query<&mut Text, (With<NamingField>, Without<NamingTitle>, Without<NamingFoot>)>,
    mut foot: Query<&mut Text, (With<NamingFoot>, Without<NamingTitle>, Without<NamingField>)>,
    mut drawn: Local<Option<u64>>,
) {
    // (drawn once at the first frame and then as the naming changes)
    if *drawn == Some(naming.version) {
        return;
    }
    *drawn = Some(naming.version);
    for mut v in &mut root {
        v.set_if_neq(if naming.target.is_some() && !naming.inline { Visibility::Inherited } else { Visibility::Hidden });
    }
    let Some(target) = naming.target else { return };
    let (head, said) = match target {
        Target::Town(t) => (format!("Rename {}", data.r.header.towns.get(t).map_or("the town", |x| x.name.as_str())), "Ok or Enter gives it the name; Escape leaves it as it is."),
        Target::Ordered => ("Name the new town".to_string(), "Ok or Enter gives it the name; Escape lets the game name it."),
        Target::Save => ("Rename the game".to_string(), "Ok or Enter gives it the name; Escape leaves it as it is."),
    };
    for mut t in &mut title {
        t.0 = head.clone();
    }
    for mut t in &mut field {
        t.0 = format!("{}|", naming.typed);
    }
    for mut t in &mut foot {
        t.0 = said.to_string();
    }
}

/// A town's name in the title of its note: as typed, with a mark where the next letter goes,
/// while it is typed there; and the town's name as it now stands otherwise, so that a name given
/// shows there as soon as the simulation has it. Under the pointer it is in the accent, to say a
/// click does something.
#[allow(clippy::type_complexity)]
fn title_in_place(
    naming: Res<Naming>,
    picked: Res<crate::Picked>,
    data: Res<Data>,
    live: Option<Res<Live>>,
    mut title: Query<(&mut Text, &mut TextColor, &Interaction), With<RenameTitle>>,
) {
    let Some(crate::Pick::Town(t)) = picked.what else { return };
    let Ok((mut text, mut ink, hover)) = title.single_mut() else { return };
    let typing = naming.inline && naming.target == Some(Target::Town(t));
    let want = if typing { format!("{}|", naming.typed) } else { data.r.header.towns.get(t).map_or(String::new(), |x| x.name.clone()) };
    if text.0 != want {
        text.0 = want;
    }
    let colour = if typing || (live.is_some() && *hover != Interaction::None) { crate::sandbox::HAND_INK } else { INK };
    if ink.0 != colour {
        ink.0 = colour;
    }
}

/// The saved game's name: read from beside the saves once the game is there, and a name put in
/// kept there at once (it is the player's, not the island's: nothing is sent to the game's thread,
/// and taking an edit back leaves it). Its own name typed again lets it follow its own again.
fn keep_save_name(mut out: ResMut<Outgoing>, mut name: ResMut<SaveName>, live: Option<Res<Live>>, data: Res<Data>, mut toasts: ResMut<Toasts>, time: Res<Time>) {
    let Some(live) = live else {
        out.1 = None;
        return;
    };
    let folder = crate::saves::folder();
    if !name.read {
        name.given = crate::saves::name_given(&folder, live.started);
        name.read = true;
    }
    if let Some(typed) = out.1.take() {
        let own = crate::saves::save_name(None, data.r.header.meta.seed);
        let given = (typed != own).then_some(typed);
        match crate::saves::set_name(&folder, live.started, given.as_deref().unwrap_or("")) {
            Ok(()) => name.given = given,
            Err(e) => toasts.say("orders_refused", &format!("The name could not be kept: {}", crate::saves::plainly(&e)), "The game", time.elapsed_secs()),
        }
    }
}

/// A name put in goes to the game's thread, under the hand's guards (the
/// present, nothing else out); its answer goes up as a toast.
#[allow(clippy::too_many_arguments)]
fn answered(mut out: ResMut<Outgoing>, mut naming: ResMut<Naming>, live: Option<Res<Live>>, mut game: Option<ResMut<Game>>, tl: Res<Timeline>, data: Res<Data>, mut toasts: ResMut<Toasts>, time: Res<Time>) {
    let now = time.elapsed_secs();
    let (Some(live), Some(game)) = (live, game.as_mut()) else {
        out.0 = None;
        return;
    };
    if let Some(edit) = out.0.take() {
        if (tl.t.floor() as usize) < data.latest() {
            toasts.say("orders_refused", crate::sandbox::PAST, "By hand", now);
        } else if game.busy || live.turning() {
            toasts.say("orders_refused", crate::sandbox::BUSY, "By hand", now);
        } else {
            live.send(Cmd::ByHand(edit));
            game.busy = true;
            game.note = None;
            naming.sent = true;
        }
        return;
    }
    if naming.sent && !game.busy {
        naming.sent = false;
        if let Some((ok, line)) = &game.note {
            toasts.say(if *ok { "hand" } else { "orders_refused" }, line, "By hand", now);
        }
    }
}

/// The names as the game's thread last sent them, written into the run's
/// towns: at once if nothing else holds the run, or on a later frame.
fn take_names(live: Option<Res<Live>>, mut data: ResMut<Data>, mut ui: ResMut<UiState>) {
    let Some(live) = live else { return };
    let names = &live.standing.town_names;
    let differ = data.r.header.towns.iter().zip(names).any(|(t, n)| t.name != *n);
    if differ {
        if let Some(r) = std::sync::Arc::get_mut(&mut data.r) {
            for (t, n) in r.header.towns.iter_mut().zip(names) {
                if t.name != *n {
                    t.name = n.clone();
                }
            }
            ui.dirty += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Lexi 144: "the whole window should have an Ok instead of only accepting Enter".
    #[test]
    fn the_naming_card_has_an_ok_that_puts_the_name_in() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default())).init_asset::<Font>();
        app.insert_resource(crate::UiFont(Handle::default())).init_resource::<Naming>().init_resource::<Outgoing>().add_systems(Startup, spawn_card).add_systems(Update, ok_clicks);
        app.update();
        let world = app.world_mut();
        // Ok does what Enter does: the name as typed put in, and the card closed
        world.resource_mut::<Naming>().open(Target::Town(2), "Ashby");
        let ok = world.query_filtered::<Entity, With<NamingOk>>().single(world).unwrap();
        world.entity_mut(ok).insert(Interaction::Pressed);
        app.update();
        assert_eq!(app.world().resource::<Outgoing>().0, Some(Edit::RenameTown { town: 2, name: "Ashby".into() }));
        assert!(!app.world().resource::<Naming>().typing());
        // and nothing is put in for a name left empty
        let mut naming = Naming::default();
        let mut out = Outgoing::default();
        naming.open(Target::Ordered, "  ");
        put_in(&mut naming, &mut out);
        assert!(out.0.is_none() && naming.target.is_none());
    }
}
