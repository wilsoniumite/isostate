//! FOLLOWING (Lexi's note 153, on her branch `contrib/lexi`: "Clicking on an entity, such as a
//! train or an animal, should lock you on it to let you follow it around smoothly").
//!
//! A click (not a drag) on a train's vehicle, an animal, a boat or a cart drawn on the map, or
//! within `REACH` pixels of one, locks the view on it: the view glides to it and then keeps it in
//! the middle as it goes, the wheel and R and F drawing in on it and Q, E and a drag with the right
//! button turning about it. A right click (the right button pressed and let go without turning the
//! view) lets it go, and nothing else the player does with the mouse or the keys (Lexi, 13
//! December 2026: "right clicking is the only way to disengage the follow? If not, implement that
//! too (I want to be able to open menus like the escape menu without losing the train)", and "And
//! spin the view to look at the train from different angles"): Escape, a menu, a click on the
//! ground (which picks what is there, as ever) keep it; WASD and a drag of the map do nothing
//! while it holds (main.rs `camera_input`), rather than fight it; a click on another thing that
//! can be followed follows that instead. Only a jump of the view elsewhere, which can never be
//! where the thing is (a row of a panel or the news, a link, a script's `look`), takes the place of
//! it. The carts and the boats are made anew with each year, and the trains when the year's lines
//! differ: the view then goes over to the nearest of the same kind within `TAKE_OVER` of where the
//! one followed was, and lets go if there is none. A toast says what is followed and how to let go.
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

/// What a thing that can be followed is, as a toast and a script's `follow:` call it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    #[default]
    Train,
    Animal,
    Boat,
    Cart,
}

impl Kind {
    pub const ALL: [Kind; 4] = [Kind::Train, Kind::Animal, Kind::Boat, Kind::Cart];

    /// What it is called.
    pub fn word(self) -> &'static str {
        match self {
            Kind::Train => "train",
            Kind::Animal => "animal",
            Kind::Boat => "boat",
            Kind::Cart => "cart",
        }
    }

    /// The kind called this, if any (a script's `follow:`).
    pub fn called(word: &str) -> Option<Kind> {
        Kind::ALL.into_iter().find(|k| k.word() == word)
    }
}

/// A thing that can be followed, what it is, and how long it is, in cells, for how near a click
/// must fall.
#[derive(Component, Clone, Copy, Debug)]
pub struct Followable {
    pub what: Kind,
    pub size: f32,
}

/// What a thing that can be followed is called, where it has a name of its own beside its kind's
/// (a real place's animal: "Following the khulan", not "the animal").
#[derive(Component, Clone, Copy, Debug)]
pub struct Called(pub &'static str);

/// What the view follows, if anything, what it is, where it was last drawn, and where the view's
/// middle was left on the level when it was last moved after it.
#[derive(Resource, Default, Debug)]
pub struct Following {
    pub on: Option<Entity>,
    what: Kind,
    at: Vec3,
    left: Option<Vec2>,
}

impl Following {
    pub fn on(&self) -> bool {
        self.on.is_some()
    }

    /// What kind of thing is followed, if anything (a note says it: note.rs).
    pub fn what(&self) -> Option<Kind> {
        self.on.map(|_| self.what)
    }

    /// Follow `e`, a `what` drawn at `at`.
    pub fn take(&mut self, e: Entity, what: Kind, at: Vec3) {
        *self = Following { on: Some(e), what, at, left: None };
    }

    /// The one of the same kind within `TAKE_OVER` of where the thing followed was last drawn, for
    /// when it is gone.
    fn heir<'a>(&self, things: impl Iterator<Item = (Entity, &'a GlobalTransform, &'a Followable)>) -> Option<Entity> {
        nearest(things, self.what, self.at).filter(|&(_, _, d)| d <= TAKE_OVER).map(|(e, _, _)| e)
    }
}

/// The thing of a kind drawn nearest to `at`, where it is drawn, and how far from `at`
/// (`Following::heir`, and a script's `follow:`).
pub fn nearest<'a>(things: impl Iterator<Item = (Entity, &'a GlobalTransform, &'a Followable)>, what: Kind, at: Vec3) -> Option<(Entity, Vec3, f32)> {
    things.filter(|(_, _, f)| f.what == what).map(|(e, t, _)| (e, t.translation(), t.translation().distance(at))).min_by(|a, b| a.2.total_cmp(&b.2))
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Following>().add_systems(PostUpdate, track.after(bevy::transform::TransformSystems::Propagate));
}

