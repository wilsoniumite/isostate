//! The game interface: a top bar with the island's card, the date and the
//! speed; a tabbed side panel (in a game hand, rules, markets, news and towns;
//! in a recorded history markets, news and towns); and a timeline along the
//! bottom with the year's news marked on it. In a game the hand's ink is the
//! accent (docs/designs/sandbox.md at v0.6.0, 4.1).
//!
//! Everything is drawn in the same paper-and-ink style as the labels: warm
//! cards with rounded corners and soft shadows, Fredoka for type.

// Bevy 0.20 deprecates Interaction (and hides the old Button) in favour of ui_widgets and picking.
// Interaction plus FocusPolicy::Block is all a button needs; moving over is a job for a later upgrade.
#![allow(deprecated)]

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::input::mouse::{AccumulatedMouseScroll, MouseScrollUnit};
use bevy::prelude::*;
use bevy::ui::{FocusPolicy, RelativeCursorPosition, ScrollPosition};

use crate::clock;
use crate::replay::{self, Replay};
use crate::{Data, Timeline, UiFont};

pub const PAPER: Color = Color::srgba(0.99, 0.97, 0.92, 0.95);
pub const PAPER_2: Color = Color::srgb(0.965, 0.935, 0.87);
pub const INK: Color = Color::srgb(0.20, 0.17, 0.14);
pub const MUTED: Color = Color::srgb(0.47, 0.42, 0.36);
pub const RULE: Color = Color::srgb(0.89, 0.85, 0.77);
pub const BTN: Color = Color::srgb(0.945, 0.905, 0.82);
pub const BTN_HOVER: Color = Color::srgb(0.915, 0.86, 0.75);
pub const BTN_DOWN: Color = Color::srgb(0.86, 0.79, 0.65);
pub const GOOD: Color = Color::srgb(0.27, 0.52, 0.30);

/// The help card's lines (H): a sandbox's tools and Run on, renaming in a live game, and its foot.
/// Escape puts a tool down and closes the inspection and the cards; the panels close by their
/// number, and with nothing open Escape opens this card (`esc_card`).
pub const HELP_SANDBOX: &str = "Edits stand on the page of what they change. The whole region's are on the Edit page. The ground's brush is on the Deposits view.";
pub const HELP_RUN_ON: &str = "Run on plays 1, 10 or 25 years and stops in January. Taking back an edit also undoes the time since it.";
pub const HELP_RENAME: &str = "Click a town's name to rename it.";
pub const HELP_FOOT: &str = "H opens or closes this card. Esc puts the brush down, or closes a card or the inspection. A panel closes with its number. With nothing open, Esc opens help.";
/// The foot of a recorded history, which has no tools.
pub const HELP_FOOT_NO_TOOLS: &str = "H opens or closes this card. Esc closes a card or the inspection. A panel closes with its number. With nothing open, Esc opens help.";

/// prices: warm for dearer than 1750, cool for cheaper; neither is good or bad
pub const DEARER: Color = Color::srgb(0.80, 0.47, 0.22);
pub const CHEAPER: Color = Color::srgb(0.24, 0.47, 0.66);

/// The side panel's pages. The rail (`Rail`) chooses among them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tab {
    /// the goods, the region and its work: three of the rail's buttons, by `UiState::markets`
    Markets,
    News,
    /// a sandbox's: everything done by hand (hand_tab.rs), on the rail as Edit
    Hand,
    /// a sandbox's: the island's rules (rulebook.rs)
    Rules,
    /// a sandbox's: the laws, who put each in force, and who would pay and get under the others (laws_tab.rs)
    Laws,
    /// every town standing, biggest first: a click opens its page, whose Go there takes the view there (Lexi 14)
    Towns,
    /// a sandbox's: the region's ideas as a timeline, in the wide place (ideas_plate.rs)
    Ideas,
}

impl Tab {
    /// For the command line: "markets", "news", ... or anything else for no panel.
    pub fn parse(s: &str) -> Option<Tab> {
        match s.to_ascii_lowercase().as_str() {
            "markets" | "goods" => Some(Tab::Markets),
            "news" => Some(Tab::News),
            "hand" | "edit" => Some(Tab::Hand),
            "rules" => Some(Tab::Rules),
            "laws" => Some(Tab::Laws),
            "towns" => Some(Tab::Towns),
            "ideas" => Some(Tab::Ideas),
            _ => None,
        }
    }

    /// The page's name at its head.
    pub fn label(self, half: MarketsShow) -> &'static str {
        Rail::of(self, half).word()
    }
}

/// Writes `v` into a field of a component only where it differs. A write marks the component
/// changed even when it puts back what was there, and what follows a change is done again: the
/// layout of the whole interface for a node, the shaping of a text for its font, the upload of its
/// colours for the drawing. Done every frame for nothing, that was a part of every frame.
pub fn put<T, V: PartialEq>(c: &mut Mut<T>, field: impl FnOnce(&mut T) -> &mut V, v: V) {
    let slot = field(c.bypass_change_detection());
    if *slot != v {
        *slot = v;
        c.set_changed();
    }
}

/// The accent of the interface: the hand's ink in a game, a warm brown in a
/// recorded history.
pub fn accent(sandbox: bool) -> Color {
    if sandbox {
        crate::sandbox::HAND_INK
    } else {
        Color::srgb(0.55, 0.42, 0.30)
    }
}

/// A rounded chip button (its marker may bring its tooltip with it).
pub fn chip_button<B: Bundle>(p: &mut ChildSpawnerCommands, f: &Handle<Font>, label: &str, on: bool, accent: Color, marker: B) {
    let mut e = p.spawn((
        Node { padding: UiRect::axes(Val::Px(9.0), Val::Px(3.0)), border_radius: BorderRadius::all(Val::Px(10.0)), ..default() },
        BackgroundColor(if on { accent } else { BTN }),
        Interaction::default(),
        FocusPolicy::Block,
        marker,
    ));
    if !on {
        e.insert(Hoverable);
    }
    e.with_children(|c| {
        c.spawn(text(f, label, 12.5, if on { Color::WHITE } else { INK }));
    });
}

/// Small numbers in words, for the start of a sentence; larger ones as figures.
pub fn number_word(n: usize) -> String {
    const W: [&str; 13] = ["no", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve"];
    W.get(n).map(|s| s.to_string()).unwrap_or_else(|| n.to_string())
}

/// Which news the News panel lists.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NewsShow {
    Major,
    All,
}

#[derive(Resource)]
pub struct UiState {
    pub card: crate::goods_card::Walk,
    pub tab: Option<Tab>,
    pub news: NewsShow,
    /// the pointer is over a panel, so the camera and map clicks leave it alone
    pub hover: bool,
    /// bumped whenever panel content must be rebuilt for reasons other than the year
    pub dirty: u64,
    /// how many items the News panel lists, newest first; Show more adds to it
    pub news_rows: usize,
    /// which half of the Markets panel shows
    pub markets: MarketsShow,
    /// the good whose history is open in the Markets panel, by its place in the
    /// list's goods (`Replay::goods`; the run's own unless made-up goods are on)
    pub good: Option<usize>,
    /// the goods list's sections and groups opened and shut (goods_list.rs)
    pub goods_folds: crate::goods_list::Folds,
    /// the goods list as last drawn was past the fold (`goods_list::FOLD_AT`)
    pub goods_long: bool,
    /// the Markets panel's charts and figures go month by month, not year by year
    pub by_month: bool,
    /// months that have come from a live game's simulation, each of which may change what a panel shows
    pub months: u64,
    built: Option<(Option<Tab>, usize, NewsShow, u64, usize)>,
    /// when the side panel was last drawn, in seconds: a panel that goes by the month is drawn a few times a second at most
    drawn_at: f32,
}

/// The News panel lists this many items, and as many again for each Show more.
const NEWS_ROWS: usize = 120;

impl Default for UiState {
    fn default() -> Self {
        UiState { card: Default::default(), tab: Some(Tab::News), news: NewsShow::Major, hover: false, dirty: 0, news_rows: NEWS_ROWS, markets: MarketsShow::Prices, good: None, goods_folds: Default::default(), goods_long: false, by_month: false, months: 0, built: None, drawn_at: 0.0 }
    }
}

/// The Markets panel has three halves: the goods and their prices, the island
/// as a whole, and its work and owners (work_charts.rs).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MarketsShow {
    Prices,
    Island,
    Work,
}

/// Whether a word of a `--view` says what the Markets panel shows: "island",
/// "open:GOOD" for the goods with one good's history open, "open:GROUP" for
/// the goods with a goods group open (by its name or its label, "open:iron_steel"),
/// or "open:SECTION" for a section opened (where the list starts shut);
/// either may end in ":months" for the panel month by month ("island:months",
/// "open:coal:months").
pub fn markets_word(word: &str) -> bool {
    let w = word.to_ascii_lowercase();
    let w = w.strip_suffix(":months").unwrap_or(&w);
    w == "island" || w.starts_with("open:")
}

impl UiState {
    /// Set the Markets panel as a `markets_word` asks (for screenshots).
    pub fn show_markets(&mut self, word: &str, r: &Replay) {
        let w = word.to_ascii_lowercase();
        let (w, by_month) = match w.strip_suffix(":months") {
            Some(rest) => (rest, true),
            None => (w.as_str(), false),
        };
        let book = &r.goods;
        // (a view sets the list as it asks, whatever the view before it opened)
        let mut folds = crate::goods_list::Folds::default();
        let (show, good) = match w.strip_prefix("open:") {
            Some(g) => {
                let good = (0..book.names.len()).find(|&i| book.names[i].eq_ignore_ascii_case(g) || book.labels[i].eq_ignore_ascii_case(g));
                // a good opens its group (if it has company) and itself; a group, itself
                let group = book.key.groups.iter().position(|x| x.name.eq_ignore_ascii_case(g) || x.label.eq_ignore_ascii_case(g));
                let section = book.key.sections.iter().position(|x| x.name.eq_ignore_ascii_case(g) || x.label.eq_ignore_ascii_case(g));
                match (good, group, section) {
                    (Some(i), _, _) => {
                        folds.show(&book.key, book.key.group_of[i]);
                        (MarketsShow::Prices, Some(i))
                    }
                    (None, Some(gr), _) => {
                        folds.show(&book.key, gr);
                        (MarketsShow::Prices, None)
                    }
                    // a section, opened alone
                    (None, None, Some(s)) => {
                        folds.last = Some(s);
                        (MarketsShow::Prices, None)
                    }
                    (None, None, None) => (MarketsShow::Prices, None),
                }
            }
            None => (MarketsShow::Island, self.good),
        };
        if self.markets != show || self.good != good || self.by_month != by_month || self.goods_folds != folds {
            self.goods_folds = folds;
            self.markets = show;
            self.good = good;
            self.by_month = by_month;
            self.dirty += 1;
        }
    }
}

/// A button on the rail (`Rail`).
#[derive(Component)]
pub struct RailButton(pub Rail);
/// An icon drawn in its own colours (the coin keeps its gold), which a lit button does not ink.
#[derive(Component)]
pub struct OwnInk;
/// Where a game's tools stand on the Edit page (sandbox.rs).
#[derive(Component)]
pub struct TraySlot;

/// The rail's buttons (docs/designs/screens.md, section 1), each a panel:
/// Goods, People and Money are the three halves of what was the Markets
/// panel, Ideas the timeline of the region's ideas, Edit what was done by hand.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Rail {
    Goods,
    People,
    Towns,
    Ideas,
    Money,
    Laws,
    News,
    Edit,
    Rules,
}

impl Rail {
    /// The buttons at the rail's head, in order: a game's or a recorded history's.
    pub fn top(sandbox: bool) -> &'static [Rail] {
        if sandbox {
            &[Rail::Goods, Rail::People, Rail::Towns, Rail::Ideas, Rail::Money, Rail::Laws, Rail::News]
        } else {
            &[Rail::Goods, Rail::People, Rail::Towns, Rail::Money, Rail::News]
        }
    }

    /// The buttons at its foot: a game's edits and rules.
    pub fn foot(sandbox: bool) -> &'static [Rail] {
        if sandbox {
            &[Rail::Edit, Rail::Rules]
        } else {
            &[]
        }
    }

    /// Every button, head and foot: the keys 1 to 9 in this order.
    pub fn all(sandbox: bool) -> Vec<Rail> {
        Rail::top(sandbox).iter().chain(Rail::foot(sandbox)).copied().collect()
    }

    pub fn word(self) -> &'static str {
        match self {
            Rail::Goods => "Goods",
            Rail::People => "People",
            Rail::Towns => "Towns",
            Rail::Ideas => "Ideas",
            Rail::Money => "Money",
            Rail::Laws => "Laws",
            Rail::News => "News",
            Rail::Edit => "Edit",
            Rail::Rules => "Rules",
        }
    }

    /// The panel it opens, and the half of the old Markets panel where it is one.
    pub fn tab(self) -> (Tab, Option<MarketsShow>) {
        match self {
            Rail::Goods => (Tab::Markets, Some(MarketsShow::Prices)),
            Rail::People => (Tab::Markets, Some(MarketsShow::Island)),
            Rail::Money => (Tab::Markets, Some(MarketsShow::Work)),
            Rail::Towns => (Tab::Towns, None),
            Rail::Ideas => (Tab::Ideas, None),
            Rail::Laws => (Tab::Laws, None),
            Rail::News => (Tab::News, None),
            Rail::Edit => (Tab::Hand, None),
            Rail::Rules => (Tab::Rules, None),
        }
    }

    /// The button for a panel as it stands.
    pub fn of(tab: Tab, half: MarketsShow) -> Rail {
        match tab {
            Tab::Markets => match half {
                MarketsShow::Prices => Rail::Goods,
                MarketsShow::Island => Rail::People,
                MarketsShow::Work => Rail::Money,
            },
            Tab::Towns => Rail::Towns,
            Tab::Ideas => Rail::Ideas,
            Tab::Laws => Rail::Laws,
            Tab::News => Rail::News,
            Tab::Hand => Rail::Edit,
            Tab::Rules => Rail::Rules,
        }
    }

    /// Whether it is the panel open.
    pub fn lit(self, ui: &UiState) -> bool {
        ui.tab.is_some_and(|t| Rail::of(t, ui.markets) == self)
    }

    /// Press it: its panel opens, or shuts when it is the one open.
    pub fn press(self, ui: &mut UiState) {
        if self.lit(ui) {
            ui.tab = None;
            return;
        }
        let (tab, half) = self.tab();
        ui.tab = Some(tab);
        if let Some(h) = half {
            if ui.markets != h {
                ui.markets = h;
                ui.dirty += 1;
            }
        }
    }
}

/// A button on the rail: its icon over its word.
fn rail_button(p: &mut ChildSpawnerCommands, f: &Handle<Font>, icons: &crate::icons::Icons, item: Rail) {
    let (ic, own) = match item {
        Rail::Goods => (&icons.markets, false),
        Rail::People => (&icons.people, false),
        Rail::Towns => (&icons.cross, false),
        Rail::Ideas => (&icons.lamp, false),
        Rail::Money => (&icons.coin, true),
        Rail::Laws => (&icons.book, false),
        Rail::News => (&icons.news, false),
        Rail::Edit => (&icons.pen, false),
        Rail::Rules => (&icons.scales, false),
    };
    let mut b = p.spawn((
        Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: Val::Px(2.0), padding: UiRect::axes(Val::Px(2.0), Val::Px(6.0)), border_radius: BorderRadius::all(Val::Px(10.0)), ..default() },
        BackgroundColor(Color::NONE),
        Interaction::default(),
        FocusPolicy::Block,
        RailButton(item),
    ));
    // (the script's half:island and the like press the rail's button for that half)
    if let (_, Some(half)) = item.tab() {
        b.insert(MarketsChip(half));
    }
    b.with_children(|bt| {
        if own {
            bt.spawn((crate::icons::icon(ic, 20.0, Color::WHITE), OwnInk));
        } else {
            bt.spawn(crate::icons::icon(ic, 20.0, INK));
        }
        bt.spawn((text(f, item.word(), 12.0, INK), TextLayout::default().with_no_wrap()));
    });
}

/// The clock's buttons: one that plays or pauses, saying which it will do, and
/// a step slower and a step faster either side of the speed's name (Lexi 11:
/// "a single word that you can speed up or slow down with a button on either
/// side + a contextual pause/play button"). Until then there was a button for
/// each speed and one to pause.
#[derive(Component, Clone, Copy, PartialEq)]
pub enum SpeedButton {
    PlayPause,
    Slower,
    Faster,
}
/// The name of the clock's speed, between its two steps.
#[derive(Component)]
pub struct SpeedWord;
/// The widest the speed's name gets ("Fastest"), so the steps do not move.
const SPEED_WORD_WIDTH: f32 = 62.0;
#[derive(Component)]
pub struct DateText;
/// The small bar under the date: how far through its month the clock stands.
/// The simulation has no weeks or days, so it is a bar and not a number.
#[derive(Component)]
pub struct MonthBar;
/// The part of it that has gone by.
#[derive(Component)]
pub struct MonthBarFill;
/// One of the numbers under the island's name.
#[derive(Component)]
pub struct FortuneSlot(pub usize);
#[derive(Component)]
pub struct CardNameText;
#[derive(Component)]
pub struct Crest;
#[derive(Component)]
pub struct CrestLetter;
#[derive(Component)]
pub struct SidePanel;
#[derive(Component)]
pub struct PanelTitle;
#[derive(Component)]
pub struct PanelBody;
/// Anything that should keep the pointer away from the map while hovered.
#[derive(Component)]
pub struct UiBlock;
/// Gets button colours on hover and press.
#[derive(Component)]
pub struct Hoverable;
/// With `Hoverable`: clear while the pointer is not on it, a button only under the pointer (the
/// start page's number between its - and +, which a click lets a number be typed into: Lexi 115).
#[derive(Component)]
pub struct ClearAtRest;
#[derive(Component)]
pub struct NewsFilter;
/// The side panel's Close.
#[derive(Component)]
pub struct ClosePanel;

