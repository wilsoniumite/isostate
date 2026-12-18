//! One window (docs/designs/front-door.md, piece 1): the menu, the Loading and
//! the game are states of one program (src/program.rs), and going from one to
//! another starts nothing and closes nothing. This plays the real program
//! with `--script`, which draws with no window and so needs a graphics
//! adapter: it is left out of a plain `cargo test`.
//!
//! ```text
//! cargo test -p isostate-viewer --profile work --test one_window -- --ignored --test-threads 1
//! ```
//!
//! No clock is read. The script's `rounds` waits for each state by what is on
//! screen (the page up and the last game's save written, the game's year on
//! screen and settled), and stops a stage only after many thousands of
//! frames, which is a hang and not a slow machine. The saves go to a folder
//! of the test's own; the planets to where the core's tests keep them.

use std::process::{Command, Stdio};

#[test]
#[ignore = "plays the game with --script, which needs a graphics adapter: run with -- --ignored --test-threads 1"]
fn ten_rounds_of_menu_game_menu_leave_the_memory_where_the_second_left_it() {
    let root = std::env::var_os("ISOSTATE_TEST_DIR").filter(|v| !v.is_empty()).map_or_else(std::env::temp_dir, std::path::PathBuf::from);
    let saves = root.join(format!("isostate-one-window-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&saves);
    std::fs::create_dir_all(&saves).unwrap();
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_isostate-viewer"));
    if std::env::var_os("ISOSTATE_GLOBE_CACHE").is_none_or(|d| d.is_empty()) {
        cmd.env("ISOSTATE_GLOBE_CACHE", std::env::temp_dir().join("isostate-globe-tests"));
    }
    let out = cmd
        .args(["--new", "--seed", "7", "--script", "settle;rounds:10"])
        // never the player's own folder
        .env("ISOSTATE_SAVES", &saves)
        .stdin(Stdio::null())
        .output()
        .expect("the viewer starts");
    let (said, err) = (String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    let _ = std::fs::remove_dir_all(&saves);
    // (no second program: the program ends once, with every round in it)
    let rounds = said.lines().filter(|l| l.starts_with("script: round ")).count();
    assert!(out.status.success() && rounds == 10, "ended with {} after {rounds} rounds:\n{said}\n{err}", out.status);
    assert!(said.contains("script: rounds: the memory taken after round 10"), "{said}");
}
