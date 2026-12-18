//! A town's making as a panel, in a sandbox: boxes for its works and the
//! land round it, its households and the world outside the town, and ribbons
//! between them as wide as the value of the goods that went, coloured by goods group
//! (the designer's notes of 19 and 20 November 2026 in `docs/BACKLOG.md`:
//! "Can I see a production flowchart?", "per town, with scaled flows and
//! boxes").
//!
//! A town's card has a chip, Making; it opens the panel over the left of the
//! map. The panel follows the town picked (another town's card opened shows
//! that town's making) and closes with its own Close, with Escape, or when
//! nothing is picked. What it shows is the core's answer to
//! `inspect::Thing::Making` (`isostate_core::making`), asked of the game's
//! thread as every card is (`inspector::Answers`), and only while the panel
//! is open: once when it opens and again when a year comes or an order is
//! answered, since the books it reads close once a year. The thread makes the
//! answer between months in about half a millisecond for a town of forty
//! thousand people. The view never waits: the panel is laid out and painted
//! only when the answer differs from what is drawn or the window changes size,
//! and painted again only when the pointer moves onto another box or ribbon.
//!
//! The drawing is plain arithmetic on pixels (`plan`, `paint`), so it can be
//! tested without a window: the columns the core gave, each box as tall as the
//! value through it and as wide as its workforce (a square root), the boxes of a
//! column ordered so that ribbons cross little (a few passes of each box to
//! the mean height of the boxes it trades with), and each ribbon leaving its
//! box's right side and entering the next's left in the order of where it
//! goes, so that a box's ribbons lie side by side. Goods travel together
//! under their group's colour from the Markets key. A click on a swatch
//! or flow separates that group into goods. The full values set the scale,
//! including any flows too small to draw.
//!
//! Kinds of works the town knows the idea of and has none of are faint boxes
//! with a dashed rule, under the others in the column the tree gives them.
//!
//! Under the pointer a box says what it is (its firms, workers, output
//! and what it sold for, each method's recipe, and the methods known here and
//! used by none) and a ribbon says its good, its amount, its price here and
//! what it cost to carry; the words are the core's (`Node::said`,
//! `Ribbon::said`). A script points with `point:NAME` (script.rs), and
//! `point:town:NAME` picks a town by its name and opens its making.

// see the note at the top of ui.rs
#![allow(deprecated)]

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Instant;

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use bevy::tasks::{futures::check_ready, AsyncComputeTaskPool, Task};
use bevy::ui::{FocusPolicy, RelativeCursorPosition};
use isostate_core::goods_groups::Key as GoodsKey;
use isostate_core::inspect::Thing;
use isostate_core::making::{Kind, Making};

use crate::firm_card::money;
use crate::game::{self, Game};
use crate::goods_list;
use crate::inspector::{at_present, thing_of, Answers};
use crate::live::Live;
use crate::sandbox::Sandbox;
use crate::tips::{self, Tip, TipBody};
use crate::ui::{text, INK, MUTED, PAPER, RULE};
use crate::words::{self, Link, Piece};
use crate::{Data, Picked, Timeline, UiFont};

/// Where the chip that opens the panel stands in a town's card (main.rs).
#[derive(Component)]
pub struct MakingBlock;

#[derive(Component)]
struct OpenMaking;

#[derive(Component)]
struct CloseMaking;

/// The panel.
#[derive(Component)]
struct FlowPanel;

/// The chart's picture.
#[derive(Component)]
struct FlowChart;

/// The words under the pointer.
#[derive(Component)]
struct FlowTip;

/// The panel's state: the town shown, the layout drawn and what is under
/// the pointer.
#[derive(Resource, Default)]
pub struct Flow {
    /// The group whose goods are drawn separately, if any.
    opened: Option<usize>,
    /// the town whose making is shown, while the panel is open
    town: Option<usize>,
    plan: Option<Arc<Plan>>,
    /// raised by one with every plan, so that a painting of an old one is let go
    generation: u64,
    image: Option<Handle<Image>>,
    hit: Option<Hit>,
    /// what the picture shows lit, once painted, and the painting under way
    painted: Option<Option<Hit>>,
    painting: Option<(u64, Option<Hit>, Task<Vec<u8>>, Instant)>,
    /// a script's pointer: a box by the start of its name, or a ribbon as
    /// GOOD>BOX (the good's name, and the start of the name of the box it
    /// goes to), in place of the mouse
    pub point: Option<String>,
    /// the hand's menu open on a kind of works: its good, and whether it is a faint kind
    menu: Option<(usize, bool)>,
    /// the plan and menu the menu's card was last drawn for
    menu_drawn: Option<(u64, Option<(usize, bool)>)>,
}

impl Flow {
    /// The town whose making is shown, while the panel is open (for a note: note.rs).
    pub fn town(&self) -> Option<usize> {
        self.town
    }
}

impl Flow {
    /// The panel is open (the Esc card asks: ui.rs, `esc_card`).
    pub fn is_open(&self) -> bool {
        self.town.is_some()
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Flow>().add_systems(Startup, spawn_panel).add_systems(
        Update,
        (card_chip, open_close, ask, draw, menus, draw_menu, hover, painter).chain().after(game::pump).run_if(resource_exists::<Sandbox>).run_if(resource_exists::<Live>),
    );
}

// ---------------------------------------------------------------- sizes

/// Room above each box for its name.
const LABEL: f32 = 17.0;
/// Room between a box and the name of the next under it.
const GAP: f32 = 5.0;
/// Margins of the chart.
const TOP: f32 = 22.0;
const BOTTOM: f32 = 8.0;
const SIDE: f32 = 6.0;
/// The widest a box may be, and the narrowest; a box with no hands of its own.
const BOX_MAX: f32 = 34.0;
const BOX_MIN: f32 = 5.0;
const BOX_PLAIN: f32 = 10.0;
/// A faint kind's height, and the most a column shows (a town founded late
/// knows a score of ideas it has no works of).
const FAINT_H: f32 = 9.0;
const FAINT_MOST: usize = 4;
/// A ribbon thinner than this is not drawn (it is counted in its boxes).
const THINNEST: f32 = 0.5;
/// The panel's place on the window: clear of the bar across the top, the
/// timeline under it and the card on the right (main.rs's `INSPECT_W`).
const PAD: f32 = 16.0;
/// Space above and below the chart for the title and the foot. The key
/// takes as many extra lines as its sections need on this screen.
const HEAD: f32 = 50.0;
const FOOT: f32 = 30.0;

/// The chart's size for a window of this size, in pixels of the interface.
fn chart_size(win: Vec2) -> Vec2 {
    Vec2::new((crate::layout::wide(win).x - 2.0 * PAD).max(420.0), (crate::layout::wide(win).y - 2.0 * PAD - HEAD - FOOT).max(240.0))
}

// ---------------------------------------------------------------- the layout

/// Where a box stands on the chart.
#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Place {
    fn centre(&self) -> f32 {
        self.y + 0.5 * self.h
    }
    fn holds(&self, p: Vec2, slack: f32) -> bool {
        p.x >= self.x - slack && p.x <= self.x + self.w + slack && p.y >= self.y - slack && p.y <= self.y + self.h + slack
    }
}

/// A ribbon as drawn: from the right side of one box at `y0` to the left
/// side of another at `y1`, `t` pixels thick.
#[derive(Clone, Debug, PartialEq)]
pub struct Band {
    pub ribbon: usize,
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
    pub t: f32,
    pub colour: [f32; 3],
    pub back: bool,
}

impl Band {
    /// The ribbon's top at `x`: an easy S from one end to the other.
    fn top(&self, x: f32) -> f32 {
        let s = ((x - self.x0) / (self.x1 - self.x0)).clamp(0.0, 1.0);
        let s = s * s * (3.0 - 2.0 * s);
        self.y0 + (self.y1 - self.y0) * s
    }
}

/// The chart laid out.
#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    pub w: f32,
    pub h: f32,
    pub making: Making,
    /// one per box of the making, in its order
    pub boxes: Vec<Place>,
    /// one per faint kind; None where its column had no room
    pub faint: Vec<Option<Place>>,
    pub bands: Vec<Band>,
    routes: Vec<Route>,
    budget: Budget,
    opened: Option<usize>,
    /// pixels a unit of value
    pub scale: f32,
}

/// What the pointer is on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hit {
    Box(usize),
    Faint(usize),
    Ribbon(usize),
}

/// A named flow is one goods group between two boxes, or one of its
/// goods when open. An unnamed flow gathers the rest between that pair.
/// The original ribbons carry the quantities, transport and town names.
#[derive(Clone, Debug, Default, PartialEq)]
struct Route {
    from: usize,
    to: usize,
    group: Option<usize>,
    good: Option<usize>,
    value: f64,
    ribbons: Vec<usize>,
}

impl Route {
    fn add(&mut self, r: &Route) {
        self.value += r.value;
        self.ribbons.extend_from_slice(&r.ribbons);
    }

    fn words(&self, m: &Making) -> Vec<String> {
        let group = self.group.map(|gr| &m.key.groups[gr]);
        let name = group.map_or("Other flows", |g| g.label.as_str());
        let to = &m.nodes[self.to].label;
        let destination = to.strip_prefix("To ").unwrap_or(to);
        let mut lines = vec![format!("{}  ·  {}", name, money(self.value)), format!("{} to {}", m.nodes[self.from].label, destination)];
        let mut goods = BTreeMap::<usize, f64>::new();
        let mut transport = 0.0;
        for &i in &self.ribbons {
            let r = &m.ribbons[i];
            *goods.entry(r.good).or_default() += r.value;
            transport += r.carry;
        }
        let mut goods: Vec<_> = goods.into_iter().collect();
        goods.sort_by(|a, b| b.1.total_cmp(&a.1));
        for (g, value) in goods {
            lines.push(format!("{}  {}", m.good_label[g], money(value)));
        }
        lines.push(format!("Transport  {}", money(transport)));
        // A single ribbon also has a quantity, price and the names of its trading partners.
        if let [i] = self.ribbons[..] {
            lines.extend(m.ribbons[i].said.iter().skip(1).cloned());
        }
        if group.is_some() {
            lines.push(if self.good.is_some() { "Click to gather this group." } else { "Click to follow this group." }.into());
        }
        lines
    }
}

/// Gather the town or region's flows. A sale within one box is already
/// counted in its height and, for gathered firms, in the Own use line.
fn gather(m: &Making, opened: Option<usize>) -> Vec<Route> {
    let mut flows = BTreeMap::new();
    for (i, r) in m.ribbons.iter().enumerate().filter(|(_, r)| r.from != r.to) {
        let group = Some(m.key.group_of[r.good]);
        let good = (group == opened).then_some(r.good);
        let flow = flows.entry((r.from, r.to, group, good)).or_insert_with(|| Route { from: r.from, to: r.to, group, good, ..default() });
        flow.value += r.value;
        flow.ribbons.push(i);
    }
    flows.into_values().collect()
}

const MOST_FLOWS: usize = 60;
const SHARE: f64 = 0.97;

#[derive(Clone, Debug, Default, PartialEq)]
struct Budget {
    count: usize,
    drawn: usize,
    total: f64,
    coloured: f64,
    thin: f64,
    dropped: f64,
}

impl Budget {
    fn foot(&self) -> String {
        let share = if self.total > 0.0 { 100.0 * self.coloured / self.total } else { 0.0 };
        format!("Drawn {} of {} flows · {:.0}% of the value", self.drawn, self.count, share)
    }
}

/// The largest flows in colour. When the player asks for a particular
/// group it has first call on the same budget, even for its smallest goods.
/// The pale thread for each pair carries the full value left over there.
fn budget(mut all: Vec<Route>, scale: f32, opened: Option<usize>) -> (Vec<Route>, Budget) {
    let mut b = Budget { count: all.len(), total: all.iter().map(|r| r.value).sum(), ..default() };
    let focus = |r: &Route| r.group == opened;
    all.sort_by(|a, b| focus(b).cmp(&focus(a)).then(b.value.total_cmp(&a.value)));
    let mut routes = Vec::new();
    let mut rest = BTreeMap::new();
    for r in all {
        if b.drawn < MOST_FLOWS && r.value > 0.0 && (focus(&r) || (b.coloured < b.total * SHARE && r.value as f32 * scale >= THINNEST)) {
            b.coloured += r.value;
            b.drawn += 1;
            routes.push(r);
        } else {
            rest.entry((r.from, r.to)).or_insert_with(|| Route { from: r.from, to: r.to, ..default() }).add(&r);
        }
    }
    for r in rest.into_values() {
        if r.value as f32 * scale >= THINNEST {
            b.thin += r.value;
            routes.push(r);
        } else {
            b.dropped += r.value;
        }
    }
    (routes, b)
}

