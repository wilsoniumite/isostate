//! The program's states: one window from the menu to the game and back
//! (docs/designs/front-door.md, piece 1). Stella, 17 December 2026: "when the
//! game starts, it shouldn't close the window and go back to the command line".
//!
//! ```text
//! Opening ── Menu ⇄ Planet        the start page, and the globe as a guest in it
//!              │  ↑
//!              ↓  │
//!            Loading ── Playing   the planet and the game being made, then the game
//! ```
//!
//! **Opening** lasts one frame, so that every state is entered after the
//! program's own startup: what a state makes is then told from what the
//! program made by when it was spawned.
//!
//! **What a state makes goes when it ends.** Bevy keeps the tick each entity
//! was spawned at, and resources are entities in Bevy 0.20, so the mark that
//! `DespawnOnExit` would carry is kept for every entity already: when the menu,
//! the loading or the game ends, everything spawned since it began is
//! despawned (`sweep`), its resources among them. Bevy's own resources are left
//! alone (only the house's types go), and so are the window and the monitors.
//! Nothing can forget its mark.
//!
//! **The game's systems run only in the game.** The game's plugins are added
//! inside `game_part`, which gives every system they add the condition
//! `in_state(Program::Playing)` and takes the systems they add at startup into
//! schedules of their own, run each time the game begins (`GameParts::start`).
//! The plugins themselves are as they were for a program that was only a game.
//! The resources they make as they are added are made again when a game ends
//! (`fresh`), or kept for the whole run (`keep`); one that is neither stops the
//! program as it starts, so that a new plugin cannot carry one game's state
//! into the next.

use std::collections::{HashMap, HashSet};

use bevy::ecs::change_detection::Tick;
use bevy::ecs::component::ComponentId;
use bevy::ecs::schedule::{ConditionWithAccess, InternedScheduleLabel, ScheduleLabel, SystemKey};
use bevy::prelude::*;

#[derive(States, Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum Program {
    /// the program's first frame
    #[default]
    Opening,
    /// the start page
    Menu,
    /// the globe open over the start page (start_page/globe.rs)
    Planet,
    /// the planet and the game being made (loading.rs)
    Loading,
    /// the game
    Playing,
}

/// The start page and the globe opened from it: the page's things live through both.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct AtMenu;

impl ComputedStates for AtMenu {
    type SourceStates = Program;
    /// Menu to Planet and back is no leaving of the menu. Bevy runs a computed state's OnExit and
    /// OnEnter when it is computed again to the same value unless told not to, and the menu's
    /// sweep then took the globe away in the frame it opened and laid the page again: On the
    /// globe did nothing (Stella's playtest, 20 December 2026).
    const ALLOW_SAME_STATE_TRANSITIONS: bool = false;
    fn compute(p: Program) -> Option<Self> {
        matches!(p, Program::Menu | Program::Planet).then_some(AtMenu)
    }
}

/// Where the program goes from `Opening`.
#[derive(Resource)]
struct FirstState(Program);

/// When each state that sweeps began: the world's tick as it was entered.
#[derive(Resource, Default)]
struct Since {
    menu: Option<Tick>,
    loading: Option<Tick>,
    playing: Option<Tick>,
}

/// What `game_part` gathered: the game's startup schedules, and the
/// resources its plugins made and how each is treated when a game ends.
#[derive(Resource, Default)]
pub struct GameParts {
    start: Vec<Schedule>,
    /// the resources the game's plugins made as they were added
    made: Vec<(ComponentId, String)>,
    /// each made again when a game ends, by its component
    fresh: HashMap<ComponentId, fn(&mut World)>,
    /// each kept for the run
    kept: HashSet<ComponentId>,
}

pub fn plugin(app: &mut App, first: Program) {
    app.init_state::<Program>()
        .add_computed_state::<AtMenu>()
        .insert_resource(FirstState(first))
        .init_resource::<Since>()
        .init_resource::<GameParts>()
        .init_resource::<Standing>()
        .add_systems(Update, open.run_if(in_state(Program::Opening)))
        .add_systems(OnEnter(AtMenu), begin_menu)
        .add_systems(OnExit(AtMenu), end_menu.in_set(Sweep))
        .add_systems(OnEnter(Program::Loading), begin_loading)
        .add_systems(OnExit(Program::Loading), end_loading.in_set(Sweep))
        .add_systems(OnEnter(Program::Playing), (begin_playing.before(GameBegins), game_startup.after(GameBegins)))
        .add_systems(OnExit(Program::Playing), end_playing.in_set(Sweep))
        .add_observer(keep_ticks);
    if let Some(render) = app.get_sub_app_mut(bevy::render::RenderApp) {
        render.add_systems(bevy::render::Render, forget_gone_views.in_set(bevy::render::RenderSystems::Cleanup));
    }
}

