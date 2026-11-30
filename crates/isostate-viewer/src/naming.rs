//! NAMES (Lexi's notes 22 and 25, on her branch `contrib/lexi`): a town or a
//! family given another name, and the town ordered by hand given its name
//! before it is founded.
//!
//! A name is the simulation's (`State::town_name`, a family's `surname`), so a
//! new one is an edit by hand like any other (`Edit::RenameTown`,
//! `Edit::RenameFamily`, `Edit::NameOrderedTown`): carried out at once, kept
//! in the save with the game's orders, listed on the Hand tab and taken back
//! as any edit is. News written before it keeps the name the town had then.
//!
//! The way in: a click on a town's name at the top of its note, which is then
//! typed in its place, as a number on the start page is (Lexi 68; until 30
//! November 2026 a Rename button beside Close opened the card below);
//! a click on a family's name at the head of the Family panel or of a great
//! family's opened row, typed in its place in the same way (Lexi 84; until 30
//! November 2026 a Rename button opened the card);
//! and, after the Town tool's order is taken, the card opens by itself to name
//! the town to be (Escape lets the island name it). The card stands under the
//! clock with the name as typed; Enter puts it in, Escape lets it go. While it
//! is open the keyboard is the card's: nothing else in the game sees a key.
//!
//! What the viewer shows follows the simulation: the game's thread sends the
//! names with every answer (`Standing::town_names`, `surnames`), and they are
//! written into the run's list of towns and the families' rows here
//! (`take_names`), once nothing else holds the run.

// see the note at the top of ui.rs
#![allow(deprecated)]

use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;
use isostate_core::edits::Edit;

use crate::family::FamilyView;
use crate::game::Game;
use crate::live::{Cmd, Live};
use crate::ui::{card, text, UiState, INK, MUTED};
use crate::{Data, Timeline, Toasts, UiFont};

/// What is being named.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Town(usize),
    Family(usize),
    /// the town ordered by hand this year, to be founded at the year's end
    Ordered,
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
}

impl Naming {
    /// Open the card to name `target`, beginning from `from`.
    pub fn open(&mut self, target: Target, from: &str) {
        self.target = Some(target);
        self.typed = from.to_string();
        self.inline = false;
        self.version += 1;
    }

