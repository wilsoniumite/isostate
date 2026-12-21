//! What a map view's rows put at points of the map (docs/designs/map-views.md,
//! "A view is a stack"): the Towns row's discs, white with an ink edge and as
//! large in area as their figure, the Works row's small squares, in their
//! goods group's colour, and the Contours row's labels, each its
//! line's figure on a scrap of paper. The Labels row's figures are written
//! into the towns' own name labels (main.rs `label_towns`).
//!
//! A click on a works symbol opens the page of the largest works on its square, or of its
//! pit, quarry or mine where it has no works (`click_works`), as a click on the works itself
//! does.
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

/// A disc of the year compared across the swipe (true), shown left of its line, or of the clock's
/// year (false), shown right of it; a disc with none is shown wherever it stands.
#[derive(Component, Clone, Copy)]
pub struct Side(pub bool);

/// A works symbol, by its square.
#[derive(Component, Clone, Copy)]
pub struct WorksMark(pub usize);

pub fn plugin(app: &mut App) {
    app.add_systems(Update, (make, place, click_works).chain().after(crate::overlay::paint));
}

/// The Migration's rings: a town that gained people, and one that lost them.
pub const GAINED: Color = Color::srgba(0.12, 0.52, 0.45, 0.9);
pub const LOST: Color = Color::srgba(0.72, 0.30, 0.12, 0.9);
/// The rings of a good's use: the trade lines' umber (`arcs::INK`), darker, and their width.
pub const USE_INK: Color = Color::srgba(0.22, 0.14, 0.09, 0.9);
pub const USE_RING: f32 = 2.0;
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
    let compared = !ov.marks.discs_then.is_empty();
    let sides = ov.marks.discs.iter().map(|d| (d, false)).chain(ov.marks.discs_then.iter().map(|d| (d, true)));
    for (&(t, radius), then) in sides {
        let Some(&(x, z)) = r.header.towns.get(t).and_then(|tw| data.cen.get(tw.node)) else { continue };
        let d = 2.0 * radius;
        let mut e = commands.spawn((
            Node { position_type: PositionType::Absolute, width: Val::Px(d), height: Val::Px(d), border: UiRect::all(Val::Px(1.5)), border_radius: BorderRadius::all(Val::Px(radius)), ..default() },
            BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.78)),
            BorderColor::all(INK.with_alpha(0.85)),
            Visibility::Hidden,
            // (under the towns' names, which stand over their discs)
            GlobalZIndex(-2),
            At { p: ground(x, z), half: Vec2::splat(radius) },
        ));
        if compared {
            e.insert(Side(then));
        }
    }
    // the Migration's rings: round each town's disc (or its point, where it has none), as wide as
    // what it gained, in the sea's green, or lost, in rust
    for &(t, width, gained) in &ov.marks.rings {
        let Some(&(x, z)) = r.header.towns.get(t).and_then(|tw| data.cen.get(tw.node)) else { continue };
        let disc = ov.marks.discs.iter().find(|d| d.0 == t).map_or(3.0, |d| d.1);
        let radius = disc + 1.0 + width;
        let d = 2.0 * radius;
        commands.spawn((
            Node { position_type: PositionType::Absolute, width: Val::Px(d), height: Val::Px(d), border: UiRect::all(Val::Px(width)), border_radius: BorderRadius::all(Val::Px(radius)), ..default() },
            BorderColor::all(if gained { GAINED } else { LOST }),
            Visibility::Hidden,
            GlobalZIndex(-2),
            At { p: ground(x, z), half: Vec2::splat(radius) },
        ));
    }
    // a good's discs at its works and pits, where the camera is near (`MapOverlay::near`)
    for &(c, radius) in &ov.marks.spots {
        let Some(&(x, z)) = data.cen.get(c) else { continue };
        let d = 2.0 * radius;
        commands.spawn((
            Node { position_type: PositionType::Absolute, width: Val::Px(d), height: Val::Px(d), border: UiRect::all(Val::Px(1.5)), border_radius: BorderRadius::all(Val::Px(radius)), ..default() },
            BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.78)),
            BorderColor::all(INK.with_alpha(0.85)),
            Visibility::Hidden,
            GlobalZIndex(-2),
            At { p: ground(x, z), half: Vec2::splat(radius) },
        ));
    }
    // Where it goes's rings: at each town that used the good, as large in area as its use, in the
    // trade lines' ink
    for &(t, radius) in &ov.marks.uses {
        let Some(&(x, z)) = r.header.towns.get(t).and_then(|tw| data.cen.get(tw.node)) else { continue };
        let d = 2.0 * radius;
        commands.spawn((
            Node { position_type: PositionType::Absolute, width: Val::Px(d), height: Val::Px(d), border: UiRect::all(Val::Px(USE_RING)), border_radius: BorderRadius::all(Val::Px(radius)), ..default() },
            BorderColor::all(USE_INK),
            Visibility::Hidden,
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
            Interaction::default(),
            bevy::ui::FocusPolicy::Block,
            WorksMark(c),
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

/// Each mark put where the camera sees its point, or hidden where it sees none; a disc of a
/// compared year only on its own side of the swipe's line.
fn place(cams: Query<(&Camera, &GlobalTransform), With<MainCam>>, ov: Res<MapOverlay>, windows: Query<&Window, With<bevy::window::PrimaryWindow>>, all_cams: Query<&Camera>, mut q: Query<(&At, &mut Node, &mut Visibility, Option<&Side>)>) {
    let Ok((cam, cam_t)) = cams.single() else { return };
    let line = (!ov.marks.discs_then.is_empty()).then(|| crate::swipe::view_width(&windows, &all_cams)).flatten().map(|(w, _)| ov.swipe_at * w);
    for (at, mut node, mut vis, side) in &mut q {
        let off_side = |x: f32| matches!((side, line), (Some(s), Some(line)) if (x < line) != s.0);
        match cam.world_to_viewport(cam_t, at.p) {
            Ok(v) if off_side(v.x) => {
                vis.set_if_neq(Visibility::Hidden);
            }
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

/// What a works symbol on square `c` opens in year `k`: the works there that can make the most
/// (at the goods' first prices, as the symbol is sized), or with none, its working pit.
pub fn works_on(r: &crate::replay::Replay, k: usize, c: usize) -> Option<crate::Pick> {
    let price = |g: usize| r.header.goods.get(g).and_then(|g| g.price).filter(|p| *p > 0.0).unwrap_or(1.0) as f64;
    let mut best: Option<(f64, usize)> = None;
    for (f, firm) in r.header.firms.iter().enumerate().filter(|(_, firm)| firm.cell == c) {
        let (Some(&first), Some(&len), Some(&off)) = (r.firm_first.get(f), r.firm_len.get(f), r.firm_off.get(f)) else { continue };
        if (k as i32) < first || k as i32 >= first + len {
            continue;
        }
        let Some(&cap) = r.firm_k.get(off.max(0) as usize + (k as i32 - first) as usize) else { continue };
        let Some(g) = r.header.methods.get(firm.method).map(|m| m.out) else { continue };
        let v = cap as f64 * price(g);
        if best.is_none_or(|b| v > b.0) {
            best = Some((v, f));
        }
    }
    if let Some((_, f)) = best {
        return Some(crate::Pick::Firm(f));
    }
    r.workings.get(k).into_iter().flatten().find(|w| w.cell as usize == c).map(|w| crate::Pick::Pit { cell: c, class: w.class })
}

/// A works symbol clicked opens the page of what stands on its square (`works_on`).
fn click_works(marks: Query<(&Interaction, &WorksMark), Changed<Interaction>>, data: Res<Data>, tl: Res<crate::Timeline>, mut picked: ResMut<crate::Picked>) {
    for (i, m) in &marks {
        if *i != Interaction::Pressed {
            continue;
        }
        let k = (tl.t.floor() as usize).min(data.r.ny - 1);
        if let Some(p) = works_on(&data.r, k, m.0) {
            picked.what = Some(p);
            picked.stamp = picked.stamp.wrapping_add(1);
            picked.at = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_works_symbol_opens_the_largest_works_on_its_square_or_its_pit() {
        // the test strip has a pit at square 3 and no works: its symbol opens the pit; a square
        // with neither opens nothing
        let r = crate::overlay::tests::strip_years(2);
        assert_eq!(works_on(&r, 1, 3), Some(crate::Pick::Pit { cell: 3, class: 8 }));
        assert_eq!(works_on(&r, 1, 1), None);
    }
}
