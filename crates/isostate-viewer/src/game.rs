//! Playing a live game: the simulation's months and years taken into the
//! run, the clock driven, the opening card of a session gone on with, and the
//! surveyors' pegs where a works was built by hand.

// see the note at the top of ui.rs
#![allow(deprecated)]

use bevy::prelude::*;
use bevy::ui::FocusPolicy;

use crate::clock;
use crate::live::{self, Cmd, Live, Msg, SiteInfo};
use crate::look::{Look, TheLook};
use crate::meshkit::Builder;
use crate::replay::Replay;
use crate::ui::{text, UiState, BTN, INK, MUTED, RULE};
use crate::{scatter, world, Data, Pick, Picked, Timeline, UiFont};

#[derive(Resource, Default)]
pub struct Game {
    /// the answer about the picked cell, once it has come
    pub site: Option<SiteInfo>,
    /// the world has moved on since that answer: it stays on screen, but
    /// nothing can be ordered from it until the new answer comes
    site_stale: bool,
    /// the cell a question is out about
    pub asked: Option<usize>,
    /// how the last order went
    pub note: Option<(bool, String)>,
    /// an order is out
    pub busy: bool,
    /// how many orders have been answered, done or refused: raised by one for
    /// each answer, so that what reads it (the sandbox's inspector) sees every
    /// one, even one sent and answered within a frame
    pub answered: u64,
    /// the player stepped forward: where the clock is to stand once the
    /// months up to there have come (the start of a month, or the year's turn)
    pub follow: Option<f32>,
    /// bumped whenever what an answer shows must be redrawn
    pub version: u64,
    /// squares where works built by hand are to stand: ordered and waiting
    /// for the year's turn, or begun at the last one
    pending: Vec<usize>,
    /// months that have come and are not yet in the run's tables (`months_into_run`)
    held: Vec<Box<isostate_core::LiveMonth>>,
    /// a year that came while the one before was still on its way into the run
    /// (`Data::arriving`), with nothing after it read yet: it is read when that one is in
    next_year: Option<Msg>,
    /// the pegs as last drawn: the year on the clock, the years filled, and the squares
    marks: Option<(usize, usize, u64)>,
    /// the opening card of a session gone on with is up: the clock waits behind it
    welcoming: bool,
    /// an edit taken back, as the thread answered it, for `back::taken_back` to
    /// do what it asks (`pump` keeps it here and does nothing else with it)
    pub(crate) taken_back: Option<Box<live::TakenBack>>,
}

impl Game {
    /// A card that wants an answer is up: the opening card of a session gone
    /// on with. The clock stands still under it.
    pub fn modal(&self) -> bool {
        self.welcoming
    }

    /// An edit was taken back (back.rs): what was asked and answered about
    /// the island as it stood after it is let go, the stakes are those that
    /// stood then (`pegs`), the end of the game has not been reached, and the
    /// months that came and wait to go into the run are handed over, for the
    /// caller to keep those from before the copy.
    pub(crate) fn forget(&mut self, pegs: &[usize]) -> Vec<Box<isostate_core::LiveMonth>> {
        (self.site, self.site_stale, self.asked) = (None, true, None);
        (self.busy, self.follow) = (false, None);
        self.answered += 1;
        self.version += 1;
        self.pending = pegs.to_vec();
        self.marks = None;
        std::mem::take(&mut self.held)
    }

    /// For the scripted runs: which cards are up and how the last edit went.
    pub fn summary(&self) -> String {
        let card = if self.welcoming { "the welcome card is up" } else { "no card is open" };
        let note = match &self.note {
            Some((ok, text)) => format!("; the last edit {}: {text}", if *ok { "went through" } else { "was refused" }),
            None => String::new(),
        };
        format!("{card}{}{}{note}", if self.busy { ", an edit is out" } else { "" }, if self.follow.is_some() { ", stepping on" } else { "" })
    }
}

/// Whether a card that wants an answer was up when this frame began. A key
/// that closes or answers the card is the card's alone: read here, not from
/// `Game`, it stays so whichever system runs first, so Space on the welcome
/// card cannot also start the clock.
#[derive(Resource, Default)]
pub struct CardOpen(pub bool);

fn note_cards(game: Res<Game>, mut open: ResMut<CardOpen>) {
    open.0 = game.modal();
}

/// The card that opens a session gone on with.
#[derive(Component)]
pub struct Welcome;

/// On the opening card of a game gone on with: carry on, or start again.
#[derive(Component)]
struct ContinueButton;
/// A new game; `true` begins it at landfall, one town in a corner
/// (docs/rules/landfall.md), `false` on the settled island.
#[derive(Component)]
struct NewGameButton(bool);
/// The small print under them, which also says if a new game could not be started.
#[derive(Component)]
struct WelcomeHint;

#[derive(Resource)]
struct Marks(Handle<Mesh>);

pub fn plugin(app: &mut App) {
    app.init_resource::<Game>()
        .init_resource::<CardOpen>()
        .add_systems(First, note_cards)
        .add_systems(Startup, setup_marks.run_if(resource_exists::<Live>))
        .add_systems(PostStartup, welcome.run_if(resource_exists::<Live>))
        .add_systems(Update, (press_unattended, new_game_clicks, close_welcome).chain())
        .add_systems(
            Update,
            (
                // (a year is written into the run before its scenery is looked at and handed over:
                // see `year_systems`)
                pump.before(crate::rebuild_year),
                settle,
                drive,
                ask_site,
                // (before the keys step the clock, so a key that brings the clock to the present does not also play on from it)
                next_clicks.before(crate::time_input),
                step_note,
                pegs,
            )
                .chain()
                .run_if(resource_exists::<Live>),
        );
}

/// Write the months that have come into the run's tables: their series and their news.
fn months_into_run(game: &mut Game, data: &mut Data, ui: &mut UiState) {
    if game.held.is_empty() {
        return;
    }
    let r = std::sync::Arc::make_mut(&mut data.r);
    for m in game.held.drain(..) {
        live::apply_month(r, &m);
    }
    // a Markets panel that goes by the month has new figures to show
    if ui.tab == Some(crate::ui::Tab::Markets) && ui.by_month {
        ui.dirty += 1;
    }
}