fn rgb(colour: Color) -> [f32; 3] {
    let c = colour.to_srgba();
    [c.red, c.green, c.blue].map(|x| 255.0 * x)
}

fn on_paper(mut rgb: [f32; 3]) -> [f32; 3] {
    let light = 0.299 * rgb[0] + 0.587 * rgb[1] + 0.114 * rgb[2];
    if light > 190.0 {
        rgb = rgb.map(|x| x * 190.0 / light);
    }
    rgb
}

fn colour(key: &GoodsKey, gr: usize, good: Option<usize>) -> [f32; 3] {
    let base = on_paper(rgb(goods_list::group_colour(key, gr)));
    let Some(i) = good.and_then(|g| key.groups[gr].goods.iter().position(|&x| x == g)) else { return base };
    // Step between light and dark, stretching the same range over a long list.
    let step = i.div_ceil(2) as f32 / (key.groups[gr].goods.len() as f32 * 0.8).max(6.0);
    on_paper(base.map(|v| if i % 2 == 1 { v + (255.0 - v) * step } else { v * (1.0 - step) }))
}

/// The colour of a box, by what it stands for.
fn box_colour(k: Kind) -> [f32; 3] {
    match k {
        Kind::Land | Kind::OtherLand => [104.0, 128.0, 78.0],
        Kind::Works | Kind::OtherWorks => [86.0, 72.0, 60.0],
        Kind::Households => [176.0, 104.0, 70.0],
        Kind::FromTowns | Kind::ToTowns => [88.0, 112.0, 140.0],
        Kind::LandBuys | Kind::Building => [140.0, 128.0, 112.0],
        Kind::FromStore | Kind::ToStore => [190.0, 182.0, 168.0],
    }
}

/// Lay a making out on a chart `w` by `h` pixels.
fn plan(m: &Making, w: f32, h: f32, opened: Option<usize>) -> Plan {
    let flows = gather(m, opened);
    let n = m.nodes.len();
    let cols = m.cols.max(2);
    // the columns' places, the widest box room at each
    let step = (w - 2.0 * SIDE - BOX_MAX) / (cols - 1) as f32;
    let col_x = |c: usize| SIDE + c as f32 * step;
    let most_hands = m.nodes.iter().filter(|x| x.kind.makes()).map(|x| x.hands).fold(0.0f64, f64::max).max(1.0);
    let width = |i: usize| {
        let x = &m.nodes[i];
        if x.kind.makes() { (BOX_MAX * (x.hands / most_hands).sqrt() as f32).clamp(BOX_MIN, BOX_MAX) } else { BOX_PLAIN }
    };
    let in_col: Vec<Vec<usize>> = (0..cols).map(|c| (0..n).filter(|&i| m.nodes[i].col == c).collect()).collect();
    let faint_in: Vec<usize> = (0..cols).map(|c| m.faint.iter().filter(|f| f.col == c).count()).collect();
    // one scale for all: the fullest column fills the height
    let mut scale = f32::INFINITY;
    for c in 0..cols {
        let total: f64 = in_col[c].iter().map(|&i| m.nodes[i].through()).sum();
        if total <= 0.0 {
            continue;
        }
        let room = h - TOP - BOTTOM - in_col[c].len() as f32 * (LABEL + GAP + 2.0) - faint_in[c].min(3) as f32 * (FAINT_H + LABEL + GAP);
        scale = scale.min(room.max(20.0) / total as f32);
    }
    if !scale.is_finite() {
        scale = 0.0;
    }
    let height = |i: usize| (m.nodes[i].through() as f32 * scale).max(2.0);
    let mut boxes: Vec<Place> = (0..n).map(|i| Place { x: col_x(m.nodes[i].col) + 0.5 * (BOX_MAX - width(i)), y: 0.0, w: width(i), h: height(i) }).collect();
    // the sinks stand at the right edge, the sources at the left
    for i in 0..n {
        if m.nodes[i].col == cols - 1 {
            boxes[i].x = w - SIDE - boxes[i].w;
        } else if m.nodes[i].col == 0 {
            boxes[i].x = SIDE;
        }
    }
    // stack each column in an order, centred in the height
    let mut order = in_col.clone();
    let stack = |order: &Vec<Vec<usize>>, boxes: &mut Vec<Place>| {
        for col in order {
            let used: f32 = col.iter().map(|&i| boxes[i].h + LABEL + GAP).sum();
            let mut y = TOP + (0.5 * (h - TOP - BOTTOM - used)).max(0.0);
            for &i in col {
                y += LABEL;
                boxes[i].y = y;
                y += boxes[i].h + GAP;
            }
        }
    };
    stack(&order, &mut boxes);
    // a few passes: each box to the mean height of the boxes it trades with
    // on the side the pass comes from, weighted by value
    let mut links: Vec<(usize, usize, f64)> = Vec::new();
    for r in &flows {
        links.push((r.from, r.to, r.value));
    }
    for pass in 0..8 {
        let forward = pass % 2 == 0;
        let cs: Vec<usize> = if forward { (1..cols).collect() } else { (0..cols - 1).rev().collect() };
        for c in cs {
            let mut keyed: Vec<(f32, usize)> = order[c]
                .iter()
                .map(|&i| {
                    let (mut s, mut v) = (0.0f64, 0.0f64);
                    for &(a, b, val) in &links {
                        let other = if b == i && forward && m.nodes[a].col < c {
                            a
                        } else if a == i && !forward && m.nodes[b].col > c {
                            b
                        } else {
                            continue;
                        };
                        s += val * boxes[other].centre() as f64;
                        v += val;
                    }
                    (if v > 0.0 { (s / v) as f32 } else { boxes[i].centre() }, i)
                })
                .collect();
            keyed.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            order[c] = keyed.into_iter().map(|k| k.1).collect();
        }
        stack(&order, &mut boxes);
    }
    // the faint kinds under the column's boxes, as many as there is room for
    let mut faint: Vec<Option<Place>> = vec![None; m.faint.len()];
    for c in 0..cols {
        let mut y = in_col[c].iter().map(|&i| boxes[i].y + boxes[i].h).fold(TOP, f32::max) + GAP;
        for (k, _) in m.faint.iter().enumerate().filter(|(_, f)| f.col == c).take(FAINT_MOST) {
            if y + LABEL + FAINT_H > h - BOTTOM {
                break;
            }
            y += LABEL;
            faint[k] = Some(Place { x: col_x(c) + 0.5 * (BOX_MAX - BOX_PLAIN * 2.0), y, w: BOX_PLAIN * 2.0, h: FAINT_H });
            y += FAINT_H + GAP;
        }
    }
    // the ribbons: out of each box's right side in the order of where they
    // go, into each box's left side in the order of where they came from
    let mut out_at = vec![0.0f32; n];
    let mut in_at = vec![0.0f32; n];
    let (routes, budget) = budget(flows, scale, opened);
    let mut idx: Vec<usize> = (0..routes.len()).collect();
    idx.sort_by(|&a, &b| {
        let (ra, rb) = (&routes[a], &routes[b]);
        ra.from.cmp(&rb.from).then(boxes[ra.to].centre().total_cmp(&boxes[rb.to].centre())).then(a.cmp(&b))
    });
    let mut y0s = vec![0.0f32; routes.len()];
    for &k in &idx {
        let r = &routes[k];
        y0s[k] = boxes[r.from].y + out_at[r.from];
        out_at[r.from] += r.value as f32 * scale;
    }
    idx.sort_by(|&a, &b| {
        let (ra, rb) = (&routes[a], &routes[b]);
        ra.to.cmp(&rb.to).then(boxes[ra.from].centre().total_cmp(&boxes[rb.from].centre())).then(a.cmp(&b))
    });
    let mut bands = Vec::new();
    for &k in &idx {
        let r = &routes[k];
        let y1 = boxes[r.to].y + in_at[r.to];
        let t = r.value as f32 * scale;
        in_at[r.to] += t;
        let (a, b) = (&boxes[r.from], &boxes[r.to]);
        let colour = r.group.map_or_else(|| rgb(RULE), |gr| colour(&m.key, gr, r.good));
        let back = m.nodes[r.from].col >= m.nodes[r.to].col;
        bands.push(Band { ribbon: k, x0: a.x + a.w, y0: y0s[k], x1: b.x, y1, t: if r.group.is_none() { t.min(1.0) } else { t }, colour, back });
    }
    // the widest under the narrow, so that a thin ribbon is not hidden
    bands.sort_by(|a, b| b.t.total_cmp(&a.t).then(a.ribbon.cmp(&b.ribbon)));
    Plan { w, h, making: m.clone(), boxes, faint, bands, scale, routes, budget, opened }
}

/// What is at a point of the chart: a box (with a little slack), a faint
/// kind, or the thinnest ribbon there.
pub fn hit(p: &Plan, at: Vec2) -> Option<Hit> {
    if let Some(i) = (0..p.boxes.len()).find(|&i| p.boxes[i].holds(at, 3.0)) {
        return Some(Hit::Box(i));
    }
    if let Some(k) = (0..p.faint.len()).find(|&k| p.faint[k].as_ref().is_some_and(|f| f.holds(at, 3.0))) {
        return Some(Hit::Faint(k));
    }
    p.bands
        .iter()
        .filter(|b| at.x >= b.x0.min(b.x1) && at.x <= b.x0.max(b.x1))
        .filter(|b| {
            let top = b.top(at.x);
            at.y >= top - 1.5 && at.y <= top + b.t.max(1.0) + 1.5
        })
        .min_by(|a, b| a.t.total_cmp(&b.t))
        .map(|b| Hit::Ribbon(b.ribbon))
}

/// A script's pointer: a box whose name starts with `words`, or a ribbon
/// `GOOD>BOX` of that good into a box whose name starts so (the largest such).
pub fn find(p: &Plan, words: &str) -> Option<Hit> {
    let w = words.trim().to_lowercase();
    let starts = |s: &str, with: &str| s.to_lowercase().starts_with(with);
    if let Some((good, to)) = w.split_once('>') {
        let (good, to) = (good.trim(), to.trim());
        // Preserve the single-good script even if the group starts with
        // the same word (Wool, Wool and cloth).
        let exact = p.making.good_label.iter().position(|s| s.to_lowercase() == good);
        return p
            .bands
            .iter()
            .filter(|b| {
                let r = &p.routes[b.ribbon];
                if let Some(g) = exact {
                    return starts(&p.making.nodes[r.to].label, to) && r.ribbons.iter().any(|&i| p.making.ribbons[i].good == g);
                }
                let named = r.group.is_some_and(|gr| starts(&p.making.key.groups[gr].label, good));
                let includes = r.ribbons.iter().any(|&i| starts(&p.making.good_label[p.making.ribbons[i].good], good));
                (named || includes) && starts(&p.making.nodes[r.to].label, to)
            })
            .max_by(|a, b| a.t.total_cmp(&b.t))
            .map(|b| Hit::Ribbon(b.ribbon));
    }
    if let Some(i) = p.making.nodes.iter().position(|x| starts(&x.label, &w)) {
        return Some(Hit::Box(i));
    }
    p.making.faint.iter().position(|f| starts(&f.label, &w)).map(Hit::Faint)
}

/// Where the pointer stands over a thing, for a script's pointer.
fn spot(p: &Plan, h: Hit) -> Vec2 {
    match h {
        Hit::Box(i) => Vec2::new(p.boxes[i].x + p.boxes[i].w, p.boxes[i].centre()),
        Hit::Faint(k) => p.faint[k].as_ref().map_or(Vec2::ZERO, |f| Vec2::new(f.x + f.w, f.centre())),
        Hit::Ribbon(k) => p.bands.iter().find(|b| b.ribbon == k).map_or(Vec2::ZERO, |b| {
            let x = b.x0 + 0.5 * (b.x1 - b.x0);
            Vec2::new(x, b.top(x) + 0.5 * b.t)
        }),
    }
}

// ---------------------------------------------------------------- painting

const GROUND: [f32; 3] = [252.0, 247.0, 235.0];

struct Canvas {
    w: usize,
    h: usize,
    px: Vec<[f32; 3]>,
}

impl Canvas {
    fn over(&mut self, x: usize, y: usize, col: [f32; 3], a: f32) {
        if x >= self.w || y >= self.h {
            return;
        }
        let d = &mut self.px[y * self.w + x];
        for i in 0..3 {
            d[i] += (col[i] - d[i]) * a;
        }
    }

