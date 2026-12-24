//! Kept games: each with its picture, name, planet, date and people, what tells it from another,
//! and when it was kept. A game keeps itself; here one is gone on with, renamed, copied or thrown
//! away. One that an older version of the game wrote stands here too, and says so.

use super::{State, place};
use crate::act::Act;
use crate::parts::*;
use base::*;
use game::Fits;
use ui::{El, Place, TextLook};

pub(crate) fn places(st: &State) -> Vec<Place<Act>> {
    let k = st.settings.text.clamp(1.0, 2.0);
    let mut out = vec![row(8.0, vec![button(st.w("back"), Act::Close), fill(title(st.w("games.title")))])];
    let trouble = st.typed("games.trouble");
    if !trouble.is_empty() { out.push(El::Text { text: st.w(trouble), look: TextLook::Bad }); }
    if st.games.is_empty() { out.push(small(st.w("games.none"))); }
    let list = st.games.iter().map(|g| {
        let count = |word: &'static str, n: usize| (n > 0).then(|| st.say(&Said::new(word).with(Arg::Number(n as f64, Unit::Count))));
        let about = Said::new("games.about").with(Arg::Name(g.planet.clone())).with(Arg::Number(f64::from(g.people), Unit::Count));
        let drop = Act::Sure(Box::new(Act::DeleteGame(g.path.clone())), Said::new("games.delete.sure").with(Arg::Name(g.name.clone())));
        let open = match &g.fits {
            Fits::Whole => Some(Act::LoadGame(g.path.clone())),
            Fits::Again | Fits::Anew => Some(Act::LiveAgain(g.path.clone())),
            Fits::No { .. } => None,
        };
        // It is drawn anew while the game is played, so the time of keeping names the state of it.
        let picture = match &g.picture {
            Some(p) => El::Picture { picture: st.gallery.file(p, g.kept), wide: 144.0, high: 90.0, on: false, tip: None, act: open.clone() },
            None => wide(144.0, El::Nothing),
        };
        let naming = st.put("games.rename") == g.path.to_string_lossy();
        let mut told = vec![if naming {
            let name = if st.typed.contains_key("games.name") { st.typed("games.name").to_string() } else { g.name.clone() };
            row(6.0, vec![fill(El::Input { id: id("games.name"), text: name.clone(), hint: g.name.clone(), act: |t| Act::Typed("games.name".to_string(), t) }), button(st.w("games.rename.do"), Act::RenameGame(g.path.clone(), name))])
        } else { heading(g.name.clone()) }];
        if let Fits::No { version } = &g.fits {
            // Nothing of it can be told but its name and its age, and what can be done about it.
            told.push(small(match version { Some(v) => st.say(&Said::new("games.older.no").with(Arg::Name(v.clone()))), None => st.w("games.older.unknown") }));
        } else {
            told.push(row(10.0, vec![body(st.words.date(g.day)), small(st.say(&about))]));
            // What tells it from another game of the same region.
            let began = match g.start { board::Start::HalfSettled => "begin.half_settled", board::Start::Settled => "begin.settled", board::Start::NewLand => "begin.new_land" };
            let differs: Vec<String> = [Some(st.w(began)), count("games.edits", g.edits), count("games.histories", if g.histories > 1 { g.histories } else { 0 }), count("games.notes", g.notes)].into_iter().flatten().collect();
            told.push(small(differs.join(" · ")));
            let older = match g.fits { Fits::Again => Some("games.older.again"), Fits::Anew => Some("games.older.anew"), _ => None };
            if let Some(word) = older { told.push(El::Text { text: st.w(word), look: TextLook::Small }); }
        }
        told.push(faint(st.say(&ago(g.kept))));
        // In a column of its own, or it would be drawn out to the height of the words. Nothing in a
        // card springs up and down: a single one would then fill the whole page.
        let mut kids = vec![column(0.0, vec![picture]), fill(column(2.0, told))];
        match (&g.fits, open) {
            (Fits::Whole, Some(act)) => kids.push(column(0.0, vec![button(st.w("games.go_on"), act)])),
            (Fits::Anew, Some(act)) => kids.push(column(0.0, vec![tipped(st.w("games.begin_anew"), act, tip("games.begin_anew"))])),
            (_, Some(act)) => kids.push(column(0.0, vec![tipped(st.w("games.live_again"), act, tip("games.live_again"))])),
            _ => {}
        }
        if !matches!(g.fits, Fits::No { .. }) {
            let to = if naming { String::new() } else { g.path.to_string_lossy().to_string() };
            kids.push(mark(st.icons.find("edit"), 18.0, Act::Put("games.rename".to_string(), to), tip("games.rename")));
            kids.push(mark(st.icons.find("copy"), 18.0, Act::CopyGame(g.path.clone()), tip("games.copy")));
        }
        kids.push(mark(st.icons.find("delete"), 18.0, drop, tip("games.delete")));
        El::Panel { pad: 10.0, kid: Box::new(row(10.0, kids)) }
    });
    out.push(fill(scroll("games", column(8.0, list.collect()))));
    vec![place(st.middle(760.0 * k.sqrt(), 640.0), panel(column(10.0, out)))]
}

/// "Kept two hours ago".
fn ago(kept: u64) -> Said {
    #[allow(clippy::disallowed_methods)]
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(kept, |d| d.as_secs());
    let minutes = now.saturating_sub(kept) as f64 / 60.0;
    let so_many = |word: &'static str, n: f64| Said::new(word).with(Arg::Number(n.floor().max(1.0), Unit::Count));
    if minutes < 2.0 { Said::new("games.kept.now") } else if minutes < 120.0 { so_many("games.kept.minutes", minutes) } else if minutes < 60.0 * 48.0 { so_many("games.kept.hours", minutes / 60.0) } else { so_many("games.kept.days", minutes / 60.0 / 24.0) }
}
