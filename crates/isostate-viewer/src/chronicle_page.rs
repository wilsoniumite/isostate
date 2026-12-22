//! The Chronicle: one wide page over the map that tells the game played so
//! far, opened by its chip in the News panel's head at any year, and once by
//! itself when the last year has been played (docs/designs/screens.md, "The
//! Chronicle"; the core's chronicle is docs/rules/chronicle.md).
//!
//! Top to bottom: the head (the planet, the start, the years); then and now,
//! six terms each with the first year's figure and the present one, taken
//! where the panels take them; one chart of the people and the real wage over
//! every year played, with a tick for each item a history keeps; the kept
//! items themselves under a heading for each half-century, with the player's
//! edits among them in the hand's ink; and at the foot Keep a picture, Close
//! and, when the game is over, Begin again.
//!
//! Only the view: it reads the run the view holds (`Data`) and nothing else,
//! so it never waits for the game's thread, and the game never waits for it.
//! `page` works out what the page says, so that the tests read it without a
//! window; `spawn_body` lays it out, on the card and in the picture alike.
//!
//! Keep a picture lays the whole page, unscrolled, in a picture of its own: a
//! camera of the interface draws it into an image a slice at a time
//! (`SLICE`), each slice taken as the page is moved up under it, and the
//! slices are stitched and written as a PNG into the saves' folder on a thread
//! of their own. A toast says where.

// see the note at the top of ui.rs
#![allow(deprecated)]

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use bevy::camera::{ImageRenderTarget, RenderTarget};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use bevy::render::render_resource::{TextureFormat, TextureUsages};
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured};
use bevy::ui::RelativeCursorPosition;

use crate::replay::{self, Replay};
use crate::sandbox::HAND_INK;
use crate::ui::{self, INK, MUTED, PAPER_2, RULE};
use crate::{clock, Data, UiFont};

/// The page's width, and the room its rows have inside it.
const PAGE_W: f32 = 860.0;
const PAD_X: f32 = 26.0;
/// The chart's room: the page's, less its padding and the room kept for the thumb.
const CHART_W: f32 = PAGE_W - 2.0 * PAD_X - ui::THUMB_ROOM - 4.0;
const CHART_H: f32 = 120.0;
/// What the longest figure of the people ("4.66 million") is wider than the chart's own gutter.
const PEOPLE_ROOM: f32 = 24.0;

/// How tall a slice of the picture is, in pixels: small enough that the slice's
/// camera is never the largest a windowless run has (layout.rs takes the
/// largest camera's room for the window's).
const SLICE: u32 = 640;

/// The card's chip in the News panel's head, which opens the page.
#[derive(Component)]
pub struct OpenChronicle;
#[derive(Component)]
struct PageRoot;
#[derive(Component)]
struct PageHead;
#[derive(Component)]
struct PageBody;
/// The card's foot, under the list and always in sight.
#[derive(Component)]
struct PageFoot;
#[derive(Component)]
struct ClosePage;
#[derive(Component)]
struct KeepPicture;
/// A chip of the page's index: the half-century it scrolls to.
#[derive(Component)]
struct EraChip(i32);
/// The heading of a half-century on the card.
#[derive(Component)]
struct EraHeading(i32);
/// The page laid out for its picture.
#[derive(Component)]
struct PictureRoot;

// ------------------------------------------------------------------ what the page says

/// One term of Then and now: its label, the first year's figure and the present one, and the
/// sentences of its tooltip.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub term: &'static str,
    pub then: String,
    pub now: String,
    pub says: &'static str,
    /// the year the term was highest and its figure then, where the present is well below it
    /// (`highest`): a fall must not read as growth
    pub peak: Option<(i32, String)>,
}

/// The present counts as well below a term's highest year under this share of it. Picked by
/// hand: a tenth is more than a year's swing of the real wage or the labour share, and less
/// than the fall that hid behind a then-and-now of growth (21 December 2026: People "898,375
/// -> 1.03 million" in a game whose people had been 4.41 million about 1940).
pub const WELL_BELOW: f32 = 0.9;

/// The year a term was highest, from the first to year `k`, where the present is well below it
/// and neither the first year nor the present is that year: there the then-and-now row hides
/// a rise and a fall. `at(j)` is the term's figure in year `j`, as its row reads it.
pub fn highest(k: usize, at: impl Fn(usize) -> Option<f32>) -> Option<(usize, f32)> {
    let mut best: Option<(usize, f32)> = None;
    for j in 0..=k {
        if let Some(v) = at(j).filter(|v| v.is_finite()) {
            if best.is_none_or(|(_, b)| v > b) {
                best = Some((j, v));
            }
        }
    }
    let (j, top) = best?;
    let now = at(k)?;
    (j > 0 && j < k && now < WELL_BELOW * top && at(0).is_some_and(|v| v < top)).then_some((j, top))
}

/// An item of the chronicle: its date, its kind, its headline and its sentence, as the News
/// writes them; `hand` for an edit.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub year: f32,
    pub kind: String,
    pub title: String,
    pub text: String,
    pub hand: bool,
}

impl Item {
    /// "Invention · March 1784", or "Edit · March 1784".
    pub fn date_line(&self) -> String {
        let label = if self.hand { "Edit" } else { ui::kind_label(&self.kind) };
        format!("{label}  \u{00b7}  {}", clock::news_month(self.year))
    }
}

/// A half-century and its items, in order.
#[derive(Clone, Debug, PartialEq)]
pub struct Era {
    pub from: i32,
    pub to: i32,
    pub items: Vec<Item>,
}

impl Era {
    /// "1750 to 1799", or "1850 to 1893" for the half-century the game stands in.
    pub fn heading(&self) -> String {
        format!("{} to {}", self.from, self.to)
    }
}

/// The whole page.
#[derive(Clone, Debug, PartialEq)]
pub struct Page {
    pub head: String,
    /// the last year has been played
    pub over: bool,
    pub first_year: i32,
    pub year: i32,
    pub rows: Vec<Row>,
    pub eras: Vec<Era>,
    /// the chart: the people and the real wage, a figure a year played; where the ticks stand
    /// (years from the first) and in what ink
    pub people: Vec<f32>,
    pub wage: Vec<f32>,
    pub ticks: Vec<(usize, [u8; 3])>,
}

