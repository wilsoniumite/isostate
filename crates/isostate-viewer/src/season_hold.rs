//! The island's season held by hand in a game (Lexi 114: "Seasons slider during simulation (maybe
//! enabled/disabled in the escape menu?)").
//!
//! The help card (H or Esc) has a row for it: the seasons go by the clock, as they always did, or
//! are held by hand. Held, the clock's card (top right, layout.rs) grows a slider of the year,
//! winter to winter, and the map's column under it moves down to make room. The island stands in
//! the season it is set to, its ground, its trees, its water and its sun, whatever the clock does (`SeasonMats::forced`, as a picture's plan holds it). It starts
//! where the clock's season stood. Let go, the seasons follow the clock again from where it is.
//!
//! It is the player's alone: nothing is saved with the game, a picture or a script never holds it,
//! and the showcase has its own slider of the seasons and none of this.

// (Interaction, as the rest of the interface has it)
#![allow(deprecated)]

use bevy::prelude::*;
use bevy::ui::{FocusPolicy, RelativeCursorPosition};

use crate::ui::{button_node, text, BTN, BTN_DOWN, BTN_HOVER, INK, MUTED, RULE};

/// Whether the season is held by hand, and where.
#[derive(Resource, Default)]
pub struct SeasonHold {
    pub on: bool,
    /// the season held, of the region's own year (region_year.rs): 0 its midwinter, 0.5 its
    /// midsummer, so that the slider's words are its own on either side of the equator
    pub phase: f32,
}

/// The year of the region on screen (region_year.rs), the island's where there is no run.
fn region(data: Option<&crate::Data>) -> crate::region_year::RegionYear {
    data.map_or_else(crate::region_year::RegionYear::island, |d| crate::region_year::of(&d.r))
}

/// A chip of the help card's row: by the clock (false) or by hand (true).
#[derive(Component)]
struct HoldChip(bool);

/// The slider's part of the clock's card, shown while the season is held.
#[derive(Component)]
struct HoldCard;

#[derive(Component)]
struct HoldBar;

#[derive(Component)]
struct HoldKnob;

/// The season's name under the slider.
#[derive(Component)]
struct HoldWord;

pub fn plugin(app: &mut App) {
    app.init_resource::<SeasonHold>().add_systems(PostStartup, spawn_card.after(crate::ui::setup_hud)).add_systems(Update, (chips, drag, hold).chain());
}

/// The help card's row: "Seasons", by the clock or held by hand.
pub fn row(p: &mut ChildSpawnerCommands, f: &Handle<Font>) {
    p.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(12.0), margin: UiRect::top(Val::Px(4.0)), ..default() }).with_children(|row| {
        row.spawn(Node { width: Val::Px(120.0), justify_content: JustifyContent::End, ..default() }).with_children(|w| {
            w.spawn(text(f, "Seasons", 13.5, MUTED));
        });
        row.spawn(Node { column_gap: Val::Px(6.0), align_items: AlignItems::Center, ..default() }).with_children(|chips| {
            for (by_hand, label) in [(false, "by the clock"), (true, "held by hand")] {
                chips.spawn((button_node(10.0, 4.0), BackgroundColor(BTN), Interaction::default(), FocusPolicy::Block, HoldChip(by_hand))).with_children(|b| {
                    b.spawn(text(f, label, 13.0, INK));
                });
            }
            chips.spawn(text(f, "Hold a season with the slider under the date. This changes the view only.", 12.5, MUTED));
        });
    });
}

