//! The planet's view's cards: its name and what it is doing, the layers, the
//! factor the heights are drawn by, the timeline of the plates' film, the
//! legend, and the region picked. In the game's colours (the viewer's
//! `ui.rs`), terms and numbers on the cards (her language pass of 26 November).

use bevy::prelude::*;
use bevy::ui::{FocusPolicy, RelativeCursorPosition};

use crate::layers::{self, Layer};
use crate::{Ask, OverUi, Part, View};

#[derive(Resource, Clone)]
pub struct UiFont(pub Handle<Font>);

pub const PAPER: Color = Color::srgba(0.99, 0.97, 0.92, 0.93);
pub const INK: Color = Color::srgb(0.20, 0.17, 0.14);
pub const MUTED: Color = Color::srgb(0.47, 0.42, 0.36);
pub const BTN: Color = Color::srgb(0.945, 0.905, 0.82);
pub const BTN_HOVER: Color = Color::srgb(0.915, 0.86, 0.75);
pub const BTN_ON: Color = Color::srgb(0.80, 0.70, 0.52);

#[derive(Component)]
pub(crate) struct LayerButton(Layer);

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Act {
    Taller,
    Flatter,
    Rivers,
    Play,
    Today,
    PlayHere,
    LetGo,
    GameRegion,
    /// A guest's way back to its host, with nothing chosen.
    Back,
}

#[derive(Component)]
pub(crate) struct Title;
#[derive(Component)]
pub(crate) struct Status;
#[derive(Component)]
pub(crate) struct About;
#[derive(Component)]
pub(crate) struct Factor;
#[derive(Component)]
pub(crate) struct When;
#[derive(Component)]
pub(crate) struct PlayLabel;
#[derive(Component)]
pub(crate) struct RiversLabel;
#[derive(Component)]
pub(crate) struct TimeBar;
#[derive(Component)]
pub(crate) struct TimeMarker;
#[derive(Component)]
pub(crate) struct Ticks;
#[derive(Component)]
pub(crate) struct LegendRows;
#[derive(Component)]
pub(crate) struct LegendTitle;
#[derive(Component)]
pub(crate) struct RegionCard;
#[derive(Component)]
pub(crate) struct RegionText;

pub fn text(font: &Handle<Font>, s: &str, size: f32, color: Color) -> (Text, TextFont, TextColor) {
    (Text::new(s), TextFont { font: font.clone().into(), font_size: FontSize::Px(size), ..default() }, TextColor(color))
}

fn card(node: Node) -> impl Bundle {
    (Node { border_radius: BorderRadius::all(Val::Px(12.0)), padding: UiRect::axes(Val::Px(14.0), Val::Px(10.0)), ..node }, BackgroundColor(PAPER), Interaction::default(), FocusPolicy::Block, Part)
}

/// A button: a node that the pointer's press and hover are read on, as the game's are.
#[derive(Component)]
pub struct Btn;

fn button(node: Node) -> impl Bundle {
    (Btn, Interaction::default(), Node { padding: UiRect::axes(Val::Px(10.0), Val::Px(4.0)), border_radius: BorderRadius::all(Val::Px(8.0)), justify_content: JustifyContent::Center, ..node }, BackgroundColor(BTN))
}

