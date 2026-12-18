//! No tests of its own: two ways for a test to have a game again.
//!
//! - `opened`: the game saved in a file and opened, as the player's saves are
//!   (`save::write_file`, `save::open_file`). Nothing is played.
//! - `given`: the game's orders given again, each in the month it was first
//!   carried out, on a game begun as it was. The game no longer does this
//!   (since 18 December 2026 a save is the whole state); it stays here for the
//!   tests that hold that the same orders on the same land make the same game.
//!
//! tests/globeland.rs, a program of its own, has this file as a module too.

use isostate_core::save::{self, Game};

/// `g` written to a file of its own and opened again, in the month it was left.
pub fn opened(g: &Game) -> Game {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!("isostate-again-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("game.isosave");
    save::write_file(&path, g, "again", false, None, 0, &Default::default()).unwrap();
    let (head, again, _) = save::open_file(&path).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!((head.year, head.month), (g.last_year(), g.month), "the save opens where it was made");
    again
}

/// The orders `g` carried out, given again on `begun`, a game begun as `g` was
/// and not yet played, each where `g` first carried it out, up to the month `g`
/// stands at; and the orders that wait in `g` put back to wait. Every order is
/// carried out again: one refused fails the test.
pub fn given(mut begun: Game, g: &Game) -> Game {
    assert!(begun.orders.is_empty() && begun.waiting.is_empty() && begun.sim.t == 0 && begun.month == 0, "a game begun and not played");
    let until = (g.last_year(), g.month);
    let mut next = 0;
    loop {
        // the orders carried out at this point of the calendar, at a turn
        // before its works that waited (`Game::give` settles them first)
        while next < g.orders.len() && (g.orders[next].year, g.orders[next].month) <= (begun.last_year(), begun.month) {
            let order = g.orders[next].order.clone();
            next += 1;
            if let Err(why) = save::carry_out(&mut begun.sim, &order) {
                panic!("an order carried out in the game is refused given again: {why}: {order:?}");
            }
            begun.orders.push(save::Given { year: begun.last_year(), month: begun.month, order });
        }
        if (begun.last_year(), begun.month) >= until {
            break;
        }
        begun.month().unwrap();
    }
    assert_eq!(next, g.orders.len(), "every order is given again");
    begun.waiting = g.waiting.clone();
    begun
}