/// The slider, at the foot of the clock's card (the layout places that card; this is in it and
/// places nothing), taking no room until the season is held.
fn spawn_card(mut commands: Commands, font: Option<Res<crate::UiFont>>, show: Option<Res<crate::showcase::stage::Showcase>>, places: Query<(Entity, &crate::layout::Place)>) {
    let Some(font) = font.filter(|_| show.is_none()) else { return };
    let Some((clock, _)) = places.iter().find(|(_, p)| p.slot == crate::layout::Slot::Clock) else { return };
    let f = &font.0;
    commands
        .spawn((
            Node { display: Display::None, flex_direction: FlexDirection::Column, row_gap: Val::Px(6.0), padding: UiRect::top(Val::Px(6.0)), border: UiRect::top(Val::Px(1.0)), ..default() },
            BorderColor::all(RULE),
            ChildOf(clock),
            HoldCard,
            crate::showcase::NotInShowcase,
        ))
        .with_children(|c| {
            c.spawn(Node { justify_content: JustifyContent::SpaceBetween, ..default() }).with_children(|top| {
                top.spawn(text(f, "Season, held", 13.5, MUTED));
                top.spawn((text(f, "", 13.5, INK), HoldWord));
            });
            c.spawn((
                Node { height: Val::Px(14.0), border_radius: BorderRadius::all(Val::Px(7.0)), ..default() },
                BackgroundColor(Color::srgb(0.92, 0.89, 0.82)),
                Interaction::default(),
                FocusPolicy::Block,
                RelativeCursorPosition::default(),
                HoldBar,
            ))
            .with_children(|bar| {
                bar.spawn((Node { position_type: PositionType::Absolute, left: Val::Percent(50.0), top: Val::Px(-2.0), width: Val::Px(8.0), height: Val::Px(18.0), margin: UiRect::left(Val::Px(-4.0)), border_radius: BorderRadius::all(Val::Px(4.0)), ..default() }, BackgroundColor(INK), HoldKnob));
            });
            c.spawn(Node { justify_content: JustifyContent::SpaceBetween, ..default() }).with_children(|words| {
                for w in ["winter", "spring", "summer", "autumn", "winter"] {
                    words.spawn(text(f, w, 11.5, MUTED));
                }
            });
        });
}

/// A chip pressed holds the season or lets it go; the chosen one is inked.
fn chips(mut hold: ResMut<SeasonHold>, clock: Res<crate::SeasonClock>, data: Option<Res<crate::Data>>, q: Query<(&HoldChip, &Interaction, &Children, Entity)>, mut bgs: Query<&mut BackgroundColor>, mut cols: Query<&mut TextColor>) {
    for (chip, i, _, _) in &q {
        if *i == Interaction::Pressed && hold.on != chip.0 {
            hold.on = chip.0;
            // held where the clock's season stood, the region's own season on its date
            if hold.on {
                hold.phase = region(data.as_deref()).season_of(crate::season_phase(&clock, None));
            }
        }
    }
    for (chip, i, children, e) in &q {
        let on = hold.on == chip.0;
        if let Ok(mut bg) = bgs.get_mut(e) {
            let want = match (on, i) {
                (true, _) => INK,
                (false, Interaction::Pressed) => BTN_DOWN,
                (false, Interaction::Hovered) => BTN_HOVER,
                (false, Interaction::None) => BTN,
            };
            if bg.0 != want {
                bg.0 = want;
            }
        }
        for c in children.iter() {
            if let Ok(mut col) = cols.get_mut(c) {
                let want = if on { Color::WHITE } else { INK };
                if col.0 != want {
                    col.0 = want;
                }
            }
        }
    }
}

/// The slider pressed or dragged sets the season held.
fn drag(mut hold: ResMut<SeasonHold>, bar: Query<(&Interaction, &RelativeCursorPosition), With<HoldBar>>) {
    for (i, at) in &bar {
        if *i == Interaction::Pressed {
            if let Some(p) = at.normalized {
                let phase = (p.x + 0.5).clamp(0.0, 0.999);
                if hold.phase != phase {
                    hold.phase = phase;
                }
            }
        }
    }
}

