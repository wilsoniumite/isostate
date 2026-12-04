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
//! How: each frame the render world is given a view of the interface for every camera
//! (`bevy::ui_render::extract_ui_camera_view`), and the interface's pass draws into that view. Bare,
//! that view is taken from each camera again as soon as it is given, so the pass has nothing to
//! draw into and is skipped; what the interface would cost to draw is all that is saved.

use bevy::prelude::*;
use bevy::render::sync_world::RenderEntity;
use bevy::render::{Extract, ExtractSchedule, RenderApp};
use bevy::ui_render::{RenderUiSystems, UiCameraView};

/// Whether the interface is left undrawn.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Bare(pub bool);

/// Bare from the start or not; the script can change it.
pub fn add(app: &mut App, on: bool) {
    app.insert_resource(Bare(on));
    if let Some(render) = app.get_sub_app_mut(RenderApp) {
        render.add_systems(ExtractSchedule, undrawn.after(RenderUiSystems::ExtractCameraViews));
    }
}

/// Bare, every camera's view of the interface is taken away again as soon as it is given.
fn undrawn(bare: Extract<Option<Res<Bare>>>, cameras: Extract<Query<&RenderEntity, With<Camera>>>, mut commands: Commands) {
    if !bare.as_deref().is_some_and(|b| b.0) {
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
