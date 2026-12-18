//! Arcs to towns off the screen (docs/BACKLOG.md, map views): where a trade's or a migration's
//! arc leaves the map's part of the window, an arrow stands at the edge, pointing the way it
//! goes on, with the far town's name; one for each town, the largest arcs' first, so that a
//! town's trade with the far end of the region is read without moving the view.
//!
//! The arcs hand over their ends as they are laid (arcs.rs `reached`); each frame the ends are
//! seen through the camera, and where one stands in the view and the other out of it, the arc
//! is followed, straight, to where it crosses the view's edge (`crossing`).

#![allow(deprecated)]

use bevy::prelude::*;

use crate::ui::{self, text, INK};
use crate::{world, Data, MainCam, UiFont};

/// One arc's ends: the towns (none for the sea a settler's arc comes from), what it carries,
/// and the points it joins on the map.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reaches {
    pub from: Option<usize>,
    pub to: usize,
    pub q: f32,
    pub p0: Vec2,
    pub p1: Vec2,
}

/// The arcs drawn now, as arcs.rs laid them (empty while none are drawn).
#[derive(Resource, Default)]
pub struct Reach(pub Vec<Reaches>);

/// How many towns off the screen get an arrow, and how far in from the edge it stands.
const MOST: usize = 8;
const INSET: f32 = 10.0;
const ARROW: f32 = 18.0;

#[derive(Component)]
struct Edge(usize);
#[derive(Component)]
struct Pointer;
#[derive(Component)]
struct Name;

pub fn plugin(app: &mut App) {
    app.init_resource::<Reach>().add_systems(Startup, spawn).add_systems(Update, place.after(crate::overlay::paint));
}

fn spawn(mut commands: Commands, font: Res<UiFont>) {
    for i in 0..MOST {
        commands
            .spawn((
                Node { position_type: PositionType::Absolute, align_items: AlignItems::Center, column_gap: Val::Px(3.0), padding: UiRect::new(Val::Px(3.0), Val::Px(7.0), Val::Px(1.0), Val::Px(1.0)), border_radius: BorderRadius::all(Val::Px(8.0)), ..default() },
                BackgroundColor(ui::PAPER),
                Visibility::Hidden,
                GlobalZIndex(-1),
                Edge(i),
            ))
            .with_children(|p| {
                // the arrow: a shaft and a chevron, turned the way the arc goes on
                p.spawn((Node { width: Val::Px(ARROW), height: Val::Px(ARROW), align_items: AlignItems::Center, ..default() }, UiTransform::IDENTITY, Pointer)).with_children(|a| {
                    a.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(2.0), width: Val::Px(ARROW - 5.0), height: Val::Px(2.0), ..default() }, BackgroundColor(INK)));
                    a.spawn((
                        Node { position_type: PositionType::Absolute, left: Val::Px(ARROW - 10.0), width: Val::Px(7.0), height: Val::Px(7.0), border: UiRect::new(Val::Px(0.0), Val::Px(2.0), Val::Px(2.0), Val::Px(0.0)), ..default() },
                        BorderColor::all(INK),
                        UiTransform::from_rotation(Rot2::degrees(45.0)),
                    ));
                });
                p.spawn((text(&font.0, "", 12.0, INK), TextLayout::default().with_no_wrap(), Name));
            });
    }
}