fn close_panel(mut ui: ResMut<UiState>, q: Query<&Interaction, (Changed<Interaction>, With<ClosePanel>)>) {
    if q.iter().any(|i| *i == Interaction::Pressed) {
        ui.tab = None;
    }
}

/// The side panel's lines that stand still above its list while the list
/// scrolls: the news's count and its filter (Lexi 51). Empty for the other tabs.
#[derive(Component)]
pub struct PanelHead;
/// Lists more of the news.
#[derive(Component)]
pub struct NewsMore;
#[derive(Component)]
pub struct TimelineTrack;
#[derive(Component)]
pub struct TimelineKnob;
/// The year written at the timeline's right end: the last year its track spans.
#[derive(Component)]
pub struct TimelineEnd;
#[derive(Component)]
pub struct HelpCard;
/// Holds the timeline's news ticks.
#[derive(Component)]
pub struct TickLayer;
/// The part of the timeline that has happened.
#[derive(Component)]
pub struct TimelineFill;
/// A pin in the hand's ink on the timeline at the year a sandbox's run on is
/// going to, shown while it goes.
#[derive(Component)]
pub struct RunOnMark;
/// The timeline's rail, which thickens under the pointer (Lexi 41).
#[derive(Component)]
pub struct TimelineRail;
/// The middle line of the timeline's rail, below the top of its track: the rail is 3 high at 17,
/// and 6 high at 15.5 with the pointer on it.
const RAIL_MID: f32 = 18.5;
/// The hover's dot and its date (Lexi 63): where the date's top stands over the track, its
/// height, and the dot's width.
const GHOST_TOP: f32 = -28.0;
const GHOST_LABEL_H: f32 = 24.0;
const GHOST_DOT: f32 = 14.0;
/// The knob on the timeline, and as it grows with the pointer on the timeline (Lexi 62).
const KNOB: f32 = 14.0;
const KNOB_HOVER: f32 = 18.0;

/// A faint dot where a press on the timeline would put the clock, with the date over it, shown
/// while the pointer is on the timeline (Lexi 41: "Show a shadow dot with the year and month written
/// over it to indicate that you can jump to that moment in time").
#[derive(Component)]
pub struct TimelineGhost;
/// One month on, then stop.
#[derive(Component)]
pub struct NextMonthButton;
/// On to the year's turn, then stop.
#[derive(Component)]
pub struct YearEndButton;
/// The line under the date: the clock's pace, a year turning, when an order given now would happen.
#[derive(Component)]
pub struct StepNote;
/// By year or by month, in the Markets panel.
#[derive(Component)]
pub struct MonthsChip(pub bool);
/// A good's row in the Markets panel: click to open its history, or close it.
#[derive(Component)]
pub struct GoodRow(pub usize);
/// Choose a half of the Markets panel.
#[derive(Component)]
pub struct MarketsChip(pub MarketsShow);
/// A row that lights up under the pointer; `open` rows keep a ground of their own.
#[derive(Component)]
pub struct RowHover {
    pub open: bool,
}
/// A list that scrolls inside its card (`scroll_list`): the wheel turns it
/// while the pointer is over the card.
#[derive(Component)]
pub struct WheelList {
    pub card: Entity,
}
/// The thumb at the right edge of a list that scrolls, shown while the list
/// is longer than its room: how much of it shows, and where.
#[derive(Component)]
pub struct ScrollThumb(pub Entity);

pub fn plugin(app: &mut App) {
    app.add_systems(PreUpdate, esc_card.after(bevy::input::InputSystems).after(crate::tips::escape).before(crate::note::keys));
    app.init_resource::<UiState>().add_systems(PostStartup, setup_hud).add_systems(
        Update,
        (button_colours, row_colours, (hotkeys, help_buttons).chain(), (tab_clicks, close_panel, town_rows).chain(), speed_clicks, news_filter_click, news_more_click, markets_clicks, timeline_drag, active_styles, speed_words, topbar_text, month_bar, panel_visibility, panel_rebuild, wheel_lists, scroll_thumbs, (timeline_knob, timeline_hover).chain(), timeline_ticks).chain(),
    );
    app.add_systems(Update, globe_place_tip);
}

/// On a piece of a globe, the card's name carries a tooltip saying where the
/// area lies and that its edge is the frontier (docs/rules/land.md). Put on once the world is built, which a live game does off the
/// main thread; nothing is asked of the simulation.
fn globe_place_tip(mut commands: Commands, names: Query<Entity, (With<CardNameText>, Without<crate::tips::Tip>)>, mut done: Local<bool>) {
    if *done {
        return;
    }
    let Some(p) = isostate_core::globeland::place() else { return };
    for e in &names {
        commands.entity(e).insert(globe_tip(&p));
        *done = true;
    }
}

/// The tooltip of where a piece of a globe lies.
pub fn globe_tip(p: &isostate_core::globeland::Place) -> crate::tips::Tip {
    let g = crate::words::glossary();
    let (ns, ew) = (if p.lat_deg < 0.0 { "S" } else { "N" }, if p.lon_deg < 0.0 { "W" } else { "E" });
    let at = format!("{:.0}\u{00b0} {ns}, {:.0}\u{00b0} {ew}", p.lat_deg.abs(), p.lon_deg.abs());
    let says = format!("A piece of a planet of {} km radius, {} km by {} km. The edge of the region is the frontier.", p.radius_km.round(), 2 * isostate_core::globeland::GLOBE_W, 2 * isostate_core::globeland::GLOBE_H);
    crate::tips::Tip::new("Region", crate::tips::TipBody { term: "Region".to_string(), value: Some(at), says: g.pieces(&says, Some("region")), ..default() })
}

/// A list that scrolls inside the card `card`, which must carry a
/// `RelativeCursorPosition`: the wheel turns the list while the pointer is
/// over the card, and a thumb stands at its right edge while there is more
/// of it than shows, so that nothing a list holds is out of reach or out of
/// mind. `frame` is the room the list is given in the card, `list` the list's
/// own node (a column; it is made to scroll here) and `marker` what goes on
/// the list, which is the entity that takes the rows; `rows` puts in any
/// that are there from the start. The side panel and the note about what was
/// clicked are both made of this.
pub fn scroll_list<M: Bundle>(p: &mut ChildSpawnerCommands, card: Entity, frame: Node, list: Node, marker: M, rows: impl FnOnce(&mut ChildSpawnerCommands)) {
    p.spawn(Node { flex_direction: FlexDirection::Column, min_height: Val::Px(0.0), ..frame }).with_children(|fr| {
        let body = fr.spawn((Node { flex_direction: FlexDirection::Column, min_height: Val::Px(0.0), overflow: Overflow::scroll_y(), ..list }, ScrollPosition::default(), WheelList { card }, marker)).with_children(rows).id();
        fr.spawn((
            Node { position_type: PositionType::Absolute, right: Val::Px(0.0), top: Val::Px(0.0), width: Val::Px(THUMB_W), height: Val::Percent(100.0), border_radius: BorderRadius::all(Val::Px(THUMB_W / 2.0)), ..default() },
            BackgroundColor(THUMB),
            Visibility::Hidden,
            ScrollThumb(body),
        ));
    });
}

/// The thumb of a list that scrolls: a thin bar of the ink the rules are drawn in, a little darker.
const THUMB: Color = Color::srgb(0.80, 0.74, 0.64);
const THUMB_W: f32 = 3.0;
/// Room kept for it at the right of a list's rows.
pub const THUMB_ROOM: f32 = 7.0;

/// Where the thumb of a list stands: its top and its height as shares of the
/// list's room, or None when the whole list shows. `room` is the height the
/// list has, `content` how long its rows are and `at` how far it is scrolled.
pub fn thumb_span(room: f32, content: f32, at: f32) -> Option<(f32, f32)> {
    if !(room > 0.0) || content <= room + 0.5 {
        return None;
    }
    // never so short that it cannot be seen
    let h = (room / content).max(0.06);
    let top = (at / (content - room)).clamp(0.0, 1.0) * (1.0 - h);
    Some((top, h))
}

/// A key drawn as a little raised cap.
pub fn keycap(p: &mut ChildSpawnerCommands, f: &Handle<Font>, key: &str) {
    p.spawn((
        Node { padding: UiRect::axes(Val::Px(7.0), Val::Px(1.0)), border: UiRect::new(Val::Px(1.0), Val::Px(1.0), Val::Px(1.0), Val::Px(3.0)), border_radius: BorderRadius::all(Val::Px(6.0)), ..default() },
        BackgroundColor(Color::srgb(1.0, 0.99, 0.96)),
        BorderColor::all(Color::srgb(0.80, 0.74, 0.64)),
    ))
    .with_children(|k| {
        k.spawn(text(f, key, 13.0, INK));
    });
}

pub fn text(font: &Handle<Font>, s: &str, size: f32, color: Color) -> (Text, TextFont, TextColor) {
    (Text::new(s), TextFont { font: font.clone().into(), font_size: FontSize::Px(size), ..default() }, TextColor(color))
}

/// Subtle inks for money in a line (Lexi 92: "the money numbers should be a different colour so
/// they're easy to scan for without demanding attention, maybe the cost should be some red hue and
/// the pay some blue hue? Both subtle"): what a thing costs, and what it pays or earns.
pub const COST_INK: Color = Color::srgb(0.68, 0.30, 0.25);
pub const PAY_INK: Color = Color::srgb(0.22, 0.42, 0.66);

/// A line cut into pieces about its sums: each piece, and whether it is a cost (`Some(true)`), a
/// pay (`Some(false)`) or neither. A sum is a word that begins with £ or a figure; it is a cost
/// where the words before it say so ("cost about £39", "it costs 622", "paid", "spent") or the
/// words after ("£351 to build", "£900 for the freehold"), and a pay where they say it earns or
/// returns ("earn about £19", "bringing in £3k", "should return 42%", "about 9% a year").
pub fn money_pieces(s: &str) -> Vec<(String, Option<bool>)> {
    // the words, each with where it begins and ends
    let mut words: Vec<(usize, usize)> = Vec::new();
    let mut start = None;
    for (i, c) in s.char_indices() {
        match (c.is_whitespace(), start) {
            (false, None) => start = Some(i),
            (true, Some(b)) => {
                words.push((b, i));
                start = None;
            }
            _ => {}
        }
    }
    if let Some(b) = start {
        words.push((b, s.len()));
    }
    let plain = |w: &str| w.trim_matches(|c: char| !c.is_alphanumeric() && c != '%' && c != '\u{00a3}').to_lowercase();
    let mut out: Vec<(String, Option<bool>)> = Vec::new();
    let mut at = 0;
    for (n, &(b, e)) in words.iter().enumerate() {
        let w = &s[b..e];
        let first = w.chars().next().unwrap_or(' ');
        if !(first == '\u{00a3}' || first.is_ascii_digit() || (first == '<' && w[1..].starts_with(|c: char| c.is_ascii_digit())) || (first == '-' && w[1..].starts_with('\u{00a3}'))) {
            continue;
        }
        let before = words[n.saturating_sub(3)..n].iter().map(|&(b, e)| plain(&s[b..e])).collect::<Vec<_>>().join(" ");
        let after = words[(n + 1).min(words.len())..(n + 3).min(words.len())].iter().map(|&(b, e)| plain(&s[b..e])).collect::<Vec<_>>().join(" ");
        let cost = ["cost about", "cost", "costs", "paid", "spent", "price"].iter().any(|k| before.ends_with(k)) || after.starts_with("to build") || after.starts_with("for the") || after.starts_with("into");
        let pay = !cost && (["earn", "earns", "earned", "bringing in", "return", "returns", "earn about"].iter().any(|k| before.ends_with(k)) || (before.ends_with("about") && after.starts_with("a year")));
        if !(cost || pay) {
            continue;
        }
        // the sum without a comma or full stop after it
        let end = b + w.trim_end_matches([',', '.', ';', ':']).len();
        if at < b {
            out.push((s[at..b].to_string(), None));
        }
        out.push((s[b..end].to_string(), Some(cost)));
        at = end;
    }
    if at < s.len() {
        out.push((s[at..].to_string(), None));
    }
    out
}

/// A line of text whose sums are in the inks of cost and of pay (`money_pieces`).
pub fn money_line(p: &mut ChildSpawnerCommands, f: &Handle<Font>, s: &str, size: f32, colour: Color) {
    let tf = TextFont { font: f.clone().into(), font_size: FontSize::Px(size), ..default() };
    p.spawn((Text::new(""), tf.clone(), TextColor(colour))).with_children(|t| {
        for (piece, kind) in money_pieces(s) {
            let ink = match kind {
                Some(true) => COST_INK,
                Some(false) => PAY_INK,
                None => colour,
            };
            t.spawn((TextSpan::new(piece), tf.clone(), TextColor(ink)));
        }
    });
}

fn card_shadow() -> BoxShadow {
    BoxShadow::new(Color::srgba(0.25, 0.18, 0.10, 0.18), Val::Px(0.0), Val::Px(3.0), Val::Px(0.0), Val::Px(10.0))
}

pub(crate) fn button_node(px: f32, py: f32) -> Node {
    Node {
        padding: UiRect::axes(Val::Px(px), Val::Px(py)),
        border_radius: BorderRadius::all(Val::Px(10.0)),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        ..default()
    }
}

// ------------------------------------------------------------------ building the interface

/// A floating paper card that keeps the pointer off the map.
pub fn card(node: Node) -> impl Bundle {
    (node, BackgroundColor(PAPER), card_shadow(), Interaction::default(), FocusPolicy::Block, UiBlock, GlobalZIndex(10))
}

/// Room for the date: "September 1784", the longest it gets.
const DATE_WIDTH: f32 = 166.0;

/// The padding either side of the word on one of the clock's buttons: there
/// stand in the clock's card at the top right, which is no wider than the map's column.
const CLOCK_BUTTON_PAD: f32 = 7.0;