/// A year written into a copy of the run off the main thread (`arrive`), with
/// the works' ground laid out on it, and the rest of what came with the year.
pub(crate) struct Arrived {
    r: Replay,
    slots: scatter::Slots,
    end: Box<live::YearEnd>,
    /// whether months were written in with it
    months: bool,
}

/// Write a year into the run and lay out the works' ground. The universities
/// stand after the simulation's works (`replay::stand_universities`): when the
/// year's new works come before them they move along the list, and their
/// ground moves with them (`Slots::shift_after`), so that each stands where it
/// stood; the new works are laid out in the places opened before them.
fn take_year(r: &mut Replay, g: &world::Ground, slots: &mut scatter::Slots, end: &live::YearEnd) {
    let before = firms_before(r);
    end.apply(r);
    lay_new_firms(r, g, slots, before);
}

/// How many works the run has before its universities, and how many universities: what
/// `lay_new_firms` is told of the run as it stood before a year was written in.
pub(crate) fn firms_before(r: &Replay) -> (usize, usize) {
    let unis = crate::replay::universities_standing(r);
    (r.header.firms.len() - unis, unis)
}

/// The works' ground once a year has been written into the run, which stood at `before`
/// (`firms_before`) until then: the census does as a game does (census.rs).
pub(crate) fn lay_new_firms(r: &Replay, g: &world::Ground, slots: &mut scatter::Slots, (before, unis): (usize, usize)) {
    let after = r.header.firms.len() - crate::replay::universities_standing(r);
    if after != before {
        if unis > 0 && slots.firm_pos.len() == before + unis {
            slots.shift_after(before, after - before);
        } else {
            slots.forget(before);
        }
    }
    scatter::place_new_firms(r, g, slots);
}