/// The tooltips of Then and now: what each term is, and where its figure comes from in the game.
/// (the year's mean, `replay::annual`: 898,375 for 1750 where the clock's card read 917,421 in
/// January 1751, which the tooltip said was the same figure, 21 December 2026)
pub const PEOPLE_SAYS: &str = "Everyone in the region, the mean over the year's months. The clock's card shows the people of the month on the clock.";
pub const TOWNS_SAYS: &str = "The towns with a market of their own. The Towns tab lists them.";
pub const WAGE_SAYS: &str = "What a month's wage buys against the first year. The Markets panel charts it.";
pub const SHARE_SAYS: &str = "Wages as a share of the region's income. The Work half of the Markets panel charts it.";
pub const GOODS_SAYS: &str = "The goods with output by the year's end. The goods list shows the rest greyed.";
pub const LARGEST_SAYS: &str = "The town with the most people in its market area, the town and its country. The Towns tab lists both counts.";
pub const PEAK_SAYS: &str = "The year the term was highest, where it is now well below that. The chart shows the fall.";
/// The head's badge when the last year has been played.
pub const OVER_SAYS: &str = "The game ends with its last year. Begin again opens the start page for a new game.";
/// The chart's How to read it.
pub const CHART_SAYS: &str = "The people in ink, the real wage in blue against the first year. A tick marks each item below.";

/// The start in the page's words, from the words a game says it was begun with
/// (`note::About::settings`: "half settled, the land as it comes"); None for a recorded run.
pub fn start_word(settings: &str) -> Option<&'static str> {
    match settings.split(',').next().map(str::trim) {
        Some("half settled") => Some("half settled"),
        Some("settled whole") => Some("settled"),
        Some("from landfall") => Some("landfall"),
        _ => None,
    }
}

/// "Planet 7 · half settled · 1750 to 1893".
pub fn head(seed: u64, start: Option<&str>, first: i32, year: i32) -> String {
    let mut parts = vec![ui::island_name(seed)];
    parts.extend(start.map(str::to_string));
    parts.push(if year > first { format!("{first} to {year}") } else { format!("{first}") });
    parts.join(" \u{00b7} ")
}

/// A number of people as the clock's card writes it: 8,240, 412,000, 1.37 million.
fn people_words(v: f32) -> String {
    crate::fmt_pop(v)
}

/// How many goods had output by the end of year `k`, as the goods list counts them
/// (`goods_list::listed`); None for a run whose list holds no goods.
pub fn goods_with_output(r: &Replay, k: usize) -> Option<usize> {
    if r.goods.names.is_empty() || r.series_len == 0 {
        return None;
    }
    let t = ((k + 1) * 12).min(r.series_len) - 1;
    Some(crate::goods_list::listed(&r.goods, r, t).iter().filter(|l| **l == crate::goods_list::Listed::Yes).count())
}

/// Then and now: each term's figure in the first year and in year `k`, read where the panels read
/// it. A term the run does not keep is left out.
pub fn rows(r: &Replay, k: usize) -> Vec<Row> {
    let mut out = Vec::new();
    let both = |then: Option<String>, now: Option<String>| then.zip(now);
    // the clock's card: the region's people (`ui::island_figures`)
    if let Some((then, now)) = both(replay::annual(r, "pop", 0).map(people_words), replay::annual(r, "pop", k).map(people_words)) {
        let peak = highest(k, |j| replay::annual(r, "pop", j)).map(|(j, v)| (r.y0 + j as i32, people_words(v)));
        out.push(Row { term: "People", then, now, says: PEOPLE_SAYS, peak });
    }
    // the Towns tab: the towns standing
    let towns = |k: usize| ui::towns_by_size(r, k);
    let (t0, tk) = (towns(0), towns(k));
    if !tk.is_empty() {
        let peak = highest(k, |j| Some(towns(j).len() as f32)).map(|(j, v)| (r.y0 + j as i32, (v as usize).to_string()));
        out.push(Row { term: "Towns", then: t0.len().to_string(), now: tk.len().to_string(), says: TOWNS_SAYS, peak });
    }
    // the Markets panel's first chart: the linked wage over its first year, else the chained,
    // else the fixed basket of 1750
    let wage = crate::work_charts::true_wage(r, None).unwrap_or_else(|| replay::yearly(r, "real_wage"));
    let fig = |v: Option<&f32>| v.filter(|v| v.is_finite()).map(|v| format!("{v:.2}"));
    if let Some((then, now)) = both(fig(wage.first()), fig(wage.get(k))) {
        let peak = highest(k, |j| wage.get(j).copied()).and_then(|(j, v)| fig(Some(&v)).map(|f| (r.y0 + j as i32, f)));
        out.push(Row { term: "Real wage", then, now, says: WAGE_SAYS, peak });
    }
    // the Work half: wages as a share of income
    let share = replay::yearly(r, "acct_share_work");
    let pct = |v: Option<&f32>| v.filter(|v| v.is_finite()).map(|v| format!("{:.1}%", v * 100.0));
    if let Some((then, now)) = both(pct(share.first()), pct(share.get(k))) {
        let peak = highest(k, |j| share.get(j).copied()).and_then(|(j, v)| pct(Some(&v)).map(|f| (r.y0 + j as i32, f)));
        out.push(Row { term: "Labour share", then, now, says: SHARE_SAYS, peak });
    }
    // the goods list: the goods with output
    if let Some((then, now)) = both(goods_with_output(r, 0).map(|n| n.to_string()), goods_with_output(r, k).map(|n| n.to_string())) {
        // (no highest year: a good once made stays listed, so the count never falls, and looking
        // would search every good's months for every year played, on the frame's thread)
        out.push(Row { term: "Goods with output", then, now, says: GOODS_SAYS, peak: None });
    }
    // the Towns tab's first row
    let largest = |v: &[(usize, f32)]| v.first().and_then(|&(t, p)| r.header.towns.get(t).map(|town| format!("{} {}", town.name, people_words(p))));
    if let Some((then, now)) = both(largest(&t0), largest(&tk)) {
        // (the largest is a name and a number: a town that was larger once is told on the Towns tab)
        out.push(Row { term: "Largest market area", then, now, says: LARGEST_SAYS, peak: None });
    }
    out
}

