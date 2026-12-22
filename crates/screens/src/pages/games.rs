//! Kept games: each with its name, planet, date, people and when it was kept. A game keeps
//! itself; here one is gone on with, copied or thrown away.

use super::{State, place};
use crate::act::Act;
use crate::parts::*;
use base::*;
use ui::{El, Place, TextLook};

pub(crate) fn places(st: &State) -> Vec<Place<Act>> {
    let k = st.settings.text.clamp(1.0, 2.0);
    let mut out = vec![row(8.0, vec![button(st.w("back"), Act::Close), fill(title(st.w("games.title")))])];
    let trouble = st.typed("games.trouble");
    if !trouble.is_empty() { out.push(El::Text { text: st.w(trouble), look: TextLook::Bad }); }
    if st.games.is_empty() { out.push(small(st.w("games.none"))); }
    let list = st.games.iter().map(|g| {
        let about = Said::new("games.about").with(Arg::Name(g.planet.clone())).with(Arg::Number(f64::from(g.people), Unit::Count));
        let drop = Act::Sure(Box::new(Act::DeleteGame(g.path.clone())), Said::new("games.delete.sure").with(Arg::Name(g.name.clone())));
        El::Panel { pad: 10.0, kid: Box::new(row(10.0, vec![
            fill(column(2.0, vec![
                heading(g.name.clone()),
                row(10.0, vec![body(st.words.date(g.day)), small(st.say(&about))]),
                faint(st.say(&ago(g.kept))),
            ])),
            button(st.w("games.go_on"), Act::LoadGame(g.path.clone())),
            mark(st.icons.find("copy"), 18.0, Act::CopyGame(g.path.clone()), tip("games.copy")),
            mark(st.icons.find("delete"), 18.0, drop, tip("games.delete")),
        ])) }
    });
    out.push(fill(scroll("games", column(8.0, list.collect()))));
    vec![place(st.middle(640.0 * k.sqrt(), 620.0), panel(column(10.0, out)))]
}

/// "Kept two hours ago".
fn ago(kept: u64) -> Said {
    #[allow(clippy::disallowed_methods)]
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(kept, |d| d.as_secs());
    let minutes = now.saturating_sub(kept) as f64 / 60.0;
    let so_many = |word: &'static str, n: f64| Said::new(word).with(Arg::Number(n.floor().max(1.0), Unit::Count));
    if minutes < 2.0 { Said::new("games.kept.now") } else if minutes < 120.0 { so_many("games.kept.minutes", minutes) } else if minutes < 60.0 * 48.0 { so_many("games.kept.hours", minutes / 60.0) } else { so_many("games.kept.days", minutes / 60.0 / 24.0) }
}