/// The view's cards, each laid on the view's own camera `cam` (so that a
/// host's cards stay on the host's); a guest's with Back and Choose this region.
pub(crate) fn spawn(commands: &mut Commands, f: &Handle<Font>, cam: Entity, guest: bool, watch: bool) {
    let at = |top: Option<f32>, left: Option<f32>, right: Option<f32>, bottom: Option<f32>| Node {
        position_type: PositionType::Absolute,
        top: top.map_or(Val::Auto, Val::Px),
        left: left.map_or(Val::Auto, Val::Px),
        right: right.map_or(Val::Auto, Val::Px),
        bottom: bottom.map_or(Val::Auto, Val::Px),
        flex_direction: FlexDirection::Column,
        row_gap: Val::Px(4.0),
        ..default()
    };
    let on = UiTargetCamera(cam);
    // a watched view has no card of its own (`Ask::watch`): the host's Loading stands over it and
    // says the planet's name and how far its making has gone, with the bar, and its card is there
    // whether a planet stands behind it or not. The two said nearly the same thing until 18 December 2026
    if watch {
        return;
    }
    // the planet's name and what is being done; a guest's Back beside the name
    commands.spawn((card(Node { max_width: Val::Px(560.0), ..at(Some(16.0), Some(16.0), None, None) }), on.clone())).with_children(|c| {
        c.spawn(Node { column_gap: Val::Px(14.0), align_items: AlignItems::Center, ..default() }).with_children(|r| {
            if guest {
                r.spawn((button(Node::default()), Act::Back)).with_children(|b| {
                    b.spawn(text(f, "Back", 16.0, INK));
                });
            }
            r.spawn((text(f, "Planet", 30.0, INK), Title));
        });
        c.spawn((text(f, "", 15.0, MUTED), Status));
        c.spawn((text(f, "", 15.0, INK), About));
    });
    // the layers
    commands.spawn((card(at(Some(150.0), Some(16.0), None, None)), on.clone())).with_children(|c| {
        c.spawn(text(f, "Layers", 17.0, INK));
        for (k, l) in Layer::ALL.iter().enumerate() {
            c.spawn((button(Node { justify_content: JustifyContent::FlexStart, ..default() }), LayerButton(*l))).with_children(|b| {
                b.spawn(text(f, &format!("{}  {}", k + 1, l.name()), 15.0, INK));
            });
        }
    });
    // the heights' factor, the rivers
    commands.spawn((card(Node { align_items: AlignItems::FlexEnd, ..at(Some(16.0), None, Some(16.0), None) }), on.clone())).with_children(|c| {
        c.spawn(Node { column_gap: Val::Px(6.0), align_items: AlignItems::Center, ..default() }).with_children(|r| {
            r.spawn((text(f, "", 15.0, INK), Factor));
            r.spawn((button(Node::default()), Act::Flatter)).with_children(|b| {
                b.spawn(text(f, "−", 16.0, INK));
            });
            r.spawn((button(Node::default()), Act::Taller)).with_children(|b| {
                b.spawn(text(f, "+", 16.0, INK));
            });
        });
        c.spawn((button(Node::default()), Act::Rivers)).with_children(|b| {
            b.spawn((text(f, "Hide rivers today", 15.0, INK), RiversLabel));
        });
        c.spawn((button(Node::default()), Act::GameRegion)).with_children(|b| {
            b.spawn(text(f, "Find default region", 15.0, INK));
        });
    });
    // the region picked
    commands.spawn((card(Node { display: Display::None, width: Val::Px(360.0), ..at(Some(190.0), None, Some(16.0), None) }), RegionCard, on.clone())).with_children(|c| {
        c.spawn((text(f, "", 15.0, INK), RegionText));
        c.spawn(Node { column_gap: Val::Px(8.0), margin: UiRect::top(Val::Px(6.0)), ..default() }).with_children(|r| {
            // (a guest's host begins the game: the region goes back to it)
            r.spawn((button(Node::default()), Act::PlayHere)).with_children(|b| {
                b.spawn(text(f, if guest { "Choose this region" } else { "Play here" }, 16.0, INK));
            });
            r.spawn((button(Node::default()), Act::LetGo)).with_children(|b| {
                b.spawn(text(f, "Clear", 16.0, INK));
            });
        });
    });
    // the legend
    commands.spawn((card(Node { min_width: Val::Px(220.0), ..at(None, None, Some(16.0), Some(96.0)) }), on.clone())).with_children(|c| {
        c.spawn((text(f, "", 16.0, INK), LegendTitle));
        c.spawn((Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(2.0), ..default() }, LegendRows));
    });
    // the timeline
    commands.spawn((card(Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: Val::Px(12.0), ..at(None, Some(16.0), Some(16.0), Some(16.0)) }), on.clone())).with_children(|c| {
        c.spawn((button(Node { width: Val::Px(70.0), ..default() }), Act::Play)).with_children(|b| {
            b.spawn((text(f, "Play", 16.0, INK), PlayLabel));
        });
        c.spawn(Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, row_gap: Val::Px(4.0), ..default() }).with_children(|col| {
            col.spawn((text(f, "", 15.0, INK), When));
            col.spawn((
                Node { height: Val::Px(18.0), width: Val::Percent(100.0), border_radius: BorderRadius::all(Val::Px(6.0)), ..default() },
                BackgroundColor(BTN),
                Interaction::default(),
                RelativeCursorPosition::default(),
                TimeBar,
            ))
            .with_children(|bar| {
                bar.spawn((Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() }, Ticks));
                bar.spawn((Node { position_type: PositionType::Absolute, width: Val::Px(6.0), height: Val::Px(24.0), top: Val::Px(-3.0), left: Val::Percent(0.0), border_radius: BorderRadius::all(Val::Px(3.0)), ..default() }, BackgroundColor(INK), TimeMarker));
            });
        });
        c.spawn((button(Node::default()), Act::Today)).with_children(|b| {
            b.spawn(text(f, "Today", 16.0, INK));
        });
    });
    // Keep the keys legible over ice as well as sea. The strip takes no input.
    commands.spawn((
        Node { padding: UiRect::axes(Val::Px(12.0), Val::Px(6.0)), border_radius: BorderRadius::all(Val::Px(9.0)), ..at(None, Some(16.0), None, Some(88.0)) },
        BackgroundColor(Color::srgba(0.06, 0.07, 0.09, 0.86)),
        Part,
        on,
    )).with_children(|c| {
        let escape = if guest { "Esc clear or back" } else { "Esc clear" };
        let help = format!(
            "Drag or WASD to turn · Wheel or + − to zoom · Click today's planet to pick a region · {escape}\n\
             1–9 layers · [ ] heights drawn · R rivers · Space play/pause · Left/Right era · Home start · End today"
        );
        c.spawn(text(f, &help, 14.0, Color::WHITE));
    });
}