/// The island in the season held, and the card shown, while it is held; let go, the seasons are
/// the clock's again. What is held only where this held it: a picture's plan and the showcase keep
/// theirs.
#[allow(clippy::too_many_arguments)]
fn hold(
    hold: Res<SeasonHold>,
    sm: Option<ResMut<crate::SeasonMats>>,
    show: Option<Res<crate::showcase::stage::Showcase>>,
    data: Option<Res<crate::Data>>,
    mut cards: Query<&mut Node, (With<HoldCard>, Without<HoldKnob>)>,
    mut knob: Query<&mut Node, (With<HoldKnob>, Without<HoldCard>)>,
    mut word: Query<&mut Text, With<HoldWord>>,
    mut held: Local<bool>,
) {
    if show.is_some() || !hold.is_changed() {
        return;
    }
    let Some(mut sm) = sm else { return };
    if hold.on {
        // (drawn at the date the region's season held falls on)
        sm.forced = Some(region(data.as_deref()).date_of(hold.phase));
        *held = true;
    } else if *held {
        sm.forced = None;
        *held = false;
    }
    for mut n in &mut cards {
        let want = if hold.on { Display::Flex } else { Display::None };
        if n.display != want {
            n.display = want;
        }
    }
    for mut n in &mut knob {
        n.left = Val::Percent(hold.phase * 100.0);
    }
    for mut t in &mut word {
        t.0 = season_word(hold.phase).to_string();
    }
}

/// The island held in a season for a script's `season:` or a frame recorder's plan's (frames.rs):
/// at the showcase its card holds the season (and sets the materials' by it), in a game the
/// materials hold it as a picture's plan does (`SeasonMats::forced`), at the date the region's own
/// season falls on (region_year.rs).
pub fn pin(world: &mut World, phase: f32) {
    let date = region(world.get_resource::<crate::Data>()).date_of(phase);
    if let Some(mut show) = world.get_resource_mut::<crate::showcase::stage::Showcase>() {
        show.season = phase;
    } else if let Some(mut sm) = world.get_resource_mut::<crate::SeasonMats>() {
        sm.forced = Some(date);
    }
}

/// What a phase of the year is called, in the slider's words: 0 is midwinter, and each word holds
/// for the quarter round its own point on the slider.
pub fn season_word(phase: f32) -> &'static str {
    match (phase.rem_euclid(1.0) * 8.0).floor() as i32 {
        0 | 7 => "winter",
        1 | 2 => "spring",
        3 | 4 => "summer",
        _ => "autumn",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_words_under_the_slider_name_the_season_at_each_point() {
        assert_eq!([0.0, 0.25, 0.5, 0.75, 0.99].map(season_word), ["winter", "spring", "summer", "autumn", "winter"]);
        assert_eq!([0.12, 0.13, 0.37, 0.38, 0.62, 0.63, 0.87, 0.88].map(season_word), ["winter", "spring", "spring", "summer", "summer", "autumn", "autumn", "winter"]);
    }

    /// Held, the island stands in the season of the slider whatever the clock does; let go, it is
    /// the clock's again; and a season a picture's plan held is left as it was.
    #[test]
    fn a_held_season_wins_until_it_is_let_go_and_leaves_a_plans_alone() {
        let mut app = App::new();
        app.init_resource::<SeasonHold>().add_systems(Update, hold);
        app.world_mut().insert_resource(crate::SeasonMats { terrain: Handle::default(), trees: Handle::default(), rivers: Handle::default(), built: [Handle::default(), Handle::default()], smoke: Handle::default(), forced: Some(0.3) });
        let forced = |app: &App| app.world().resource::<crate::SeasonMats>().forced;
        app.update();
        // not held: the plan's season stays
        assert_eq!(forced(&app), Some(0.3));
        *app.world_mut().resource_mut::<SeasonHold>() = SeasonHold { on: true, phase: 0.6 };
        app.update();
        assert_eq!(forced(&app), Some(0.6));
        app.world_mut().resource_mut::<SeasonHold>().phase = 0.1;
        app.update();
        assert_eq!(forced(&app), Some(0.1));
        app.world_mut().resource_mut::<SeasonHold>().on = false;
        app.update();
        assert_eq!(forced(&app), None);
    }
}
