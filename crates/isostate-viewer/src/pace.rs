//! Fewer frames drawn (Lexi 109, from her branch measured against `main` on 3 December 2026:
//! "Draw only when something changes"; and the backlog's item for version 0.3.0, from the laptop
//! that lost its graphics device after eleven minutes of 0.1.0: "a frame cap (30, 60, the screen's
//! own) as an argument and as a setting; fewer frames drawn while the game is paused or its window
//! is not in front").
//!
//! The game drew a frame as often as the screen took one, 144 a second on a fast screen, paused or
//! not, and kept drawing behind other windows. Now it keeps to a pace:
//!
//! - **a cap** the player chooses: 30 or 60 a second, or the screen's own (as before). 60 unless
//!   chosen otherwise. It is chosen on the help card (H or Esc), kept in `frames.txt` beside the
//!   saved games, and `--fps 30|60|screen` sets it for one run without keeping it;
//! - **30 a second while nothing moves under the player's hand**: the clock stopped, no run on
//!   under way, and no key, button, wheel or pointer touched for two seconds. The water, the
//!   trains, the carts and the boats still move, a little less smoothly; the first touch brings
//!   the cap back at once;
//! - **10 a second while the window is not in front**, whatever else is so, the clock going on as
//!   it was, since it goes by the time passed and not by the frames.
//!
//! Nothing here is used where nobody is at the game (pictures, a script, a recorder's plan): they
//! go at the pace they always went.
//!
//! The pause is taken at the head of each frame, before the frame recorder's first stamp
//! (frames.rs), so a frame's own work is measured as it was and the pause shows only in the time
//! from one frame to the next. The frames are due a whole period apart, counted from when the last
//! was due and not from when it began, so a sleep that wakes a little late does not slow the pace.

// see the note at the top of ui.rs
#![allow(deprecated)]

use std::path::PathBuf;
use std::time::{Duration, Instant};

use bevy::ecs::schedule::ScheduleLabel;
use bevy::input::keyboard::KeyboardInput;
use bevy::input::mouse::{MouseButtonInput, MouseMotion, MouseWheel};
use bevy::prelude::*;
use bevy::window::{CursorMoved, PrimaryWindow};

/// The most frames a second the player allows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cap {
    Thirty,
    Sixty,
    /// as many as the screen takes (it waits for the screen: vsync)
    Screen,
}

impl Cap {
    pub const ALL: [Cap; 3] = [Cap::Thirty, Cap::Sixty, Cap::Screen];

    /// The word for it in `frames.txt` and after `--fps`.
    pub fn word(self) -> &'static str {
        match self {
            Cap::Thirty => "30",
            Cap::Sixty => "60",
            Cap::Screen => "screen",
        }
    }

    /// What its chip on the help card says.
    pub fn label(self) -> &'static str {
        match self {
            Cap::Thirty => "30",
            Cap::Sixty => "60",
            Cap::Screen => "As the screen",
        }
    }

    pub fn parse(s: &str) -> Option<Cap> {
        s.lines().map(str::trim).find_map(|l| match l.to_ascii_lowercase().as_str() {
            "30" => Some(Cap::Thirty),
            "60" => Some(Cap::Sixty),
            "screen" => Some(Cap::Screen),
            _ => None,
        })
    }

    /// Frames a second, or none for the screen's own.
    pub fn fps(self) -> Option<f64> {
        match self {
            Cap::Thirty => Some(30.0),
            Cap::Sixty => Some(60.0),
            Cap::Screen => None,
        }
    }
}

impl Default for Cap {
    fn default() -> Self {
        Cap::Sixty
    }
}

/// Frames a second while nothing moves under the player's hand.
pub const STILL_FPS: f64 = 30.0;
/// Frames a second while the window is not in front.
pub const BEHIND_FPS: f64 = 10.0;
/// How long after the last touch, in seconds, a stopped game counts as still.
pub const STILL_AFTER: f32 = 2.0;

