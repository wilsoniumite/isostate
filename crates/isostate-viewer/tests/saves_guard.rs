//! The saved game through the real program: the viewer is started as a
//! player or a helper would start it, and what it says, how it ends and what
//! it leaves in the folder are looked at. The unit tests (`src/saves.rs`,
//! `src/live_tests.rs`) hold the rules; these hold that the program keeps them.
//!
//! ```text
//! cargo test -p isostate-viewer --test saves_guard                                  the refusals: under a minute
//! cargo test -p isostate-viewer --test saves_guard -- --ignored --test-threads 1    those that play: about six minutes
//! ```
//!
//! The second set plays the game with `--script`, which draws it with no
//! window and so needs a graphics adapter; they are left out of a plain
//! `cargo test` for that and for their length. Every start here names its own
//! folder with `ISOSTATE_SAVES`, under `ISOSTATE_TEST_DIR` if that is set and
//! the system's folder for temporary files if not: none can reach the
//! player's own saved games.
//!
//! No test here is timed. A copy of the game is waited for until it ends, or
//! until it has said or written what is looked for; the limits on those waits
//! only stop a game that hangs, are many times what a quiet machine needs, and
//! when one runs out the test says it timed out, which is not a wrong answer.
//! On a machine too busy even for them, `ISOSTATE_TEST_PATIENCE=3` makes every
//! wait three times as long.

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use isostate_core::save::{FORMAT, Save};

/// How long a wait may go on, in seconds: `secs` times `ISOSTATE_TEST_PATIENCE`
/// if that is set. (On 12 November a whole century that takes 45 s alone was
/// still being played after the two minutes it was then given, with two dozen
/// builds running beside it.)
fn patience(secs: f32) -> f32 {
    secs * std::env::var("ISOSTATE_TEST_PATIENCE").ok().and_then(|v| v.trim().parse::<f32>().ok()).filter(|t| t.is_finite() && *t > 0.0).unwrap_or(1.0)
}

/// Stop the test because a wait ran out, saying so.
fn timed_out(secs: f32, what: &str, said: &str) -> ! {
    panic!(
        "timed out after {secs:.0} s waiting: {what}. No wrong answer was seen; a machine busy enough can run a wait out, and ISOSTATE_TEST_PATIENCE=3 waits three times as long. The game had said:\n{said}"
    )
}

