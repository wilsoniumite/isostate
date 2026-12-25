//! Isolated State, the game with a person in front of it.
//!
//! ```text
//! settings and words ─► window ─► pictures, until somebody leaves ─► the game is kept
//!                          └─ something breaks ─► written down, the game kept, the player told
//! ```

// A game opens a window and no terminal beside it. While it is being worked on the
// terminal stays, because the log is read there.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use app::{carried, fault, kept, window::Program};
use game::Shelf;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::process::ExitCode;
use ui::Words;
use winit::event_loop::EventLoop;

#[cfg(not(plain_memory))]
#[global_allocator]
static MEMORY: app::memory::Memory = app::memory::Memory;

fn main() -> ExitCode {
    let shelf = Shelf::usual();
    let folder = shelf.folder.clone();
    let mut log = fault::Log::open(&folder);
    fault::watch(&folder);
    log.line(&format!("Isolated State {} begins; it keeps everything in {}", env!("CARGO_PKG_VERSION"), folder.display()));

    let (settings, trouble) = kept::fetch(&folder);
    if let Some(trouble) = trouble { log.line(&trouble); }
    // A language whose file is gone or cannot be read gives way to the first one.
    let fetched = carried::words_of(&settings.language, &folder).or_else(|why| {
        log.line(&format!("the language \"{}\" cannot be read: {why}", settings.language));
        carried::words("en")
    });
    let words = match fetched {
        Ok(words) => words,
        // Without words there is nothing to say it with but this.
        Err(why) => {
            fault::tell(&Words::default(), &format!("The words of the game cannot be read: {why}"));
            return ExitCode::FAILURE;
        }
    };

    let events = match EventLoop::new() {
        Ok(events) => events,
        Err(why) => {
            log.line(&format!("no window can be opened: {why}"));
            fault::tell(&words, &fault::say(&words, "app.no_window", &[&why.to_string()]));
            return ExitCode::FAILURE;
        }
    };

    let mut program = Program::new(shelf, settings, words.clone(), log);
    let ran = catch_unwind(AssertUnwindSafe(|| events.run_app(&mut program)));
    let trouble = program.trouble.take();
    // The game lives on threads of its own and is whole even when a picture was not. So it
    // is kept in either case, and a second fault on the way does not hide the first.
    let kept = catch_unwind(AssertUnwindSafe(|| program.end())).is_ok();

    match ran {
        Ok(Ok(())) if trouble.is_none() && kept => ExitCode::SUCCESS,
        Ok(Ok(())) if trouble.is_none() => {
            tell_of_a_fault(&words, false);
            ExitCode::FAILURE
        }
        Ok(ended) => {
            let body = trouble.or_else(|| ended.err().map(|e| fault::say(&words, "app.no_window", &[&e.to_string()]))).unwrap_or_default();
            fault::tell(&words, &body);
            ExitCode::FAILURE
        }
        Err(_) => {
            tell_of_a_fault(&words, kept);
            ExitCode::FAILURE
        }
    }
}

/// What the player can do about it: begin again and choose Continue. The file is for
/// whoever mends it.
fn tell_of_a_fault(words: &Words, kept: bool) {
    let file = fault::written().map_or_else(|| "?".to_string(), |p| p.display().to_string());
    fault::tell(words, &fault::say(words, if kept { "app.fault.kept" } else { "app.fault.not_kept" }, &[&file]));
}
