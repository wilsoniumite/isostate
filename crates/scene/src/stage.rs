//! The stage: which patches there are, who makes them, and which are shown.
//!
//! | | |
//! |---|---|
//! | `tree` | which patches are wanted round an eye, and which of those ready is seen where |
//! | `marks` | what a patch depends on, boiled down to one number |
//! | `dress` | a patch laid once, dressed for a month |
//!
//! [`look`] is called for every picture and must never wait. It only hands out work and
//! takes in what is finished. A patch stays as it is until the one that takes its place
//! lies ready, so nothing vanishes for a moment. While the eye moves, work goes first to where it is
//! going ([`Stage::heads_for`]), for by the time that is done it is there.
//!
//! What a patch looks like depends on the sight, the season and its place, and on nothing
//! that was drawn before. So it does not matter in which order patches are made, or by how
//! many threads.

mod dress;
mod marks;
pub(crate) mod tree;

use crate::ground::lay::{Laid, lay};
use crate::ground::relief::Relief;
use crate::ground::{Fenced, LARGEST, Scope, Taken, TakenRing, bounds_of, detail_of, side_m};
use crate::inner::{Bench, Made, PieceBook};
use crate::woods::Costume;
use crate::{Eye, GroundInk, GroundMesh, Part, Patch, PatchKey, Stage, When, fields, things, wild, woods};
use kit::{Kit, Piece};
use land::Terrain;
use record::Sight;
use std::collections::{BTreeMap, BTreeSet};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};
use tree::{Highs, Watch};

/// Patches kept though they are not shown, for an eye that turns back.
const SPARE: usize = 160;
/// Calls of [`look`] between two looks at whether a patch is still right.
const CHECK_EVERY: u64 = 24;
/// Finished patches taken in for one picture; more would be felt.
const A_PICTURE: usize = 8;
/// Days that one sight may be further on than the last and still be the next one of the same years, and no leap.
const NEXT_DAYS: i32 = 62;
/// After a week or month has been drawn the makers of land rest for as long as it took them, but no longer than this.
const REST: Duration = Duration::from_secs(2);
/// However far behind the land is, it does not stand still for longer than this.
const STILL: Duration = Duration::from_secs(10);
/// Steps of a year in which seasons are drawn.
const SEASONS: f32 = 48.0;
/// The smallest patch in which no fields are told apart. It is made in a fifth of the time of the next finer one.
const FAR: u8 = crate::ground::net::LAST_FINE + 1;

/// What is worked out once for a region, by whichever thread needs it first.
type Lasting = Arc<OnceLock<Relief>>;

/// What the stage keeps between pictures.
pub(crate) struct Inside {
    pub hills: f32,
    pub cut: bool,
    /// How large each piece is, for whoever points at one.
    pub sizes: Mutex<BTreeMap<u32, [f32; 3]>>,
    rows: BTreeMap<Piece, u32>,
    ready: BTreeMap<PatchKey, Ready>,
    /// What is being made, and for which news.
    in_work: BTreeSet<PatchKey>,
    /// What could not be made, and will be tried again when something has changed.
    failed: BTreeMap<PatchKey, u64>,
    inbox: Arc<Mutex<Vec<Finished>>>,
    pool: Option<rayon::ThreadPool>,
    threads: usize,
    ground: Option<(Arc<Terrain>, Lasting)>,
    pub highs: Arc<Highs>,
    last: Option<Last>,
    /// Goes up whenever the sight or the season is another.
    news: u64,
    /// When the news last went up, and how long it took until all in view showed it.
    since: Option<(Instant, Option<Duration>)>,
    /// A newer sight that waits until the last one is drawn.
    held: Option<(Arc<Sight>, When)>,
    /// Goes up when another region is looked at. What was begun for the old one is dropped.
    region: u64,
    calls: u64,
    roots: Vec<PatchKey>,
    wanted: Vec<PatchKey>,
    /// Where the eye is going, and what will be in view there, the most urgent first. Nothing while it rests.
    pub goal: Option<Eye>,
    ahead: Vec<PatchKey>,
    pub stands: Stands,
    /// All of these together, for whoever begins on one after a while and asks if it is still wanted.
    still: Arc<Mutex<Vec<PatchKey>>>,
    /// Larger ones that hold them, to fall back on.
    behind: Vec<PatchKey>,
    showing: BTreeSet<PatchKey>,
}

