//! The game's window remembered (Lexi's note 59, on her branch `contrib/lexi`:
//! "remember whether the game (start menu excluded) was fullscreen and if so
//! start it in that mode next time the game opens").
//!
//! The game had no fullscreen of its own, so a window "full screen" was one
//! maximised by the system. Both are kept now: **F11** puts the game in
//! fullscreen (borderless, on the monitor it is on) and takes it out again,
//! and a window that fills its monitor counts as maximised. Whichever the
//! window is in is written, as it changes, to `window.txt` beside the saved
//! games, and the next game opens in it. The start page keeps its own window
//! and is not touched; nor is a game nobody is at (pictures, a script), which
//! has no window.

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

/// The file the window's state is kept in, beside the saved games.
pub fn kept_at() -> PathBuf {
    crate::saves::folder().join("window.txt")
}

fn read() -> Kept {
    std::fs::read_to_string(kept_at()).ok().and_then(|s| Kept::parse(&s)).unwrap_or(Kept::Windowed)
}

fn write(k: Kept) {
    let path = kept_at();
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

/// For a game with somebody at its window.
pub fn plugin(app: &mut App) {
    app.add_systems(PostStartup, restore).add_systems(Update, (toggle, remember).chain());
}

/// The window opens as it was last left.
fn restore(mut windows: Query<&mut Window, With<PrimaryWindow>>) {
    let Ok(mut w) = windows.single_mut() else { return };
    match read() {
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
fn remember(windows: Query<&Window, With<PrimaryWindow>>, monitors: Query<&Monitor>, time: Res<Time>, mut last: Local<Option<Kept>>, mut seen: Local<Option<(Kept, f32)>>) {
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
        *last = Some(read());
        return;
    }
    match *seen {
        Some((k, since)) if k == kept => {
            if now - since >= 1.0 && *last != Some(kept) {
                write(kept);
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
