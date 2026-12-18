//! Where the interface's cards stand (docs/designs/screens.md, section 1): the
//! rail at the left, one panel beside it, the date and the speeds at the top
//! right with the map's column under them, and the timeline along the foot.
//! The map is what is left between them.
//!
//! Every card that stands in one of these places carries `Place`, and `place`
//! writes its position from `Rects::of` whenever the window, the clock's
//! height or the panel's width changes. No card is placed by hand in pixels,
//! and none moves aside for another: two cards that may be open at once are
//! in two places.

use bevy::prelude::*;
use bevy::ui::ComputedNode;
use bevy::window::{PrimaryWindow, WindowMode};

/// The gap between a card and the window's edge.
pub const EDGE: f32 = 12.0;
/// The gap between two cards.
pub const GAP: f32 = 10.0;
/// The rail's width: an icon with its word under it.
pub const RAIL_W: f32 = 70.0;
/// The panel's width for a list or a page (the goods list's rows are drawn to it: `ui::GOODS_W`).
pub const PANEL_W: f32 = 380.0;
/// The timeline's height.
pub const TIMELINE_H: f32 = 46.0;
/// The map's column, and the clock above it: 22% of the window, from 280 to 340 wide (280 in a
/// window 1280 wide, where a good's page beside the rail still leaves the map a fifth).
pub const COLUMN_W: f32 = 340.0;
pub const COLUMN_NARROW_W: f32 = 280.0;
/// A wide page in the panel (a good's) is at most this wide.
pub const PAGE_W: f32 = crate::goods_card::WIDTH;
/// The news is no narrower than this beside the chip at the map's top left.
const TOAST_MIN_W: f32 = 220.0;
/// The chip at the map's top left.
const MAP_HEAD_W: f32 = 150.0;
/// The news that comes up as it happens is at most this wide.
pub const TOAST_W: f32 = 340.0;
/// The head of a wide card (its title and its buttons), which the news stands under while the card is open.
pub const WIDE_HEAD: f32 = 64.0;
/// The padding of a wide card, which the news keeps inside.
const WIDE_PAD: f32 = 16.0;

/// A place on the screen.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Slot {
    /// the rail of panels, at the left from the top to the timeline
    Rail,
    /// the panel beside the rail
    Panel,
    /// the panel and the map together, for the wide cards (a town's making, the ideas)
    Wide,
    /// the panel made wider for a page that needs it (a good's), as far as `PAGE_W`
    Page,
    /// the date and the speeds, top right
    Clock,
    /// the map's column, under the clock
    Column,
    /// the news as it happens: the top right corner of the map, or while a wide card is open,
    /// the top right of that card under its head (the answers to edits made on it come there)
    Toasts,
    /// the timeline along the foot
    Timeline,
    /// a line at the foot of the map, at its right (the relief drawn)
    MapFoot,
    /// a chip at the map's top left (What's new)
    MapHead,
}

/// A card that stands in a place. `fill` cards are as tall as their place;
/// the others are as tall as what they hold, and no taller than their place.
#[derive(Component, Clone, Copy, Debug)]
pub struct Place {
    pub slot: Slot,
    pub fill: bool,
}

impl Place {
    pub fn fill(slot: Slot) -> Place {
        Place { slot, fill: true }
    }
    pub fn fit(slot: Slot) -> Place {
        Place { slot, fill: false }
    }
}

/// A rectangle in logical pixels, from the window's top left.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct R {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl R {
    pub fn right(&self) -> f32 {
        self.x + self.w
    }
    pub fn bottom(&self) -> f32 {
        self.y + self.h
    }
    /// Whether two rectangles share any area.
    #[cfg(test)]
    pub fn overlaps(&self, o: &R) -> bool {
        self.x < o.right() && o.x < self.right() && self.y < o.bottom() && o.y < self.bottom()
    }
}

/// The places, worked out from the window.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Rects {
    pub rail: R,
    pub panel: R,
    pub wide: R,
    pub page: R,
    pub clock: R,
    pub column: R,
    pub toasts: R,
    pub timeline: R,
    pub map_foot: R,
    pub map_head: R,
    /// what is left of the map between the panel and the column
    pub map: R,
}

/// The width of the map's column in a window `w` wide.
pub fn column_w(w: f32) -> f32 {
    (0.22 * w).clamp(COLUMN_NARROW_W, COLUMN_W)
}

