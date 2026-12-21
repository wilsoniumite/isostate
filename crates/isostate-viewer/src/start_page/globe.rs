//! The planet's own view (`isostate-planet`, crates/isostate-planet/README.md)
//! opened in the start page's own window: the only place a planet and its
//! region are seen and chosen (Stella, 20 December 2026: "planet generator
//! should always be the globe/flat view, the planet settings screen should
//! go").
//!
//! **On the globe**, on the menu and on the new game's card, and a chip of the
//! row of ready-made planets there (`planet_row`), put an
//! `isostate_planet::Ask` in the page's world, from the page's choices, as a
//! guest (`Ask::guest`), with the page's starts to choose from beside the
//! region. While it is there the page sleeps: its root is not shown, its
//! camera is off, and its keys, pointer, presses and drawing do nothing, so
//! that the keys go to the globe alone. When the view leaves it writes a
//! `PlanetDone`: the planet it was on (its number and settings may have been
//! changed on it), the region picked and the start chosen go into the page's
//! choices; with **Start here** the game is begun there at once, as Start game
//! begins it, and with Back the page comes back on the screen it was on. No
//! second program is started. The program is in its Planet state while the
//! globe is open (program.rs), and the page's things live on through it.
//!
//! The planet is the page's: a planet the page has made is in hand
//! (`globeland::hold_planets`), and the view lays its globe out from it in
//! seconds; one the view makes it gives to the hand, so that the page's map,
//! Make planet and Begin do not make it again.

use bevy::prelude::*;
use bevy::render::view::screenshot::{save_to_disk, Screenshot};

use isostate_planet::{Ask, PlanetDone};

use super::{island_map, Page, Press, Root, Screen, Shooting};

/// How long the globe's frames are timed for (`--page-shot PATH,globe,time`), seconds.
const TIME_SECS: f32 = 8.0;

/// On the globe asked for: by its button, by Enter on it, or by the page's picture.
#[derive(Message, Clone, Copy, Debug)]
pub(super) struct Open;

/// The tooltip of On the globe.
pub const GLOBE_SAYS: &str = "The planet as a globe or a flat map, with its climates and deposits. Click it to pick a region. Start here begins the game there.";

pub(super) fn plugin(app: &mut App) {
    // A click also commits a number being typed. Read the choices after the page handles it.
    // (the planet's own plugin serves the Loading too, as a watched guest: loading.rs)
    app.add_plugins(isostate_planet::PlanetPlugin)
        .add_message::<Open>()
        // (before the page's `go`: Start here's game begun in the frame the globe leaves must win over
        // the Menu that `follow` asks for, or the Loading is never entered)
        .add_systems(Update, (pressed, open.after(super::presses), back, shown, pace, follow).chain().before(super::go).run_if(in_state(crate::program::AtMenu)));
}

/// The program's state follows the globe: Planet while it is open over the page, Menu after,
/// unless a game is being begun (Start here), which the Loading takes from here.
fn follow(ask: Option<Res<Ask>>, page: Res<Page>, state: Res<State<crate::program::Program>>, mut next: ResMut<NextState<crate::program::Program>>) {
    use crate::program::Program;
    if ask.is_none() && page.go.is_some() {
        return;
    }
    let want = if ask.is_some() { Program::Planet } else { Program::Menu };
    if *state.get() != want {
        next.set(want);
    }
}

/// Whether the globe is open over the page: the page's own systems sleep while it is.
pub(super) fn awake(ask: Option<Res<Ask>>) -> bool {
    ask.is_none()
}

/// On the globe pressed with the pointer (Enter on it writes `Open` itself, in `keys`).
fn pressed(q: Query<(&Interaction, &Press), Changed<Interaction>>, ask: Option<Res<Ask>>, mut open: MessageWriter<Open>) {
    if ask.is_none() && q.iter().any(|(i, p)| *i == Interaction::Pressed && matches!(p, Press::Globe)) {
        open.write(Open);
    }
}

/// The view's ask for the page's choices: the planet a new game would begin
/// on, its knobs and rules as the game would lay them (`island_map::params_for`),
/// as a guest in the page's window.
pub(super) fn ask_of(page: &Page) -> Result<Ask, String> {
    let p = island_map::params_for(&page.choices.map_ask())?;
    let starts = super::starts().iter().map(|s| s.name.to_string()).collect();
    Ok(Ask { seed: p.seed, globe: p.land.globe.clone(), fresh: false, guest: true, watch: false, starts, start: page.choices.start })
}