/// What the last call was about.
struct Last { sight: Arc<Sight>, eye: Eye, when: When, watch: Watch, hills: f32 }

/// The height of the ground on which the eye stands: it comes after the ground it looks at as if by a spring,
/// and never swings beyond it.
#[derive(Default)]
pub(crate) struct Stands {
    is: Option<Standing>,
    /// Lower than this the eye would be within a hill.
    least: f64,
}
struct Standing { eye: Eye, at: f64, there: f64, speed: f64, when: std::time::Instant }

impl Stands {
    /// How stiff the spring is, for each second: half a second and it is there.
    const PULLS: f64 = 10.0;

    pub fn lag(&self) -> f64 { self.is.as_ref().map_or(0.0, |s| s.at.max(self.least) - s.there) }
    pub fn at(&self) -> f64 { self.is.as_ref().map_or(0.0, |s| s.at.max(self.least)) }

    /// True while it is on its way.
    // A picture is made for somebody who looks at it, and goes by his clock.
    #[allow(clippy::disallowed_methods)]
    fn follow(&mut self, eye: &Eye, there: f64) -> bool {
        let now = std::time::Instant::now();
        let same = |s: &Standing| {
            let step = (eye.at[0] - s.eye.at[0]).hypot(eye.at[1] - s.eye.at[1]);
            // Whoever goes elsewhere at once is there at once.
            step < 0.5 * s.eye.far && (eye.far / s.eye.far.max(1.0)).ln().abs() < 0.7
        };
        let Some(s) = self.is.take().filter(same) else {
            self.is = Some(Standing { eye: *eye, at: there, there, speed: 0.0, when: now });
            return false;
        };
        let dt = now.duration_since(s.when).as_secs_f64().min(0.1);
        let (off, fades) = (s.at - there, (-Self::PULLS * dt).exp());
        let pull = s.speed + Self::PULLS * off;
        let (off, speed) = ((off + pull * dt) * fades, (s.speed - Self::PULLS * pull * dt) * fades);
        let rests = off.abs() < 2.0e-5 * eye.far && speed.abs() < 2.0e-4 * eye.far;
        self.is = Some(if rests { Standing { eye: *eye, at: there, there, speed: 0.0, when: now } } else { Standing { eye: *eye, at: there + off, there, speed, when: now } });
        !rests
    }
    fn settle(&mut self) { if let Some(s) = &mut self.is { (s.at, s.speed) = (s.there, 0.0); } }
}

struct Ready {
    patch: Arc<Patch>,
    laid: Arc<Laid>,
    marks: Marks,
    /// The news it was last held against, and at which call.
    news: u64,
    checked: u64,
    /// The call at which it was last chosen to be shown.
    shown: u64,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Marks { shape: u64, look: u64 }

struct Finished { key: PatchKey, region: u64, news: u64, what: Outcome }

enum Outcome {
    /// It is right as it is.
    Same,
    /// The eye had moved on before anybody began.
    Dropped,
    Made { made: Made, laid: Arc<Laid>, marks: Marks },
    Failed,
}

impl Inside {
    pub fn new() -> Inside {
        // The world is at work on other threads at the same time, and comes first.
        let threads = std::thread::available_parallelism().map_or(2, |n| n.get() / 2).clamp(1, 6);
        let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).thread_name(|i| format!("scene {i}")).build().ok();
        Inside {
            hills: 1.0,
            cut: false,
            sizes: Mutex::default(),
            rows: BTreeMap::new(),
            ready: BTreeMap::new(),
            in_work: BTreeSet::new(),
            failed: BTreeMap::new(),
            inbox: Arc::default(),
            pool,
            threads,
            ground: None,
            highs: Arc::default(),
            last: None,
            news: 0,
            since: None,
            held: None,
            region: 0,
            calls: 0,
            roots: Vec::new(),
            wanted: Vec::new(),
            goal: None,
            ahead: Vec::new(),
            stands: Stands::default(),
            still: Arc::default(),
            behind: Vec::new(),
            showing: BTreeSet::new(),
        }
    }