/// The chronicle up to the end of `year`: the items a history keeps (`Event::major`, the
/// chronicle's mark where there is one), and with `hand` every edit, each under its
/// half-century, oldest first. Half-centuries with nothing in them are left out.
pub fn eras(r: &Replay, year: i32, hand: bool) -> Vec<Era> {
    let first = r.y0;
    let mut out: Vec<Era> = Vec::new();
    for e in &r.header.events {
        let y = e.year.floor() as i32;
        if y > year {
            continue;
        }
        let by_hand = hand && e.kind == "hand";
        if !by_hand && !e.major() {
            continue;
        }
        let from = (y.div_euclid(50) * 50).max(first);
        let item = Item { year: e.year, kind: e.kind.clone(), title: e.title.clone(), text: e.text.clone(), hand: by_hand };
        match out.iter_mut().find(|era| era.from == from) {
            Some(era) => era.items.push(item),
            None => out.push(Era { from, to: ((from.div_euclid(50) + 1) * 50 - 1).min(year), items: vec![item] }),
        }
    }
    out.sort_by_key(|e| e.from);
    for era in &mut out {
        // (the news is listed as it came; an edit's item may come a month after a later one)
        era.items.sort_by(|a, b| a.year.total_cmp(&b.year));
    }
    out
}

/// An item's tick ink on the chart: its kind's, or the hand's.
fn tick_ink(item: &Item) -> [u8; 3] {
    let c = if item.hand { HAND_INK } else { ui::kind_colour(&item.kind) }.to_srgba().to_u8_array();
    [c[0], c[1], c[2]]
}

/// The whole page of a run at its year `k` (the newest played), for the planet `seed` and the
/// start `start`; `live` in a game, whose edits are the hand's, and `over` when its last year
/// has been played.
pub fn page(r: &Replay, k: usize, start: Option<&str>, live: bool, over: bool) -> Page {
    let year = r.y0 + k as i32;
    let eras = eras(r, year, live);
    let cut = |v: Vec<f32>| v.into_iter().take(k + 1).collect::<Vec<f32>>();
    let people = cut(replay::yearly(r, "pop"));
    let wage = cut(crate::work_charts::true_wage(r, None).unwrap_or_else(|| replay::yearly(r, "real_wage")));
    let ticks = eras.iter().flat_map(|e| &e.items).map(|i| (((i.year.floor() as i32 - r.y0).max(0) as usize).min(k), tick_ink(i))).collect();
    Page { head: head(r.header.meta.seed, start, r.y0, year), over, first_year: r.y0, year, rows: rows(r, k), eras, people, wage, ticks }
}

// ------------------------------------------------------------------ the card

#[derive(Resource, Default)]
pub struct Chronicle {
    pub open: bool,
    /// raised when the card is to be shown or hidden
    version: u64,
    /// what the card's body was laid from: the year played, the news and its marks
    built: Option<(usize, usize, usize)>,
    /// the last year has been played and the page opened for it, once
    told_over: bool,
    /// a picture being taken
    shot: Option<Shot>,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Chronicle>()
        .add_systems(Startup, spawn_card)
        .add_systems(Update, (open_at_the_end, clicks, era_chips, rebuild, draw, picture).chain());
}

fn spawn_card(mut commands: Commands, font: Res<UiFont>) {
    let f = &font.0;
    commands
        .spawn((
            crate::window_memory::HudTop::default(),
            Node { position_type: PositionType::Absolute, left: Val::Px(0.0), right: Val::Px(0.0), top: Val::Px(90.0), bottom: Val::Px(70.0), justify_content: JustifyContent::Center, ..default() },
            GlobalZIndex(31),
            Visibility::Hidden,
            PageRoot,
            crate::showcase::NotInShowcase,
        ))
        .with_children(|wrap| {
            wrap.spawn((ui::card(Node { flex_direction: FlexDirection::Column, width: Val::Px(PAGE_W), max_height: Val::Percent(100.0), padding: UiRect::axes(Val::Px(PAD_X), Val::Px(18.0)), row_gap: Val::Px(6.0), border_radius: BorderRadius::all(Val::Px(18.0)), ..default() }), RelativeCursorPosition::default()))
                .insert(GlobalZIndex(31))
                .with_children(|c| {
                    let card = c.target_entity();
                    c.spawn(Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, ..default() }).with_children(|row| {
                        row.spawn(ui::text(f, "Chronicle", 22.0, INK));
                        ui::small_button(row, f, "Close", ClosePage);
                    });
                    c.spawn((Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(6.0), flex_shrink: 0.0, ..default() }, PageHead));
                    ui::scroll_list(c, card, Node { flex_grow: 1.0, flex_shrink: 1.0, ..default() }, Node { flex_grow: 1.0, row_gap: Val::Px(4.0), padding: UiRect::right(Val::Px(ui::THUMB_ROOM)), ..default() }, PageBody, |_| {});
                    c.spawn((Node { flex_shrink: 0.0, border: UiRect::top(Val::Px(1.0)), ..default() }, BorderColor::all(RULE), PageFoot));
                });
        });
}

/// The page opens by itself once, when the last year of a game has been played.
fn open_at_the_end(data: Res<Data>, mut ch: ResMut<Chronicle>) {
    if ch.told_over || !data.live || data.r.filled < data.r.ny {
        return;
    }
    ch.told_over = true;
    if !ch.open {
        ch.open = true;
        ch.version += 1;
        ch.built = None;
        println!("chronicle: the last year, {}, is played; the page opens", data.r.y0 + data.latest() as i32);
    }
}