/// Off the main thread: copy the run, write in the months that waited and the
/// year, and lay out the works' ground on the island as it now stands.
fn arrive(r: &Replay, g: &world::Ground, slots: &scatter::Slots, held: Vec<Box<isostate_core::LiveMonth>>, end: Box<live::YearEnd>) -> Arrived {
    let t0 = std::time::Instant::now();
    let mut r = r.clone();
    let t1 = t0.elapsed().as_secs_f32();
    let months = !held.is_empty();
    for m in &held {
        live::apply_month(&mut r, m);
    }
    let t2 = t0.elapsed().as_secs_f32();
    let mut slots = slots.clone();
    take_year(&mut r, g, &mut slots, &end);
    if std::env::var_os("ISOSTATE_TIMING").is_some() {
        eprintln!(
            "year {} arrives, off the main thread: {:.0} ms ({:.0} copying the run, {:.0} writing in {} months and the year, {:.0} standing its new works)",
            end.year.year,
            t0.elapsed().as_secs_f32() * 1e3,
            t1 * 1e3,
            (t2 - t1) * 1e3,
            held.len(),
            (t0.elapsed().as_secs_f32() - t2) * 1e3
        );
    }
    Arrived { r, slots, end, months }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn pump(
    mut live: ResMut<Live>,
    mut data: ResMut<Data>,
    mut game: ResMut<Game>,
    mut tl: ResMut<Timeline>,
    mut ui: ResMut<UiState>,
    mut months: ResMut<live::Months>,
    mut toasts: ResMut<crate::Toasts>,
    time: Res<Time>,
    shots: Option<Res<crate::ShotPlanArgs>>,
    mut told: Option<ResMut<crate::inspector::Answers>>,
    mut rules: Option<ResMut<crate::rulebook::Known>>,
    mut hand_rows: Option<ResMut<crate::hand_tab::Pending>>,
) {
    let _frames = crate::frames::span(crate::frames::Sys::Pump);
    // the months the books kept from before the window opened, ahead of any that come
    if let Some(kept) = live.months_kept.take() {
        *months = kept;
    }
    // months that waited for a scenery build to let go of the run (or for a year on its way in)
    if !game.held.is_empty() && std::sync::Arc::strong_count(&data.r) == 1 && data.arriving.is_none() {
        months_into_run(&mut game, &mut data, &mut ui);
    }
    // a year written into a copy of the run off the main thread, its works' ground laid out:
    // once done, the copy is the run, and the rest of the year's coming is done below. The old
    // run and plots, which may be large, are let go of off the main thread.
    let mut written = None;
    if let Some(done) = data.arriving.as_mut().and_then(|t| bevy::tasks::futures::check_ready(t)) {
        data.arriving = None;
        let Arrived { r, slots, end, months } = done;
        let old = (std::mem::replace(&mut data.r, std::sync::Arc::new(r)), std::mem::replace(&mut data.slots, std::sync::Arc::new(slots)));
        bevy::tasks::AsyncComputeTaskPool::get().spawn(async move { drop(old) }).detach();
        // (a Markets panel that goes by the month has new figures to show)
        if months && ui.tab == Some(crate::ui::Tab::Markets) && ui.by_month {
            ui.dirty += 1;
        }
        written = Some(end);
    }
    loop {
        // the year just written in goes first, then a year that waited for the one before
        let (msg, in_run) = match written.take() {
            Some(end) => (Msg::Year(end), true),
            None => match game.next_year.take().or_else(|| live.try_recv()) {
                Some(m) => (m, false),
                None => break,
            },
        };
        // a year waits, and nothing after it is read, while the year before is still on its way
        // into the run: each year's works are laid out on the island as it stood that year. So does
        // an edit taken back, which forgets what that year brings
        if matches!(msg, Msg::Year(_) | Msg::TakenBack(_)) && !in_run && data.arriving.is_some() {
            game.next_year = Some(msg);
            break;
        }
        match msg {
            Msg::Month(m) => {
                months.add(&m);
                // the month's series and news go into the run, which a scenery build may still
                // hold: the whole run would be copied for it, so the month waits until it has let go
                // (and while a year is on its way in, until it is in)
                game.held.push(m);
                if std::sync::Arc::strong_count(&data.r) == 1 && data.arriving.is_none() {
                    months_into_run(&mut game, &mut data, &mut ui);
                }
                live.month_came();
                // the player stepped a month on: the clock goes to where it was sent
                // (a step to the year's turn waits for the year)
                if let Some(to) = game.follow.filter(|&to| to <= clock::at(data.latest(), live.months.min(11)) + 1e-3) {
                    game.follow = None;
                    tl.t = to;
                }
                ui.months += 1;
                // a month stepped on with the clock stopped: the panels are drawn again (while the
                // clock runs they wait for the year, or for it to stop)
                if !tl.playing {
                    game.version += 1;
                    ui.dirty += 1;
                }
            }
            Msg::Year(end) => {
                // the year into the run: its months first, then the year, then the works' ground
                // (new works are given it, and the cells where a works has outgrown its own are
                // laid out again). With a scenery build holding the run, which in a game at speed
                // is most of the time, the run is copied first. All of it took 20 to 660 ms of the
                // frame the year came in, so in a game it is done off the main thread on a copy of
                // the run, and the rest of this waits for it (above); the scenery waits for it, and
                // so does the next year. Stills, which wait for nothing, do it here as always.
                if !in_run {
                    if shots.is_some() {
                        months_into_run(&mut game, &mut data, &mut ui);
                        let Data { r, g, slots, .. } = &mut *data;
                        let r = std::sync::Arc::make_mut(r);
                        take_year(r, g, std::sync::Arc::make_mut(slots), &end);
                    } else {
                        let (r, g, slots) = (data.r.clone(), data.g.clone(), data.slots.clone());
                        let held = std::mem::take(&mut game.held);
                        data.arriving = Some(bevy::tasks::AsyncComputeTaskPool::get().spawn(async move { arrive(&r, &g, &slots, held, end) }));
                        continue;
                    }
                }
                let y = &end.year;
                live.year_came();
                if tl.built == Some(y.index) {
                    tl.built = None;
                }
                if game.follow.take().is_some() {
                    tl.t = y.index as f32;
                }
                game.pending = end.standing.pegs.clone();
                live.standing = end.standing.clone();
                // what became of the works built or closed by hand that waited for the year's turn:
                // each goes up in the hand's ink, done or refused (sandbox 7b)
                for (ok, line) in &end.carried {
                    toasts.say("hand", line, "the year's turn", time.elapsed_secs());
                    println!("sandbox: at the year's turn, {} {line}", if *ok { "done:" } else { "refused:" });
                }
                // and its row heads the Hand tab until its news comes with the next month
                if let Some(pending) = hand_rows.as_mut() {
                    let when = clock::news_time(data.r.y0, clock::at(data.latest(), 0)) + 0.5 / 12.0;
                    let in_news = crate::hand_tab::done_by_hand(&data.r).count();
                    for (_, line) in end.carried.iter().filter(|c| c.0) {
                        pending.add(when, line, in_news);
                    }
                }
                // the world has moved on: ask about the picked square again
                game.asked = None;
                game.site_stale = true;
                game.note = end.carried.iter().rev().find(|c| !c.0).map(|c| (false, c.1.clone()));
                game.version += 1;
                ui.dirty += 1;
            }
            Msg::Site(s) => {
                if game.asked == Some(s.cell) {
                    game.site = Some(s);
                    game.site_stale = false;
                    game.version += 1;
                }
            }
            Msg::Done { ok, text, standing } => {
                game.busy = false;
                game.answered += 1;
                game.pending = standing.pegs.clone();
                live.standing = standing;
                if !text.is_empty() || !ok {
                    game.note = Some((ok, text));
                }
                // the order changed the square: ask again before offering more
                game.asked = None;
                game.site_stale = true;
                game.version += 1;
            }
            // what the simulation knows of a thing: the inspector keeps the newest for each
            Msg::Told { thing, told: answer } => {
                if let Some(told) = told.as_mut() {
                    told.keep(thing, answer);
                }
            }
            // the rules as they stand: the Rules tab keeps the newest
            Msg::Rules(now) => {
                if let Some(rules) = rules.as_mut() {
                    rules.keep(*now);
                }
            }
            // an edit taken back: back::taken_back does what it asks, before anything after it is read
            Msg::TakenBack(to) => {
                game.taken_back = Some(to);
                break;
            }
            Msg::Failed(e) => {
                live.failed();
                game.follow = None;
                game.busy = false;
                game.note = Some((false, e));
                game.version += 1;
            }
            Msg::Unsaved(why) => live.unsaved = why,
        }
    }
}

/// Screenshots skip the opening card unless asked for.
fn cards_in_shots() -> bool {
    std::env::var_os("ISOSTATE_WELCOME").is_some()
}

/// Where the year on the clock stands against the years worked out. The next
/// year is asked for a little before the clock needs it, so that the years
/// roll without a stop; until the clock gets there, the newest year the
/// player has been shown is still the present as they see it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Now {
    /// a year gone by, which the player has gone back to look at
    Past,
    /// the newest year shown, with the next worked out and about to show:
    /// the simulation has moved on, so an order would land a year late
    Turning,
    /// the newest year there is: orders land here
    Present,
}

/// `k` is the year on the clock, `latest` the newest worked out and `seen`
/// the newest the clock has shown, all as indices.
pub fn now_of(k: usize, latest: usize, seen: usize) -> Now {
    if k >= latest {
        Now::Present
    } else if k >= seen {
        Now::Turning
    } else {
        Now::Past
    }
}

fn now(tl: &Timeline, data: &Data, live: &Live) -> Now {
    now_of((tl.t.floor() as usize).min(data.r.ny - 1), data.latest(), live.seen)
}

