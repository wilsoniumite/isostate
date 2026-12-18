//! The game's window remembered (Lexi's note 59, on her branch `contrib/lexi`:
//! "remember whether the game (start menu excluded) was fullscreen and if so
//! start it in that mode next time the game opens").
//!
//! The game had no fullscreen of its own, so a window "full screen" was one
//! maximised by the system. Both are kept now: **F11** puts the game in
//! fullscreen (borderless, on the monitor it is on) and takes it out again,
//! and a window that fills its monitor counts as maximised. Whichever the
//! window is in is written, as it changes, to `window.txt` beside the saved
//! games, and the next game opens in it. A game nobody is at (pictures, a
//! script) has no window and is not touched.
//!
//! The start page keeps its own (Lexi 130: "If the start menu is full screen
//! when it closes open it in full screen the next time it opens"): F11 there
//! too, and its window's state in `start-page-window.txt`, apart from the
//! game's. Since the page and the game share one window (program.rs), the
//! program opens as the one it opens on was last left, and the window is not
//! changed as the program goes from one to the other: what it is left as is
//! kept for whichever is on screen.
//!
//! In fullscreen the strip the window's title bar took is the game's (Lexi 77):
//! the build at its left (version, branch and commit, Lexi 78), and a red × at its right that closes the game, as
//! the help card's Quit does, once asked (Lexi 80: a small card in the middle,
//! "Quit the game?", with Stay, Start page (Lexi 99) and Quit; Enter quits,
//! Escape stays). Everything
//! that hangs from the top of the screen (`HudTop`) moves down by the strip's
//! height while it shows.

use std::path::PathBuf;

use bevy::prelude::*;
use bevy::window::{Monitor, MonitorSelection, PrimaryWindow, WindowMode};

/// How the game's window stood.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kept {
    Windowed,
    Maximised,
    Fullscreen,
}

impl Kept {
    fn word(self) -> &'static str {
        match self {
            Kept::Windowed => "windowed",
            Kept::Maximised => "maximised",
            Kept::Fullscreen => "fullscreen",
        }
    }

    fn parse(s: &str) -> Option<Kept> {
        s.lines().map(str::trim).find_map(|l| match l {
            "windowed" => Some(Kept::Windowed),
            "maximised" => Some(Kept::Maximised),
            "fullscreen" => Some(Kept::Fullscreen),
            _ => None,
        })
    }
}

/// Whose window: the game's or the start page's, each kept in a file of its own.
#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Whose {
    Game,
    Page,
}

impl Whose {
    /// The file the window's state is kept in, beside the saved games.
    pub fn kept_at(self) -> PathBuf {
        crate::saves::folder().join(match self {
            Whose::Game => "window.txt",
            Whose::Page => "start-page-window.txt",
        })
    }
}

fn read(whose: Whose) -> Kept {
    std::fs::read_to_string(whose.kept_at()).ok().and_then(|s| Kept::parse(&s)).unwrap_or(Kept::Windowed)
}

fn write(whose: Whose, k: Kept) {
    let path = whose.kept_at();
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Err(e) = std::fs::write(&path, format!("How the game's window was last left. Delete this file to forget it.\n{}\n", k.word())) {
        eprintln!("the window's state could not be kept in {}: {e}", path.display());
    }
}

/// Whether a window of this size fills a monitor, as a maximised one does (its title bar and the
/// system's task bar take some of the height).
pub fn fills(window: UVec2, monitor: UVec2) -> bool {
    monitor.x > 0 && monitor.y > 0 && window.x as f32 >= 0.95 * monitor.x as f32 && window.y as f32 >= 0.82 * monitor.y as f32
}

/// The strip across the top in fullscreen, in logical pixels: about a window's title bar.
pub const STRIP: f32 = 30.0;

/// A part of the screen that hangs from its top: moved down by the strip in fullscreen. The
/// top it was given is kept the first time it is seen.
#[derive(Component, Default)]
pub struct HudTop(Option<f32>);

#[derive(Component)]
struct Strip;

/// The strip's ×, which asks first.
#[derive(Component)]
struct AskQuit;
/// The card that asks, and its Stay.
#[derive(Component)]
struct QuitCard;
#[derive(Component)]
struct StayButton;

