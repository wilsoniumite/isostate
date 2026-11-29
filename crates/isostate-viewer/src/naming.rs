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
//! The way in: **Rename** at the top of a town's note, beside Close; **Rename**
//! on a family's row under The Great Families and on the player's own family;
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
}

impl Naming {
    /// Open the card to name `target`, beginning from `from`.
    pub fn open(&mut self, target: Target, from: &str) {
        self.target = Some(target);
        self.typed = from.to_string();
        self.version += 1;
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

/// Rename at the top of a town's note (main.rs puts it beside Close): its holder, shown while a
/// town is picked, and its chip.
#[derive(Component)]
pub struct RenameTown;
#[derive(Component)]
pub struct RenameTownChip;

/// Rename on a family's row (family.rs).
#[derive(Component)]
pub struct RenameFamily(pub usize);

pub fn plugin(app: &mut App) {
    app.init_resource::<Naming>().init_resource::<Outgoing>()
        .add_systems(PostStartup, spawn_card)
        .add_systems(PreUpdate, keys.after(bevy::input::InputSystems).after(crate::tips::escape).before(crate::ui::esc_card).before(crate::note::keys))
        .add_systems(Update, (open_from_buttons, rename_shown, draw, answered, take_names).chain().after(crate::game::pump));
}

fn spawn_card(mut commands: Commands, font: Res<UiFont>) {
    let f = &font.0;
    commands
        .spawn((Node { position_type: PositionType::Absolute, top: Val::Px(150.0), left: Val::Px(0.0), right: Val::Px(0.0), justify_content: JustifyContent::Center, ..default() }, Visibility::Hidden, NamingCard, GlobalZIndex(40)))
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

/// The Rename buttons.
fn open_from_buttons(
    town: Query<&Interaction, (Changed<Interaction>, With<RenameTownChip>)>,
    family: Query<(&Interaction, &RenameFamily), Changed<Interaction>>,
    picked: Res<crate::Picked>,
    data: Res<Data>,
    fam: Option<Res<FamilyView>>,
    mut naming: ResMut<Naming>,
) {
    if town.iter().any(|i| *i == Interaction::Pressed) {
        if let Some(crate::Pick::Town(t)) = picked.what {
            let name = data.r.header.towns.get(t).map_or(String::new(), |x| x.name.clone());
            naming.open(Target::Town(t), &name);
        }
    }
    for (i, f) in &family {
        if *i == Interaction::Pressed {
            let name = fam.as_ref().and_then(|v| v.families.iter().find(|r| r.rep.index == f.0)).map_or(String::new(), |r| r.rep.surname.clone());
            naming.open(Target::Family(f.0), &name);
        }
    }
}

/// Rename at the top of a town's note: shown while a town is picked in a live game at the present.
fn rename_shown(picked: Res<crate::Picked>, live: Option<Res<Live>>, tl: Res<Timeline>, data: Res<Data>, mut q: Query<&mut Node, With<RenameTown>>) {
    let show = live.is_some() && matches!(picked.what, Some(crate::Pick::Town(_))) && (tl.t.floor() as usize) >= data.latest();
    for mut n in &mut q {
        let want = if show { Display::Flex } else { Display::None };
        if n.display != want {
            n.display = want;
        }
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
        *v = if naming.target.is_some() { Visibility::Inherited } else { Visibility::Hidden };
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