/// Stopped on the newest year shown while the next is already worked out,
/// the clock moves on to it: the simulation cannot go back, so the present is
/// there, and that is where orders can be given. (The player who steps back a
/// year on purpose is in the past and stays there.) And a clock that has just
/// stopped has the months played so far saved, and the panels drawn again
/// with what the family has in hand now (its cash came month by month while
/// the clock ran, and only the top bar followed it).
fn settle(mut live: ResMut<Live>, mut tl: ResMut<Timeline>, data: Res<Data>, mut game: ResMut<Game>, mut ui: ResMut<UiState>, mut was_playing: Local<bool>) {
    if !tl.playing && now(&tl, &data, &live) == Now::Turning {
        tl.t = data.latest() as f32;
    }
    let k = (tl.t.floor() as usize).min(data.latest());
    if k > live.seen {
        live.seen = k;
    }
    if *was_playing && !tl.playing {
        live.send(Cmd::Keep);
        game.version += 1;
        ui.dirty += 1;
    }
    *was_playing = tl.playing;
}

/// Ask for the months of the year in progress in time for the clock to roll
/// through them: each as late as will still have it ready by the time the
/// clock comes to its end, and December, which brings the year's end with it,
/// that much earlier. So at a year's turn the simulation stands there, and an
/// order is carried out at once, until January is nearly over.
fn drive(mut live: ResMut<Live>, mut game: ResMut<Game>, mut tl: ResMut<Timeline>, data: Res<Data>, cards: Res<CardOpen>) {
    let r = &data.r;
    if r.filled >= r.ny {
        game.follow = None;
        return;
    }
    // nothing is worked out under a card that waits for the player
    if cards.0 || game.modal() {
        return;
    }
    let latest = data.latest();
    let want = if let Some(to) = game.follow {
        // the player stepped on: the months up to there, and no further
        let need = (((to - latest as f32) * 12.0).round() as usize).clamp(1, 12);
        if need < 12 && live.months >= need {
            // they are there already (the clock had been taken back within the year)
            game.follow = None;
            tl.t = to;
        }
        need
    } else if tl.playing {
        clock::months_due(tl.t - latest as f32, clock::lead_years(live.month_took, clock::MONTH_GUESS, tl.speed), clock::lead_years(live.turn_took, clock::TURN_GUESS, tl.speed))
    } else {
        0
    };
    while live.asked < want {
        live.step();
    }
}

fn present(tl: &Timeline, data: &Data) -> bool {
    tl.t.floor() as usize >= data.latest()
}

pub(crate) fn ask_site(picked: Res<Picked>, tl: Res<Timeline>, data: Res<Data>, live: Res<Live>, mut game: ResMut<Game>) {
    let Some(Pick::Place { cell: c, .. }) = picked.what else {
        if game.asked.is_some() {
            game.asked = None;
            game.site = None;
        }
        return;
    };
    // (while the year turns the answer would be of a world about to change: it is asked for after)
    if present(&tl, &data) && !live.turning() && game.asked != Some(c) {
        game.asked = Some(c);
        // the last answer about this square stays up until the new one comes,
        // and so does word of how the last order about it went
        if game.site.as_ref().is_none_or(|s| s.cell != c) {
            game.site = None;
            game.note = None;
        }
        game.version += 1;
        live.send(Cmd::Site(c));
    }
}

/// Next month and To January: the clock stops, and steps on. In the past it
/// steps through what has been played; at the present the months are asked of
/// the simulation (`drive`) and the clock follows when they have come.
fn next_clicks(
    months: Query<&Interaction, (Changed<Interaction>, With<crate::ui::NextMonthButton>)>,
    years: Query<&Interaction, (Changed<Interaction>, With<crate::ui::YearEndButton>)>,
    keys: Res<ButtonInput<KeyCode>>,
    cards: Res<CardOpen>,
    mut game: ResMut<Game>,
    mut tl: ResMut<Timeline>,
    data: Res<Data>,
) {
    // the keys: Right (or the full stop) a month on, Page Up to the year's turn; in the
    // past they step through the years as they always did (`time_input`)
    let at_present = present(&tl, &data);
    let key = |k: KeyCode| !cards.0 && at_present && keys.just_pressed(k);
    let month = months.iter().any(|i| *i == Interaction::Pressed) || key(KeyCode::ArrowRight) || key(KeyCode::Period);
    let year = years.iter().any(|i| *i == Interaction::Pressed) || key(KeyCode::PageUp);
    if !month && !year {
        return;
    }
    tl.playing = false;
    let latest = data.latest();
    let to = if year { tl.t.floor() + 1.0 } else { clock::next_month(tl.t) };
    if !at_present {
        // the months of a year gone by are all there
        tl.t = to.min(latest as f32);
        game.follow = None;
    } else if data.r.filled < data.r.ny {
        game.follow = Some(to.min((latest + 1) as f32));
    }
}

/// The line under the date: what the clock is doing, and when an order given
/// now would be carried out (in a sandbox, the month the hand acts in).
fn step_note(live: Res<Live>, data: Res<Data>, tl: Res<Timeline>, mut q: Query<&mut Text, With<crate::ui::StepNote>>) {
    let r = &data.r;
    let when = now(&tl, &data, &live);
    let s = if live.unsaved.is_some() {
        // the terminal has the reason; here it must not pass unseen
        "the game could not be saved".to_string()
    } else if r.filled >= r.ny && when != Now::Past {
        "the last year is over".to_string()
    } else if tl.playing {
        // (the pace and nothing else while the clock runs: at a year a second the year is
        // turning for half of every second, and a line that said so would flicker)
        clock::speed_at(tl.speed).map_or(String::new(), |s| s.pace.to_string())
    } else if live.turning() {
        "the year is turning\u{2026}".to_string()
    } else if when == Now::Past {
        "looking back".to_string()
    } else if live.at_turn() {
        "the year's turn".to_string()
    } else {
        // the month the simulation has reached, dated as an edit's answer is (sandbox.rs, `answers`)
        format!("the hand acts in {}", clock::month_year(clock::date(r.y0, clock::at(data.latest(), live.months.min(11)))))
    };
    for mut t in &mut q {
        if t.0 != s {
            t.0 = s.clone();
        }
    }
}

