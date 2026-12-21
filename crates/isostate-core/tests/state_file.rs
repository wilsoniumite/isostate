//! A game written down as it stands and read back is the same game
//! (src/state_file.rs, docs/designs/saves.md): saved in a month, opened, and
//! played on five years beside the game that was never closed, the two are
//! the same to the byte, the state, the books and the news.

use isostate_core::params::Rules;
use isostate_core::save::{self, Game, Switches};
use isostate_core::state_file::{self, Packed};

/// The game but for the time its measures took on this machine (the books'
/// `seconds`, the courses' searches' `secs`), which is no part of the island.
fn unclocked(g: &Game) -> Game {
    let mut g = g.clone();
    g.sim.st.acct.seconds = 0.0;
    for s in &mut g.sim.st.wc.searched {
        s.secs = 0.0;
    }
    g
}

/// The game's bytes as they stand, unclocked.
fn bytes(g: &Game) -> Vec<u8> {
    state_file::bytes_of(&unclocked(g))
}

/// The parts of the state, and of the run, that differ between two games.
fn differing(a: &Game, b: &Game) -> Vec<&'static str> {
    use isostate_core::state_file::Keep;
    let (a, b) = (unclocked(a), unclocked(b));
    let mut out: Vec<&str> = a.sim.st.parts().into_iter().zip(b.sim.st.parts()).filter(|(x, y)| x != y).map(|(x, _)| x.0).collect();
    out.extend(a.sim.parts().into_iter().zip(b.sim.parts()).filter(|(x, y)| x.0 != "st" && x != y).map(|(x, _)| x.0));
    out.extend(a.parts().into_iter().zip(b.parts()).filter(|(x, y)| x.0 != "sim" && x != y).map(|(x, _)| x.0));
    out
}

fn news(g: &Game) -> String {
    format!("{:?}", g.sim.events)
}