/// The renderer's bind groups for unpacking bins and placing uniforms, of the views gone, let
/// go. Bevy 0.20.1 makes them again each frame for each view, keyed by the view, and never takes
/// out those of a view that has gone: each holds the buffers of its view's batches, some 160
/// small ones a game, and they hold the block of graphics memory each lies in (256 MB with
/// Bevy's own setting). A game left and begun ten times kept 2.5 GB that way.
fn forget_gone_views(views: Query<&bevy::render::view::ExtractedView>, unpacking: Option<ResMut<bevy::pbr::BinUnpackingBindGroups>>, uniforms: Option<ResMut<bevy::pbr::UniformAllocationBindGroups>>) {
    let live: HashSet<bevy::render::view::RetainedViewEntity> = views.iter().map(|v| v.retained_view_entity).collect();
    if let Some(mut u) = unpacking {
        u.0.retain(|k, _| live.contains(&k.view));
    }
    if let Some(mut u) = uniforms {
        u.0.retain(|k, _| live.contains(&k.view));
    }
}

/// The game's own systems as it begins: after its tick is taken and its
/// resources put in, before its startup (main.rs `install` is in it).
#[derive(SystemSet, Clone, Debug, PartialEq, Eq, Hash)]
pub struct GameBegins;

/// What a state made swept away as it ends: what a state does as it ends comes before.
#[derive(SystemSet, Clone, Debug, PartialEq, Eq, Hash)]
pub struct Sweep;

/// The first state set, and the program's own resources, as they stand once it has started,
/// noted: they last the run (`Standing`).
fn open(world: &mut World) {
    let first = world.resource::<FirstState>().0;
    world.resource_mut::<NextState<Program>>().set(first);
    let ids: Vec<ComponentId> = world.iter_resources().map(|(id, _, _)| id).collect();
    world.insert_resource(Standing(ids.into_iter().collect()));
}

/// The resources there were as the program started: each lasts the run, whatever a state puts
/// in its place (the game's `fresh` ones are made again as it ends). Any other of the house's
/// resources put in during a state goes as the state ends.
#[derive(Resource, Default)]
struct Standing(HashSet<ComponentId>);

/// The ticks kept here stay comparable with the world's, as Bevy keeps its own.
fn keep_ticks(check: On<bevy::ecs::change_detection::CheckChangeTicks>, mut since: ResMut<Since>) {
    let Since { menu, loading, playing } = &mut *since;
    for t in [menu, loading, playing].into_iter().flatten() {
        t.check_tick(*check);
    }
}

fn begin_menu(world: &mut World) {
    let t = world.change_tick();
    world.resource_mut::<Since>().menu = Some(t);
}

fn end_menu(world: &mut World) {
    if let Some(t) = world.resource_mut::<Since>().menu.take() {
        sweep(world, t, "the start page");
    }
}

fn begin_loading(world: &mut World) {
    let t = world.change_tick();
    world.resource_mut::<Since>().loading = Some(t);
}

fn end_loading(world: &mut World) {
    if let Some(t) = world.resource_mut::<Since>().loading.take() {
        sweep(world, t, "the loading");
    }
}

fn begin_playing(world: &mut World) {
    // the planet the start page held in hand, about a gigabyte, is let go of: the game's region
    // is laid flat, and the page holds the next one again when it is back (start_page.rs `enter`)
    isostate_core::globeland::hold_planets(false);
    let t = world.change_tick();
    world.resource_mut::<Since>().playing = Some(t);
}

/// The game's startup: what its plugins added to `Startup` and the rest, run
/// as the game begins, every time it does.
fn game_startup(world: &mut World) {
    world.resource_scope(|world, mut parts: Mut<GameParts>| {
        for s in &mut parts.start {
            s.run(world);
        }
    });
}

fn end_playing(world: &mut World) {
    if let Some(t) = world.resource_mut::<Since>().playing.take() {
        sweep(world, t, "the game");
    }
    // and what the game's plugins made as they were added, made again for the next
    let fresh: Vec<fn(&mut World)> = world.resource::<GameParts>().fresh.values().copied().collect();
    for f in fresh {
        f(world);
    }
}