    /// A rectangle, its edges soft by the share of each pixel it covers.
    fn rect(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, col: [f32; 3], a: f32) {
        let (xa, xb) = (x0.floor().max(0.0) as usize, (x1.ceil() as usize).min(self.w));
        let (ya, yb) = (y0.floor().max(0.0) as usize, (y1.ceil() as usize).min(self.h));
        for y in ya..yb {
            let cy = ((y as f32 + 1.0).min(y1) - (y as f32).max(y0)).clamp(0.0, 1.0);
            for x in xa..xb {
                let cx = ((x as f32 + 1.0).min(x1) - (x as f32).max(x0)).clamp(0.0, 1.0);
                self.over(x, y, col, a * cx * cy);
            }
        }
    }

    /// A ribbon, column by column of pixels.
    fn band(&mut self, b: &Band, a: f32) {
        let t = b.t.max(0.8);
        let (xa, xb) = (b.x0.min(b.x1).floor().max(0.0) as usize, (b.x0.max(b.x1).ceil() as usize).min(self.w));
        for x in xa..xb {
            // Leave a hairline of paper between adjacent wide bands. This
            // separates neighbouring shades without moving either endpoint.
            let inset = if t >= 2.5 { 0.4 } else { 0.0 };
            let top = b.top(x as f32 + 0.5) + inset;
            let bot = top + t - 2.0 * inset;
            for y in top.floor().max(0.0) as usize..(bot.ceil() as usize).min(self.h) {
                let c = ((y as f32 + 1.0).min(bot) - (y as f32).max(top)).clamp(0.0, 1.0);
                self.over(x, y, b.colour, a * c);
            }
        }
    }

    /// A ribbon's top and bottom edges, a pixel wide, so that the one under
    /// the pointer stands out even in a pale good's colour.
    fn edges(&mut self, b: &Band, col: [f32; 3]) {
        let t = b.t.max(0.8);
        let (xa, xb) = (b.x0.min(b.x1).floor().max(0.0) as usize, (b.x0.max(b.x1).ceil() as usize).min(self.w));
        for x in xa..xb {
            let top = b.top(x as f32 + 0.5);
            for y in [top, top + t - 1.0] {
                if y >= 0.0 {
                    self.over(x, y.round() as usize, col, 0.9);
                }
            }
        }
    }

    /// A dashed rule round a rectangle.
    fn dashed(&mut self, p: &Place, col: [f32; 3], a: f32) {
        let (x0, y0, x1, y1) = (p.x.round() as usize, p.y.round() as usize, (p.x + p.w).round() as usize, (p.y + p.h).round() as usize);
        for x in x0..=x1 {
            if (x / 3) % 2 == 0 {
                self.over(x, y0, col, a);
                self.over(x, y1, col, a);
            }
        }
        for y in y0..=y1 {
            if (y / 3) % 2 == 0 {
                self.over(x0, y, col, a);
                self.over(x1, y, col, a);
            }
        }
    }
}

/// The chart painted, sRGB with alpha, four bytes a pixel; what is under the
/// pointer stands out and the rest steps back.
pub fn paint(p: &Plan, lit: Option<Hit>) -> (usize, usize, Vec<u8>) {
    let (w, h) = (p.w.round().max(1.0) as usize, p.h.round().max(1.0) as usize);
    let mut c = Canvas { w, h, px: vec![GROUND; w * h] };
    let m = &p.making;
    let lit_ribbon = |k: usize| match lit {
        None => p.opened.map(|gr| p.routes[k].group == Some(gr)),
        Some(Hit::Ribbon(r)) => Some(r == k),
        Some(Hit::Box(i)) => Some(p.routes[k].from == i || p.routes[k].to == i),
        Some(Hit::Faint(_)) => Some(false),
    };
    for b in &p.bands {
        let a = match lit_ribbon(b.ribbon) {
            None => if b.back { 0.30 } else { 0.62 },
            Some(true) => 0.88,
            Some(false) => 0.16,
        };
        c.band(b, a);
    }
    if let Some(Hit::Ribbon(k)) = lit {
        if let Some(b) = p.bands.iter().find(|b| b.ribbon == k) {
            c.edges(b, [b.colour[0] * 0.55, b.colour[1] * 0.55, b.colour[2] * 0.55]);
        }
    }
    for (i, b) in p.boxes.iter().enumerate() {
        let a = if matches!(lit, Some(Hit::Box(j)) if j == i) { 1.0 } else { 0.92 };
        c.rect(b.x, b.y, b.x + b.w, b.y + b.h, box_colour(m.nodes[i].kind), a);
    }
    for (k, f) in p.faint.iter().enumerate() {
        if let Some(f) = f {
            let a = if lit == Some(Hit::Faint(k)) { 0.9 } else { 0.5 };
            // (one whose idea is found nowhere yet is paler still)
            let a = if m.faint[k].known { a } else { a * 0.6 };
            c.rect(f.x, f.y, f.x + f.w, f.y + f.h, [236.0, 229.0, 214.0], a);
            c.dashed(f, [120.0, 107.0, 92.0], a);
        }
    }
    // TOWN-FLOW-HAND: a box the hand has changed, ruled round in the hand's ink, with a dot at its corner
    let ink = [HAND[0] * 255.0, HAND[1] * 255.0, HAND[2] * 255.0];
    let marked_boxes = p.boxes.iter().enumerate().filter(|(i, _)| m.nodes[*i].kind == Kind::Works && m.nodes[*i].good.is_some_and(|g| marked(m, g)));
    let marked_faint = p.faint.iter().enumerate().filter_map(|(k, f)| f.as_ref().filter(|_| marked(m, m.faint[k].good)).map(|f| (k, f)));
    for b in marked_boxes.map(|x| x.1).chain(marked_faint.map(|x| x.1)) {
        let r = 2.5;
        for (x0, y0, x1, y1) in [(b.x - r, b.y - r, b.x + b.w + r, b.y - r + 1.5), (b.x - r, b.y + b.h + r - 1.5, b.x + b.w + r, b.y + b.h + r), (b.x - r, b.y - r, b.x - r + 1.5, b.y + b.h + r), (b.x + b.w + r - 1.5, b.y - r, b.x + b.w + r, b.y + b.h + r)] {
            c.rect(x0, y0, x1, y1, ink, 0.95);
        }
        c.rect(b.x + b.w + r - 2.0, b.y - r - 4.0, b.x + b.w + r + 4.0, b.y - r + 2.0, ink, 1.0);
    }
    let mut out = Vec::with_capacity(w * h * 4);
    for v in &c.px {
        out.extend_from_slice(&[v[0].round().clamp(0.0, 255.0) as u8, v[1].round().clamp(0.0, 255.0) as u8, v[2].round().clamp(0.0, 255.0) as u8, 255]);
    }
    (w, h, out)
}

fn image(w: usize, h: usize, px: Vec<u8>) -> Image {
    use bevy::asset::RenderAssetUsages;
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
    let mut img = Image::new(Extent3d { width: w as u32, height: h as u32, depth_or_array_layers: 1 }, TextureDimension::D2, px, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD);
    img.sampler = bevy::image::ImageSampler::linear();
    img
}

// ---------------------------------------------------------------- the systems

fn spawn_panel(mut commands: Commands) {
    commands.spawn((
        crate::layout::Place::fill(crate::layout::Slot::Wide),
        Node {
            padding: UiRect::all(Val::Px(PAD)),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(4.0),
            border_radius: BorderRadius::all(Val::Px(16.0)),
            ..default()
        },
        // (the paper of the cards, without their touch of see-through: the chart is read closely)
        BackgroundColor(PAPER.with_alpha(1.0)),
        BoxShadow::new(Color::srgba(0.25, 0.18, 0.10, 0.18), Val::Px(0.0), Val::Px(3.0), Val::Px(0.0), Val::Px(10.0)),
        Interaction::default(),
        FocusPolicy::Block,
        GlobalZIndex(12),
        Visibility::Hidden,
        FlowPanel,
    ));
}

/// The town picked, while the clock is at the present.
fn town_picked(picked: &Picked) -> Option<usize> {
    match picked.what.map(thing_of) {
        Some(Thing::Town(t)) => Some(t),
        _ => None,
    }
}

/// The chip in a town's card, drawn again only when the town picked changes.
fn card_chip(mut commands: Commands, font: Res<UiFont>, picked: Res<Picked>, tl: Res<Timeline>, data: Res<Data>, live: Res<Live>, q: Query<(Entity, Option<&Children>), With<MakingBlock>>, mut drawn: Local<Option<Option<usize>>>) {
    let town = town_picked(&picked).filter(|_| at_present(&tl, &data, &live));
    if *drawn == Some(town) {
        return;
    }
    let Ok((e, children)) = q.single() else { return };
    if let Some(ch) = children {
        for c in ch.iter() {
            commands.entity(c).despawn();
        }
    }
    if town.is_some() {
        let f = font.0.clone();
        commands.entity(e).with_children(|p| {
            p.spawn(Node { margin: UiRect::top(Val::Px(6.0)), column_gap: Val::Px(8.0), align_items: AlignItems::Center, ..default() }).with_children(|row| {
                crate::ui::chip_button(row, &f, "Making", false, INK, OpenMaking);
                row.spawn(text(&f, "what it makes, from what, for whom (key K)", 11.5, MUTED));
            });
        });
    }
    *drawn = Some(town);
}

/// Open from the card's chip or with K; follow the town picked; close with
/// Close, Escape, K, or when no town is picked.
#[allow(clippy::too_many_arguments)]
fn open_close(
    open: Query<&Interaction, (Changed<Interaction>, With<OpenMaking>)>,
    close: Query<&Interaction, (Changed<Interaction>, With<CloseMaking>)>,
    keys: Res<ButtonInput<KeyCode>>,
    note: Option<Res<crate::note::NoteLine>>,
    data: Res<Data>,
    mut picked: ResMut<Picked>,
    mut flow: ResMut<Flow>,
) {
    // a script's `point:town:NAME`: the town picked by its name and its making opened, as a
    // click on the town and then on Making would (a town's square is not where a script can
    // know it is, once works stand on its market place)
    if let Some(name) = flow.point.as_deref().and_then(|p| p.strip_prefix("town:")).map(|n| n.trim().to_lowercase()) {
        flow.point = None;
        match data.r.header.towns.iter().position(|t| t.name.to_lowercase() == name) {
            Some(t) => {
                picked.what = Some(crate::Pick::Town(t));
                picked.stamp += 1;
                flow.town = Some(t);
            }
            None => println!("making: there is no town called {name}"),
        }
        return;
    }
    let town = town_picked(&picked);
    // K opens the making of the town picked, and shuts it again (Lexi 15), unless a note is being typed
    let key = keys.just_pressed(KeyCode::KeyK) && !note.is_some_and(|n| n.open());
    if key && flow.town.is_some() {
        flow.town = None;
        return;
    }
    if open.iter().any(|i| *i == Interaction::Pressed) || (key && town.is_some()) {
        flow.town = town;
    } else if flow.town.is_some() && town.is_some() && flow.town != town {
        flow.town = town;
    }
    if close.iter().any(|i| *i == Interaction::Pressed) || keys.just_pressed(KeyCode::Escape) || town.is_none() {
        flow.town = None;
    }
}

/// Ask for the town's making when the panel opens, and again when a year
/// comes or an order is answered; not while the year turns, and only with
/// the clock at the present.
fn ask(flow: Res<Flow>, tl: Res<Timeline>, data: Res<Data>, live: Res<Live>, game: Res<Game>, mut answers: ResMut<Answers>, mut seen: Local<Option<(usize, usize, u64)>>) {
    let Some(t) = flow.town else {
        *seen = None;
        return;
    };
    let key = (t, data.r.filled, game.answered);
    if *seen == Some(key) || live.turning() || !at_present(&tl, &data, &live) {
        return;
    }
    *seen = Some(key);
    answers.ask(&live, Thing::Making(t));
}

/// What the panel shows, to tell whether it must be drawn again.
#[derive(Clone, PartialEq, Debug)]
enum Shown {
    Shut,
    Asking(usize),
    Refused(String),
    Chart(Box<Making>, (u32, u32), bool, Option<usize>),
}