/// How many frames a second to draw, or none for as many as the screen takes: `lively` while the
/// clock goes or a run on is under way, `untouched` the seconds since a key, a button, the wheel or
/// the pointer was last used, `in_front` whether the window has the keyboard.
pub fn rate(cap: Cap, lively: bool, untouched: f32, in_front: bool) -> Option<f64> {
    let at_most = |fps: f64| Some(cap.fps().map_or(fps, |c| c.min(fps)));
    if !in_front {
        at_most(BEHIND_FPS)
    } else if !lively && untouched >= STILL_AFTER {
        at_most(STILL_FPS)
    } else {
        cap.fps()
    }
}

/// When the frame after one that began at `began` is due: a period after this one was due, so the
/// pace holds though each sleep wakes a little late; or, if this one was more than a period late
/// (a long frame, or the pace just changed), a period after it began.
pub fn next_due(due: Option<Instant>, began: Instant, period: Duration) -> Instant {
    match due {
        Some(d) if began.saturating_duration_since(d) < period => d + period,
        _ => began + period,
    }
}

/// The pace kept, and what it is kept by.
#[derive(Resource)]
pub struct Pace {
    pub cap: Cap,
    /// the clock goes, or a run on is under way (main.rs says, each frame)
    pub lively: bool,
    /// when a key, a button, the wheel or the pointer was last used
    touched: Instant,
    /// when the next frame is due
    due: Option<Instant>,
    /// the rate the last frame was held to (none: the screen's own)
    pub now: Option<f64>,
    /// how long the pause before this frame was, in milliseconds (the F3 strip leaves it out, so
    /// a frame held back is not shown as a slow one: frames.rs)
    pub paused_ms: f32,
}

impl Pace {
    pub fn new(cap: Cap) -> Pace {
        Pace { cap, lively: false, touched: Instant::now(), due: None, now: cap.fps(), paused_ms: 0.0 }
    }
}

/// The schedule the pause is taken in, at the head of the frame.
#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
struct Pause;

/// The file the cap is kept in, beside the saved games.
pub fn kept_at() -> PathBuf {
    crate::saves::folder().join("frames.txt")
}

/// The cap as last chosen, or 60.
pub fn kept() -> Cap {
    std::fs::read_to_string(kept_at()).ok().and_then(|s| Cap::parse(&s)).unwrap_or_default()
}

fn keep(cap: Cap) {
    let path = kept_at();
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let text = format!("The most frames a second the game draws: 30, 60 or screen (as many as the screen takes). Chosen on the help card; delete this file for 60.\n{}\n", cap.word());
    if let Err(e) = std::fs::write(&path, text) {
        eprintln!("the frame cap could not be kept in {}: {e}", path.display());
    }
}

/// The pace, from `cap` (an `--fps` for this run) or as last kept, and the help card's chips. Only
/// a game or a start page with somebody at its window (`attended`) is held to it: one nobody is
/// at has the chips, for its pictures, and goes at its own pace, as does a window a recorder's
/// plan drives (frames.rs), which measures the frames as they come.
pub fn plugin(app: &mut App, cap: Option<Cap>, attended: bool) {
    app.insert_resource(Pace::new(cap.unwrap_or_else(kept)));
    app.add_systems(Update, chips);
    if !attended || std::env::var("ISOSTATE_FRAMES_PLAN").is_ok_and(|s| !s.is_empty()) {
        return;
    }
    app.world_mut().resource_mut::<bevy::app::MainScheduleOrder>().labels.insert(0, Pause.intern());
    app.add_systems(Pause, (touches, pause).chain());
}

/// The frame's schedules run their systems one after another, on the main thread, rather than
/// handed out among the processor's threads (Lexi, 3 December 2026: "go for it", on making the
/// interface's share of a frame lighter). The game has some 170 systems in `Update` and 140 in
/// `PostUpdate`, nearly all of them a few microseconds' work, and handing each out and waiting for
/// it cost more than it saved: on island 39 the game's side of a frame took 10.2 ms one after
/// another where it took 15.6 handed out (Update 4.9 against 7.8, PostUpdate 4.3 against 5.9; the
/// frame recorder's medians, a run of each). What is heavy within a system still goes out among the
/// threads as before: Bevy's own work over many things (the transforms, what each camera sees) and
/// the year's scenery built off the main thread. `ISOSTATE_SYSTEMS=threaded` hands them out again,
/// to measure against.
pub fn in_turn(app: &mut App) {
    if std::env::var("ISOSTATE_SYSTEMS").is_ok_and(|s| s == "threaded") {
        return;
    }
    use bevy::ecs::schedule::SingleThreadedExecutor;
    for label in [First.intern(), PreUpdate.intern(), Update.intern(), PostUpdate.intern(), Last.intern()] {
        app.edit_schedule(label, |s| {
            s.set_executor(SingleThreadedExecutor::new());
        });
    }
}