    /// Open a name for typing in place: a town's in its note's title, a family's in its title in
    /// the Family panel.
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

/// The title of the note on what was clicked (main.rs): a town's name there is typed in place.
#[derive(Component)]
pub struct RenameTitle;

/// A family's name as a title in the Family panel (family.rs): a click types a new one in its
/// place, as a town's is (Lexi 84).
#[derive(Component)]
pub struct FamilyTitle(pub usize);

pub fn plugin(app: &mut App) {
    app.init_resource::<Naming>().init_resource::<Outgoing>()
        .add_systems(PostStartup, spawn_card)
        .add_systems(PreUpdate, keys.after(bevy::input::InputSystems).after(crate::tips::escape).before(crate::ui::esc_card).before(crate::note::keys))
        .add_systems(Update, (open_from_buttons, draw, title_in_place, family_titles, answered, take_names).chain().after(crate::game::pump));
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
    for k in pressed {
        match k {
            Key::Character(c) => {
                for ch in c.chars().filter(|ch| ch.is_alphabetic() || matches!(ch, ' ' | '-' | '\'' | '.')) {
                    if naming.typed.chars().count() < isostate_core::edits::NAME_LONGEST {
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
                let name = naming.typed.trim().to_string();
                if let Some(target) = naming.target.take() {
                    if !name.is_empty() {
                        out.0 = Some(match target {
                            Target::Town(town) => Edit::RenameTown { town, name },
                            Target::Family(family) => Edit::RenameFamily { family, name },
                            Target::Ordered => Edit::NameOrderedTown { name },
                        });
                    }
                }
                naming.version += 1;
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

/// A name put in, to be sent to the game's thread.
#[derive(Resource, Default)]
pub struct Outgoing(Option<Edit>);

/// A click on a town's or a family's name opens it for typing in its place.
#[allow(clippy::too_many_arguments)]
fn open_from_buttons(
    town: Query<&Interaction, (Changed<Interaction>, With<RenameTitle>)>,
    family: Query<(&Interaction, &FamilyTitle), Changed<Interaction>>,
    picked: Res<crate::Picked>,
    ui: Res<UiState>,
    data: Res<Data>,
    live: Option<Res<Live>>,
    tl: Res<Timeline>,
    mut naming: ResMut<Naming>,
) {
    let present = live.is_some() && (tl.t.floor() as usize) >= data.latest();
    // a click on a town's name in its note, in a game at the present
    if town.iter().any(|i| *i == Interaction::Pressed) && present && naming.target.is_none() {
        // (begun empty, as a number typed on the start page is: Enter with nothing typed leaves the name)
        if let Some(crate::Pick::Town(t)) = picked.what {
            naming.open_inline(Target::Town(t), "");
        }
    }
    // and on a family's name in the Family panel
    for (i, f) in &family {
        if *i == Interaction::Pressed && present && naming.target.is_none() {
            naming.open_inline(Target::Family(f.0), "");
        }
    }
    // a name typed in place is let go when what it stands in goes: another thing picked for a
    // town's, another panel for a family's
    let gone = match naming.target.filter(|_| naming.inline) {
        Some(Target::Town(t)) => picked.what != Some(crate::Pick::Town(t)),
        Some(Target::Family(_)) => ui.tab != Some(crate::ui::Tab::Family),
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
    fam: Option<Res<FamilyView>>,
    mut root: Query<&mut Visibility, With<NamingCard>>,
    mut title: Query<&mut Text, (With<NamingTitle>, Without<NamingField>, Without<NamingFoot>)>,
    mut field: Query<&mut Text, (With<NamingField>, Without<NamingTitle>, Without<NamingFoot>)>,
    mut foot: Query<&mut Text, (With<NamingFoot>, Without<NamingTitle>, Without<NamingField>)>,
    mut drawn: Local<u64>,
) {
    if *drawn == naming.version && naming.version > 0 {
        return;
    }
    *drawn = naming.version;
    for mut v in &mut root {
        *v = if naming.target.is_some() && !naming.inline { Visibility::Inherited } else { Visibility::Hidden };
    }
    let Some(target) = naming.target else { return };
    let (head, said) = match target {
        Target::Town(t) => (format!("Rename {}", data.r.header.towns.get(t).map_or("the town", |x| x.name.as_str())), "Enter gives it the name; Escape leaves it as it is."),
        Target::Family(f) => (
            format!("Rename the {} family", fam.as_ref().and_then(|v| v.families.iter().find(|r| r.rep.index == f)).map_or("", |r| r.rep.surname.as_str())),
            "Enter gives them the name; Escape leaves it as it is.",
        ),
        Target::Ordered => ("Name the new town".to_string(), "Enter gives it the name; Escape lets the island name it."),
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

/// Each family's name in the Family panel: as typed, with a mark where the next letter goes,
/// while it is typed there, and else as it now stands; in the hand's ink under the pointer.
fn family_titles(naming: Res<Naming>, fam: Option<Res<FamilyView>>, live: Option<Res<Live>>, mut titles: Query<(&mut Text, &mut TextColor, Option<&Interaction>, &FamilyTitle)>) {
    for (mut text, mut ink, hover, f) in &mut titles {
        let typing = naming.inline && naming.target == Some(Target::Family(f.0));
        let surname = if typing { format!("{}|", naming.typed) } else { fam.as_ref().and_then(|v| v.families.iter().find(|r| r.rep.index == f.0)).map_or(String::new(), |r| r.rep.surname.clone()) };
        let want = format!("The {surname} family");
        if text.0 != want {
            text.0 = want;
        }
        let colour = if typing || (live.is_some() && hover.is_some_and(|h| *h != Interaction::None)) { crate::sandbox::HAND_INK } else { INK };
        if ink.0 != colour {
            ink.0 = colour;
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
/// towns and the families' rows: at once if nothing else holds the run, or
/// on a later frame.
fn take_names(live: Option<Res<Live>>, mut data: ResMut<Data>, fam: Option<ResMut<FamilyView>>, mut ui: ResMut<UiState>) {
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
    if let Some(mut fam) = fam {
        let surnames = &live.standing.surnames;
        let mut changed = false;
        for row in fam.families.iter_mut() {
            if let Some(n) = surnames.get(row.rep.index) {
                if row.rep.surname != *n {
                    row.rep.surname = n.clone();
                    changed = true;
                }
            }
        }
        if changed {
            ui.dirty += 1;
        }
    }
}