#[allow(clippy::too_many_arguments)]
fn clicks(
    mut ch: ResMut<Chronicle>,
    open: Query<&Interaction, (Changed<Interaction>, With<OpenChronicle>)>,
    close: Query<&Interaction, (Changed<Interaction>, With<ClosePage>)>,
    keep: Query<&Interaction, (Changed<Interaction>, With<KeepPicture>)>,
    keys: Res<ButtonInput<KeyCode>>,
    mut help: Query<&mut Visibility, With<ui::HelpCard>>,
) {
    if open.iter().any(|i| *i == Interaction::Pressed) && !ch.open {
        ch.open = true;
        ch.version += 1;
        // (laid afresh on each opening, so that it opens at the top with what has come since)
        ch.built = None;
        for mut v in &mut help {
            *v = Visibility::Hidden;
        }
    }
    if ch.open && (close.iter().any(|i| *i == Interaction::Pressed) || keys.just_pressed(KeyCode::Escape)) {
        ch.open = false;
        ch.version += 1;
    }
    if keep.iter().any(|i| *i == Interaction::Pressed) && ch.shot.is_none() {
        ch.shot = Some(Shot::Asked);
    }
}

/// A chip of the index scrolls the page to its half-century.
fn era_chips(chips: Query<(&Interaction, &EraChip), Changed<Interaction>>, heads: Query<(&EraHeading, &ComputedNode, &bevy::ui::UiGlobalTransform)>, mut body: Query<(&mut ScrollPosition, &ComputedNode, &bevy::ui::UiGlobalTransform), With<PageBody>>) {
    let Some(era) = chips.iter().find(|(i, _)| **i == Interaction::Pressed).map(|(_, c)| c.0) else { return };
    let Ok((mut s, list, at)) = body.single_mut() else { return };
    let Some((_, node, gt)) = heads.iter().find(|(h, ..)| h.0 == era) else { return };
    let k = list.inverse_scale_factor;
    let (top, list_top) = (gt.translation.y - node.size().y / 2.0, at.translation.y - list.size().y / 2.0);
    let most = ((list.content_size().y - list.size().y) * k).max(0.0);
    s.0.y = (s.0.y + (top - list_top) * k).clamp(0.0, most);
}

/// The head and the body laid again when the page is open and what it shows has moved on.
#[allow(clippy::too_many_arguments)]
fn rebuild(
    mut commands: Commands,
    mut ch: ResMut<Chronicle>,
    data: Res<Data>,
    font: Res<UiFont>,
    about: Option<Res<crate::note::About>>,
    mut images: ResMut<Assets<Image>>,
    mut body: Query<(Entity, &mut ScrollPosition), With<PageBody>>,
    head: Query<Entity, With<PageHead>>,
    foot_row: Query<Entity, With<PageFoot>>,
) {
    if !ch.open {
        return;
    }
    let r = &data.r;
    let k = data.latest();
    let key = (k, r.header.events.len(), r.header.events.iter().filter(|e| e.major()).count());
    if ch.built == Some(key) {
        return;
    }
    let fresh = ch.built.is_none();
    ch.built = Some(key);
    let over = data.live && r.filled >= r.ny;
    let start = about.as_ref().and_then(|a| start_word(&a.settings));
    let pg = page(r, k, start, data.live, over);
    let f = &font.0;
    if let Ok(h) = head.single() {
        commands.entity(h).despawn_children();
        commands.entity(h).with_children(|p| head_rows(p, f, &pg, true));
    }
    let Ok((b, mut scroll)) = body.single_mut() else { return };
    if fresh {
        scroll.0.y = 0.0;
    }
    commands.entity(b).despawn_children();
    commands.entity(b).with_children(|p| {
        spawn_body(p, f, &mut images, &pg);
    });
    // (the foot stays under the list, so that 300 years need no scrolling to reach it)
    if let Ok(e) = foot_row.single() {
        commands.entity(e).despawn_children();
        commands.entity(e).with_children(|p| foot(p, f, over && data.live));
    }
}

fn draw(ch: Res<Chronicle>, mut root: Query<&mut Visibility, With<PageRoot>>, mut drawn: Local<Option<u64>>) {
    if *drawn == Some(ch.version) {
        return;
    }
    *drawn = Some(ch.version);
    for mut v in &mut root {
        v.set_if_neq(if ch.open { Visibility::Inherited } else { Visibility::Hidden });
    }
}

/// The head: the planet, the start and the years, a badge when the game is over, and on the card
/// the index of half-centuries.
fn head_rows(p: &mut ChildSpawnerCommands, f: &Handle<Font>, pg: &Page, index: bool) {
    p.spawn(Node { column_gap: Val::Px(10.0), align_items: AlignItems::Center, ..default() }).with_children(|row| {
        row.spawn(ui::text(f, &pg.head, 15.0, MUTED));
        if pg.over {
            ui::badge(row, f, "Last year played", OVER_SAYS);
        }
    });
    if index && pg.eras.len() > 1 {
        p.spawn(Node { column_gap: Val::Px(4.0), row_gap: Val::Px(4.0), flex_wrap: FlexWrap::Wrap, align_items: AlignItems::Center, margin: UiRect::bottom(Val::Px(4.0)), ..default() }).with_children(|row| {
            for era in &pg.eras {
                ui::chip_button(row, f, &era.from.to_string(), false, HAND_INK, EraChip(era.from));
            }
        });
    }
}