/// The thing a click at `cursor` takes, if any, what it is and where it is drawn: the nearest on
/// the screen whose middle lies within `REACH` pixels of the pointer, or within its own length on
/// the screen, whichever is more. `fov` is the camera's field of view up and down, in radians.
pub fn under<'a>(cam: &Camera, cam_t: &GlobalTransform, fov: f32, cursor: Vec2, things: impl Iterator<Item = (Entity, &'a GlobalTransform, &'a InheritedVisibility, &'a Followable)>) -> Option<(Entity, Kind, Vec3)> {
    let eye = cam_t.translation();
    let px_per_cell = 1.0 / crate::tree_fade::pixel_per_cell(fov, cam.logical_viewport_size().map_or(1000.0, |s| s.y));
    things
        .filter(|(_, _, v, _)| v.get())
        .filter_map(|(e, t, _, f)| {
            let at = t.translation() + Vec3::Y * (0.25 * f.size);
            let on_screen = cam.world_to_viewport(cam_t, at).ok()?;
            let far = (at - eye).length().max(1e-3);
            let reach = REACH.max(0.6 * f.size * px_per_cell / far);
            let d = on_screen.distance(cursor);
            (d <= reach).then_some((e, f.what, t.translation(), d))
        })
        .min_by(|a, b| a.3.total_cmp(&b.3))
        .map(|(e, what, at, _)| (e, what, at))
}

/// Whether the view's middle was taken somewhere else since it was last moved after the thing
/// followed, to `now` from `left`, by something other than the follow: a jump to a town, a works
/// or a spot. Nothing the player does by hand moves it while a thing is followed.
pub fn taken_elsewhere(left: Option<Vec2>, now: Vec3) -> bool {
    left.is_some_and(|l| l.distance(now.xz()) > 1e-3)
}

/// The view's middle a frame on, closing on `at` from `from` over `dt` seconds.
pub fn glide(from: Vec3, at: Vec3, dt: f32) -> Vec3 {
    let k = 1.0 - (-GLIDE * dt).exp();
    Vec3::new(from.x + (at.x - from.x) * k, from.y, from.z + (at.z - from.z) * k)
}

/// The view kept on the thing followed, where it is drawn once everything has moved; let go of
/// when the view is taken somewhere else, or when the thing is gone and none of its kind made anew
/// stands where it was. (A right click lets go in `click`.)
fn track(time: Res<Time>, mut following: ResMut<Following>, mut o: Option<ResMut<crate::Orbit>>, things: Query<(Entity, &GlobalTransform, &Followable)>) {
    let Some(mut e) = following.on else { return };
    if o.as_ref().is_some_and(|o| taken_elsewhere(following.left, o.target)) {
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
        following.left = Some(o.target.xz());
    }
}