    /// The season last drawn, which may be held still.
    pub fn season(&self) -> Option<f32> { self.last.as_ref().map(|l| l.when.season) }

    /// What has to go on being shown, if a new sight comes too early. While the years run a new week or month may come before all patches
    /// show the last one. If each took the newest, every patch would show another day and the land would change for ever, here and there.
    fn not_yet(&mut self, sight: &Arc<Sight>) -> Option<(Arc<Sight>, When)> {
        let last = self.last.as_ref()?;
        let on = sight.day.0 - last.sight.day.0;
        if Arc::ptr_eq(&last.sight, sight) || !Arc::ptr_eq(&last.sight.land.terrain, &sight.land.terrain) || !(0..=NEXT_DAYS).contains(&on) { return None; }
        let (began, took) = self.since?;
        let took = match took {
            Some(took) => took,
            None if behind(self, last) > 0 => {
                if began.elapsed() > STILL { return None; }
                return Some((last.sight.clone(), last.when));
            }
            None => began.elapsed(),
        };
        let rests = began.elapsed() < took + took.min(REST);
        let shown = rests.then(|| (last.sight.clone(), last.when));
        self.since = Some((began, Some(took)));
        shown
    }

    /// Another region: nothing that is there can be used.
    fn forget(&mut self) {
        self.region += 1;
        self.held = None;
        self.ready.clear();
        self.in_work.clear();
        self.failed.clear();
        self.wanted.clear();
        self.ahead.clear();
        self.stands = Stands::default();
        self.showing.clear();
    }
}

pub(crate) fn look(stage: &mut Stage, sight: &Arc<Sight>, eye: &Eye, when: When) -> bool {
    match stage.inside.not_yet(sight) {
        Some((shown, its_when)) => {
            stage.inside.held = Some((sight.clone(), when));
            look_at(stage, &shown, eye, its_when)
        }
        None => {
            stage.inside.held = None;
            look_at(stage, sight, eye, when)
        }
    }
}

/// Patches in view that show an earlier day than they should. What is missing altogether does not count: it is made for the right day.
fn behind(inside: &Inside, last: &Last) -> usize {
    let old = |k: &&PatchKey| inside.ready.get(*k).is_some_and(|r| r.news != inside.news) && inside.failed.get(*k).is_none_or(|n| *n < inside.news);
    inside.showing.iter().filter(|k| last.watch.sees(**k)).filter(old).count()
}

fn look_at(stage: &mut Stage, sight: &Arc<Sight>, eye: &Eye, when: When) -> bool {
    let inside = &mut stage.inside;
    inside.calls += 1;
    if inside.ground.as_ref().is_none_or(|g| !Arc::ptr_eq(&g.0, &sight.land.terrain)) {
        inside.forget();
        inside.ground = Some((sight.land.terrain.clone(), Lasting::default()));
        inside.highs = Arc::new(Highs::of(&sight.land.terrain));
        inside.roots = tree::roots(&sight.land);
        inside.last = None;
    }
    let step = |w: &When| ((w.season * SEASONS).floor() as i32, w.day.0.div_euclid(365));
    let fresh = inside.last.as_ref().is_none_or(|l| !Arc::ptr_eq(&l.sight, sight) || step(&l.when) != step(&when));
    if fresh {
        inside.news += 1;
        inside.since = Some((Instant::now(), None));
    }
    let leans = inside.stands.follow(eye, crate::pick::looked_at_m(&sight.land, eye.at));
    inside.stands.least = if inside.cut { f64::MIN } else { crate::pick::least_height(&sight.land, eye, inside.hills as f64) };
    let goal = inside.goal.take().map(|g| further_on(eye, &g)).filter(|g| g != eye);
    let moved = fresh || inside.last.as_ref().is_none_or(|l| l.eye != *eye || l.hills != inside.hills);
    if moved {
        let watch = Watch::of(eye, &sight.land, inside.hills, &inside.highs);
        inside.wanted = tree::wanted(&inside.roots, &watch);
        // A picture of the whole comes first, however coarse, so that there is always
        // something behind what is still missing.
        inside.wanted.sort_by_cached_key(|k| (watch.urgent(*k), *k));
        inside.behind = tree::behind(&inside.wanted);
        inside.ahead = goal.map_or(Vec::new(), |goal| {
            let watch = Watch::of(&goal, &sight.land, inside.hills, &inside.highs);
            let mut all = tree::wanted(&inside.roots, &watch);
            all.retain(|k| watch.sees(*k));
            all.sort_by_cached_key(|k| (watch.urgent(*k), *k));
            all
        });
        if let Ok(mut still) = inside.still.lock() {
            still.clear();
            for list in [&inside.roots, &inside.wanted, &inside.ahead, &inside.behind] { still.extend(list); }
            still.extend(inside.ahead.iter().filter(|k| k.size <= FAR).map(|k| tree::holder(*k, FAR)));
            still.sort_unstable();
        }
        inside.last = Some(Last { sight: sight.clone(), eye: *eye, when, watch, hills: inside.hills });
    }
    let came = take_in(stage, A_PICTURE);
    let most = stage.inside.threads * 2;
    hand_out(stage, most, false);
    (came || moved) && show(stage, false) || leans
}

