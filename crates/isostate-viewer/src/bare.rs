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
//! For play, the same while a key is held (Lexi, 11 December 2026: "Give me a key to make all
//! windows in-game disappear while it's held (and reappear once it's let go) to make it easier to
//! look at the world"). Tab held, nothing of the interface is drawn, and the pointer goes through
//! where it stood to the land under it: a drag moves the view, the wheel comes closer, a click asks
//! about what is under it, and no button, row or label unseen takes them. Let go, it is all back as
//! it was, panels, notes and cards. Not while a note or a name is being typed, whose keys they are.
//!
//! How: each frame the render world is given a view of the interface for every camera
//! (`bevy::ui_render::extract_ui_camera_view`), and the interface's pass draws into that view. Bare,
//! that view is taken from each camera again as soon as it is given, so the pass has nothing to
//! draw into and is skipped; what the interface would cost to draw is all that is saved. Held, as
//! well, what the pointer is over is put back to nothing as soon as the interface has worked it out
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

/// The key that, held, leaves the interface out.
pub const KEY: KeyCode = KeyCode::Tab;

/// The key is held: the interface is left undrawn and the pointer goes through it.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Held(pub bool);

/// Bare from the start or not; the script can change it. And the key that leaves it out while held.
pub fn add(app: &mut App, on: bool) {
    app.insert_resource(Bare(on)).init_resource::<Held>();
    app.add_systems(PreUpdate, (held.after(bevy::input::InputSystems), let_through.after(bevy::ui::UiSystems::Focus)).chain());
    if let Some(render) = app.get_sub_app_mut(RenderApp) {
        render.add_systems(ExtractSchedule, undrawn.after(RenderUiSystems::ExtractCameraViews));
    }
}

/// Whether the key is held, and the keyboard not a note's or a name's.
fn held(
    keys: Res<ButtonInput<KeyCode>>,
    note: Option<Res<crate::note::NoteLine>>,
    naming: Option<Res<crate::naming::Naming>>,
    focus: Option<Res<InputFocus>>,
    mut held: ResMut<Held>,
) {
    held.set_if_neq(Held(keys.pressed(KEY) && !typing(note, naming, focus)));
}

/// Whether the keyboard is a note's or a name's, being typed, or a text box's.
pub fn typing(note: Option<Res<crate::note::NoteLine>>, naming: Option<Res<crate::naming::Naming>>, focus: Option<Res<InputFocus>>) -> bool {
    note.is_some_and(|n| n.open()) || naming.is_some_and(|n| n.typing()) || focus.is_some_and(|f| f.get().is_some())
}

/// Held, the pointer is over nothing of the interface: no button is pressed or lit, no row, no
/// label, wherever it is.
fn let_through(held: Res<Held>, mut nodes: Query<&mut Interaction>, mut over: Query<&mut RelativeCursorPosition>) {
    if !held.0 {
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

/// Bare or held, every camera's view of the interface is taken away again as soon as it is given.
fn undrawn(bare: Extract<Option<Res<Bare>>>, held: Extract<Option<Res<Held>>>, cameras: Extract<Query<&RenderEntity, With<Camera>>>, mut commands: Commands) {
    if !bare.as_deref().is_some_and(|b| b.0) && !held.as_deref().is_some_and(|h| h.0) {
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

    /// A frame's two steps: whether the key is held, then the pointer let through.
    fn frame(w: &mut World) {
        w.run_system_once(held).unwrap();
        w.run_system_once(let_through).unwrap();
    }

    fn world() -> (World, Entity) {
        let mut w = World::new();
        w.init_resource::<ButtonInput<KeyCode>>();
        w.init_resource::<Held>();
        // a button under the pointer, pressed
        let button = w.spawn((Interaction::Pressed, RelativeCursorPosition { cursor_over: true, normalized: Some(Vec2::ZERO) })).id();
        (w, button)
    }

    #[test]
    fn the_key_held_leaves_the_interface_out_and_let_go_it_is_back() {
        let (mut w, button) = world();
        frame(&mut w);
        assert_eq!(*w.resource::<Held>(), Held(false));
        assert_eq!(*w.get::<Interaction>(button).unwrap(), Interaction::Pressed, "not held, the button has the pointer");
        // held: undrawn, and the pointer over nothing of it
        w.resource_mut::<ButtonInput<KeyCode>>().press(KEY);
        frame(&mut w);
        assert_eq!(*w.resource::<Held>(), Held(true));
        assert_eq!(*w.get::<Interaction>(button).unwrap(), Interaction::None);
        assert!(!w.get::<RelativeCursorPosition>(button).unwrap().cursor_over);
        // let go: drawn, and the interface works the pointer out again as it always does
        w.resource_mut::<ButtonInput<KeyCode>>().release(KEY);
        frame(&mut w);
        assert_eq!(*w.resource::<Held>(), Held(false));
        *w.get_mut::<Interaction>(button).unwrap() = Interaction::Hovered;
        frame(&mut w);
        assert_eq!(*w.get::<Interaction>(button).unwrap(), Interaction::Hovered);
    }

    #[test]
    fn while_a_note_or_a_name_is_typed_the_key_is_theirs() {
        let (mut w, button) = world();
        w.resource_mut::<ButtonInput<KeyCode>>().press(KEY);
        // a text box has the keyboard (the note's)
        w.insert_resource(InputFocus::from_entity(button));
        frame(&mut w);
        assert_eq!(*w.resource::<Held>(), Held(false));
        assert_eq!(*w.get::<Interaction>(button).unwrap(), Interaction::Pressed);
        w.resource_mut::<InputFocus>().clear();
        frame(&mut w);
        assert_eq!(*w.resource::<Held>(), Held(true));
        // a name being typed
        let mut naming = crate::naming::Naming::default();
        naming.open(crate::naming::Target::Town(0), "Dunheath");
        w.insert_resource(naming);
        frame(&mut w);
        assert_eq!(*w.resource::<Held>(), Held(false));
    }
}
