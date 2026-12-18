//! The planet's own view (`isostate-planet`, crates/isostate-planet/README.md)
//! opened in the start page's own window: one window from the page to the
//! planet, the second of its three steps (docs/backlog/for-lexi.md, 6).
//!
//! Planet settings' **On the globe** puts an `isostate_planet::Ask` in the
//! page's world, from the page's choices, as a guest (`Ask::guest`). While it
//! is there the page sleeps: its root is not shown, its camera is off, and its
//! keys, pointer, presses, map clicks and drawing do nothing, so that the keys
//! go to the globe alone. The `Page` itself is not touched. When the view
//! leaves it writes a `PlanetDone`: a region chosen is put in the page's
//! choices (`Choices::put_region`), as a click on the small map puts one, and
//! the page comes back as it was, its settings open. No second program is
//! started. The program is in its Planet state while the globe is open
//! (program.rs), and the page's things live on through it.
//!
//! The planet is the page's: a planet the page has made is in hand
//! (`globeland::hold_planets`), and the view lays its globe out from it in
//! seconds; one the view makes it gives to the hand, so that the page's map,
//! Make planet and Begin do not make it again.

use bevy::prelude::*;
use bevy::render::view::screenshot::{save_to_disk, Screenshot};

use isostate_planet::{Ask, PlanetDone};

use super::{island_map, MapState, Page, Press, Root, Screen, Shooting, TIME_SECS};

/// On the globe asked for: by its button, by Enter on it, or by the page's picture.
#[derive(Message, Clone, Copy, Debug)]
pub(super) struct Open;

/// The tooltip of On the globe.
pub const GLOBE_SAYS: &str = "The planet shows its terrain, climate and mineral deposits. Click the present-day planet to preview a region. “Choose this region” confirms the selection and “Back” leaves the current region unchanged.";

pub(super) fn plugin(app: &mut App) {
    // A click also commits a number being typed. Read the choices after the page handles it.
    // (the planet's own plugin serves the Loading too, as a watched guest: loading.rs)
    app.add_plugins(isostate_planet::PlanetPlugin)
        .add_message::<Open>()
        .add_systems(Update, (pressed, open.after(super::presses), back, shown, pace, follow).chain().run_if(in_state(crate::program::AtMenu)));
}

/// The program's state follows the globe: Planet while it is open over the page, Menu after.
fn follow(ask: Option<Res<Ask>>, state: Res<State<crate::program::Program>>, mut next: ResMut<NextState<crate::program::Program>>) {
    use crate::program::Program;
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
    Ok(Ask { seed: p.seed, globe: p.land.globe.clone(), fresh: false, guest: true, watch: false })
}