/// Whether the pointer is over a card, so that a drag there does not turn the globe.
pub(crate) fn over_ui(mut over: ResMut<OverUi>, q: Query<&Interaction, With<Part>>, buttons: Query<&Interaction, With<Btn>>) {
    over.0 = q.iter().chain(buttons.iter()).any(|i| *i != Interaction::None);
}

#[allow(clippy::type_complexity)]
pub(crate) fn buttons(
    ask: Res<Ask>,
    view: Option<ResMut<View>>,
    mut orbit: ResMut<crate::Orbit>,
    layers_q: Query<(&Interaction, &LayerButton), Changed<Interaction>>,
    acts: Query<(&Interaction, &Act), Changed<Interaction>>,
    mut actions: Query<(&Act, &mut Node)>,
    mut colours: Query<(&Interaction, &mut BackgroundColor, Option<&LayerButton>), With<Btn>>,
) {
    let Some(mut view) = view else { return };
    for (i, l) in &layers_q {
        if *i == Interaction::Pressed {
            crate::set_layer(&mut view, l.0);
        }
    }
    for (i, a) in &acts {
        if *i != Interaction::Pressed {
            continue;
        }
        match a {
            Act::Taller => crate::step_factor(&mut view, 1),
            Act::Flatter => crate::step_factor(&mut view, -1),
            Act::Rivers => {
                view.rivers = !view.rivers;
                view.redo.lines = true;
            }
            Act::Play => crate::play(&mut view),
            Act::Today => {
                let t = view.today();
                crate::set_time(&mut view, t);
            }
            // With no playable pick, play_here would start the game at its default region.
            Act::PlayHere => match crate::picked_at(&view) {
                Some(at) if ask.guest && view.at_today() => crate::leave_with(&mut view, Some(at)),
                Some(_) if view.at_today() => crate::play_here(&ask, &mut view),
                _ => {}
            },
            Act::Back => crate::leave_with(&mut view, None),
            Act::LetGo => {
                view.region = None;
                view.redo.lines = true;
            }
            Act::GameRegion => {
                if let Some((la, lo)) = view.globe.as_ref().and_then(|g| g.home) {
                    orbit.to = (la as f32, lo as f32, orbit.to.2.min(1.9));
                    let t = view.today();
                    crate::set_time(&mut view, t);
                }
            }
        }
    }
    for (act, mut node) in &mut actions {
        if matches!(act, Act::PlayHere) {
            let display = if view.at_today() && crate::picked_at(&view).is_some() { Display::Flex } else { Display::None };
            if node.display != display {
                node.display = display;
            }
        }
    }
    let layer = view.layer.shown(view.film.is_none() || view.at_today());
    for (i, mut bg, l) in &mut colours {
        let on = l.is_some_and(|l| l.0 == layer);
        bg.0 = match i {
            Interaction::Pressed => BTN_ON,
            Interaction::Hovered => BTN_HOVER,
            Interaction::None if on => BTN_ON,
            Interaction::None => BTN,
        };
    }
}