/// The eye it will be in a moment. Coming nearer it comes to rest where it is going. While it is pushed along
/// over the land the point it goes to runs on before it, and what lies further that way is wanted next.
fn further_on(now: &Eye, goal: &Eye) -> Eye {
    const FURTHER: f64 = 3.0;
    if (goal.far / now.far.max(1.0)).ln().abs() > 0.05 { return *goal; }
    let on = |i: usize| goal.at[i] + ((goal.at[i] - now.at[i]) * FURTHER).clamp(-now.far, now.far);
    Eye { at: [on(0), on(1)], ..*goal }
}

/// Puts what has become ready among the rest. True if anything new came.
fn take_in(stage: &mut Stage, most: usize) -> bool {
    let come: Vec<Finished> = match stage.inside.inbox.lock() {
        Ok(mut box_) => { let n = box_.len().min(most); box_.drain(..n).collect() }
        Err(_) => return false,
    };
    let mut new = false;
    for f in come {
        if f.region != stage.inside.region { continue; }
        stage.inside.in_work.remove(&f.key);
        let calls = stage.inside.calls;
        match f.what {
            Outcome::Dropped => {}
            Outcome::Same => if let Some(r) = stage.inside.ready.get_mut(&f.key) { (r.news, r.checked) = (f.news, calls); },
            Outcome::Failed => {
                stage.inside.failed.insert(f.key, f.news);
                // What stood there before stays, and is not asked about until there is news.
                if let Some(r) = stage.inside.ready.get_mut(&f.key) { (r.news, r.checked) = (f.news, calls); }
            }
            Outcome::Made { made, laid, marks } => {
                let patch = Arc::new(numbered(&mut stage.inside.rows, &mut stage.pieces, made));
                let shown = stage.inside.ready.get(&f.key).map_or(0, |r| r.shown);
                stage.inside.ready.insert(f.key, Ready { patch, laid, marks, news: f.news, checked: calls, shown });
                new = true;
            }
        }
    }
    new
}

/// Gives the pieces of a patch the numbers they have on the stage.
fn numbered(rows: &mut BTreeMap<Piece, u32>, pieces: &mut Vec<Piece>, made: Made) -> Patch {
    let Made { mut patch, pieces: own } = made;
    let numbers: Vec<u32> = own
        .into_iter()
        .map(|p| match rows.get(&p) {
            Some(n) => *n,
            None => {
                let n = pieces.len() as u32;
                pieces.push(p.clone());
                rows.insert(p, n);
                n
            }
        })
        .collect();
    let number = |n: &mut u32| *n = numbers.get(*n as usize).copied().unwrap_or(u32::MAX);
    for p in &mut patch.placed { number(&mut p.piece); }
    for m in &mut patch.movers { m.pieces.iter_mut().chain(&mut m.home).for_each(number); }
    patch
}