impl Rects {
    /// The places in a window `w` by `h` (logical pixels), with `top` taken
    /// off the top (the strip in fullscreen), the clock's card `clock_h`
    /// tall and the panel `panel_w` wide (none when it is shut).
    pub fn of(w: f32, h: f32, top: f32, clock_h: f32, panel_w: Option<f32>) -> Rects {
        let y0 = top + EDGE;
        let timeline = R { x: EDGE, y: h - EDGE - TIMELINE_H, w: w - 2.0 * EDGE, h: TIMELINE_H };
        let foot = timeline.y - GAP;
        let rail = R { x: EDGE, y: y0, w: RAIL_W, h: foot - y0 };
        let col_w = column_w(w);
        let col_x = w - EDGE - col_w;
        let clock = R { x: col_x, y: y0, w: col_w, h: clock_h };
        let column = R { x: col_x, y: clock.bottom() + GAP, w: col_w, h: (foot - clock.bottom() - GAP).max(0.0) };
        let px = rail.right() + GAP;
        // the panel never reaches the column: a wide page is cut to the room there is
        let room = (col_x - GAP - px).max(0.0);
        let pw = panel_w.unwrap_or(0.0).min(room);
        let panel = R { x: px, y: y0, w: pw, h: foot - y0 };
        let wide = R { x: px, y: y0, w: room, h: foot - y0 };
        let page = R { x: px, y: y0, w: PAGE_W.min(room), h: foot - y0 };
        let map_x = if pw > 0.0 { panel.right() + GAP } else { px };
        let map = R { x: map_x, y: y0, w: (col_x - GAP - map_x).max(0.0), h: foot - y0 };
        // the news stands beside the chip at the map's top left, or under it where the map is narrow
        let beside = map.w - MAP_HEAD_W - GAP;
        let (tw, ty) = if beside >= TOAST_MIN_W { (TOAST_W.min(beside), y0) } else { (TOAST_W.min(map.w), y0 + 40.0 + GAP) };
        let toasts = R { x: map.right() - tw, y: ty, w: tw, h: map.bottom() - ty };
        let map_foot = R { x: map.x, y: map.bottom() - 26.0, w: map.w, h: 26.0 };
        let map_head = R { x: map.x, y: y0, w: MAP_HEAD_W.min(map.w), h: 40.0 };
        Rects { rail, panel, wide, page, clock, column, toasts, timeline, map_foot, map_head, map }
    }

    /// The places while a wide card (a town's making, the ideas) is open: it stands over the map,
    /// so the news stands on it, at its top right under its head, and over it (`TOAST_Z`).
    pub fn with_wide_open(mut self) -> Rects {
        let w = self.wide;
        let tw = TOAST_W.min(w.w - 2.0 * WIDE_PAD).max(0.0);
        let y = w.y + WIDE_HEAD;
        self.toasts = R { x: w.right() - WIDE_PAD - tw, y, w: tw, h: (w.bottom() - WIDE_PAD - y).max(0.0) };
        self
    }

    /// The places with the strip of graph over the timeline (graph.rs) `h` tall: everything that
    /// stood down to the timeline stops above the strip.
    pub fn with_strip(mut self, h: f32) -> Rects {
        for r in [&mut self.rail, &mut self.panel, &mut self.wide, &mut self.page, &mut self.column, &mut self.map, &mut self.toasts] {
            r.h = (r.h - h).max(0.0);
        }
        self.map_foot.y -= h;
        self
    }

    pub fn get(&self, s: Slot) -> R {
        match s {
            Slot::Rail => self.rail,
            Slot::Panel => self.panel,
            Slot::Wide => self.wide,
            Slot::Page => self.page,
            Slot::Clock => self.clock,
            Slot::Column => self.column,
            Slot::Toasts => self.toasts,
            Slot::Timeline => self.timeline,
            Slot::MapFoot => self.map_foot,
            Slot::MapHead => self.map_head,
        }
    }
}

/// The wide place's size in a window of this size (with the clock at its usual height): what a
/// wide card lays its chart out to.
pub fn wide(win: Vec2) -> Vec2 {
    let r = Rects::of(win.x, win.y, 0.0, 0.0, None).wide;
    Vec2::new(r.w, r.h)
}

/// The news's layer: over the wide cards (12) and the pages (11, and a good's 14), which the
/// answers to the edits made on them must not be hidden under; under the tooltips and the cards
/// that open and close a game.
pub const TOAST_Z: i32 = 15;

/// The places as they stand.
#[derive(Resource, Default, Clone, Copy, Debug)]
pub struct Layout {
    pub rects: Rects,
    /// a wide card is open (the news over it is only the answers to the hand: main.rs's `toasts`)
    pub wide_open: bool,
}

/// How tall the strip of graph over the timeline stands (graph.rs): nought while no map view is on.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct StripHeight(pub f32);

/// The panel's width, as the side panel asks for it (ui.rs): none while it is shut.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct PanelWidth(pub Option<f32>);