pub fn setup_hud(mut commands: Commands, font: Res<UiFont>, data: Res<Data>, icons: Res<crate::icons::Icons>, sandbox: Option<Res<crate::sandbox::Sandbox>>) {
    let f = &font.0;
    let sandbox = sandbox.is_some();
    // in a game the hand's ink is the accent (docs/designs/sandbox.md at v0.6.0, 4.1)
    let crest_col = if sandbox { crate::sandbox::HAND_INK } else { Color::srgb(0.55, 0.47, 0.38) };
    // the card is the island's: its number on the crest, its name beside it
    let seed = data.r.header.meta.seed;
    let card_name = if sandbox { format!("Simulation \u{00b7} {}", island_name(seed)) } else { "A recorded history".to_string() };

    // the rail, at the left (docs/designs/screens.md, section 1): the crest, a
    // button for each panel, and Edit and Rules at its foot
    commands
        .spawn((
            card(Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Stretch, padding: UiRect::axes(Val::Px(5.0), Val::Px(10.0)), row_gap: Val::Px(3.0), border_radius: BorderRadius::all(Val::Px(16.0)), ..default() }),
            crate::layout::Place::fill(crate::layout::Slot::Rail),
            crate::showcase::NotInShowcase,
        ))
        .with_children(|rail| {
            // a little shield with the island's number
            rail.spawn(Node { justify_content: JustifyContent::Center, margin: UiRect::bottom(Val::Px(8.0)), ..default() }).with_children(|w| {
                w.spawn((
                    Node {
                        width: Val::Px(34.0),
                        height: Val::Px(40.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border_radius: BorderRadius::new(Val::Px(5.0), Val::Px(5.0), Val::Px(17.0), Val::Px(17.0)),
                        border: UiRect::all(Val::Px(2.0)),
                        ..default()
                    },
                    BackgroundColor(crest_col),
                    BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.75)),
                    Crest,
                ))
                .with_children(|c| {
                    let number = seed.to_string();
                    c.spawn((text(f, &number, crest_number_size(&number), Color::WHITE), TextLayout::default().with_no_wrap(), CrestLetter));
                });
            });
            for &item in Rail::top(sandbox) {
                rail_button(rail, f, &icons, item);
            }
            rail.spawn(Node { flex_grow: 1.0, ..default() });
            for &item in Rail::foot(sandbox) {
                rail_button(rail, f, &icons, item);
            }
        });

    // the clock, top right: the date and the region's figures, the speeds, and in a game the steps and Run on
    commands
        .spawn((
            card(Node { flex_direction: FlexDirection::Column, padding: UiRect::axes(Val::Px(14.0), Val::Px(10.0)), row_gap: Val::Px(6.0), border_radius: BorderRadius::all(Val::Px(16.0)), ..default() }),
            crate::layout::Place::fit(crate::layout::Slot::Clock),
            crate::showcase::NotInShowcase,
        ))
        .with_children(|c| {
            c.spawn(Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Start, column_gap: Val::Px(8.0), ..default() }).with_children(|row| {
                row.spawn(Node { flex_direction: FlexDirection::Column, ..default() }).with_children(|col| {
                    col.spawn((text(f, "", 21.0, INK), TextLayout::default().with_no_wrap(), DateText));
                    // how far through the month the clock stands
                    col.spawn((Node { width: Val::Px(DATE_WIDTH - 8.0), height: Val::Px(3.0), margin: UiRect::vertical(Val::Px(2.0)), border_radius: BorderRadius::all(Val::Px(2.0)), ..default() }, BackgroundColor(RULE), MonthBar))
                        .with_children(|bar| {
                            bar.spawn((Node { width: Val::Percent(0.0), height: Val::Percent(100.0), border_radius: BorderRadius::all(Val::Px(2.0)), ..default() }, BackgroundColor(crest_col), MonthBarFill));
                        });
                    // (a click on it, in a game, gives the saved game another name: naming.rs)
                    col.spawn((text(f, &card_name, 12.5, MUTED), TextLayout::default().with_no_wrap(), CardNameText, Interaction::default(), FocusPolicy::Block));
                });
                // the region's people and its works standing, for the year on the clock
                row.spawn(Node { flex_direction: FlexDirection::Column, align_items: AlignItems::End, row_gap: Val::Px(2.0), padding: UiRect::top(Val::Px(3.0)), ..default() }).with_children(|col| {
                    let slot = |col: &mut ChildSpawnerCommands, i: usize, ic: &Handle<Image>| {
                        // each with its history in its tooltip (spark.rs)
                        let (term, series, says) = if i == 0 { ("People", "pop", "Everyone in the region.") } else { ("Firms", "firms", "The firms and shops at work.") };
                        let tip = crate::tips::Tip::new(term, crate::tips::TipBody { term: term.into(), says: crate::words::plain(says), small: true, spark: Some(crate::spark::Spark::one(crate::spark::Src::Series(series.into(), crate::spark::Fig::Count))), ..default() });
                        col.spawn((Node { align_items: AlignItems::Center, column_gap: Val::Px(4.0), ..default() }, Interaction::default(), tip)).with_children(|r| {
                            r.spawn(crate::icons::icon(ic, 14.0, MUTED));
                            r.spawn((text(f, "", 13.5, INK), TextLayout::default().with_no_wrap(), FortuneSlot(i)));
                        });
                    };
                    slot(col, 0, &icons.people);
                    slot(col, 1, &icons.works);
                });
            });
            c.spawn(Node { column_gap: Val::Px(4.0), row_gap: Val::Px(4.0), flex_wrap: FlexWrap::Wrap, align_items: AlignItems::Center, ..default() }).with_children(|row| {
                // Play or Pause, as wide as the wider of the two so nothing moves when it changes
                row.spawn((Node { min_width: Val::Px(58.0), ..button_node(CLOCK_BUTTON_PAD, 5.0) }, BackgroundColor(BTN), Interaction::default(), FocusPolicy::Block, Hoverable, SpeedButton::PlayPause)).with_children(|bt| {
                    bt.spawn((text(f, "Pause", 14.0, INK), TextLayout::default().with_no_wrap()));
                });
                row.spawn(Node { margin: UiRect::left(Val::Px(4.0)), align_items: AlignItems::Center, ..default() }).with_children(|sp| {
                    sp.spawn((Node { width: Val::Px(26.0), ..button_node(0.0, 5.0) }, BackgroundColor(BTN), Interaction::default(), FocusPolicy::Block, Hoverable, SpeedButton::Slower)).with_children(|bt| {
                        bt.spawn((text(f, "\u{2212}", 15.0, INK), TextLayout::default().with_no_wrap()));
                    });
                    sp.spawn(Node { width: Val::Px(SPEED_WORD_WIDTH + 12.0), justify_content: JustifyContent::Center, ..default() }).with_children(|w| {
                        w.spawn((text(f, "", 14.0, INK), TextLayout::default().with_no_wrap(), SpeedWord));
                    });
                    sp.spawn((Node { width: Val::Px(26.0), ..button_node(0.0, 5.0) }, BackgroundColor(BTN), Interaction::default(), FocusPolicy::Block, Hoverable, SpeedButton::Faster)).with_children(|bt| {
                        bt.spawn((text(f, "+", 15.0, INK), TextLayout::default().with_no_wrap()));
                    });
                });
            });
            if data.live {
                // a month on, or on to the year's turn, then stop: the two rhythms of a turn
                c.spawn(Node { column_gap: Val::Px(4.0), align_items: AlignItems::Center, ..default() }).with_children(|row| {
                    row.spawn((button_node(CLOCK_BUTTON_PAD, 5.0), BackgroundColor(BTN), Interaction::default(), FocusPolicy::Block, Hoverable, NextMonthButton)).with_children(|bt| {
                        bt.spawn((text(f, "Next month", 14.0, INK), TextLayout::default().with_no_wrap()));
                    });
                    row.spawn((button_node(CLOCK_BUTTON_PAD, 5.0), BackgroundColor(BTN), Interaction::default(), FocusPolicy::Block, Hoverable, YearEndButton)).with_children(|bt| {
                        bt.spawn((text(f, "To January", 14.0, INK), TextLayout::default().with_no_wrap()));
                    });
                });
            }
            // in a game, Run on 1, 10 or 25 years (sandbox.rs draws its chips here)
            if sandbox {
                c.spawn((Node { column_gap: Val::Px(5.0), row_gap: Val::Px(4.0), flex_wrap: FlexWrap::Wrap, align_items: AlignItems::Center, ..default() }, crate::sandbox::RunOnRoot));
            }
            c.spawn((text(f, "", 11.5, MUTED), StepNote));
        });

    // the side panel
    commands
        .spawn((
            card(Node {
                flex_direction: FlexDirection::Column,
                padding: UiRect::new(Val::Px(16.0), Val::Px(10.0), Val::Px(12.0), Val::Px(12.0)),
                border_radius: BorderRadius::all(Val::Px(16.0)),
                ..default()
            }),
            crate::layout::Place::fill(crate::layout::Slot::Panel),
            RelativeCursorPosition::default(),
            SidePanel,
            crate::showcase::NotInShowcase,
        ))
        .with_children(|p| {
            let card = p.target_entity();
            // the tab's name, and Close, which shuts the panel as its tab or its number key does (Lexi 6)
            p.spawn(Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, margin: UiRect::bottom(Val::Px(8.0)), padding: UiRect::right(Val::Px(THUMB_ROOM)), ..default() }).with_children(|row| {
                row.spawn((text(f, "News", 22.0, INK), PanelTitle));
                small_button(row, f, "Close", ClosePanel);
            });
            // (a game's tools, on the Edit page: sandbox.rs draws them here)
            p.spawn((Node { flex_direction: FlexDirection::Column, flex_shrink: 0.0, row_gap: Val::Px(6.0), margin: UiRect::bottom(Val::Px(6.0)), display: Display::None, ..default() }, TraySlot));
            p.spawn((Node { flex_direction: FlexDirection::Column, flex_shrink: 0.0, padding: UiRect::right(Val::Px(THUMB_ROOM)), ..default() }, PanelHead));
            scroll_list(p, card, Node { flex_grow: 1.0, ..default() }, Node { flex_grow: 1.0, row_gap: Val::Px(6.0), padding: UiRect::right(Val::Px(THUMB_ROOM)), ..default() }, PanelBody, |_| {});
        });

    // the help card, shown with H
    commands
        .spawn((
            Node { position_type: PositionType::Absolute, left: Val::Px(0.0), right: Val::Px(0.0), top: Val::Px(0.0), bottom: Val::Px(0.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
            GlobalZIndex(30),
            // ISOSTATE_HELP=1 opens it from the start, to see it in a screenshot
            if std::env::var_os("ISOSTATE_HELP").is_some() { Visibility::Inherited } else { Visibility::Hidden },
            HelpCard,
        ))
        .with_children(|wrap| {
            // (a card is on layer 10 of its own, which would put it under the sandbox's tray and the
            // toasts beside it; the help card is above them all)
            wrap.spawn(card(Node { flex_direction: FlexDirection::Column, padding: UiRect::axes(Val::Px(26.0), Val::Px(20.0)), row_gap: Val::Px(7.0), border_radius: BorderRadius::all(Val::Px(18.0)), ..default() })).insert(GlobalZIndex(30)).with_children(|c| {
                c.spawn(text(f, "How to look around", 22.0, INK));
                if sandbox {
                    c.spawn(text(f, HELP_SANDBOX, 14.5, MUTED));
                    c.spawn(text(f, HELP_RUN_ON, 14.5, MUTED));
                }
                let group = |column: &mut ChildSpawnerCommands, title: &str, keys: &[(&str, &str)]| {
                    column.spawn((text(f, title, 16.0, INK), Node { margin: UiRect::top(Val::Px(6.0)), ..default() }));
                    for &(key, what) in keys {
                        column.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(10.0), ..default() }).with_children(|row| {
                            row.spawn(Node { width: Val::Px(106.0), flex_shrink: 0.0, justify_content: JustifyContent::End, ..default() }).with_children(|kc| keycap(kc, f, key));
                            row.spawn(text(f, what, 14.5, INK));
                        });
                    }
                };
                let column = || Node { width: Val::Px(464.0), flex_direction: FlexDirection::Column, row_gap: Val::Px(5.0), ..default() };
                c.spawn(Node { column_gap: Val::Px(24.0), ..default() }).with_children(|both| {
                    both.spawn(column()).with_children(|left| {
                        group(left, "Move around", &[
                            ("Drag", "Move across the map"),
                            ("Right-drag", "Turn and tilt the view"),
                            ("Scroll", "Zoom at the pointer. Hold Shift to zoom at centre"),
                            ("W A S D", "Move the view. Hold Shift to go faster"),
                            ("Q / E", "Turn left or right"),
                            ("R / F", "Zoom in or out"),
                            ("Click", "Inspect a site or follow a moving animal or vehicle"),
                            ("Right-click", "Close the inspection or stop following"),
                        ]);
                        group(left, "Read the map", &[
                            ("M", "Next map view. Shift+M goes back"),
                            ("G", "Next good, or kind of ground, on the map. Shift+G goes back"),
                            ("C", "Cut the land away to see the mines. C again puts it back"),
                            ("T", "Toggle miniature focus"),
                            // old_ground.rs: hers of 12 December, to set the two side by side
                            ("O", "Hold to see the ground painted the old way, from each kind of land's own colours"),
                        ]);
                    });
                    both.spawn(column()).with_children(|right| {
                        group(right, "Control time", &[
                            ("Space", "Pause or resume"),
                            ("Up / Down", "Speed up or slow down"),
                            ("Right", if data.live { "Next month, or next January in past years" } else { "Next January" }),
                            ("Page Up", if data.live { "Next January, or 10 years ahead in past years" } else { "Forward 10 years" }),
                            ("Left", "Back to January, then back a year"),
                            ("Page Down", "Back 10 years"),
                        ]);
                        let tabs = Rail::all(sandbox);
                        let numbers = format!("1 to {}", tabs.len());
                        let panels = tabs.iter().map(|t| t.word()).collect::<Vec<_>>().join(", ");
                        group(right, "Panels and display", &[
                            (&numbers, &panels),
                            ("N", "Write a note with an optional screenshot"),
                            ("Tab", "Hide or show the interface"),
                            ("F11", "Toggle fullscreen"),
                            ("F3", "Show or hide the time each frame takes"),
                        ]);
                    });
                });
                // renaming is open in any live game at the present (naming.rs); K and the undo are the sandbox's
                let mut more = Vec::new();
                if data.live {
                    more.push(HELP_RENAME.to_string());
                }
                if sandbox {
                    let undo = if cfg!(target_os = "macos") { "Cmd+Z" } else { "Ctrl+Z" };
                    more.push(format!("K shows what the selected town makes. {undo} takes back the last edit."));
                }
                if !more.is_empty() {
                    c.spawn(text(f, &more.join(" "), 14.5, MUTED));
                }
                // the most frames a second (pace.rs; Lexi 109)
                crate::pace::row(c, f);
                // the seasons by the clock or held by hand (season_hold.rs; Lexi 114)
                crate::season_hold::row(c, f);
                // her question of 19 November: the backlog, read from docs/BACKLOG.md, and her notes of the day
                // and hers of 26 November: what the game has that is new, read from docs/DEVLOG.md (whats_new.rs)
                c.spawn(Node { margin: UiRect::top(Val::Px(8.0)), column_gap: Val::Px(8.0), ..default() }).with_children(|row| {
                    small_button(row, f, "What's new", crate::whats_new::OpenWhatsNew);
                    small_button(row, f, "Backlog and today’s notes", crate::backlog_seen::OpenBacklog);
                    // the way back to the start page (start_page.rs): the game is saved as it closes
                    small_button(row, f, "Start page", crate::start_page::OpenStartPage);
                    small_button(row, f, "Quit", QuitGame);
                    small_button(row, f, "Close", CloseHelp);
                });
                c.spawn(text(f, if sandbox { HELP_FOOT } else { HELP_FOOT_NO_TOOLS }, 13.0, MUTED));
            });
        });

    // the timeline
    let r = &data.r;
    commands
        .spawn((crate::showcase::NotInShowcase, crate::layout::Place::fill(crate::layout::Slot::Timeline), card(Node {
            padding: UiRect::axes(Val::Px(16.0), Val::Px(6.0)),
            align_items: AlignItems::Center,
            column_gap: Val::Px(12.0),
            border_radius: BorderRadius::all(Val::Px(14.0)),
            ..default()
        })))
        .with_children(|tlb| {
            tlb.spawn(text(f, &format!("{}", r.y0), 13.0, MUTED));
            tlb.spawn((
                Node { flex_grow: 1.0, height: Val::Px(26.0), ..default() },
                Interaction::default(),
                RelativeCursorPosition::default(),
                TimelineTrack,
            ))
            .with_children(|track| {
                // the rail
                track.spawn((
                    Node { position_type: PositionType::Absolute, left: Val::Px(0.0), right: Val::Px(0.0), top: Val::Px(17.0), height: Val::Px(3.0), border_radius: BorderRadius::all(Val::Px(2.0)), ..default() },
                    BackgroundColor(RULE),
                    TimelineRail,
                ));
                // where a press would go, under the pointer: a faint dot, and the date over it
                track
                    // (as wide as the longest date, centred on the year: the label over the dot)
                    .spawn((
                        Node { position_type: PositionType::Absolute, left: Val::Percent(0.0), top: Val::Px(GHOST_TOP), width: Val::Px(220.0), margin: UiRect::left(Val::Px(-110.0)), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, display: Display::None, ..default() },
                        TimelineGhost,
                    ))
                    .with_children(|g| {
                        // (the date larger, and the dot more solid and centred on the rail's middle line,
                        // 18.5 below the track's top: Lexi 63)
                        g.spawn((Node { height: Val::Px(GHOST_LABEL_H), padding: UiRect::axes(Val::Px(8.0), Val::Px(1.0)), align_items: AlignItems::Center, border_radius: BorderRadius::all(Val::Px(7.0)), ..default() }, BackgroundColor(INK)))
                            .with_children(|l| {
                                l.spawn((text(f, "", 14.5, Color::WHITE), TextLayout::default().with_no_wrap()));
                            });
                        g.spawn((
                            Node { width: Val::Px(GHOST_DOT), height: Val::Px(GHOST_DOT), margin: UiRect::top(Val::Px(RAIL_MID - GHOST_TOP - GHOST_LABEL_H - 0.5 * GHOST_DOT)), border_radius: BorderRadius::all(Val::Px(0.5 * GHOST_DOT)), ..default() },
                            BackgroundColor(INK.with_alpha(0.45)),
                        ));
                    });
                // the years there are so far (all of them in a replay)
                track.spawn((
                    Node { position_type: PositionType::Absolute, left: Val::Px(0.0), width: Val::Percent(100.0), top: Val::Px(17.0), height: Val::Px(3.0), border_radius: BorderRadius::all(Val::Px(2.0)), ..default() },
                    // (in a sandbox the hand's ink, paler than the knob)
                    BackgroundColor(if sandbox { crate::sandbox::HAND_INK.with_alpha(0.45) } else { Color::srgb(0.80, 0.74, 0.64) }),
                    TimelineFill,
                ));
                // a tick for each major piece of news, filled in by timeline_ticks
                track.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(0.0), right: Val::Px(0.0), top: Val::Px(0.0), bottom: Val::Px(0.0), ..default() }, TickLayer));
                // (a sandbox) the year a run on is going to: a thin stem through the rail with a
                // round head, in the hand's ink, hidden until a run on is under way
                if sandbox {
                    let ink = crate::sandbox::HAND_INK;
                    track
                        .spawn((Node { position_type: PositionType::Absolute, left: Val::Percent(0.0), top: Val::Px(0.0), width: Val::Px(9.0), height: Val::Px(26.0), margin: UiRect::left(Val::Px(-4.5)), display: Display::None, ..default() }, RunOnMark))
                        .with_children(|pin| {
                            pin.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(3.5), top: Val::Px(6.0), width: Val::Px(2.0), height: Val::Px(19.0), border_radius: BorderRadius::all(Val::Px(1.0)), ..default() }, BackgroundColor(ink)));
                            pin.spawn((
                                Node { position_type: PositionType::Absolute, left: Val::Px(0.0), top: Val::Px(0.0), width: Val::Px(9.0), height: Val::Px(9.0), border: UiRect::all(Val::Px(2.0)), border_radius: BorderRadius::all(Val::Px(4.5)), ..default() },
                                BackgroundColor(Color::WHITE),
                                BorderColor::all(ink),
                            ));
                        });
                }
                // the knob with the year above it
                track.spawn((
                    Node { position_type: PositionType::Absolute, left: Val::Percent(100.0), top: Val::Px(RAIL_MID - 0.5 * KNOB), width: Val::Px(KNOB), height: Val::Px(KNOB), margin: UiRect::left(Val::Px(-0.5 * KNOB)), border_radius: BorderRadius::all(Val::Px(0.5 * KNOB)), border: UiRect::all(Val::Px(2.0)), ..default() },
                    BackgroundColor(crest_col),
                    BorderColor::all(Color::WHITE),
                    BoxShadow::new(Color::srgba(0.25, 0.18, 0.10, 0.25), Val::Px(0.0), Val::Px(1.0), Val::Px(0.0), Val::Px(3.0)),
                    TimelineKnob,
                ));
            });
            // (the year the track's end stands for, which grows as a game goes on: timeline_knob)
            tlb.spawn((text(f, &format!("{}", r.y0 + timeline_last(&data) as i32), 13.0, MUTED), TimelineEnd));
        });
}