/// Any key, button, turn of the wheel or move of the pointer since the last frame.
fn touches(mut pace: ResMut<Pace>, mut keys: MessageReader<KeyboardInput>, mut buttons: MessageReader<MouseButtonInput>, mut wheel: MessageReader<MouseWheel>, mut motion: MessageReader<MouseMotion>, mut cursor: MessageReader<CursorMoved>) {
    let touched = keys.read().count() + buttons.read().count() + wheel.read().count() + motion.read().count() + cursor.read().count() > 0;
    if touched {
        pace.touched = Instant::now();
    }
}

/// The pause before a frame, as long as the pace asks.
fn pause(mut pace: ResMut<Pace>, windows: Query<&Window, With<PrimaryWindow>>) {
    let in_front = windows.iter().next().is_none_or(|w| w.focused);
    let now = Instant::now();
    let fps = rate(pace.cap, pace.lively, now.duration_since(pace.touched).as_secs_f32(), in_front);
    if fps != pace.now {
        // a new pace counts from now
        pace.due = None;
        pace.now = fps;
    }
    pace.paused_ms = 0.0;
    let Some(fps) = fps else {
        pace.due = None;
        return;
    };
    if let Some(due) = pace.due {
        if due > now {
            std::thread::sleep(due - now);
        }
    }
    let began = Instant::now();
    pace.paused_ms = began.duration_since(now).as_secs_f32() * 1000.0;
    pace.due = Some(next_due(pace.due, began, Duration::from_secs_f64(1.0 / fps)));
}

/// A chip of the help card that sets the cap.
#[derive(Component)]
pub struct CapChip(pub Cap);

/// The help card's row: "Frames a second" and a chip for each cap.
pub fn row(p: &mut ChildSpawnerCommands, f: &Handle<Font>) {
    use crate::ui::{button_node, text, INK};
    p.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(12.0), margin: UiRect::top(Val::Px(6.0)), ..default() }).with_children(|row| {
        row.spawn(Node { width: Val::Px(120.0), justify_content: JustifyContent::End, ..default() }).with_children(|w| {
            w.spawn(text(f, "Frames a second", 13.5, crate::ui::MUTED));
        });
        row.spawn(Node { column_gap: Val::Px(6.0), align_items: AlignItems::Center, ..default() }).with_children(|chips| {
            for cap in Cap::ALL {
                chips.spawn((button_node(10.0, 4.0), BackgroundColor(crate::ui::BTN), Interaction::default(), bevy::ui::FocusPolicy::Block, CapChip(cap))).with_children(|b| {
                    b.spawn(text(f, cap.label(), 13.0, INK));
                });
            }
            chips.spawn(text(f, "fewer while the clock is stopped and nothing is touched, and behind other windows", 12.5, crate::ui::MUTED));
        });
    });
}