/// When the year in progress ends, two ways: "the end of 1784", and
/// "January 1785", when a works built by hand is begun.
pub fn turn_words(y0: i32, latest: usize) -> (String, String) {
    let year = y0 + latest as i32 + 1;
    (format!("the end of {year}"), format!("January {}", year + 1))
}

// ------------------------------------------------------------------ surveyors' pegs

fn setup_marks(mut commands: Commands, look: Res<TheLook>, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    let h = meshes.add(crate::placeholder_mesh());
    let mat = crate::vertex_coloured(&mut materials, &look, look.surfaces.boats_and_marks);
    // (the marks span the island, so they are never culled, and the engine need not read every
    // corner of them for their box each time they are built)
    commands.spawn((Mesh3d(h.clone()), MeshMaterial3d(mat), bevy::camera::visibility::NoFrustumCulling));
    commands.insert_resource(Marks(h));
}

/// Surveyors' pegs and a sign where a works was ordered this year.
fn stakes(b: &mut Builder, lk: &Look, g: &world::Ground, r: &Replay, cell: usize, colour: [f32; 4]) {
    let (cx, cz) = ((cell % r.w) as f32 + 0.5, (cell / r.w) as f32 + 0.5);
    let at = |x: f32, z: f32| Vec3::new(x, world::height_at(g, x, z).max(0.0), z);
    let peg = *lk.marks.peg;
    let c = [at(cx - 0.12, cz - 0.09), at(cx + 0.12, cz - 0.09), at(cx + 0.12, cz + 0.09), at(cx - 0.12, cz + 0.09)];
    for p in c {
        b.block(p, 0.01, 0.01, 0.03, 0.0, peg, Some(peg), 0.01);
    }
    for i in 0..4 {
        b.beam(c[i] + Vec3::Y * 0.022, c[(i + 1) % 4] + Vec3::Y * 0.022, 0.003, colour);
    }
    // a little board on a post, in the hand's ink
    let s = at(cx - 0.14, cz + 0.12);
    b.beam(s, s + Vec3::Y * 0.07, 0.006, *lk.marks.pole);
    b.block(s + Vec3::Y * 0.05, 0.05, 0.006, 0.03, 0.3, colour, Some(colour), 0.0);
}

/// The pegs where works built by hand are to stand, drawn again when the
/// year on the clock, the run or the squares change. They stand in the
/// present only (and while the year turns, so they do not blink once a year).
fn pegs(mut game: ResMut<Game>, tl: Res<Timeline>, data: Res<Data>, look: Res<TheLook>, live: Res<Live>, marks: Option<Res<Marks>>, mut meshes: ResMut<Assets<Mesh>>) {
    let _frames = crate::frames::span(crate::frames::Sys::Marks);
    let Some(marks) = marks else { return };
    if data.arriving.is_some() {
        return;
    }
    let k = (tl.t.floor() as usize).min(data.r.ny - 1);
    let front = now(&tl, &data, &live) != Now::Past;
    let squares = if front { game.pending.iter().fold(game.pending.len() as u64, |h, &c| h.wrapping_mul(31).wrapping_add(c as u64 + 1)) } else { 0 };
    let key = (k, data.r.filled, squares);
    if game.marks == Some(key) {
        return;
    }
    game.marks = Some(key);
    let mut b = Builder::default();
    if front {
        let ink = crate::sandbox::HAND_INK.to_srgba();
        for &c in &game.pending {
            stakes(&mut b, &look, &data.g, &data.r, c, [ink.red, ink.green, ink.blue, 1.0]);
        }
    }
    if let Some(mut m) = meshes.get_mut(&marks.0) {
        // (kept by the renderer alone: nothing reads it back, and the extract need not copy it)
        *m = crate::non_empty(b);
    }
}

/// A menu choice stands in for Continue on the opening card only when
/// there is nothing on that card the player needs to know about replay.
fn direct_resume(menu_load: bool, resumed: Option<&live::Resumed>) -> bool {
    menu_load && resumed.is_some_and(|back| resumed_note(back).is_none())
}

/// A session gone on with opens on a card saying where it was left (unless
/// it was opened from the menu with nothing to say: `direct_resume`). A new
/// game opens on nothing: the region is there to look at.
#[allow(clippy::too_many_arguments)]
fn welcome(mut commands: Commands, data: Res<Data>, live: Res<Live>, font: Res<UiFont>, mut game: ResMut<Game>, shots: Option<Res<crate::ShotPlanArgs>>, mut toasts: ResMut<crate::Toasts>, time: Res<Time>) {
    // works ordered since the last year (in a game gone on with) keep their pegs
    game.pending = live.ordered.clone();
    // screenshots skip it unless asked for
    if shots.is_some() && !cards_in_shots() {
        return;
    }
    // a saved game was in the session's place and could not be gone on with: why this is a new one, and that the file is kept
    if let Some(name) = &live.unread {
        toasts.say("game", &unread_note(name), "The game", time.elapsed_secs());
    }
    let direct = shots.is_none() && live.kept && live.unread.is_none() && live.unsaved.is_none()
        && direct_resume(crate::start_page::loaded_from_menu(), live.resumed.as_ref());
    if direct {
        return;
    }
    if let Some(back) = &live.resumed {
        game.welcoming = true;
        let over = data.r.filled >= data.r.ny;
        let edits = back.orders + back.refused > 0 || !live.standing.waiting.is_empty();
        // (its name: the one given it, or the island's)
        let seed = data.r.header.meta.seed;
        let name = crate::saves::save_name(crate::saves::name_given(&crate::saves::folder(), live.started).as_deref(), seed);
        session_card(&mut commands, &font.0, seed, &name, back, over, &begin_again_hint(seed, data.r.y0, edits, back.same_land));
    }
}

