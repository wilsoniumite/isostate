//! The island with no interface drawn: no bars, panels, cards, labels or buttons over it, only the
//! map (Lexi, 4 December 2026: "Give yourself the option to launch the map without any windows open
//! so you can take pictures more easily").
//!
//! `--bare` starts a run so, and the script's `bare:on` and `bare:off` turn it on and off within
//! one, so a picture of a card and one of the land alone come from the same run. The interface is
//! still there, laid out and working, and only not drawn: a script's `click:`, `tab:`, `decide:`
//! and the rest press it as they do when it shows, and a map view still colours the ground. In a
//! window it still answers to the pointer where it would stand, unseen, so it is for pictures more
//! than for play.
//!
//! For play, the same at a key (Lexi, 11 December 2026: "Give me a key to make all windows in-game
//! disappear while it's held (and reappear once it's let go) to make it easier to look at the
//! world"; and, 13 December 2026: "Currently Tab removes the windows temporarily, how about it being
//! a toggle instead?"). Tab pressed, nothing of the interface is drawn, and the pointer goes through
//! where it stood to the land under it: a drag moves the view, the wheel comes closer, a click asks
//! about what is under it, and no button, row or label unseen takes them. Tab pressed again, it is
//! all back as it was, panels, notes and cards; so it is at Escape, which does nothing else then
//! (what it would close is out of sight), and when a card opens over the game, a decision that stops
//! the clock, which would otherwise wait unseen. Not while a note or a name is being typed, whose
//! keys they are: the interface is back for it.
//!
//! How: each frame the render world is given a view of the interface for every camera
//! (`bevy::ui_render::extract_ui_camera_view`), and the interface's pass draws into that view. Bare,
//! that view is taken from each camera again as soon as it is given, so the pass has nothing to
//! draw into and is skipped; what the interface would cost to draw is all that is saved. Out of
//! sight, as well, what the pointer is over is put back to nothing as soon as the interface has worked it out
//! (`bevy::ui::UiSystems::Focus`), before anything reads it, as bevy does for a hidden node.
//! (Interaction is deprecated in Bevy 0.20; see the note at the top of ui.rs.)
#![allow(deprecated)]

use bevy::input_focus::InputFocus;
use bevy::prelude::*;
use bevy::render::sync_world::RenderEntity;
use bevy::render::{Extract, ExtractSchedule, RenderApp};
use bevy::ui::RelativeCursorPosition;
use bevy::ui_render::{RenderUiSystems, UiCameraView};

/// Whether the interface is left undrawn.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Bare(pub bool);

/// The key that leaves the interface out, and pressed again brings it back.
pub const KEY: KeyCode = KeyCode::Tab;

/// Put out of sight by the key: the interface is left undrawn and the pointer goes through it.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Hidden(pub bool);

/// Bare from the start or not; the script can change it. And the key that leaves it out.
pub fn add(app: &mut App, on: bool) {
    app.insert_resource(Bare(on)).init_resource::<Hidden>();
    // (before every other that spends Escape: those run after `tips::escape`)
    app.add_systems(PreUpdate, (toggle.after(bevy::input::InputSystems).before(crate::tips::escape), let_through.after(bevy::ui::UiSystems::Focus)).chain());
    if let Some(render) = app.get_sub_app_mut(RenderApp) {
        render.add_systems(ExtractSchedule, undrawn.after(RenderUiSystems::ExtractCameraViews));
    }
}

/// The key pressed puts the interface out of sight, or back; Escape brings it back and is spent on
/// that alone; a card that opens brings it back; and a note or a name being typed keeps it, the
/// keyboard being theirs. (A script's keys are pressed before it, `script::run`.)
pub fn toggle(
    mut keys: ResMut<ButtonInput<KeyCode>>,
    note: Option<Res<crate::note::NoteLine>>,
    naming: Option<Res<crate::naming::Naming>>,
    focus: Option<Res<InputFocus>>,
    cards: Option<Res<crate::game::CardOpen>>,
    mut card_was: Local<bool>,
    mut hidden: ResMut<Hidden>,
) {
    let typing = typing(note, naming, focus);
    let card = cards.is_some_and(|c| c.0);
    let card_opened = card && !*card_was;
    *card_was = card;
    let next = if typing || card_opened {
        false
    } else if keys.just_pressed(KEY) {
        !hidden.0
    } else if hidden.0 && keys.clear_just_pressed(KeyCode::Escape) {
        false
    } else {
        hidden.0
    };
    hidden.set_if_neq(Hidden(next));
}

/// Whether the keyboard is a note's or a name's, being typed, or a text box's.
pub fn typing(note: Option<Res<crate::note::NoteLine>>, naming: Option<Res<crate::naming::Naming>>, focus: Option<Res<InputFocus>>) -> bool {
    note.is_some_and(|n| n.open()) || naming.is_some_and(|n| n.typing()) || focus.is_some_and(|f| f.get().is_some())
}

/// Hidden, the pointer is over nothing of the interface: no button is pressed or lit, no row, no
/// label, wherever it is.
fn let_through(hidden: Res<Hidden>, mut nodes: Query<&mut Interaction>, mut over: Query<&mut RelativeCursorPosition>) {
    if !hidden.0 {
        return;
    }
    for mut i in &mut nodes {
        i.set_if_neq(Interaction::None);
    }
    for mut r in &mut over {
        if r.cursor_over {
            r.cursor_over = false;
        }
    }
}

