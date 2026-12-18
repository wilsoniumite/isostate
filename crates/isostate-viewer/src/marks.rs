//! What a map view's rows put at points of the map (docs/designs/map-views.md,
//! "A view is a stack"): the Towns row's discs, white with an ink edge and as
//! large in area as their figure, the Works row's small squares, in their
//! goods group's colour, and the Contours row's labels, each its
//! line's figure on a scrap of paper. The Labels row's figures are written
//! into the towns' own name labels (main.rs `label_towns`).
//!
//! The marks are made again only when what they show changes
//! (`overlay::Marks`), and each frame only put where the camera sees their
//! point, as the towns' names are: a few dozen nodes of the interface.

// see the note at the top of ui.rs
#![allow(deprecated)]

use bevy::prelude::*;

use crate::overlay::{MapOverlay, Marks};
use crate::ui::{text, INK};
use crate::{world, Data, MainCam, UiFont};

/// A mark, at a point of the map (world units), and how far its node's corner stands from it.
#[derive(Component, Clone, Copy)]
pub struct At {
    pub p: Vec3,
    pub half: Vec2,
}

pub fn plugin(app: &mut App) {
    app.add_systems(Update, (make, place).chain().after(crate::overlay::paint));
}

/// The paper of the marks.
const PAPER: Color = Color::srgba(0.99, 0.97, 0.92, 0.88);
/// The contours' ink, as the ground's shader draws their lines (terrain.wesl).
const SLATE: Color = Color::srgb(0.25, 0.31, 0.40);

fn make(mut commands: Commands, ov: Res<MapOverlay>, data: Res<Data>, font: Res<UiFont>, sheet: Option<Res<crate::shots::Sheet>>, mut drawn: Local<Option<Marks>>, old: Query<Entity, With<At>>) {
    if drawn.as_ref() == Some(&ov.marks) {
        return;
    }
    *drawn = Some(ov.marks.clone());
    for e in &old {
        commands.entity(e).despawn();
    }
    // (the standard shots are of the region alone)
    if sheet.is_some() {
        return;
    }
    let r = &data.r;
    let ground = |x: f32, z: f32| Vec3::new(x, world::height_at(&data.g, x, z).max(0.0), z);
    for &(t, radius) in &ov.marks.discs {
        let Some(&(x, z)) = r.header.towns.get(t).and_then(|tw| data.cen.get(tw.node)) else { continue };
        let d = 2.0 * radius;
        commands.spawn((
            Node { position_type: PositionType::Absolute, width: Val::Px(d), height: Val::Px(d), border: UiRect::all(Val::Px(1.5)), border_radius: BorderRadius::all(Val::Px(radius)), ..default() },
            BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.78)),
            BorderColor::all(INK.with_alpha(0.85)),
            Visibility::Hidden,
            // (under the towns' names, which stand over their discs)
            GlobalZIndex(-2),
            At { p: ground(x, z), half: Vec2::splat(radius) },
        ));
    }
    // the Works row's symbols: a small square at each square with works or pits
    for &(c, half, rgb) in &ov.marks.works {
        let Some(&(x, z)) = data.cen.get(c) else { continue };
        let d = 2.0 * half;
        commands.spawn((
            Node { position_type: PositionType::Absolute, width: Val::Px(d), height: Val::Px(d), border: UiRect::all(Val::Px(1.0)), ..default() },
            BackgroundColor(Color::srgba_u8(rgb[0], rgb[1], rgb[2], 230)),
            BorderColor::all(INK.with_alpha(0.9)),
            Visibility::Hidden,
            GlobalZIndex(-4),
            At { p: ground(x, z), half: Vec2::splat(half) },
        ));
    }
    for ((x, z), words) in &ov.marks.contours {
        let w = 6.0 * words.chars().count() as f32 + 8.0;
        commands
            .spawn((
                Node { position_type: PositionType::Absolute, width: Val::Px(w), height: Val::Px(15.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border_radius: BorderRadius::all(Val::Px(4.0)), ..default() },
                BackgroundColor(PAPER),
                Visibility::Hidden,
                GlobalZIndex(-3),
                At { p: ground(*x, *z), half: Vec2::new(w / 2.0, 7.5) },
            ))
            .with_children(|b| {
                b.spawn((text(&font.0, words, 11.0, SLATE), TextLayout::default().with_no_wrap()));
            });
    }
}

/// Each mark put where the camera sees its point, or hidden where it sees none.
fn place(cams: Query<(&Camera, &GlobalTransform), With<MainCam>>, mut q: Query<(&At, &mut Node, &mut Visibility)>) {
    let Ok((cam, cam_t)) = cams.single() else { return };
    for (at, mut node, mut vis) in &mut q {
        match cam.world_to_viewport(cam_t, at.p) {
            Ok(v) => {
                crate::ui::put(&mut node, |n| &mut n.left, Val::Px(v.x - at.half.x));
                crate::ui::put(&mut node, |n| &mut n.top, Val::Px(v.y - at.half.y));
                vis.set_if_neq(Visibility::Visible);
            }
            Err(_) => {
                vis.set_if_neq(Visibility::Hidden);
            }
        }
    }
}