/// Starts work on what is missing, then on what may have changed.
fn hand_out(stage: &mut Stage, most: usize, at_once: bool) {
    let inside = &stage.inside;
    let Some(last) = &inside.last else { return };
    let mut free = most.saturating_sub(inside.in_work.len());
    if free == 0 { return; }
    let idle = |k: &PatchKey| !inside.in_work.contains(k) && inside.failed.get(k).is_none_or(|n| *n < inside.news);
    let mut start: Vec<PatchKey> = Vec::new();
    let first = inside.roots.iter().filter(|r| last.watch.sees(**r));
    // Where nothing but the coarsest is there, a patch of the size from which on one sees no fields is made
    // before the finer ones on it: it takes a fifth of the time of one of them and stands for four and more.
    let bare = |k: &&PatchKey| k.size < FAR && !inside.ready.contains_key(*k) && (k.size + 1..=FAR).all(|s| !inside.ready.contains_key(&tree::holder(**k, s)));
    let coarse: Vec<PatchKey> = if at_once { Vec::new() } else { inside.ahead.iter().chain(inside.wanted.iter().filter(|k| last.watch.sees(**k))).filter(bare).map(|k| tree::holder(*k, FAR)).collect() };
    let (ahead, later): (&[PatchKey], &[PatchKey]) = if at_once { (&[], &[]) } else { (&inside.ahead, &inside.behind) };
    // What is in view stands first among those wanted. Then all that is coarsest, also out of view: it is seen
    // wherever the eye turns to before anything finer is there.
    let in_view = inside.wanted.iter().filter(|k| last.watch.sees(**k));
    for k in first.chain(&coarse).chain(ahead).chain(in_view).chain(&inside.roots).chain(&inside.wanted).chain(later) {
        if free == 0 { break; }
        if inside.ready.contains_key(k) || !idle(k) || start.contains(k) { continue; }
        // Whoever waits for a picture waits for what is on it.
        if at_once && !last.watch.sees(*k) { continue; }
        start.push(*k);
        free -= 1;
    }
    // Those longest unchecked first; what is out of view can wait longer.
    let mut old: Vec<(u64, PatchKey)> = inside
        .ready
        .iter()
        .filter(|(k, r)| r.news != inside.news && idle(*k) && inside.showing.contains(*k))
        .filter(|(k, r)| at_once || inside.calls - r.checked >= if last.watch.sees(**k) { CHECK_EVERY } else { CHECK_EVERY * 5 })
        .map(|(k, r)| (r.checked, *k))
        .collect();
    old.sort_unstable();
    start.extend(old.into_iter().take(free).map(|o| o.1));
    let Some((_, relief)) = &inside.ground else { return };
    let jobs: Vec<Job> = start
        .iter()
        .map(|k| Job {
            key: *k,
            region: inside.region,
            news: inside.news,
            sight: last.sight.clone(),
            when: last.when,
            relief: relief.clone(),
            kit: stage.kit.clone(),
            old: inside.ready.get(k).map(|r| (r.laid.clone(), r.marks)),
            still: (!at_once).then(|| inside.still.clone()),
        })
        .collect();
    for job in jobs {
        stage.inside.in_work.insert(job.key);
        let inbox = stage.inside.inbox.clone();
        let task = move || {
            let (key, region, news) = (job.key, job.region, job.news);
            // One patch that cannot be made must not take the picture down with it.
            let dropped = job.old.is_none() && job.still.as_ref().is_some_and(|s| s.lock().is_ok_and(|s| s.binary_search(&key).is_err()));
            let what = if dropped { Outcome::Dropped } else { catch_unwind(AssertUnwindSafe(|| make(&job))).unwrap_or(Outcome::Failed) };
            if let Ok(mut box_) = inbox.lock() { box_.push(Finished { key, region, news, what }); }
        };
        match &stage.inside.pool {
            Some(pool) => pool.spawn(task),
            None => rayon::spawn(task),
        }
    }
}

