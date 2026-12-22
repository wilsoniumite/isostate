//! A planet begun ahead of being asked for. Kept out of `planet.rs`, whose
//! code is part of the planet's key (`maker.rs`): every planet kept would be
//! made again for a change there. So it is written with what `planet.rs`
//! gives everyone: the turn at making (`making_turn`), the hand
//! (`whole_in_hand`, `give_to_hand`) and the planet's name.

use std::sync::Mutex;

use super::{give_to_hand, making_turn, planet_name, whole_in_hand, GlobeParams};

/// The planet being made ahead (`make_ahead`), by its name, while it is, and whether its making
/// has begun (false while it waits for its turn behind another).
static AHEAD: Mutex<Option<(String, bool)>> = Mutex::new(None);

/// Begin making the planet of island `seed` under the knobs `g` on a thread of
/// its own, behind the window's (`threads::behind`), and give it to the hand
/// when it is made (`give_to_hand`, which keeps it where holding is on). The
/// planet's own view asks for it when a region is picked on a globe read from
/// its file, which has no planet behind it: the region is laid flat from the
/// planet in hand, so the longer the player looks at the globe, the less of the
/// planet's making is left when Start here is pressed (`area` waits for the
/// turn and finds it in hand). Until 21 December 2026 the planet was begun only
/// then: 114 s on the loading screen for a region picked away from the game's
/// own (the playtest of that day). Nothing is begun where the planet is in hand
/// already, or another is being made ahead.
pub fn make_ahead(seed: u64, g: &GlobeParams) {
    if g.frozen.is_some() || whole_in_hand(seed, g).is_some() {
        return;
    }
    let (Ok(name), Ok(s)) = (planet_name(seed, g), g.settings()) else { return };
    {
        let Ok(mut a) = AHEAD.lock() else { return };
        if a.is_some() {
            return;
        }
        *a = Some((name, false));
    }
    let g = g.clone();
    let begun = std::thread::Builder::new().name("the planet, ahead".into()).spawn(move || {
        crate::threads::behind();
        {
            let _turn = making_turn();
            if whole_in_hand(seed, &g).is_none() {
                isostate_globe::progress::say("the plates");
                if let Ok(mut a) = AHEAD.lock()
                    && let Some(a) = a.as_mut()
                {
                    a.1 = true;
                }
                let p = isostate_globe::make(seed, &s);
                isostate_globe::progress::say("the rivers' wear");
                let w = isostate_globe::wear(&p);
                give_to_hand(seed, &g, std::sync::Arc::new((p, w)));
                isostate_globe::progress::say("");
            }
        }
        if let Ok(mut a) = AHEAD.lock() {
            *a = None;
        }
    });
    if begun.is_err()
        && let Ok(mut a) = AHEAD.lock()
    {
        *a = None;
    }
}

/// The planet being made ahead (`make_ahead`), by its name (`planet_name`), and whether its making
/// has begun: what the program says of a making (`progress::now`) is this planet's only then.
pub fn making_ahead() -> Option<(String, bool)> {
    AHEAD.lock().ok().and_then(|a| a.clone())
}
