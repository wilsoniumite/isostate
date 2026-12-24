//! What the rest of the program asks of a running game. Everything here picks up what the
//! threads have put down and returns at once.

use crate::cellar::{self, Cellar, Front, Job, Sheet, write_sheet};
use crate::inside::{Inside, Shade, lock, now};
use crate::paper::cannot;
use crate::{Game, History, HistoryId, HistoryWhat, Order, Player, Standing, beside, course, life, past, shelf};
use base::keep::Unreadable;
use base::*;
use board::{Card, Thing};
use record::{Figure, Record, Sight};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::sync::mpsc::Receiver;

pub(crate) fn begin(mut game: Game, folder: PathBuf) -> Player {
    if course::last_played(&game).is_none() {
        let id = course::next_id(&game);
        game.histories.push(History { id, from: None, edits: Vec::new(), what: HistoryWhat::Played });
    }
    let played = course::last_played(&game).map_or(HistoryId(0), |h| h.id);
    let (cellar, jobs) = Cellar::open(folder);
    // There is room for two jobs before anybody has to wait, and nobody has given any yet.
    cellar.give(Job::Planet(game.planet.clone()));
    cellar.give(Job::Facts(game.facts.clone()));
    let inside = Arc::new(Inside::new(cellar, game, played, BTreeMap::new(), None));
    start(&inside, jobs, None);
    Player { inside }
}

pub(crate) fn load(path: &Path) -> Result<Player, Unreadable> {
    let folder = if path.is_dir() { path } else { path.parent().unwrap_or(path) };
    let (game, sheet, mark) = cellar::read(folder)?;
    let (cellar, jobs) = Cellar::open(folder.to_path_buf());
    cellar.planet_is(mark);
    let ends: BTreeMap<HistoryId, Day> = sheet.left.iter().copied().collect();
    let left = ends.get(&sheet.played).copied().unwrap_or(game.beginning.first_day());
    let inside = Arc::new(Inside::new(cellar, game, sheet.played, ends, sheet.compared_since));
    start(&inside, jobs, Some(left));
    Ok(Player { inside })
}

/// The four threads of a game: one that writes, one that lives, one that looks back, and one
/// for the histories beside.
fn start(inside: &Arc<Inside>, jobs: Receiver<Job>, left: Option<Day>) {
    let cellar = inside.cellar.clone();
    run(inside, "cellar", move || cellar::mind(cellar, jobs));
    let i = inside.clone();
    run(inside, "life", move || life::live(i, left));
    let i = inside.clone();
    run(inside, "past", move || past::look(&i));
    let i = inside.clone();
    run(inside, "beside", move || beside::run(i));
}

fn run(inside: &Inside, name: &str, work: impl FnOnce() + Send + 'static) {
    let thread = std::thread::Builder::new().name(name.to_string()).spawn(work).expect("a computer that runs a game can start a thread");
    lock(&inside.threads).push(thread);
}

/// Everybody finishes the day they are at, keeps what they have, and goes. The one who
/// writes goes last.
pub(crate) fn end(inside: &Inside) {
    if inside.ending.swap(true, Ordering::Relaxed) { return; }
    for bell in [&inside.life, &inside.past, &inside.beside] { bell.ring(); }
    let mut threads = std::mem::take(&mut *lock(&inside.threads)).into_iter();
    let writer = threads.next();
    // A thread that broke down has said so already; the others still have to be waited for.
    for t in threads { let _ = t.join(); }
    life::sheet(inside);
    inside.cellar.close();
    if let Some(t) = writer { let _ = t.join(); }
}

pub(crate) fn order(inside: &Inside, order: Order) {
    match &order {
        // The way back leads into the new history, and ends when it is there.
        Order::LookAt(None) if inside.turning.load(Ordering::Relaxed) => return,
        // Pulling at the timeline is answered from what is kept, however busy the world is.
        Order::LookAt(day) => inside.look_at(*day),
        Order::LiveOnFrom(_) => inside.turning.store(true, Ordering::Relaxed),
        _ => {}
    }
    lock(&inside.orders).push_back(order);
    inside.life.ring();
}

pub(crate) fn standing(inside: &Inside) -> Standing {
    let mut s = lock(&inside.standing).clone();
    if s.busy.is_none() && let Some(day) = lock(&inside.looking).fetching {
        s.busy = Some((Said::new("game.busy.fetching").with(Arg::Year(day.year())), 0.0));
    }
    s.earlier = lock(&inside.looking).earlier.filter(|_| s.looking_at.is_some());
    if let Some(trouble) = inside.cellar.trouble() { s.trouble = Some(trouble); }
    s
}

pub(crate) fn sight(inside: &Inside, of: Option<HistoryId>) -> Option<Arc<Sight>> {
    let id = of.unwrap_or_else(|| inside.on_show());
    let past = {
        let looking = lock(&inside.looking);
        looking.day.and_then(|_| looking.sights.get(&id).cloned())
    };
    past.or_else(|| lock(&inside.shown).get(&id).and_then(|s| s.sight.clone()))
}