/// The globe opened: its ask put in the world, drawing into the page's
/// picture where the page takes one. The page is hidden by `shown`.
fn open(mut commands: Commands, mut asked: MessageReader<Open>, mut page: ResMut<Page>, ask: Option<Res<Ask>>, shooting: Option<Res<Shooting>>) {
    // (or a ready planet's chip or New Planet pressed, which ask for it through the page: the row
    // of planets leads into the globe, start_page.rs `planet_row`)
    let by_row = page.open_globe;
    if by_row {
        page.open_globe = false;
    }
    if (asked.read().count() == 0 && !by_row) || ask.is_some() || page.go.is_some() {
        return;
    }
    match ask_of(&page) {
        Ok(a) => {
            eprintln!("the start page opens planet {} on the globe", a.seed);
            if let Some(img) = shooting.and_then(|s| s.image.clone()) {
                commands.insert_resource(isostate_planet::Target(img));
            }
            commands.insert_resource(a);
        }
        Err(e) => page.said = Some(format!("The globe could not be opened: {e}")),
    }
}

/// The view gone: the planet it was on, the region picked and the start
/// chosen go into the page's choices; with Start here the game is begun
/// there, and with Back the page is as it was but for the planet.
fn back(mut commands: Commands, mut done: MessageReader<PlanetDone>, mut page: ResMut<Page>) {
    for d in done.read() {
        page.choices.put_planet(d.seed, &d.globe.knobs);
        if let Some((la, lo)) = d.picked {
            page.choices.put_region(la, lo);
            eprintln!("the start page has the region chosen on the globe: planet {}, {la}, {lo}", d.seed);
        }
        if d.start < super::starts().len() {
            page.choices.set(super::Field::Start, d.start);
        }
        if d.begin && d.picked.is_some() {
            // (a saved game of the same planet is asked about first, as Start game asks)
            super::begin(&mut page);
            page.focus = super::Focus::Begin;
        }
        commands.remove_resource::<isostate_planet::Target>();
    }
}

/// The page hidden and its camera off while the globe is open, and both back after.
fn shown(ask: Option<Res<Ask>>, mut root: Query<&mut Node, With<Root>>, mut cams: Query<&mut Camera, With<crate::MainCam>>) {
    let away = ask.is_some();
    for mut n in &mut root {
        let d = if away { Display::None } else { Display::Flex };
        if n.display != d {
            n.display = d;
        }
    }
    for mut c in &mut cams {
        if c.is_active == away {
            c.is_active = !away;
        }
    }
}

/// The page drawn at its full pace while the globe is busy (its film playing,
/// its planet being made), as a game is while its clock goes (pace.rs).
fn pace(busy: Res<isostate_planet::Busy>, pace: Option<ResMut<crate::pace::Pace>>) {
    if let Some(mut p) = pace
        && p.lively != busy.0
    {
        p.lively = busy.0;
    }
}

// ------------------------------------------------------------------ its pictures

/// Where the page's picture of the globe has got to (`--page-shot PATH,globe`
/// or `,globe-pick`).
#[derive(Resource, Default)]
pub(super) struct GlobeShot {
    stage: Stage,
    /// when On the globe was pressed, for its opening time
    opened: Option<std::time::Instant>,
    /// the frame something was last done at
    at: u32,
    /// the frames' times, s, and when they began, for `time`
    frames: Vec<f32>,
    began: Option<std::time::Instant>,
    last: Option<std::time::Instant>,
    /// the picture being taken asked for
    asked: bool,
}

#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
enum Stage {
    /// the page up
    #[default]
    Page,
    /// the globe opened, waiting for its planet and its pipelines
    Opening,
    /// the frames timed (`time`)
    Timing,
    /// the globe's picture taken
    Shot,
    /// a region picked east of the game's own, its outline being drawn, and its picture taken
    Picked,
    /// Start here pressed: the game begun there, with a picture of its own
    Begun,
    Done,
}

/// The frames' times, ms: their number, the median, the 90th, 95th and 99th centile, the longest.
fn timing_words(frames: &[f32]) -> String {
    let mut ms: Vec<f32> = frames.iter().map(|s| s * 1000.0).collect();
    ms.sort_by(f32::total_cmp);
    let at = |q: f32| ms.get(((ms.len() as f32 - 1.0) * q).round() as usize).copied().unwrap_or(0.0);
    format!("{} frames, median {:.2} ms, 90th {:.2} ms, 95th {:.2} ms, 99th {:.2} ms, longest {:.2} ms", ms.len(), at(0.5), at(0.9), at(0.95), at(0.99), ms.last().copied().unwrap_or(0.0))
}

