//! The kit's search field (docs/designs/screens.md, section 1): a box that
//! takes the keyboard when it is clicked, shows what is typed, and leaves
//! what to do with the words to whoever drew it. The map's column is the
//! first to have one: a search over the measures (overlay.rs).
//!
//! One field has the keyboard at a time. While it has it, every key goes to
//! it and no other part of the game sees one (as the naming card's does,
//! naming.rs). Escape empties it and lets the keyboard go; Enter lets it go
//! and keeps the words, for whoever reads them to take the first answer.
//! The goods list has one too (goods_list.rs), which finds a good among the
//! run's by its name or its group's.

// see the note at the top of ui.rs
#![allow(deprecated)]

use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;
use bevy::ui::FocusPolicy;

use crate::ui::{text, INK, MUTED};

/// Which field: each that is drawn has its own number.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub struct Field(pub u8);

/// The words in a field, drawn inside it.
#[derive(Component, Clone, Copy)]
pub struct Words(pub u8);

/// The field the map's column draws.
pub const MAP: u8 = 1;
/// The field the map's column names a stack in, to keep it.
pub const NAME: u8 = 2;
/// The field over the goods list, which finds a good among the run's (goods_list.rs).
pub const GOODS: u8 = 3;

/// The longest a search may be.
const LONGEST: usize = 40;

/// The fields' words and which has the keyboard.
#[derive(Resource, Default, Debug)]
pub struct Search {
    /// the field that has the keyboard
    pub focus: Option<u8>,
    /// the words typed in each field that has any
    pub words: Vec<(u8, String)>,
    /// raised whenever the words or the focus change
    pub version: u64,
    /// raised when Enter was pressed in a field: the first answer is wanted
    pub enter: Option<u8>,
}

impl Search {
    pub fn of(&self, f: u8) -> &str {
        self.words.iter().find(|w| w.0 == f).map_or("", |w| w.1.as_str())
    }

    pub fn set(&mut self, f: u8, s: &str) {
        match self.words.iter_mut().find(|w| w.0 == f) {
            Some(w) => w.1 = s.to_string(),
            None => self.words.push((f, s.to_string())),
        }
        self.version += 1;
    }

    /// The field emptied and the keyboard let go.
    pub fn clear(&mut self, f: u8) {
        self.words.retain(|w| w.0 != f);
        if self.focus == Some(f) {
            self.focus = None;
        }
        self.version += 1;
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Search>()
        .add_systems(PreUpdate, keys.after(bevy::input::InputSystems).after(crate::tips::escape).before(crate::ui::esc_card).before(crate::note::keys))
        .add_systems(Update, (clicks, draw).chain());
}

/// A field: its box, its words or what to type in grey where none are typed,
/// and a small cross that empties it.
pub fn field(p: &mut bevy::ecs::hierarchy::ChildSpawnerCommands, f: &Handle<Font>, id: u8, width: f32, hint: &str, s: &Search) {
    let typed = s.of(id);
    let focused = s.focus == Some(id);
    p.spawn((
        Node {
            width: Val::Px(width),
            align_items: AlignItems::Center,
            padding: UiRect::axes(Val::Px(8.0), Val::Px(3.0)),
            border: UiRect::all(Val::Px(1.5)),
            border_radius: BorderRadius::all(Val::Px(8.0)),
            ..default()
        },
        BorderColor::all(if focused { INK } else { MUTED.with_alpha(0.5) }),
        BackgroundColor(Color::WHITE.with_alpha(if focused { 1.0 } else { 0.6 })),
        Interaction::default(),
        FocusPolicy::Block,
        Field(id),
    ))
    .with_children(|b| {
        let (words, ink) = match (typed.is_empty(), focused) {
            (true, false) => (hint.to_string(), MUTED),
            (_, true) => (format!("{typed}|"), INK),
            (false, false) => (typed.to_string(), INK),
        };
        b.spawn((text(f, &words, 13.0, ink), TextLayout::default().with_no_wrap(), Node { flex_grow: 1.0, overflow: Overflow::clip_x(), ..default() }, Words(id)));
    });
}

/// A click on a field gives it the keyboard; a click anywhere else lets it go.
fn clicks(q: Query<(&Interaction, &Field), Changed<Interaction>>, buttons: Res<ButtonInput<MouseButton>>, all: Query<&Interaction, With<Field>>, mut s: ResMut<Search>) {
    for (i, f) in &q {
        if *i == Interaction::Pressed && s.focus != Some(f.0) {
            s.focus = Some(f.0);
            s.version += 1;
        }
    }
    if buttons.just_pressed(MouseButton::Left) && s.focus.is_some() && all.iter().all(|i| *i == Interaction::None) {
        s.focus = None;
        s.version += 1;
    }
}

/// The words as typed, in the field that has the keyboard.
fn draw(s: Res<Search>, mut q: Query<(&Words, &mut Text)>) {
    if !s.is_changed() {
        return;
    }
    for (w, mut t) in &mut q {
        if s.focus == Some(w.0) {
            let want = format!("{}|", s.of(w.0));
            if t.0 != want {
                t.0 = want;
            }
        }
    }
}

/// The keyboard, while a field has it: letters, figures, spaces and a few
/// marks; Backspace; Enter and Escape. Every key is then hidden from the rest
/// of the game for the frame.
fn keys(mut typed: MessageReader<KeyboardInput>, mut keys: ResMut<ButtonInput<KeyCode>>, mut s: ResMut<Search>) {
    let pressed: Vec<Key> = typed.read().filter(|k| k.state.is_pressed()).map(|k| k.logical_key.clone()).collect();
    let Some(f) = s.focus else { return };
    let mut now = s.of(f).to_string();
    for k in pressed {
        match k {
            Key::Character(c) => {
                for ch in c.chars().filter(|ch| ch.is_alphanumeric() || " -'.,&".contains(*ch)) {
                    if now.chars().count() < LONGEST {
                        now.push(ch);
                    }
                }
            }
            Key::Space if now.chars().count() < LONGEST => now.push(' '),
            Key::Backspace => {
                now.pop();
            }
            Key::Enter => {
                s.focus = None;
                s.enter = Some(f);
                s.version += 1;
            }
            Key::Escape => {
                s.clear(f);
                keys.reset_all();
                return;
            }
            _ => {}
        }
    }
    if now != s.of(f) {
        s.set(f, &now);
    }
    keys.reset_all();
}

/// Whether every word of `query` is found at the start of a word of `text`,
/// whatever its case: "pri co" finds "Price of coal".
pub fn matches(query: &str, text: &str) -> bool {
    let words: Vec<String> = text.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(|w| w.to_lowercase()).collect();
    let q: Vec<String> = query.split_whitespace().map(|w| w.to_lowercase()).collect();
    !q.is_empty() && q.iter().all(|w| words.iter().any(|t| t.starts_with(w.as_str())))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_word_typed_begins_a_word_of_the_text() {
        assert!(matches("pri co", "Price of coal"));
        assert!(matches("COAL", "Price of coal"));
        assert!(!matches("oal", "Price of coal"));
        assert!(!matches("", "Price of coal"));
        assert!(matches("work land", "Workers on the land"));
    }
}