/// The globe opened: its ask put in the world, drawing into the page's
/// picture where the page takes one. The page is hidden by `shown`.
fn open(mut commands: Commands, mut asked: MessageReader<Open>, mut page: ResMut<Page>, ask: Option<Res<Ask>>, shooting: Option<Res<Shooting>>) {
    if asked.read().count() == 0 || ask.is_some() || page.go.is_some() {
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

/// The view gone: a region chosen goes into the page's choices; in every
/// case the page is as it was, with its settings open.
fn back(mut commands: Commands, mut done: MessageReader<PlanetDone>, mut page: ResMut<Page>, mut map: ResMut<MapState>) {
    for d in done.read() {
        if let Some((la, lo)) = d.picked {
            page.choices.put_region(la, lo);
            eprintln!("the start page has the region chosen on the globe: {la}, {lo}");
        }
        if page.screen != Screen::Planet {
            page.show(Screen::Planet);
        }
        // The globe may have made the planet even when Back leaves the coordinates
        // unchanged. Let map_ask replace a placeholder, without restarting Make planet.
        if !map.made && map.asked.as_ref().is_some_and(|a| !a.make) {
            map.asked = None;
            page.set_changed();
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
    /// the frame something was last done at, and the map's turn before Choose
    at: u32,
    turn: u64,
    /// the frames' times, s, and when they began, for `time`
    frames: Vec<f32>,
    began: Option<std::time::Instant>,
    last: Option<std::time::Instant>,
    /// the globe's picture asked for
    asked: bool,
}

#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
enum Stage {
    /// the page up, its map made (and its planet, with `make`)
    #[default]
    Page,
    /// the globe opened, waiting for its planet and its pipelines
    Opening,
    /// a region picked east of the game's own, its outline being drawn
    Picked,
    /// the frames timed (`time`)
    Timing,
    /// the globe's picture taken
    Shot,
    /// Choose this region pressed, the page waiting for the region's map
    Back,
    /// the page's picture come back asked for
    BackShot,
    Done,
}

/// The frames' times, ms: their number, the median, the 90th, 95th and 99th centile, the longest.
fn timing_words(frames: &[f32]) -> String {
    let mut ms: Vec<f32> = frames.iter().map(|s| s * 1000.0).collect();
    ms.sort_by(f32::total_cmp);
    let at = |q: f32| ms.get(((ms.len() as f32 - 1.0) * q).round() as usize).copied().unwrap_or(0.0);
    format!("{} frames, median {:.2} ms, 90th {:.2} ms, 95th {:.2} ms, 99th {:.2} ms, longest {:.2} ms", ms.len(), at(0.5), at(0.9), at(0.95), at(0.99), ms.last().copied().unwrap_or(0.0))
}

/// The picture's path with `-back` before its extension: the page come back.
fn back_path(path: &str) -> String {
    let p = std::path::Path::new(path);
    p.with_file_name(format!("{}-back.png", p.file_stem().map(|x| x.to_string_lossy().into_owned()).unwrap_or_default())).to_string_lossy().into_owned()
}

/// With nobody at the page: the page up and its map made, On the globe
/// pressed, the planet and the pipelines waited for (up to ten minutes),
/// with `globe-pick` a region picked 3° east of the game's own, with `time`
/// the frames timed (`still`: the film paused; else playing), then the
/// globe's picture; with `globe-pick` Choose this region pressed and a
/// picture of the page come back with the region on its map (`PATH-back.png`).
#[allow(clippy::too_many_arguments)]
pub(super) fn shoot(
    mut commands: Commands,
    mut g: ResMut<GlobeShot>,
    mut s: ResMut<Shooting>,
    page: Res<Page>,
    map: Res<MapState>,
    wn: Res<crate::whats_new::WhatsNew>,
    waiting: Res<crate::PipelinesWaiting>,
    ask: Option<Res<Ask>>,
    view: Option<ResMut<isostate_planet::View>>,
    mut open: MessageWriter<Open>,
    mut exit: MessageWriter<AppExit>,
) {
    s.frames += 1;
    let frames = s.frames;
    let Some(image) = s.image.clone() else { return };
    let held = *s.held.get_or_insert_with(std::time::Instant::now);
    let secs = page.t0.elapsed().as_secs_f32();
    let pending = waiting.pending();
    let mapped = map.turn > 0 && map.shown == Some((map.turn, true));
    let shot = |commands: &mut Commands, path: &str| {
        if let Some(parent) = std::path::Path::new(path).parent().filter(|p| !p.as_os_str().is_empty()) {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::remove_file(path);
        commands.spawn(Screenshot::image(image.clone())).observe(save_to_disk(path.to_string()));
    };
    match g.stage {
        Stage::Page => {
            let limit = if s.ask.make { 600.0 } else { 45.0 };
            let ready = (wn.ready || held.elapsed().as_secs_f32() > 10.0) && pending == 0 && mapped;
            if frames < 20 || (!ready && held.elapsed().as_secs_f32() < limit) {
                return;
            }
            eprintln!("the start page at {secs:.1} s: its map made ({}), planets made {} by the page and {} by the globe; On the globe pressed", page.choices.args().join(" "), isostate_core::globeland::planets_made(), isostate_planet::planets_made());
            open.write(Open);
            g.opened = Some(std::time::Instant::now());
            g.stage = Stage::Opening;
            g.at = frames;
        }
        Stage::Opening => {
            let Some(mut view) = view else { return };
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
            if s.ask.globe_pick {
                let home = view.globe.as_ref().and_then(|gl| gl.home).unwrap_or((0.0, 0.0));
                isostate_planet::pick(&mut view, home.0, home.1 + 3.0);
                g.stage = Stage::Picked;
            } else {
                g.stage = if s.ask.time { Stage::Timing } else { Stage::Shot };
            }
            g.at = frames;
        }
        Stage::Picked => {
            if frames < g.at + 12 || pending > 0 && frames < g.at + 600 {
                return;
            }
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
            // (a few frames for what changed to be drawn, then the picture, then its file)
            if !g.asked {
                if frames < g.at + 12 || pending > 0 && frames < g.at + 600 {
                    return;
                }
                shot(&mut commands, &s.ask.path);
                g.asked = true;
                g.at = frames;
                return;
            }
            let there = std::path::Path::new(&s.ask.path).exists();
            if !there && frames < g.at + 300 {
                return;
            }
            if !there {
                eprintln!("the picture of the globe was not written: {}", s.ask.path);
                exit.write(AppExit::from_code(1));
                return;
            }
            eprintln!("the globe's picture is in {} ({secs:.1} s after the program started)", s.ask.path);
            if !s.ask.globe_pick {
                g.stage = Stage::Done;
                exit.write(AppExit::Success);
                return;
            }
            // Choose this region, as a click would press it
            let Some(mut view) = view else { return };
            let at = isostate_planet::picked_at(&view);
            eprintln!("Choose this region pressed: {at:?}");
            isostate_planet::leave_with(&mut view, at);
            g.turn = map.turn;
            g.stage = Stage::Back;
            g.at = frames;
        }
        Stage::Back => {
            // the page back, its map of the region chosen made and shown
            let made = ask.is_none() && map.turn > g.turn && mapped && map.made;
            if !(made && pending == 0 && frames >= g.at + 12) && frames < g.at + 1800 {
                return;
            }
            if !made {
                eprintln!("the page's map of the region chosen was not made in time");
            }
            eprintln!(
                "the start page back at {secs:.1} s, its focus {:?}, settings open {}; its command line: {}; planets made {} by the page and {} by the globe",
                page.focus,
                page.screen == Screen::Planet,
                super::command_line(&super::program(), &page.args()),
                isostate_core::globeland::planets_made(),
                isostate_planet::planets_made()
            );
            shot(&mut commands, &back_path(&s.ask.path));
            g.stage = Stage::BackShot;
            g.at = frames;
        }
        Stage::BackShot => {
            let path = back_path(&s.ask.path);
            let there = std::path::Path::new(&path).exists();
            if !there && frames < g.at + 300 {
                return;
            }
            if !there {
                eprintln!("the picture of the page come back was not written: {path}");
                exit.write(AppExit::from_code(1));
                return;
            }
            eprintln!("the page come back is in {path} ({secs:.1} s after the program started)");
            g.stage = Stage::Done;
            exit.write(AppExit::Success);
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
        format!(
            "{:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?}",
            p.choices, p.saves, p.focus, p.screen, p.said, p.mode, p.typing, p.naming, p.go, p.confirm, p.t0, p.make, p.view
        )
    }

    /// The page's side of the globe, with no window and no globe: the view's leaving is played by
    /// the test, which takes the `Ask` away and writes the `PlanetDone` the view would.
    fn page_app(page: Page) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_message::<Open>().add_message::<PlanetDone>().init_resource::<isostate_planet::Busy>();
        app.add_systems(Update, (pressed, open.after(presses), back, shown, pace).chain());
        app.add_systems(Update, presses.run_if(awake));
        app.init_resource::<MapState>();
        app.insert_resource(page);
        app
    }

    fn leave(app: &mut App, picked: Option<(f64, f64)>) {
        app.world_mut().remove_resource::<Ask>();
        app.world_mut().write_message(PlanetDone { picked });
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
    fn back_refreshes_a_placeholder_but_leaves_a_region_or_a_planet_being_made_alone() {
        for (made, making) in [(false, false), (true, false), (false, true)] {
            let mut page = crate::start_page::tests::page_of(Choices::default(), vec![]);
            if making {
                page.make = Some(island_map::planet_of(&page.map_ask()));
            }
            let ask = page.map_ask();
            let mut app = page_app(page);
            app.insert_resource(MapState { made, asked: Some(ask.clone()), ..default() });
            app.update();
            leave(&mut app, None);
            let map = app.world().resource::<MapState>();
            assert_eq!(map.asked.is_none(), !made && !making);
            assert_eq!(app.world().resource::<Page>().map_ask(), ask);
        }
    }

    #[test]
    fn the_globe_opened_and_left_leaves_the_page_as_it_was_but_for_the_region_chosen() {
        let choices = Choices { seed: 11, ..Choices::default() };
        let mut page = Page { focus: Focus::Globe, ..crate::start_page::tests::page_of(choices, vec![]) };
        page.choices.step(Field::Knob(1), 1);
        let before = every_field(&page);
        let mut app = page_app(page);
        app.update();
        // On the globe: the view's ask from the page's choices, as a guest; the page untouched
        app.world_mut().write_message(Open);
        app.update();
        let ask = app.world().get_resource::<Ask>().expect("On the globe puts the view's ask in the world").clone();
        assert!(ask.guest && ask.seed == 11 && !ask.fresh);
        assert_eq!(ask.globe.knobs.get("land"), Some(&0.4), "the knob turned on the page is the globe's");
        assert!(ask.globe.arcshore, "the globe is the game's land");
        assert_eq!(every_field(app.world().resource::<Page>()), before, "opening the globe touched the page");
        // a second On the globe while it is open asks nothing more
        app.world_mut().write_message(Open);
        app.update();
        // Back: the page as it was, field for field
        leave(&mut app, None);
        assert!(app.world().get_resource::<Ask>().is_none());
        assert_eq!(every_field(app.world().resource::<Page>()), before, "Back changed the page");
        // a region chosen: only the region changes, and the command line carries it as the view rounds it
        app.world_mut().write_message(Open);
        app.update();
        leave(&mut app, Some((12.346, -40.0)));
        let after = app.world().resource::<Page>();
        let mut want = crate::start_page::tests::page_of(after.choices.clone(), vec![]);
        want.choices.island.lat = None;
        want.choices.island.lon = None;
        let mut was = Page { focus: Focus::Globe, ..crate::start_page::tests::page_of(Choices { seed: 11, ..Choices::default() }, vec![]) };
        was.choices.step(Field::Knob(1), 1);
        assert_eq!(want.choices, was.choices, "a region chosen changed more than the region");
        assert_eq!((after.choices.island.lat, after.choices.island.lon), (Some(12.346), Some(-40.0)));
        let args = after.choices.args().join(" ");
        assert!(args.contains("--island land=0.4,lat=12.346,lon=-40"), "{args}");
        assert!(after.screen == Screen::Planet && after.focus == Focus::Globe && after.said.is_none() && after.go.is_none());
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
    fn the_globes_picture_comes_back_beside_the_pages() {
        assert_eq!(back_path("out/globe.png"), std::path::Path::new("out").join("globe-back.png").to_string_lossy());
        let w = timing_words(&[0.010, 0.012, 0.011, 0.030]);
        assert!(w.starts_with("4 frames, median 12.00 ms") && w.contains("95th 30.00 ms"), "{w}");
    }
}