// ------------------------------------------------------------------ behaviour

/// Runs before the camera and the map picking, so neither acts on a click meant for a panel.
/// While a stack of tooltips is open the map takes no click and no hover (tips.rs). With the
/// interface put out of sight by its key (bare.rs), the map takes them all.
pub fn ui_hover(mut ui: ResMut<UiState>, q: Query<&Interaction>, tips: Option<Res<crate::tips::Tips>>, hidden: Option<Res<crate::bare::Hidden>>) {
    ui.hover = !hidden.is_some_and(|h| h.0) && (tips.is_some_and(|t| t.open()) || q.iter().any(|i| *i != Interaction::None));
}

/// The help card's Quit: the game closes, saved as on any close.
#[derive(Component)]
pub struct QuitGame;
/// The help card's Close.
#[derive(Component)]
pub struct CloseHelp;

fn help_buttons(quit: Query<&Interaction, (Changed<Interaction>, With<QuitGame>)>, close: Query<&Interaction, (Changed<Interaction>, With<CloseHelp>)>, mut help: Query<&mut Visibility, With<HelpCard>>, mut exit: MessageWriter<AppExit>) {
    if quit.iter().any(|i| *i == Interaction::Pressed) {
        exit.write(AppExit::Success);
    }
    if close.iter().any(|i| *i == Interaction::Pressed) {
        for mut v in &mut help {
            *v = Visibility::Hidden;
        }
    }
}

/// Esc with nothing else open opens the help card, which lists every key and holds What's new,
/// the backlog, the start page and Quit (Lexi 4: "Esc menu"); Esc with the card open closes it.
/// It runs before anything else reads the key and takes it when it acts, as the tooltips do, so
/// nothing else is closed by the same press.
#[allow(clippy::too_many_arguments)]
pub fn esc_card(
    mut ui: ResMut<UiState>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    picked: Res<crate::Picked>,
    cards: Res<crate::game::CardOpen>,
    sandbox: Option<Res<crate::sandbox::Sandbox>>,
    plate: Option<Res<crate::ideas_plate::Plate>>,
    flow: Option<Res<crate::town_flow::Flow>>,
    note: Option<Res<crate::note::NoteLine>>,
    cards_2: (Option<Res<crate::whats_new::WhatsNew>>, Option<Res<crate::backlog_seen::BacklogCard>>, Option<Res<crate::naming::Naming>>),
    mut help: Query<&mut Visibility, With<HelpCard>>,
) {
    if !keys.just_pressed(KeyCode::Escape) {
        return;
    }
    let open = help.iter().any(|v| *v != Visibility::Hidden);
    if open {
        for mut v in &mut help {
            *v = Visibility::Hidden;
        }
        keys.clear_just_pressed(KeyCode::Escape);
        return;
    }
    if ui.card.is_open() {
        ui.card = default();
        keys.clear_just_pressed(KeyCode::Escape);
        return;
    }
    let busy = picked.what.is_some()
        || cards.0
        || sandbox.as_ref().is_some_and(|s| s.tool != crate::sandbox::Tool::Look || s.running())
        || plate.as_ref().is_some_and(|p| p.is_open())
        || flow.as_ref().is_some_and(|f| f.is_open())
        || note.as_ref().is_some_and(|n| n.open())
        || cards_2.0.as_ref().is_some_and(|w| w.open)
        || cards_2.1.as_ref().is_some_and(|b| b.open)
        || cards_2.2.as_ref().is_some_and(|n| n.typing());
    if !busy {
        for mut v in &mut help {
            *v = Visibility::Inherited;
        }
        keys.clear_just_pressed(KeyCode::Escape);
    }
}

fn hotkeys(keys: Res<ButtonInput<KeyCode>>, mut ui: ResMut<UiState>, mut picked: ResMut<crate::Picked>, mut help: Query<&mut Visibility, With<HelpCard>>, cards: Res<crate::game::CardOpen>, sandbox: Option<Res<crate::sandbox::Sandbox>>) {
    // the panels and the help wait while a card wants an answer
    if cards.0 {
        return;
    }
    // the keys 1 to 8 are the rail's buttons, in its order
    let digits = [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4, KeyCode::Digit5, KeyCode::Digit6, KeyCode::Digit7, KeyCode::Digit8, KeyCode::Digit9];
    for (&k, &item) in digits.iter().zip(Rail::all(sandbox.is_some()).iter()) {
        if keys.just_pressed(k) {
            rail_press(item, &mut ui, &mut picked);
        }
    }
    if keys.just_pressed(KeyCode::KeyH) {
        for mut v in &mut help {
            *v = if *v == Visibility::Hidden { Visibility::Inherited } else { Visibility::Hidden };
        }
    }
}

/// The side panel shows while a page is chosen (the ideas stand in the wide
/// place of their own), and asks the layout for its width; a game's tools
/// show on the Edit page.
fn panel_visibility(ui: Res<UiState>, picked: Res<crate::Picked>, mut width: ResMut<crate::layout::PanelWidth>, mut panel: Query<&mut Visibility, With<SidePanel>>, mut tray: Query<&mut Node, With<TraySlot>>) {
    let open = ui.tab.is_some_and(|t| t != Tab::Ideas);
    let want = if open { Visibility::Inherited } else { Visibility::Hidden };
    for mut v in &mut panel {
        v.set_if_neq(want);
    }
    // the panel's place is as wide as what stands in it: a good's page, a page or what was clicked, or nothing
    let w = crate::layout::PanelWidth(if ui.card.is_open() {
        Some(crate::layout::PAGE_W)
    } else if open || picked.what.is_some() {
        Some(crate::layout::PANEL_W)
    } else {
        None
    });
    if *width != w {
        *width = w;
    }
    let shown = if ui.tab == Some(Tab::Hand) { Display::Flex } else { Display::None };
    for mut n in &mut tray {
        put(&mut n, |n| &mut n.display, shown);
    }
}

/// Rows that can be clicked show it under the pointer, and are otherwise bare.
pub fn row_colours(mut q: Query<(&Interaction, &RowHover, &mut BackgroundColor), Changed<Interaction>>) {
    for (i, row, mut bg) in &mut q {
        bg.0 = match i {
            Interaction::Pressed => BTN_HOVER,
            Interaction::Hovered => BTN,
            Interaction::None if row.open => PAPER_2,
            Interaction::None => Color::NONE,
        };
    }
}

#[allow(clippy::too_many_arguments)]
fn markets_clicks(
    mut ui: ResMut<UiState>,
    data: Res<Data>,
    tl: Res<Timeline>,
    mut search: ResMut<crate::search::Search>,
    rows: Query<(&Interaction, &GoodRow), Changed<Interaction>>,
    sections: Query<(&Interaction, &crate::goods_list::SectionRow), Changed<Interaction>>,
    groups: Query<(&Interaction, &crate::goods_list::GroupRow), Changed<Interaction>>,
    steps: Query<(&Interaction, &crate::goods_list::StepRow), Changed<Interaction>>,
    browse: Query<(&Interaction, Option<&crate::goods_list::ByChip>, Option<&crate::goods_list::IndexChip>), (Changed<Interaction>, Or<(With<crate::goods_list::ByChip>, With<crate::goods_list::IndexChip>)>)>,
    chips: Query<(&Interaction, &MarketsChip), Changed<Interaction>>,
    months: Query<(&Interaction, &MonthsChip), Changed<Interaction>>,
    mut seen: Local<u64>,
) {
    for (i, c) in &months {
        if *i == Interaction::Pressed && ui.by_month != c.0 {
            ui.by_month = c.0;
            ui.dirty += 1;
        }
    }
    // a good's row opens its card, and only that (Stella, 20 December 2026: "Opening the card
    // both expands the tab and opens the card"); its history is in its tooltips (spark.rs)
    for (i, g) in &rows {
        if *i == Interaction::Pressed {
            ui.card.open(isostate_core::goods_groups::Set::Good(g.0));
            ui.good = Some(g.0);
            // (the map follows the good opened: overlay.rs, `follow_trail`)
            ui.dirty += 1;
        }
    }
    let key = &data.r.goods.key;
    for (i, s) in &sections {
        if *i == Interaction::Pressed {
            ui.goods_folds.section(s.0, crate::goods_list::long_by_kind(key));
            ui.dirty += 1;
        }
    }
    for (i, s) in &steps {
        if *i == Interaction::Pressed {
            ui.goods_folds.step(s.0, crate::goods_list::long_by_chain(key));
            ui.dirty += 1;
        }
    }
    for (i, g) in &groups {
        if *i == Interaction::Pressed {
            ui.goods_folds.group(g.0);
            ui.dirty += 1;
        }
    }
    for (i, by, index) in &browse {
        if *i != Interaction::Pressed {
            continue;
        }
        if let Some(by) = by {
            ui.goods_folds.by = by.0;
            search.clear(crate::search::GOODS);
        }
        if let Some(to) = index {
            let (long, all) = match ui.goods_folds.by {
                crate::goods_list::By::Kind => (crate::goods_list::long_by_kind(key), key.sections.len()),
                crate::goods_list::By::Chain => (crate::goods_list::long_by_chain(key), crate::goods_list::STEPS.len()),
            };
            ui.goods_folds.jump(to.0, long, all);
        }
        ui.dirty += 1;
    }
    for (i, c) in &chips {
        if *i == Interaction::Pressed && ui.markets != c.0 {
            ui.markets = c.0;
            ui.dirty += 1;
        }
    }
    // the search over the goods: the list is drawn again as the words change, and Enter opens
    // the first good found
    if search.version != *seen {
        *seen = search.version;
        ui.dirty += 1;
    }
    if search.enter == Some(crate::search::GOODS) {
        search.enter = None;
        let r = &data.r;
        let k = (tl.t.floor() as usize).min(r.ny.saturating_sub(1));
        let listed = crate::goods_list::listed(&r.goods, r, k * 12 + 11);
        let first = crate::goods_list::found_lines(&r.goods, &listed, search.of(crate::search::GOODS)).into_iter().find_map(|l| if let crate::goods_list::Line::Good(g, _) = l { Some(g) } else { None });
        if let Some(g) = first {
            ui.card.open(isostate_core::goods_groups::Set::Good(g));
            ui.good = Some(g);
            ui.dirty += 1;
        }
    }
}

pub fn button_colours(mut q: Query<(&Interaction, &mut BackgroundColor, Has<ClearAtRest>), (Changed<Interaction>, With<Hoverable>)>) {
    for (i, mut bg, clear) in &mut q {
        bg.0 = match i {
            Interaction::Pressed => BTN_DOWN,
            Interaction::Hovered => BTN_HOVER,
            Interaction::None if clear => Color::NONE,
            Interaction::None => BTN,
        };
    }
}

/// Selected tabs and the current speed are shown in the accent (the hand's ink in a game).
#[allow(clippy::too_many_arguments)]
fn active_styles(
    ui: Res<UiState>,
    tl: Res<Timeline>,
    sandbox: Option<Res<crate::sandbox::Sandbox>>,
    tabs: Query<(&RailButton, &Interaction, &Children, Entity), Without<SpeedButton>>,
    speeds: Query<(&SpeedButton, &Interaction, &Children, Entity), Without<RailButton>>,
    mut bgs: Query<&mut BackgroundColor>,
    mut cols: Query<&mut TextColor>,
    mut imgs: Query<&mut ImageNode, Without<OwnInk>>,
) {
    let accent = accent(sandbox.is_some());
    // (`muted`: a step of the speed that can go no further has its word muted)
    // (`bare`: a button that stands on the card's own paper until the pointer is on it, as the rail's do)
    let mut paint = |e: Entity, children: &Children, on: bool, muted: bool, inter: &Interaction, bare: bool| {
        if let Ok(mut bg) = bgs.get_mut(e) {
            let rest = if bare { Color::NONE } else { BTN };
            put(&mut bg, |b| &mut b.0, if on { accent } else { match inter { Interaction::Pressed => BTN_DOWN, Interaction::Hovered => BTN_HOVER, Interaction::None => rest } });
        }
        let ink = if on { Color::WHITE } else { INK };
        for c in children.iter() {
            if let Ok(mut tc) = cols.get_mut(c) {
                put(&mut tc, |t| &mut t.0, if muted { MUTED } else { ink });
            }
            if let Ok(mut im) = imgs.get_mut(c) {
                put(&mut im, |i| &mut i.color, ink);
            }
        }
    };
    for (t, i, ch, e) in &tabs {
        paint(e, ch, t.0.lit(&ui), false, i, true);
    }
    // Play is lit while the clock is stopped, so a stopped clock is plain to see
    let (slowest, fastest) = (clock::SPEEDS[0].rate, clock::SPEEDS[clock::SPEEDS.len() - 1].rate);
    for (s, i, ch, e) in &speeds {
        let end = match s {
            SpeedButton::Slower => tl.speed <= slowest + 1e-4,
            SpeedButton::Faster => tl.speed >= fastest - 1e-4,
            SpeedButton::PlayPause => false,
        };
        paint(e, ch, *s == SpeedButton::PlayPause && !tl.playing, end, i, false);
    }
}

/// The clock's words: Play or Pause, and the speed's name (muted while the clock is stopped).
fn speed_words(
    tl: Res<Timeline>,
    buttons: Query<(&SpeedButton, &Children)>,
    word: Query<Entity, With<SpeedWord>>,
    mut texts: Query<&mut Text>,
    mut cols: Query<&mut TextColor>,
) {
    let play = if tl.playing { "Pause" } else { "Play" };
    // (a step that can go no further is muted where the buttons are inked, `active_styles`)
    for (b, ch) in &buttons {
        if *b == SpeedButton::PlayPause {
            for c in ch.iter() {
                if let Ok(mut t) = texts.get_mut(c) {
                    if t.0 != play {
                        t.0 = play.to_string();
                    }
                }
            }
        }
    }
    let name = clock::speed_at(tl.speed).map_or_else(|| format!("{:.2}/s", tl.speed), |s| s.name.to_string());
    for e in &word {
        if let Ok(mut t) = texts.get_mut(e) {
            if t.0 != name {
                t.0 = name.clone();
            }
        }
        if let Ok(mut c) = cols.get_mut(e) {
            put(&mut c, |c| &mut c.0, if tl.playing { INK } else { MUTED });
        }
    }
}

/// A press on the rail, or its key, opens its page in the panel, and puts away what was clicked
/// and the good opened from it, which stood in the same place (trail.rs). A page under them comes
/// back to the front, and is not shut.
fn rail_press(item: Rail, ui: &mut UiState, picked: &mut crate::Picked) {
    let covered = picked.what.is_some() || ui.card.is_open();
    (picked.what, picked.at) = (None, None);
    ui.card = default();
    if !(covered && item.lit(ui)) {
        item.press(ui);
    }
}

fn tab_clicks(mut ui: ResMut<UiState>, mut picked: ResMut<crate::Picked>, q: Query<(&Interaction, &RailButton), Changed<Interaction>>) {
    for (i, b) in &q {
        if *i == Interaction::Pressed {
            rail_press(b.0, &mut ui, &mut picked);
        }
    }
}

fn speed_clicks(mut tl: ResMut<Timeline>, data: Res<Data>, q: Query<(&Interaction, &SpeedButton), Changed<Interaction>>) {
    for (i, s) in &q {
        if *i != Interaction::Pressed {
            continue;
        }
        match s {
            // as Space does
            SpeedButton::PlayPause => {
                if !tl.playing && tl.t >= (data.r.ny - 1) as f32 && !data.live {
                    tl.t = 0.0;
                }
                tl.playing = !tl.playing;
            }
            // as Down and Up do: a stopped clock stays stopped at its new speed
            SpeedButton::Slower => tl.speed = clock::step_speed(tl.speed, false),
            SpeedButton::Faster => tl.speed = clock::step_speed(tl.speed, true),
        }
    }
}

fn news_filter_click(mut ui: ResMut<UiState>, q: Query<&Interaction, (Changed<Interaction>, With<NewsFilter>)>) {
    for i in &q {
        if *i == Interaction::Pressed {
            ui.news = match ui.news {
                NewsShow::Major => NewsShow::All,
                NewsShow::All => NewsShow::Major,
            };
            ui.news_rows = NEWS_ROWS;
        }
    }
}

fn news_more_click(mut ui: ResMut<UiState>, q: Query<&Interaction, (Changed<Interaction>, With<NewsMore>)>) {
    for i in &q {
        if *i == Interaction::Pressed {
            ui.news_rows += NEWS_ROWS;
            ui.dirty += 1;
        }
    }
}

/// The bar under the date fills as the month goes by; it is hidden where the
/// date is a year and no month.
fn month_bar(
    tl: Res<Timeline>,
    data: Res<Data>,
    live: Option<Res<crate::live::Live>>,
    stills: Option<Res<crate::ShotPlanArgs>>,
    mut bar: Query<&mut Visibility, With<MonthBar>>,
    mut fill: Query<&mut Node, With<MonthBarFill>>,
) {
    let date = crate::shown_date(&tl, &data, live.as_deref(), stills.is_some());
    for mut v in &mut bar {
        v.set_if_neq(if date.is_some() { Visibility::Inherited } else { Visibility::Hidden });
    }
    let w = Val::Percent(date.map_or(0.0, |d| (d.part * 100.0).round()));
    for mut n in &mut fill {
        if n.width != w {
            n.width = w;
        }
    }
}

