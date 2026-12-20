//! The swipe (docs/designs/map-views.md, piece 9): a line across the map with another year's
//! Colour row on its left and the clock's year on its right, on one scale (`overlay::paint`
//! lays both years' tints into the overlay's texture; the ground's shader, terrain.wesl, reads
//! the compared year's left of `PatchworkParams::swipe`). The line is dragged; above it, the two
//! years. Turned on by the legend's Compare chips, with the year held or thirty years back.

#![allow(deprecated)]

use bevy::prelude::*;
use bevy::ui::FocusPolicy;
use bevy::window::PrimaryWindow;

use crate::overlay::{MapOverlay, Row};
use crate::ui::{self, text, INK};
use crate::{Data, SeasonMats, Timeline, UiFont};

/// The line, its grip and the years' labels.
#[derive(Component)]
struct Bar;
#[derive(Component)]
struct Grip;
#[derive(Component)]
struct Years;

/// How wide the grip is to the hand, in logical pixels, and the line drawn in it.
const GRIP_W: f32 = 18.0;
const LINE_W: f32 = 3.0;

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, spawn).add_systems(Update, (drag, place).chain().after(crate::overlay::paint));
}

fn spawn(mut commands: Commands) {
    commands
        .spawn((
            Node { position_type: PositionType::Absolute, width: Val::Px(GRIP_W), justify_content: JustifyContent::Center, ..default() },
            Interaction::default(),
            FocusPolicy::Block,
            GlobalZIndex(6),
            Visibility::Hidden,
            Bar,
            Grip,
        ))
        .with_children(|p| {
            // the line: dark, with a light edge so it reads over a dark wash and a light one
            p.spawn((Node { width: Val::Px(LINE_W), height: Val::Percent(100.0), border: UiRect::horizontal(Val::Px(0.5)), ..default() }, BackgroundColor(INK), BorderColor::all(ui::PAPER.with_alpha(0.9))));
        });
    commands.spawn((
        Node { position_type: PositionType::Absolute, padding: UiRect::axes(Val::Px(8.0), Val::Px(3.0)), border_radius: BorderRadius::all(Val::Px(9.0)), column_gap: Val::Px(14.0), ..default() },
        BackgroundColor(ui::PAPER),
        GlobalZIndex(6),
        Visibility::Hidden,
        Bar,
        Years,
    ));
}

/// The year compared, where the swipe shows: a Colour row by a number, with no change shown.
pub fn compared(ov: &MapOverlay, r: &crate::replay::Replay, k: usize) -> Option<usize> {
    let m = ov.stack.get(Row::Colour)?;
    (m.scaled() && ov.trend.is_none()).then_some(())?;
    ov.compare.filter(|&j| j != k && j < r.filled.min(r.ny))
}

/// The grip taken and moved: the line follows the pointer across the map.
fn drag(
    mut ov: ResMut<MapOverlay>,
    grips: Query<&Interaction, With<Grip>>,
    buttons: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut held: Local<bool>,
) {
    if grips.iter().any(|i| *i == Interaction::Pressed) && buttons.just_pressed(MouseButton::Left) {
        *held = true;
    }
    if !buttons.pressed(MouseButton::Left) {
        *held = false;
    }
    if !*held {
        return;
    }
    let Ok(w) = windows.single() else { return };
    if let Some(at) = w.cursor_position() {
        let share = (at.x / w.width().max(1.0)).clamp(0.02, 0.98);
        if (share - ov.swipe_at).abs() > 1e-4 {
            ov.swipe_at = share;
        }
    }
}

/// The line, the years over it and the ground's shader, where the swipe stands; hidden, and
/// the shader told so, while nothing is compared.
#[allow(clippy::too_many_arguments)]
fn place(
    ov: Res<MapOverlay>,
    data: Res<Data>,
    tl: Res<Timeline>,
    font: Res<UiFont>,
    layout: Res<crate::layout::Layout>,
    windows: Query<&Window, With<PrimaryWindow>>,
    cams: Query<&Camera>,
    sm: Option<Res<SeasonMats>>,
    mut mats: ResMut<Assets<crate::terrain::GroundMaterial>>,
    mut bars: Query<(Entity, &mut Node, &mut Visibility, Has<Years>), With<Bar>>,
    mut commands: Commands,
    mut said: Local<Option<(usize, usize)>>,
) {
    let r = &data.r;
    let k = (tl.t.floor() as usize).min(r.ny - 1);
    let on = compared(&ov, r, k);
    let Some((width, scale)) = view_width(&windows, &cams) else { return };
    let x = ov.swipe_at * width;
    // the shader's line is in the window's own pixels
    let want = if on.is_some() { x * scale } else { -1.0 };
    if let Some(sm) = sm {
        if mats.get(&sm.terrain).is_some_and(|m| (m.extension.params.swipe - want).abs() > 0.25) {
            if let Some(mut m) = mats.get_mut(&sm.terrain) {
                m.extension.params.swipe = want;
            }
        }
    }
    let map = layout.rects.map;
    for (e, mut node, mut vis, years) in &mut bars {
        vis.set_if_neq(if on.is_some() { Visibility::Inherited } else { Visibility::Hidden });
        let Some(j) = on else { continue };
        if years {
            node.left = Val::Px(x - LABEL_W * 0.5);
            node.top = Val::Px(map.y + 8.0);
            node.width = Val::Px(LABEL_W);
            node.justify_content = JustifyContent::SpaceBetween;
            if *said != Some((j, k)) {
                *said = Some((j, k));
                // (each year on its own side of the line)
                let f = font.0.clone();
                commands.entity(e).despawn_children().with_children(|p| {
                    p.spawn(text(&f, &(r.y0 + j as i32).to_string(), 13.0, INK));
                    p.spawn(text(&f, &(r.y0 + k as i32).to_string(), 13.0, INK));
                });
            }
        } else {
            node.left = Val::Px(x - GRIP_W * 0.5);
            node.top = Val::Px(map.y);
            node.height = Val::Px(map.h);
        }
    }
}

/// The width of the view in logical pixels, and its pixels to one of them: the window's, or
/// with none (pictures taken without one) the picture's, which the cameras draw (layout.rs).
pub fn view_width(windows: &Query<&Window, With<PrimaryWindow>>, cams: &Query<&Camera>) -> Option<(f32, f32)> {
    if let Ok(w) = windows.single() {
        return Some((w.width(), w.scale_factor()));
    }
    let c = cams.iter().filter_map(|c| Some((c.logical_viewport_size()?, c.physical_viewport_size()?))).max_by(|a, b| (a.0.x * a.0.y).total_cmp(&(b.0.x * b.0.y)))?;
    Some((c.0.x, c.1.x as f32 / c.0.x.max(1.0)))
}

/// How wide the years' label over the line is.
const LABEL_W: f32 = 104.0;
