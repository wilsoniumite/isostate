//! Credits. They say plainly what an AI model did in the making of the game, and hold the
//! licences of what other people made.

use super::{State, place};
use crate::act::Act;
use crate::parts::*;
use ui::{El, Place};

/// Each has a heading `credits.<key>` and lines `credits.<key>.1` and so on.
const PARTS: [&str; 10] = ["design", "living", "drawn", "ai", "paper", "thunen", "sources", "libraries", "letters", "sounds"];

pub(crate) fn places(st: &State) -> Vec<Place<Act>> {
    let mut out = Vec::new();
    for part in PARTS {
        let key = format!("credits.{part}");
        if !st.words.has(&key) { continue; }
        out.push(heading(st.w(&key)));
        for n in 1.. {
            let line = format!("{key}.{n}");
            if !st.words.has(&line) { break; }
            out.push(body(st.w(&line)));
        }
        out.push(El::Space(6.0));
    }
    let page = column(10.0, vec![row(8.0, vec![button(st.w("back"), Act::Close), fill(title(st.w("start.credits")))]), fill(scroll("credits", column(5.0, out)))]);
    vec![place(st.middle(620.0 * st.settings.text.clamp(1.0, 2.0).sqrt(), 620.0), panel(page))]
}