impl Default for PanelWidth {
    fn default() -> Self {
        PanelWidth(Some(PANEL_W))
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Layout>().init_resource::<PanelWidth>().init_resource::<StripHeight>().add_systems(PostUpdate, place.before(bevy::ui::UiSystems::Layout));
}

/// Work the places out again when anything they come from has changed, and put each card in its own.
fn place(
    windows: Query<&Window, With<PrimaryWindow>>,
    cams: Query<&Camera>,
    panel: Res<PanelWidth>,
    strip: Res<StripHeight>,
    mut layout: ResMut<Layout>,
    clocks: Query<(&Place, &ComputedNode)>,
    wides: Query<(&Place, &Visibility)>,
    mut cards: Query<(Ref<Place>, &mut Node)>,
) {
    // the window's size; with none (pictures taken without one), the picture's, which the cameras draw
    let (size, top) = match windows.single() {
        Ok(win) => (Vec2::new(win.width(), win.height()), if win.mode != WindowMode::Windowed { crate::window_memory::STRIP } else { 0.0 }),
        Err(_) => match cams.iter().filter_map(|c| c.logical_viewport_size()).max_by(|a, b| (a.x * a.y).total_cmp(&(b.x * b.y))) {
            Some(s) => (s, 0.0),
            None => return,
        },
    };
    // the clock's card is as tall as what it holds (a sandbox's has Run on)
    let clock_h = clocks.iter().find(|(p, _)| p.slot == Slot::Clock).map_or(0.0, |(_, c)| c.size().y * c.inverse_scale_factor);
    let mut rects = Rects::of(size.x, size.y, top, clock_h, panel.0);
    if strip.0 > 0.0 {
        rects = rects.with_strip(strip.0);
    }
    let wide_open = wides.iter().any(|(p, v)| p.slot == Slot::Wide && *v != Visibility::Hidden);
    if wide_open {
        rects = rects.with_wide_open();
    }
    let moved = rects != layout.rects;
    if moved || wide_open != layout.wide_open {
        *layout = Layout { rects, wide_open };
    }
    for (p, mut n) in &mut cards {
        if !moved && !p.is_added() && !p.is_changed() {
            continue;
        }
        let r = rects.get(p.slot);
        let want = |n: &Node| {
            let mut m = n.clone();
            m.position_type = PositionType::Absolute;
            m.left = Val::Px(r.x);
            m.top = Val::Px(r.y);
            m.right = Val::Auto;
            m.bottom = Val::Auto;
            m.width = Val::Px(r.w);
            if p.fill {
                m.height = Val::Px(r.h);
                m.max_height = Val::Auto;
            } else {
                m.height = Val::Auto;
                // (the clock's place is as tall as the clock's card, which is measured from it: it is not held to it)
                m.max_height = if p.slot == Slot::Clock { Val::Auto } else { Val::Px(r.h) };
            }
            m
        };
        let m = want(&n);
        if *n != m {
            *n = m;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn every(r: &Rects) -> [(&'static str, R); 6] {
        [("rail", r.rail), ("panel", r.panel), ("clock", r.clock), ("column", r.column), ("timeline", r.timeline), ("map", r.map)]
    }

    #[test]
    fn nothing_overlaps_from_1280_by_720_up() {
        for (w, h) in [(1280.0, 720.0), (1366.0, 768.0), (1600.0, 900.0), (1920.0, 1080.0), (2560.0, 1440.0)] {
            for panel in [None, Some(PANEL_W), Some(604.0)] {
                for top in [0.0, crate::window_memory::STRIP] {
                    let r = Rects::of(w, h, top, 132.0, panel);
                    let all = every(&r);
                    for (i, (a, ra)) in all.iter().enumerate() {
                        assert!(ra.x >= 0.0 && ra.y >= top && ra.right() <= w && ra.bottom() <= h, "{a} is off a {w}x{h} window: {ra:?}");
                        for (b, rb) in &all[i + 1..] {
                            // (a shut panel has no width, and stands nowhere)
                            if ra.w > 0.0 && rb.w > 0.0 {
                                assert!(!ra.overlaps(rb), "{a} and {b} overlap in a {w}x{h} window with the panel {panel:?}: {ra:?} {rb:?}");
                            }
                        }
                    }
                    // the map keeps a fair part of the window, and the news stands on it
                    assert!(r.map.w >= 0.2 * w, "the map is {} wide in a {w}x{h} window with the panel {panel:?}", r.map.w);
                    assert!(r.toasts.x >= r.map.x && r.toasts.right() <= r.map.right() + 0.01);
                    assert!(!r.toasts.overlaps(&R { h: 40.0, ..r.map_head }), "the news and the chip overlap in a {w}x{h} window with the panel {panel:?}");
                }
            }
        }
    }

    #[test]
    fn the_news_stands_on_a_wide_card_under_its_head_and_clear_of_the_column() {
        for (w, h) in [(1280.0, 720.0), (1920.0, 1080.0)] {
            let r = Rects::of(w, h, 0.0, 132.0, Some(PANEL_W)).with_wide_open();
            assert!(r.toasts.x >= r.wide.x && r.toasts.right() <= r.wide.right() && r.toasts.bottom() <= r.wide.bottom(), "{w}x{h}: {:?} {:?}", r.toasts, r.wide);
            assert!(r.toasts.y >= r.wide.y + WIDE_HEAD && r.toasts.w > 200.0);
            assert!(!r.toasts.overlaps(&r.column) && !r.toasts.overlaps(&r.clock));
        }
    }

    #[test]
    fn the_sketch_order_rail_panel_map_column() {
        let r = Rects::of(1920.0, 1080.0, 0.0, 120.0, Some(PANEL_W));
        assert!(r.rail.right() < r.panel.x && r.panel.right() < r.map.x && r.map.right() < r.column.x);
        assert!(r.clock.bottom() < r.column.y && r.clock.x == r.column.x);
        assert!(r.rail.bottom() < r.timeline.y && r.column.bottom() < r.timeline.y);
        assert_eq!(r.timeline.x, r.rail.x);
    }
}
