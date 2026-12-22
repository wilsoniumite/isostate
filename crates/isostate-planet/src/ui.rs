//! The planet's view's cards: its name and what it is doing, the layers, the
//! factor the heights are drawn by, the timeline of the plates' film, the
//! legend, and the region picked. In the game's colours (the viewer's
//! `ui.rs`), terms and numbers on the cards (her language pass of 26 November).

use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;
use bevy::ui::{FocusPolicy, RelativeCursorPosition};

use crate::layers::{self, Layer};
use crate::{Ask, Doing, OverUi, Part, View};

#[derive(Resource, Clone)]
pub struct UiFont(pub Handle<Font>);

pub const PAPER: Color = Color::srgba(0.99, 0.97, 0.92, 0.93);
pub const INK: Color = Color::srgb(0.20, 0.17, 0.14);
pub const MUTED: Color = Color::srgb(0.47, 0.42, 0.36);
pub const BTN: Color = Color::srgb(0.945, 0.905, 0.82);
pub const BTN_HOVER: Color = Color::srgb(0.915, 0.86, 0.75);
pub const BTN_ON: Color = Color::srgb(0.80, 0.70, 0.52);
/// A setting turned but not yet made, as the start page marks what has the focus.
pub const FOCUS: Color = Color::srgb(0.76, 0.40, 0.17);
/// A region's warning: a key ground it lacks.
pub const WARN: Color = Color::srgb(0.66, 0.18, 0.10);
/// The one button that begins a game (Start here, Play here), in the start page's ink for what is chosen.
pub const PRIMARY: Color = Color::srgb(0.13, 0.24, 0.45);
pub const PRIMARY_HOVER: Color = Color::srgb(0.18, 0.31, 0.56);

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
    /// The planet before or after this one by its number, or one drawn at random.
    Planet(i32),
    NewPlanet,
    /// The planet's number pressed, to type another (`typing`).
    Number,
    /// The making of the planet paused, or gone on with.
    Hold,
    /// The settings card opened or closed, in place of the layers.
    Settings,
    /// The planet made again with the settings as the card has them, or the settings put back.
    Make,
    Usual,
    /// The globe, or the planet drawn flat.
    Globe,
    Flat,
    /// The start chosen beside the region (`Ask::starts`).
    Start(usize),
}

/// A step along one of the settings' rows: its place in `SHOWN`, and the way.
#[derive(Component, Clone, Copy)]
pub(crate) struct KnobStep(usize, i32);
/// A setting's row, and its value's text.
#[derive(Component, Clone, Copy)]
pub(crate) struct KnobRow(usize);
#[derive(Component, Clone, Copy)]
pub(crate) struct KnobValue(usize);
/// The settings card, the layers' card it stands in place of, and the line that says what a setting does.
#[derive(Component)]
pub(crate) struct SettingsCard;
#[derive(Component)]
pub(crate) struct LayersCard;
#[derive(Component)]
pub(crate) struct KnobSays;

/// One of the globe's knobs as the settings card offers it: its key, the
/// values its steps go through (each inside the knob's range: a test says so),
/// and what it does, in words (docs/designs/words.md). The planet's other
/// knobs are said by name on the command line (`--knobs`, the game's `--island`).
pub struct Shown {
    pub key: &'static str,
    pub steps: &'static [f64],
    pub says: &'static str,
}

pub const SHOWN: [Shown; 9] = [
    Shown { key: "radius", steps: &[150.0, 200.0, 250.0, 300.0, 350.0, 450.0, 600.0, 800.0, 1000.0, 1500.0], says: "The planet's radius. On a smaller planet a region spans more latitude, and it needs more land." },
    Shown { key: "land", steps: &[0.1, 0.15, 0.2, 0.25, 0.3, 0.4, 0.5, 0.6, 0.75, 0.9], says: "The share of the planet covered by land. Small planets need more to fit a region." },
    Shown { key: "warmth", steps: &[-20.0, -15.0, -10.0, -6.0, -3.0, 0.0, 3.0, 6.0, 10.0, 15.0, 20.0], says: "How much warmer or colder the planet is than an Earth-like world." },
    Shown { key: "rain", steps: &[0.1, 0.25, 0.5, 0.75, 1.0, 1.25, 1.5, 2.0, 3.0, 4.0], says: "How much rain the air carries. Little makes deserts, much makes forest and wet tropics." },
    Shown { key: "uplift", steps: &[0.0, 0.25, 0.5, 0.75, 1.0, 1.5, 2.0, 3.0], says: "How fast young ranges rise. At zero they wear down; higher makes taller, steeper mountains." },
    Shown { key: "deep_time", steps: &[0.0, 0.25, 0.5, 0.75, 1.0, 1.25, 1.5, 2.0], says: "How long rivers wear the land each era. More wears mountains down and widens shallow seas." },
    Shown { key: "stiff_crust", steps: &[0.25, 0.5, 0.75, 1.0, 1.5, 2.0, 3.0], says: "How widely the ground rises as rivers wear it. Low keeps old ranges rugged." },
    Shown { key: "wander", steps: &[0.0, 0.25, 0.5, 1.0, 1.5, 2.0, 3.0, 4.0], says: "How rivers find their way downhill. Higher makes fewer rivers with more bends." },
    Shown { key: "coal", steps: &[0.0, 0.25, 0.5, 0.75, 1.0, 1.5, 2.0, 3.0], says: "How much coal the old swamps laid down. None leaves industry without coal." },
];