/// A folder of this test's own, empty.
fn scratch(name: &str) -> PathBuf {
    let root = std::env::var_os("ISOSTATE_TEST_DIR").filter(|v| !v.is_empty()).map_or_else(std::env::temp_dir, PathBuf::from);
    let dir = root.join(format!("isostate-guard-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// Where the sessions are kept in a folder of saved games (`saves::session`).
fn sessions(saves: &Path) -> PathBuf {
    saves.join("sandbox")
}

fn files(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    v.sort();
    v
}

fn text(p: &Path) -> String {
    p.to_string_lossy().into_owned()
}

/// A copy of the game that has been started, with where it writes what it says.
struct Started {
    child: Child,
    out: PathBuf,
    err: PathBuf,
    began: Instant,
}

/// How a copy of the game ended.
struct Ran {
    code: Option<i32>,
    /// what it printed (a script's lines), shown when a check fails
    #[allow(dead_code)]
    out: String,
    /// what it told the terminal
    err: String,
}

impl Ran {
    /// The lines the game itself said: not the renderer's log.
    fn said(&self) -> Vec<&str> {
        self.err.lines().filter(|l| !l.is_empty() && !l.contains("\u{1b}[") && !l.starts_with('\t')).collect()
    }
}

/// Start the game with these arguments, keeping its saved games in `saves`.
fn start(saves: &Path, args: &[&str]) -> Started {
    start_told(saves, args, None)
}

/// `start`, with what ISOSTATE_WELCOME says (which of the opening card's
/// buttons is pressed with nobody at the pointer).
fn start_told(saves: &Path, args: &[&str], welcome: Option<&str>) -> Started {
    static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let logs = saves.parent().unwrap().join("said");
    std::fs::create_dir_all(&logs).unwrap();
    let (out, err) = (logs.join(format!("{n}.out.txt")), logs.join(format!("{n}.err.txt")));
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_isostate-viewer"));
    match welcome {
        Some(button) => cmd.env("ISOSTATE_WELCOME", button),
        None => cmd.env_remove("ISOSTATE_WELCOME"),
    };
    // the planets kept where the core's tests keep them (run_tests.py), not
    // beside the saved games: a folder `planets` there is not what these look
    // for, and each test would make its planet again, a minute or more apiece
    if std::env::var_os("ISOSTATE_GLOBE_CACHE").is_none_or(|d| d.is_empty()) {
        cmd.env("ISOSTATE_GLOBE_CACHE", std::env::temp_dir().join("isostate-globe-tests"));
    }
    let child = cmd
        .args(args)
        // never the player's own folder
        .env("ISOSTATE_SAVES", saves)
        .env_remove("ISOSTATE_RESTARTED")
        .env_remove("ISOSTATE_HELP")
        .stdin(Stdio::null())
        .stdout(std::fs::File::create(&out).unwrap())
        .stderr(std::fs::File::create(&err).unwrap())
        .spawn()
        .expect("the viewer starts");
    Started { child, out, err, began: Instant::now() }
}

impl Started {
    fn said_so_far(&self) -> String {
        String::from_utf8_lossy(&std::fs::read(&self.err).unwrap_or_default()).into_owned()
    }

    /// Wait for it to end; one still running after `patience(limit)` seconds
    /// is stopped, and the test stops saying it timed out.
    fn end(mut self, limit: f32) -> Ran {
        let limit = patience(limit);
        let code = loop {
            match self.child.try_wait().unwrap() {
                Some(status) => break status.code(),
                None if self.began.elapsed().as_secs_f32() > limit => {
                    let _ = self.child.kill();
                    let _ = self.child.wait();
                    timed_out(limit, "for the game to end", &self.said_so_far());
                }
                None => std::thread::sleep(Duration::from_millis(50)),
            }
        };
        let read = |p: &Path| String::from_utf8_lossy(&std::fs::read(p).unwrap_or_default()).into_owned();
        Ran { code, out: read(&self.out), err: read(&self.err) }
    }

    /// Stop it dead, as a crash or the task manager would.
    fn crash(mut self) {
        self.child.kill().unwrap();
        self.child.wait().unwrap();
    }
}

/// Run the game to its end. A run with no script ends by itself in seconds
/// (`--describe` prints and stops before a window is thought of), or in a
/// minute if it plays a century; a scripted one in a few minutes at most.
/// Each is given ten times that before it is taken to have hung.
fn game(saves: &Path, args: &[&str]) -> Ran {
    start(saves, args).end(if args.contains(&"--script") { 1800.0 } else { 600.0 })
}

/// A refusal: the game did not start, said why in one sentence that begins
/// as given and ends by saying what to do, and made no island first. That the
/// refusal is the first thing it said, and that nothing of an island made or a
/// year played is said at all, is what shows it came before anything was
/// made, since the game says that it is making an island, or playing years
/// again, as it begins to. (Three of these used to be timed as well, which a
/// busy machine could fail.)
fn refused(ran: &Ran, code: i32, begins: &str, ends: &str) -> String {
    let said = ran.said();
    let first = said.first().copied().unwrap_or_default().to_string();
    assert_eq!(ran.code, Some(code), "{first}");
    assert!(first.starts_with(begins), "it said: {first}\nand should begin: {begins}");
    assert!(first.ends_with(ends), "it said: {first}\nand should end: {ends}");
    assert_eq!(first.matches(". ").count(), 0, "one sentence: {first}");
    for l in &said {
        assert!(!l.contains("a new game on planet") && !l.contains("playing ") && !l.contains("prepared the game"), "something was played before the refusal:\n{}", ran.err);
    }
    first
}

/// The planet's own session, as a game played two years, made by the
/// program and saved where the session is kept.
fn a_played_game(saves: &Path) -> (PathBuf, Vec<u8>) {
    let file = sessions(saves).join("island-7.json");
    let made = game(saves, &["--new", "--advance", "2", "--save", &text(&file), "--describe", "30,30"]);
    assert_eq!(made.code, Some(0), "{}", made.err);
    let played = Save::from_text(&std::fs::read_to_string(&file).unwrap()).unwrap();
    assert!(played.year == 1752 && played.families == 0, "{played:?}");
    let bytes = std::fs::read(&file).unwrap();
    (file, bytes)
}

#[test]
fn an_option_that_is_wrong_is_refused_in_one_sentence() {
    let dir = scratch("options");
    let saves = dir.join("saves");
    // --load with no file after it used to take the next option for the file
    let ran = game(&saves, &["--load", "--size", "800x600"]);
    assert_eq!(
        refused(&ran, 2, "--load needs the name of a saved game after it", "(a name that begins with dashes is written ./--size)"),
        "--load needs the name of a saved game after it, and --size is another option: put the name between them (a name that begins with dashes is written ./--size)"
    );
    let ran = game(&saves, &["--new", "--save", "--advance", "3"]);
    refused(&ran, 2, "--save needs the name of a file to keep the game in after it, and --advance is another option", "./--advance)");
    // every option that wants something after it, given nothing: one sentence, and no island made
    for opt in ["--load", "--save", "--advance", "--seed", "--script", "--shot", "--view", "--describe", "--year", "--size", "--shots"] {
        let ran = game(&saves, &[opt]);
        refused(&ran, 2, &format!("{opt} needs "), " after it");
    }
    // and given what it cannot take
    for (args, begins) in [
        // the family game's options went with it
        (&["--families", "6"][..], "--families is not an option"),
        (&["--family"], "--family is not an option"),
        (&["--demo"], "--demo is not an option"),
        (&["--advance", "-3"], "--advance: -3 is not a number it can take"),
        (&["--advance", "99999999999999999999"], "--advance: 99999999999999999999 is not a number it can take"),
        (&["--seed", "1e3"], "--seed: 1e3 is not a number it can take"),
        (&["--script", "--new"], "--script: --new: not a step"),
        (&["--loda", "x.json"], "--loda is not an option"),
    ] {
        let ran = game(&saves, args);
        refused(&ran, 2, begins, "");
    }
    assert!(!saves.exists(), "a refused start made the folder for saved games");
    // as many years as can be counted is the whole game and not one more than can be: this once
    // stopped the program where it stood (a game to 1900, to be quicker about it)
    let ran = game(&saves, &["--advance", "18446744073709551615", "--to", "1900", "--describe", "30,30"]);
    assert_eq!(ran.code, Some(0), "{}", ran.err);
    assert!(ran.err.contains("nobody is at this game") && ran.err.contains("prepared the game"), "{}", ran.err);
    assert!(!saves.exists(), "a run that only describes a square made the folder for saved games");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_file_that_is_wrong_is_refused_before_anything_is_played() {
    let dir = scratch("files");
    let saves = dir.join("saves");
    let good = dir.join("good.json");
    let made = game(&saves, &["--new", "--save", &text(&good), "--describe", "30,30"]);
    assert_eq!(made.code, Some(0), "{}", made.err);
    let whole = std::fs::read_to_string(&good).unwrap();
    let layout = format!("\"format\": {FORMAT},");
    assert!(whole.contains("\"year\": 1750,") && whole.contains("\"families\": 0,") && whole.contains(&layout), "{whole}");
    let what_to_do = "; name another saved game after --load, or leave --load out to play the planet's own";
    let try_file = |name: &str, contents: Option<String>| {
        let file = dir.join(name);
        if let Some(c) = &contents {
            std::fs::write(&file, c).unwrap();
        }
        let ran = game(&saves, &["--load", &text(&file), "--advance", "150", "--describe", "30,30"]);
        let said = refused(&ran, 1, &format!("the game could not start: {}: ", file.display()), what_to_do);
        if let Some(c) = &contents {
            assert_eq!(&std::fs::read_to_string(&file).unwrap(), c, "the file that was refused was changed");
        }
        said
    };
    // a save doctored to the year 5000 was once accepted and announced as 3,251 years to play
    let said = try_file("year-5000.json", Some(whole.replace("\"year\": 1750,", "\"year\": 5000,")));
    // (a new game is played to 2050 and its save says so, so its years are 1750 to 2050)
    assert!(whole.contains("\"to\": 2050,"), "{whole}");
    assert!(said.contains("not a saved game the game wrote: it says the game had reached the year 5000, and the game's years are 1750 to 2050"), "{said}");
    let said = try_file("year-1066.json", Some(whole.replace("\"year\": 1750,", "\"year\": 1066,")));
    assert!(said.contains("the year 1066"), "{said}");
    // a number of families no game has
    let said = try_file("families.json", Some(whole.replace("\"families\": 0,", "\"families\": 5000,")));
    assert!(said.contains("it names 5000 families, and a game has from 0 to 30 families, not 5000"), "{said}");
    let said = try_file("month.json", Some(whole.replace("\"month\": 0,", "\"month\": 40,")));
    assert!(said.contains("it says 40 months of a year had been played"), "{said}");
    // a save cut short, something that is no save, a later layout, no file at all
    let said = try_file("half.json", Some(whole[..whole.len() / 2].to_string()));
    assert!(said.contains("not a saved game: "), "{said}");
    let said = try_file("notes.json", Some("{\"shopping\": [\"eggs\"]}".to_string()));
    assert!(said.contains("not a saved game: it does not say which layout it is in"), "{said}");
    let later = FORMAT + 1;
    let said = try_file("later.json", Some(whole.replace(&layout, &format!("\"format\": {later},"))));
    assert!(said.contains(&format!("saved by a later version of the game (layout {later}; this one reads up to {FORMAT})")), "{said}");
    try_file("not-there.json", None);
    let said = try_file("empty.json", Some(String::new()));
    assert!(said.contains("not a saved game: "), "{said}");
    // a folder, and a file that is no text at all: said in the game's words, not the system's
    std::fs::create_dir_all(dir.join("folder.json")).unwrap();
    let said = try_file("folder.json", None);
    assert!(said.contains("not a saved game: it is a folder, and a saved game is a file in one"), "{said}");
    std::fs::write(dir.join("picture.json"), [0x89, b'P', b'N', b'G', 0xff, 0xfe, 0x00, 0x01]).unwrap();
    let said = try_file("picture.json", None);
    assert!(said.contains("not a saved game: it is not a file of text"), "{said}");
    // edits that name what is not on the island (a square, a town, a works, an idea nobody knows) are
    // refused one at a time, each said, and the rest of the game is played
    let wild = dir.join("wild.json");
    let orders = r#""orders": [
    {"year":1750,"kind":"by_hand","edit":{"what":"people","town":4000,"factor":1.1}},
    {"year":1750,"kind":"by_hand","edit":{"what":"people","town":18446744073709551615,"factor":1.1}},
    {"year":1750,"kind":"by_hand","edit":{"what":"found_town","cell":99999999}},
    {"year":1750,"kind":"by_hand","edit":{"what":"build_works","method":"a works nobody knows","cell":18446744073709551615}},
    {"year":1750,"kind":"by_hand","edit":{"what":"build_works","method":"a works nobody knows","cell":0}},
    {"year":1750,"kind":"by_hand","edit":{"what":"close_works","works":18446744073709551615}},
    {"year":1750,"kind":"by_hand","edit":{"what":"rename_town","town":12345,"name":"Nowhere"}},
    {"year":1750,"kind":"by_hand","edit":{"what":"discover","tech":"a thing nobody knows","town":0}},
    {"year":-40,"kind":"by_hand","edit":{"what":"people","town":18446744073709551615,"factor":1.1}},
    {"year":1890,"kind":"by_hand","edit":{"what":"people","town":1,"factor":1.1}}
  ]"#;
    assert!(whole.contains("\"orders\": []"), "{whole}");
    std::fs::write(&wild, whole.replace("\"orders\": []", orders)).unwrap();
    let back = game(&saves, &["--load", &text(&wild), "--describe", "30,30"]);
    assert_eq!(back.code, Some(0), "{}", back.err);
    assert_eq!(back.err.matches("could not be made again").count(), 10, "{}", back.err);
    assert!(back.err.contains("back at the end of 1750") && back.err.contains("after the save's last year"), "{}", back.err);
    // gone on with and kept in its own place, the game has none of those edits in it: the file that has
    // is set aside whole before the game is saved over it, and the terminal says so
    let as_it_was = std::fs::read_to_string(&wild).unwrap();
    let kept = game(&saves, &["--load", &text(&wild), "--save", &text(&wild), "--describe", "30,30"]);
    assert_eq!(kept.code, Some(0), "{}", kept.err);
    assert!(kept.err.contains("the save as it was, with every edit in it, is not written over: where this game is kept in its place, the file is first set aside whole (.previous.json)"), "{}", kept.err);
    assert_eq!(std::fs::read_to_string(dir.join("wild.previous.json")).unwrap(), as_it_was, "the file with every edit in it was written over");
    assert!(Save::from_text(&std::fs::read_to_string(&wild).unwrap()).unwrap().orders.is_empty());
    // and the save as the game wrote it is gone on with
    let back = game(&saves, &["--load", &text(&good), "--describe", "30,30"]);
    assert_eq!(back.code, Some(0), "{}", back.err);
    assert!(back.err.contains("going on with the") && back.err.contains("back at the end of 1750"), "{}", back.err);
    assert!(!saves.exists(), "a run that only describes a square made the folder for saved games");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_place_to_save_in_that_cannot_be_written_is_refused_before_anything_is_played() {
    let dir = scratch("places");
    let saves = dir.join("saves");
    let notes = dir.join("notes.txt");
    std::fs::write(&notes, "somebody's notes").unwrap();
    // a folder that cannot be made: its name is taken by a file
    let inside = notes.join("game.json");
    let ran = game(&saves, &["--new", "--advance", "100", "--save", &text(&inside), "--describe", "30,30"]);
    refused(&ran, 1, &format!("the game could not start: a game cannot be kept in {}, because nothing can be written in {} (", inside.display(), notes.display()), "): name a file in a folder that can be written");
    // somebody's file is not written over, and a folder is not a file
    let ran = game(&saves, &["--new", "--save", &text(&notes), "--describe", "30,30"]);
    refused(&ran, 1, &format!("the game could not start: {}: not a saved game: ", notes.display()), ", and --save writes only where nothing is or over a saved game it can read: name another file");
    let ran = game(&saves, &["--new", "--save", &text(&dir), "--describe", "30,30"]);
    refused(&ran, 1, &format!("the game could not start: {} is a folder", dir.display()), "and --save needs the name of a file: name one inside it");
    assert_eq!(std::fs::read_to_string(&notes).unwrap(), "somebody's notes");
    assert_eq!(files(&dir), ["notes.txt", "said"], "a refused start left something behind");
    // a free place in a folder still to be made is taken, and written at once
    let free = dir.join("new").join("game.json");
    let ran = game(&saves, &["--new", "--save", &text(&free), "--describe", "30,30"]);
    assert_eq!(ran.code, Some(0), "{}", ran.err);
    assert_eq!(files(&dir.join("new")), ["game.json", "game.json.lock"]);
    assert_eq!(Save::from_text(&std::fs::read_to_string(&free).unwrap()).unwrap().year, 1750);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_second_copy_is_refused_and_a_copy_that_crashed_keeps_nobody_out() {
    let dir = scratch("copies");
    let saves = dir.join("saves");
    let (file, _) = a_played_game(&saves);
    let beside = files(&sessions(&saves));
    assert_eq!(beside, ["island-7.json", "island-7.json.lock"]);

    // the first copy: it keeps its game in the planet's session, and is busy for half a minute
    // playing a century and a half before it would open
    let mut first = start(&saves, &["--new", "--advance", "150", "--keep", "--describe", "30,30"]);
    let t0 = Instant::now();
    while !first.said_so_far().contains("a new game on planet") {
        assert!(first.child.try_wait().unwrap().is_none(), "the first copy ended before it made its island: {}", first.said_so_far());
        if t0.elapsed().as_secs_f32() > patience(300.0) {
            let _ = first.child.kill();
            timed_out(patience(300.0), "for the first copy to begin making its island", &first.said_so_far());
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    // (the first copy holds the place now: a played game in which nothing was done by hand is
    // written over by a new session, so what is there from here is the first copy's)
    let played = std::fs::read(&file).unwrap();
    // a second copy that would keep its game in the same place, however it is started
    let second = "the game could not start: another copy of the game is open and is keeping its game in ";
    let what_to_do = "island-7.json: play on in that window, or close it and start this one again (--save FILE keeps a second game in a file of its own)";
    for args in [&["--keep", "--describe", "30,30"][..], &["--new", "--keep", "--describe", "30,30"], &["--load", &text(&file), "--keep", "--describe", "30,30"], &["--keep", "--script", "print"]] {
        let ran = game(&saves, args);
        refused(&ran, 1, second, what_to_do);
    }
    // what is not kept there is not in its way
    let ran = game(&saves, &["--advance", "1", "--describe", "30,30"]);
    assert_eq!(ran.code, Some(0), "{}", ran.err);
    assert!(ran.err.contains("nobody is at this game (it takes pictures or is played by a script), so it is not kept"), "{}", ran.err);
    let ran = game(&saves, &["--new", "--save", &text(&dir.join("mine.json")), "--describe", "30,30"]);
    assert_eq!(ran.code, Some(0), "{}", ran.err);
    assert_eq!(std::fs::read(&file).unwrap(), played, "the first copy's game was touched");
    assert_eq!(files(&sessions(&saves)), beside);

    // the first copy dies where it stands. Its lock goes with it; the lock's file stays and means nothing
    assert!(
        first.child.try_wait().unwrap().is_none(),
        "the first copy had played its 150 years and ended before the checks above were done, so they showed nothing: the test was outrun, which is not a wrong answer"
    );
    first.crash();
    assert!(sessions(&saves).join("island-7.json.lock").exists());
    let ran = game(&saves, &["--keep", "--describe", "30,30"]);
    assert_eq!(ran.code, Some(0), "after a crash the next copy was kept out: {}", ran.err);
    assert!(ran.err.contains("the session is kept in "), "{}", ran.err);
    assert_eq!(std::fs::read(&file).unwrap(), played);
    assert_eq!(files(&sessions(&saves)), beside);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn earlier_worlds_are_refused_before_replay() {
    let dir = scratch("earlier-world");
    let saves = dir.join("saves");
    let (file, _) = a_played_game(&saves);
    let whole = std::fs::read_to_string(&file).unwrap();
    // (layout 6 is 0.6.0's; 7 and 8 were the development build's, whose games had great families)
    for layout in [6, 7, 8] {
        let mut earlier = Save::from_text(&whole).unwrap();
        earlier.format = layout;
        earlier.rules.market_news = layout >= 7;
        let old = dir.join(format!("earlier-{layout}.json"));
        let text_before = earlier.to_text();
        std::fs::write(&old, &text_before).unwrap();
        let again = dir.join("again.json");
        let ran = game(&saves, &["--load", &text(&old), "--save", &text(&again), "--describe", "30,30"]);
        assert_ne!(ran.code, Some(0), "{}", ran.err);
        let said = if layout == 6 { "0.6.0" } else { "an earlier development build" };
        assert!(ran.err.contains(said) && !ran.err.contains("playing 3 years again"), "{}", ran.err);
        assert!(!again.exists());
        assert_eq!(std::fs::read_to_string(&old).unwrap(), text_before);
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_game_begun_where_another_is_kept_says_what_becomes_of_that_one() {
    let dir = scratch("said-aside");
    let saves = dir.join("saves");
    // a session with an edit by hand in it: the households' money doubled before the first year, and two years played
    let file = sessions(&saves).join("island-7.json");
    std::fs::create_dir_all(sessions(&saves)).unwrap();
    let mut g = isostate_core::save::Game::begin_with(isostate_core::params::Rules::Game, 7, 0, 1_000, 2050, false, Default::default(), &Default::default()).unwrap();
    let money = isostate_core::edits::Edit::Money { purse: isostate_core::edits::Purse::Households, town: None, factor: 2.0 };
    g.give(isostate_core::save::Order::ByHand { edit: money }).unwrap();
    g.year().unwrap();
    g.year().unwrap();
    std::fs::write(&file, g.save(0).to_text()).unwrap();
    let played = std::fs::read(&file).unwrap();
    let previous = sessions(&saves).join("island-7.previous.json");
    // a new game in the played one's place: said before anything is written, and then done
    let ran = game(&saves, &["--new", "--save", &text(&file), "--describe", "30,30"]);
    assert_eq!(ran.code, Some(0), "{}", ran.err);
    let said = ran.said();
    let told = said.iter().position(|l| l.starts_with("another session is kept there")).unwrap_or_else(|| panic!("nothing was said of the played game:\n{}", ran.err));
    assert_eq!(said[told], format!("another session is kept there, which had reached 1751 with 1 edit by hand: it is not written over, but set aside whole as {} (--load FILE goes on with it)", previous.display()));
    assert!(said.iter().position(|l| l.starts_with("saved in 1750: ")).is_some_and(|saved| saved > told), "{}", ran.err);
    assert_eq!(std::fs::read(&previous).unwrap(), played);
    assert_eq!(Save::from_text(&std::fs::read_to_string(&file).unwrap()).unwrap().year, 1750);
    // a new game over that one, in which nothing was done by hand: it is written over, and that is said too
    let ran = game(&saves, &["--new", "--save", &text(&file), "--describe", "30,30"]);
    assert_eq!(ran.code, Some(0), "{}", ran.err);
    assert!(ran.err.contains("another session is kept there, which had reached 1750: nothing was done by hand in it, so it is written over, and the same planet makes it again"), "{}", ran.err);
    assert_eq!(std::fs::read(&previous).unwrap(), played, "the played game set aside was moved by a game with no edits");
    assert!(!sessions(&saves).join("island-7.previous.2.json").exists());
    // and the game that is there, gone on with, has nothing of the kind said of it
    let ran = game(&saves, &["--load", &text(&file), "--save", &text(&file), "--describe", "30,30"]);
    assert_eq!(ran.code, Some(0), "{}", ran.err);
    assert!(!ran.err.contains("another session is kept there"), "{}", ran.err);
    // the played game is gone on with by naming it, and takes its place back; the one it finds there has no edits
    let ran = game(&saves, &["--load", &text(&previous), "--save", &text(&file), "--describe", "30,30"]);
    assert_eq!(ran.code, Some(0), "{}", ran.err);
    assert!(ran.err.contains("back at the end of 1751") && ran.err.contains("nothing was done by hand in it, so it is written over"), "{}", ran.err);
    let back = Save::from_text(&std::fs::read_to_string(&file).unwrap()).unwrap();
    let was = Save::from_text(&String::from_utf8_lossy(&played)).unwrap();
    assert_eq!((back.year, &back.orders, &back.check, back.started), (was.year, &was.orders, &was.check, was.started));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
#[ignore = "takes pictures, which needs a graphics adapter: run with -- --ignored --test-threads 1"]
fn runs_that_take_pictures_leave_the_played_game_alone() {
    let dir = scratch("pictures");
    let saves = dir.join("saves");
    let (file, played) = a_played_game(&saves);
    let beside = files(&sessions(&saves));
    let pictures = dir.join("pictures");
    let (one, two, three, sheet) = (pictures.join("one.png"), pictures.join("two.png"), pictures.join("three.png"), pictures.join("sheet"));
    let view = format!("{},,30,30,0,55,40", text(&three));
    // every kind of start that takes pictures, on the island the played game is of, with and without years
    // played first: none is kept, and none goes on with the played game
    for (args, picture) in [
        (&["--shot", &text(&one)][..], one.clone()),
        (&["--advance", "3", "--shot", &text(&two)], two.clone()),
        (&["--new", "--advance", "2", "--view", &view], three.clone()),
        (&["--shots", &text(&sheet)], sheet.join("index.html")),
    ] {
        let ran = start(&saves, args).end(1800.0);
        assert_eq!(ran.code, Some(0), "{args:?}\n{}", ran.err);
        assert!(ran.err.contains("nobody is at this game (it takes pictures or is played by a script), so it is not kept and no saved game is written over (--save FILE keeps it)"), "{args:?}\n{}", ran.err);
        assert!(!ran.err.contains("going on with"), "{args:?}: a run that takes pictures went on with the played game\n{}", ran.err);
        assert!(picture.exists(), "{args:?} took no picture");
        assert_eq!(std::fs::read(&file).unwrap(), played, "{args:?} wrote where the played game is kept");
        assert_eq!(files(&sessions(&saves)), beside, "{args:?} left something among the saved games");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
#[ignore = "takes a picture, which needs a graphics adapter: run with -- --ignored --test-threads 1"]
fn new_game_hands_the_place_over_to_the_copy_it_starts() {
    let dir = scratch("handed-over");
    let saves = dir.join("saves");
    let (file, played) = a_played_game(&saves);
    let picture = dir.join("new-game.png");
    // the played game is gone on with and kept as the island's own, so this copy holds its place; the
    // opening card's New game is pressed (ISOSTATE_WELCOME=new: nobody is at the pointer), which starts
    // the program again and leaves. The copy it starts says what it does in the same place as this one.
    let first = start_told(&saves, &["--load", &text(&file), "--keep", "--shot", &text(&picture)], Some("new"));
    let err = first.err.clone();
    let ran = first.end(600.0);
    assert_eq!(ran.code, Some(0), "{}", ran.err);
    assert!(ran.err.contains("the game is kept in ") && ran.err.contains("pressing the card's button, as ISOSTATE_WELCOME asks") && ran.err.contains("starting again on a new game"), "{}", ran.err);
    // the new copy waited for the old one to let go of the place and took it: it is not refused as a second copy
    let said = || String::from_utf8_lossy(&std::fs::read(&err).unwrap_or_default()).into_owned();
    let new_copy = |all: &str| all.split("starting again on a new game").nth(1).unwrap_or_default().to_string();
    let t0 = Instant::now();
    while !new_copy(&said()).contains("the game is kept in ") {
        assert!(!said().contains("another copy of the game is open"), "the new game was kept out by the copy that started it:\n{}", said());
        if t0.elapsed().as_secs_f32() > patience(600.0) {
            timed_out(patience(600.0), "for the new game to start", &said());
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    assert!(new_copy(&said()).contains("a new game on planet 7"), "{}", said());
    // it takes its picture and ends, and lets go of the place in its turn (a lock that is held cannot be read)
    let lock = sessions(&saves).join("island-7.json.lock");
    while !picture.exists() || std::fs::read(&lock).is_err() {
        if t0.elapsed().as_secs_f32() > patience(1800.0) {
            timed_out(patience(1800.0), "for the new game to take its picture and end", &said());
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    // a new session is written at once; nothing was done by hand in the played one, so it is written over
    let now = Save::from_text(&std::fs::read_to_string(&file).unwrap()).unwrap();
    let was = Save::from_text(&String::from_utf8_lossy(&played)).unwrap();
    assert!(now.year == 1750 && now.started != was.started, "{now:?}");
    assert_eq!(files(&sessions(&saves)), ["island-7.json", "island-7.json.lock"]);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
#[ignore = "plays the game with --script, which needs a graphics adapter: run with -- --ignored --test-threads 1"]
fn a_game_killed_a_dozen_times_as_it_plays_is_gone_on_with_each_time() {
    let dir = scratch("killed");
    let saves = dir.join("saves");
    let file = sessions(&saves).join("island-7.json");
    let read = |p: &Path| Save::from_text(&std::fs::read_to_string(p).map_err(|e| e.to_string())?);
    let clear = "key:Escape;key:Escape;key:Escape;key:Escape";
    // the first copy begins the game; every copy then runs the clock at its fastest until it is killed
    // where it stands
    let begin = format!("{clear};click:Fastest;run:900");
    let go_on = format!("{clear};click:Fastest;run:900");
    let mut last: Option<Save> = None;
    for round in 0..12u64 {
        let copy = start(&saves, &["--keep", "--script", if round == 0 { &begin } else { &go_on }]);
        // it is playing when its save has moved on from where the last copy left it
        let t0 = Instant::now();
        loop {
            let now = read(&file).ok();
            if now.as_ref().is_some_and(|now| last.as_ref().is_none_or(|l| (now.year, now.orders.len()) > (l.year, l.orders.len()))) {
                break;
            }
            let said = copy.said_so_far();
            assert!(!said.contains("another copy of the game is open"), "round {round}: the copy killed before this one kept it out:\n{said}");
            if t0.elapsed().as_secs_f32() > patience(1200.0) {
                copy.crash();
                timed_out(patience(1200.0), &format!("round {round}: for the game to get going and save"), &said);
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        // some way into a year, or into its turn, or into the save of it: a different moment each round
        std::thread::sleep(Duration::from_millis(150 + round * 137 % 900));
        let said = copy.said_so_far();
        copy.crash();
        if round > 0 {
            assert!(said.contains("going on with the") && !said.contains("the latest save could not be read") && !said.contains("does not stand quite as it was saved") && !said.contains("could not be made again"), "round {round}:\n{said}");
        }
        // the latest is whole, the same game, and no further back than it had been seen; so are the years kept beside it
        let now = read(&file).unwrap_or_else(|e| panic!("round {round}: there is no latest save ({e})"));
        if let Some(l) = &last {
            assert_eq!(now.started, l.started, "round {round}: another game is in its place");
            assert!((now.year, now.month) >= (l.year, l.month) && now.orders.len() >= l.orders.len(), "round {round}: the game went back, from {} {} with {} orders to {} {} with {}", l.year, l.month, l.orders.len(), now.year, now.month, now.orders.len());
        }
        for name in files(&sessions(&saves)) {
            let known = ["island-7.json", "island-7.1.json", "island-7.2.json", "island-7.3.json", "island-7.json.lock", "island-7.writing.json", "island-7.1.copying.json"];
            assert!(known.contains(&name.as_str()), "round {round}: {name} is among the saved games");
            if name.ends_with(".json") && !name.contains("writing") && !name.contains("copying") {
                let year = read(&sessions(&saves).join(&name)).unwrap_or_else(|e| panic!("round {round}: {name} is not whole ({e})"));
                assert_eq!(year.started, now.started);
            }
        }
        last = Some(now);
    }
    // a dozen copies on, the game is some years in, and what is left loads to the island as it was
    // saved, to the last digit
    let last = last.unwrap();
    assert!(last.year >= 1755, "the game got no further than {}", last.year);
    let again = dir.join("again.json");
    let ran = game(&saves, &["--load", &text(&file), "--save", &text(&again), "--describe", "30,30"]);
    assert_eq!(ran.code, Some(0), "{}", ran.err);
    assert!(!ran.err.contains("does not stand quite as it was saved") && !ran.err.contains("could not be made again"), "{}", ran.err);
    let back = read(&again).unwrap();
    assert_eq!((back.year, back.month, &back.check, &back.orders, &back.waiting), (last.year, last.month, &last.check, &last.orders, &last.waiting));
    let _ = std::fs::remove_dir_all(&dir);
}