/// The picture's path with `-WORD` before its extension.
fn beside(path: &str, word: &str) -> String {
    let p = std::path::Path::new(path);
    p.with_file_name(format!("{}-{word}.png", p.file_stem().map(|x| x.to_string_lossy().into_owned()).unwrap_or_default())).to_string_lossy().into_owned()
}

/// With nobody at the page: the page up, On the globe pressed, the planet and
/// the pipelines waited for (up to ten minutes), with `flat` the planet drawn
/// flat and with `settings` its settings open, with `time` the frames timed
/// (`still`: the film paused; else playing), then the globe's picture; with
/// `globe-pick` a region picked 3° east of the game's own and its picture
/// (`PATH-pick.png`), or one picked at `pick:LAT/LON` with the camera turned
/// to it, then Start here pressed, the game begun there with a picture of its
/// own (`PATH-game.png`), unless the page is to `stay`.
#[allow(clippy::too_many_arguments)]
pub(super) fn shoot(
    mut commands: Commands,
    mut g: ResMut<GlobeShot>,
    mut s: ResMut<Shooting>,
    mut page: ResMut<Page>,
    wn: Res<crate::whats_new::WhatsNew>,
    waiting: Res<crate::PipelinesWaiting>,
    view: Option<ResMut<isostate_planet::View>>,
    mut open: MessageWriter<Open>,
    mut exit: MessageWriter<AppExit>,
    mut loading: ResMut<crate::loading::Loading>,
    mut next: ResMut<NextState<crate::program::Program>>,
    orbit: Option<ResMut<isostate_planet::Orbit>>,
    can_make: Option<Res<isostate_planet::CanMake>>,
) {
    s.frames += 1;
    let frames = s.frames;
    let Some(image) = s.image.clone() else { return };
    let held = *s.held.get_or_insert_with(std::time::Instant::now);
    let secs = page.t0.elapsed().as_secs_f32();
    let pending = waiting.pending();
    let shot = |commands: &mut Commands, path: &str| {
        if let Some(parent) = std::path::Path::new(path).parent().filter(|p| !p.as_os_str().is_empty()) {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::remove_file(path);
        commands.spawn(Screenshot::image(image.clone())).observe(save_to_disk(path.to_string()));
    };
    // a picture asked for, then waited for on the disk: Some(true) once it is there
    let taken = |g: &mut GlobeShot, commands: &mut Commands, path: &str, exit: &mut MessageWriter<AppExit>| -> Option<bool> {
        if !g.asked {
            if frames < g.at + 12 || pending > 0 && frames < g.at + 600 {
                return None;
            }
            shot(commands, path);
            g.asked = true;
            g.at = frames;
            return None;
        }
        let there = std::path::Path::new(path).exists();
        if !there && frames < g.at + 300 {
            return None;
        }
        if !there {
            eprintln!("the picture was not written: {path}");
            exit.write(AppExit::from_code(1));
            return Some(false);
        }
        eprintln!("the globe's picture is in {path} ({secs:.1} s after the program started)");
        g.asked = false;
        g.at = frames;
        Some(true)
    };
    match g.stage {
        Stage::Page => {
            let ready = (wn.ready || held.elapsed().as_secs_f32() > 10.0) && pending == 0;
            if frames < 20 || (!ready && held.elapsed().as_secs_f32() < 45.0) {
                return;
            }
            eprintln!("the start page at {secs:.1} s ({}), planets made {} by the page and {} by the globe; On the globe pressed", page.choices.args().join(" "), isostate_core::globeland::planets_made(), isostate_planet::planets_made());
            open.write(Open);
            g.opened = Some(std::time::Instant::now());
            g.stage = Stage::Opening;
            g.at = frames;
        }
        Stage::Opening => {
            let Some(mut view) = view else {
                if g.opened.is_some_and(|t| t.elapsed().as_secs_f32() > 5.0) && frames % 300 == 0 {
                    eprintln!("the globe at {secs:.1} s: not open");
                }
                return;
            };
            if view.globe.is_none() {
                if frames % 300 == 0 {
                    eprintln!("the globe at {secs:.1} s: {}", view.said);
                }
                if g.opened.is_some_and(|t| t.elapsed().as_secs_f32() > 600.0) {
                    eprintln!("the globe's planet was not in after ten minutes");
                    exit.write(AppExit::from_code(1));
                }
                g.at = frames;
                return;
            }
            if frames < g.at + 12 || pending > 0 && frames < g.at + 600 {
                return;
            }
            eprintln!(
                "the globe open at {secs:.1} s, {:.2} s after On the globe: {}; planets made {} by the page and {} by the globe",
                g.opened.map_or(0.0, |t| t.elapsed().as_secs_f32()),
                view.said,
                isostate_core::globeland::planets_made(),
                isostate_planet::planets_made()
            );
            if s.ask.flat {
                view.flat = true;
                let t = view.today();
                isostate_planet::set_time(&mut view, t);
            }
            view.settings_open = s.ask.screen == Screen::Settings;
            g.stage = if s.ask.time { Stage::Timing } else { Stage::Shot };
            g.at = frames;
        }
        Stage::Timing => {
            let Some(mut view) = view else { return };
            let now = std::time::Instant::now();
            let began = *g.began.get_or_insert(now);
            if let Some(last) = g.last {
                let f = now.duration_since(last).as_secs_f32();
                g.frames.push(f);
            }
            g.last = Some(now);
            // the film kept playing (from its start again when it reaches today), or held still
            if !s.ask.still && !view.playing {
                isostate_planet::set_time(&mut view, 0.0);
                isostate_planet::play(&mut view);
            }
            if now.duration_since(began).as_secs_f32() < TIME_SECS {
                return;
            }
            eprintln!("the start page's frames over {TIME_SECS} s with the globe open, {}: {}", if s.ask.still { "still" } else { "the film playing" }, timing_words(&g.frames));
            // the picture of today's globe
            let today = view.today();
            isostate_planet::set_time(&mut view, today);
            g.stage = Stage::Shot;
            g.at = frames;
        }
        Stage::Shot => {
            // (the flat map is painted on a thread of its own: the picture waits for it)
            if s.ask.flat && !g.asked && view.as_ref().is_some_and(|v| !v.flat_drawn) {
                return;
            }
            let path = s.ask.path.clone();
            match taken(&mut g, &mut commands, &path, &mut exit) {
                None => {}
                Some(false) => g.stage = Stage::Done,
                Some(true) if !s.ask.globe_pick => {
                    g.stage = Stage::Done;
                    exit.write(AppExit::Success);
                }
                Some(true) => {
                    let Some(mut view) = view else { return };
                    let home = view.globe.as_ref().and_then(|gl| gl.home).unwrap_or((0.0, 0.0));
                    let (la, lo) = if s.ask.pick_home { home } else { s.ask.pick.unwrap_or((home.0, home.1 + 3.0)) };
                    isostate_planet::pick(&mut view, la, lo);
                    // a place named is looked at, at once, as far off as the camera was
                    if (s.ask.pick.is_some() || s.ask.pick_home)
                        && let Some(mut o) = orbit
                    {
                        let (la, lo) = (la as f32, lo as f32);
                        *o = isostate_planet::Orbit { lat: la, lon: lo, to: (la, lo, o.dist), ..*o };
                    }
                    g.stage = Stage::Picked;
                }
            }
        }
        Stage::Picked => {
            if s.ask.flat && !g.asked && view.as_ref().is_some_and(|v| !v.flat_drawn) {
                return;
            }
            // (what the region can make is read on a thread: the picture waits for it, to a minute from the start)
            if !g.asked && can_make.as_ref().is_some_and(|c| c.pending()) && secs < 60.0 {
                return;
            }
            if !g.asked && let Some(r) = view.as_ref().and_then(|v| v.region.clone()) {
                eprintln!("the region picked at {secs:.1} s: {}", r.grounds.unwrap_or_else(|| "no region will do there".into()));
            }
            let path = beside(&s.ask.path, "pick");
            match taken(&mut g, &mut commands, &path, &mut exit) {
                None => {}
                Some(false) => g.stage = Stage::Done,
                Some(true) if s.ask.stay => {
                    g.stage = Stage::Done;
                    exit.write(AppExit::Success);
                }
                Some(true) => {
                    // Start here, as a click would press it
                    let Some(mut view) = view else { return };
                    let at = isostate_planet::picked_at(&view);
                    eprintln!("Start here pressed: {at:?}");
                    isostate_planet::leave_with(&mut view, at, true);
                    g.stage = Stage::Begun;
                    g.at = frames;
                }
            }
        }
        Stage::Begun => {
            // the page has the region and has begun the game there (`back`): with a picture of the game
            let Some(mut args) = page.go.clone() else {
                if frames > g.at + 60 {
                    eprintln!("Start here began no game: {}", page.said.clone().unwrap_or_default());
                    exit.write(AppExit::from_code(1));
                    g.stage = Stage::Done;
                }
                return;
            };
            let game = beside(&s.ask.path, "game");
            eprintln!("the start page begins: {} (and --shot {game} for the picture)", super::command_line(&super::program(), &args));
            args.extend(["--shot".to_string(), game]);
            page.go = Some(args.clone());
            g.stage = Stage::Done;
            crate::loading::begin(&mut loading, &mut next, args, false);
        }
        Stage::Done => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::start_page::{Choices, Field, Focus, presses};

    /// Every field of the page, as its words: two pages with the same words are the same page.
    fn every_field(p: &Page) -> String {
        format!("{:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?}", p.choices, p.saves, p.focus, p.screen, p.said, p.mode, p.typing, p.naming, p.go, p.confirm, p.t0)
    }

    /// The page's side of the globe, with no window and no globe: the view's leaving is played by
    /// the test, which takes the `Ask` away and writes the `PlanetDone` the view would.
    fn page_app(page: Page) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_message::<Open>().add_message::<PlanetDone>().init_resource::<isostate_planet::Busy>();
        app.add_systems(Update, (pressed, open.after(presses), back, shown, pace).chain());
        app.add_systems(Update, presses.run_if(awake));
        app.insert_resource(page);
        app
    }

    /// The view left, as it leaves: on the planet it was asked for unless `seed` says another.
    fn leave(app: &mut App, picked: Option<(f64, f64)>, seed: Option<u64>, start: usize, begin: bool) {
        let ask = app.world_mut().remove_resource::<Ask>().expect("the globe is open");
        app.world_mut().write_message(PlanetDone { picked, seed: seed.unwrap_or(ask.seed), globe: ask.globe.clone(), start, begin });
        app.update();
    }

    #[test]
    fn clicking_the_globe_uses_the_planet_number_being_typed() {
        let mut page = crate::start_page::tests::page_of(Choices::default(), vec![]);
        page.typing = Some((Field::Seed, "482".into()));
        let mut app = page_app(page);
        app.world_mut().spawn((Interaction::Pressed, Press::Globe));
        app.update();
        assert_eq!(app.world().resource::<Ask>().seed, 482);
        assert_eq!(app.world().resource::<Page>().choices.seed, 482);
    }

    #[test]
    fn the_globe_stays_closed_once_a_game_is_begun() {
        let mut page = crate::start_page::tests::page_of(Choices::default(), vec![]);
        page.go = Some(page.choices.args());
        let mut app = page_app(page);
        app.world_mut().spawn((Interaction::Pressed, Press::Globe));
        app.update();
        assert!(!app.world().contains_resource::<Ask>());
    }

    #[test]
    fn the_globe_opened_and_left_leaves_the_page_as_it_was_but_for_what_was_chosen_on_it() {
        let choices = Choices { seed: 11, ..Choices::default() };
        let mut page = Page { focus: Focus::Globe, ..crate::start_page::tests::page_of(choices, vec![]) };
        page.choices.island.knobs.insert("land".into(), 0.4);
        let before = every_field(&page);
        let mut app = page_app(page);
        app.update();
        // On the globe: the view's ask from the page's choices, as a guest, with the page's starts; the page untouched
        app.world_mut().write_message(Open);
        app.update();
        let ask = app.world().get_resource::<Ask>().expect("On the globe puts the view's ask in the world").clone();
        assert!(ask.guest && ask.seed == 11 && !ask.fresh);
        assert_eq!(ask.globe.knobs.get("land"), Some(&0.4), "the page's knob is the globe's");
        assert!(ask.globe.arcshore, "the globe is the game's land");
        assert_eq!(ask.starts, crate::start_page::starts().iter().map(|s| s.name.to_string()).collect::<Vec<_>>());
        assert_eq!(every_field(app.world().resource::<Page>()), before, "opening the globe touched the page");
        // a second On the globe while it is open asks nothing more
        app.world_mut().write_message(Open);
        app.update();
        // Back: the page as it was, field for field
        leave(&mut app, None, None, 0, false);
        assert!(app.world().get_resource::<Ask>().is_none());
        assert_eq!(every_field(app.world().resource::<Page>()), before, "Back changed the page");
        // a region and another start chosen, and Back: only they change, and the command line carries them
        app.world_mut().write_message(Open);
        app.update();
        let last = crate::start_page::starts().len() - 1;
        leave(&mut app, Some((12.346, -40.0)), None, last, false);
        let after = app.world().resource::<Page>();
        assert_eq!((after.choices.island.lat, after.choices.island.lon, after.choices.start), (Some(12.346), Some(-40.0), last));
        assert!(after.choices.args().join(" ").contains("--island land=0.4,lat=12.346,lon=-40"), "{:?}", after.choices.args());
        assert!(after.focus == Focus::Globe && after.said.is_none() && after.go.is_none());
        // another planet looked at and left: its number, and no region of the planet before
        app.world_mut().write_message(Open);
        app.update();
        leave(&mut app, None, Some(12), last, false);
        let after = app.world().resource::<Page>();
        assert_eq!((after.choices.seed, after.choices.island.lat), (12, None));
        // Start here: the game begun there at once, on the start chosen
        app.world_mut().write_message(Open);
        app.update();
        leave(&mut app, Some((5.5, 20.0)), None, 0, true);
        let after = app.world().resource::<Page>();
        let go = after.go.clone().expect("Start here begins the game").join(" ");
        assert!(go.starts_with("--new") && go.contains("--seed 12") && go.contains("lat=5.5,lon=20"), "{go}");
        assert_eq!(after.choices.start, 0);
    }

    /// Start here: the globe gone and the game begun in the same frame. The page's `go` asks for the
    /// Loading and the globe's `follow` for the menu, and the Loading must win, whatever order the
    /// frame would run them in otherwise: it did not, and Start here began nothing.
    #[test]
    fn start_here_goes_to_the_loading_and_not_back_to_the_menu() {
        use crate::program::Program;
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin));
        crate::program::plugin(&mut app, Program::Planet);
        app.init_resource::<crate::loading::Loading>();
        app.insert_resource(crate::start_page::tests::page_of(Choices::default(), vec![]));
        app.add_systems(Update, (follow.before(super::super::go), super::super::go));
        for _ in 0..4 {
            app.update();
        }
        assert_eq!(*app.world().resource::<State<Program>>().get(), Program::Menu, "no globe open: the menu");
        app.insert_resource(Ask::new(7));
        for _ in 0..4 {
            app.update();
        }
        assert_eq!(*app.world().resource::<State<Program>>().get(), Program::Planet);
        // the globe leaves with Start here: its ask gone and the game asked for, in one frame
        app.world_mut().remove_resource::<Ask>();
        let args = app.world().resource::<Page>().choices.args();
        app.world_mut().resource_mut::<Page>().go = Some(args);
        for _ in 0..4 {
            app.update();
        }
        assert_eq!(*app.world().resource::<State<Program>>().get(), Program::Loading);
    }

    /// While the globe is busy (its film playing, its planet being made) the page keeps its full
    /// pace, as a game does while its clock goes; still, it slows as nobody touches it.
    #[test]
    fn the_page_keeps_its_pace_while_the_globe_is_busy() {
        let mut app = page_app(crate::start_page::tests::page_of(Choices::default(), vec![]));
        app.insert_resource(crate::pace::Pace::new(crate::pace::Cap::Sixty));
        app.update();
        assert!(!app.world().resource::<crate::pace::Pace>().lively);
        app.insert_resource(isostate_planet::Busy(true));
        app.update();
        assert!(app.world().resource::<crate::pace::Pace>().lively);
        app.insert_resource(isostate_planet::Busy(false));
        app.update();
        assert!(!app.world().resource::<crate::pace::Pace>().lively);
    }

    #[test]
    fn the_globes_pictures_come_beside_the_pages() {
        assert_eq!(beside("out/globe.png", "pick"), std::path::Path::new("out").join("globe-pick.png").to_string_lossy());
        let w = timing_words(&[0.010, 0.012, 0.011, 0.030]);
        assert!(w.starts_with("4 frames, median 12.00 ms") && w.contains("95th 30.00 ms"), "{w}");
    }
}