/// What a new game says when a file was in the session's place and nothing
/// in it could be gone on with (a save cut short, one from a later version of
/// the game, some other file): that this is why the game is new, and that the
/// file is kept, under `name`.
pub fn unread_note(name: &str) -> String {
    format!("The saved game that was here could not be read, so this is a new one. That file is not written over: it is set aside as {name}, and the terminal says what is wrong with it.")
}

/// A key that only goes with others, or belongs to the desktop. Alt on its
/// way to Alt-Tab, or the key that takes a picture of the screen, is not the
/// player beginning the game.
fn goes_with_others(k: &KeyCode) -> bool {
    use KeyCode::*;
    matches!(k, AltLeft | AltRight | ControlLeft | ControlRight | ShiftLeft | ShiftRight | SuperLeft | SuperRight | PrintScreen | CapsLock | NumLock | ScrollLock)
}

/// What a save that could not be played again as it was is owed in words:
/// that it is an earlier one than the last, that its planet was made anew by
/// this version, how many edits were refused, and that the region stands
/// differently.
pub fn resumed_note(back: &live::Resumed) -> Option<String> {
    let all = back.orders + back.refused;
    let earlier = (back.passed_over > 0).then(|| format!("The last save could not be read, so this is an earlier one, from {}.", back.year));
    let which = |n: usize| match (n, all) {
        (_, 1) => "Your one edit".to_string(),
        (n, all) if n == all => format!("All {} of your edits", crate::ui::number_word(all)),
        (n, all) => format!("{} of your {} edits", crate::ui::capitalised(&crate::ui::number_word(n)), crate::ui::number_word(all)),
    };
    let rules = match (&back.anew, back.refused, back.drifted) {
        // a save of 0.4: its planet is made anew, so its ground, its towns and their names are new
        // (`Save::planet_anew`), and the years cannot have played out as they did
        (Some(anew), refused, _) => {
            let mut v = vec![format!("Saved by version {}. This version makes its planet anew.", anew.version), "The region, its towns and their names are new.".to_string()];
            if refused > 0 {
                // (the file that still holds those orders is set aside before this game is saved in its place: `Saver::write`)
                v.push(format!("{} could not be made again. The save as it was is set aside whole.", which(refused)));
            }
            Some(v.join(" "))
        }
        (None, 0, false) => None,
        (None, 0, true) => Some("The rules have changed since this game was saved, so the years have played out a little differently.".to_string()),
        (None, n, _) => {
            // (the file that still holds those orders is set aside before this game is saved in its place: `Saver::write`)
            Some(format!("The rules have changed since this game was saved. {} could not be made again, so some things stand differently. The save as it was is kept.", which(n)))
        }
    };
    match (earlier, rules) {
        (Some(a), Some(b)) => Some(format!("{a} {b}")),
        (a, b) => a.or(b),
    }
}

/// What the card of a game gone on with says of how it began, where its
/// start's two switches are not the start's own (docs/rules/landfall.md, "The
/// start's switches") or its island's settings are not the usual island's
/// (isostate_core::island): "Landfall · no settlers · no technology from
/// abroad", "Settled island · rain 600 mm/yr · coal ×2". None for a start as
/// it comes on the usual island, which the card says nothing of.
pub fn begun_line(back: &live::Resumed) -> Option<String> {
    let words: Vec<String> = crate::saves::switch_words(back.switches).into_iter().map(String::from).chain(crate::saves::island_words(&back.island)).collect();
    if words.is_empty() {
        return None;
    }
    let start = if back.landfall { "Landfall" } else { "Settled" };
    Some(std::iter::once(start.to_string()).chain(words).collect::<Vec<_>>().join(" \u{00b7} "))
}

/// What a sandbox's card says of the session gone on with: when it was left,
/// and how much in it was done by hand.
pub fn session_left_words(back: &live::Resumed, over: bool) -> String {
    let done = match back.by_hand {
        0 => "with nothing done by hand".to_string(),
        1 => "with one edit by hand".to_string(),
        n => format!("with {} edits by hand", crate::ui::number_word(n)),
    };
    format!("As you left it in {}, {done}.", back.date(over))
}

/// What a sandbox's card says under Begin again: what becomes of the session
/// on the table. One with an edit in it is set aside whole; one with none is
/// not kept, since the same planet makes it again (`saves::holds_orders`);
/// unless the new session's land is not this one's (`same_land` false: a
/// session of 0.4, whose planet this version made anew), when it is written
/// over all the same and its region cannot be made again.
pub fn begin_again_hint(seed: u64, first_year: i32, has_edits: bool, same_land: bool) -> String {
    match (has_edits, same_land) {
        (true, true) => format!("Begin again starts planet {seed} anew in {first_year} and keeps this session beside it."),
        (true, false) => format!("Begin again starts planet {seed} in {first_year}, as this version makes it. This session is set aside beside it."),
        (false, true) => format!("Begin again starts planet {seed} anew in {first_year}. Nothing was done by hand in this session, so it is not kept beside the new one: the same planet makes it again."),
        (false, false) => format!("Begin again starts planet {seed} in {first_year}, as this version makes it. This session had no edits, so the new one takes its place. Its region cannot be made again."),
    }
}