/// Where the straight way from `inside` (seen) to `outside` (not) leaves the view, and the way
/// it goes on there, on the screen: `seen` says whether a point of the map is in the view.
pub fn crossing(inside: Vec2, outside: Vec2, seen: impl Fn(Vec2) -> Option<Vec2>) -> Option<(Vec2, Vec2)> {
    let (mut lo, mut hi) = (0.0f32, 1.0f32);
    seen(inside)?;
    for _ in 0..20 {
        let mid = 0.5 * (lo + hi);
        if seen(inside.lerp(outside, mid)).is_some() {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let at = seen(inside.lerp(outside, lo))?;
    let back = seen(inside.lerp(outside, (lo - 0.03).max(0.0)))?;
    let dir = (at - back).normalize_or_zero();
    (dir != Vec2::ZERO).then_some((at, dir))
}

/// The arrows put where the arcs leave the view, each frame; hidden where none does.
#[allow(clippy::too_many_arguments)]
fn place(
    reach: Res<Reach>,
    data: Res<Data>,
    layout: Res<crate::layout::Layout>,
    cams: Query<(&Camera, &GlobalTransform), With<MainCam>>,
    mut edges: Query<(&Edge, &mut Node, &mut Visibility, &Children)>,
    mut pointers: Query<&mut UiTransform, With<Pointer>>,
    mut names: Query<&mut Text, With<Name>>,
    mut said: Local<Vec<Option<usize>>>,
) {
    let Ok((cam, cam_t)) = cams.single() else { return };
    let map = layout.rects.map;
    let (x0, y0, x1, y1) = (map.x + INSET, map.y + INSET, map.x + map.w - INSET, map.y + map.h - INSET);
    let seen = |p: Vec2| {
        let y = world::height_at(&data.g, p.x, p.y).max(0.0);
        cam.world_to_viewport(cam_t, Vec3::new(p.x, y, p.y)).ok().filter(|v| v.x >= x0 && v.x <= x1 && v.y >= y0 && v.y <= y1)
    };
    // the largest arc to each town off the view, from the view
    let mut far: Vec<(usize, f32, Vec2, Vec2)> = Vec::new();
    for a in &reach.0 {
        let (in0, in1) = (seen(a.p0).is_some(), seen(a.p1).is_some());
        let (inside, outside, town) = match (in0, in1) {
            (true, false) => (a.p0, a.p1, Some(a.to)),
            (false, true) => (a.p1, a.p0, a.from),
            _ => continue,
        };
        let Some(t) = town else { continue };
        let Some((at, dir)) = crossing(inside, outside, seen) else { continue };
        match far.iter_mut().find(|f| f.0 == t) {
            Some(f) if f.1 >= a.q => {}
            Some(f) => *f = (t, a.q, at, dir),
            None => far.push((t, a.q, at, dir)),
        }
    }
    far.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    far.truncate(MOST);
    said.resize(MOST, None);
    for (e, mut node, mut vis, children) in &mut edges {
        let Some(&(t, _, at, dir)) = far.get(e.0) else {
            vis.set_if_neq(Visibility::Hidden);
            continue;
        };
        vis.set_if_neq(Visibility::Inherited);
        // the label stands inside the edge, the arrow at the end nearer it
        let name = data.r.header.towns.get(t).map_or("", |tw| tw.name.as_str());
        let w = ARROW + 12.0 + 6.5 * name.chars().count() as f32;
        let h = ARROW + 2.0;
        let x = (at.x - w * 0.5).clamp(x0, x1 - w);
        let y = (at.y - h * 0.5).clamp(y0, y1 - h);
        ui::put(&mut node, |n| &mut n.left, Val::Px(x));
        ui::put(&mut node, |n| &mut n.top, Val::Px(y));
        for c in children.iter() {
            if let Ok(mut p) = pointers.get_mut(c) {
                let turn = Rot2::radians(dir.y.atan2(dir.x));
                if p.rotation != turn {
                    p.rotation = turn;
                }
            }
            if said[e.0] != Some(t) {
                if let Ok(mut s) = names.get_mut(c) {
                    s.0 = name.to_string();
                }
            }
        }
        said[e.0] = Some(t);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_arc_leaving_the_view_is_followed_to_its_edge_and_points_on() {
        // a view of the squares from 0 to 10 across, seen as they are: an arc from 5 to 20 leaves
        // it at 10, going right; one from the middle up leaves at the top edge going up
        let seen = |p: Vec2| (p.x >= 0.0 && p.x <= 10.0 && p.y >= 0.0 && p.y <= 10.0).then_some(p);
        let (at, dir) = crossing(Vec2::new(5.0, 5.0), Vec2::new(20.0, 5.0), seen).unwrap();
        assert!((at.x - 10.0).abs() < 0.01 && (at.y - 5.0).abs() < 0.01, "{at}");
        assert!((dir - Vec2::X).length() < 1e-3, "{dir}");
        let (at, dir) = crossing(Vec2::new(5.0, 5.0), Vec2::new(5.0, -40.0), seen).unwrap();
        assert!(at.y.abs() < 0.01 && (dir - Vec2::NEG_Y).length() < 1e-3, "{at} {dir}");
        // from a point out of the view, nothing
        assert!(crossing(Vec2::new(50.0, 5.0), Vec2::new(60.0, 5.0), seen).is_none());
    }
}