/// Then and now, the chart and the chronicle, on the card and in the picture alike.
fn spawn_body(p: &mut ChildSpawnerCommands, f: &Handle<Font>, images: &mut Assets<Image>, pg: &Page) {
    // then and now: a term and two numbers, the sentence in the term's tooltip
    if !pg.rows.is_empty() {
        p.spawn(Node { flex_direction: FlexDirection::Column, margin: UiRect::bottom(Val::Px(8.0)), ..default() }).with_children(|t| {
            let line = |t: &mut ChildSpawnerCommands, a: &str, b: &str, c: &str, ink: Color, size: f32, tip: Option<crate::tips::Tip>| {
                t.spawn((Node { align_items: AlignItems::Baseline, padding: UiRect::axes(Val::Px(6.0), Val::Px(4.0)), border: UiRect::bottom(Val::Px(1.0)), ..default() }, BorderColor::all(RULE))).with_children(|row| {
                    let mut term = row.spawn((Node { width: Val::Px(220.0), flex_shrink: 0.0, ..default() }, Interaction::default()));
                    if let Some(tip) = tip {
                        term.insert(tip);
                    }
                    term.with_children(|c| {
                        c.spawn(ui::text(f, a, size, ink));
                    });
                    for v in [b, c] {
                        row.spawn(Node { width: Val::Px(260.0), justify_content: JustifyContent::End, flex_shrink: 0.0, ..default() }).with_children(|c| {
                            c.spawn(ui::text(f, v, size, ink));
                        });
                    }
                });
            };
            line(t, "", &pg.first_year.to_string(), &pg.year.to_string(), MUTED, 13.0, None);
            for r in &pg.rows {
                let tip = crate::tips::Tip::new(r.term, crate::tips::TipBody { term: r.term.to_string(), says: crate::words::glossary().pieces(r.says, None), ..default() });
                line(t, r.term, &r.then, &r.now, INK, 15.0, Some(tip));
                // the highest year under the term, where the present is well below it
                if let Some((year, v)) = &r.peak {
                    let term = format!("Highest, {year}");
                    let tip = crate::tips::Tip::new(&term, crate::tips::TipBody { term: term.clone(), says: crate::words::glossary().pieces(PEAK_SAYS, None), ..default() });
                    line(t, &term, "", v, MUTED, 13.0, Some(tip));
                }
            }
        });
    }
    // the chart: the people and the real wage over every year played, a tick for each item below
    if pg.people.iter().any(|v| v.is_finite()) {
        p.spawn(Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(3.0), margin: UiRect::bottom(Val::Px(10.0)), ..default() }).with_children(|col| {
            col.spawn(Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Baseline, ..default() }).with_children(|row| {
                row.spawn(Node { column_gap: Val::Px(14.0), ..default() }).with_children(|key| {
                    key.spawn(ui::text(f, "People", 14.0, INK));
                    key.spawn(ui::text(f, "Real wage (first year = 1)", 14.0, HAND_INK));
                });
                ui::how_to_read(row, f, CHART_SAYS);
            });
            let acc = HAND_INK.to_srgba().to_u8_array();
            let years = pg.people.len();
            let second = pg.wage.iter().any(|v| v.is_finite()).then_some(&pg.wage[..]);
            let c = crate::chart::Chart { width: CHART_W - PEOPLE_ROOM, height: CHART_H, line: &pg.people, second, accent: [acc[0], acc[1], acc[2]], mark: years.saturating_sub(1), years, first_year: pg.first_year, months: false };
            let mut pl = crate::chart::plot(&c);
            // (ticks of one ink at a time; the hand's last, over the news)
            let mut inks: Vec<[u8; 3]> = pg.ticks.iter().map(|t| t.1).collect();
            inks.dedup();
            inks.sort();
            inks.dedup();
            let hand = HAND_INK.to_srgba().to_u8_array();
            inks.sort_by_key(|i| *i == [hand[0], hand[1], hand[2]]);
            for ink in inks {
                let at: Vec<usize> = pg.ticks.iter().filter(|t| t.1 == ink).map(|t| t.0).collect();
                crate::chart::ticks(&mut pl, &c, &at, ink);
            }
            let people = |v: f32| people_words(v);
            let ratio = |v: f32| format!("{v:.2}");
            // (in from the page's edge by what "4.66 million" is wider than the chart's own gutter)
            col.spawn(Node { padding: UiRect::left(Val::Px(PEOPLE_ROOM)), ..default() }).with_children(|col| crate::chart::spawn_painted(col, f, images, &c, pl, &people, &ratio));
        });
    }
    // the chronicle: each half-century, its items oldest first
    for era in &pg.eras {
        p.spawn((ui::text(f, &era.heading(), 17.0, INK), Node { margin: UiRect::top(Val::Px(10.0)), ..default() }, EraHeading(era.from)));
        p.spawn((Node { height: Val::Px(1.0), margin: UiRect::bottom(Val::Px(2.0)), ..default() }, BackgroundColor(RULE)));
        for it in &era.items {
            let colour = if it.hand { HAND_INK } else { ui::kind_colour(&it.kind) };
            let mut row = p.spawn((Node { column_gap: Val::Px(9.0), padding: UiRect::axes(Val::Px(6.0), Val::Px(5.0)), border_radius: BorderRadius::all(Val::Px(6.0)), ..default() }, BackgroundColor(Color::NONE)));
            if it.hand {
                row.insert((BackgroundColor(PAPER_2), BorderColor::all(HAND_INK), Node { column_gap: Val::Px(9.0), padding: UiRect::axes(Val::Px(6.0), Val::Px(5.0)), border: UiRect::left(Val::Px(3.0)), border_radius: BorderRadius::all(Val::Px(6.0)), ..default() }));
            }
            row.with_children(|row| {
                row.spawn((Node { width: Val::Px(9.0), height: Val::Px(9.0), margin: UiRect::top(Val::Px(5.0)), border_radius: BorderRadius::all(Val::Px(5.0)), flex_shrink: 0.0, ..default() }, BackgroundColor(colour)));
                row.spawn(Node { flex_direction: FlexDirection::Column, flex_shrink: 1.0, ..default() }).with_children(|col| {
                    col.spawn(ui::text(f, &it.date_line(), 12.0, colour));
                    col.spawn(ui::text(f, &it.title, 15.5, INK));
                    if !it.text.is_empty() {
                        col.spawn(ui::text(f, &it.text, 13.0, MUTED));
                    }
                });
            });
        }
    }
    if pg.eras.is_empty() {
        p.spawn(ui::text(f, "Nothing yet. Press play.", 14.0, MUTED));
    }
}

/// The foot of the card, under its list: Keep a picture and Close, and Begin again when the game is over.
fn foot(p: &mut ChildSpawnerCommands, f: &Handle<Font>, over: bool) {
    p.spawn(Node { column_gap: Val::Px(8.0), justify_content: JustifyContent::End, align_items: AlignItems::Center, flex_grow: 1.0, margin: UiRect::top(Val::Px(10.0)), ..default() }).with_children(|row| {
        ui::small_button(row, f, "Keep a picture", KeepPicture);
        if over {
            // (to the start page as its own button does: start_page::back_to_page)
            ui::small_button(row, f, "Begin again", crate::start_page::OpenStartPage);
        }
        ui::small_button(row, f, "Close", ClosePage);
    });
}