/// The house's own types: the viewer's and the planet's.
fn ours(name: &str) -> bool {
    name.starts_with("isostate_viewer::") || name.starts_with("isostate_planet::")
}

/// Despawn everything spawned since `since`: entities and the house's own
/// resources, but not the window, the monitors, Bevy's own resources, or what
/// lasts for the run (`Lasting`).
fn sweep(world: &mut World, since: Tick, what: &str) {
    let before = crate::diagnostics::in_use();
    let now = world.change_tick();
    let window = world.component_id::<Window>();
    let monitor = world.component_id::<bevy::window::Monitor>();
    let lasting = world.component_id::<Lasting>();
    let resource = world.component_id::<bevy::ecs::resource::IsResource>();
    let standing = &world.resource::<Standing>().0;
    let mut gone = Vec::new();
    let mut resources = Vec::new();
    for e in world.iter_entities() {
        let has = |id: Option<ComponentId>| id.is_some_and(|id| e.contains_id(id));
        if has(resource) {
            // (a resource's entity holds it, and may be the one an earlier state's of its kind
            // had: it is told by when the resource was put in. The house's own go, unless they
            // stand for the run; Bevy's stay.)
            let Some(r) = e.get::<bevy::ecs::resource::IsResource>() else { continue };
            let id = r.resource_component_id();
            let put = e.get_change_ticks_by_id(id).is_some_and(|t| t.added.is_newer_than(since, now));
            if put && !standing.contains(&id) && world.components().get_info(id).is_some_and(|i| ours(&i.name().to_string())) {
                resources.push(id);
            }
            continue;
        }
        if !e.spawn_tick().is_newer_than(since, now) || has(window) || has(monitor) || has(lasting) {
            continue;
        }
        gone.push(e.id());
    }
    for e in &gone {
        if let Ok(e) = world.get_entity_mut(*e) {
            e.despawn();
        }
    }
    // (a resource is taken out as a resource, which lets its entity go)
    for id in &resources {
        world.remove_resource_by_id(*id);
    }
    world.flush();
    // the tooltips open were of what has gone
    world.insert_resource(crate::tips::Tips::default());
    if std::env::var_os("ISOSTATE_SWEEP").is_some() {
        let names: Vec<String> = resources.iter().filter_map(|id| world.components().get_info(*id).map(|i| i.name().to_string().rsplit("::").next().unwrap_or_default().to_string())).collect();
        eprintln!("{what} ended: {} things it made swept away, and {} resources: {}; {} MB in use before, {} MB after", gone.len(), resources.len(), names.join(", "), before >> 20, crate::diagnostics::in_use() >> 20);
    }
}

/// Spawned in a state, and kept after it: a card every state shares.
#[derive(Component)]
pub struct Lasting;

/// Add the game's plugins: every system they add runs only while the game is
/// played, and what they add at startup runs each time a game begins.
pub fn game_part(app: &mut App, f: impl FnOnce(&mut App)) {
    let startup: [InternedScheduleLabel; 3] = [PreStartup.intern(), Startup.intern(), PostStartup.intern()];
    let (taken, before, res_before) = {
        let world = app.world_mut();
        let res_before: HashSet<ComponentId> = world.resource_entities().iter().map(|(id, _)| id).collect();
        let mut schedules = world.resource_mut::<Schedules>();
        let taken: Vec<Option<Schedule>> = startup.iter().map(|l| schedules.remove(*l)).collect();
        let before: HashMap<InternedScheduleLabel, HashSet<SystemKey>> = schedules.iter().map(|(_, s)| (s.label(), s.graph().systems.iter().map(|(k, _, _)| k).collect())).collect();
        (taken, before, res_before)
    };
    f(app);
    let world = app.world_mut();
    let mut start = Vec::new();
    {
        let mut schedules = world.resource_mut::<Schedules>();
        for (label, old) in startup.iter().zip(taken) {
            if let Some(s) = schedules.remove(*label) {
                start.push(s);
            }
            if let Some(o) = old {
                schedules.insert(o);
            }
        }
        for (_, s) in schedules.iter_mut() {
            // the program's own startup, put back as it was: none of it is the game's. (Until 19
            // December 2026 it was gated as the game's too, being out of `before`, so it found the
            // program in the Opening and never ran: What's new never read the devlog.)
            if startup.contains(&s.label()) {
                continue;
            }
            let had = before.get(&s.label());
            let new: Vec<SystemKey> = s.graph().systems.iter().map(|(k, _, _)| k).filter(|k| had.is_none_or(|h| !h.contains(k))).collect();
            let systems = &mut s.graph_mut().systems;
            for k in new {
                if let Some(c) = systems.get_conditions_mut(k) {
                    c.push(ConditionWithAccess::new(Box::new(IntoSystem::into_system(in_state(Program::Playing)))));
                }
            }
        }
    }
    let made: Vec<(ComponentId, String)> = world
        .resource_entities()
        .iter()
        .map(|(id, _)| id)
        .filter(|id| !res_before.contains(id))
        .filter_map(|id| world.components().get_info(id).map(|i| (id, i.name().to_string())))
        .filter(|(_, name)| ours(name))
        .collect();
    let mut parts = world.resource_mut::<GameParts>();
    parts.start.extend(start);
    parts.made.extend(made);
}