/// For the program's one window, opened on `whose`: F11, and the window opened as that one was
/// last left. As the program goes between the menu and the game the window stays as it is, and
/// what it is left as is kept for the one on screen (`Whose` follows the state, program.rs).
pub fn plugin(app: &mut App, whose: Whose) {
    use crate::program::{AtMenu, Program};
    app.insert_resource(whose)
        .add_systems(PostStartup, restore)
        .add_systems(Update, (toggle, remember).chain())
        .add_systems(OnEnter(AtMenu), |mut w: ResMut<Whose>| *w = Whose::Page)
        .add_systems(OnEnter(Program::Playing), |mut w: ResMut<Whose>| *w = Whose::Game);
}

/// The game's part (main.rs `game_plugins`): in fullscreen, the strip with the build and the ×
/// that asks before the game is left. The page has its own Quit at its foot, so no strip.
pub fn game_plugin(app: &mut App) {
    app.add_systems(PostStartup, spawn_strip)
        .add_systems(Update, (strip, ask_quit).chain())
        // the card's keys before the Esc card and the note read them
        .add_systems(PreUpdate, quit_keys.after(bevy::input::InputSystems).after(crate::tips::escape).before(crate::ui::esc_card).before(crate::note::keys));
}

fn spawn_strip(mut commands: Commands, font: Res<crate::UiFont>) {
    let f = &font.0;
    commands
        .spawn((
            Node { position_type: PositionType::Absolute, left: Val::Px(0.0), right: Val::Px(0.0), top: Val::Px(0.0), height: Val::Px(STRIP), padding: UiRect::axes(Val::Px(14.0), Val::Px(0.0)), justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, ..default() },
            Visibility::Hidden,
            GlobalZIndex(60),
            Strip,
        ))
        .with_children(|s| {
            // the build: version, branch and commit (Lexi 78)
            s.spawn(crate::ui::text(f, &crate::build_line(), 13.0, crate::ui::INK));
            // the red ×: a click closes the game, saved as on any close (ui::help_buttons)
            #[allow(deprecated)]
            s.spawn((
                Node { width: Val::Px(30.0), height: Val::Px(22.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border_radius: BorderRadius::all(Val::Px(6.0)), ..default() },
                BackgroundColor(Color::srgb(0.78, 0.18, 0.16)),
                Interaction::default(),
                bevy::ui::FocusPolicy::Block,
                AskQuit,
            ))
            .with_children(|b| {
                b.spawn(crate::ui::text(f, "\u{00d7}", 17.0, Color::WHITE));
            });
        });
    // the card that asks, in the middle of the screen
    #[allow(deprecated)]
    commands
        .spawn((
            Node { position_type: PositionType::Absolute, left: Val::Px(0.0), right: Val::Px(0.0), top: Val::Px(0.0), bottom: Val::Px(0.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
            Visibility::Hidden,
            GlobalZIndex(70),
            QuitCard,
        ))
        .with_children(|w| {
            w.spawn(crate::ui::card(Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(10.0), padding: UiRect::axes(Val::Px(22.0), Val::Px(16.0)), border_radius: BorderRadius::all(Val::Px(14.0)), ..default() }))
                .insert((Interaction::default(), bevy::ui::FocusPolicy::Block))
                .with_children(|c| {
                    c.spawn(crate::ui::text(f, "Quit the game?", 18.0, crate::ui::INK));
                    c.spawn(crate::ui::text(f, "It is saved as it closes.", 13.5, crate::ui::MUTED));
                    c.spawn(Node { justify_content: JustifyContent::End, column_gap: Val::Px(8.0), ..default() }).with_children(|row| {
                        crate::ui::small_button(row, f, "Stay", StayButton);
                        // or back to the start page, the game saved as it closes (Lexi 99)
                        crate::ui::small_button(row, f, "Start page", crate::start_page::OpenStartPage);
                        crate::ui::small_button(row, f, "Quit", crate::ui::QuitGame);
                    });
                });
        });
}

/// The strip's × opens the card that asks; its Stay shuts it (its Quit is the help card's).
#[allow(deprecated)]
fn ask_quit(ask: Query<&Interaction, (Changed<Interaction>, With<AskQuit>)>, stay: Query<&Interaction, (Changed<Interaction>, With<StayButton>)>, mut card: Query<&mut Visibility, With<QuitCard>>) {
    let open = ask.iter().any(|i| *i == Interaction::Pressed);
    let shut = stay.iter().any(|i| *i == Interaction::Pressed);
    if open || shut {
        for mut v in &mut card {
            v.set_if_neq(if open { Visibility::Inherited } else { Visibility::Hidden });
        }
    }
}

/// While the card asks, Enter quits and Escape stays, and no other key is seen.
fn quit_keys(mut keys: ResMut<ButtonInput<KeyCode>>, mut card: Query<&mut Visibility, With<QuitCard>>, mut exit: MessageWriter<AppExit>) {
    let Ok(mut v) = card.single_mut() else { return };
    if *v == Visibility::Hidden {
        return;
    }
    if keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::NumpadEnter) {
        exit.write(AppExit::Success);
    } else if keys.just_pressed(KeyCode::Escape) {
        *v = Visibility::Hidden;
    }
    keys.reset_all();
}

/// In fullscreen the strip shows and everything that hangs from the top moves down by it.
fn strip(windows: Query<&Window, With<PrimaryWindow>>, mut bar: Query<&mut Visibility, With<Strip>>, mut parts: Query<(&mut Node, &mut HudTop), Without<Strip>>) {
    let Ok(w) = windows.single() else { return };
    let full = w.mode != WindowMode::Windowed;
    for mut v in &mut bar {
        v.set_if_neq(if full { Visibility::Inherited } else { Visibility::Hidden });
    }
    let inset = if full { STRIP } else { 0.0 };
    for (mut n, mut base) in &mut parts {
        let b = *base.0.get_or_insert(match n.top {
            Val::Px(t) => t,
            _ => 0.0,
        });
        if n.top != Val::Px(b + inset) {
            n.top = Val::Px(b + inset);
        }
    }
}

/// The window opens as it was last left.
fn restore(whose: Res<Whose>, mut windows: Query<&mut Window, With<PrimaryWindow>>) {
    let Ok(mut w) = windows.single_mut() else { return };
    match read(*whose) {
        Kept::Fullscreen => w.mode = WindowMode::BorderlessFullscreen(MonitorSelection::Current),
        Kept::Maximised => w.set_maximized(true),
        Kept::Windowed => {}
    }
}

/// F11 puts the window in fullscreen and takes it out again (not while a note or a name is typed).
fn toggle(keys: Res<ButtonInput<KeyCode>>, mut windows: Query<&mut Window, With<PrimaryWindow>>, note: Option<Res<crate::note::NoteLine>>) {
    if !keys.just_pressed(KeyCode::F11) || note.is_some_and(|n| n.open()) {
        return;
    }
    let Ok(mut w) = windows.single_mut() else { return };
    w.mode = match w.mode {
        WindowMode::Windowed => WindowMode::BorderlessFullscreen(MonitorSelection::Current),
        _ => WindowMode::Windowed,
    };
}

/// The window's state written as it changes: once it has held for a second, so the frames of a
/// resize are not taken for it, and not in the first two seconds, while the window is still
/// being put as it was.
fn remember(whose: Res<Whose>, windows: Query<&Window, With<PrimaryWindow>>, monitors: Query<&Monitor>, time: Res<Time>, mut last: Local<Option<Kept>>, mut seen: Local<Option<(Kept, f32)>>) {
    let now = time.elapsed_secs();
    let Ok(w) = windows.single() else { return };
    let kept = if w.mode != WindowMode::Windowed {
        Kept::Fullscreen
    } else if monitors.iter().any(|m| fills(w.physical_size(), UVec2::new(m.physical_width, m.physical_height))) {
        Kept::Maximised
    } else {
        Kept::Windowed
    };
    if now < 2.0 {
        if last.is_none() {
            *last = Some(read(*whose));
        }
        return;
    }
    match *seen {
        Some((k, since)) if k == kept => {
            if now - since >= 1.0 && *last != Some(kept) {
                write(*whose, kept);
                *last = Some(kept);
            }
        }
        _ => *seen = Some((kept, now)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_kept_reads_back_and_a_full_window_counts_as_maximised() {
        for k in [Kept::Windowed, Kept::Maximised, Kept::Fullscreen] {
            assert_eq!(Kept::parse(&format!("How the game's window was last left.\n{}\n", k.word())), Some(k));
        }
        assert_eq!(Kept::parse("nothing"), None);
        // a maximised window on a 1920 by 1080 monitor, its title and the task bar taking 70
        assert!(fills(UVec2::new(1920, 1010), UVec2::new(1920, 1080)));
        assert!(!fills(UVec2::new(1600, 1000), UVec2::new(1920, 1080)));
    }
}
