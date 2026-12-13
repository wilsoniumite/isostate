//! FOLLOWING (Lexi's note 153, on her branch `contrib/lexi`: "Clicking on an entity, such as a
//! train or an animal, should lock you on it to let you follow it around smoothly").
//!
//! A click (not a drag) on a train's vehicle, an animal, a boat or a cart drawn on the map, or
//! within `REACH` pixels of one, locks the view on it: the view glides to it and then keeps it in
//! the middle as it goes, the wheel drawing in on it and Q, E and the right button turning about
//! it. WASD, a drag of the map, Escape, or a click on anything else lets it go. The carts and the
//! boats are made anew with each year, and the trains when the year's lines differ: the view then
//! goes over to the nearest of the same kind within `TAKE_OVER` of where the one followed was, and
//! lets go if there is none. A toast says what is followed and how to let go.
//!
//! Each thing that can be followed carries `Followable` with what it is called; the view follows
//! where it is drawn, after everything has moved for the frame (`track`, in `PostUpdate`), so a
//! thing moved by any system is followed alike.

use bevy::prelude::*;

/// How near the pointer a thing's middle may be on the screen for a click to take it, in logical
/// pixels, beside its own size on the screen.
pub const REACH: f32 = 14.0;

/// How fast the view closes on the thing followed: the share of the way left taken in a second is
/// 1 - e^(-GLIDE). At 6 the view is nine tenths of the way there in 0.4 s, and a train at speed is
/// kept a little behind the middle, as a camera following it by hand would.
const GLIDE: f32 = 6.0;

/// How far from where the thing followed was last drawn, in cells, one of its kind made anew (a
/// year's carts and boats, the trains when the lines change) is taken in its place.
const TAKE_OVER: f32 = 1.0;

/// A thing that can be followed, by what it is called ("train", "animal", "boat", "cart"), and how
/// long it is, in cells, for how near a click must fall.
#[derive(Component, Clone, Copy, Debug)]
pub struct Followable {
    pub what: &'static str,
    pub size: f32,
}

/// What the view follows, if anything, what it is called, and where it was last drawn.
#[derive(Resource, Default, Debug)]
pub struct Following {
    pub on: Option<Entity>,
    what: &'static str,
    at: Vec3,
}

impl Following {
    pub fn on(&self) -> bool {
        self.on.is_some()
    }

    /// Follow `e`, a `what` drawn at `at`.
    pub fn take(&mut self, e: Entity, what: &'static str, at: Vec3) {
        *self = Following { on: Some(e), what, at };
    }

    /// The one of the same kind within `TAKE_OVER` of where the thing followed was last drawn,
    /// nearest first, for when it is gone.
    fn heir<'a>(&self, things: impl Iterator<Item = (Entity, &'a GlobalTransform, &'a Followable)>) -> Option<Entity> {
        things
            .filter(|(_, _, f)| f.what == self.what)
            .map(|(e, t, _)| (e, t.translation().distance(self.at)))
            .filter(|(_, d)| *d <= TAKE_OVER)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(e, _)| e)
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Following>().add_systems(PostUpdate, track.after(bevy::transform::TransformSystems::Propagate));
}

/// The thing a click at `cursor` takes, if any: the nearest on the screen whose middle lies within
/// `REACH` pixels of the pointer, or within its own length on the screen, whichever is more.
/// `fov` is the camera's field of view up and down, in radians.
pub fn under<'a>(cam: &Camera, cam_t: &GlobalTransform, fov: f32, cursor: Vec2, things: impl Iterator<Item = (Entity, &'a GlobalTransform, &'a InheritedVisibility, &'a Followable)>) -> Option<(Entity, &'static str)> {
    let eye = cam_t.translation();
    let px_per_cell = cam.logical_viewport_size().map_or(1000.0, |s| s.y) / (2.0 * (fov * 0.5).tan());
    things
        .filter(|(_, _, v, _)| v.get())
        .filter_map(|(e, t, _, f)| {
            let at = t.translation() + Vec3::Y * (0.25 * f.size);
            let on_screen = cam.world_to_viewport(cam_t, at).ok()?;
            let far = (at - eye).length().max(1e-3);
            let reach = REACH.max(0.6 * f.size * px_per_cell / far);
            let d = on_screen.distance(cursor);
            (d <= reach).then_some((e, f.what, d))
        })
        .min_by(|a, b| a.2.total_cmp(&b.2))
        .map(|(e, what, _)| (e, what))
}

/// What a toast says when the view takes hold of a thing, and under it how to let go.
pub fn said(what: &str) -> String {
    format!("Following the {what}")
}
pub const LET_GO: &str = "WASD, a drag or Escape lets go";

/// Whether the player has let go of the thing followed this frame: by WASD, by Escape, or by a drag
/// of the map with the left button (`moved` pixels since it was pressed on the map).
pub fn let_go(keys: &ButtonInput<KeyCode>, dragging_map: bool) -> bool {
    keys.any_pressed([KeyCode::KeyW, KeyCode::KeyA, KeyCode::KeyS, KeyCode::KeyD]) || keys.just_pressed(KeyCode::Escape) || dragging_map
}

/// The view's middle a frame on, closing on `at` from `from` over `dt` seconds.
pub fn glide(from: Vec3, at: Vec3, dt: f32) -> Vec3 {
    let k = 1.0 - (-GLIDE * dt).exp();
    Vec3::new(from.x + (at.x - from.x) * k, from.y, from.z + (at.z - from.z) * k)
}