// ------------------------------------------------------------------ the picture

/// A picture of the page being taken, a slice at a time.
enum Shot {
    /// Keep a picture was pressed
    Asked,
    /// The page laid for its picture under its camera; `wait` frames to go before the next
    /// slice is taken, the slices taken so far, and the one asked for.
    Laying { cam: Entity, root: Entity, target: Handle<Image>, height: Option<u32>, wait: u32, slices: Vec<Image>, asked: Option<Arc<Mutex<Option<Image>>>>, name: String },
    /// Being written on a thread of its own: where to, or why not.
    Writing(Arc<Mutex<Option<Result<PathBuf, String>>>>),
}

/// The picture's name in the saves' folder: "chronicle-planet-7-1893.png", or with a number after
/// it where that is taken.
pub fn picture_name(seed: u64, year: i32, taken: impl Fn(&str) -> bool) -> String {
    let base = format!("chronicle-planet-{seed}-{year}");
    (1..).map(|n| if n == 1 { format!("{base}.png") } else { format!("{base}-{n}.png") }).find(|name| !taken(name)).unwrap_or(base)
}

/// The slices stitched one under another and cut to `height` rows, as RGBA bytes.
pub fn stitch(slices: &[(u32, u32, Vec<u8>)], height: u32) -> Option<(u32, u32, Vec<u8>)> {
    let w = slices.first()?.0;
    if slices.iter().any(|s| s.0 != w) {
        return None;
    }
    let mut px = Vec::with_capacity((w * height * 4) as usize);
    for (_, h, bytes) in slices {
        let rows = (*h).min(height - (px.len() / (w as usize * 4)) as u32);
        px.extend_from_slice(&bytes[..(rows * w * 4) as usize]);
        if px.len() >= (w * height * 4) as usize {
            break;
        }
    }
    let h = (px.len() / (w as usize * 4)) as u32;
    Some((w, h, px))
}

/// Write RGBA bytes as a PNG.
fn write_png(path: &std::path::Path, w: u32, h: u32, px: &[u8]) -> Result<(), String> {
    let file = std::fs::File::create(path).map_err(|e| crate::saves::plainly(&e))?;
    let mut e = png::Encoder::new(std::io::BufWriter::new(file), w, h);
    e.set_color(png::ColorType::Rgba);
    e.set_depth(png::BitDepth::Eight);
    let mut writer = e.write_header().map_err(|e| e.to_string())?;
    writer.write_image_data(px).map_err(|e| e.to_string())
}

