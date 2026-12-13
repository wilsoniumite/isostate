//! The ground painted the old way while a key is held, to set beside the new (Lexi, 12 December
//! 2026, note 150: "The old ground looked better. We theorise that it looked more toy-like instead
//! of being faux-realistic. The variation in ground is good but the overall look is not").
//!
//! A game's wild ground (its woods, heath and pasture) and the showcase's lands are worked out from
//! their conditions (conditions.rs): each kind of ground's share of a spot, at its colour for the
//! month, mixed. Before that, and still on the island game, each kind of land had its own few
//! colours from the look file, a field to a colour (terrain.wesl `class_colour`). O held, the ground
//! is painted that way everywhere; let go, it is worked out from its conditions again. Only the
//! ground's colour changes: the trees, the animals, the water and the far woods' canopy are the
//! same, so the one view can be seen both ways. Not while a note or a name is being typed.
//!
//! The script holds it as it holds any key (`hold:o` and `release:o`), so that a picture of each
//! comes from the same run.

use bevy::input_focus::InputFocus;
use bevy::prelude::*;

/// The key that, held, paints the ground the old way.
pub const KEY: KeyCode = KeyCode::KeyO;

/// The ground is painted the old way.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Old(pub bool);

pub fn add(app: &mut App) {
    app.init_resource::<Old>();
    app.add_systems(PreUpdate, held.after(bevy::input::InputSystems));
    app.add_systems(Update, tell_ground);
}

/// Whether the key is held, and the keyboard not a note's or a name's.
fn held(
    keys: Res<ButtonInput<KeyCode>>,
    note: Option<Res<crate::note::NoteLine>>,
    naming: Option<Res<crate::naming::Naming>>,
    focus: Option<Res<InputFocus>>,
    mut old: ResMut<Old>,
) {
    old.set_if_neq(Old(keys.pressed(KEY) && !crate::bare::typing(note, naming, focus)));
}

/// The ground told, when it changes, which way to paint itself.
fn tell_ground(old: Res<Old>, sm: Option<Res<crate::SeasonMats>>, mut ground: ResMut<Assets<crate::terrain::GroundMaterial>>) {
    let Some(sm) = sm else { return };
    let v = if old.0 { 1.0 } else { 0.0 };
    if ground.get(&sm.terrain).is_some_and(|m| m.extension.params.old_ground != v) {
        if let Some(mut m) = ground.get_mut(&sm.terrain) {
            m.extension.params.old_ground = v;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;

    #[test]
    fn the_key_held_paints_the_ground_the_old_way_and_let_go_the_new() {
        let mut w = World::new();
        w.init_resource::<ButtonInput<KeyCode>>();
        w.init_resource::<Old>();
        w.run_system_once(held).unwrap();
        assert_eq!(*w.resource::<Old>(), Old(false));
        w.resource_mut::<ButtonInput<KeyCode>>().press(KEY);
        w.run_system_once(held).unwrap();
        assert_eq!(*w.resource::<Old>(), Old(true));
        // a text box has the keyboard: the key is its
        let text_box = w.spawn_empty().id();
        w.insert_resource(InputFocus::from_entity(text_box));
        w.run_system_once(held).unwrap();
        assert_eq!(*w.resource::<Old>(), Old(false));
        w.resource_mut::<InputFocus>().clear();
        w.resource_mut::<ButtonInput<KeyCode>>().release(KEY);
        w.run_system_once(held).unwrap();
        assert_eq!(*w.resource::<Old>(), Old(false));
    }

    #[test]
    fn the_old_ground_leaves_the_conditions_out_of_the_land_s_colour() {
        let src = include_str!("terrain.wesl");
        assert!(src.contains("if (tc.x >= 0 && ground.old_ground < 0.5 && (ground_field.size.w < 0.5"), "toned only while the old ground is not asked for");
    }
}