/// What the settings card says with no row under the pointer.
pub const SETTINGS_SAYS: &str = "Turn a setting, then Make planet. A new planet takes minutes and replaces one being made.";

/// The globe's knob of `SHOWN[k]`.
pub fn knob(k: usize) -> &'static isostate_globe::knobs::Knob {
    isostate_core::globeland::KNOBS.iter().find(|n| n.key == SHOWN[k].key).expect("a knob of the globe's")
}

/// A knob's value as the card shows it: "350 km", "30%", "+3 °C", "×1.5", "0.75".
pub fn knob_words(k: usize, v: f64) -> String {
    match knob(k).unit {
        "km" => format!("{} km", layers::thousands(v)),
        "share" => {
            let percent = format!("{:.2}", v * 100.0);
            format!("{}%", percent.trim_end_matches('0').trim_end_matches('.'))
        }
        "C" if v == 0.0 => "0 \u{00b0}C".to_string(),
        "C" => format!("{v:+} \u{00b0}C"),
        "times" => format!("\u{00d7}{v}"),
        _ => format!("{v}"),
    }
}

/// Knob `k` in `knobs`, or the planet's own value where it is not turned.
pub fn knob_value(knobs: &std::collections::BTreeMap<String, f64>, k: usize) -> f64 {
    knobs.get(SHOWN[k].key).copied().unwrap_or(knob(k).default)
}

/// Knob `k` one step along its steps from where it is (which may lie between two); at the
/// planet's own value it is no longer said.
pub fn step_knob(knobs: &mut std::collections::BTreeMap<String, f64>, k: usize, by: i32) {
    let (steps, v) = (SHOWN[k].steps, knob_value(knobs, k));
    let next = if by > 0 { steps.iter().copied().find(|&s| s > v + 1e-9) } else { steps.iter().rev().copied().find(|&s| s < v - 1e-9) };
    if let Some(s) = next {
        if s == knob(k).default {
            knobs.remove(SHOWN[k].key);
        } else {
            knobs.insert(SHOWN[k].key.to_string(), s);
        }
    }
}

/// The planet's number, in its box: this planet's, the one chosen while paused, or as far as one is typed.
#[derive(Component)]
pub(crate) struct Number;
/// The line under the planet's name that says what its number is waiting for.
#[derive(Component)]
pub(crate) struct NumberHint;
/// What Make planet says: the planet it makes.
#[derive(Component)]
pub(crate) struct MakeLabel;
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
pub(crate) struct LegendCard;
#[derive(Component)]
pub(crate) struct LegendTitle;
#[derive(Component)]
pub(crate) struct RegionCard;
#[derive(Component)]
pub(crate) struct RegionText;
/// The region's key grounds, under its facts: a warning where it lacks one.
#[derive(Component)]
pub(crate) struct GroundsText;
/// The card that says what is being made and how far it has gone, its words, its clock and its bar.
#[derive(Component)]
pub(crate) struct MakingCard;
#[derive(Component)]
pub(crate) struct MakingTitle;
#[derive(Component)]
pub(crate) struct MakingFigures;
#[derive(Component)]
pub(crate) struct MakingWords;
#[derive(Component)]
pub(crate) struct MakingBar;
#[derive(Component)]
pub(crate) struct MakingFill;
/// The card's buttons, there while the planet it speaks of can be paused, and Pause's own words.
#[derive(Component)]
pub(crate) struct MakingButtons;
#[derive(Component)]
pub(crate) struct HoldLabel;
/// The note beside Flat map that it was heard, until the first map is painted (`View::flat_coming`).
#[derive(Component)]
pub(crate) struct FlatNote;
/// What the region picked can make, under its key grounds (`CanMake`).
#[derive(Component)]
pub(crate) struct CanMakeText;
/// The keys' line at the foot, which says the globe's keys or the flat map's.
#[derive(Component)]
pub(crate) struct KeysText;