/// A chip pressed sets the cap and keeps it; the chosen one is inked.
fn chips(mut pace: Option<ResMut<Pace>>, q: Query<(&CapChip, &Interaction, &Children, Entity)>, mut bgs: Query<&mut BackgroundColor>, mut cols: Query<&mut TextColor>) {
    use crate::ui::{BTN, BTN_DOWN, BTN_HOVER, INK};
    let Some(pace) = pace.as_mut() else { return };
    for (chip, i, _, _) in &q {
        if *i == Interaction::Pressed && pace.cap != chip.0 {
            pace.cap = chip.0;
            keep(chip.0);
        }
    }
    for (chip, i, children, e) in &q {
        let on = pace.cap == chip.0;
        if let Ok(mut bg) = bgs.get_mut(e) {
            let want = if on {
                INK
            } else {
                match i {
                    Interaction::Pressed => BTN_DOWN,
                    Interaction::Hovered => BTN_HOVER,
                    Interaction::None => BTN,
                }
            };
            if bg.0 != want {
                bg.0 = want;
            }
        }
        for c in children.iter() {
            if let Ok(mut tc) = cols.get_mut(c) {
                let want = if on { Color::WHITE } else { INK };
                if tc.0 != want {
                    tc.0 = want;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pace_is_the_cap_while_the_game_goes_and_less_while_it_stands_or_is_behind() {
        // the clock going, or touched a moment ago: the cap
        assert_eq!(rate(Cap::Sixty, true, 100.0, true), Some(60.0));
        assert_eq!(rate(Cap::Thirty, false, 0.5, true), Some(30.0));
        assert_eq!(rate(Cap::Screen, false, 0.5, true), None);
        // stopped and untouched for two seconds: 30, or the cap if it is lower
        assert_eq!(rate(Cap::Sixty, false, 2.5, true), Some(30.0));
        assert_eq!(rate(Cap::Thirty, false, 2.5, true), Some(30.0));
        assert_eq!(rate(Cap::Screen, false, 2.5, true), Some(STILL_FPS));
        // behind other windows: 10 whatever else is so
        assert_eq!(rate(Cap::Screen, true, 0.0, false), Some(10.0));
        assert_eq!(rate(Cap::Sixty, false, 9.0, false), Some(10.0));
    }

    #[test]
    fn a_frame_is_due_a_period_after_the_last_was_due_unless_it_ran_late() {
        let t0 = Instant::now();
        let p = Duration::from_millis(20);
        // the first frame: a period after it began
        assert_eq!(next_due(None, t0, p), t0 + p);
        // a sleep that woke 3 ms late: still a period after the last was due, so the pace holds
        assert_eq!(next_due(Some(t0), t0 + Duration::from_millis(3), p), t0 + p);
        // a frame more than a period late: counted again from when it began
        assert_eq!(next_due(Some(t0), t0 + Duration::from_millis(50), p), t0 + Duration::from_millis(70));
    }

    #[test]
    fn the_cap_reads_as_it_is_written() {
        for cap in Cap::ALL {
            assert_eq!(Cap::parse(&format!("a line said first\n{}\n", cap.word())), Some(cap));
        }
        assert_eq!(Cap::parse("SCREEN"), Some(Cap::Screen));
        assert_eq!(Cap::parse("144"), None);
    }

    /// An app whose frames come as fast as they can, held to 60 a second: in half a second it
    /// draws never more than 31 frames, no pause it asks for is longer than a period, and, when
    /// the machine held the app back for less than a fifth of the half second, at least 20.
    /// A busy machine only lowers the count, which the wall clock cannot tell from a pace that
    /// held too long: at the gates of 4 December it read 18, 15 and 1 frames. So the low bound is
    /// read only where the time the pace did not ask for (the frames' work and the machine's
    /// holding) was under 100 ms (15 to 30 ms on a quiet machine), and the pace's own asks are
    /// held to a period each.
    #[test]
    fn an_app_held_to_sixty_draws_sixty_a_second() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).add_plugins(bevy::input::InputPlugin).add_message::<CursorMoved>();
        app.insert_resource(Pace::new(Cap::Sixty));
        app.world_mut().resource_mut::<Pace>().lively = true;
        app.world_mut().resource_mut::<bevy::app::MainScheduleOrder>().labels.insert(0, Pause.intern());
        app.add_systems(Pause, (touches, pause).chain());
        let period = Duration::from_secs_f64(1.0 / 60.0);
        let t0 = Instant::now();
        let mut frames = 0;
        let mut asked = Duration::ZERO;
        while t0.elapsed() < Duration::from_millis(500) {
            // the pause the next frame will ask for, read a moment before it does: never shorter
            let ask = app.world().resource::<Pace>().due.map_or(Duration::ZERO, |d| d.saturating_duration_since(Instant::now()));
            assert!(ask <= period, "a pause of {ask:?} asked, more than a period");
            asked += ask;
            app.update();
            frames += 1;
        }
        let held = t0.elapsed().saturating_sub(asked);
        assert!(frames <= 31, "{frames} frames in half a second");
        if held < Duration::from_millis(100) {
            assert!(frames >= 20, "{frames} frames in half a second, the pace asked {asked:?} of it");
        }
    }
}
