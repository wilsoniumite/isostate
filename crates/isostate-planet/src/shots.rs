//! Pictures of a planet with no window (`--shots DIR`): the planet forming,
//! where it is made, as its film reaches a quarter, a half and three quarters
//! of the way, once flat, and then the rivers wearing it, on the globe and flat; every layer of today's globe, the game's region near, and the
//! plates' film at its start, middle and end; then the program closes. For checking the view's
//! look without anyone at a window, as the game's `--shots` is.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use bevy::prelude::*;
use bevy::render::render_resource::PipelineCache;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::render::{Render, RenderApp, RenderSystems};
use isostate_globe::rock::Rich;

use crate::layers::Layer;
use crate::{Orbit, View};

/// The picture the camera draws into.
#[derive(Resource, Clone)]
pub struct Target(pub Handle<Image>);

/// Pipelines the renderer is still making: a picture waits for none to be.
#[derive(Resource, Clone, Default)]
struct PipelinesWaiting(Arc<AtomicUsize>);

fn count_waiting(cache: Option<Res<PipelineCache>>, waiting: Res<PipelinesWaiting>) {
    if let Some(cache) = cache {
        waiting.0.store(cache.waiting_pipelines().count(), Ordering::Relaxed);
    }
}

/// Where a picture is taken from.
#[derive(Clone, Copy)]
enum From {
    /// Above the game's region, at this distance in planet radii.
    Home(f32),
    /// Above this place.
    At(f32, f32, f32),
}

#[derive(Clone)]
struct Shot {
    name: String,
    layer: Layer,
    /// The timeline's place as a share of the film (1 is today, worn).
    time: f32,
    from: From,
    factor: f32,
    /// A region picked at the game's own place, a little east of it.
    pick: bool,
}

#[derive(Resource)]
struct Plan {
    dir: PathBuf,
    shots: Vec<Shot>,
    k: usize,
    frames: u32,
    /// The frame the picture was asked for at.
    asked: Option<u32>,
    set_at: Option<u32>,
    /// The shares of the film at which the planet forming is pictured, those not yet taken.
    forming: Vec<f32>,
    /// The pictures of the wear not yet taken: the words of the making each waits for, how long
    /// after them, s, its name, and whether it is flat; and when the words were first said, and
    /// when the last was taken.
    wearing: Vec<(&'static str, f32, &'static str, bool)>,
    said_at: Option<std::time::Instant>,
}

fn list() -> Vec<Shot> {
    let today = |name: &str, layer: Layer| Shot { name: name.into(), layer, time: 1.0, from: From::Home(3.2), factor: crate::mesh::FACTOR_DEFAULT, pick: false };
    let mut v = vec![
        today("01-ground", Layer::Ground),
        today("02-height", Layer::Height),
        today("03-climate", Layer::Climate),
        today("04-rock", Layer::Rock),
        today("05-coal", Layer::Riches(Rich::Coal)),
        today("06-iron", Layer::Riches(Rich::Iron)),
        today("07-plates", Layer::Plates),
        today("08-age", Layer::Age),
        today("09-ice", Layer::Ice),
    ];
    v.push(Shot { name: "10-ground-near".into(), from: From::Home(2.0), pick: true, ..today("", Layer::Ground) });
    v.push(Shot { name: "11-height-near-x10".into(), from: From::Home(1.6), factor: 10.0, ..today("", Layer::Height) });
    v.push(Shot { name: "12-ground-far-side".into(), from: From::At(-25.0, 180.0, 3.2), ..today("", Layer::Ground) });
    for (k, t) in [0.0f32, 0.5, 0.9].iter().enumerate() {
        v.push(Shot { name: format!("{:02}-film-plates-{k}", 13 + k), time: *t, from: From::Home(3.2), ..today("", Layer::Plates) });
    }
    v.push(Shot { name: "16-film-height-start".into(), time: 0.0, from: From::Home(3.2), ..today("", Layer::Height) });
    v
}

/// The pictures of the wear (`Plan::wearing`), one after another.
const WEARING: [(&str, f32, &str, bool); 6] = [
    ("the plates, era 2", 2.0, "00-forming-flat", true),
    ("the rivers' wear, grid 1", 3.0, "00-wearing-1", false),
    ("the rivers' wear, grid 2", 12.0, "00-wearing-2", false),
    ("the rivers' wear, grid 2", 4.0, "00-wearing-2-flat", true),
    ("the rivers' wear, grid 3", 25.0, "00-wearing-3", false),
    ("the rivers' wear, grid 3", 4.0, "00-wearing-3-flat", true),
];

pub fn plugin(app: &mut App, dir: PathBuf, _size: (u32, u32)) {
    let waiting = PipelinesWaiting::default();
    app.insert_resource(waiting.clone());
    if let Some(render) = app.get_sub_app_mut(RenderApp) {
        render.insert_resource(waiting).add_systems(Render, count_waiting.in_set(RenderSystems::Cleanup));
    }
    app.insert_resource(Plan { dir, shots: list(), k: 0, frames: 0, asked: None, set_at: None, forming: vec![0.25, 0.5, 0.75], wearing: WEARING.to_vec(), said_at: None });
    app.add_systems(Update, shoot.after(crate::ui::legend));
}