/// The card a session gone on with opens on (docs/designs/sandbox.md at v0.6.0,
/// section 5): in the hand's ink, saying which island and where it was left,
/// with Go on and Begin again.
#[allow(clippy::too_many_arguments)]
fn session_card(commands: &mut Commands, f: &Handle<Font>, seed: u64, name: &str, back: &live::Resumed, over: bool, hint: &str) {
    let ink = crate::sandbox::HAND_INK;
    commands
        .spawn((
            Node { position_type: PositionType::Absolute, left: Val::Px(0.0), right: Val::Px(0.0), top: Val::Px(0.0), bottom: Val::Px(0.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
            BackgroundColor(Color::srgba(0.18, 0.14, 0.10, 0.18)),
            GlobalZIndex(50),
            Interaction::default(),
            FocusPolicy::Block,
            Welcome,
        ))
        .with_children(|wrap| {
            wrap.spawn((
                Node { flex_direction: FlexDirection::Column, width: Val::Px(400.0), padding: UiRect::axes(Val::Px(26.0), Val::Px(20.0)), row_gap: Val::Px(7.0), border_radius: BorderRadius::all(Val::Px(18.0)), ..default() },
                BackgroundColor(crate::ui::PAPER),
                BoxShadow::new(Color::srgba(0.25, 0.18, 0.10, 0.28), Val::Px(0.0), Val::Px(6.0), Val::Px(0.0), Val::Px(22.0)),
            ))
            .with_children(|c| {
                c.spawn(text(f, name, 24.0, ink));
                if name != crate::ui::island_name(seed) {
                    c.spawn(text(f, &crate::ui::island_name(seed), 14.0, MUTED));
                }
                c.spawn(text(f, &session_left_words(back, over), 15.0, INK));
                if let Some(line) = begun_line(back) {
                    c.spawn(text(f, &line, 13.5, MUTED));
                }
                if let Some(note) = resumed_note(back) {
                    c.spawn((
                        Node { margin: UiRect::top(Val::Px(4.0)), padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)), border_radius: BorderRadius::all(Val::Px(10.0)), ..default() },
                        BackgroundColor(Color::srgb(0.97, 0.89, 0.74)),
                    ))
                    .with_children(|n| {
                        n.spawn(text(f, &note, 13.5, Color::srgb(0.45, 0.29, 0.10)));
                    });
                }
                c.spawn((Node { height: Val::Px(1.0), margin: UiRect::vertical(Val::Px(5.0)), ..default() }, BackgroundColor(RULE)));
                c.spawn(Node { column_gap: Val::Px(10.0), align_items: AlignItems::Center, ..default() }).with_children(|row| {
                    // (two words and a date, so that a script's click:Go on finds the button by its own words)
                    row.spawn((
                        Node { column_gap: Val::Px(4.5), padding: UiRect::axes(Val::Px(15.0), Val::Px(7.0)), border_radius: BorderRadius::all(Val::Px(11.0)), ..default() },
                        BackgroundColor(ink),
                        Interaction::default(),
                        FocusPolicy::Block,
                        ContinueButton,
                    ))
                    .with_children(|b| {
                        b.spawn(text(f, "Go on", 15.0, Color::WHITE));
                        b.spawn(text(f, &format!("from {}", back.date(over)), 15.0, Color::WHITE));
                    });
                    row.spawn((
                        Node { padding: UiRect::axes(Val::Px(15.0), Val::Px(7.0)), border_radius: BorderRadius::all(Val::Px(11.0)), ..default() },
                        BackgroundColor(BTN),
                        Interaction::default(),
                        FocusPolicy::Block,
                        crate::ui::Hoverable,
                        NewGameButton(false),
                    ))
                    .with_children(|b| {
                        b.spawn(text(f, "Begin again", 15.0, INK));
                    });
                });
                c.spawn((text(f, hint, 12.5, MUTED), Node { margin: UiRect::top(Val::Px(5.0)), ..default() }, WelcomeHint));
            });
        });
}

/// Nobody at the pointer: ISOSTATE_WELCOME=continue or =new presses that
/// button of the opening card, once, so that what the buttons do can be
/// checked from the terminal (in a screenshot run, or with a window).
fn press_unattended(
    mut pressed: Local<bool>,
    mut go_on: Query<&mut Interaction, (With<ContinueButton>, Without<NewGameButton>)>,
    mut new_game: Query<(&mut Interaction, &NewGameButton), Without<ContinueButton>>,
) {
    if *pressed {
        return;
    }
    let button = match std::env::var("ISOSTATE_WELCOME").as_deref() {
        Ok("continue") => go_on.single_mut().ok(),
        // (the plain new game, not the one from landfall)
        Ok("new") => new_game.iter_mut().find(|(_, b)| !b.0).map(|(i, _)| i),
        _ => return,
    };
    if let Some(mut i) = button {
        *i = Interaction::Pressed;
        *pressed = true;
        eprintln!("pressing the card's button, as ISOSTATE_WELCOME asks");
    }
}

/// Start the program again on a new game, and leave this one. The game being
/// left is already saved; the new one sets it aside when it is first saved.
fn new_game_clicks(
    q: Query<(&Interaction, &NewGameButton), Changed<Interaction>>,
    data: Res<Data>,
    mut hint: Query<&mut Text, With<WelcomeHint>>,
    mut exit: MessageWriter<AppExit>,
) {
    let Some(landfall) = q.iter().find(|(i, _)| **i == Interaction::Pressed).map(|(_, b)| b.0) else {
        return;
    };
    // on the island on the table: a save that was loaded may be of another than the arguments name
    let args = crate::command_line();
    let scripted = args.iter().any(|a| a == "--script");
    let args = crate::saves::new_game_args(&args, data.r.header.meta.seed, landfall);
    let button = "Begin again";
    if scripted {
        // a scripted run is one program from start to end: say what would be started, and stop
        println!("script: {button} would start the program again with: {}", args.join(" "));
        exit.write(AppExit::Success);
        return;
    }
    // (this copy holds the place the game is kept in until it has closed: the new one is told to wait for it)
    let started = crate::start_page::launch(&args, true);
    match started {
        Ok(_) => {
            eprintln!("starting again on a new session");
            exit.write(AppExit::Success);
        }
        Err(e) => {
            eprintln!("a new game could not be started: {e}");
            for mut t in &mut hint {
                t.0 = "A new session could not be started from here. Close the game and start it again with --new.".to_string();
            }
        }
    }
}

/// Somebody is at the window: not a script, not pictures (what's new opens
/// only then).
#[derive(Resource)]
pub struct Attended(pub bool);

