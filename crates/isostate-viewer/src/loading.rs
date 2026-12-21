//! Between the menu and the game: the planet being made, with its film as far
//! as it has got, and a bar (docs/designs/front-door.md, piece 1; Stella, 17
//! December 2026: "I want to see the planet like moving even while it's
//! loading").
//!
//! A game asked for (`begin`: Start game, Continue or a saved game on the
//! page, Begin again in a game, the showcase made again) is made on a thread
//! of its own (`crate::prepare`, what the program does before its window
//! opens for a game the command line asks for) while the window shows the
//! Loading. The planet's own view stands behind it as a watched guest
//! (`isostate_planet::Ask::watch`) where its globe can be had at once or must
//! be made anyway: a planet that is not kept is made by the view, its film
//! shown as the plates move, a picture after every step of every era, and
//! the game, begun when the view has begun the planet, finds it in hand. A
//! planet whose region is kept but whose globe is not is not made for the
//! picture's sake: the Loading shows its card and bar alone.
//!
//! The game left before (for the menu, or Begin again) is still being saved
//! on its own thread (`Leaving`): the new one waits for it, so that it finds
//! its session written and let go of.
//!
//! A game that cannot be made goes back to the menu, which says why.

use std::sync::Mutex;
use std::thread::JoinHandle;

use bevy::prelude::*;

use crate::program::Program;
use crate::ui::{INK, MUTED};

/// The game made, waiting to be put in the world as the game begins (main.rs `install`).
#[derive(Resource, Default)]
pub struct Begin(pub Option<Box<crate::Prepared>>);

/// A game asked for: its command line, and whether the start page's list of saved games opened it.
#[derive(Clone, Debug)]
struct Asked {
    args: Vec<String>,
    from_menu: bool,
}

/// The game being made, and the one being left.
#[derive(Resource, Default)]
pub struct Loading {
    asked: Option<Asked>,
    job: Option<JoinHandle<Result<crate::Prepared, String>>>,
    /// the game is begun once the planet's view has begun its planet (`planets_made` past this)
    waits_for_view: Option<usize>,
    /// the last game's save being finished on its own thread (program.rs `end_playing`)
    pub leaving: Option<JoinHandle<()>>,
    /// why the last game asked for could not be made, for the start page to say
    pub failed: Option<String>,
    /// what the bar says, and how far it has gone
    shown: (String, f32),
}

/// What the making of the game is doing now, and how far through it is (0 to 1): one line for the program.
static NOW: Mutex<(String, f32)> = Mutex::new((String::new(), 0.0));

/// Say what the making of the game is doing now.
pub fn say(what: impl Into<String>, part: f32) {
    if let Ok(mut n) = NOW.lock() {
        *n = (what.into(), part.clamp(0.0, 1.0));
    }
}

fn now() -> (String, f32) {
    NOW.lock().map(|n| n.clone()).unwrap_or_default()
}

/// Ask for a game: its command line, as `--new --seed 7` or `--load FILE` would
/// start the program on it. The program goes to the Loading.
pub fn begin(loading: &mut Loading, next: &mut NextState<Program>, args: Vec<String>, from_menu: bool) {
    loading.asked = Some(Asked { args, from_menu });
    loading.failed = None;
    next.set(Program::Loading);
}