#[allow(clippy::too_many_arguments)]
fn draw(
    mut commands: Commands,
    font: Res<UiFont>,
    answers: Res<Answers>,
    tl: Res<Timeline>,
    data: Res<Data>,
    live: Res<Live>,
    cameras: Query<&Camera, With<crate::MainCam>>,
    mut flow: ResMut<Flow>,
    mut images: ResMut<Assets<Image>>,
    mut q: Query<(Entity, &mut Visibility, Option<&Children>), With<FlowPanel>>,
    mut drawn: Local<Option<Shown>>,
    mut seen: Local<Option<(u64, Option<usize>, (u32, u32), bool, Option<usize>)>>,
    mut kept: Local<Option<(Handle<Image>, (usize, usize))>>,
) {
    // The camera also knows the size of a scripted picture, which has no window.
    let Some(win) = cameras.single().ok().and_then(Camera::logical_viewport_size) else { return };
    // nothing can have changed unless an answer came, the town or the window changed, or the
    // clock went to the past or came back (a making is a few hundred ribbons: it is not
    // copied and compared every frame)
    if seen.as_ref().is_some_and(|s| s.1 != flow.town) {
        flow.opened = None;
        flow.menu = None;
    }
    let came = (answers.version, flow.town, (win.x as u32, win.y as u32), at_present(&tl, &data, &live), flow.opened);
    if *seen == Some(came) {
        return;
    }
    *seen = Some(came);
    let now = match flow.town {
        None => Shown::Shut,
        Some(t) => match answers.get(Thing::Making(t)) {
            None => Shown::Asking(t),
            Some(Err(why)) => Shown::Refused(why.clone()),
            Some(Ok(told)) => match &told.making {
                Some(m) if m.town == t => Shown::Chart(Box::new(m.clone()), came.2, came.3, flow.opened),
                _ => Shown::Asking(t),
            },
        },
    };
    if drawn.as_ref() == Some(&now) {
        return;
    }
    let t_draw = Instant::now();
    let Ok((e, mut vis, children)) = q.single_mut() else { return };
    if let Some(ch) = children {
        for c in ch.iter() {
            commands.entity(c).despawn();
        }
    }
    flow.hit = None;
    flow.plan = None;
    flow.image = None;
    flow.painted = None;
    flow.painting = None;
    *vis = if now == Shown::Shut { Visibility::Hidden } else { Visibility::Inherited };
    let f = font.0.clone();
    match &now {
        Shown::Shut => {}
        Shown::Asking(_) => {
            commands.entity(e).with_children(|p| {
                head(p, &f, "The making", None);
                p.spawn(text(&f, "Asking the simulation...", 13.0, MUTED));
            });
        }
        Shown::Refused(why) => {
            commands.entity(e).with_children(|p| {
                head(p, &f, "The making", None);
                p.spawn(text(&f, why, 13.0, MUTED));
            });
        }
        Shown::Chart(m, _, present, opened) => {
            let t0 = Instant::now();
            let mut size = chart_size(win);
            let layout = KeyLayout::new(m, size.x, *opened);
            size.y = (size.y - layout.height()).max(160.0);
            let pl = plan(m, size.x, size.y, *opened);
            let t1 = Instant::now();
            // the picture of the year before stays until the new painting comes (`painter`),
            // if it is of the same size; else a bare sheet of the chart's paper
            let (w, h) = (pl.w.round().max(1.0) as usize, pl.h.round().max(1.0) as usize);
            let same = kept.as_ref().filter(|(_, size)| *size == (w, h)).map(|k| k.0.clone());
            let handle = match same {
                Some(h) => h,
                None => {
                    let h_new = images.add(image(w, h, [GROUND[0] as u8, GROUND[1] as u8, GROUND[2] as u8, 255].repeat(w * h)));
                    *kept = Some((h_new.clone(), (w, h)));
                    h_new
                }
            };
            println!(
                "making: {} in {}: {} boxes, {} ribbons ({} back), {} faint kinds, {} columns; laid out in {:.1} ms",
                m.name,
                m.year,
                m.nodes.len(),
                m.ribbons.iter().filter(|r| r.from != r.to).count(),
                m.ribbons.iter().filter(|r| r.back).count(),
                m.faint.len(),
                m.cols,
                1e3 * (t1 - t0).as_secs_f64()
            );
            println!("making: {} flows by group, {}, {} thin, {} dropped", pl.budget.count, pl.budget.foot(), money(pl.budget.thin), money(pl.budget.dropped));
            commands.entity(e).with_children(|p| {
                head(p, &f, &format!("How {} made its living in {}", m.name, m.year), Some((*present, &m.said)));
                p.spawn((
                    Node { width: Val::Px(size.x), height: Val::Px(size.y), margin: UiRect::top(Val::Px(4.0)), flex_shrink: 0.0, ..default() },
                    ImageNode { image: handle.clone(), ..default() },
                    Interaction::default(),
                    RelativeCursorPosition::default(),
                    FlowChart,
                ))
                .with_children(|c| labels(c, &f, &pl));
                key(p, &f, &pl, &layout);
            });
            flow.plan = Some(Arc::new(pl));
            flow.generation += 1;
            flow.image = Some(handle);
        }
    }
    if flow.town.is_some() {
        println!("making: the panel drawn again in {:.1} ms on the main thread", t_draw.elapsed().as_secs_f64() * 1e3);
    }
    *drawn = Some(now);
}

/// The panel's title, and its Close.
fn head(p: &mut ChildSpawnerCommands, f: &Handle<Font>, title: &str, info: Option<(bool, &str)>) {
    p.spawn(Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, column_gap: Val::Px(12.0), ..default() }).with_children(|row| {
        row.spawn(Node { flex_direction: FlexDirection::Column, ..default() }).with_children(|col| {
            let mut name = col.spawn(text(f, title, 20.0, INK));
            if let Some((_, said)) = info {
                let tip = TipBody { term: "Making".into(), says: words::plain(said), ..default() };
                name.insert((Interaction::default(), Tip::new(title, tip)));
            }
            if matches!(info, Some((false, _))) {
                crate::ui::badge(col, f, "Past year", "The clock is looking back: the chart is of the last year closed, and follows the present.");
            }
        });
        crate::ui::chip_button(row, f, "Close", false, INK, CloseMaking);
    });
}

/// Reserve a caption's actual line before allocating room to the left.
/// In particular the labels at the right edge run towards the last firms,
/// not away from them. Keep the count intact when a name has to shorten.
struct Caption {
    x: f32,
    y: f32,
    width: f32,
    right: bool,
    text: String,
    ink: Color,
}

fn captions(p: &Plan) -> Vec<Caption> {
    let m = &p.making;
    let cols = m.cols.max(2);
    let step = (p.w - 2.0 * SIDE - BOX_MAX) / (cols - 1) as f32;
    let mut names = Vec::new();
    for (i, b) in p.boxes.iter().enumerate() {
        let x = &m.nodes[i];
        let figure = if x.kind.makes() {
            format!("{} {}", sum(x.hands), if x.hands.round() == 1.0 { "worker" } else { "workers" })
        } else if x.kind == Kind::Households {
            format!("{} people", sum(x.hands))
        } else {
            money(x.through())
        };
        let ink = if x.kind == Kind::Works && x.good.is_some_and(|g| marked(m, g)) { HAND_INK } else { INK };
        names.push((b, x.col, x.label.clone(), format!("  {figure}"), ink));
    }
    for (k, fp) in p.faint.iter().enumerate() {
        if let Some(b) = fp {
            let fk = &m.faint[k];
            let since = m.hand_of(fk.good).map_or(0, |k| k.standing.len());
            let words = if since > 0 {
                format!("{} ({} new)", fk.label, since)
            } else if fk.known {
                format!("{} (none here)", fk.label)
            } else {
                format!("{} (found nowhere yet)", fk.label)
            };
            let ink = if marked(m, fk.good) { HAND_INK } else { MUTED.with_alpha(if fk.known { 0.8 } else { 0.68 }) };
            names.push((b, fk.col, words, String::new(), ink));
        }
    }
    names.sort_by_key(|(_, col, ..)| std::cmp::Reverse(*col));
    let measure = |s: &str| word_width(s, 11.0) + 4.0;
    let mut labels: Vec<Caption> = Vec::new();
    for (b, col, mut name, mut figure, ink) in names {
        let y = b.y - LABEL + 1.0;
        let edge = labels.iter().filter(|l| (l.y - y).abs() < LABEL).map(|l| l.x - 6.0).fold(p.w - SIDE, f32::min);
        let last = col == cols - 1;
        let left = if last { p.w - SIDE - step * 0.83 } else { (b.x - step * 0.42).max(SIDE) };
        let room = edge - left;
        if measure(&figure) + 32.0 > room {
            figure.clear();
        }
        let mut text = format!("{name}{figure}");
        while measure(&text) > room && name.pop().is_some() {
            text = format!("{}…{figure}", name.trim_end());
        }
        let width = measure(&text);
        let x = if last { edge - width } else { (b.x - 2.0).min(edge - width) };
        labels.push(Caption { x, y, width, right: last, text, ink });
    }
    labels
}

fn labels(c: &mut ChildSpawnerCommands, f: &Handle<Font>, p: &Plan) {
    for label in captions(p) {
        let node = Node {
            position_type: PositionType::Absolute,
            top: Val::Px(label.y),
            left: if label.right { Val::Auto } else { Val::Px(label.x) },
            right: if label.right { Val::Px(p.w - label.x - label.width) } else { Val::Auto },
            max_width: Val::Px(label.width),
            padding: UiRect::horizontal(Val::Px(2.0)),
            ..default()
        };
        c.spawn((node, BackgroundColor(PAPER.with_alpha(0.88)), FocusPolicy::Pass)).with_children(|t| {
            t.spawn((text(f, &label.text, 11.0, label.ink), TextLayout::default().with_no_wrap()));
        });
    }
    // the words under the pointer, hidden until it rests on something
    c.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            top: Val::Px(0.0),
            max_width: Val::Px(400.0),
            padding: UiRect::axes(Val::Px(10.0), Val::Px(7.0)),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(2.0),
            border: UiRect::all(Val::Px(1.0)),
            border_radius: BorderRadius::all(Val::Px(8.0)),
            ..default()
        },
        BackgroundColor(Color::srgb(1.0, 0.99, 0.96)),
        BorderColor::all(RULE),
        FocusPolicy::Pass,
        Visibility::Hidden,
        GlobalZIndex(13),
        FlowTip,
    ));
}

#[derive(Component)]
struct Swatch(usize);

/// Lay the key out before the picture. Keep a section together if it
/// fits, repeat its name on a continuation, and reserve every line.
/// The measurements include room for the space either side of a swatch.
#[derive(Clone, Debug)]
struct KeyPart {
    section: usize,
    groups: Vec<usize>,
    width: f32,
}

#[derive(Clone, Debug, Default)]
struct KeyLayout {
    lines: Vec<Vec<KeyPart>>,
    compact: bool,
    focus: Vec<Vec<usize>>,
}

const ROW: f32 = 19.0;
const KEY_GAP: f32 = 16.0;

fn word_width(s: &str, size: f32) -> f32 {
    let em: f32 = s.chars().map(|c| match c {
        ' ' | 'i' | 'j' | 'l' | 'I' | '.' | ',' | '\'' => 0.30,
        'f' | 't' | 'r' => 0.45,
        'm' | 'w' | 'M' | 'W' => 0.93,
        c if c.is_uppercase() => 0.75,
        _ => 0.60,
    }).sum();
    (em * size).ceil()
}

impl KeyLayout {
    fn height(&self) -> f32 {
        ROW * (self.lines.len() + self.focus.len().saturating_sub(1)) as f32
    }

    fn new(m: &Making, width: f32, opened: Option<usize>) -> Self {
        let k = &m.key;
        let mut here = vec![false; k.groups.len()];
        for r in &m.ribbons {
            if r.from != r.to && r.value > 0.0 {
                here[k.group_of[r.good]] = true;
            }
        }
        let compact = here.iter().filter(|&&b| b).count() > 24;
        let mut parts = Vec::new();
        for (s, section) in k.sections.iter().enumerate() {
            let title = word_width(&section.label, 12.0) + if compact { 22.0 } else { 6.0 };
            let empty = || KeyPart { section: s, width: title, groups: Vec::new() };
            let mut part = empty();
            for &gr in section.groups.iter().filter(|&&gr| here[gr]) {
                let w = word_width(&k.groups[gr].label, if compact { 10.5 } else { 11.5 }) + if compact { 18.0 } else { 25.0 };
                if !part.groups.is_empty() && part.width + w > width {
                    parts.push(part);
                    part = empty();
                }
                part.width += w;
                part.groups.push(gr);
            }
            if !part.groups.is_empty() {
                parts.push(part);
            }
        }
        let mut lines = Vec::new();
        let mut line = Vec::new();
        let mut used = 0.0;
        for part in parts {
            if !line.is_empty() && used + part.width > width {
                lines.push(std::mem::take(&mut line));
                used = 0.0;
            }
            used += part.width + KEY_GAP;
            line.push(part);
        }
        if !line.is_empty() {
            lines.push(line);
        }
        let mut focus = Vec::new();
        if let Some(gr) = opened {
            // The first row shares the foot with the count. Keep the plot
            // still when a group opens, except for unusually long lists.
            let mut used = 272.0;
            let mut row = Vec::new();
            for &g in &k.groups[gr].goods {
                let w = 30.0 + word_width(&m.good_label[g], 12.0);
                if used + w > width {
                    focus.push(std::mem::take(&mut row));
                    used = 0.0;
                }
                row.push(g);
                used += w;
            }
            focus.push(row);
        }
        Self { lines, compact, focus }
    }
}