fn close_welcome(
    mut commands: Commands,
    q: Query<(Entity, &Interaction), With<Welcome>>,
    go_on: Query<&Interaction, With<ContinueButton>>,
    new_game: Query<&Interaction, With<NewGameButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    game: Option<ResMut<Game>>,
) {
    // Begin again leaves the card up until the program starts again
    if new_game.iter().any(|i| *i == Interaction::Pressed) {
        return;
    }
    let go_on = go_on.iter().any(|i| *i == Interaction::Pressed);
    for (e, i) in &q {
        if *i == Interaction::Pressed || go_on || keys.get_just_pressed().any(|k| !goes_with_others(k)) {
            commands.entity(e).despawn();
            if let Some(mut game) = game {
                game.welcoming = false;
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_clean_menu_load_skips_the_welcome() {
        let back = live::Resumed {
            year: 1790, month: 5, orders: 2, refused: 0, drifted: false, passed_over: 0, by_hand: 1,
            landfall: true, switches: Default::default(), island: Default::default(), anew: None, same_land: true,
        };
        assert!(direct_resume(true, Some(&back)));
        assert!(!direct_resume(false, Some(&back)));
        assert!(!direct_resume(true, None));
        for warning in [
            live::Resumed { refused: 1, ..back.clone() },
            live::Resumed { drifted: true, ..back.clone() },
            live::Resumed { passed_over: 1, ..back.clone() },
            live::Resumed { anew: Some(live::Anew { version: "0.4.2".into() }), ..back },
        ] {
            assert!(!direct_resume(true, Some(&warning)));
        }
    }

    #[test]
    fn the_present_is_the_newest_year_and_the_past_is_what_was_left_behind() {
        // the clock on the newest year there is
        assert_eq!(now_of(36, 36, 36), Now::Present);
        // the next year has been fetched ahead and the clock has not got there
        assert_eq!(now_of(36, 37, 36), Now::Turning);
        // the clock got there
        assert_eq!(now_of(37, 37, 36), Now::Present);
        // stepped back a year on purpose, or scrubbed far back and playing up
        // to the front again: the past until the clock is on the newest year
        assert_eq!(now_of(36, 37, 37), Now::Past);
        assert_eq!(now_of(3, 37, 37), Now::Past);
    }

    #[test]
    fn a_key_held_with_others_does_not_close_the_welcome() {
        for k in [KeyCode::AltLeft, KeyCode::ShiftRight, KeyCode::ControlLeft, KeyCode::SuperLeft, KeyCode::PrintScreen] {
            assert!(goes_with_others(&k), "{k:?}");
        }
        for k in [KeyCode::Space, KeyCode::Enter, KeyCode::Escape, KeyCode::KeyA, KeyCode::ArrowRight] {
            assert!(!goes_with_others(&k), "{k:?}");
        }
    }

    /// The clock and the simulation thread in miniature, at 30 frames a
    /// second: `month_secs` to work out a month and `turn_secs` more for the
    /// year's end. Returns the frames the clock stood waiting at a month's
    /// end, those it stood waiting at the year's end, and the share of frames
    /// in which the simulation stood at a year's turn (so an order given then
    /// would be carried out at once).
    fn play(speed: f32, month_secs: f32, turn_secs: f32, years: usize) -> (u32, u32, f32) {
        let dt = 1.0 / 30.0;
        let (mut t, mut latest, mut months, mut asked) = (0.0f32, 0usize, 0usize, 0usize);
        let (mut month_took, mut turn_took) = (None, None);
        // when each piece of work asked for will be done
        let mut due: std::collections::VecDeque<f32> = Default::default();
        let mut busy_until = 0.0f32;
        let (mut waited_month, mut waited_turn, mut at_turn, mut frames) = (0u32, 0u32, 0u32, 0u32);
        let mut now = 0.0f32;
        while latest < years {
            now += dt;
            // what was asked for arrives
            while due.front().is_some_and(|&d| now >= d) {
                due.pop_front();
                months += 1;
                if months == 12 {
                    (latest, months, asked) = (latest + 1, 0, 0);
                    turn_took = Some(month_secs + turn_secs);
                } else {
                    month_took = Some(month_secs);
                }
            }
            // the clock runs, and waits inside the first month still to come
            let cap = clock::frontier(latest, months);
            if t + dt * speed > cap {
                if months == 11 { waited_turn += 1 } else { waited_month += 1 }
            }
            t = (t + dt * speed).min(cap);
            let want = clock::months_due(t - latest as f32, clock::lead_years(month_took, clock::MONTH_GUESS, speed), clock::lead_years(turn_took, clock::TURN_GUESS, speed));
            while asked < want {
                asked += 1;
                busy_until = busy_until.max(now) + month_secs + if asked == 12 { turn_secs } else { 0.0 };
                due.push_back(busy_until);
            }
            frames += 1;
            // (for the moment between a year arriving and the clock reaching its turn, orders wait)
            at_turn += (asked == 0 && t >= latest as f32) as u32;
        }
        (waited_month, waited_turn, at_turn as f32 / frames as f32)
    }

    #[test]
    fn the_months_roll_without_a_stop_at_every_speed() {
        // a month takes 15 ms to work out and the year's end a quarter of a second more
        for s in clock::SPEEDS {
            let years = if s.rate < 0.2 { 4 } else { 20 };
            let (waited_month, waited_turn, at_turn) = play(s.rate, 0.015, 0.25, years);
            if s.rate <= 1.0 {
                // (before a month or a year has been timed the clock goes by a guess of how long they take)
                assert!(waited_month <= 2, "{}: the clock stood {waited_month} frames at a month's end", s.name);
                assert!(waited_turn <= 2 * years as u32, "{}: the clock stood {waited_turn} frames at the years' ends", s.name);
            }
            // at the slow speeds the simulation stands at the turn for most of January
            if s.rate <= 1.0 / 12.0 {
                assert!(at_turn > 0.07 && at_turn < 1.0 / 12.0 + 0.01, "{}: at the turn for {at_turn} of the time", s.name);
            }
        }
    }

    #[test]
    fn when_an_order_given_in_the_middle_of_a_year_will_happen() {

        // the newest year's end is 1783's: the year in progress is 1784
        assert_eq!(turn_words(1750, 33), ("the end of 1784".to_string(), "January 1785".to_string()));
    }
}