/// Chooses what is seen where. True if that is anything else than before. For a picture by command, in which
/// everything in view is there, nothing coarse stands in for what lies beyond its edge.
fn show(stage: &mut Stage, whole: bool) -> bool {
    let inside = &mut stage.inside;
    let Some(last) = &inside.last else { return false };
    let mut keys = {
        let ready = &inside.ready;
        tree::seen(&inside.roots, &last.watch, &|k| ready.contains_key(&k))
    };
    if whole { keys.retain(|(of, at)| of == at || last.watch.sees(*at)); }
    let mut parts = Vec::with_capacity(keys.len());
    for (of, at) in &keys {
        if let Some(r) = inside.ready.get_mut(of) {
            r.shown = inside.calls;
            let (lo, side) = (bounds_of(*at).lo.m(), side_m(at.size));
            parts.push(Part { patch: r.patch.clone(), from: [lo.0, lo.1 + side], wide_m: side });
        }
    }
    let missing: BTreeSet<PatchKey> = if whole { BTreeSet::new() } else { inside.wanted.iter().filter(|k| !inside.ready.contains_key(*k)).map(|k| tree::holder(*k, LARGEST)).collect() };
    let under: Vec<Arc<Patch>> = missing.iter().filter_map(|k| inside.ready.get(k)).map(|r| r.patch.clone()).collect();
    inside.showing = keys.iter().map(|k| k.0).collect();
    let keys = &inside.showing;
    if inside.ready.len() > keys.len() + SPARE {
        // One that lies ready and waits for its brothers is not spare. If it went, it would be made
        // again and go again for ever, and the fine picture would never come.
        let wanted: BTreeSet<PatchKey> = inside.wanted.iter().chain(&inside.ahead).chain(&inside.behind).copied().collect();
        let mut spare: Vec<(u64, PatchKey)> =
            inside.ready.iter().filter(|(k, _)| !inside.showing.contains(*k) && !wanted.contains(*k) && !inside.roots.contains(*k)).map(|(k, r)| (r.shown, *k)).collect();
        spare.sort_unstable();
        let over = spare.len().saturating_sub(SPARE);
        for (_, k) in spare.into_iter().take(over) { inside.ready.remove(&k); }
    }
    let alike = |a: &[Arc<Patch>], b: &[Arc<Patch>]| a.len() == b.len() && a.iter().zip(b).all(|(a, b)| Arc::ptr_eq(a, b));
    let mut same = alike(&under, &stage.under);
    if !same { stage.under = under; }
    let there = parts.len() == stage.parts.len() && parts.iter().zip(&stage.parts).all(|(a, b)| Arc::ptr_eq(&a.patch, &b.patch) && a.from == b.from && a.wide_m == b.wide_m);
    if !there {
        same = false;
        // A patch that is seen in several places is one patch.
        let mut met: BTreeSet<PatchKey> = BTreeSet::new();
        stage.patches = parts.iter().filter(|p| met.insert(p.patch.key)).map(|p| p.patch.clone()).collect();
        stage.parts = parts;
    }
    !same
}