fn key(p: &mut ChildSpawnerCommands, f: &Handle<Font>, pl: &Plan, layout: &KeyLayout) {
    let k = &pl.making.key;
    let compact = layout.compact;
    let row = || Node { height: Val::Px(ROW), flex_shrink: 0.0, align_items: AlignItems::Center, ..default() };
    let dash = |w: f32| Node { width: Val::Px(w), height: Val::Px(11.0), border_radius: BorderRadius::all(Val::Px(2.0)), ..default() };
    p.spawn(Node { flex_direction: FlexDirection::Column, flex_shrink: 0.0, ..default() }).with_children(|table| {
        for line in &layout.lines {
            table.spawn(Node { column_gap: Val::Px(KEY_GAP), ..row() }).with_children(|r| {
                for part in line {
                    let s = part.section;
                    let section = &k.sections[s];
                    r.spawn(Node { column_gap: Val::Px(6.0), ..row() }).with_children(|items| {
                        if compact {
                            items.spawn((dash(10.0), BackgroundColor(goods_list::section_colour(k, s))));
                        }
                        items.spawn(text(f, &section.label, 12.0, INK));
                        for &gr in &part.groups {
                            let name = &k.groups[gr].label;
                            let [red, green, blue] = colour(k, gr, None);
                            let swatch = Color::srgb(red / 255.0, green / 255.0, blue / 255.0);
                            let active = pl.opened == Some(gr);
                            let fill = if active { crate::ui::BTN_DOWN } else { Color::NONE };
                            items.spawn((Node { column_gap: Val::Px(2.0), border_radius: BorderRadius::all(Val::Px(4.0)), ..row() }, BackgroundColor(fill))).with_children(|g| {
                                let prompt = if active { "Gather the goods in this group." } else { "Follow this group's goods separately." };
                                let tip = TipBody { term: name.clone(), says: words::plain(prompt), ..default() };
                                g.spawn((Interaction::default(), FocusPolicy::Block, Node { width: Val::Px(if compact { 10.0 } else { 17.0 }), justify_content: JustifyContent::Center, ..row() }, Swatch(gr), Tip::new(name, tip))).with_children(|b| {
                                    let mut chip = dash(if compact { 6.0 } else { 13.0 });
                                    if active {
                                        chip.border = UiRect::all(Val::Px(1.0));
                                    }
                                    b.spawn((chip, BackgroundColor(swatch), BorderColor::all(INK)));
                                });
                                tips::spawn_pieces(g, f, &[Piece::Link(Link::Group(gr), name.clone())], if compact { 10.5 } else { 11.5 }, INK, None, Node { flex_shrink: 0.0, ..default() });
                            });
                        }
                    });
                }
            });
        }
    });
    p.spawn(Node { flex_direction: FlexDirection::Column, flex_shrink: 0.0, ..default() }).with_children(|foot| {
        let count = pl.budget.foot();
        if let Some(gr) = pl.opened {
            for (i, names) in layout.focus.iter().enumerate() {
                foot.spawn(Node { justify_content: JustifyContent::FlexEnd, column_gap: Val::Px(10.0), ..row() }).with_children(|r| {
                    if i == 0 {
                        r.spawn(text(f, &count, 12.0, MUTED));
                        r.spawn(Node { flex_grow: 1.0, ..default() });
                    }
                    for &g in names {
                        let [red, green, blue] = colour(k, gr, Some(g));
                        r.spawn(Node { column_gap: Val::Px(4.0), ..row() }).with_children(|item| {
                            item.spawn((dash(11.0), BackgroundColor(Color::srgb(red / 255.0, green / 255.0, blue / 255.0))));
                            item.spawn(text(f, &pl.making.good_label[g], 12.0, INK));
                        });
                    }
                });
            }
        } else {
            foot.spawn(Node { justify_content: JustifyContent::SpaceBetween, ..row() }).with_children(|r| {
                r.spawn(text(f, &count, 12.0, MUTED));
                crate::ui::how_to_read(r, f, "Click a colour to follow its flows, or a name to open its card.");
            });
        }
    });
}

/// What is under the pointer (or a script's pointer): its words beside it,
/// at once, and the chart painted again with it standing out (`painter`),
/// only when it changes.
fn hover(
    mut commands: Commands,
    font: Res<UiFont>,
    mut flow: ResMut<Flow>,
    chart: Query<(&RelativeCursorPosition, &ComputedNode), With<FlowChart>>,
    mut tip: Query<(Entity, &mut Node, &mut Visibility, Option<&Children>), With<FlowTip>>,
) {
    let Some(pl) = flow.plan.clone() else { return };
    let (at, hit_now) = match flow.point.as_deref() {
        Some(words) => match find(&pl, words) {
            Some(h) => (Some(spot(&pl, h)), Some(h)),
            None => (None, None),
        },
        None => {
            let at = chart.single().ok().and_then(|(rel, node)| {
                let n = rel.normalized?;
                let size = node.size() * node.inverse_scale_factor();
                Some((n + Vec2::splat(0.5)) * size)
            });
            (at, at.and_then(|a| hit(&pl, a)))
        }
    };
    if hit_now == flow.hit {
        return;
    }
    flow.hit = hit_now;
    let Ok((e, mut node, mut vis, children)) = tip.single_mut() else { return };
    if let Some(ch) = children {
        for c in ch.iter() {
            commands.entity(c).despawn();
        }
    }
    let mut lines: Vec<String> = match hit_now {
        Some(Hit::Box(i)) => pl.making.nodes[i].said.clone(),
        Some(Hit::Faint(k)) => std::iter::once(format!("{} (none here)", pl.making.faint[k].label)).chain(pl.making.faint[k].said.iter().cloned()).collect(),
        Some(Hit::Ribbon(k)) => pl.routes[k].words(&pl.making),
        None => Vec::new(),
    };
    // TOWN-FLOW-HAND: what the hand did to a kind, and that a click offers what it may do
    if let Some(g) = hit_now.and_then(|h| menu_key(&pl, h)).map(|k| k.0) {
        if let Some(k) = pl.making.hand_of(g) {
            lines.extend(k.by_hand.iter().cloned());
            lines.extend(k.methods.iter().filter(|x| x.forbidden).map(|x| format!("{} is turned off here by hand.", x.label)));
        }
        lines.push("Click it for what the hand may do here.".to_string());
    }
    // (the words step aside while a menu is open)
    if flow.menu.is_some() {
        lines.clear();
    }
    if let (Some(at), false) = (at, lines.is_empty()) {
        // beside the pointer, on the side with room
        let right = at.x < 0.55 * pl.w;
        node.left = if right { Val::Px(at.x + 14.0) } else { Val::Auto };
        node.right = if right { Val::Auto } else { Val::Px(pl.w - at.x + 14.0) };
        node.top = Val::Px((at.y - 20.0).clamp(0.0, (pl.h - 160.0).max(0.0)));
        *vis = Visibility::Inherited;
        let f = font.0.clone();
        commands.entity(e).with_children(|t| {
            for (n, l) in lines.iter().enumerate() {
                t.spawn(text(&f, l, if n == 0 { 13.0 } else { 11.5 }, if n == 0 { INK } else { MUTED }));
            }
        });
        println!("making: under the pointer: {}", lines.join(" | "));
    } else {
        *vis = Visibility::Hidden;
    }
}

/// The chart is painted off the main thread, so that the view never waits
/// for it: a painting is begun when the picture does not show what is lit
/// now and none is under way, and laid into the chart's image when it comes,
/// if the plan it was made from is still the one drawn.
fn painter(mut flow: ResMut<Flow>, mut images: ResMut<Assets<Image>>) {
    if let Some((generation, lit, task, t0)) = flow.painting.as_mut() {
        let Some(px) = check_ready(task) else { return };
        let (generation, lit, ms) = (*generation, *lit, t0.elapsed().as_secs_f64() * 1e3);
        flow.painting = None;
        if generation != flow.generation {
            return;
        }
        if let Some(mut img) = flow.image.as_ref().and_then(|h| images.get_mut(h)) {
            img.data = Some(px);
        }
        flow.painted = Some(lit);
        println!("making: painted in {ms:.1} ms, off the main thread");
    }
    let Some(pl) = flow.plan.clone() else { return };
    if flow.painted == Some(flow.hit) {
        return;
    }
    let lit = flow.hit;
    let task = AsyncComputeTaskPool::get().spawn(async move { paint(&pl, lit).2 });
    flow.painting = Some((flow.generation, lit, task, Instant::now()));
}

// ---------------------------------------------------------------- TOWN-FLOW-HAND: the hand on the panel
//
// Every view is also a handle (docs/designs/sandbox.md at v0.6.0, "Built: the hand on a
// town's making"). A click on a box of works opens a small card of what the
// hand may do to that kind here: build another, close one, close all and
// forbid the kind, and each way of making its good, with which is in use, to
// turn off or on again or (an idea found nowhere yet) to find here. A click
// on a faint kind offers to build one, or to find its idea. Each chip sends
// one edit under the tray's own guards (`sandbox::send_as`: the hand works
// only in the present, one thing at a time), and its answer goes up as the
// tray's do. Building and closing one are the tray's very edits, judged by the
// same function (`edits::best_build`, `edits::works_offered`); the rest are
// `Edit::Forbid`, `Edit::Allow` and `Edit::CloseKind`. What the menu offers
// comes with the making from the game's thread (`Making::hand`), so the view
// never waits for it. A script opens a menu with `point:menu:NAME`.

/// The hand's ink, as the tray's (`sandbox::HAND_INK`), for the painting.
const HAND: [f32; 3] = [0.13, 0.24, 0.45];
use crate::sandbox::{Tool, HAND_INK};
use isostate_core::edits::Edit;

/// Whether the hand has changed the kind that makes good g here: an edit of
/// it in the town's news, or a way of making it turned off.
fn marked(m: &Making, g: usize) -> bool {
    m.hand_of(g).is_some_and(|k| !k.by_hand.is_empty() || k.methods.iter().any(|x| x.forbidden))
}

/// The kind a box or faint kind stands for, as the menu keys it: its good,
/// and whether it is faint. None for a box of another sort (the land, the
/// households, the smaller kinds together).
fn menu_key(p: &Plan, h: Hit) -> Option<(usize, bool)> {
    match h {
        Hit::Box(i) => p.making.nodes[i].good.filter(|_| p.making.nodes[i].kind == Kind::Works).map(|g| (g, false)),
        Hit::Faint(k) => Some((p.making.faint[k].good, true)),
        Hit::Ribbon(_) => None,
    }
}

/// Where a kind stands on the chart.
fn menu_place(p: &Plan, key: (usize, bool)) -> Option<&Place> {
    if key.1 {
        p.making.faint.iter().position(|f| f.good == key.0).and_then(|k| p.faint[k].as_ref())
    } else {
        p.making.nodes.iter().position(|n| n.kind == Kind::Works && n.good == Some(key.0)).map(|i| &p.boxes[i])
    }
}

/// A chip of the menu: its words, the edit it sends and the tool whose answer
/// it is (or why it is refused, said when it is pressed), and the line beside it.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub label: String,
    pub edit: Result<Edit, String>,
    pub tool: Tool,
    /// terms and figures under the chip
    pub line: String,
    /// what the chip does, said in its line's tooltip
    pub tip: String,
}

/// The menu of a kind: its title, what the hand did to it here, the chips for
/// the kind as a whole, and a row for each way of making its good (its words,
/// and the chip that turns it off or on, or finds it here).
#[derive(Clone, Debug, PartialEq)]
pub struct Menu {
    pub title: String,
    pub done: Vec<String>,
    pub items: Vec<Item>,
    pub head: String,
    /// what turning a way off does, in the head's tooltip
    pub head_tip: String,
    pub ways: Vec<(String, Option<Item>)>,
}