/// The view kept on the thing followed, where it is drawn once everything has moved; let go of
/// when the player takes the view back, or when the thing is gone and none of its kind made anew
/// stands where it was.
#[allow(clippy::too_many_arguments)]
fn track(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    buttons: Res<ButtonInput<MouseButton>>,
    picked: Option<Res<crate::Picked>>,
    mut following: ResMut<Following>,
    mut o: Option<ResMut<crate::Orbit>>,
    things: Query<(Entity, &GlobalTransform, &Followable)>,
) {
    let Some(mut e) = following.on else { return };
    let dragging = buttons.pressed(MouseButton::Left) && picked.as_ref().is_some_and(|p| p.press.is_some() && p.moved > 5.0);
    if let_go(&keys, dragging) {
        following.on = None;
        return;
    }
    if things.get(e).is_err() {
        following.on = following.heir(things.iter());
        let Some(heir) = following.on else { return };
        e = heir;
    }
    let Ok((_, t, _)) = things.get(e) else { return };
    let at = t.translation();
    following.at = at;
    if let Some(o) = o.as_mut() {
        let next = glide(o.target, at, time.delta_secs().min(0.1));
        if (next - o.target).length_squared() > 1e-12 {
            o.target = next;
        }
    }
}

/// A click on a thing that can be followed takes it, before the click picks what is under it on
/// the ground (main.rs `pick`, which it leaves nothing to do); a click on anything else lets go of
/// what was followed.
#[allow(clippy::too_many_arguments)]
pub fn click(
    buttons: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    cams: Query<(&Camera, &GlobalTransform, &Projection), With<crate::MainCam>>,
    ui: Res<crate::ui::UiState>,
    time: Res<Time>,
    mut picked: ResMut<crate::Picked>,
    mut following: ResMut<Following>,
    mut toasts: Option<ResMut<crate::Toasts>>,
    things: Query<(Entity, &GlobalTransform, &InheritedVisibility, &Followable)>,
) {
    if !buttons.just_released(MouseButton::Left) || picked.press.is_none() || picked.moved > 5.0 || ui.hover {
        return;
    }
    let Some(cursor) = windows.single().ok().and_then(|w| w.cursor_position()) else { return };
    let Ok((cam, cam_t, proj)) = cams.single() else { return };
    let fov = match proj {
        Projection::Perspective(p) => p.fov,
        _ => 30f32.to_radians(),
    };
    match under(cam, cam_t, fov, cursor, things.iter()) {
        Some((e, what)) => {
            if following.on != Some(e) {
                if let Some(t) = toasts.as_mut() {
                    t.say("follow", &said(what), LET_GO, time.elapsed_secs());
                }
            }
            if let Ok((_, t, _, _)) = things.get(e) {
                following.take(e, what, t.translation());
            }
            // (the click is the thing's: nothing on the ground under it is picked)
            picked.press = None;
        }
        None => following.on = None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_view_glides_onto_what_it_follows_and_keeps_its_height() {
        let from = Vec3::new(0.0, 2.0, 0.0);
        let at = Vec3::new(10.0, 5.0, -4.0);
        // most of the way there in under half a second, and never past it
        let mut v = from;
        for _ in 0..12 {
            v = glide(v, at, 1.0 / 30.0);
        }
        assert!((v.x - 10.0).abs() < 1.0 && (v.z + 4.0).abs() < 0.4 && v.x <= 10.0, "{v:?}");
        // the view's own height is the ground's to keep (main.rs `camera_input`)
        assert_eq!(v.y, 2.0);
        // a long frame does not throw it past
        assert!(glide(from, at, 10.0).x <= 10.0);
    }

    #[test]
    fn wasd_escape_or_a_drag_lets_go_and_the_wheel_and_turning_do_not() {
        let mut keys = ButtonInput::<KeyCode>::default();
        assert!(!let_go(&keys, false));
        assert!(let_go(&keys, true));
        for k in [KeyCode::KeyW, KeyCode::KeyA, KeyCode::KeyS, KeyCode::KeyD, KeyCode::Escape] {
            keys.reset_all();
            keys.press(k);
            assert!(let_go(&keys, false), "{k:?}");
        }
        for k in [KeyCode::KeyQ, KeyCode::KeyE, KeyCode::KeyR, KeyCode::KeyF, KeyCode::ShiftLeft] {
            keys.reset_all();
            keys.press(k);
            assert!(!let_go(&keys, false), "{k:?}");
        }
        assert_eq!(said("train"), "Following the train");
    }

    #[test]
    fn a_thing_made_anew_where_the_one_followed_was_is_followed_in_its_place() {
        let mut world = World::new();
        let cart = |at: Vec3| (GlobalTransform::from_translation(at), Followable { what: "cart", size: 0.02 });
        let near = world.spawn(cart(Vec3::new(10.4, 0.0, 5.0))).id();
        world.spawn(cart(Vec3::new(13.0, 0.0, 5.0)));
        world.spawn((GlobalTransform::from_translation(Vec3::new(10.1, 0.0, 5.0)), Followable { what: "boat", size: 0.03 }));
        let mut following = Following::default();
        following.take(Entity::PLACEHOLDER, "cart", Vec3::new(10.0, 0.0, 5.0));
        let mut q = world.query::<(Entity, &GlobalTransform, &Followable)>();
        // the nearest cart, not the nearer boat nor the cart too far off
        assert_eq!(following.heir(q.iter(&world)), Some(near));
        following.at = Vec3::new(20.0, 0.0, 5.0);
        assert_eq!(following.heir(q.iter(&world)), None);
    }
}