pub(crate) fn present(inside: &Inside) -> Option<Arc<Sight>> { lock(&inside.shown).get(&inside.on_show()).and_then(|s| s.sight.clone()) }

pub(crate) fn record(inside: &Inside, of: Option<HistoryId>) -> Option<Arc<Record>> {
    let id = of.unwrap_or_else(|| inside.on_show());
    let plain = lock(&inside.shown).get(&id).map(|s| s.told.record.clone())?;
    let (with, stale) = match &lock(&inside.looking).record {
        Some((of, with, from)) if *of == id => if Arc::ptr_eq(from, &plain) { (Some(with.clone()), false) } else { (None, true) },
        _ => (None, false),
    };
    // Its later years have been lived anew meanwhile. The months are put into the new one.
    if stale { inside.past.ring(); }
    Some(with.unwrap_or(plain))
}

pub(crate) fn shade(inside: &Inside, figure: Figure) -> Vec<(Day, f32, f32)> {
    if lock(&inside.standing).compared_since.is_none() { return Vec::new(); }
    let (line, new) = {
        let mut shades = lock(&inside.shades);
        let new = !shades.contains_key(&figure);
        let s = shades.entry(figure).or_insert_with(|| Shade { asked: now(), worked_at: None, line: Vec::new() });
        s.asked = now();
        (s.line.clone(), new)
    };
    if new { inside.beside.ring(); }
    line
}

pub(crate) fn card(inside: &Inside, of: Thing) -> Option<Arc<Card>> {
    let (card, asked) = {
        let mut cards = lock(&inside.cards);
        let turn = cards.turn;
        let made = cards.made.entry(of).or_default();
        made.asked = turn;
        let (card, fresh) = (made.card.clone(), made.turn == Some(turn));
        let asked = !fresh && cards.wanted.insert(of);
        (card, asked.then_some(cards.source))
    };
    if let Some(source) = asked { inside.ring_for_cards(source); }
    card
}

pub(crate) fn days_again(inside: &Inside, edit: Option<usize>) -> i32 {
    let played = inside.played();
    let day = match edit {
        Some(at) => inside.history(played).and_then(|h| h.edits.get(at).map(|e| e.day)),
        None => course::without_the_last(inside).filter(|w| w.back_to.is_none()).map(|w| w.day),
    };
    day.map_or(0, |day| (end_of_the_played(inside, played) - day + 1).max(0))
}

pub(crate) fn undo_drops(inside: &Inside) -> Option<(HistoryId, i32)> {
    let without = course::without_the_last(inside)?;
    let (_, last) = without.back_to?;
    let id = without.now.id;
    Some((id, (end_of_the_played(inside, id) - last).max(0)))
}

/// The last day of the played history, or the one it is on its way to.
fn end_of_the_played(inside: &Inside, played: HistoryId) -> Day { heading(inside).or(inside.end_of(played)).unwrap_or(inside.first_day()) }

pub(crate) fn save(inside: &Inside, folder: &Path) -> Result<(), Unreadable> {
    if folder == inside.cellar.folder {
        order(inside, Order::SaveNow);
        return Ok(());
    }
    inside.cellar.copy_to(folder).map_err(|e| cannot(folder, e))?;
    let (mut front, sheet) = written_down(inside);
    front.planet_mark = inside.cellar.planet_mark();
    write_sheet(folder, &front, &sheet).map_err(|e| cannot(folder, e))
}

/// The game as it is now, as it goes on disc.
pub(crate) fn written_down(inside: &Inside) -> (Front, Sheet) {
    let game = inside.game();
    let standing = lock(&inside.standing).clone();
    let day = heading(inside).unwrap_or(standing.day);
    let left = |id: HistoryId, lived: Day| (id, if id == standing.played { day } else { lived });
    let front = Front { name: game.name.clone(), planet: game.planet.name.clone(), planet_mark: 0, day, people: people(inside, standing.played), kept: shelf::seconds_now() };
    let sheet = Sheet {
        region: game.region.clone(),
        beginning: game.beginning.clone(),
        givens: game.givens.clone(),
        notes: game.notes.clone(),
        histories: game.histories.clone(),
        played: standing.played,
        left: standing.histories.iter().map(|h| left(h.0, h.2)).collect(),
        compared_since: standing.compared_since,
    };
    (front, sheet)
}

fn heading(inside: &Inside) -> Option<Day> { *lock(&inside.heading) }

/// Everybody in the region, in the last month that was put up.
fn people(inside: &Inside, id: HistoryId) -> u32 {
    let sight = lock(&inside.shown).get(&id).and_then(|s| s.sight.clone());
    sight.map_or(0, |s| s.board.groups.iter().filter(|(_, g)| g.gone.is_none()).map(|(_, g)| g.women + g.men + g.children).sum())
}