/// The last year the timeline spans, counted from the first. A replay spans all its years; a
/// game being played spans the years played and a quarter more, ten at the least (map-views.md,
/// "The graph lives on the timeline"), so that a game in 1840 fills it; a press past the present
/// still runs on, and the end of the run stays written at the timeline's end.
pub(crate) fn timeline_last(data: &crate::Data) -> usize {
    let all = data.r.ny.max(2) - 1;
    if !data.live {
        return all;
    }
    let played = data.latest() + 1;
    (played + played.div_ceil(4).max(10)).min(all + 1).max(2) - 1
}

/// How far the timeline's track stands from the left of its card, about: the card's padding,
/// the first year and the gap after it (graph.rs keeps the scale's ends there).
pub const TIMELINE_TRACK_LEFT: f32 = 66.0;

/// The year's end a press on the timeline stands for, from where the pointer
/// is across the track (`RelativeCursorPosition::normalized`, -0.5 to 0.5).
pub fn timeline_year(x: f32, last: usize) -> usize {
    ((x + 0.5).clamp(0.0, 1.0) * last as f32).round() as usize
}

/// A press on the timeline puts the clock at the year pressed. In a sandbox a
/// press ahead of the present runs on to the January of that year
/// (`Sandbox::run_to`), and one while a run on is under way moves its year;
/// elsewhere the clock goes no further than the present. While a map view is
/// on, Shift and a click holds the year a change is counted since instead
/// (map-views.md, "Time"), and leaves the clock where it is.
#[allow(clippy::too_many_arguments)]
fn timeline_drag(
    mut tl: ResMut<Timeline>,
    data: Res<Data>,
    q: Query<(&Interaction, &RelativeCursorPosition), With<TimelineTrack>>,
    mut sandbox: Option<ResMut<crate::sandbox::Sandbox>>,
    live: Option<Res<crate::live::Live>>,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut ov: ResMut<crate::overlay::MapOverlay>,
    mut playing: ResMut<crate::graph::Play>,
) {
    let shift = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    for (i, rel) in &q {
        if *i != Interaction::Pressed {
            continue;
        }
        if let Some(n) = rel.normalized {
            let k = timeline_year(n.x, timeline_last(&data));
            if shift && ov.on() {
                if mouse.just_pressed(MouseButton::Left) {
                    ov.set_since(Some(k.min(data.latest())));
                }
                continue;
            }
            // a press on the timeline stops a span playing, and the year's scenery comes
            playing.stop();
            if let (Some(sb), Some(live)) = (sandbox.as_mut(), live.as_ref()) {
                if k > data.latest() {
                    sb.run_to(&mut tl, crate::sandbox::Present::of(&data, live), k, None, time.elapsed_secs());
                    continue;
                }
            }
            tl.playing = false;
            tl.t = (k as f32).min(data.latest() as f32);
        }
    }
}

/// The pointer on the timeline: the rail thickens, and a faint dot with the date over it stands
/// where a press would put the clock (`timeline_drag`): the year's turn, as far as the island has
/// gone, or in a sandbox a run on to a year still to come.
///
/// The dot is the pointer while it is on the rail (Lexi 81: "the semi-opaque circle ... lags
/// behind the cursor"). The system draws its pointer straight away and the game's picture comes a
/// frame or two after, so anything drawn under the pointer trails it; and the dot stood at the
/// year's turn, not at the pointer. So the system's pointer is hidden over the rail and the dot
/// stands exactly where it was: nothing is left for it to trail. Where the dot cannot follow (in
/// a game, past the present, where a press goes no further) the pointer shows again.
#[allow(clippy::too_many_arguments)]
fn timeline_hover(
    data: Res<Data>,
    sandbox: Option<Res<crate::sandbox::Sandbox>>,
    track: Query<&RelativeCursorPosition, With<TimelineTrack>>,
    mut rail: Query<&mut Node, (With<TimelineRail>, Without<TimelineGhost>, Without<TimelineKnob>)>,
    mut ghost: Query<(&mut Node, &Children), (With<TimelineGhost>, Without<TimelineRail>, Without<TimelineKnob>)>,
    mut knob: Query<&mut Node, (With<TimelineKnob>, Without<TimelineRail>, Without<TimelineGhost>)>,
    kids: Query<&Children>,
    mut texts: Query<&mut Text>,
    mut cursor: Query<&mut bevy::window::CursorOptions, With<bevy::window::PrimaryWindow>>,
    mut hid: Local<bool>,
) {
    let Ok(rel) = track.single() else { return };
    let at = rel.normalized.filter(|_| rel.cursor_over());
    // the system's pointer hidden while the dot stands in its place, and shown again after
    let mut hide = |on: bool| {
        if on != *hid {
            for mut c in &mut cursor {
                c.visible = !on;
            }
            *hid = on;
        }
    };
    // the rail thickens and the knob grows a little, about the same middle line (Lexi 62)
    let h = if at.is_some() { 6.0 } else { 3.0 };
    for mut n in &mut rail {
        if n.height != Val::Px(h) {
            (n.top, n.height) = (Val::Px(RAIL_MID - 0.5 * h), Val::Px(h));
        }
    }
    let size = if at.is_some() { KNOB_HOVER } else { KNOB };
    for mut n in &mut knob {
        if n.width != Val::Px(size) {
            (n.width, n.height, n.top) = (Val::Px(size), Val::Px(size), Val::Px(RAIL_MID - 0.5 * size));
            n.margin = UiRect::left(Val::Px(-0.5 * size));
            n.border_radius = BorderRadius::all(Val::Px(0.5 * size));
        }
    }
    let Ok((mut node, ch)) = ghost.single_mut() else { return };
    let Some(n) = at else {
        if node.display != Display::None {
            node.display = Display::None;
        }
        hide(false);
        return;
    };
    let last = timeline_last(&data);
    let k = timeline_year(n.x, last);
    let latest = data.latest();
    let words = if sandbox.is_some() && k > latest {
        format!("Run on to {}", clock::month_year(clock::date(data.r.y0, k as f32)))
    } else {
        clock::month_year(clock::date(data.r.y0, k.min(latest) as f32))
    };
    let shown = k.min(if sandbox.is_some() { last } else { latest });
    put(&mut node, |d| &mut d.display, Display::Flex);
    // at the pointer where a press goes there, and else at the furthest a press goes
    let follows = shown == k;
    put(&mut node, |d| &mut d.left, Val::Percent(if follows { ((n.x + 0.5) * 100.0).clamp(0.0, 100.0) } else { shown as f32 / last as f32 * 100.0 }));
    hide(follows);
    for c in ch.iter() {
        for l in kids.get(c).into_iter().flat_map(|k| k.iter()) {
            if let Ok(mut t) = texts.get_mut(l) {
                if t.0 != words {
                    t.0 = words.clone();
                }
            }
        }
    }
}

fn timeline_knob(
    tl: Res<Timeline>,
    data: Res<Data>,
    sandbox: Option<Res<crate::sandbox::Sandbox>>,
    mut q: Query<&mut Node, (With<TimelineKnob>, Without<TimelineFill>, Without<RunOnMark>)>,
    mut fill: Query<&mut Node, (With<TimelineFill>, Without<TimelineKnob>, Without<RunOnMark>)>,
    mut mark: Query<&mut Node, (With<RunOnMark>, Without<TimelineKnob>, Without<TimelineFill>)>,
    mut end: Query<&mut Text, With<TimelineEnd>>,
) {
    let last = timeline_last(&data) as f32;
    // the right end says the year it stands for, so that 1800 sits where the scale puts it
    let words = format!("{}", data.r.y0 + last as i32);
    for mut t in &mut end {
        if t.0 != words {
            t.0 = words.clone();
        }
    }
    for mut n in &mut q {
        put(&mut n, |n| &mut n.left, Val::Percent((tl.t / last * 100.0).clamp(0.0, 100.0)));
    }
    let w = Val::Percent((data.latest() as f32 / last * 100.0).clamp(0.0, 100.0));
    for mut n in &mut fill {
        if n.width != w {
            n.width = w;
        }
    }
    // the year a run on is going to, while it goes
    let to = sandbox.and_then(|s| s.target());
    for mut n in &mut mark {
        let (display, left) = match to {
            Some(k) => (Display::Flex, Val::Percent((k as f32 / last * 100.0).clamp(0.0, 100.0))),
            None => (Display::None, n.left),
        };
        if n.display != display || n.left != left {
            n.display = display;
            n.left = left;
        }
    }
}

/// How tall the tallest tick of the news stands on the timeline, in pixels.
const NEWS_TICK_TALLEST: f32 = 16.0;

/// A tick on the timeline for a thing done by hand.
#[derive(Component)]
pub struct HandTick;

/// How many ticks of the hand the timeline holds, for a script's `print`.
pub fn hand_ticks(world: &mut World) -> usize {
    world.query_filtered::<(), With<HandTick>>().iter(world).count()
}

/// News ticks along the timeline, redrawn as a live game adds news. In a
/// sandbox each thing done by hand has a tick of its own in the hand's ink,
/// half as tall again as the tallest of the news and drawn over them.
fn timeline_ticks(mut commands: Commands, data: Res<Data>, sandbox: Option<Res<crate::sandbox::Sandbox>>, layer: Query<(Entity, Option<&Children>), With<TickLayer>>, mut drawn: Local<Option<(usize, usize, usize)>>) {
    let _frames = crate::frames::span(crate::frames::Sys::Hud);
    let r = &data.r;
    // chronicle: the marks of news already drawn can change, so the count of major items is part of the key
    // (and the span, which grows as a game goes on)
    let n = (r.header.events.len(), r.header.events.iter().filter(|e| e.major()).count(), timeline_last(&data));
    if *drawn == Some(n) {
        return;
    }
    let Ok((e, children)) = layer.single() else { return };
    *drawn = Some(n);
    if let Some(ch) = children {
        for c in ch.iter() {
            commands.entity(c).despawn();
        }
    }
    let span = n.2 as f32;
    // where the knob stands when the clock is on the item's date (`clock::news_time`)
    let at = |year: f32| ((year - r.y0 as f32 - 1.0) / span * 100.0).clamp(0.0, 100.0);
    // (a recording has no hand: what it has of kind "hand" is news like any other)
    let by_hand = |e: &&crate::replay::Event| sandbox.is_some() && e.kind == "hand";
    commands.entity(e).with_children(|track| {
        for e in r.header.events.iter().filter(|e| e.major() && !by_hand(e)) {
            let h = 6.0 + (NEWS_TICK_TALLEST - 6.0) * ((e.weight - 0.6) / 0.4).clamp(0.0, 1.0);
            track.spawn((
                Node { position_type: PositionType::Absolute, left: Val::Percent(at(e.year)), top: Val::Px(16.0 - h), width: Val::Px(2.0), height: Val::Px(h), border_radius: BorderRadius::all(Val::Px(1.0)), ..default() },
                BackgroundColor(kind_colour(&e.kind).with_alpha(0.8)),
            ));
        }
        // the hand's, after the news so that they stand over it
        let h = NEWS_TICK_TALLEST * 1.5;
        for e in r.header.events.iter().filter(by_hand) {
            track.spawn((
                HandTick,
                Node { position_type: PositionType::Absolute, left: Val::Percent(at(e.year)), top: Val::Px(16.0 - h), width: Val::Px(3.0), height: Val::Px(h), margin: UiRect::left(Val::Px(-0.5)), border_radius: BorderRadius::all(Val::Px(1.5)), ..default() },
                BackgroundColor(crate::sandbox::HAND_INK),
            ));
        }
    });
}

fn season_name(ph: f32) -> &'static str {
    match ((ph * 4.0 + 0.5).floor() as i32).rem_euclid(4) {
        0 => "Winter",
        1 => "Spring",
        2 => "Summer",
        _ => "Autumn",
    }
}

#[allow(clippy::too_many_arguments)]
fn topbar_text(
    tl: Res<Timeline>,
    data: Res<Data>,
    sm: Option<Res<crate::SeasonMats>>,
    clock: Res<crate::SeasonClock>,
    live: Option<Res<crate::live::Live>>,
    stills: Option<Res<crate::ShotPlanArgs>>,
    sandbox: Option<Res<crate::sandbox::Sandbox>>,
    mut date: Query<&mut Text, (With<DateText>, Without<FortuneSlot>, Without<CardNameText>)>,
    mut slots: Query<(&mut Text, &FortuneSlot), (Without<DateText>, Without<CardNameText>)>,
    mut name: Query<(&mut Text, &mut TextColor, Option<&Interaction>), (With<CardNameText>, Without<DateText>, Without<FortuneSlot>)>,
    naming: Option<Res<crate::naming::Naming>>,
    save_name: Option<Res<crate::naming::SaveName>>,
) {
    let r = &data.r;
    let k = (tl.t.floor() as usize).min(r.ny - 1);
    let year = r.y0 + k as i32;
    // the month and the year, where the clock stands in a month or on a year's
    // turn; the year alone after the last year (and in every still). A still of a
    // chosen season names the season, which is the phase the ground, the trees
    // and the sun are showing: the region's own (region_year.rs), so that
    // January south of the equator is summer.
    let forced = sm.as_ref().and_then(|m| m.forced);
    let s = match (forced, crate::shown_date(&tl, &data, live.as_deref(), stills.is_some())) {
        (Some(_), _) => format!("{} {}", season_name(crate::region_year::of(r).season_of(crate::season_phase(&clock, forced))), year),
        (None, Some(d)) => clock::month_year(d),
        // the turn of a year gone by, where the knob was sent: the January it stands at, as at the
        // present's turn (21 December 2026: sent to 1925, the bar said 1924, the year the map is of)
        (None, None) if stills.is_none() && clock::on_turn(tl.t) && k + 1 < r.ny => clock::month_year(clock::date(r.y0, tl.t)),
        (None, None) => format!("{year}"),
    };
    for mut t in &mut date {
        if t.0 != s {
            t.0 = s.clone();
        }
    }
    // the card's name (Lexi 106: "if you're in the free play it should say 'Simulation [name of
    // save]'"): the saved game's, the name given it or the island's (`saves::save_name`); as typed
    // while it is renamed in place
    let typed = naming.as_ref().and_then(|n| n.card_typed()).map(|t| format!("{t}|"));
    let given = save_name.as_ref().and_then(|s| s.given.clone());
    let mut title = |want: String| {
        for (mut t, mut ink, hover) in &mut name {
            if t.0 != want {
                t.0 = want.clone();
            }
            let colour = if live.is_some() && (typed.is_some() || hover.is_some_and(|h| *h != Interaction::None)) { crate::sandbox::HAND_INK } else { INK };
            if ink.0 != colour {
                ink.0 = colour;
            }
        }
    };
    // the region's figures on the clock's card are those of the year on the clock
    if sandbox.is_some() {
        title(typed.clone().unwrap_or_else(|| format!("Simulation \u{00b7} {}", crate::saves::save_name(given.as_deref(), r.header.meta.seed))));
    }
    let vals = island_figures(r, k, tl.t);
    for (mut t, slot) in &mut slots {
        if let Some(v) = vals.get(slot.0) {
            if t.0 != *v {
                t.0 = v.clone();
            }
        }
    }
}

/// The name on a sandbox's card: "Planet 7", the number that makes its planet.
pub fn island_name(seed: u64) -> String {
    format!("Planet {seed}")
}

/// How large the island's number is written on the crest, which is 32 pixels
/// across: one or two figures large, more smaller.
fn crest_number_size(number: &str) -> f32 {
    match number.chars().count() {
        0..=2 => 19.0,
        3 => 14.0,
        4 => 11.0,
        _ => 8.5,
    }
}

/// The figures on the island's card for year `k`, from the record: its
/// people, and its works standing (the record's yearly count of works).
pub fn island_figures(r: &Replay, k: usize, t: f32) -> [String; 2] {
    // (as they stood at the newest month played by the clock, as the region's card says them; a
    // year's mean of its months is a count of no one moment: 21 December 2026, an explorer read
    // 731,085 here and 736,939 on the card)
    let at = |name: &str| replay::count_at(r, name, t).or_else(|| replay::annual(r, name, k));
    let people = replay::people_at(r, t).or_else(|| replay::annual(r, "pop", k)).unwrap_or(0.0);
    let works = at("firms").unwrap_or(0.0);
    // bare numbers beside their icons
    [crate::fmt_pop(people), thousands(works.round())]
}

/// For sorting the biggest first. A number that is not a number goes last
/// rather than stopping the game.
pub fn biggest_first(a: f32, b: f32) -> std::cmp::Ordering {
    let key = |v: f32| if v.is_nan() { f32::NEG_INFINITY } else { v };
    key(b).total_cmp(&key(a))
}

pub fn money(v: f32) -> String {
    let a = v.abs();
    // switch units where rounding would carry: 999,600 is £1.00m, not £1000k
    let s = if a >= 999_500.0 { format!("\u{00a3}{:.2}m", a / 1e6) } else if a >= 9_999.5 { format!("\u{00a3}{:.0}k", a / 1e3) } else { format!("\u{00a3}{:.0}", a) };
    if v < 0.0 { format!("-{s}") } else { s }
}

/// Where a list is scrolled to after the wheel turns `dy` pixels (up is
/// positive). `asked` is where it was last asked to be and `shown` where the
/// layout could put it, which is never past the end: starting from the lesser,
/// wheeling down at the foot of the list does not pile up a distance that
/// would have to be wheeled back before the list moved again.
fn scroll_to(asked: f32, shown: f32, dy: f32) -> f32 {
    (asked.min(shown) - dy).max(0.0)
}