/// A click on a thing that can be followed takes it, before the click picks what is under it on
/// the ground (main.rs `pick`, which it leaves nothing to do); a click on anything else leaves
/// what is followed alone, and picks what is there as ever. A right click on the map lets go, as
/// it puts a note away (`crate::right_click`), but not with the Ground tool in hand, whose right
/// button takes away.
#[allow(clippy::too_many_arguments)]
pub fn click(
    buttons: Res<ButtonInput<MouseButton>>,
    motion: Res<bevy::input::mouse::AccumulatedMouseMotion>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    cams: Query<(&Camera, &GlobalTransform, &Projection), With<crate::MainCam>>,
    ui: Res<crate::ui::UiState>,
    time: Res<Time>,
    brush: Option<Res<crate::ground::Brush>>,
    mut picked: ResMut<crate::Picked>,
    mut following: ResMut<Following>,
    mut toasts: Option<ResMut<crate::Toasts>>,
    things: Query<(Entity, &GlobalTransform, &InheritedVisibility, &Followable)>,
    called: Query<&Called>,
    mut right: Local<Option<f32>>,
) {
    if crate::right_click(&mut right, &buttons, motion.delta.length(), crate::may_right_click(&ui, brush.as_deref())) {
        following.on = None;
    }
    if !picked.left_click(&buttons) || ui.hover {
        return;
    }
    let Some(cursor) = windows.single().ok().and_then(|w| w.cursor_position()) else { return };
    let Ok((cam, cam_t, proj)) = cams.single() else { return };
    let fov = match proj {
        Projection::Perspective(p) => p.fov,
        _ => 30f32.to_radians(),
    };
    let Some((e, what, at)) = under(cam, cam_t, fov, cursor, things.iter()) else { return };
    if following.on != Some(e) {
        if let Some(t) = toasts.as_mut() {
            let name = called.get(e).map_or(what.word(), |c| c.0);
            t.say("follow", &format!("Following the {name}"), "A right click lets go", time.elapsed_secs());
        }
    }
    following.take(e, what, at);
    // (the click is the thing's: nothing on the ground under it is picked)
    picked.press = None;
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

    /// The right button pressed, held for frames that each move the mouse so far, and let go, as
    /// `click` sees it: whether it was a click.
    fn right(frames: &[f32], may: bool) -> bool {
        let mut b = ButtonInput::<MouseButton>::default();
        let mut held = None;
        b.press(MouseButton::Right);
        for &moved in frames {
            assert!(!crate::right_click(&mut held, &b, moved, may));
            b.clear();
        }
        b.release(MouseButton::Right);
        crate::right_click(&mut held, &b, 0.0, may)
    }

    #[test]
    fn only_a_right_click_lets_go_and_turning_with_the_right_button_does_not() {
        // a right click lets go: pressed and let go again with the mouse all but still
        assert!(right(&[0.0], true));
        assert!(right(&[1.0, 2.0, 1.5], true));
        // a drag with the right button turns the view about the thing followed, and keeps it
        assert!(!right(&[3.0, 4.0], true));
        assert!(!right(&[40.0], true));
        // nor over a window, or with the Ground tool in hand
        assert!(!right(&[0.0], false));
        // the left button is no right click, however still
        let mut b = ButtonInput::<MouseButton>::default();
        let mut held = None;
        b.press(MouseButton::Left);
        assert!(!crate::right_click(&mut held, &b, 0.0, true));
        b.clear();
        b.release(MouseButton::Left);
        assert!(!crate::right_click(&mut held, &b, 0.0, true));
        // nothing else lets go but the view taken somewhere else (WASD and a drag of the map do
        // not move it while a thing is followed, main.rs `camera_input`; the wheel, R, F, Q, E and
        // the right button turn and draw in about the middle, which stays where it was)
        let left = Some(Vec2::new(10.0, -4.0));
        assert!(!taken_elsewhere(None, Vec3::new(50.0, 0.0, 50.0)));
        assert!(!taken_elsewhere(left, Vec3::new(10.0, 3.0, -4.0)), "its height is the ground's");
        assert!(taken_elsewhere(left, Vec3::new(30.0, 0.0, 12.0)), "a town gone to");
        // a script's follow: names them as a toast does
        assert!(Kind::ALL.into_iter().all(|k| Kind::called(k.word()) == Some(k)));
        assert_eq!(Kind::called("tram"), None);
    }

    #[test]
    fn a_thing_made_anew_where_the_one_followed_was_is_followed_in_its_place() {
        let mut world = World::new();
        let cart = |at: Vec3| (GlobalTransform::from_translation(at), Followable { what: Kind::Cart, size: 0.02 });
        let near = world.spawn(cart(Vec3::new(10.4, 0.0, 5.0))).id();
        world.spawn(cart(Vec3::new(13.0, 0.0, 5.0)));
        world.spawn((GlobalTransform::from_translation(Vec3::new(10.1, 0.0, 5.0)), Followable { what: Kind::Boat, size: 0.03 }));
        let mut following = Following::default();
        following.take(Entity::PLACEHOLDER, Kind::Cart, Vec3::new(10.0, 0.0, 5.0));
        let mut q = world.query::<(Entity, &GlobalTransform, &Followable)>();
        // the nearest cart, not the nearer boat nor the cart too far off
        assert_eq!(following.heir(q.iter(&world)), Some(near));
        following.at = Vec3::new(20.0, 0.0, 5.0);
        assert_eq!(following.heir(q.iter(&world)), None);
    }
}