fn folder(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("isostate-state-file-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// Play `g` to the turn into `year`, then `months` months of it.
fn play_to(g: &mut Game, year: i64, months: usize) {
    while g.last_year() + 1 < year {
        g.year().unwrap();
        g.turn();
    }
    for _ in 0..months {
        g.month().unwrap();
    }
}

/// Play five years on from where the game stands.
fn five_years(g: &mut Game) {
    for _ in 0..5 {
        g.year().unwrap();
        g.turn();
    }
}

/// Save `g` in a file, open it, and play both five years: the same game.
fn saved_and_opened_is_the_same_game(mut g: Game, what: &str) {
    let dir = folder(what);
    let path = dir.join("game.isosave");
    let packed = save::write_file(&path, &g, what, false, Some(b"not a picture"), 0, &Packed::default()).unwrap();
    let (head, png) = state_file::read_head(&path).unwrap();
    assert_eq!((head.year, head.month, head.name.as_str()), (g.last_year(), g.month, what));
    assert_eq!(png.as_deref(), Some(&b"not a picture"[..]));
    let (_, mut h, again) = save::open_file(&path).unwrap();
    assert_eq!(bytes(&g), bytes(&h), "{what}: read back, the game is not the bytes it was");
    // written again from what it read, every block is copied as it was
    let size = std::fs::metadata(&path).unwrap().len();
    let _ = save::write_file(&path, &h, what, false, Some(b"not a picture"), 0, &again).unwrap();
    assert_eq!(std::fs::metadata(&path).unwrap().len(), size);
    assert!(packed.size() > 0);
    five_years(&mut g);
    five_years(&mut h);
    assert_eq!(save::check(&g.sim), save::check(&h.sim), "{what}: five years on, the history differs");
    assert_eq!(news(&g), news(&h), "{what}: five years on, the news differs");
    assert_eq!(format!("{:?}", g.sim.st.acct.years), format!("{:?}", h.sim.st.acct.years), "{what}: five years on, the books differ");
    let differ: Vec<&str> = differing(&g, &h);
    assert!(differ.is_empty(), "{what}: five years on, these differ: {differ:?}");
    assert_eq!(bytes(&g), bytes(&h), "{what}: five years on, the game differs");
    let _ = std::fs::remove_dir_all(&dir);
}

fn game(landfall: bool) -> Game {
    Game::begin(Rules::Game, 7, 5, 1900, landfall, Switches::default()).unwrap()
}

/// A save of the layout before this one (`state_file::LAYOUT_BEFORE`, whose
/// books kept their two large tables laid out whole) opens, is the game that
/// was saved, and plays on five years as the game that was never closed.
#[test]
fn a_save_of_the_layout_before_opens_as_the_same_game() {
    let mut g = Game::small(7, 0);
    play_to(&mut g, 1758, 4);
    assert!(g.sim.st.acct.hist.n >= 5, "a game with years in its books");
    let dir = folder("before");
    let path = dir.join("before.isosave");
    state_file::write_before(&path, &save::head(&g, "before", false, 0), &g).unwrap();
    let raw = std::fs::read(&path).unwrap();
    assert_eq!(u32::from_le_bytes(raw[8..12].try_into().unwrap()), state_file::LAYOUT_BEFORE);
    let (_, mut h, _) = save::open_file(&path).unwrap();
    assert_eq!(bytes(&g), bytes(&h), "read back from the layout before, the game is not the bytes it was");
    let (a, b) = (&g.sim.st.acct.hist, &h.sim.st.acct.hist);
    assert_eq!((a.last_goods.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), a.last_methods.len()), (b.last_goods.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), b.last_methods.len()), "the last year laid out again");
    // and saved again it is a save of this layout, which opens as the same game
    let again = dir.join("again.isosave");
    save::write_file(&again, &h, "again", false, None, 0, &Packed::default()).unwrap();
    let (_, k, _) = save::open_file(&again).unwrap();
    assert_eq!(bytes(&h), bytes(&k));
    five_years(&mut g);
    five_years(&mut h);
    assert_eq!(save::check(&g.sim), save::check(&h.sim), "five years on, the history differs");
    assert_eq!(bytes(&g), bytes(&h), "five years on, the game differs: {:?}", differing(&g, &h));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_small_game_is_the_same_bytes_read_back_and_five_years_on() {
    let mut g = Game::small(7, 0);
    play_to(&mut g, 1760, 7);
    saved_and_opened_is_the_same_game(g, "small");
}

#[test]
fn a_settled_game_saved_at_the_turn_into_1800_is_the_same_game_opened() {
    let mut g = game(false);
    play_to(&mut g, 1800, 0);
    saved_and_opened_is_the_same_game(g, "settled-1800");
}

#[test]
fn a_colony_saved_at_the_turn_into_1800_is_the_same_game_opened() {
    let mut g = game(true);
    play_to(&mut g, 1800, 0);
    saved_and_opened_is_the_same_game(g, "landfall-1800");
}

#[test]
#[ignore = "half a minute: cargo test -p isostate-core --profile work --test all state_file:: -- --ignored"]
fn both_starts_saved_at_the_turn_into_1751_are_the_same_games_opened() {
    for landfall in [false, true] {
        let mut g = game(landfall);
        play_to(&mut g, 1751, 0);
        saved_and_opened_is_the_same_game(g, if landfall { "landfall-1751" } else { "settled-1751" });
    }
}

#[test]
#[ignore = "a minute or two: cargo test -p isostate-core --profile work --test all state_file:: -- --ignored"]
fn both_starts_saved_in_june_1800_are_the_same_games_opened() {
    for landfall in [false, true] {
        let mut g = game(landfall);
        play_to(&mut g, 1800, 5);
        saved_and_opened_is_the_same_game(g, if landfall { "landfall-june-1800" } else { "settled-june-1800" });
    }
}

#[test]
fn a_damaged_save_is_refused_and_says_so() {
    let mut g = Game::small(7, 0);
    play_to(&mut g, 1752, 0);
    let dir = folder("damaged");
    let path = dir.join("game.isosave");
    save::write_file(&path, &g, "damaged", false, None, 0, &Packed::default()).unwrap();
    let mut bytes = std::fs::read(&path).unwrap();
    let n = bytes.len();
    bytes[n - 100] ^= 0x55;
    std::fs::write(&path, &bytes).unwrap();
    let why = save::open_file(&path).err().expect("a damaged save is refused");
    assert!(why.contains("is damaged"), "{why}");
    std::fs::write(&path, &bytes[..n / 2]).unwrap();
    assert!(save::open_file(&path).is_err());
    std::fs::write(&path, b"{\"format\": 9}").unwrap();
    assert!(save::open_file(&path).err().unwrap().contains("not a saved game"));
    let _ = std::fs::remove_dir_all(&dir);
}

/// What a game is kept as is held to the layout's number: a field added,
/// taken away, moved or given another type changes the fingerprint, and the
/// test says to change `LAYOUT` with it, so that a save of the layout before
/// is refused in a sentence and not read field by field into the wrong
/// places. A save whose head carries another fingerprint is refused too.
#[test]
fn what_a_game_is_kept_as_is_held_to_the_layout() {
    let now = state_file::fingerprint::<Game>();
    assert_eq!(
        now,
        state_file::SHAPE,
        "what a game is kept as has changed (fingerprint {now:#018x}, the layout's {:#018x}): give state_file::LAYOUT the next number and state_file::SHAPE the new fingerprint (only the fingerprint, where nothing kept has changed: a type moved to another module of the same name). What it is kept as now:\n{}",
        state_file::SHAPE,
        {
            let mut s = state_file::Shape::default();
            <Game as state_file::Keep>::shape(&mut s);
            s.words()
        }
    );
    // (the fingerprint sees the fields of the state, by name and type)
    let mut s = state_file::Shape::default();
    <Game as state_file::Keep>::shape(&mut s);
    let words = s.words();
    let line = |kind: &str| words.lines().find(|l| l.starts_with(&format!("{kind} {{ "))).unwrap_or_default().to_string();
    assert!(line("Game").starts_with("Game { sim: Sim;") && line("Sim").contains("st: State") && line("State").contains("pop: Vec<f64>"), "{}\n{}\n{}", line("Game"), line("Sim"), &line("State")[..200]);

    let mut g = Game::small(7, 0);
    play_to(&mut g, 1751, 0);
    let dir = folder("shape");
    let path = dir.join("game.isosave");
    save::write_file(&path, &g, "shape", false, None, 0, &Packed::default()).unwrap();
    let (head, _) = state_file::read_head(&path).unwrap();
    assert_eq!(head.shape, save::mark_words(now));
    assert!(save::open_file(&path).is_ok());
    // the same file, its head saying it keeps a game otherwise
    let bytes = std::fs::read(&path).unwrap();
    let text = String::from_utf8_lossy(&bytes);
    let at = text.find(&head.shape).expect("the fingerprint in the head");
    let mut other = bytes.clone();
    other[at] = if other[at] == b'0' { b'1' } else { b'0' };
    std::fs::write(&path, &other).unwrap();
    let why = save::open_file(&path).err().expect("a save of another shape is refused");
    assert!(why.contains("keeps a game otherwise") && !why.contains('\n'), "{why}");
    let _ = std::fs::remove_dir_all(&dir);
}