/// A resource the game's plugins made, made again as each game ends.
pub fn fresh<R: Resource + FromWorld>(app: &mut App) {
    let id = app.world_mut().register_component::<R>();
    app.world_mut().resource_mut::<GameParts>().fresh.insert(id, |w: &mut World| {
        let r = R::from_world(w);
        w.insert_resource(r);
    });
}

/// A resource the game's plugins made, kept as it is for the whole run.
pub fn keep<R: Resource>(app: &mut App) {
    let id = app.world_mut().register_component::<R>();
    app.world_mut().resource_mut::<GameParts>().kept.insert(id);
}

/// The resources the game's plugins made that are neither made fresh nor kept, by name.
pub fn unsorted(app: &App) -> Vec<String> {
    let parts = app.world().resource::<GameParts>();
    parts.made.iter().filter(|(id, _)| !parts.fresh.contains_key(id) && !parts.kept.contains(id)).map(|(_, n)| n.clone()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Resource, Default)]
    struct Ran {
        program: u32,
        game: u32,
    }

    /// The program's own startup runs once as it starts, whatever state it opens in; the game's
    /// waits for a game, and runs each time one begins.
    #[test]
    fn the_programs_startup_runs_at_once_and_the_games_with_each_game() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin));
        app.init_resource::<Ran>();
        app.add_systems(Startup, |mut ran: ResMut<Ran>| ran.program += 1);
        plugin(&mut app, Program::Menu);
        game_part(&mut app, |app| {
            app.add_systems(Startup, |mut ran: ResMut<Ran>| ran.game += 1);
        });
        for _ in 0..4 {
            app.update();
        }
        assert_eq!((app.world().resource::<Ran>().program, app.world().resource::<Ran>().game), (1, 0));
        app.world_mut().resource_mut::<NextState<Program>>().set(Program::Playing);
        app.update();
        app.update();
        assert_eq!((app.world().resource::<Ran>().program, app.world().resource::<Ran>().game), (1, 1));
    }

    #[derive(Resource)]
    struct OpenedOnThePage;

    /// The globe opened over the page (Menu to Planet) and closed again neither ends nor begins the
    /// menu: what the menu made stays, and its sweep does not run. It did, and the globe went in
    /// the frame it came.
    #[test]
    fn the_globe_opened_over_the_page_leaves_the_menu_standing() {
        #[derive(Resource, Default)]
        struct Menus(u32);
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin));
        app.init_resource::<Menus>();
        plugin(&mut app, Program::Menu);
        app.add_systems(OnEnter(AtMenu), |mut m: ResMut<Menus>| m.0 += 1);
        for _ in 0..3 {
            app.update();
        }
        assert_eq!(app.world().resource::<Menus>().0, 1);
        app.world_mut().insert_resource(OpenedOnThePage);
        app.world_mut().resource_mut::<NextState<Program>>().set(Program::Planet);
        app.update();
        app.update();
        assert_eq!(*app.world().resource::<State<Program>>().get(), Program::Planet);
        assert!(app.world().contains_resource::<OpenedOnThePage>(), "opening the globe swept the menu's things away");
        app.world_mut().resource_mut::<NextState<Program>>().set(Program::Menu);
        app.update();
        app.update();
        assert!(app.world().contains_resource::<OpenedOnThePage>(), "closing the globe swept the menu's things away");
        assert_eq!(app.world().resource::<Menus>().0, 1, "the menu was begun again");
    }
}