/// Turn the wheel over the side panel.
pub fn scroll_panel(s: &mut ScrollPosition, c: &ComputedNode, dy: f32) {
    s.0.y = scroll_to(s.0.y, c.scroll_position.y * c.inverse_scale_factor, dy);
}

/// The wheel turns a list while the pointer is over its card and the card shows.
pub fn wheel_lists(scroll: Res<AccumulatedMouseScroll>, cards: Query<(&RelativeCursorPosition, &InheritedVisibility)>, mut lists: Query<(&WheelList, &mut ScrollPosition, &ComputedNode)>) {
    let dy = match scroll.unit {
        MouseScrollUnit::Line => scroll.delta.y * 36.0,
        MouseScrollUnit::Pixel => scroll.delta.y,
    };
    if dy == 0.0 {
        return;
    }
    for (list, mut s, c) in &mut lists {
        if cards.get(list.card).is_ok_and(|(over, shown)| over.cursor_over() && shown.get()) {
            scroll_panel(&mut s, c, dy);
        }
    }
}

/// Each list's thumb stands where the list is scrolled to, and shows only while there is more of the list than its room.
pub fn scroll_thumbs(lists: Query<&ComputedNode, With<WheelList>>, mut thumbs: Query<(&ScrollThumb, &mut Node, &mut Visibility)>) {
    for (thumb, mut node, mut vis) in &mut thumbs {
        let span = lists.get(thumb.0).ok().and_then(|c| thumb_span(c.size().y, c.content_size().y, c.scroll_position.y));
        vis.set_if_neq(if span.is_some() { Visibility::Inherited } else { Visibility::Hidden });
        if let Some((top, h)) = span {
            let (top, h) = (Val::Percent(top * 100.0), Val::Percent(h * 100.0));
            if node.top != top || node.height != h {
                (node.top, node.height) = (top, h);
            }
        }
    }
}

// ------------------------------------------------------------------ panel content

#[allow(clippy::too_many_arguments)]
fn panel_rebuild(
    mut commands: Commands,
    mut ui: ResMut<UiState>,
    tl: Res<Timeline>,
    data: Res<Data>,
    font: Res<UiFont>,
    live: Option<Res<crate::live::Live>>,
    art: PanelArt,
    mut body: Query<(Entity, Option<&Children>, &mut ScrollPosition), With<PanelBody>>,
    mut title: Query<&mut Text, With<PanelTitle>>,
    head: Query<(Entity, Option<&Children>), With<PanelHead>>,
    mut last_list: Local<Option<(Tab, NewsShow)>>,
    time: Res<Time>,
    sandbox: Option<Res<crate::sandbox::Sandbox>>,
    // what the Hand and Rules tabs read, in their own files (stages 5 and 6 add to them there)
    hand: crate::hand_tab::HandParams,
    rules: crate::rulebook::RulesParams,
    search: Res<crate::search::Search>,
) {
    let _frames = crate::frames::span(crate::frames::Sys::Panel);
    let k = (tl.t.floor() as usize).min(data.r.ny - 1);
    // what in the panel goes by the month: the Markets panel month by month follows the
    // clock's month, and the news is listed again when more of it has come (the Hand
    // tab's list is made from the news, so it too)
    let month = match ui.tab {
        // (the Work half goes by the year only)
        Some(Tab::Markets) if ui.by_month && ui.markets != MarketsShow::Work => clock::series_month(tl.t),
        Some(Tab::News) | Some(Tab::Hand) => data.r.header.events.len(),
        _ => 0,
    };
    // (the card open is part of what the goods list shows: its good's row is lit)
    let card = match ui.card.here() {
        Some(isostate_core::goods_groups::Set::Good(g)) => g as u64 + 1,
        _ => 0,
    };
    let key = (ui.tab, k, ui.news, ui.dirty.wrapping_add(card << 40), month);
    if ui.built == Some(key) {
        return;
    }
    // while the clock runs, a panel whose month alone has moved on is drawn again a few times a second at most
    let now = time.elapsed_secs();
    if tl.playing && ui.built.is_some_and(|b| (b.0, b.1, b.2, b.3) == (key.0, key.1, key.2, key.3)) && now - ui.drawn_at < 0.25 {
        return;
    }
    ui.drawn_at = now;
    ui.built = Some(key);
    let Some(tab) = ui.tab else { return };
    for mut t in &mut title {
        t.0 = tab.label(ui.markets).to_string();
    }
    let Ok((be, children, mut scroll)) = body.single_mut() else { return };
    if let Some(ch) = children {
        for c in ch.iter() {
            commands.entity(c).despawn();
        }
    }
    let he = head.single().ok().map(|(he, ch)| {
        for c in ch.into_iter().flat_map(|ch| ch.iter()) {
            commands.entity(c).despawn();
        }
        he
    });
    // another panel, or another choice of news, opens at its top
    if *last_list != Some((tab, ui.news)) {
        *last_list = Some((tab, ui.news));
        scroll.0.y = 0.0;
    }
    let f = font.0.clone();
    let r = &data.r;
    let PanelArt { mut images, icons } = art;
    let mut goods_long = None;
    let accent = accent(sandbox.is_some());
    // the news of the year in progress is listed as it comes
    let in_progress = live.is_some() && k >= data.latest() && r.filled < r.ny;
    let news_to = r.y0 + k as i32 + in_progress as i32;
    // the last month that is over, or the newest before it that the run has (a month that has
    // come may wait a moment to go into the run, and the goods would have no price to show)
    let by_month = ui.by_month.then(|| replay::month_reached(r, clock::series_month(tl.t).saturating_sub(1)));
    if let (Tab::News, Some(he)) = (tab, he) {
        commands.entity(he).with_children(|p| news_head(p, &f, r, news_to, ui.news));
    }
    commands.entity(be).with_children(|p| match tab {
        Tab::News => news_panel(p, &f, r, news_to, ui.news, ui.news_rows),
        Tab::Markets => {
            let meals = region_meals(hand.told.as_deref(), live.is_some() && k >= data.latest());
            // the good whose card is open is lit in the list
            let open = match ui.card.here() {
                Some(isostate_core::goods_groups::Set::Good(g)) => Some(g),
                _ => ui.good.filter(|_| !ui.card.is_open()),
            };
            goods_long = Some(markets_panel(p, &f, &mut images, icons.as_deref(), r, k, (ui.markets, open, &ui.goods_folds, &search), by_month, accent, meals));
        }
        Tab::Hand => crate::hand_tab::panel(p, &f, r, k, &hand),
        Tab::Rules => crate::rulebook::panel(p, &f, &rules),
        Tab::Laws => crate::laws_tab::panel(p, &f, &rules),
        Tab::Towns => towns_panel(p, &f, r, k),
        // (the ideas are drawn in their own wide card, ideas_plate.rs)
        Tab::Ideas => {}
    });
    if let Some(long) = goods_long {
        ui.goods_long = long;
    }
}

/// What the side panel draws with beyond its type: the images its charts are
/// painted into, and the icons (the goods list's triangles, which the type lacks).
#[derive(bevy::ecs::system::SystemParam)]
pub struct PanelArt<'w> {
    images: ResMut<'w, Assets<Image>>,
    icons: Option<Res<'w, crate::icons::Icons>>,
}

pub fn kind_colour(kind: &str) -> Color {
    match kind {
        "discovery" | "first" => Color::srgb(0.75, 0.52, 0.12),
        "railway" | "rail_plan" => Color::srgb(0.25, 0.27, 0.32),
        "canal" | "canal_plan" => Color::srgb(0.22, 0.42, 0.52),
        "milestone" => Color::srgb(0.28, 0.55, 0.33),
        "crossing" => Color::srgb(0.16, 0.48, 0.53),
        "steep" => Color::srgb(0.48, 0.36, 0.62),
        "alarm" | "famine" | "dearth" => Color::srgb(0.70, 0.25, 0.22),
        "harvest" => Color::srgb(0.62, 0.56, 0.24),
        "town" | "region" => Color::srgb(0.55, 0.40, 0.23),
        "emigration" => Color::srgb(0.30, 0.34, 0.56),
        // what the hand did in a sandbox, in its ink
        "hand" => crate::sandbox::HAND_INK,
        // an edit the game refused, or a name that could not be kept (`Toasts::say`)
        "orders_refused" => Color::srgb(0.70, 0.25, 0.22),
        // a note kept at the window (note.rs)
        "note" => crate::note::NOTE_INK,
        // the view following a train or an animal (follow.rs)
        "follow" => Color::srgb(0.24, 0.42, 0.58),
        _ => Color::srgb(0.45, 0.45, 0.45),
    }
}

pub fn kind_label(kind: &str) -> &'static str {
    match kind {
        "discovery" => "Invention",
        "first" => "First output",
        "railway" => "Railway",
        "rail_plan" => "Railway scheme",
        "canal" => "Canal",
        "canal_plan" => "Canal scheme",
        "milestone" => "Milestone",
        "crossing" => "Turning point",
        "steep" => "Markets",
        "alarm" => "Hard times",
        "verdict" => "In hindsight",
        "famine" => "Hunger",
        "harvest" => "Harvest",
        "dearth" => "Dearth",
        "town" => "New town",
        "region" => "Town and country",
        "closure" => "Closure",
        "emigration" => "Emigration",
        "state" => "The state",
        "hand" => "By hand",
        "orders_refused" => "Not done",
        "note" => "Your note",
        "follow" => "The view",
        "game" => "The game",
        _ => "News",
    }
}

/// An edit's line as a toast says it, under the head "By hand": a fragment a person would say.
/// The core's line ("By hand: Rent dividend, none to 25%") is kept as it is in the news, and the
/// toasts know an edit's own toast from its news by it; here "By hand" goes, since the head says
/// it, and a change from one figure to another reads "Rent dividend changed from none to 25%". A
/// line of another shape is only given its capital.
pub fn spoken(title: &str) -> String {
    let Some(rest) = title.strip_prefix("By hand: ") else { return title.to_string() };
    let changed = rest.rfind(", ").and_then(|at| {
        let (what, change) = (&rest[..at], &rest[at + 2..]);
        let (from, _) = change.split_once(" to ")?;
        (!from.is_empty() && !from.contains(' ')).then(|| format!("{what} changed from {change}"))
    });
    let line = changed.unwrap_or_else(|| rest.to_string());
    let mut c = line.chars();
    c.next().map_or(line.clone(), |first| first.to_uppercase().chain(c).collect())
}

fn chip(p: &mut ChildSpawnerCommands, c: Color) {
    p.spawn((Node { width: Val::Px(9.0), height: Val::Px(9.0), margin: UiRect::top(Val::Px(5.0)), border_radius: BorderRadius::all(Val::Px(5.0)), flex_shrink: 0.0, ..default() }, BackgroundColor(c)));
}

pub fn small_button<B: Bundle>(p: &mut ChildSpawnerCommands, f: &Handle<Font>, label: &str, marker: B) {
    p.spawn((button_node(10.0, 4.0), BackgroundColor(BTN), Interaction::default(), FocusPolicy::Block, Hoverable, marker)).with_children(|b| {
        b.spawn(text(f, label, 13.0, INK));
    });
}

/// What the foot of the news list says when there is more than it lists.
fn news_foot(listed: usize, n: usize) -> Option<String> {
    (n > listed).then(|| format!("The newest {listed} of {n} are listed."))
}

/// How many townsfolk make a town a city (Lexi 54: "Towns should be able to grow into cities").
/// The simulation grows the island's first city after 1900 (docs/BACKLOG.md, "No town was a city":
/// before it the largest town held about 70,000 in 2050); a town past this many is called one on
/// the map and in the Towns tab.
pub const CITY_TOWNSFOLK: f32 = 50_000.0;

/// Whether a town of so many townsfolk is a city.
pub fn is_city(townsfolk: f32) -> bool {
    townsfolk >= CITY_TOWNSFOLK
}

/// A row of the Towns tab: the town.
#[derive(Component)]
pub struct TownRow(pub usize);

/// The towns standing in year `k`, biggest first, with their people.
pub fn towns_by_size(r: &Replay, k: usize) -> Vec<(usize, f32)> {
    let nt = r.n_towns;
    let mut v: Vec<(usize, f32)> = (0..nt.min(r.header.towns.len()))
        .filter(|&t| r.town_active.get(k * nt + t).is_some_and(|&a| a != 0))
        .map(|t| (t, r.town_pop.get(k * nt + t).copied().unwrap_or(0.0)))
        .collect();
    v.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    v
}

/// A small muted "How to read it" whose tooltip holds the sentences that explain a chart or a list
/// (docs/designs/screens.md: a term and a number on a panel, sentences in tooltips).
pub fn how_to_read(p: &mut ChildSpawnerCommands, f: &Handle<Font>, says: &str) {
    let tip = crate::tips::Tip::new("How to read it", crate::tips::TipBody { term: "How to read it".to_string(), says: crate::words::glossary().pieces(says, None), ..default() });
    p.spawn((text(f, "How to read it", 12.0, MUTED), tip));
}

/// A small badge on a panel, a term whose sentence is in its tooltip ("Past year").
pub fn badge(p: &mut ChildSpawnerCommands, f: &Handle<Font>, label: &str, says: &str) {
    let tip = crate::tips::Tip::new(label, crate::tips::TipBody { term: label.to_string(), says: crate::words::glossary().pieces(says, None), ..default() });
    p.spawn((Node { padding: UiRect::axes(Val::Px(7.0), Val::Px(1.0)), border_radius: BorderRadius::all(Val::Px(8.0)), align_self: AlignSelf::Start, ..default() }, BackgroundColor(PAPER_2), tip)).with_children(|b| {
        b.spawn(text(f, label, 11.5, MUTED));
    });
}

/// The Towns tab's How to read it, and the tooltips of a row's two figures.
pub const TOWNS_READ: &str = "The biggest market area first. Click one to open its page and light it on the map; Go there on its page takes the view to it.";
pub const IN_TOWN_SAYS: &str = "The people living on the town's own ground.";
pub const AREA_SAYS: &str = "Everyone who buys and sells at its market, the town and its country. A new town's is its district on the day it is founded: nobody moves.";

/// Every town standing in the year on the clock, biggest first (Lexi 14: "an easily accessible
/// list of towns, clicking on a town should bring up the info and highlight it, double clicking it
/// should take you to it on the map").
fn towns_panel(p: &mut ChildSpawnerCommands, f: &Handle<Font>, r: &Replay, k: usize) {
    let towns = towns_by_size(r, k);
    let year = r.y0 + k as i32;
    p.spawn(Node { justify_content: JustifyContent::SpaceBetween, ..default() }).with_children(|row| {
        // (each town's two figures: the people on its own ground, and its market area's, by which
        // the list is ordered; a new town's market area is its district on the day it is founded)
        row.spawn(text(f, &format!("{} towns \u{00b7} {year} \u{00b7} in town, in market area", towns.len()), 13.0, MUTED));
        how_to_read(row, f, TOWNS_READ);
    });
    for (rank, (t, people)) in towns.into_iter().enumerate() {
        let town = &r.header.towns[t];
        p.spawn((
            Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Baseline, column_gap: Val::Px(10.0), padding: UiRect::axes(Val::Px(8.0), Val::Px(5.0)), border: UiRect::bottom(Val::Px(1.0)), border_radius: BorderRadius::all(Val::Px(6.0)), ..default() },
            BorderColor::all(RULE),
            BackgroundColor(Color::NONE),
            Interaction::default(),
            FocusPolicy::Block,
            TownRow(t),
        ))
        .with_children(|row| {
            row.spawn(Node { column_gap: Val::Px(8.0), align_items: AlignItems::Baseline, flex_shrink: 1.0, ..default() }).with_children(|l| {
                l.spawn(text(f, &format!("{}", rank + 1), 12.0, MUTED));
                l.spawn(text(f, &town.name, 15.5, INK));
                if is_city(r.town_urban.get(k * r.n_towns + t).copied().unwrap_or(0.0)) {
                    l.spawn(text(f, "city", 12.0, INK));
                }
                if town.founded > r.y0 {
                    l.spawn(text(f, &format!("since {}", town.founded), 12.0, MUTED));
                }
            });
            let urban = r.town_urban.get(k * r.n_towns + t).copied().unwrap_or(0.0);
            row.spawn(Node { column_gap: Val::Px(10.0), align_items: AlignItems::Baseline, flex_shrink: 0.0, ..default() }).with_children(|n| {
                let tip = crate::tips::Tip::new(format!("{} in town", town.name), crate::tips::TipBody { term: town.name.clone(), value: Some(format!("{} in town", thousands(urban))), says: crate::words::plain(IN_TOWN_SAYS), small: true, spark: Some(crate::spark::Spark::one(crate::spark::Src::Town(t, crate::spark::TownOf::Dwellers))), ..default() });
                n.spawn((text(f, &format!("{} in town", short_count(urban)), 12.0, MUTED), tip));
                let tip = crate::tips::Tip::new(format!("{} people", town.name), crate::tips::TipBody { term: town.name.clone(), value: Some(format!("{} in its market area", thousands(people))), says: crate::words::plain(AREA_SAYS), small: true, spark: Some(crate::spark::Spark::one(crate::spark::Src::Town(t, crate::spark::TownOf::People))), ..default() });
                n.spawn((text(f, &short_count(people), 13.0, INK), tip));
            });
        });
    }
}