/// A click or drag on the timeline's bar puts the film there.
pub(crate) fn timeline_click(view: Option<ResMut<View>>, q: Query<(&Interaction, &RelativeCursorPosition), With<TimeBar>>) {
    let Some(mut view) = view else { return };
    for (i, rel) in &q {
        if *i != Interaction::Pressed {
            continue;
        }
        let Some(n) = rel.normalized else { continue };
        let t = ((n.x + 0.5).clamp(0.0, 1.0) * view.today() * 2.0).round() / 2.0;
        crate::set_time(&mut view, t);
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn texts(
    mut commands: Commands,
    ask: Res<Ask>,
    view: Option<Res<View>>,
    font: Res<UiFont>,
    mut q: ParamSet<(
        Query<&mut Text, With<Title>>,
        Query<&mut Text, With<Status>>,
        Query<&mut Text, With<About>>,
        Query<&mut Text, With<Factor>>,
        Query<&mut Text, With<When>>,
        Query<&mut Text, With<PlayLabel>>,
        Query<&mut Text, With<RiversLabel>>,
        Query<&mut Text, With<RegionText>>,
    )>,
    mut marker: Query<&mut Node, (With<TimeMarker>, Without<RegionCard>)>,
    mut region: Query<&mut Node, (With<RegionCard>, Without<TimeMarker>)>,
    ticks: Query<(Entity, Option<&Children>), With<Ticks>>,
    mut laid: Local<Vec<usize>>,
) {
    let Some(view) = view else { return };
    let set = |t: &mut Text, s: String| {
        if t.0 != s {
            t.0 = s;
        }
    };
    for mut t in &mut q.p0() {
        set(&mut t, format!("Planet {}", ask.seed));
    }
    for mut t in &mut q.p1() {
        set(&mut t, view.said.clone());
    }
    let about = view.globe.as_ref().map(|g| format!("Radius {} km · {:.0}% land · {} eras × {} Myr", layers::thousands(g.radius_km), 100.0 * g.land_share(), g.eras, layers::thousands(g.era_myr))).unwrap_or_default();
    for mut t in &mut q.p2() {
        set(&mut t, about.clone());
    }
    for mut t in &mut q.p3() {
        set(&mut t, format!("Heights drawn ×{}", view.factor));
    }
    let when = view.when();
    for mut t in &mut q.p4() {
        set(&mut t, when.clone());
    }
    for mut t in &mut q.p5() {
        set(&mut t, if view.playing { "Pause".into() } else { "Play".into() });
    }
    for mut t in &mut q.p6() {
        set(&mut t, if view.rivers { "Hide rivers today".into() } else { "Show rivers today".into() });
    }
    let region_words = view.region.as_ref().map(|r| {
        let mut s = match &r.area {
            Some(a) => {
                let (la, lo) = (a.lat.to_degrees(), a.lon.to_degrees());
                let mut s = format!("Region at {}", place(la, lo));
                let moved = (la - r.asked.0).abs() > 0.05 || (lo - r.asked.1).abs() > 0.05;
                if moved {
                    s.push_str(&format!("\nmoved from {} to have land and sea", place(r.asked.0, r.asked.1)));
                }
                s
            }
            None => "No playable region on this planet".into(),
        };
        for f in &r.facts {
            s.push('\n');
            s.push_str(f);
        }
        if r.area.is_some() && view.has_whole() {
            s.push('\n');
            s.push_str(&r.grounds.lock().ok().and_then(|g| g.clone()).unwrap_or_else(|| "reading its grounds\u{2026}".to_string()));
        }
        s
    });
    for mut t in &mut q.p7() {
        set(&mut t, region_words.clone().unwrap_or_default());
    }
    for mut n in &mut region {
        let d = if region_words.is_some() && view.at_today() { Display::Flex } else { Display::None };
        if n.display != d {
            n.display = d;
        }
    }
    let today = view.today().max(1.0);
    for mut n in &mut marker {
        n.left = Val::Percent(100.0 * view.time / today);
    }
    // a tick at every era's end, and a wider one for today as worn
    let at: Vec<usize> = view.film.as_ref().map_or(Vec::new(), |f| (0..=view.today() as usize).step_by(f.per_era.max(1)).collect());
    for (e, kids) in &ticks {
        if kids.map_or(0, |k| k.len()) == at.len() && *laid == at {
            continue;
        }
        laid.clone_from(&at);
        commands.entity(e).despawn_children();
        commands.entity(e).with_children(|c| {
            for &k in &at {
                let x = 100.0 * k as f32 / today;
                c.spawn((Node { position_type: PositionType::Absolute, left: Val::Percent(x), width: Val::Px(2.0), height: Val::Percent(100.0), ..default() }, BackgroundColor(MUTED.with_alpha(0.6))));
            }
        });
        let _ = &font;
    }
}

/// A place in degrees, as an atlas writes it.
pub fn place(la: f64, lo: f64) -> String {
    format!("{:.1}°{} {:.1}°{}", la.abs(), if la >= 0.0 { "N" } else { "S" }, lo.abs(), if lo >= 0.0 { "E" } else { "W" })
}

/// Refresh on entering the film even if the layer stays on Plates.
pub(crate) fn legend(mut commands: Commands, view: Option<ResMut<View>>, font: Res<UiFont>, rows: Query<Entity, With<LegendRows>>, mut title: Query<&mut Text, With<LegendTitle>>, mut last: Local<Option<(Layer, bool)>>) {
    let Some(mut view) = view else { return };
    let today = view.at_today();
    let shown = view.layer.shown(today);
    if !view.redo.legend && *last == Some((shown, today)) {
        return;
    }
    let entries: Vec<(Vec<[u8; 3]>, String)> = if today {
        let Some(g) = &view.globe else { return };
        layers::legend(g, shown).into_iter().map(|(c, w)| (vec![c], w)).collect()
    } else if view.film.is_some() {
        layers::film_legend(shown)
    } else {
        return;
    };
    view.redo.legend = false;
    *last = Some((shown, today));
    for mut t in &mut title {
        t.0 = if shown == view.layer { shown.name() } else { format!("{} · {} today", shown.name(), view.layer.name()) };
    }
    let f = &font.0;
    // more rows than the climates' ten (the crust's ages) go in two columns, so that the legend
    // stays under the region's card at 720 pixels high
    let per_column = if entries.len() > 10 { entries.len().div_ceil(2) } else { entries.len().max(1) };
    for e in &rows {
        commands.entity(e).despawn_children();
        commands.entity(e).with_children(|c| {
            c.spawn(Node { column_gap: Val::Px(16.0), ..default() }).with_children(|columns| {
                for chunk in entries.chunks(per_column) {
                    columns.spawn(Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(2.0), ..default() }).with_children(|column| {
                        for (colours, words) in chunk {
                            column.spawn(Node { column_gap: Val::Px(8.0), align_items: AlignItems::Center, ..default() }).with_children(|r| {
                                r.spawn(Node { column_gap: Val::Px(2.0), ..default() }).with_children(|swatches| {
                                    for colour in colours {
                                        swatches.spawn((Node { width: Val::Px(14.0), height: Val::Px(14.0), border_radius: BorderRadius::all(Val::Px(3.0)), ..default() }, BackgroundColor(Color::srgb_u8(colour[0], colour[1], colour[2]))));
                                    }
                                });
                                r.spawn(text(f, words, 14.0, INK));
                            });
                        }
                    });
                }
            });
        });
    }
}
