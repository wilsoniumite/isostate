//! The same game on any number of threads (src/threads.rs). The year's
//! searches that read nothing of each other's results, the roads' courses,
//! each good's delivered prices, the paths from every town and the harbour
//! trusts' berths, are worked out on the core's own threads, and a player's
//! machine must play the gate's game whatever number of them it has.
//!
//! A short history on the land as it comes, planet 7's region half settled,
//! is played four ways side by side: with the roads' courses sought one after
//! another, heaviest first, each on the roads the last left, as they were
//! before the threads (`threads::in_turn`); on one thread; on four; and on as
//! many as the game takes on this machine, eight at the least. The opening and
//! every year after it must be the same to the byte in all four, but for the
//! seconds the measures took on the clock.
//!
//! What keeps the roads' courses so is a rule of their own
//! (docs/rules/courses.md, "A link's course"): a link's search reads nothing of
//! the book further than `APART` squares from its box, so the links far apart
//! are sought at once. All four games are held to it as they go
//! (`threads::checked`), as every debug build is.
#![allow(non_snake_case)]

use isostate_core::courses::TURNPIKE;
use isostate_core::state_file::{Keep, Writer};
use isostate_core::threads;
use isostate_core::*;

/// The last year played. The opening lays a course for every made road that
/// stands, the turnpikes' among them, in one search (`courses::open`), and in
/// its first years the roads that rose to turnpikes are sought again, many in
/// one year.
const END: i64 = 1753;

/// How a game is played.
#[derive(Clone, Copy)]
enum How {
    /// The roads' courses one after another (`threads::in_turn`).
    InTurn,
    /// On a pool of so many threads (`threads::with`).
    On(usize),
}

impl std::fmt::Display for How {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            How::InTurn => write!(f, "with the courses sought in turn"),
            How::On(1) => write!(f, "on one thread"),
            How::On(n) => write!(f, "on {n} threads"),
        }
    }
}

/// What a year's game is read as, each hashed: the whole of it, and apart
/// the parts the core's threads work out, to say where two games part.
const PARTS: [&str; 7] = ["the whole game", "the roads' courses (wc)", "the delivered prices (delta)", "the paths' costs (dist)", "the paths' trees (pred)", "the paths' orders (settle)", "the harbour trusts (ports)"];

/// A value's bytes as a game is saved (`state_file`), hashed as they are written.
fn hash<T: Keep>(v: &T) -> u64 {
    use std::hash::Hasher;
    let mut h = std::hash::DefaultHasher::new();
    let mut w = Writer::new(|b| h.write(&b));
    v.put(&mut w);
    w.finish();
    h.finish()
}

/// The game as it stands, read as `PARTS`; the seconds its measures took on
/// this machine (the books' `seconds`, the courses' searches' `secs`), which
/// are no part of the island, read as nothing.
fn read(s: &mut sim::Sim) -> [u64; 7] {
    let clocked = (s.st.acct.seconds, s.st.wc.searched.map(|x| x.secs));
    s.st.acct.seconds = 0.0;
    s.st.wc.searched.iter_mut().for_each(|x| x.secs = 0.0);
    let st = &s.st;
    let parts = [hash(&*s), hash(&st.wc), hash(&st.delta), hash(&st.dist), hash(&st.pred), hash(&st.settle), hash(&st.ports)];
    s.st.acct.seconds = clocked.0;
    s.st.wc.searched.iter_mut().zip(clocked.1).for_each(|(x, secs)| x.secs = secs);
    parts
}

/// The game played to `END` as `how` says: each year read (the opening as
/// the year before the first), and the most turnpikes' links sought in one
/// year's end.
fn play(how: How) -> (Vec<(i64, [u64; 7])>, usize) {
    let run = || {
        let mut P = test_params();
        P.seed = 7;
        landfall::set_start(&mut P, "half").unwrap();
        P.end_year = Some(END);
        let mut s = sim::start(&P, test_content());
        let mut years = vec![(s.year - 1, read(&mut s))];
        let sought = |s: &sim::Sim| s.st.wc.searched[TURNPIKE as usize].links;
        let (mut was, mut most) = (sought(&s), 0);
        while s.year <= END {
            sim::run_year(&mut s).expect("money is conserved");
            most = most.max(sought(&s) - was);
            was = sought(&s);
            years.push((s.year - 1, read(&mut s)));
        }
        (years, most)
    };
    match how {
        How::InTurn => threads::in_turn(run),
        How::On(n) => threads::with(n, run),
    }
}

#[test]
fn the_game_is_the_same_in_turn_on_one_thread_and_on_many() {
    let many = threads::pool().current_num_threads().max(8);
    let hows = [How::InTurn, How::On(1), How::On(4), How::On(many)];
    let runs: Vec<(Vec<(i64, [u64; 7])>, usize)> = std::thread::scope(|sc| {
        let hs: Vec<_> = hows.iter().map(|&how| sc.spawn(move || play(how))).collect();
        hs.into_iter().map(|h| h.join().unwrap_or_else(|e| std::panic::resume_unwind(e))).collect()
    });
    let (first, most) = &runs[0];
    // (the case the threads were made for: a year's end that seeks many turnpikes' courses at once)
    assert!(*most > 1, "no year's end sought more than one turnpike's course: {most}");
    println!("{} years played four ways; the most turnpikes' links sought in one year's end, {most}", first.len());
    for (how, (years, _)) in hows.iter().zip(&runs).skip(1) {
        assert_eq!(years.len(), first.len(), "{how}, other years were played");
        for ((year, a), (_, b)) in first.iter().zip(years) {
            let parted: Vec<&str> = PARTS.iter().zip(a.iter().zip(b)).filter(|(_, (x, y))| x != y).map(|(name, _)| *name).collect();
            assert!(parted.is_empty(), "{year}: the game {how} parted from the game {}: {}", hows[0], parted.join(", "));
        }
    }
}