fn cap(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or_else(String::new, |first| first.to_uppercase().chain(c).collect())
}

fn sum(x: f64) -> String {
    isostate_core::util::fmt_thousands_f0(x)
}

/// The menu for the kind that makes good g (faint or not) in making `m`, on
/// an island `width` squares wide; None where the making has no hand for it.
pub fn menu_for(m: &Making, g: usize, faint: bool, width: usize) -> Option<Menu> {
    let k = m.hand_of(g)?;
    let good = m.good_label.get(g).map_or(String::new(), |s| s.to_lowercase());
    let title = if faint {
        m.faint.iter().find(|f| f.good == g).map_or(cap(&good), |f| f.label.clone())
    } else {
        m.nodes.iter().find(|n| n.kind == Kind::Works && n.good == Some(g)).map_or(cap(&good), |n| n.label.clone())
    };
    let works = Tool::Works;
    let mut items = Vec::new();
    let known_faint = faint && m.faint.iter().find(|f| f.good == g).is_some_and(|f| f.known);
    if !faint || known_faint {
        let label = if faint { "Build one here" } else { "Build another here" };
        items.push(match &k.build {
            Ok(o) => Item {
                label: label.into(),
                edit: Ok(Edit::BuildWorks { method: o.method.clone(), cell: o.cell }),
                tool: works,
                // the tray's own quote (an edit given at 1 January is carried out then, and any
                // other waits for the next 1 January), and where the site is
                line: format!("{} · Site {}", crate::sandbox::quote(&o.label, o.cost, o.ret, "1 January"), crate::sandbox::site_words(o.cell, width)),
                tip: String::new(),
            },
            Err(why) => Item { label: label.into(), edit: Err(format!("{}: nothing was built.", cap(why))), tool: works, line: "None offered".into(), tip: format!("None is offered: {why}.") },
        });
    }
    if let Some(s) = k.standing.first() {
        let n = k.standing.len();
        items.push(Item {
            label: "Close one".into(),
            edit: Ok(Edit::CloseWorks { works: s.works }),
            tool: works,
            line: format!(
                "{} · {} · smallest of {n}",
                s.name,
                if s.plant < 0.05 { "no equipment yet".to_string() } else { format!("up to {} {good}/mo", if s.plant < 10.0 { format!("{:.1}", s.plant) } else { sum(s.plant) }) }
            ),
            tip: format!("Closes {} ({}), the smallest of the {n}, at the year's turn.", s.name, s.label.to_lowercase()),
        });
        items.push(Item {
            label: "Close all and forbid this kind here".into(),
            edit: Ok(Edit::CloseKind { town: m.town, good: k.good_name.clone() }),
            tool: works,
            line: format!("{n} works · at the year's turn"),
            tip: format!("Closes all {n} at the year's turn, and turns off every way of making {good} in {}.", m.name),
        });
    }
    if faint && !known_faint {
        if let Some(x) = k.methods.iter().find(|x| x.discover.is_some()) {
            items.push(Item {
                label: "Discover it here".into(),
                edit: Ok(crate::sandbox::discover_edit(x.discover.clone().unwrap_or_default(), m.town)),
                tool: Tool::Idea,
                line: format!("{} · 25% of {} at once", x.label, m.name),
                tip: format!("{} is found in {} at once, by hand: a quarter of the town knows it, and it spreads from there.", x.label, m.name),
            });
        }
    }
    let ways = k
        .methods
        .iter()
        .map(|x| {
            let off = Item { label: format!("Turn off {}", x.label), edit: Ok(Edit::Forbid { town: m.town, method: x.name.clone() }), tool: works, line: String::new(), tip: String::new() };
            if x.forbidden {
                let on = Item { label: format!("Turn on {}", x.label), edit: Ok(Edit::Allow { town: m.town, method: x.name.clone() }), tool: works, line: String::new(), tip: String::new() };
                let left = match x.standing { 0 => String::new(), 1 => ", still used by one firm".into(), n => format!(", still used by {n} firms") };
                (format!("{}: turned off here by hand{left}", x.label), Some(on))
            } else if x.standing > 0 {
                (format!("{} in use, {} {} here", x.label, x.standing, if x.standing == 1 { "firm" } else { "firms" }), Some(off))
            } else if x.known {
                (format!("{}: known here, used by none", x.label), Some(off))
            } else if let Some(idea) = &x.discover {
                let find = Item { label: format!("Discover {} here", x.label), edit: Ok(crate::sandbox::discover_edit(idea.clone(), m.town)), tool: Tool::Idea, line: String::new(), tip: String::new() };
                (format!("{}: found nowhere yet", x.label), Some(find))
            } else if x.towns > 0 {
                (format!("{}: known in {} town{}, not here yet", x.label, x.towns, if x.towns == 1 { "" } else { "s" }), None)
            } else {
                (format!("{}: found, and not known here yet", x.label), None)
            }
        })
        .collect();
    let head = format!("Ways of making {good}");
    let head_tip = "Turning off a method stops new firms using it. Existing firms keep it until they close. A way known in other towns comes here along the trade.".to_string();
    Some(Menu { title, done: k.by_hand.clone(), items, head, head_tip, ways })
}

/// The menu's card.
#[derive(Component)]
struct FlowMenu;

/// A chip of the menu.
#[derive(Component, Clone)]
struct HandChip(Item);

/// Open a menu with a click on a box of works or a faint kind (or a script's
/// `point:menu:NAME`), shut it with a click elsewhere on the chart; a chip
/// pressed sends its edit under the tray's guards, or says why it is refused.
#[allow(clippy::too_many_arguments)]
fn menus(
    mut flow: ResMut<Flow>,
    chart: Query<&Interaction, (Changed<Interaction>, With<FlowChart>)>,
    chips: Query<(&Interaction, &HandChip), Changed<Interaction>>,
    swatches: Query<(&Interaction, &Swatch), Changed<Interaction>>,
    mut sb: ResMut<Sandbox>,
    tl: Res<Timeline>,
    data: Res<Data>,
    live: Res<Live>,
    mut game: ResMut<Game>,
    mut toasts: ResMut<crate::Toasts>,
    time: Res<Time>,
) {
    if flow.town.is_none() {
        flow.menu = None;
        return;
    }
    let Some(pl) = flow.plan.clone() else { return };
    // A swatch, or its ribbon, opens the group. The name links to the card.
    if let Some(name) = flow.point.as_deref().and_then(|p| p.strip_prefix("group:")).map(|s| s.trim().to_lowercase()) {
        flow.point = None;
        flow.menu = None;
        flow.opened = pl.making.key.groups.iter().position(|g| g.name == name || g.label.to_lowercase() == name);
        return;
    }
    let on_chart = chart.iter().any(|i| *i == Interaction::Pressed);
    let swatch = swatches.iter().find(|(i, _)| **i == Interaction::Pressed).map(|(_, s)| s.0);
    let ribbon = match flow.hit {
        Some(Hit::Ribbon(k)) if on_chart => pl.routes[k].group,
        _ => None,
    };
    if let Some(gr) = swatch.or(ribbon) {
        flow.opened = (flow.opened != Some(gr)).then_some(gr);
        flow.menu = None;
        return;
    }
    // a script's menu
    if let Some(name) = flow.point.as_deref().and_then(|p| p.strip_prefix("menu:")).map(str::to_string) {
        flow.point = None;
        let shut = name.trim().eq_ignore_ascii_case("none");
        flow.menu = if shut { None } else { find(&pl, &name).and_then(|h| menu_key(&pl, h)) };
        match flow.menu {
            Some((g, _)) => println!("making: the hand's menu of {}", pl.making.good_label.get(g).map_or("", |s| s.as_str())),
            None if shut => println!("making: the hand's menu shut"),
            None => println!("making: no menu for {name}"),
        }
        return;
    }
    if on_chart {
        let key = flow.hit.and_then(|h| menu_key(&pl, h));
        flow.menu = if key == flow.menu { None } else { key };
    }
    // a menu whose kind is gone from the chart is shut
    if flow.menu.is_some_and(|k| menu_place(&pl, k).is_none()) {
        flow.menu = None;
    }
    for (i, chip) in &chips {
        if *i != Interaction::Pressed {
            continue;
        }
        let now = time.elapsed_secs();
        match &chip.0.edit {
            Err(why) => {
                toasts.say("orders_refused", why, "By hand", now);
                println!("making: refused: {why}");
            }
            Ok(edit) => match crate::sandbox::send_as(chip.0.tool, edit.clone(), &mut sb, &tl, &data, &live, &mut game) {
                Ok(()) => println!("making: by hand from the panel: {}", serde_json::to_string(edit).unwrap_or_default()),
                Err(why) => {
                    toasts.say("orders_refused", why, "By hand", now);
                    println!("making: refused: {why}");
                }
            },
        }
    }
}