/// The keys' line for the globe, or for the flat map, with what Escape does.
pub fn keys_words(flat: bool, guest: bool) -> String {
    let escape = if guest { "Esc clear or back" } else { "Esc clear" };
    if flat {
        format!("Click today's map to pick a region · {escape}\n1–9 layers · R rivers · Tab hide/show · Globe at the top to turn the planet")
    } else {
        format!(
            "Drag or WASD to turn · Wheel or + − to zoom · Click today's planet to pick a region · {escape}\n\
             1–9 layers · [ ] heights drawn · R rivers · Space play/pause · Left/Right era · Home start · End today · Tab hide/show"
        )
    }
}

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
#[allow(clippy::too_many_arguments)]
pub(crate) fn spawn(commands: &mut Commands, f: &Handle<Font>, cam: Entity, guest: bool, watch: bool, starts: &[String], flat_image: Handle<Image>) {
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
    // the flat map, under every card, hidden while the globe is shown (flat.rs)
    commands
        .spawn((
            Node { position_type: PositionType::Absolute, left: Val::Px(0.0), right: Val::Px(0.0), top: Val::Px(0.0), bottom: Val::Px(0.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, display: Display::None, ..default() },
            BackgroundColor(crate::SPACE),
            GlobalZIndex(-1),
            crate::flat::FlatFrame,
            Part,
            on.clone(),
        ))
        .with_children(|c| {
            c.spawn((ImageNode::new(flat_image), Node { width: Val::Percent(100.0), max_height: Val::Percent(100.0), aspect_ratio: Some(2.0), ..default() }, Interaction::default(), RelativeCursorPosition::default(), crate::flat::FlatMap, Part));
        });
    // the planet's name and what is being done; a guest's Back beside the name; the planet's
    // number stepped, or drawn; the settings. (As wide as leaves Globe / Flat map clear in the
    // narrowest window: beside a long number the last buttons go on a line of their own.)
    commands.spawn((card(Node { width: Val::Px(if guest { 525.0 } else { 465.0 }), ..at(Some(16.0), Some(16.0), None, None) }), on.clone())).with_children(|c| {
        c.spawn(Node { column_gap: Val::Px(10.0), row_gap: Val::Px(4.0), flex_wrap: FlexWrap::Wrap, align_items: AlignItems::Center, ..default() }).with_children(|r| {
            if guest {
                r.spawn((button(Node::default()), Act::Back)).with_children(|b| {
                    b.spawn(text(f, "Back", 16.0, INK));
                });
            }
            r.spawn((button(Node::default()), Act::Planet(-1))).with_children(|b| {
                b.spawn(text(f, "\u{2212}", 16.0, INK));
            });
            r.spawn(text(f, "Planet", 26.0, INK));
            // (its number in a box of its own, which a press lets one type in)
            r.spawn((button(Node { min_width: Val::Px(62.0), border: UiRect::all(Val::Px(2.0)), padding: UiRect::axes(Val::Px(7.0), Val::Px(1.0)), ..default() }), BorderColor::all(BTN_ON), Act::Number)).with_children(|b| {
                b.spawn((text(f, "", 24.0, INK), TextLayout::default().with_no_wrap(), Number));
            });
            r.spawn((button(Node::default()), Act::Planet(1))).with_children(|b| {
                b.spawn(text(f, "+", 16.0, INK));
            });
            r.spawn((button(Node::default()), Act::NewPlanet)).with_children(|b| {
                b.spawn(text(f, "New planet", 15.0, INK));
            });
            r.spawn((button(Node::default()), Act::Settings)).with_children(|b| {
                b.spawn(text(f, "Settings", 15.0, INK));
            });
        });
        c.spawn((text(f, "", 15.0, FOCUS), Node { display: Display::None, ..default() }, NumberHint));
        c.spawn((text(f, "", 15.0, MUTED), Status));
        c.spawn((text(f, "", 15.0, INK), About));
    });
    // the globe or the planet flat
    commands.spawn((Node { position_type: PositionType::Absolute, top: Val::Px(16.0), left: Val::Px(0.0), right: Val::Px(0.0), justify_content: JustifyContent::Center, ..default() }, Part, on.clone())).with_children(|c| {
        c.spawn(card(Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, padding: UiRect::all(Val::Px(5.0)), ..default() })).with_children(|c| {
            c.spawn(Node { column_gap: Val::Px(4.0), ..default() }).with_children(|r| {
                for (label, act) in [("Globe", Act::Globe), ("Flat map", Act::Flat)] {
                    r.spawn((button(Node::default()), act)).with_children(|b| {
                        b.spawn(text(f, label, 16.0, INK));
                    });
                }
            });
            c.spawn((text(f, "Drawing the flat map\u{2026}", 15.0, FOCUS), Node { display: Display::None, ..default() }, FlatNote));
        });
    });
    // what is being made and how far it has gone, until the planet is done (Stella, 21 December
    // 2026: "put up a fat loading bar in the middle"), with its Pause and Make planet (Lexi 214:
    // "it'd be nice if you could easily pause it and choose your settings before starting it
    // again"). At the top, in the room between Globe / Flat map and the heights' card, so that it
    // stands clear of the planet (Lexi 215: "Move the pause to the empty spot at the top"): from
    // the middle, past half the first, to the second's edge, which in the narrowest window the
    // game takes, 1,280, is 285 wide. The settings are opened beside the planet's name.
    commands.spawn((Node { position_type: PositionType::Absolute, top: Val::Px(16.0), left: Val::Percent(50.0), right: Val::Px(248.0), padding: UiRect::left(Val::Px(107.0)), ..default() }, Part, on.clone())).with_children(|c| {
        c.spawn((card(Node { display: Display::None, flex_direction: FlexDirection::Column, row_gap: Val::Px(6.0), width: Val::Percent(100.0), min_width: Val::Px(280.0), max_width: Val::Px(500.0), border: UiRect::all(Val::Px(3.0)), padding: UiRect::axes(Val::Px(14.0), Val::Px(9.0)), ..default() }), BorderColor::all(PRIMARY), MakingCard)).with_children(|r| {
            r.spawn(Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Baseline, column_gap: Val::Px(12.0), ..default() }).with_children(|h| {
                h.spawn((text(f, "", 21.0, PRIMARY), TextLayout::default().with_no_wrap(), MakingTitle));
                h.spawn((text(f, "", 15.0, INK), TextLayout::default().with_no_wrap(), MakingFigures));
            });
            r.spawn((Node { width: Val::Percent(100.0), height: Val::Px(20.0), border_radius: BorderRadius::all(Val::Px(10.0)), overflow: Overflow::clip(), ..default() }, BackgroundColor(BTN), MakingBar)).with_children(|bar| {
                bar.spawn((Node { width: Val::Percent(0.0), height: Val::Percent(100.0), border_radius: BorderRadius::all(Val::Px(10.0)), ..default() }, BackgroundColor(PRIMARY), MakingFill));
            });
            r.spawn((text(f, "", 15.0, MUTED), MakingWords));
            r.spawn((Node { column_gap: Val::Px(8.0), row_gap: Val::Px(6.0), flex_wrap: FlexWrap::Wrap, ..default() }, MakingButtons)).with_children(|b| {
                b.spawn((button(Node { width: Val::Px(84.0), ..default() }), Act::Hold)).with_children(|b| {
                    b.spawn((text(f, "Pause", 16.0, INK), HoldLabel));
                });
                b.spawn((button(Node::default()), Act::Make)).with_children(|b| {
                    b.spawn((text(f, "Make planet", 16.0, INK), MakeLabel));
                });
            });
        });
    });
    // the settings, in the layers' place while open
    commands.spawn((card(Node { display: Display::None, width: Val::Px(330.0), ..at(Some(150.0), Some(16.0), None, None) }), SettingsCard, on.clone())).with_children(|c| {
        c.spawn(text(f, "Settings", 17.0, INK));
        for k in 0..SHOWN.len() {
            c.spawn((Node { column_gap: Val::Px(6.0), align_items: AlignItems::Center, ..default() }, Interaction::default(), KnobRow(k))).with_children(|r| {
                r.spawn((text(f, knob(k).name, 15.0, MUTED), Node { width: Val::Px(140.0), ..default() }));
                r.spawn((button(Node::default()), KnobStep(k, -1))).with_children(|b| {
                    b.spawn(text(f, "\u{2212}", 15.0, INK));
                });
                r.spawn((text(f, "", 15.0, INK), Node { width: Val::Px(72.0), justify_content: JustifyContent::Center, ..default() }, KnobValue(k)));
                r.spawn((button(Node::default()), KnobStep(k, 1))).with_children(|b| {
                    b.spawn(text(f, "+", 15.0, INK));
                });
            });
        }
        c.spawn((text(f, SETTINGS_SAYS, 14.0, MUTED), Node { max_width: Val::Px(300.0), min_height: Val::Px(36.0), margin: UiRect::vertical(Val::Px(4.0)), ..default() }, KnobSays));
        c.spawn(Node { column_gap: Val::Px(8.0), ..default() }).with_children(|r| {
            r.spawn((button(Node::default()), Act::Make)).with_children(|b| {
                b.spawn((text(f, "Make planet", 16.0, INK), MakeLabel));
            });
            r.spawn((button(Node::default()), Act::Usual)).with_children(|b| {
                b.spawn(text(f, "Usual", 16.0, INK));
            });
        });
    });
    // the layers
    commands.spawn((card(at(Some(150.0), Some(16.0), None, None)), LayersCard, on.clone())).with_children(|c| {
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
        c.spawn((text(f, "", 15.0, INK), GroundsText, Node { margin: UiRect::top(Val::Px(4.0)), ..default() }));
        c.spawn((text(f, "", 15.0, INK), CanMakeText, Node { margin: UiRect::top(Val::Px(4.0)), display: Display::None, ..default() }));
        // the host's starts, one chosen (a guest's: Half settled, Settled, Landfall)
        if !starts.is_empty() {
            c.spawn(Node { column_gap: Val::Px(6.0), margin: UiRect::top(Val::Px(8.0)), flex_wrap: FlexWrap::Wrap, ..default() }).with_children(|r| {
                for (i, name) in starts.iter().enumerate() {
                    r.spawn((button(Node::default()), Act::Start(i))).with_children(|b| {
                        b.spawn(text(f, name, 15.0, INK));
                    });
                }
            });
        }
        c.spawn(Node { column_gap: Val::Px(8.0), margin: UiRect::top(Val::Px(6.0)), ..default() }).with_children(|r| {
            // (a guest's host begins the game there: the region goes back to it)
            r.spawn((button(Node { padding: UiRect::axes(Val::Px(16.0), Val::Px(6.0)), ..default() }), Act::PlayHere)).with_children(|b| {
                b.spawn(text(f, if guest { "Start here" } else { "Play here" }, 17.0, Color::WHITE));
            });
            r.spawn((button(Node::default()), Act::LetGo)).with_children(|b| {
                b.spawn(text(f, "Clear", 16.0, INK));
            });
        });
    });
    // the legend, once there is something for it to be read by
    commands.spawn((card(Node { min_width: Val::Px(220.0), display: Display::None, ..at(None, None, Some(16.0), Some(96.0)) }), LegendCard, on.clone())).with_children(|c| {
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
        c.spawn((text(f, &keys_words(false, guest), 14.0, Color::WHITE), KeysText));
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
    steps: Query<(&Interaction, &KnobStep), Changed<Interaction>>,
    mut actions: Query<(&Act, &mut Node)>,
    mut colours: Query<(&Interaction, &mut BackgroundColor, Option<&LayerButton>, Option<&Act>), With<Btn>>,
) {
    let Some(mut view) = view else { return };
    for (i, s) in &steps {
        if *i == Interaction::Pressed {
            step_knob(&mut view.knobs, s.0, s.1);
        }
    }
    for (i, l) in &layers_q {
        if *i == Interaction::Pressed {
            crate::set_layer(&mut view, l.0);
        }
    }
    for (i, a) in &acts {
        if *i != Interaction::Pressed {
            continue;
        }
        // (a press on anything else puts in the number being typed, as on the start page; one that
        // names a planet of its own goes over it)
        if *a != Act::Number && view.typing.is_some() {
            put_in(&mut view, &ask);
        }
        match a {
            Act::Number => {
                if view.typing.is_none() {
                    view.typing = Some(String::new());
                }
            }
            Act::Hold => {
                let on = !view.paused;
                crate::pause(&mut view, on);
            }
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
                Some(at) if ask.guest && view.at_today() => crate::leave_with(&mut view, Some(at), true),
                Some(_) if view.at_today() => crate::play_here(&ask, &mut view),
                _ => {}
            },
            Act::Back => crate::leave_with(&mut view, None, false),
            Act::Planet(by) => {
                let seed = crate::chosen(&view, &ask).saturating_add_signed(*by as i64);
                crate::choose_planet(&mut view, &ask, seed);
            }
            Act::NewPlanet => {
                let seed = crate::another_planet(crate::chosen(&view, &ask));
                crate::choose_planet(&mut view, &ask, seed);
            }
            Act::Settings => view.settings_open = !view.settings_open,
            Act::Make => crate::make_chosen(&mut view, &ask),
            Act::Usual => view.knobs.clear(),
            Act::Globe => crate::show_flat(&mut view, false),
            Act::Flat => crate::show_flat(&mut view, true),
            Act::Start(i) => view.start = *i,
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
    let pending = crate::something_chosen(&view, &ask);
    for (act, mut node) in &mut actions {
        let shown = match act {
            Act::PlayHere => Some(view.at_today() && crate::picked_at(&view).is_some()),
            // (Make planet only while the number or the settings differ from the planet's)
            Act::Make => Some(pending),
            _ => None,
        };
        if let Some(shown) = shown {
            let display = if shown { Display::Flex } else { Display::None };
            if node.display != display {
                node.display = display;
            }
        }
    }
    let layer = view.layer.shown(view.film.is_none() || view.at_today());
    for (i, mut bg, l, act) in &mut colours {
        if matches!(act, Some(Act::PlayHere)) {
            bg.0 = if *i == Interaction::None { PRIMARY } else { PRIMARY_HOVER };
            continue;
        }
        let on = l.is_some_and(|l| l.0 == layer)
            || match act {
                Some(Act::Start(k)) => *k == view.start,
                Some(Act::Globe) => !view.flat,
                Some(Act::Flat) => view.flat,
                Some(Act::Settings) => view.settings_open,
                Some(Act::Number) => view.typing.is_some(),
                Some(Act::Hold) => view.paused,
                Some(Act::Make) => true,
                _ => false,
            };
        bg.0 = match i {
            Interaction::Pressed => BTN_ON,
            Interaction::Hovered => BTN_HOVER,
            Interaction::None if on => BTN_ON,
            Interaction::None => BTN,
        };
    }
}

/// The number being typed put in, if any: that planet chosen (`choose_planet`).
pub(crate) fn put_in(view: &mut View, ask: &Ask) {
    if let Some(n) = view.typing.take().and_then(|t| t.parse::<u64>().ok()) {
        crate::choose_planet(view, ask, n);
    }
}

/// The planet's number typed, once it was pressed, whether a planet is shown, being made or
/// paused: figures and Backspace, Enter or Tab to put it in, Escape to let it go, as the start
/// page's numbers are (Lexi 214: "You can't type in a new planet number when creating a planet").
pub(crate) fn typing(ask: Res<Ask>, view: Option<ResMut<View>>, mut keys: MessageReader<KeyboardInput>) {
    let Some(mut view) = view.filter(|v| v.typing.is_some()) else {
        keys.clear();
        return;
    };
    for k in keys.read() {
        if k.state != ButtonState::Pressed {
            continue;
        }
        let Some(typed) = view.typing.as_mut() else { break };
        match &k.logical_key {
            // (ten figures hold the greatest number a planet has)
            Key::Character(c) => typed.extend(c.chars().filter(|ch| ch.is_ascii_digit()).take(10usize.saturating_sub(typed.len()))),
            Key::Backspace => {
                typed.pop();
            }
            Key::Enter | Key::Tab => put_in(&mut view, &ask),
            Key::Escape => view.typing = None,
            _ => {}
        }
    }
}

/// The planet's number in its box, the line under it while one is typed or chosen, and the
/// planet Make planet makes.
#[allow(clippy::type_complexity)]
pub(crate) fn number(
    view: Option<Res<View>>,
    ask: Res<Ask>,
    acts: Query<(&Interaction, &Act)>,
    mut number: Query<(&mut Text, &mut TextColor), (With<Number>, Without<NumberHint>, Without<MakeLabel>)>,
    mut hint: Query<(&mut Text, &mut Node), (With<NumberHint>, Without<Number>, Without<MakeLabel>)>,
    mut make: Query<&mut Text, (With<MakeLabel>, Without<Number>, Without<NumberHint>)>,
) {
    let Some(view) = view else { return };
    let chosen = crate::chosen(&view, &ask);
    let over = acts.iter().any(|(i, a)| *a == Act::Number && *i != Interaction::None);
    let words = match (&view.typing, view.number) {
        (Some(_), _) => "Enter to choose, Esc to cancel".to_string(),
        (None, Some(n)) => format!("Planet {n} chosen. Make planet begins it"),
        (None, None) if over => "Click to type a number".into(),
        _ => String::new(),
    };
    let (shows, ink) = match &view.typing {
        Some(t) => (format!("{t}|"), FOCUS),
        None => (chosen.to_string(), if view.number.is_some() { FOCUS } else { INK }),
    };
    for (mut t, mut c) in &mut number {
        if t.0 != shows {
            t.0.clone_from(&shows);
        }
        if c.0 != ink {
            c.0 = ink;
        }
    }
    let d = if words.is_empty() { Display::None } else { Display::Flex };
    for (mut t, mut n) in &mut hint {
        if t.0 != words {
            t.0.clone_from(&words);
        }
        if n.display != d {
            n.display = d;
        }
    }
    let label = format!("Make planet {chosen}");
    for mut t in &mut make {
        if t.0 != label {
            t.0.clone_from(&label);
        }
    }
}

/// Every card out of sight while the view is `hidden`, and back after: each of the view's own
/// roots but the flat map's, which is the planet. What is out of sight takes no pointer either
/// (bevy's `ui_focus_system` passes by what is not shown), so a drag, the wheel or a click there
/// is the planet's.
#[allow(clippy::type_complexity)]
pub(crate) fn out_of_sight(view: Option<Res<View>>, mut cards: Query<&mut Visibility, (With<Part>, With<Node>, Without<ChildOf>, Without<crate::flat::FlatFrame>)>) {
    let Some(view) = view else { return };
    let v = if view.hidden { Visibility::Hidden } else { Visibility::Inherited };
    for mut c in &mut cards {
        c.set_if_neq(v);
    }
}

/// A node of the making's card shown or not.
fn show(q: &mut Query<&mut Node, impl bevy::ecs::query::QueryFilter>, shown: bool) {
    let d = if shown { Display::Flex } else { Display::None };
    for mut n in q {
        if n.display != d {
            n.display = d;
        }
    }
}

/// The making's card (`View::making`): shown until what is being made is done, in blue while a
/// planet is made and in orange while that is paused. Its bar breathes for as long as anything is
/// being worked on, so that a step that takes its time is not taken for one that hangs.
#[allow(clippy::type_complexity)]
pub(crate) fn making(
    time: Res<Time>,
    ask: Res<Ask>,
    view: Option<Res<View>>,
    mut nodes: ParamSet<(Query<&mut Node, With<MakingCard>>, Query<&mut Node, With<MakingBar>>, Query<&mut Node, With<MakingButtons>>, Query<(&mut Node, &mut BackgroundColor), With<MakingFill>>, Query<&mut Node, With<FlatNote>>)>,
    mut edge: Query<&mut BorderColor, With<MakingCard>>,
    mut texts: ParamSet<(Query<(&mut Text, &mut TextColor), With<MakingTitle>>, Query<&mut Text, With<MakingFigures>>, Query<&mut Text, With<MakingWords>>, Query<&mut Text, With<HoldLabel>>)>,
) {
    let Some(view) = view else { return };
    show(&mut nodes.p4(), view.flat_coming);
    show(&mut nodes.p0(), view.making.is_some());
    let Some(m) = &view.making else { return };
    show(&mut nodes.p1(), m.doing != Doing::Opening);
    show(&mut nodes.p2(), matches!(m.doing, Doing::Creating | Doing::Paused));
    let ink = if m.doing == Doing::Paused { FOCUS } else { PRIMARY };
    let breath = if m.doing == Doing::Paused { 0.0 } else { 0.5 - 0.5 * (time.elapsed_secs() * 3.0).cos() };
    for (mut n, mut c) in &mut nodes.p3() {
        let w = Val::Percent(100.0 * m.share);
        if n.width != w {
            n.width = w;
        }
        c.0 = ink.mix(&Color::WHITE, 0.35 * breath);
    }
    for mut b in &mut edge {
        b.set_if_neq(BorderColor::all(ink));
    }
    let put = |t: &mut Text, s: &str| {
        if t.0 != s {
            t.0 = s.to_string();
        }
    };
    for (mut t, mut c) in &mut texts.p0() {
        put(&mut t, &m.heading(ask.seed));
        if c.0 != ink {
            c.0 = ink;
        }
    }
    for mut t in &mut texts.p1() {
        put(&mut t, &m.figures());
    }
    for mut t in &mut texts.p2() {
        put(&mut t, &m.words);
    }
    for mut t in &mut texts.p3() {
        put(&mut t, if view.paused { "Resume" } else { "Pause" });
    }
}

/// The settings card in the layers' place while it is open, each setting's value as the card has
/// it (a turned one in ink, as the planet has it muted), and what the setting under the pointer does.
#[allow(clippy::type_complexity)]
pub(crate) fn settings(
    view: Option<Res<View>>,
    ask: Res<Ask>,
    mut cards: Query<(&mut Node, Has<SettingsCard>), Or<(With<SettingsCard>, With<LayersCard>)>>,
    mut values: Query<(&KnobValue, &mut Text, &mut TextColor), Without<KnobSays>>,
    rows: Query<(&Interaction, &KnobRow)>,
    mut says: Query<&mut Text, (With<KnobSays>, Without<KnobValue>)>,
) {
    let Some(view) = view else { return };
    for (mut n, is_settings) in &mut cards {
        let d = if is_settings == view.settings_open { Display::Flex } else { Display::None };
        if n.display != d {
            n.display = d;
        }
    }
    if !view.settings_open {
        return;
    }
    for (k, mut t, mut c) in &mut values {
        let v = knob_value(&view.knobs, k.0);
        let w = knob_words(k.0, v);
        if t.0 != w {
            t.0 = w;
        }
        let made = knob_value(&ask.globe.knobs, k.0);
        let ink = if v != made { crate::ui::FOCUS } else { INK };
        if c.0 != ink {
            c.0 = ink;
        }
    }
    let hovered = rows.iter().find(|(i, _)| **i != Interaction::None).map(|(_, r)| r.0);
    let line = hovered.map_or(SETTINGS_SAYS, |k| SHOWN[k].says);
    for mut t in &mut says {
        if t.0 != line {
            t.0 = line.to_string();
        }
    }
}

/// The region's key grounds under its facts, in the warning's red where it lacks one and in orange
/// where it holds little of one; and the keys' line for the globe or the flat map.
#[allow(clippy::type_complexity)]
pub(crate) fn grounds_and_keys(view: Option<Res<View>>, ask: Res<Ask>, mut grounds: Query<(&mut Text, &mut TextColor, &mut Node), (With<GroundsText>, Without<KeysText>)>, mut keys: Query<&mut Text, (With<KeysText>, Without<GroundsText>)>) {
    let Some(view) = view else { return };
    let line = view.region.as_ref().and_then(|r| r.grounds.clone());
    let ink = match line.as_deref() {
        Some(l) if l.starts_with("lacks") => WARN,
        Some(l) if l.starts_with("little") => FOCUS,
        _ => INK,
    };
    for (mut t, mut c, mut n) in &mut grounds {
        let words = line.clone().unwrap_or_default();
        if t.0 != words {
            t.0 = words;
        }
        if c.0 != ink {
            c.0 = ink;
        }
        let d = if line.is_some() { Display::Flex } else { Display::None };
        if n.display != d {
            n.display = d;
        }
    }
    let words = keys_words(view.flat, ask.guest);
    for mut t in &mut keys {
        if t.0 != words {
            t.0 = words.clone();
        }
    }
}

/// What the region picked can make, by its ground (the core's `can_make`): the
/// count of the game's goods and the grounds it lacks. The globe keeps only six
/// key grounds a point, too few for the count (planet 7 lacks gas, sulphur and
/// tin, none of them among the six), so it is read from the region's land where
/// that is made already: the planet's own region, carried or kept, and one a
/// game was begun on before. A region not yet made says nothing here; the new
/// game's card says it once Start here has made it. Read on a thread, in a few
/// seconds, and the card fills in.
#[derive(Resource, Default)]
pub struct CanMake {
    /// the planet, its knobs and the region read, and its line once read
    on: Option<(u64, String, Option<(f64, f64)>)>,
    line: Option<String>,
    rx: Option<std::sync::Mutex<std::sync::mpsc::Receiver<((u64, String, Option<(f64, f64)>), Option<String>)>>>,
}

impl CanMake {
    /// Whether a reading is on its thread (a picture waits for it).
    pub fn pending(&self) -> bool {
        self.rx.is_some()
    }
}

/// The card's line for what a region can make: the count, then the grounds it lacks, four at most.
pub fn can_make_line(s: &isostate_core::can_make::Said) -> String {
    let names: Vec<&str> = s.lacks.iter().take(4).map(|(w, _)| w.as_str()).collect();
    let more = if s.lacks.len() > names.len() { " and more" } else { "" };
    if names.is_empty() { format!("can make all {} of the game's goods", s.of) } else { format!("can make {} of {} goods: no {}{more}", s.can, s.of, names.join(", ")) }
}

/// Read what the region picked can make where its land is made, and say it on the card.
#[allow(clippy::type_complexity)]
pub(crate) fn can_make(view: Option<Res<View>>, ask: Res<Ask>, mut cm: ResMut<CanMake>, mut q: Query<(&mut Text, &mut Node), With<CanMakeText>>) {
    let Some(view) = view else { return };
    // the region picked, at the place the game is told; none for the planet's own (its home)
    let home = view.globe.as_ref().and_then(|g| g.home).map(|(la, lo)| (crate::round_to(la, 3), crate::round_to(lo, 3)));
    let on = crate::picked_at(&view).map(|at| (ask.seed, format!("{:?}", ask.globe.knobs), if Some(at) == home { None } else { Some(at) }));
    if on != cm.on {
        cm.on = on.clone();
        cm.line = None;
        cm.rx = None;
        if let Some(asked) = on {
            let mut g = ask.globe.clone();
            (g.lat, g.lon) = (asked.2.map(|a| a.0), asked.2.map(|a| a.1));
            let (tx, rx) = std::sync::mpsc::channel();
            let seed = ask.seed;
            std::thread::Builder::new()
                .name("can make".into())
                .spawn(move || {
                    let line = isostate_core::can_make::of_kept_globe(seed, &g).ok().flatten().map(|s| can_make_line(&s));
                    let _ = tx.send((asked, line));
                })
                .ok();
            cm.rx = Some(std::sync::Mutex::new(rx));
        }
    }
    let got = cm.rx.as_ref().and_then(|rx| rx.lock().ok()?.try_recv().ok());
    if let Some((asked, line)) = got {
        cm.rx = None;
        if Some(&asked) == cm.on.as_ref() {
            cm.line = line;
        }
    }
    for (mut t, mut n) in &mut q {
        let words = cm.line.clone().unwrap_or_default();
        if t.0 != words {
            t.0 = words;
        }
        let d = if cm.line.is_some() { Display::Flex } else { Display::None };
        if n.display != d {
            n.display = d;
        }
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
    view: Option<Res<View>>,
    font: Res<UiFont>,
    mut q: ParamSet<(
        Query<(&mut Text, &mut Node), (With<Status>, Without<TimeMarker>, Without<RegionCard>)>,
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
    // (while the making's card says it, large, it is not said here too)
    let on_the_card = view.making.as_ref().is_some_and(|m| m.doing != Doing::Region);
    for (mut t, mut n) in &mut q.p0() {
        set(&mut t, view.said.clone());
        let d = if on_the_card { Display::None } else { Display::Flex };
        if n.display != d {
            n.display = d;
        }
    }
    let about = view.globe.as_ref().map(|g| format!("Radius {} km · {:.0}% land · {} eras × {} Myr", layers::thousands(g.radius_km), 100.0 * g.land_share(), g.eras, layers::thousands(g.era_myr))).unwrap_or_default();
    for mut t in &mut q.p1() {
        set(&mut t, about.clone());
    }
    for mut t in &mut q.p2() {
        set(&mut t, format!("Heights drawn ×{}", view.factor));
    }
    let when = view.when();
    for mut t in &mut q.p3() {
        set(&mut t, when.clone());
    }
    // (a planet being made is paused by it, from before its first picture on)
    let runs = if view.being_made() { !view.paused && (view.playing || view.film.is_none()) } else { view.playing && view.wear_shown().is_none() };
    for mut t in &mut q.p4() {
        set(&mut t, if runs { "Pause".into() } else { "Play".into() });
    }
    for mut t in &mut q.p5() {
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
        s
    });
    for mut t in &mut q.p6() {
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
pub(crate) fn legend(mut commands: Commands, view: Option<ResMut<View>>, font: Res<UiFont>, rows: Query<Entity, With<LegendRows>>, mut title: Query<&mut Text, With<LegendTitle>>, mut card: Query<&mut Node, With<LegendCard>>, mut last: Local<Option<(Layer, bool)>>) {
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
    show(&mut card, true);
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Each setting's steps lie inside its knob's range, rise, and step to the planet's own value
    /// and away from it again; the planet's own value is never said.
    #[test]
    fn the_settings_steps_keep_inside_their_knobs() {
        for (k, sh) in SHOWN.iter().enumerate() {
            let n = knob(k);
            assert!(sh.steps.windows(2).all(|w| w[0] < w[1]), "{}'s steps do not rise", sh.key);
            assert!(sh.steps.iter().all(|v| (n.low..=n.high).contains(v)), "{}'s steps leave its range", sh.key);
            assert!(sh.steps.contains(&n.default), "{}'s steps miss the planet's own value", sh.key);
            let mut knobs = std::collections::BTreeMap::new();
            step_knob(&mut knobs, k, 1);
            assert!(knobs.get(sh.key).is_some_and(|&v| v > n.default) || n.default == *sh.steps.last().unwrap());
            step_knob(&mut knobs, k, -1);
            assert!(knobs.is_empty(), "{} stepped back to the planet's own value is still said", sh.key);
            assert!(!knob_words(k, n.default).is_empty());
        }
    }
}