#[allow(clippy::too_many_arguments)]
fn picture(
    mut commands: Commands,
    mut ch: ResMut<Chronicle>,
    data: Res<Data>,
    font: Res<UiFont>,
    about: Option<Res<crate::note::About>>,
    mut images: ResMut<Assets<Image>>,
    mut nodes: Query<(&mut Node, &ComputedNode), With<PictureRoot>>,
    mut toasts: ResMut<crate::Toasts>,
    time: Res<Time>,
) {
    let Some(shot) = ch.shot.take() else { return };
    ch.shot = match shot {
        Shot::Asked => {
            let r = &data.r;
            let k = data.latest();
            let over = data.live && r.filled >= r.ny;
            let start = about.as_ref().and_then(|a| start_word(&a.settings));
            let pg = page(r, k, start, data.live, over);
            let w = PAGE_W as u32;
            let mut target = Image::new_target_texture(w, SLICE, TextureFormat::Rgba8UnormSrgb, None);
            target.texture_descriptor.usage |= TextureUsages::COPY_SRC;
            let target = images.add(target);
            let cam = commands
                .spawn((Camera2d, Camera { order: -20, clear_color: ClearColorConfig::Custom(Color::srgb(0.99, 0.97, 0.92)), ..default() }, RenderTarget::Image(ImageRenderTarget { handle: target.clone(), scale_factor: 1.0 })))
                .id();
            let f = font.0.clone();
            let root = commands
                .spawn((
                    Node { position_type: PositionType::Absolute, left: Val::Px(0.0), top: Val::Px(0.0), width: Val::Px(PAGE_W), flex_direction: FlexDirection::Column, row_gap: Val::Px(4.0), padding: UiRect::new(Val::Px(PAD_X), Val::Px(PAD_X), Val::Px(20.0), Val::Px(24.0)), ..default() },
                    BackgroundColor(Color::srgb(0.99, 0.97, 0.92)),
                    bevy::ui::UiTargetCamera(cam),
                    PictureRoot,
                ))
                .with_children(|p| {
                    p.spawn(ui::text(&f, "Chronicle", 24.0, INK));
                    head_rows(p, &f, &pg, false);
                    spawn_body(p, &f, &mut images, &pg);
                })
                .id();
            let taken = |name: &str| crate::saves::folder().join(name).exists();
            let name = picture_name(r.header.meta.seed, pg.year, taken);
            Some(Shot::Laying { cam, root, target, height: None, wait: 3, slices: Vec::new(), asked: None, name })
        }
        Shot::Laying { cam, root, target, mut height, mut wait, mut slices, mut asked, name } => {
            if wait > 0 {
                wait -= 1;
            } else if let Some(slot) = asked.clone() {
                // a slice asked for: once it has come, the page moves up a slice for the next
                let got = slot.lock().ok().and_then(|mut s| s.take());
                if let Some(img) = got {
                    slices.push(img);
                    asked = None;
                    wait = 2;
                    if let Ok((mut node, _)) = nodes.get_mut(root) {
                        node.top = Val::Px(-((slices.len() as u32 * SLICE) as f32));
                    }
                }
            } else {
                // the page's height, once it is laid out
                if height.is_none() {
                    height = nodes.get(root).ok().map(|(_, c)| (c.size().y * c.inverse_scale_factor).ceil() as u32).filter(|h| *h > 0);
                }
                if let Some(h) = height {
                    if slices.len() as u32 * SLICE < h {
                        let slot = Arc::new(Mutex::new(None));
                        let to = slot.clone();
                        commands.spawn(Screenshot::image(target.clone())).observe(move |c: On<ScreenshotCaptured>| {
                            if let Ok(mut s) = to.lock() {
                                *s = Some(c.image.clone());
                            }
                        });
                        asked = Some(slot);
                    }
                }
            }
            let done = height.is_some_and(|h| slices.len() as u32 * SLICE >= h);
            if !done {
                Some(Shot::Laying { cam, root, target, height, wait, slices, asked, name })
            } else {
                commands.entity(root).despawn();
                commands.entity(cam).despawn();
                images.remove(&target);
                let h = height.unwrap_or(0);
                let out = Arc::new(Mutex::new(None));
                let to = out.clone();
                std::thread::spawn(move || {
                    let raw: Vec<(u32, u32, Vec<u8>)> = slices.into_iter().filter_map(|img| img.try_into_dynamic().ok()).map(|d| d.to_rgba8()).map(|b| (b.width(), b.height(), b.into_raw())).collect();
                    let folder = crate::saves::folder();
                    let path = folder.join(&name);
                    let said = match stitch(&raw, h) {
                        None => Err("the picture could not be read back".to_string()),
                        Some((w, h, px)) => std::fs::create_dir_all(&folder).map_err(|e| crate::saves::plainly(&e)).and_then(|_| write_png(&path, w, h, &px)).map(|_| path),
                    };
                    if let Ok(mut s) = to.lock() {
                        *s = Some(said);
                    }
                });
                Some(Shot::Writing(out))
            }
        }
        Shot::Writing(slot) => {
            let said = slot.lock().ok().and_then(|mut s| s.take());
            match said {
                None => Some(Shot::Writing(slot)),
                Some(Ok(path)) => {
                    println!("chronicle: the page is kept as a picture in {}", path.display());
                    toasts.say("game", &format!("Chronicle kept as {}", path.display()), "Picture", time.elapsed_secs());
                    None
                }
                Some(Err(why)) => {
                    println!("chronicle: the picture was not kept: {why}");
                    toasts.say("orders_refused", &format!("The picture was not kept: {why}"), "Picture", time.elapsed_secs());
                    None
                }
            }
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::replay::{Event, Town};

    fn event(year: f32, kind: &str, title: &str, kept: Option<bool>) -> Event {
        Event { year, kind: kind.into(), weight: 0.5, title: title.into(), text: format!("{title}, told."), cell: None, kept, seq: 0 }
    }

    /// A run of `years` from 1750, two towns, people and the wage in its series.
    fn run(years: usize) -> Replay {
        let mut r = replay::tiny(1750);
        r.ny = years;
        r.filled = years;
        r.series_len = years * 12;
        let names = ["pop", "real_wage_linked", "acct_share_work"];
        r.series_names = names.iter().map(|s| s.to_string()).collect();
        r.series = names
            .iter()
            .flat_map(|n| {
                (0..years * 12).map(move |t| {
                    let y = (t / 12) as f32;
                    match *n {
                        "pop" => 1000.0 + 100.0 * y,
                        "real_wage_linked" => 2.0 + 0.1 * y,
                        _ => 0.5 + 0.01 * y,
                    }
                })
            })
            .collect();
        r.header.towns = vec![Town { name: "Ashby".into(), node: 0, founded: 1750 }, Town { name: "Barrow".into(), node: 1, founded: 1752 }];
        r.n_towns = 2;
        r.town_active = (0..years).flat_map(|k| [1u8, (k >= 2) as u8]).collect();
        r.town_pop = (0..years).flat_map(|k| [500.0, 100.0 * k as f32]).collect();
        r
    }

    #[test]
    fn then_and_now_take_each_figure_where_the_panels_take_it() {
        let r = run(10);
        let said = rows(&r, 9);
        let terms: Vec<&str> = said.iter().map(|r| r.term).collect();
        // (the tiny run's goods list is empty: that row is left out)
        assert_eq!(terms, ["People", "Towns", "Real wage", "Labour share", "Largest market area"]);
        let at = |t: &str| said.iter().find(|r| r.term == t).unwrap();
        // the clock's card's people
        assert_eq!((at("People").then.as_str(), at("People").now.as_str()), ("1,000", "1,900"));
        assert_eq!(replay::annual(&r, "pop", 9), Some(1900.0));
        // the Towns tab's towns standing, and its first row
        assert_eq!((at("Towns").then.as_str(), at("Towns").now.as_str()), ("1", "2"));
        assert_eq!(ui::towns_by_size(&r, 9).len(), 2);
        assert_eq!((at("Largest market area").then.as_str(), at("Largest market area").now.as_str()), ("Ashby 500", "Barrow 900"));
        // the Markets panel's wage over its first year
        assert_eq!((at("Real wage").then.as_str(), at("Real wage").now.as_str()), ("1.00", "1.45"));
        assert_eq!(format!("{:.2}", crate::work_charts::true_wage(&r, None).unwrap()[9]), "1.45");
        // the Work half's wages as a share of income
        assert_eq!((at("Labour share").then.as_str(), at("Labour share").now.as_str()), ("50.0%", "59.0%"));
        // a run that keeps no wage leaves its row out rather than reckon one
        let mut bare = run(3);
        bare.series_names = vec!["pop".into(), "x".into(), "y".into()];
        assert!(!rows(&bare, 2).iter().any(|r| r.term == "Real wage" || r.term == "Labour share"));
        // a run that only grew has no highest year to tell
        assert!(said.iter().all(|r| r.peak.is_none()));
    }

    #[test]
    fn a_fall_from_a_peak_is_told_and_not_read_as_growth() {
        // 21 December 2026: People 898,375 -> 1.03 million, in a game whose people peaked at 4.41 million
        let mut r = run(10);
        let pop = |y: usize| [1000.0, 2000.0, 4000.0, 4400.0, 3000.0, 2500.0, 2000.0, 1500.0, 1200.0, 1100.0][y];
        let n = r.series_len;
        for t in 0..n {
            r.series[t] = pop(t / 12);
        }
        let said = rows(&r, 9);
        let people = said.iter().find(|r| r.term == "People").unwrap();
        assert_eq!((people.then.as_str(), people.now.as_str()), ("1,000", "1,100"));
        assert_eq!(people.peak, Some((1753, "4,400".to_string())));
        // the year of the highest, and nothing where the present is near it or is it
        assert_eq!(highest(9, |j| Some(pop(j))), Some((3, 4400.0)));
        assert_eq!(highest(3, |j| Some(pop(j))), None);
        assert_eq!(highest(4, |j| Some(pop(j))), Some((3, 4400.0)));
        assert_eq!(highest(4, |j| Some(if j == 4 { 4000.0 } else { pop(j) })), None, "4,000 is within a tenth of 4,400");
        // a term that was highest in its first year shows its fall on its own row
        assert_eq!(highest(9, |j| Some(10.0 - j as f32)), None);
    }

    #[test]
    fn the_chronicle_keeps_the_kept_items_and_the_edits_in_order_under_their_half_centuries() {
        let mut r = run(120);
        r.header.events = vec![
            event(1751.2, "discovery", "Coke smelting", Some(true)),
            event(1760.5, "milestone", "A small thing", Some(false)),
            // an edit's news may come after a later item
            event(1801.3, "railway", "The first railway", Some(true)),
            event(1800.6, "hand", "Money doubled in Ashby", None),
            event(1799.9, "harvest", "A good harvest", None),
            // after the year the page stands at
            event(1866.0, "discovery", "Steel", Some(true)),
        ];
        // a heavy item with no mark (a run without the chronicle) is kept by its weight
        r.header.events[4].weight = 0.7;
        let es = eras(&r, 1850, true);
        let heads: Vec<String> = es.iter().map(Era::heading).collect();
        assert_eq!(heads, ["1750 to 1799", "1800 to 1849"]);
        let titles = |e: &Era| e.items.iter().map(|i| i.title.clone()).collect::<Vec<_>>();
        assert_eq!(titles(&es[0]), ["Coke smelting", "A good harvest"]);
        assert_eq!(titles(&es[1]), ["Money doubled in Ashby", "The first railway"]);
        assert!(es[1].items[0].hand && !es[1].items[1].hand);
        assert_eq!(es[1].items[0].date_line(), "Edit  \u{00b7}  August 1800");
        assert_eq!(es[0].items[0].date_line(), "Invention  \u{00b7}  March 1751");
        // in a recorded run an edit is news like any other, kept by its mark or its weight
        assert_eq!(eras(&r, 1850, false).iter().map(|e| e.items.len()).sum::<usize>(), 3);
        // the half-century the game stands in ends at its year
        let es = eras(&r, 1869, true);
        assert_eq!(es.last().unwrap().heading(), "1850 to 1869");
        // the page: its head, and a tick for every item at its year
        let pg = page(&r, 119, Some("half settled"), true, true);
        assert_eq!(pg.head, "Planet 7 \u{00b7} half settled \u{00b7} 1750 to 1869");
        assert_eq!(pg.people.len(), 120);
        let mut at: Vec<usize> = pg.ticks.iter().map(|t| t.0).collect();
        at.sort();
        assert_eq!(at, [1, 49, 50, 51, 116]);
        assert!(pg.over);
    }

    #[test]
    fn the_head_names_the_planet_the_start_and_the_years() {
        assert_eq!(start_word("half settled, the land as it comes, played to 2050"), Some("half settled"));
        assert_eq!(start_word("settled whole, the land as it comes"), Some("settled"));
        assert_eq!(start_word("from landfall, rain=600"), Some("landfall"));
        assert_eq!(start_word("a recorded run"), None);
        assert_eq!(head(7, Some("half settled"), 1750, 1893), "Planet 7 \u{00b7} half settled \u{00b7} 1750 to 1893");
        assert_eq!(head(12, None, 1750, 1750), "Planet 12 \u{00b7} 1750");
    }

    #[test]
    fn the_picture_is_named_afresh_and_stitched_to_the_pages_height() {
        assert_eq!(picture_name(7, 1893, |_| false), "chronicle-planet-7-1893.png");
        assert_eq!(picture_name(7, 1893, |n| n == "chronicle-planet-7-1893.png" || n == "chronicle-planet-7-1893-2.png"), "chronicle-planet-7-1893-3.png");
        let slice = |v: u8| (2u32, 3u32, vec![v; 2 * 3 * 4]);
        let (w, h, px) = stitch(&[slice(1), slice(2), slice(3)], 7).unwrap();
        assert_eq!((w, h), (2, 7));
        assert_eq!(&px[..2 * 3 * 4], &[1; 24][..]);
        assert_eq!(px[px.len() - 1], 3);
        assert!(stitch(&[slice(1), (3, 3, vec![0; 36])], 6).is_none());
    }

    /// The page's labels and tooltips keep to docs/designs/words.md: a label of three words at
    /// most, a tooltip of three sentences of 18 words at most, none of the words kept out.
    #[test]
    fn the_pages_words_keep_the_rules() {
        let r = run(5);
        for row in rows(&r, 4) {
            assert!(row.term.split_whitespace().count() <= 3, "{}", row.term);
        }
        for says in [PEOPLE_SAYS, TOWNS_SAYS, WAGE_SAYS, SHARE_SAYS, GOODS_SAYS, LARGEST_SAYS, PEAK_SAYS, OVER_SAYS, CHART_SAYS] {
            let ss = crate::whats_new::sentences(says);
            assert!((1..=3).contains(&ss.len()), "{says}");
            for s in ss {
                assert!(s.split_whitespace().count() <= 18, "{s}");
            }
            assert_eq!(crate::words::kept_out_in(says), Vec::<&str>::new(), "{says}");
        }
        for label in ["Chronicle", "Keep a picture", "Begin again", "Close", "Last year played"] {
            assert!(label.split_whitespace().count() <= 3 && crate::words::kept_out_in(label).is_empty(), "{label}");
        }
    }
}