/// The menu's card, drawn again when it opens or shuts or a new plan is drawn
/// (each answer, so after each edit).
fn draw_menu(
    mut commands: Commands,
    font: Res<UiFont>,
    data: Res<Data>,
    mut flow: ResMut<Flow>,
    chart: Query<Entity, With<FlowChart>>,
    old: Query<Entity, With<FlowMenu>>,
    mut tip: Query<&mut Visibility, With<FlowTip>>,
) {
    let now = (flow.generation, flow.menu);
    if flow.menu_drawn == Some(now) {
        return;
    }
    flow.menu_drawn = Some(now);
    for e in &old {
        commands.entity(e).despawn();
    }
    let (Some(pl), Some(key)) = (flow.plan.clone(), flow.menu) else { return };
    let (Some(menu), Some(at), Ok(chart)) = (menu_for(&pl.making, key.0, key.1, data.r.w), menu_place(&pl, key), chart.single()) else { return };
    if let Ok(mut v) = tip.single_mut() {
        *v = Visibility::Hidden;
    }
    let f = font.0.clone();
    let right = at.x < 0.55 * pl.w;
    let mut node = Node {
        position_type: PositionType::Absolute,
        top: Val::Px((at.y - 12.0).clamp(0.0, (pl.h - 360.0).max(0.0))),
        width: Val::Px(380.0),
        padding: UiRect::axes(Val::Px(12.0), Val::Px(9.0)),
        flex_direction: FlexDirection::Column,
        row_gap: Val::Px(4.0),
        border: UiRect::all(Val::Px(1.5)),
        border_radius: BorderRadius::all(Val::Px(10.0)),
        ..default()
    };
    if right {
        node.left = Val::Px(at.x + at.w + 14.0);
    } else {
        node.right = Val::Px(pl.w - at.x + 14.0);
    }
    println!("making: menu of {}: {}; {}", menu.title, menu.items.iter().map(|i| i.label.as_str()).collect::<Vec<_>>().join(", "), menu.ways.iter().map(|w| w.0.as_str()).collect::<Vec<_>>().join("; "));
    commands.entity(chart).with_children(|c| {
        c.spawn((node, BackgroundColor(Color::srgb(1.0, 0.99, 0.96)), BorderColor::all(HAND_INK.with_alpha(0.7)), Interaction::default(), FocusPolicy::Block, GlobalZIndex(14), FlowMenu)).with_children(|card| {
            card.spawn(text(&f, &format!("By hand: {}", menu.title), 14.0, HAND_INK));
            // what the hand did to this kind here: a term and a count, the lines (the newest three) in its tooltip
            if !menu.done.is_empty() {
                let lines: Vec<String> = menu.done.iter().rev().take(3).rev().cloned().collect();
                let term = format!("Done by hand here \u{b7} {}", menu.done.len());
                card.spawn((text(&f, &term, 11.0, HAND_INK.with_alpha(0.85)), Tip::new(&term, TipBody { term: term.clone(), says: words::plain(lines.join("\n")), ..default() })));
            }
            for item in &menu.items {
                card.spawn(Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(1.0), margin: UiRect::top(Val::Px(3.0)), ..default() }).with_children(|row| {
                    row.spawn(Node::default()).with_children(|r| crate::ui::chip_button(r, &f, &item.label, false, HAND_INK, HandChip(item.clone())));
                    if !item.line.is_empty() {
                        // the line is terms and figures; what the chip does is in its tooltip
                        let mut line = row.spawn(Node::default());
                        if !item.tip.is_empty() {
                            line.insert(Tip::new(&item.label, TipBody { term: item.label.clone(), says: words::plain(item.tip.clone()), ..default() }));
                        }
                        line.with_children(|l| crate::ui::money_line(l, &f, &item.line, 11.0, if item.edit.is_ok() { INK } else { MUTED }));
                    }
                });
            }
            card.spawn((Node { margin: UiRect::top(Val::Px(6.0)), ..default() }, text(&f, &menu.head, 11.0, MUTED), Tip::new(&menu.head, TipBody { term: menu.head.clone(), says: words::plain(menu.head_tip.clone()), ..default() })));
            for (words, chip) in &menu.ways {
                card.spawn(Node { column_gap: Val::Px(8.0), align_items: AlignItems::Center, flex_wrap: FlexWrap::Wrap, ..default() }).with_children(|row| {
                    row.spawn(text(&f, words, 11.5, INK));
                    if let Some(item) = chip {
                        crate::ui::chip_button(row, &f, &item.label, false, HAND_INK, HandChip(item.clone()));
                    }
                });
            }
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use isostate_core::making::{GoodFlow, Node as MNode, Ribbon};

    fn node(kind: Kind, label: &str, col: usize, hands: f64, vin: f64, vout: f64) -> MNode {
        MNode { kind, label: label.into(), col, hands, works: 0.0, value_in: vin, value_out: vout, good: None, said: vec![label.into()] }
    }

    fn ribbon(from: usize, to: usize, good: usize, value: f64) -> Ribbon {
        Ribbon { from, to, good, qty: value, value, back: false, carry: 0.0, said: vec!["a ribbon".into()] }
    }

    /// A small town: farms and a pit, a mill and a smithy, households and the outside.
    fn making() -> Making {
        let nodes = vec![
            node(Kind::FromTowns, "From other towns", 0, 0.0, 0.0, 20.0),
            node(Kind::Land, "Farmland", 0, 500.0, 0.0, 100.0),
            node(Kind::Land, "Colliery", 0, 100.0, 0.0, 40.0),
            node(Kind::Works, "Mill", 1, 50.0, 30.0, 60.0),
            node(Kind::Works, "Smithy", 2, 20.0, 30.0, 40.0),
            node(Kind::Households, "Households", 3, 3000.0, 170.0, 0.0),
            node(Kind::ToTowns, "To other towns", 3, 0.0, 30.0, 0.0),
        ];
        let ribbons = vec![
            ribbon(1, 3, 0, 30.0),
            ribbon(1, 5, 0, 70.0),
            ribbon(2, 4, 1, 20.0),
            ribbon(2, 5, 1, 20.0),
            ribbon(0, 4, 2, 10.0),
            ribbon(0, 5, 3, 10.0),
            ribbon(3, 5, 4, 50.0),
            ribbon(3, 6, 4, 10.0),
            ribbon(4, 6, 5, 20.0),
            ribbon(4, 5, 5, 20.0),
        ];
        Making {
            town: 0,
            name: "Testham".into(),
            year: 1800,
            cols: 4,
            nodes,
            ribbons,
            faint: vec![isostate_core::making::Faint { good: 6, label: "Glassworks".into(), col: 2, said: vec!["glass".into()], known: true }],
            goods: vec![GoodFlow::default()],
            good_label: ["Grain", "Coal", "Iron", "Wool", "Cloth", "Tools", "Glass"].iter().map(|s| s.to_string()).collect(),
            good_colour: ["#d6b85a", "#2e2b28", "#5b6670", "#e8e1cf", "#a8476b", "#6e5b45", "#9fd0c8"].iter().map(|s| s.to_string()).collect(),
            key: {
                let names: Vec<_> = ["grain", "coal", "iron", "wool", "cloth", "tools", "glass"].into_iter().map(str::to_string).collect();
                let c = isostate_core::tree::game_content_at(isostate_core::tree::GAME_STAGE);
                GoodsKey::over(&names, &names, &c.goods_sections, &c.goods_groups)
            },
            hands: 670.0,
            said: String::new(),
            hand: Vec::new(),
        }
    }

    #[test]
    fn a_plan_stacks_boxes_apart_and_each_boxs_ribbons_side_by_side_within_it() {
        let m = making();
        let p = plan(&m, 900.0, 500.0, None);
        // every box inside the chart, none over another in its column, room for its name above
        for (i, b) in p.boxes.iter().enumerate() {
            assert!(b.x >= 0.0 && b.x + b.w <= p.w + 0.01 && b.y >= LABEL && b.y + b.h <= p.h + 0.01, "{}: {b:?}", m.nodes[i].label);
            for (j, o) in p.boxes.iter().enumerate() {
                if i != j && m.nodes[i].col == m.nodes[j].col {
                    assert!(b.y + b.h + LABEL <= o.y + 0.01 || o.y + o.h + LABEL <= b.y + 0.01, "{} and {} overlap", m.nodes[i].label, m.nodes[j].label);
                }
            }
            // a box is as tall as the value through it, on the plan's one scale
            assert!((b.h - (m.nodes[i].through() as f32 * p.scale).max(2.0)).abs() < 1e-3);
        }
        // a box's ribbons out lie within its right side, and its ribbons in within its left
        for (i, b) in p.boxes.iter().enumerate() {
            let outs: Vec<&Band> = p.bands.iter().filter(|x| p.routes[x.ribbon].from == i).collect();
            let ins: Vec<&Band> = p.bands.iter().filter(|x| p.routes[x.ribbon].to == i).collect();
            for x in &outs {
                assert!(x.y0 >= b.y - 1e-3 && x.y0 + x.t <= b.y + b.h + 1e-3 && (x.x0 - (b.x + b.w)).abs() < 1e-3);
            }
            for x in &ins {
                assert!(x.y1 >= b.y - 1e-3 && x.y1 + x.t <= b.y + b.h + 1e-3 && (x.x1 - b.x).abs() < 1e-3);
            }
            let sum_out: f32 = outs.iter().map(|x| x.t).sum();
            assert!((sum_out - m.nodes[i].value_out as f32 * p.scale).abs() < 1e-2);
        }
        // the wider the hands, the wider the box: the farms are the widest
        let widest = (0..p.boxes.len()).max_by(|&a, &b| p.boxes[a].w.total_cmp(&p.boxes[b].w)).unwrap();
        assert_eq!(m.nodes[widest].label, "Farmland");
        // and the faint kind found room in its column
        assert!(p.faint[0].is_some());
    }

    #[test]
    fn the_pointer_finds_a_box_a_ribbon_and_a_faint_kind_and_a_script_names_them() {
        let m = making();
        let p = plan(&m, 900.0, 500.0, None);
        for i in 0..m.nodes.len() {
            let b = &p.boxes[i];
            assert_eq!(hit(&p, Vec2::new(b.x + 0.5 * b.w, b.centre())), Some(Hit::Box(i)));
            assert_eq!(find(&p, &m.nodes[i].label[..4]), Some(Hit::Box(i)), "{}", m.nodes[i].label);
        }
        // the middle of each ribbon wide enough to point at is that ribbon, or one drawn over it that
        // is thinner, or a box it passes behind
        for b in p.bands.iter().filter(|b| b.t >= 2.0) {
            let x = b.x0 + 0.5 * (b.x1 - b.x0);
            match hit(&p, Vec2::new(x, b.top(x) + 0.5 * b.t)) {
                Some(Hit::Ribbon(k)) => assert!(k == b.ribbon || p.bands.iter().find(|o| o.ribbon == k).unwrap().t <= b.t),
                Some(Hit::Box(i)) => assert!(p.boxes[i].x > b.x0 && p.boxes[i].x < b.x1, "ribbon {} found box {i} not on its way", b.ribbon),
                other => panic!("ribbon {} found {other:?}", b.ribbon),
            }
        }
        let Some(Hit::Ribbon(k)) = find(&p, "grain>house") else { panic!("no grain for the households") };
        assert_eq!(p.routes[k].ribbons, [1]);
        assert_eq!(find(&p, "glass"), Some(Hit::Faint(0)));
        assert_eq!(find(&p, "nothing of the kind"), None);
        assert_eq!(hit(&p, Vec2::new(p.w - 1.0, 1.0)), None);
    }

    /// TOWN-FLOW-HAND: the hand's figures for the small town's mill (cloth, good 4) and its faint glassworks.
    fn with_hand() -> Making {
        use isostate_core::edits::Offer;
        use isostate_core::making::{KindHand, MethodHand, Standing};
        let way = |m: usize, name: &str, standing: usize, known: bool, discover: Option<&str>| MethodHand {
            method: m,
            name: name.into(),
            label: name.replace('_', " "),
            standing,
            known,
            found: discover.is_none(),
            towns: 1,
            forbidden: false,
            discover: discover.map(str::to_string),
            recipe: String::new(),
        };
        let mut m = making();
        m.nodes[3].good = Some(4);
        m.hand = vec![
            KindHand {
                good: 4,
                good_name: "cloth".into(),
                standing: vec![Standing { works: 17, name: "Testham Mill".into(), label: "Powered mill".into(), plant: 40.0 }, Standing { works: 9, name: "Testham Mill No. 2".into(), label: "Powered mill".into(), plant: 80.0 }],
                methods: vec![way(3, "handloom_weaving", 0, true, None), way(4, "powered_mill", 2, true, None), way(5, "power_loom_shed", 0, false, Some("power_loom_shed"))],
                build: Ok(Offer { method: "powered_mill".into(), label: "Powered mill".into(), cell: 2 * 100 + 7, cost: 9000.0, ret: 0.21 }),
                by_hand: Vec::new(),
            },
            KindHand { good: 6, good_name: "glass".into(), standing: Vec::new(), methods: vec![way(8, "glass_cone", 0, true, None)], build: Err("none would pay: the best, glass cone on 3, 4, would return -12% a year at last year's prices".into()), by_hand: Vec::new() },
        ];
        m
    }

    #[test]
    fn a_boxs_menu_offers_the_trays_own_edits_and_each_way_of_making_its_good() {
        let m = with_hand();
        let menu = menu_for(&m, 4, false, 100).expect("the mill has a menu");
        let labels: Vec<&str> = menu.items.iter().map(|i| i.label.as_str()).collect();
        assert_eq!(labels, ["Build another here", "Close one", "Close all and forbid this kind here"]);
        // Build another here and Close one are the Works tool's very edits
        let (build, close) = crate::sandbox::works_tool_edits(207, "powered_mill", 17);
        assert_eq!(menu.items[0].edit, Ok(build));
        assert_eq!(menu.items[1].edit, Ok(close), "the smallest is closed");
        assert!(menu.items[0].line.starts_with("Powered mill · Cost £9,000 · Expected return "), "{}", menu.items[0].line);
        assert!(menu.items[0].line.ends_with("Start 1 January · Site 15 km E \u{b7} 5 km S"), "{}", menu.items[0].line);
        assert_eq!(menu.items[2].edit, Ok(Edit::CloseKind { town: 0, good: "cloth".into() }));
        // each way: in use or known, turned off; found nowhere, found here (the Idea tool's edit)
        assert_eq!(menu.ways.len(), 3);
        assert!(menu.ways[1].0.contains("in use, 2 firms"), "{:?}", menu.ways[1]);
        assert_eq!(menu.ways[1].1.as_ref().map(|i| i.edit.clone()), Some(Ok(Edit::Forbid { town: 0, method: "powered_mill".into() })));
        let find = menu.ways[2].1.as_ref().unwrap();
        assert_eq!((find.label.as_str(), find.tool), ("Discover power loom shed here", Tool::Idea));
        assert_eq!(find.edit, Ok(crate::sandbox::discover_edit("power_loom_shed".into(), 0)));
        // turned off by hand, the way offers to be turned on, and the box is marked
        let mut off = with_hand();
        off.hand[0].methods[1].forbidden = true;
        let menu = menu_for(&off, 4, false, 100).unwrap();
        assert_eq!(menu.ways[1].1.as_ref().map(|i| i.edit.clone()), Some(Ok(Edit::Allow { town: 0, method: "powered_mill".into() })));
        assert!(marked(&off, 4) && !marked(&m, 4));
        let p = plan(&off, 900.0, 500.0, None);
        assert_ne!(paint(&p, None).2, paint(&plan(&m, 900.0, 500.0, None), None).2, "the mark is painted");
        // a faint kind none would pay for: Build one here says why, in the core's words, when pressed
        let faint = menu_for(&m, 6, true, 100).unwrap();
        assert_eq!(faint.items.len(), 1);
        assert_eq!(faint.items[0].label, "Build one here");
        let why = faint.items[0].edit.clone().unwrap_err();
        assert!(why.starts_with("None would pay: the best, glass cone") && why.ends_with("nothing was built."), "{why}");
        // only a kind of works has a menu
        let pl = plan(&m, 900.0, 500.0, None);
        assert_eq!(menu_key(&pl, Hit::Box(3)), Some((4, false)));
        assert_eq!(menu_key(&pl, Hit::Box(1)), None, "the land has none");
        assert_eq!(menu_key(&pl, Hit::Faint(0)), Some((6, true)));
    }

    #[test]
    fn a_painting_lights_what_is_pointed_at_and_a_pale_good_is_darkened() {
        let m = making();
        let p = plan(&m, 600.0, 400.0, None);
        let (w, h, plain) = paint(&p, None);
        assert_eq!((w, h, plain.len()), (600, 400, 600 * 400 * 4));
        let (_, _, lit) = paint(&p, Some(Hit::Box(3)));
        assert_ne!(plain, lit);
        // wool's pale colour is made darker, grain's is kept
        assert!(on_paper([232.0, 225.0, 207.0])[0] < 232.0);
        assert_eq!(on_paper([214.0, 184.0, 90.0]), [214.0, 184.0, 90.0]);
    }

    #[test]
    fn opening_a_group_separates_its_goods_but_never_changes_a_box() {
        let mut m = making();
        m.ribbons[5].carry = 1.25;
        m.ribbons.push(ribbon(0, 5, 4, 8.0));
        m.nodes[0].value_out += 8.0;
        m.nodes[5].value_in += 8.0;
        let gr = m.key.group_of[3];
        let pl = plan(&m, 900.0, 500.0, None);
        let Some(Hit::Ribbon(i)) = find(&pl, "wool>households") else { panic!("no wool and cloth") };
        let together = &pl.routes[i];
        assert_eq!((together.value, together.ribbons.len()), (18.0, 2));
        let words = together.words(&m).join(" ");
        assert!(words.find("Wool  £10").unwrap() < words.find("Cloth  £8").unwrap());
        assert!(words.contains("Transport  £1.25"));
        let apart = plan(&m, pl.w, pl.h, Some(gr));
        assert_eq!(apart.boxes, pl.boxes);
        assert_eq!(apart.budget.count, pl.budget.count + 1);
        assert_ne!(colour(&m.key, gr, Some(3)), colour(&m.key, gr, Some(4)));
        assert_ne!(paint(&pl, None).2, paint(&apart, None).2);
    }

    #[test]
    fn the_small_flows_share_a_thread_for_each_pair_or_are_counted_but_not_painted() {
        let route = |to, value| Route { from: 0, to, group: Some(0), value, ..default() };
        let (routes, b) = budget(vec![route(1, 100.0), route(2, 0.3), route(2, 0.35), route(3, 0.15)], 1.0, None);
        assert_eq!((routes.len(), b.drawn, b.count), (2, 1, 4));
        assert_eq!((routes[1].group, routes[1].to), (None, 2));
        assert!((b.thin - 0.65).abs() < 1e-8 && (b.dropped - 0.15).abs() < 1e-8);
        assert!((b.total - b.coloured - b.thin - b.dropped).abs() < 1e-8);
    }

    /// The even-numbered goods have local makers. Most have a second source
    /// outside the town. Each firm uses earlier goods, and a few also supply
    /// a by-product. Rank the firms by output and give them their real boxes
    /// before pooling each good. Include enough small trades to test both cuts.
    fn large_town() -> Making {
        use isostate_core::making::{WorksBox, works_boxes};
        let fixture = include_str!("../tests/fixtures/goods300.toml");
        let (key, _) = goods_list::fixture_key(fixture).unwrap();
        let data: toml::Value = toml::from_str(fixture).unwrap();
        let labels: Vec<_> = data["good"].as_array().unwrap().iter().map(|g| g["label"].as_str().unwrap().to_string()).collect();
        let n = labels.len();
        let mut seed = 7u64;
        let mut draw = |range: usize| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            (seed >> 32) as usize % range
        };
        let mut firms: Vec<_> = (0..n).step_by(2).map(|g| (g, (10 + draw(100)) as f64)).collect();
        firms.sort_by(|a, b| b.1.total_cmp(&a.1));
        let mut nodes = vec![
            node(Kind::FromTowns, "From other towns", 0, 0.0, 0.0, 0.0),
            node(Kind::Households, "Households", 4, 32000.0, 0.0, 0.0),
            node(Kind::ToTowns, "To other towns", 4, 0.0, 0.0, 0.0),
        ];
        let boxes = works_boxes(&firms, &key);
        let mut supplies = vec![vec![0]; n];
        let mut buyers = vec![vec![1, 2]; n];
        for (&(g, v), &b) in firms.iter().zip(&boxes) {
            let (kind, name) = match b {
                WorksBox::Own => (Kind::Works, labels[g].clone()),
                WorksBox::Section(s) => (Kind::OtherWorks, format!("{}, {} kinds", key.sections[s].label, boxes.iter().filter(|&&other| b == other).count())),
                WorksBox::Other => (Kind::OtherWorks, "Other works".to_string()),
            };
            let i = nodes.iter().position(|node| node.label == name).unwrap_or_else(|| {
                nodes.push(node(kind, &name, 1 + (g * 3 / n), 0.0, 0.0, 0.0));
                nodes.len() - 1
            });
            nodes[i].hands += v;
            supplies[g].push(i);
            if g % 14 == 0 && g + 1 < n {
                supplies[g + 1].push(i);
            }
            for _ in 0..10 {
                if g > 0 {
                    buyers[draw(g)].push(i);
                }
            }
        }
        let mut ribbons = Vec::new();
        for g in 0..n {
            buyers[g].sort_unstable();
            buyers[g].dedup();
            for &from in &supplies[g] {
                for &to in &buyers[g] {
                    let v = 100_000.0 / (1.0 + draw(100) as f64).powf(1.75);
                    nodes[from].value_out += v;
                    nodes[to].value_in += v;
                    let mut r = ribbon(from, to, g, v);
                    r.back = from != to && nodes[from].col >= nodes[to].col;
                    ribbons.push(r);
                }
            }
        }
        Making { name: "Made-up goods".into(), year: 2049, nodes, ribbons, good_label: labels, cols: 5, key, ..default() }
    }

    fn check_captions(p: &Plan) {
        let labels = captions(p);
        for (i, a) in labels.iter().enumerate() {
            assert!(a.x >= 0.0 && a.x + a.width <= p.w && a.y >= 0.0 && a.y + LABEL <= p.h, "{}", a.text);
            for b in labels.iter().take(i) {
                assert!((a.y - b.y).abs() >= LABEL || a.x + a.width <= b.x || b.x + b.width <= a.x, "{} and {}", a.text, b.text);
            }
        }
    }

    fn check_large(m: &Making, width: f32, height: f32) -> Plan {
        assert!((1_700..2_500).contains(&m.ribbons.len()), "{} ribbons", m.ribbons.len());
        let layout = KeyLayout::new(m, width, None);
        assert!(layout.compact);
        let mut named = Vec::new();
        for line in &layout.lines {
            let w = line.iter().map(|part| part.width).sum::<f32>() + KEY_GAP * line.len().saturating_sub(1) as f32;
            assert!(w <= width, "{w} > {width}");
            named.extend(line.iter().flat_map(|part| part.groups.iter().copied()));
        }
        assert_eq!(named, (0..m.key.groups.len()).collect::<Vec<_>>());
        let p = plan(m, width, height - layout.height(), None);
        check_captions(&p);
        let total: f64 = m.ribbons.iter().filter(|r| r.from != r.to).map(|r| r.value).sum();
        let drawn: f64 = p.routes.iter().filter(|r| r.group.is_some()).map(|r| r.value).sum();
        let thin: f64 = p.routes.iter().filter(|r| r.group.is_none()).map(|r| r.value).sum();
        assert_eq!(p.bands.len(), p.routes.len());
        assert!(p.budget.drawn <= MOST_FLOWS && p.budget.drawn < p.budget.count);
        assert!(p.budget.thin > 0.0 && p.budget.dropped > 0.0);
        assert!((total - drawn - thin - p.budget.dropped).abs() < 1e-8 * total);
        for (i, b) in p.boxes.iter().enumerate() {
            assert!(b.y >= LABEL && b.y + b.h <= p.h);
            for (j, o) in p.boxes.iter().enumerate().take(i) {
                if m.nodes[i].col == m.nodes[j].col {
                    assert!(b.y + b.h + LABEL <= o.y || o.y + o.h + LABEL <= b.y);
                }
            }
        }
        p
    }

    #[test]
    fn three_hundred_goods_fit_and_every_flow_is_counted() {
        let m = large_town();
        for window in [Vec2::new(1280.0, 720.0), Vec2::new(1600.0, 1000.0)] {
            let size = chart_size(window);
            let p = check_large(&m, size.x, size.y);
            let (w, h, rgba) = paint(&p, None);
            assert_eq!(rgba.len(), w * h * 4);
        }
    }

    /// ISOSTATE_MAKING_SHOTS points at the private directory for this check.
    #[test]
    #[ignore]
    fn paint_the_made_up_town() {
        let m = large_town();
        let size = chart_size(Vec2::new(1600.0, 1000.0));
        let p = check_large(&m, size.x, size.y);
        let t = Instant::now();
        for _ in 0..10 {
            std::hint::black_box(plan(&m, p.w, p.h, None));
        }
        let layout = t.elapsed().as_secs_f64() * 100.0;
        let t = Instant::now();
        let (w, h, px) = paint(&p, None);
        for _ in 1..10 {
            std::hint::black_box(paint(&p, None));
        }
        let ms = t.elapsed().as_secs_f64() * 100.0;
        println!("{} goods, {} boxes, {} ribbons ({} outside own use), {} groups, {:?}, plan {layout:.3} ms, paint {ms:.3} ms",
            m.good_label.len(), m.nodes.len(), m.ribbons.len(), m.ribbons.iter().filter(|r| r.from != r.to).count(), m.key.groups.len(), p.budget);
        if let Some(dir) = std::env::var_os("ISOSTATE_MAKING_SHOTS") {
            let path = std::path::PathBuf::from(dir);
            image(w, h, px).try_into_dynamic().unwrap().save(path.join("made-up-flows.png")).unwrap();
            // The UI adds text and the key to this layer. Keep their geometry
            // beside it for looking at the layout without starting a game.
            let labels: Vec<_> = captions(&p).into_iter().map(|l| (l.x, l.y, l.width, l.right, l.text)).collect();
            let key = KeyLayout::new(&m, p.w, None);
            let mut rows = Vec::new();
            for line in key.lines {
                let mut row = Vec::new();
                for part in line {
                    let s = part.section;
                    let groups: Vec<_> = part.groups.iter().map(|&g| (&m.key.groups[g].label, colour(&m.key, g, None))).collect();
                    row.push((&m.key.sections[s].label, &m.key.sections[s].hue, part.width, groups));
                }
                rows.push(row);
            }
            let plate = serde_json::json!({ "title": m.name, "labels": labels, "key": rows, "foot": p.budget.foot() });
            std::fs::write(path.join("made-up-layout.json"), plate.to_string()).unwrap();
        }
    }

    /// The ordinary chart at the three window sizes, including the case
    /// where the last firms' labels approach the sinks from the other side.
    #[test]
    #[ignore]
    fn measure_the_towns_in_1900() {
        use isostate_core::{making::town_making, save::Game};
        let mut game = Game::small_to(7, 0, 0, 2050).unwrap();
        while game.sim.year < 1901 {
            if game.month().unwrap() {
                game.turn();
            }
        }
        let st = &game.sim.st;
        for t in (0..st.town_name.len()).filter(|&t| st.town_active[t]) {
            let m = town_making(&game.sim, t).unwrap();
            for window in [Vec2::new(1280.0, 720.0), Vec2::new(1600.0, 1000.0), Vec2::new(1920.0, 1080.0)] {
                let size = chart_size(window);
                let key = KeyLayout::new(&m, size.x, None);
                let h = size.y - key.height();
                let start = Instant::now();
                let p = plan(&m, size.x, h, None);
                let layout = start.elapsed().as_secs_f64() * 1e3;
                check_captions(&p);
                if window.x == 1600.0 {
                    let start = Instant::now();
                    for _ in 0..5 {
                        std::hint::black_box(paint(&p, None));
                    }
                    let ms = start.elapsed().as_secs_f64() * 200.0;
                    let original = m.ribbons.iter().filter(|r| r.from != r.to).count();
                    let other = m.nodes.iter().any(|n| n.label == "Other works");
                    println!("{} {original} original, Other works {other}, {:?}, plan {layout:.3} ms, paint {ms:.3} ms", m.name, p.budget);
                }
            }
        }
    }
}