/// Wait for the game left before to be saved (its `Live` dropped on its thread).
pub fn let_go(loading: &mut Loading) {
    if let Some(h) = loading.leaving.take() {
        let _ = h.join();
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Begin>()
        .init_resource::<Loading>()
        .add_systems(OnEnter(Program::Loading), enter)
        .add_systems(Update, (start, done, draw).chain().run_if(in_state(Program::Loading)))
        .add_systems(OnExit(Program::Loading), leave.before(crate::program::Sweep));
}

#[derive(Component)]
struct LoadingCam;
#[derive(Component)]
struct Words;
#[derive(Component)]
struct Fill;

const GROUND: Color = Color::srgb(0.66, 0.71, 0.56);
const BAR: Color = Color::srgb(0.85, 0.82, 0.74);
const FILLED: Color = crate::sandbox::HAND_INK;

/// The Loading laid out, the planet's view put behind it where it is worth it,
/// and the game's making begun (or begun once the view has begun the planet).
fn enter(mut commands: Commands, mut loading: ResMut<Loading>, begin: Res<Begin>, ui_font: Res<crate::UiFont>, mut next: ResMut<NextState<Program>>, script: Option<Res<crate::script::Script>>) {
    // a game the command line asked for is made already
    if begin.0.is_some() {
        return;
    }
    let Some(asked) = loading.asked.clone() else {
        // (nothing asked for: back to the menu)
        next.set(Program::Menu);
        return;
    };
    let args = match crate::parse(&asked.args) {
        Ok(a) => a,
        Err(e) => {
            loading.failed = Some(format!("The game could not be started: {e}"));
            next.set(Program::Menu);
            return;
        }
    };
    say("", 0.0);
    isostate_core::globeland::progress::say("");
    // the planet's view, where its globe can be had at once or must be made for the game anyway
    let land = (args.new && !args.showcase).then(|| crate::live::land_of(&crate::opening(&args))).flatten();
    let mut title = if args.showcase { "The showcase".to_string() } else { "The game".to_string() };
    loading.waits_for_view = None;
    if let Some((seed, p)) = land {
        title = format!("Planet {seed}");
        let ask = isostate_planet::Ask { seed, globe: p.land.globe.clone(), fresh: false, guest: true, watch: true, starts: Vec::new(), start: 0 };
        let made = isostate_core::globeland::wait_line(&[(seed, &p)]).is_some();
        if made || isostate_planet::at_hand(&ask) {
            if made {
                // (the view makes it, and says how far it has gone; the game waits to find it in hand)
                loading.waits_for_view = Some(isostate_planet::planets_made());
            }
            // (a script's pictures are drawn with no window: the planet into its picture too)
            if let Some(s) = &script {
                commands.insert_resource(isostate_planet::Target(s.image()));
            }
            commands.insert_resource(ask);
        }
    }
    let f = ui_font.0.clone();
    // (drawn over the planet's camera, which clears to space; with no planet behind it, on the page's ground)
    let cam = commands.spawn((Camera2d, Camera { order: 2, clear_color: ClearColorConfig::Custom(GROUND), ..default() }, IsDefaultUiCamera, crate::MainCam, LoadingCam)).id();
    commands
        .spawn((
            Node { width: Val::Percent(100.0), height: Val::Percent(100.0), flex_direction: FlexDirection::Column, justify_content: JustifyContent::End, align_items: AlignItems::Center, padding: UiRect::bottom(Val::Px(40.0)), ..default() },
            UiTargetCamera(cam),
        ))
        .with_children(|root| {
            root.spawn(crate::ui::card(Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(8.0), width: Val::Px(520.0), padding: UiRect::axes(Val::Px(20.0), Val::Px(14.0)), border_radius: BorderRadius::all(Val::Px(14.0)), ..default() })).with_children(|c| {
                c.spawn(crate::ui::text(&f, &title, 20.0, INK));
                c.spawn((crate::ui::text(&f, "Starting", 14.5, MUTED), Words));
                c.spawn((Node { width: Val::Percent(100.0), height: Val::Px(12.0), border_radius: BorderRadius::all(Val::Px(6.0)), ..default() }, BackgroundColor(BAR))).with_children(|bar| {
                    bar.spawn((Node { width: Val::Percent(0.0), height: Val::Percent(100.0), border_radius: BorderRadius::all(Val::Px(6.0)), ..default() }, BackgroundColor(FILLED), Fill));
                });
            });
        });
}

/// The game's making begun on its thread, once the game left before is saved
/// and, where the view makes the planet, once it has begun to.
fn start(mut loading: ResMut<Loading>, view: Option<Res<isostate_planet::View>>, begin: Res<Begin>) {
    if loading.job.is_some() || begin.0.is_some() {
        return;
    }
    let Some(asked) = loading.asked.clone() else { return };
    if let Some(made) = loading.waits_for_view {
        let begun = isostate_planet::planets_made() > made || view.as_ref().is_some_and(|v| isostate_planet::has_planet(v) || v.film.is_some());
        if !begun {
            return;
        }
    }
    let leaving = loading.leaving.take();
    loading.job = Some(std::thread::spawn(move || {
        if let Some(h) = leaving {
            say("Saving the last game", 0.0);
            let _ = h.join();
        }
        let at = crate::diagnostics::in_use();
        let args = crate::parse(&asked.args)?;
        let mut p = crate::prepare(&args, None).map_err(|s| s.said.unwrap_or_else(|| "nothing to play".to_string()))?;
        p.from_menu = asked.from_menu;
        p.args = asked.args;
        if std::env::var_os("ISOSTATE_SWEEP").is_some() {
            eprintln!("the game is made: {} MB in use before, {} MB after", at >> 20, crate::diagnostics::in_use() >> 20);
        }
        Ok(p)
    }));
}

/// The game made: put by for its beginning, and the game begins; or the menu says why it was not.
fn done(mut loading: ResMut<Loading>, mut begin: ResMut<Begin>, mut next: ResMut<NextState<Program>>) {
    if begin.0.is_some() {
        next.set(Program::Playing);
        return;
    }
    if !loading.job.as_ref().is_some_and(|j| j.is_finished()) {
        return;
    }
    let job = loading.job.take().unwrap();
    loading.asked = None;
    match job.join() {
        Ok(Ok(p)) => {
            begin.0 = Some(Box::new(p));
            next.set(Program::Playing);
        }
        Ok(Err(e)) => {
            loading.failed = Some(format!("The game could not be started: {e}"));
            next.set(Program::Menu);
        }
        Err(_) => {
            loading.failed = Some("The game could not be started: its making stopped unexpectedly. The terminal may say why.".to_string());
            next.set(Program::Menu);
        }
    }
}