#[allow(clippy::too_many_arguments)]
fn shoot(mut commands: Commands, ask: Res<crate::Ask>, mut plan: ResMut<Plan>, view: Option<ResMut<View>>, orbit: Option<ResMut<Orbit>>, target: Res<Target>, waiting: Res<PipelinesWaiting>, mut exit: MessageWriter<AppExit>) {
    plan.frames += 1;
    let (Some(mut view), Some(mut orbit)) = (view, orbit) else { return };
    let Some(g) = view.globe.clone() else {
        if plan.frames % 300 == 0 {
            eprintln!("{}", view.said);
        }
        // the planet forming, pictured as the film passes each share, while it goes on
        if let Some(f) = view.film.clone()
            && !f.done()
            && let Some(&share) = plan.forming.first()
            && view.time >= share * (f.total - 1) as f32
        {
            let path = plan.dir.join(format!("00-forming-{:02}.png", (share * 100.0).round()));
            let _ = std::fs::create_dir_all(&plan.dir);
            commands.spawn(Screenshot::image(target.0.clone())).observe(save_to_disk(path));
            eprintln!("the planet forming: {} ({} of {} pictures in)", view.when(), f.frames.len(), f.total);
            plan.forming.remove(0);
        }
        // and as the rivers wear it: the flat map or the globe asked for as its button does
        if let Some(&(words, after, name, flat)) = plan.wearing.first()
            && isostate_globe::progress::now().starts_with(words)
        {
            let since = *plan.said_at.get_or_insert_with(std::time::Instant::now);
            if view.flat != flat {
                crate::show_flat(&mut view, flat);
            }
            if since.elapsed().as_secs_f32() >= after {
                let _ = std::fs::create_dir_all(&plan.dir);
                commands.spawn(Screenshot::image(target.0.clone())).observe(save_to_disk(plan.dir.join(format!("{name}.png"))));
                eprintln!("{name}: {} · {}", view.said, view.when());
                plan.wearing.remove(0);
                plan.said_at = None;
            }
        }
        return;
    };
    if view.flat {
        crate::show_flat(&mut view, false);
    }
    let frames = plan.frames;
    let Some(shot) = plan.shots.get(plan.k).cloned() else {
        // Play here, as far as a picture can take it: the region picked east of the game's own
        // kept for the game where the planet is in hand, and the game's words written down
        let home = g.home.unwrap_or((0.0, 0.0));
        crate::pick(&mut view, home.0, home.1 + 3.0);
        let ask = ask.clone();
        let args = crate::ready_to_play(&ask, &view);
        let file = plan.dir.join("play-here.txt");
        let _ = std::fs::write(&file, args.join(" "));
        eprintln!("the planet's pictures are in {}; Play here's words in {}: {}", plan.dir.display(), file.display(), args.join(" "));
        exit.write(AppExit::Success);
        return;
    };
    let path = plan.dir.join(format!("{}.png", shot.name));
    match (plan.set_at, plan.asked) {
        (None, _) => {
            crate::set_layer(&mut view, shot.layer);
            if view.factor != shot.factor {
                view.factor = shot.factor;
                view.redo.relief = true;
                view.redo.film = true;
                view.redo.lines = true;
            }
            let t = shot.time * view.today();
            crate::set_time(&mut view, t);
            view.redo.film = true;
            view.redo.lines = true;
            view.redo.legend = true;
            let home = g.home.unwrap_or((0.0, 0.0));
            if shot.pick {
                crate::pick(&mut view, home.0, home.1 + 3.0);
            } else if view.region.is_some() {
                view.region = None;
            }
            let (la, lo, d) = match shot.from {
                From::Home(d) => (home.0 as f32, home.1 as f32, d),
                From::At(la, lo, d) => (la, lo, d),
            };
            *orbit = Orbit::at(la.clamp(-85.0, 85.0), lo, d);
            plan.set_at = Some(frames);
        }
        (Some(set), None) => {
            if frames < set + 12 || waiting.0.load(Ordering::Relaxed) > 0 && frames < set + 600 {
                return;
            }
            let _ = std::fs::create_dir_all(&plan.dir);
            let _ = std::fs::remove_file(&path);
            commands.spawn(Screenshot::image(target.0.clone())).observe(save_to_disk(path.clone()));
            plan.asked = Some(frames);
        }
        (Some(_), Some(at)) => {
            if !path.exists() && frames < at + 300 {
                return;
            }
            if !path.exists() {
                eprintln!("the picture {} was not written", path.display());
                exit.write(AppExit::from_code(1));
                return;
            }
            plan.k += 1;
            plan.set_at = None;
            plan.asked = None;
        }
    }
}