pub(crate) fn finish(stage: &mut Stage) {
    if let Some((sight, when)) = stage.inside.held.take()
        && let Some(eye) = stage.inside.last.as_ref().map(|l| l.eye)
    {
        look_at(stage, &sight, &eye, when);
    }
    stage.inside.stands.settle();
    loop {
        take_in(stage, usize::MAX);
        show(stage, true);
        let most = stage.inside.threads * 4;
        hand_out(stage, most, true);
        if stage.inside.in_work.is_empty() { break; }
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
}

/// Patches that nobody could lay, since whoever tried ran into a fault. Where one belongs there is a hole in the land.
pub(crate) fn given_up(stage: &Stage) -> usize { stage.inside.failed.keys().filter(|k| !stage.inside.ready.contains_key(*k)).count() }

pub(crate) fn has_land(stage: &Stage) -> bool {
    let inside = &stage.inside;
    inside.last.as_ref().is_some_and(|last| inside.roots.iter().filter(|k| last.watch.sees(**k)).all(|k| inside.ready.contains_key(k) || inside.failed.contains_key(k)))
}

/// Is there a newer sight that waits until the last one is drawn?
pub(crate) fn holds_back(stage: &Stage) -> bool { stage.inside.held.is_some() }

pub(crate) fn waiting(stage: &Stage) -> usize {
    let inside = &stage.inside;
    let Some(last) = &inside.last else { return 0 };
    // One that stands there and has not been held against the news yet is not done either: it may
    // still show last winter, or the year that was looked at before.
    let there = |k: &PatchKey| inside.ready.get(k).is_some_and(|r| r.news == inside.news || !inside.showing.contains(k));
    inside.wanted.iter().filter(|k| !there(k) && !inside.failed.contains_key(*k) && last.watch.sees(**k)).count()
}

// ---------------------------------------------------------------- making

struct Job {
    key: PatchKey,
    region: u64,
    news: u64,
    sight: Arc<Sight>,
    when: When,
    relief: Lasting,
    kit: Arc<dyn Kit>,
    old: Option<(Arc<Laid>, Marks)>,
    /// What is wanted by the time somebody begins on it.
    still: Option<Arc<Mutex<Vec<PatchKey>>>>,
}

fn make(job: &Job) -> Outcome {
    let relief = job.relief.get_or_init(|| Relief::of(&job.sight.land));
    let shape = marks::shape(&job.sight, relief, job.key, job.when);
    let (laid, before) = match &job.old {
        Some((laid, m)) if m.shape == shape => (laid.clone(), Some(m.look)),
        _ => (Arc::new(laid(&job.sight, relief, job.key, job.when, &*job.kit)), None),
    };
    let clothes = dress::clothes(&laid, &job.sight, job.when);
    let look = clothes.mark;
    if before == Some(look) { return Outcome::Same; }
    let made = dress::dress(&laid, clothes);
    Outcome::Made { made, laid, marks: Marks { shape, look } }
}

/// Puts everything in a patch in its place. What people have built comes first, because it
/// keeps its ground; then the ground is cut round it; then fences, trees and beasts go where
/// there is room.
fn laid(sight: &Sight, relief: &Relief, key: PatchKey, when: When, kit: &dyn Kit) -> Laid {
    let mut scope = Scope::new(sight, relief, key, when);
    let mut bench = Bench {
        sight,
        when,
        detail: detail_of(key.size),
        size: key.size,
        bounds: scope.bounds,
        from: scope.from,
        kit,
        courses: &scope.courses,
        pieces: PieceBook::default(),
        placed: Vec::new(),
        movers: Vec::new(),
        boats: Vec::new(),
        smoke: Vec::new(),
        taken: Vec::new(),
        shaped: GroundMesh::default(),
        trees: Vec::new(),
        fronts: Vec::new(),
        quays: Vec::new(),
        fords: Vec::new(),
        tipped: Vec::new(),
        towns: Vec::new(),
        moved: None,
        steads: Vec::new(),
    };
    things::put_up(&mut bench);
    scope.taken = Taken::new(&bench.taken, scope.from, side_m(key.size));
    let local = |list: &[base::Ring]| list.iter().map(|r| TakenRing::of(r, GroundInk::Masonry, scope.from)).collect::<Vec<_>>();
    (scope.fronts, scope.quays) = (local(&bench.fronts), local(&bench.quays));
    scope.fords = std::mem::take(&mut bench.fords);
    scope.towns = bench.towns.iter().map(|r| TakenRing::of(r, GroundInk::Town, scope.from)).collect();

    let mut out = Laid::new(key, scope.from);
    // In this order, because what is on the bench has these numbers already.
    for p in std::mem::take(&mut bench.pieces.rows) { out.numbered(Costume::Same(p)); }
    out.patch.placed.append(&mut bench.placed);
    out.patch.movers.append(&mut bench.movers);
    out.roaming.append(&mut bench.boats);
    out.patch.smoke.append(&mut bench.smoke);
    let runs = lay(&scope, &bench, &mut out);
    fields::fences(&scope, kit, &runs, &mut out);
    scope.fenced = Fenced::new(&runs, side_m(key.size));
    let clearings = fields::work::survey(&scope, &bench.taken, std::mem::take(&mut bench.steads), &mut out);
    if !clearings.is_empty() {
        // Trees keep off them as they do off a yard.
        bench.taken.extend(clearings.into_iter().map(|r| (r, GroundInk::ForestFloor)));
        scope.taken = Taken::new(&bench.taken, scope.from, side_m(key.size));
    }
    woods::plant(&scope, &bench.trees, &mut out);
    wild::animals(&scope, &mut out);
    out.tracts = std::mem::take(&mut scope.tracts);
    out
}