/// The bar and its words: the planet's making while the view makes it, then the game's.
fn draw(mut loading: ResMut<Loading>, ask: Option<Res<isostate_planet::Ask>>, view: Option<Res<isostate_planet::View>>, mut words: Query<&mut Text, With<Words>>, mut fill: Query<&mut Node, With<Fill>>, mut cams: Query<&mut Camera, With<LoadingCam>>) {
    // the planet's part of the bar while the view makes it (the game waits to find it in hand)
    let planet = isostate_core::globeland::progress::now();
    let making = loading.waits_for_view.is_some() && !view.as_ref().is_some_and(|v| isostate_planet::has_planet(v));
    let shown = if making {
        (format!("Making the planet: {}", if planet.is_empty() { "starting".to_string() } else { planet.clone() }), 0.5 * planet_part(&planet))
    } else {
        let (w, part) = now();
        let w = if w.is_empty() { "Starting".to_string() } else { w };
        let base = if loading.waits_for_view.is_some() { 0.5 } else { 0.0 };
        (w, base + (1.0 - base) * part)
    };
    if loading.shown != shown {
        for mut t in &mut words {
            t.0 = shown.0.clone();
        }
        for mut n in &mut fill {
            n.width = Val::Percent(100.0 * shown.1);
        }
        loading.shown = shown;
    }
    // over the planet's view, the Loading's camera draws nothing behind its card
    let over = ask.is_some() && view.is_some();
    for mut c in &mut cams {
        if matches!(c.clear_color, ClearColorConfig::None) != over {
            c.clear_color = if over { ClearColorConfig::None } else { ClearColorConfig::Custom(GROUND) };
        }
    }
}

/// How far the planet's making has gone, by what it says (`progress`), as a share of its time:
/// each step is said as it begins, so a step's share is filled once the next is said. The shares
/// were measured on planet 7 (the wear example, 21 December 2026): the plates 159 of the 430
/// processor seconds, about 0.37; then the rivers' wear on three grids, the first 5% of the
/// wear's time, the second 27% and the third 53%, and the ice, the climate again and the water
/// the last 16%. They were half and half, a third to each grid, until then.
fn planet_part(said: &str) -> f32 {
    const PLATES: f32 = 0.37;
    // where each of the wear's three grids begins, as a share of the wear's time
    const GRIDS: [f32; 3] = [0.0, 0.047, 0.317];
    let of = |s: &str| -> Option<(f32, f32)> {
        let tail = s.rsplit(", ").next()?;
        let mut w = tail.split_whitespace();
        let (_, i, _, n) = (w.next()?, w.next()?.parse::<f32>().ok()?, w.next()?, w.next()?.parse::<f32>().ok()?);
        Some((i, n.max(1.0)))
    };
    if said.starts_with("the plates") {
        0.02 + (PLATES - 0.02) * of(said).map_or(0.0, |(i, n)| (i - 1.0).max(0.0) / n)
    } else if said.starts_with("the rivers' wear") {
        let begun = of(said).map_or(0.0, |(i, n)| if n == 3.0 { GRIDS[(i as usize).clamp(1, 3) - 1] } else { (i - 1.0).max(0.0) / n });
        PLATES + (0.97 - PLATES) * begun
    } else if said.is_empty() {
        0.0
    } else {
        0.97
    }
}

/// The planet's view taken away with the Loading (what the Loading made itself goes as it ends: program.rs).
fn leave(world: &mut World) {
    if world.contains_resource::<isostate_planet::Ask>() {
        isostate_planet::take_away(world);
    }
    world.remove_resource::<isostate_planet::Target>();
    let mut loading = world.resource_mut::<Loading>();
    loading.waits_for_view = None;
    loading.shown = Default::default();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_planets_making_fills_the_first_half_of_the_bar_in_order() {
        let steps = ["", "the plates", "the plates, era 1 of 5", "the plates, era 5 of 5", "the rivers' wear", "the rivers' wear, grid 2 of 3", "the game's region"];
        let parts: Vec<f32> = steps.iter().map(|s| planet_part(s)).collect();
        assert!(parts.windows(2).all(|w| w[0] <= w[1]), "{parts:?}");
        // the plates' share of the planet's time, measured (`planet_part`)
        assert!((planet_part("the rivers' wear") - 0.37).abs() < 1e-6);
        assert!(planet_part("the rivers' wear, grid 3 of 3") > planet_part("the rivers' wear, grid 2 of 3") + 0.1);
        assert!(parts.iter().all(|p| (0.0..=1.0).contains(p)));
    }
}