/// Bare or hidden, every camera's view of the interface is taken away again as soon as it is given.
fn undrawn(bare: Extract<Option<Res<Bare>>>, hidden: Extract<Option<Res<Hidden>>>, cameras: Extract<Query<&RenderEntity, With<Camera>>>, mut commands: Commands) {
    if !bare.as_deref().is_some_and(|b| b.0) && !hidden.as_deref().is_some_and(|h| h.0) {
        return;
    }
    for r in &cameras {
        if let Ok(mut e) = commands.get_entity(r.id()) {
            e.remove::<UiCameraView>();
        }
    }
}

/// The words of the script's step: `on` or `off`.
pub fn word(arg: &str) -> Option<bool> {
    match arg.trim().to_ascii_lowercase().as_str() {
        "on" => Some(true),
        "off" => Some(false),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;

    /// A frame's two steps: whether the key put the interface out of sight, then the pointer let
    /// through; and the keys' presses of the frame over. (The two systems' own state is kept from
    /// one frame to the next only within a run of one, so a test that opens a card runs `toggle`
    /// in a schedule of its own: `card_frame`.)
    fn frame(w: &mut World) {
        w.run_system_once(toggle).unwrap();
        w.run_system_once(let_through).unwrap();
        w.resource_mut::<ButtonInput<KeyCode>>().clear();
    }

    fn hidden(w: &World) -> bool {
        w.resource::<Hidden>().0
    }

    /// A key pressed afresh this frame, let go first if it was down.
    fn press(w: &mut World, k: KeyCode) {
        let mut keys = w.resource_mut::<ButtonInput<KeyCode>>();
        keys.release(k);
        keys.press(k);
    }

    fn world() -> (World, Entity) {
        let mut w = World::new();
        w.init_resource::<ButtonInput<KeyCode>>();
        w.init_resource::<Hidden>();
        // a button under the pointer, pressed
        let button = w.spawn((Interaction::Pressed, RelativeCursorPosition { cursor_over: true, normalized: Some(Vec2::ZERO) })).id();
        (w, button)
    }

    #[test]
    fn tab_puts_the_interface_out_of_sight_until_it_is_pressed_again() {
        let (mut w, button) = world();
        frame(&mut w);
        assert!(!hidden(&w));
        assert_eq!(*w.get::<Interaction>(button).unwrap(), Interaction::Pressed, "shown, the button has the pointer");
        // pressed: undrawn, and the pointer over nothing of it
        press(&mut w, KEY);
        frame(&mut w);
        assert!(hidden(&w));
        assert_eq!(*w.get::<Interaction>(button).unwrap(), Interaction::None);
        assert!(!w.get::<RelativeCursorPosition>(button).unwrap().cursor_over);
        // kept down, and let go: still out of sight (Lexi, 13 December 2026: a toggle)
        frame(&mut w);
        w.resource_mut::<ButtonInput<KeyCode>>().release(KEY);
        frame(&mut w);
        assert!(hidden(&w));
        // pressed again: drawn, and the interface works the pointer out again as it always does
        press(&mut w, KEY);
        frame(&mut w);
        assert!(!hidden(&w));
        *w.get_mut::<Interaction>(button).unwrap() = Interaction::Hovered;
        frame(&mut w);
        assert_eq!(*w.get::<Interaction>(button).unwrap(), Interaction::Hovered);
    }

    #[test]
    fn escape_brings_the_interface_back_and_does_nothing_else() {
        let (mut w, _) = world();
        // shown, Escape is the game's (a note put away, the help card)
        press(&mut w, KeyCode::Escape);
        w.run_system_once(toggle).unwrap();
        assert!(!hidden(&w));
        assert!(w.resource::<ButtonInput<KeyCode>>().just_pressed(KeyCode::Escape));
        w.resource_mut::<ButtonInput<KeyCode>>().reset_all();
        // out of sight, Escape brings it back and is spent, so nothing unseen is closed or opened
        press(&mut w, KEY);
        frame(&mut w);
        press(&mut w, KeyCode::Escape);
        w.run_system_once(toggle).unwrap();
        assert!(!hidden(&w));
        assert!(!w.resource::<ButtonInput<KeyCode>>().just_pressed(KeyCode::Escape));
    }

    #[test]
    fn a_card_that_opens_brings_the_interface_back() {
        let (mut w, _) = world();
        w.insert_resource(crate::game::CardOpen(false));
        let mut s = Schedule::default();
        s.add_systems(toggle);
        let mut card_frame = |w: &mut World| {
            s.run(w);
            w.resource_mut::<ButtonInput<KeyCode>>().clear();
        };
        press(&mut w, KEY);
        card_frame(&mut w);
        assert!(hidden(&w));
        // a decision that stops the clock comes up: shown, so it does not wait unseen
        w.resource_mut::<crate::game::CardOpen>().0 = true;
        card_frame(&mut w);
        assert!(!hidden(&w));
        // put out of sight again over the open card, to look at the land behind it: it stays so
        press(&mut w, KEY);
        card_frame(&mut w);
        card_frame(&mut w);
        assert!(hidden(&w));
    }

    #[test]
    fn while_a_note_or_a_name_is_typed_the_key_is_theirs() {
        let (mut w, button) = world();
        press(&mut w, KEY);
        // a text box has the keyboard (the note's)
        w.insert_resource(InputFocus::from_entity(button));
        frame(&mut w);
        assert!(!hidden(&w));
        assert_eq!(*w.get::<Interaction>(button).unwrap(), Interaction::Pressed);
        w.resource_mut::<InputFocus>().clear();
        press(&mut w, KEY);
        frame(&mut w);
        assert!(hidden(&w));
        // a name being typed brings it back for the card it is typed in
        let mut naming = crate::naming::Naming::default();
        naming.open(crate::naming::Target::Town(0), "Dunheath");
        w.insert_resource(naming);
        frame(&mut w);
        assert!(!hidden(&w));
    }
}