/// The Towns tab's rows: the town picked is lit, and a click picks a town (its page opens and it
/// is lit on the map).
#[allow(deprecated)]
fn town_rows(mut rows: Query<(&Interaction, &TownRow, &mut BackgroundColor)>, changed: Query<(&Interaction, &TownRow), Changed<Interaction>>, mut picked: ResMut<crate::Picked>) {
    // (the town's page opens over the list, so the list is not clicked twice: Go there on the page
    // takes the view to it, main.rs)
    for (i, row) in &changed {
        if *i == Interaction::Pressed {
            (picked.what, picked.at) = (Some(crate::Pick::Town(row.0)), None);
        }
    }
    for (i, row, mut bg) in &mut rows {
        let want = match i {
            _ if picked.what == Some(crate::Pick::Town(row.0)) => BTN_DOWN,
            Interaction::None => Color::NONE,
            _ => PAPER_2,
        };
        if bg.0 != want {
            bg.0 = want;
        }
    }
}

/// Whether a piece of news is among those `show` lists.
fn news_wanted(e: &replay::Event, show: NewsShow) -> bool {
    match show {
        NewsShow::Major => e.major(),
        NewsShow::All => true,
    }
}

/// How many pieces of news `show` lists up to the end of `year`.
fn news_count(r: &Replay, year: i32, show: NewsShow) -> usize {
    r.header.events.iter().filter(|e| (e.year.floor() as i32) <= year && news_wanted(e, show)).count()
}

/// The news's count and its filter, above the list and still while it scrolls (Lexi 51).
fn news_head(p: &mut ChildSpawnerCommands, f: &Handle<Font>, r: &Replay, year: i32, show: NewsShow) {
    let n = news_count(r, year, show);
    p.spawn(Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, margin: UiRect::bottom(Val::Px(4.0)), ..default() }).with_children(|row| {
        row.spawn(text(f, &format!("{n} {} up to {year}", if n == 1 { "item" } else { "items" }), 13.0, MUTED));
        let label = match show {
            NewsShow::Major => "Showing major",
            NewsShow::All => "Showing all",
        };
        row.spawn(Node { column_gap: Val::Px(4.0), ..default() }).with_children(|b| {
            // the whole game told on a page of its own (chronicle_page.rs)
            small_button(b, f, "Chronicle", crate::chronicle_page::OpenChronicle);
            small_button(b, f, label, NewsFilter);
        });
    });
}

/// The news up to the end of `year`, newest first. A piece about a place is a
/// button: pressed, it takes the view there and opens the note on it, as a
/// row of the Hand tab does (`hand_tab::HandRow`; Lexi 3).
fn news_panel(p: &mut ChildSpawnerCommands, f: &Handle<Font>, r: &Replay, year: i32, show: NewsShow, rows: usize) {
    let wanted = |e: &replay::Event| news_wanted(e, show);
    let n = news_count(r, year, show);
    let mut shown = 0;
    for e in r.header.events.iter().rev() {
        if (e.year.floor() as i32) > year || !wanted(e) {
            continue;
        }
        if shown >= rows {
            break;
        }
        shown += 1;
        let at = e.cell.and_then(|c| usize::try_from(c).ok()).filter(|&c| c < r.n);
        let mut row = p.spawn((
            Node { column_gap: Val::Px(9.0), padding: UiRect::new(Val::Px(4.0), Val::Px(4.0), Val::Px(4.0), Val::Px(4.0)), border: UiRect::bottom(Val::Px(1.0)), border_radius: BorderRadius::all(Val::Px(6.0)), ..default() },
            BorderColor::all(RULE),
            BackgroundColor(Color::NONE),
        ));
        if let Some(c) = at {
            row.insert((Interaction::default(), FocusPolicy::Block, crate::hand_tab::HandRow(c)));
        }
        row.with_children(|row| {
                let (colour, label) = (kind_colour(&e.kind), kind_label(&e.kind));
                chip(row, colour);
                row.spawn(Node { flex_direction: FlexDirection::Column, flex_shrink: 1.0, ..default() }).with_children(|col| {
                    col.spawn(text(f, &format!("{}  \u{00b7}  {}", label, clock::news_month(e.year)), 12.0, colour));
                    col.spawn(text(f, &e.title, 15.5, INK));
                    if !e.text.is_empty() {
                        col.spawn(text(f, &e.text, 12.5, MUTED));
                    }
                });
            });
    }
    if shown == 0 {
        p.spawn(text(f, "Nothing yet. Press play.", 14.0, MUTED));
    }
    // the list stops somewhere: say where, and offer the rest
    if let Some(foot) = news_foot(shown, n) {
        p.spawn(Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, margin: UiRect::vertical(Val::Px(6.0)), ..default() }).with_children(|row| {
            row.spawn(text(f, &foot, 13.0, MUTED));
            small_button(row, f, "Show more", NewsMore);
        });
    }
}

/// A whole number with commas: 12,340.
pub fn thousands(v: f32) -> String {
    let digits = format!("{:.0}", v.abs());
    let mut out = String::new();
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    if v < 0.0 { format!("-{out}") } else { out }
}

/// A count in the few characters there are beside a chart: 37, 1,204, 412k, 1.2m.
fn short_count(v: f32) -> String {
    if v >= 999_500.0 { format!("{:.1}m", v / 1e6) } else if v >= 9_999.5 { format!("{:.0}k", v / 1e3) } else { thousands(v) }
}

/// Room for a chart inside the side panel.
const CHART_W: f32 = 342.0;

/// The inspector has the latest month only. An earlier year or a
/// recording can still show the charts, but has no such reading.
fn region_meals(answers: Option<&crate::inspector::Answers>, live_now: bool) -> Option<&isostate_core::inspect::Group> {
    use isostate_core::inspect::{FOOD_EATEN, Thing};
    if !live_now {
        return None;
    }
    let told = answers?.get(Thing::Island)?.as_ref().ok()?;
    told.groups.iter().find(|g| g.name == FOOD_EATEN)
}

fn meals_row(p: &mut ChildSpawnerCommands, f: &Handle<Font>, meals: &isostate_core::inspect::Group) {
    let Some(((_, date), shares)) = meals.rows.split_first() else { return };
    let (shares, hunger) = match shares.split_last() {
        Some(((label, value), rest)) if label == isostate_core::inspect::BELOW_RATION => (rest, Some(value)),
        _ => (shares, None),
    };
    p.spawn(Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(2.0), margin: UiRect::vertical(Val::Px(4.0)), flex_shrink: 0.0, ..default() }).with_children(|c| {
        c.spawn(Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Baseline, ..default() }).with_children(|h| {
            h.spawn(text(f, &meals.name, 16.0, INK));
            h.spawn(text(f, date, 14.0, MUTED));
        });
        let split = shares.iter().position(|(key, _)| key == isostate_core::inspect::FOOD_VARIETY).unwrap_or(shares.len());
        let (rations, variety) = shares.split_at(split);
        for (caption, figures) in [
            ("Share of a ration, workers then owners", rations),
            ("Share of food beyond the staple", variety),
        ] {
            if figures.is_empty() { continue; }
            c.spawn(text(f, caption, 13.0, MUTED));
            c.spawn((Node { padding: UiRect::vertical(Val::Px(3.0)), border_radius: BorderRadius::all(Val::Px(7.0)), ..default() }, BackgroundColor(PAPER_2))).with_children(|row| {
                for (_, percent) in figures {
                    row.spawn(Node { width: Val::Percent(100.0 / figures.len() as f32), justify_content: JustifyContent::Center, ..default() })
                        .with_children(|cell| { cell.spawn(text(f, percent, 15.0, INK)); });
                }
            });
        }
        if let Some(line) = hunger {
            c.spawn(text(f, line, 13.0, MUTED));
        }
    });
}

/// The island as a whole, a chart each: its people, what a wage buys, what is
/// made a head, how many live in towns, the railway and the works.
fn island_charts(p: &mut ChildSpawnerCommands, f: &Handle<Font>, images: &mut Assets<Image>, r: &Replay, k: usize, by_month: Option<usize>, accent: Color) {
    let year = r.y0 + k as i32;
    let span = by_month.map(|m| MonthSpan::of(r, m));
    match &span {
        Some(sp) => p.spawn(text(f, &format!("The charts show five years by month. The marker is at {}.", sp.marked()), 13.0, MUTED)),
        None => p.spawn(text(f, &format!("The charts show each year. The marker is at {year}."), 13.0, MUTED)),
    };
    let acc = accent.to_srgba().to_u8_array();
    let pct = |v: f32| format!("{:.0}%", v * 100.0);
    let plain = |v: f32| format!("{v:.2}");
    let km = |v: f32| format!("{} km", thousands(v));
    let people = |v: f32| thousands(v);
    type Fig<'a> = &'a dyn Fn(f32) -> String;
    let pounds = |v: f32| money(v);
    let rows: [(&str, &str, Fig, Fig); 7] = [
        ("pop", "People", &people, &short_count),
        ("real_wage", "What a wage buys (1750 = 1)", &plain, &plain),
        // what is made, linked, a head (docs/rules/gauges.md): only in a run that keeps it
        ("made_linked", "What is made a head (1750 = 1)", &plain, &plain),
        ("urban_share", "Living in towns", &pct, &pct),
        ("rail_km", "Railway", &km, &short_count),
        ("firms", "Works and shops", &people, &short_count),
        // (the island's money: a rule of money set by hand shows here first, docs/designs/sandbox.md at v0.6.0 6.6)
        ("money", "The region's money", &pounds, &pounds),
    ];
    // what a wage buys is the linked wage over its 1750 figure (the chained one in a run without
    // it); a run with neither (an older record, or `linked.enabled` and `engel.enabled` both off) keeps the fixed
    // basket of 1750, and says so
    let chained = crate::work_charts::true_wage(r, span.as_ref().map(|sp| (sp.first, sp.n)));
    let made = crate::work_charts::made_a_head(r, span.as_ref().map(|sp| (sp.first, sp.n)));
    for (name, label, now, side) in rows {
        let (vals, mark, first_year) = match &span {
            Some(sp) => (sp.values(r, name), sp.mark, sp.first_year),
            None => (replay::yearly(r, name), k, r.y0),
        };
        let (vals, label) = match (name, &chained) {
            ("real_wage", Some(c)) => (c.clone(), label),
            ("real_wage", None) => (vals, "What a wage buys of 1750's basket"),
            ("made_linked", _) => (made.clone().unwrap_or_default(), label),
            _ => (vals, label),
        };
        if !vals.iter().any(|v| v.is_finite()) {
            continue;
        }
        p.spawn(Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(3.0), margin: UiRect::top(Val::Px(8.0)), ..default() }).with_children(|col| {
            col.spawn(Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Baseline, padding: UiRect::right(Val::Px(4.0)), ..default() }).with_children(|row| {
                row.spawn(text(f, label, 15.0, INK));
                // a count that stands at a moment is said as it stood after the newest month of the
                // year, as the region's card says it; the chart's line keeps the years' means
                let stock = span.is_none() && matches!(name, "firms" | "rail_km");
                let at = match name {
                    // the people as the region's card counts them, at the turn after the year
                    "pop" if span.is_none() => replay::people_at(r, k as f32),
                    _ if stock => replay::year_newest(r, name, k),
                    _ => vals.get(mark).copied(),
                };
                row.spawn(text(f, &at.filter(|v| v.is_finite()).map(now).unwrap_or_default(), 15.0, INK));
            });
            let c = crate::chart::Chart { width: CHART_W, height: 58.0, line: &vals, second: None, accent: [acc[0], acc[1], acc[2]], mark, years: vals.len(), first_year, months: span.is_some() };
            crate::chart::spawn(col, f, images, &c, side, side);
        });
    }
    // ages (docs/rules/people.md): the people by age in the year on the clock
    crate::ages_chart::spawn(p, f, images, r, k);
    // state (docs/rules/state.md): the rate on pay, schools and pensions, from 1900
    crate::purse_chart::spawn(p, f, images, r, k);
}

/// Five years of months along the bottom of a chart: the four calendar years
/// before the marked month's and that year itself, the months still to come
/// left bare.
pub struct MonthSpan {
    /// the place in the run of the first month shown (a January)
    pub first: usize,
    /// how many months are shown
    pub n: usize,
    /// the marked month, counted from the first shown: the last month over when the clock stands where it does
    pub mark: usize,
    pub first_year: i32,
}

impl MonthSpan {
    /// The span for a marked month `m`, given as its place in the run (0 is the first January).
    pub fn of(r: &Replay, m: usize) -> MonthSpan {
        let m = m.min(r.series_len.saturating_sub(1));
        let first = (m / 12).saturating_sub(4) * 12;
        MonthSpan { first, n: 60.min(r.series_len.saturating_sub(first)), mark: m - first, first_year: r.y0 + (first / 12) as i32 }
    }

    pub fn values(&self, r: &Replay, name: &str) -> Vec<f32> {
        replay::monthly(r, name, self.first, self.n)
    }

    /// "March 1784".
    pub fn marked(&self) -> String {
        format!("{} {}", clock::MONTHS[self.mark % 12], self.first_year + (self.mark / 12) as i32)
    }
}

/// Leave out the prices of the years before any of a good was made, year by
/// year from the first: they are prices nothing was sold at. A run that does
/// not hold what was made (`made` empty) keeps them all.
pub(crate) fn unsold_until_made(price: &mut [f32], made: &[f32]) {
    if made.is_empty() {
        return;
    }
    let first = made.iter().position(|v| v.is_finite() && *v > 0.0).unwrap_or(price.len());
    for p in price.iter_mut().take(first) {
        *p = f32::NAN;
    }
}

/// `by_month` is the marked month's place in the run when the panel goes month
/// by month; `(show, open, folds)` say which half shows, the good whose history
/// is open and the goods list's sections and groups opened. Whether the goods
/// list is past its fold, as drawn (`goods_list::FOLD_AT`).
#[allow(clippy::too_many_arguments)]
fn markets_panel(p: &mut ChildSpawnerCommands, f: &Handle<Font>, images: &mut Assets<Image>, icons: Option<&crate::icons::Icons>, r: &Replay, k: usize, (show, open, folds, search): (MarketsShow, Option<usize>, &crate::goods_list::Folds, &crate::search::Search), by_month: Option<usize>, accent: Color, meals: Option<&isostate_core::inspect::Group>) -> bool {
    // three pages, each a button on the rail: the goods, the region's people, its money and work;
    // the first two either by the year or by the month (the Work half's figures are whole years')
    if show != MarketsShow::Work {
        p.spawn(Node { column_gap: Val::Px(5.0), margin: UiRect::bottom(Val::Px(2.0)), align_items: AlignItems::Center, justify_content: JustifyContent::End, ..default() }).with_children(|row| {
            for (label, months) in [("By year", false), ("By month", true)] {
                crate::ui::chip_button(row, f, label, months == by_month.is_some(), accent, MonthsChip(months));
            }
        });
    }
    match show {
        MarketsShow::Island => {
            // the wage card stands first (wage_card.rs)
            crate::wage_card::card(p, f, images, r, k, None);
            if let Some(meals) = meals {
                meals_row(p, f, meals);
            }
            island_charts(p, f, images, r, k, by_month, accent);
            return false;
        }
        MarketsShow::Work => {
            // pay by class is drawn at the game's dials
            crate::work_charts::panel(p, f, images, r, k, crate::work_charts::Dials::default());
            return false;
        }
        MarketsShow::Prices => {}
    }
    // the goods by goods group or by the chain, or as a search finds them (goods_list.rs); a
    // good's history is in its row's tooltips (spark.rs)
    let book = &r.goods;
    let prices = crate::goods_list::prices(book, r);
    let cx = crate::goods_list::Ctx { f, icons, r, book, k, by_month, prices: &prices, accent };
    let long = crate::goods_list::draw(p, &cx, folds, open, search);
    // what investors are building now
    let year = r.y0 + k as i32;
    let mut by_method: std::collections::BTreeMap<usize, (usize, f32)> = Default::default();
    for firm in &r.header.firms {
        if firm.born > year - 5 && firm.born <= year {
            let roi = firm.reason.as_ref().and_then(|v| v.get("roi")).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
            let e = by_method.entry(firm.method).or_default();
            e.0 += 1;
            e.1 += roi;
        }
    }
    let mut rows: Vec<(usize, usize, f32)> = by_method.into_iter().map(|(m, (n, s))| (m, n, s / n.max(1) as f32)).collect();
    rows.sort_by(|a, b| biggest_first(a.2, b.2));
    p.spawn((text(f, "What investors are building", 17.0, INK), Node { margin: UiRect::top(Val::Px(14.0)), ..default() }));
    p.spawn(text(f, &format!("New works since {}, with the return their backers expected.", year - 4), 13.0, MUTED));
    if rows.is_empty() {
        p.spawn(text(f, "No new works in the last five years.", 14.0, MUTED));
    }
    let kinds = rows.len();
    p.spawn(Node { flex_direction: FlexDirection::Column, flex_shrink: 0.0, ..default() }).with_children(|p| {
        for (m, n, roi) in rows.into_iter().take(INVESTOR_ROWS) {
            let ml = &r.header.methods[m].label;
            p.spawn(Node { justify_content: JustifyContent::SpaceBetween, column_gap: Val::Px(8.0), padding: UiRect::vertical(Val::Px(2.0)), ..default() }).with_children(|row| {
                row.spawn((text(f, &format!("{ml}  \u{00d7}{n}"), 14.0, INK), TextLayout::default().with_no_wrap()));
                row.spawn((text(f, &return_words(roi), 14.0, INK), TextLayout::default().with_no_wrap(), Node { flex_shrink: 0.0, ..default() }));
            });
        }
    });
    // the list stops somewhere: say where
    if let Some(foot) = investors_foot(kinds) {
        p.spawn(text(f, &foot, 13.0, MUTED));
    }
    long
}

/// The width the side panel's list gives its rows: the card, less its padding and the room kept for the thumb.
pub const GOODS_W: f32 = 380.0 - 16.0 - 10.0 - THUMB_ROOM;

/// A founders' expected return as the list writes it: per cent a year, and past ten times its
/// cost a year as the multiple it is, "307× its cost a year", the number first so as not to read as the count beside it (21 December 2026: "30670% a year" read as a
/// rate). The figure is the founders' own (`firms::site_roi`: a year's margin at 85% of capacity
/// over the plant's cost at last year's prices of the plant's goods), whatever it is.
pub fn return_words(roi: f32) -> String {
    if roi >= 10.0 {
        format!("{}\u{00d7} its cost a year", crate::ui::thousands(roi.round()))
    } else {
        format!("{:.0}% a year", roi * 100.0)
    }
}

/// How many kinds of new works "What investors are building" lists.
const INVESTOR_ROWS: usize = 10;

/// What the foot of "What investors are building" says when there are more kinds of new works than it lists.
fn investors_foot(kinds: usize) -> Option<String> {
    (kinds > INVESTOR_ROWS).then(|| format!("The {} kinds with the best returns, of {kinds} built.", crate::ui::number_word(INVESTOR_ROWS)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_return_of_many_times_its_cost_reads_as_a_multiple() {
        assert_eq!(return_words(0.24), "24% a year");
        assert_eq!(return_words(9.5), "950% a year");
        assert_eq!(return_words(306.7), "307\u{00d7} its cost a year");
        assert_eq!(return_words(1234.0), "1,234\u{00d7} its cost a year");
    }

    #[test]
    fn the_live_meal_reading_stays_out_of_the_past() {
        use isostate_core::inspect::{FOOD_EATEN, Group, Thing, Told};
        let mut answers = crate::inspector::Answers::default();
        assert!(region_meals(Some(&answers), true).is_none());
        let group = Group { name: FOOD_EATEN.into(), rows: vec![("Month".into(), "December 1750".into()), ("Workers".into(), "107.5%".into())] };
        answers.keep(Thing::Island, Ok(Told { groups: vec![group.clone()], ..default() }));
        assert_eq!(region_meals(Some(&answers), true), Some(&group));
        assert!(region_meals(Some(&answers), false).is_none());
        answers.forget();
        assert!(region_meals(Some(&answers), true).is_none());
    }

    /// The help card's lines keep the glossary's rules for a card: twelve words a sentence at
    /// most, none of the words kept out.
    #[test]
    fn the_help_cards_lines_keep_to_twelve_words() {
        for text in [HELP_SANDBOX, HELP_RUN_ON, HELP_RENAME, HELP_FOOT, HELP_FOOT_NO_TOOLS] {
            assert_eq!(crate::words::kept_out_in(text), Vec::<&str>::new(), "{text}");
            for sentence in crate::words::sentences(text) {
                assert!(sentence.split_whitespace().count() <= 12, "{sentence}");
            }
        }
    }

    #[test]
    fn a_lines_costs_and_pays_are_found_and_nothing_else() {
        let kinds = |s: &str| money_pieces(s).into_iter().filter_map(|(p, k)| k.map(|k| (p, k))).collect::<Vec<_>>();
        // the posting card's line: a cost and a pay
        assert_eq!(kinds("a works at Oakpit would cost about \u{00a3}39 and earn about \u{00a3}19 a year; Henry was apprenticed in it"), vec![("\u{00a3}39".to_string(), true), ("\u{00a3}19".to_string(), false)]);
        // a price before its words, and a return as a share
        assert_eq!(kinds("\u{00a3}351 to build, about 9% a year at today's prices"), vec![("\u{00a3}351".to_string(), true), ("9%".to_string(), false)]);
        assert_eq!(kinds("Brickworks here: it costs 622, paid by hand, and should return 42% a year."), vec![("622".to_string(), true), ("42%".to_string(), false)]);
        assert_eq!(kinds("\u{00a3}900 for the freehold, 25 years' rent."), vec![("\u{00a3}900".to_string(), true)]);
        // a figure that is neither, and the line put back together as it was
        assert!(kinds("Linbank 7,100 people in 1791").is_empty());
        let s = "would cost about \u{00a3}39 and earn about \u{00a3}19 a year";
        assert_eq!(money_pieces(s).into_iter().map(|(p, _)| p).collect::<String>(), s);
    }

    #[test]
    fn a_sailing_is_news_of_its_own_kind() {
        // the people's rule files "emigration" under the game's rules (core/peopling.rs);
        // until 12 November 2026 it was listed as grey "News" here
        assert_eq!(kind_label("emigration"), "Emigration");
        assert_ne!(kind_colour("emigration"), kind_colour("no such kind"));
    }

    #[test]
    fn the_news_says_how_much_it_lists() {
        assert_eq!(news_foot(120, 973).as_deref(), Some("The newest 120 of 973 are listed."));
        assert_eq!(news_foot(240, 973).as_deref(), Some("The newest 240 of 973 are listed."));
        // everything listed: nothing to say, and no button
        assert_eq!(news_foot(88, 88), None);
        assert_eq!(news_foot(0, 0), None);
    }

    #[test]
    fn the_wheel_moves_the_list_at_once_from_its_foot() {
        // a list 10,860 pixels long, wheeled far past its foot
        let mut asked = 0.0;
        for _ in 0..400 {
            asked = scroll_to(asked, asked.min(10_860.0), -36.0);
        }
        // one step past the end at most, however long the wheel turned
        assert_eq!(asked, 10_896.0);
        // one step up shows on screen at once
        let up = scroll_to(asked, 10_860.0, 36.0);
        assert_eq!(up, 10_824.0);
        // and it stops at the top
        assert_eq!(scroll_to(20.0, 20.0, 36.0), 0.0);
    }

    #[test]
    fn sorting_the_biggest_first_survives_a_number_that_is_not_one() {
        let mut v = vec![(0, 3.0), (1, f32::NAN), (2, 12.5), (3, 0.0), (4, f32::INFINITY), (5, -1.0)];
        v.sort_by(|a, b| biggest_first(a.1, b.1));
        let order: Vec<usize> = v.iter().map(|x| x.0).collect();
        assert_eq!(order, [4, 2, 0, 3, 5, 1]);
    }

    #[test]
    fn the_thumb_shows_how_much_of_a_list_shows_and_where() {
        // all of it shows, or all but half a pixel: no thumb
        assert_eq!(thumb_span(500.0, 400.0, 0.0), None);
        assert_eq!(thumb_span(500.0, 500.4, 0.0), None);
        // a list twice its room: a thumb half the room, at the top, then at the foot
        assert_eq!(thumb_span(500.0, 1000.0, 0.0), Some((0.0, 0.5)));
        assert_eq!(thumb_span(500.0, 1000.0, 500.0), Some((0.5, 0.5)));
        // scrolled past the foot (the wheel can ask a step too far) it stays at the foot
        assert_eq!(thumb_span(500.0, 1000.0, 900.0), Some((0.5, 0.5)));
        // a very long list keeps a thumb that can be seen
        let (top, h) = thumb_span(500.0, 100_000.0, 99_500.0).unwrap();
        assert_eq!(h, 0.06);
        assert!((top - 0.94).abs() < 1e-6);
        // a list with no room yet (the first frame) has none
        assert_eq!(thumb_span(0.0, 300.0, 0.0), None);
    }

    #[test]
    fn a_goods_history_begins_where_its_making_does() {
        let nan = f32::NAN;
        // town gas: nothing made for two years, then some, then a year when every gasworks stood idle
        let mut price = vec![2.4, 2.5, 3.1, 2.9, 3.0];
        unsold_until_made(&mut price, &[0.0, nan, 4.0, 0.0, 5.0]);
        assert!(price[0].is_nan() && price[1].is_nan());
        assert_eq!(price[2..], [3.1, 2.9, 3.0]);
        // never made: no line at all; a record without what was made: every price kept
        let mut never = vec![1.0, 1.0];
        unsold_until_made(&mut never, &[0.0, 0.0]);
        assert!(never.iter().all(|p| p.is_nan()));
        let mut kept = vec![1.0, 2.0];
        unsold_until_made(&mut kept, &[]);
        assert_eq!(kept, [1.0, 2.0]);
    }

    #[test]
    fn the_investors_list_says_where_it_stops() {
        assert_eq!(investors_foot(0), None);
        assert_eq!(investors_foot(INVESTOR_ROWS), None);
        assert_eq!(investors_foot(18).as_deref(), Some("The ten kinds with the best returns, of 18 built."));
    }

    /// The width of a line of the interface's font at `size` pixels, from the
    /// advances in the font file itself (kerning left out, which only narrows a
    /// line of this font).
    fn line_width(s: &str, size: f32) -> f32 {
        let font = include_bytes!("../assets/fonts/Fredoka.ttf");
        let u16_at = |o: usize| u16::from_be_bytes([font[o], font[o + 1]]) as usize;
        let u32_at = |o: usize| u32::from_be_bytes([font[o], font[o + 1], font[o + 2], font[o + 3]]) as usize;
        let table = |tag: &[u8; 4]| (0..u16_at(4)).map(|i| 12 + 16 * i).find(|&r| &font[r..r + 4] == tag).map(|r| u32_at(r + 8)).expect("a table the font must have");
        let per_em = u16_at(table(b"head") + 18) as f32;
        let n_metrics = u16_at(table(b"hhea") + 34);
        let hmtx = table(b"hmtx");
        let cmap = table(b"cmap");
        // the Windows Unicode map, kept in segments (format 4)
        let sub = (0..u16_at(cmap + 2)).map(|i| cmap + 4 + 8 * i).find(|&r| u16_at(r) == 3 && u16_at(r + 2) == 1).map(|r| cmap + u32_at(r + 4)).expect("a Unicode map");
        assert_eq!(u16_at(sub), 4, "the map is kept in segments");
        let segs = u16_at(sub + 6) / 2;
        let (ends, starts) = (sub + 14, sub + 16 + 2 * segs);
        let (deltas, ranges) = (starts + 2 * segs, starts + 4 * segs);
        let glyph = |c: usize| -> usize {
            let Some(i) = (0..segs).find(|&i| u16_at(ends + 2 * i) >= c) else { return 0 };
            if u16_at(starts + 2 * i) > c {
                return 0;
            }
            let delta = u16_at(deltas + 2 * i);
            match u16_at(ranges + 2 * i) {
                0 => (c + delta) & 0xFFFF,
                r => match u16_at(ranges + 2 * i + r + 2 * (c - u16_at(starts + 2 * i))) {
                    0 => 0,
                    g => (g + delta) & 0xFFFF,
                },
            }
        };
        let advance = |g: usize| u16_at(hmtx + 4 * g.min(n_metrics - 1)) as f32;
        s.chars().map(|c| advance(glyph(c as usize))).sum::<f32>() * size / per_em
    }

    #[test]
    fn a_goods_card_neighbour_fits_its_column() {
        use crate::goods_card::{SIDE_GAP, SIZE, WIDTH};
        let space = (WIDTH - 32.0 - THUMB_ROOM - SIDE_GAP) / 2.0;
        let width = line_width("Chemicals and fertiliser", SIZE) + crate::goods_list::GAP + line_width("£9.99M", SIZE);
        assert!(width <= space, "the label and amount need {width} px in {space}");
    }

    #[test]
    fn a_goods_row_fits_across_the_panel_with_a_name_of_twenty_four_letters() {
        use crate::goods_list::*;
        // the columns and the gaps between them come to the panel's list
        let row = 2.0 * PAD + NAME_W + PRICE_W + OUTPUT_W + UNMET_W + 3.0 * GAP;
        assert!(row <= GOODS_W + 0.01, "a row is {row} px across and the list gives it {GOODS_W}");
        // the measure, checked on a plain word first, and every character the list writes is in the type
        assert!(line_width("Grain", NAME_SIZE) > 25.0 && line_width("Grain", NAME_SIZE) < 50.0, "{}", line_width("Grain", NAME_SIZE));
        for c in "\u{a3}\u{b7}\u{2212}%0123456789.Mk".chars() {
            assert!(line_width(&c.to_string(), 13.0) != line_width("\u{25b2}", 13.0), "{c:?} is not in the type");
        }
        // the figures at their widest
        let up = MARK + 2.0;
        assert!(up + line_width("9999%", FIGURE_SIZE) <= PRICE_W, "{}", line_width("9999%", FIGURE_SIZE));
        assert!(line_width("steady", FIGURE_SIZE) <= PRICE_W);
        assert!(line_width("\u{a3}999M", FIGURE_SIZE) <= OUTPUT_W, "{}", line_width("\u{a3}999M", FIGURE_SIZE));
        assert!(line_width("\u{a3}9.99M", FIGURE_SIZE) <= OUTPUT_W, "{}", line_width("\u{a3}9.99M", FIGURE_SIZE));
        assert!(line_width("99.9%", FIGURE_SIZE) <= UNMET_W, "{}", line_width("99.9%", FIGURE_SIZE));
        // a section's name, with its swatch and its triangle; a group's, with its triangle and its count
        let c = isostate_core::tree::game_content_at(isostate_core::tree::GAME_STAGE);
        let longest_section = c.goods_sections.iter().map(|x| line_width(&x.label, NAME_SIZE)).fold(0.0, f32::max);
        assert!(8.0 + 4.0 + MARK + 4.0 + longest_section <= NAME_W, "{longest_section}");
        let longest_group = c.goods_groups.iter().map(|x| line_width(&x.label, NAME_SIZE)).fold(0.0, f32::max);
        // (the mark, the name, a spring and the count, with the gaps between them)
        assert!(INDENT + MARK + 4.0 + longest_group + 4.0 + 4.0 + line_width("20", 12.0) <= NAME_W, "{longest_group}");
        // the longest good of the content, and one of 24 letters, at the deepest level: a good in a group in a section
        let longest_good = (0..c.G).map(|g| line_width(&c.good_label[g], DEEP_SIZE)).fold(0.0, f32::max);
        for (name, w) in [("the content's longest", longest_good), ("Chemicals and fertiliser", line_width("Chemicals and fertiliser", DEEP_SIZE))] {
            assert!(2.0 * INDENT + w <= NAME_W, "{name} is {w:.0} px at {DEEP_SIZE} px and the deepest column has {}", NAME_W - 2.0 * INDENT);
        }
        assert!(line_width("No output yet", FIGURE_SIZE) <= PRICE_W + OUTPUT_W + UNMET_W + 2.0 * GAP);
    }

    /// The list of goods at today's 30 and at the made-up 300: every good known
    /// is reached, in three clicks at most from the panel, and the fold rule
    /// holds on both sides of its count.
    #[test]
    fn every_good_is_reached_at_thirty_goods_and_at_three_hundred() {
        use crate::goods_list::*;
        let c = isostate_core::tree::game_content_at(isostate_core::tree::GAME_STAGE);
        let thirty = isostate_core::goods_groups::Key::of(&c);
        let fixture = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/goods300.toml")).unwrap();
        let (three_hundred, from) = fixture_key(&fixture).unwrap();
        assert!(three_hundred.group_of.len() >= 280, "{} made-up goods", three_hundred.group_of.len());
        for (key, listed, want_long) in [
            (&thirty, vec![Listed::Yes; thirty.group_of.len()], false),
            (&three_hundred, from.iter().map(|f| if f.is_some_and(|y| y <= 2049) { Listed::Yes } else { Listed::NoOutput }).collect::<Vec<_>>(), true),
        ] {
            let (lines0, long) = lines(key, &listed, &Folds::default());
            assert_eq!(long, want_long, "{} goods", key.group_of.len());
            if long {
                // shut, it is a line a section
                assert!(lines0.iter().all(|l| matches!(l, Line::Section(_))));
            }
            // every good known, made or not, is reached
            for g in 0..key.group_of.len() {
                // click what stands between the panel and the good, then the good
                let mut folds = Folds::default();
                let mut clicks = 0;
                let gr = key.group_of[g];
                let shows = |folds: &Folds| lines(key, &listed, folds).0.iter().any(|l| matches!(l, Line::Good(x, _) if *x == g));
                if !lines(key, &listed, &folds).0.iter().any(|l| matches!(l, Line::Group(x, _) if *x == gr)) && !shows(&folds) {
                    folds.section(key.groups[gr].section, long);
                    clicks += 1;
                }
                if !shows(&folds) {
                    folds.group(gr);
                    clicks += 1;
                }
                assert!(shows(&folds), "good {g} is not reached");
                clicks += 1;
                assert!(clicks <= 3, "good {g} took {clicks} clicks");
            }
        }
        // the fold by count: a list of exactly FOLD_AT lines starts open, one more starts shut
        let lines_of = |n_groups: usize| {
            let groups: Vec<isostate_core::goods_groups::GroupLine> = (0..n_groups).map(|i| isostate_core::goods_groups::GroupLine { name: format!("g{i}"), label: format!("G{i}"), section: "s".into(), members: vec![format!("a{i}"), format!("b{i}")] }).collect();
            let names: Vec<String> = (0..n_groups).flat_map(|i| [format!("a{i}"), format!("b{i}")]).collect();
            let sections = vec![isostate_core::goods_groups::SectionLine { name: "s".into(), label: "S".into(), hue: "#000000".into() }];
            let key = isostate_core::goods_groups::Key::over(&names, &names, &sections, &groups);
            lines(&key, &vec![Listed::Yes; names.len()], &Folds::default())
        };
        assert!(!lines_of(FOLD_AT - 1).1 && lines_of(FOLD_AT - 1).0.len() == FOLD_AT);
        assert!(lines_of(FOLD_AT).1 && lines_of(FOLD_AT).0.len() == 1);
    }
}
