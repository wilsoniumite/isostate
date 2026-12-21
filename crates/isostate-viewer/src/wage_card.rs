//! The wage card: for a town or the region, in the year on the clock, what the
//! wage is, what holds it, who does the work and where what is spent comes to
//! rest. It stands first in the People panel for the region, and opens under a
//! town page's Wage row when that row is clicked.
//!
//! Everything on it is the core's: the machines' marks above the wage and the
//! work by class are `tasks::TasksYear` (docs/rules/tasks.md, "What holds the
//! wage"), the shares of spending and the work inside machinery are
//! `gauges::GaugeYear` (docs/rules/gauges.md). The core hands a year over in
//! `LiveYear` and `take` keeps what the card reads in the replay (`Replay::wages`),
//! a year at a time, as `work_charts` keeps its rows. Nothing is reckoned here.
//!
//! Below the wage the card shows nothing: in the rules as they are, a town's
//! wage clears its hands against what its works and its land would hire, and
//! no figure holds it up (docs/BACKLOG.md, "A floor under the wage").

// see the note at the top of ui.rs
#![allow(deprecated)]

use std::sync::Arc;

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use isostate_core::gauges::GaugeYear;
use isostate_core::tasks::{Next, TasksYear, K, PRESENCE};

use crate::chart::{self, Lines};
use crate::replay::{self, Replay};
use crate::tips::{Tip, TipBody};
use crate::ui::{text, INK, MUTED, RULE};
use crate::words::Piece;

/// The classes of task as the card names them, in `tasks::CLASSES` order.
pub const CLASS_LABELS: [&str; K] = ["Hauling", "Tending", "Clerking", "Judging", "Presence"];

/// The inks of wages, rent and the rest: the good card's cost bar's for wages, rent and
/// profit (`goods_card::COST_INKS`), so the three read alike on both cards.
pub const SHARE_INKS: [[u8; 3]; 3] = [[92, 146, 115], [140, 111, 158], [204, 148, 66]];

/// The words of the three shares.
pub const SHARE_LABELS: [&str; 3] = ["Wages", "Rent", "Profit"];

/// The width of the card's scales and bars.
const SCALE_W: f32 = 150.0;
const CHART_W: f32 = 330.0;
const CHART_H: f32 = 70.0;

/// One town's year as the card reads it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TownYear {
    /// Each class's work in the town's works, workers (worker-months a month), the share
    /// machines did and the share meant.
    pub work: [f64; K],
    pub by_machine: [f64; K],
    pub meant: [f64; K],
    /// The mark above the wage, each class.
    pub next: [Option<Next>; K],
    /// Workers in works whose method names no class of task.
    pub other: f64,
    /// Wages, rent and the rest of what was bought in the town (None for a year played
    /// before a saved game was opened).
    pub spend: Option<[f64; 3]>,
}

/// The region's year as the card reads it, and its towns'.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Year {
    pub work: [f64; K],
    pub by_machine: [f64; K],
    pub meant: [f64; K],
    /// Workers in works whose method names no class of task, every town's.
    pub other: f64,
    /// Each class's mark over the wage, the towns' weighted by their work (NaN with none).
    pub next_over: [f64; K],
    /// Whether the year has its marks: a save keeps none, and a game opened from one has them
    /// again for its last year only (live.rs).
    pub marks: bool,
    pub spend: [f64; 3],
    pub labour_in_machinery: f64,
    pub floor: f64,
    pub presence_today: f64,
    pub fork: [f64; 3],
    pub towns: Vec<TownYear>,
}

/// What the card has of each year of the run: one place a year, None where the core sent
/// nothing (a recorded run, or a year before the books).
pub type Book = Vec<Option<Arc<Year>>>;

fn share(a: f64, b: f64) -> f64 {
    if b.abs() > 1e-12 { a / b } else { f64::NAN }
}

/// Whether a town page's wage card is open (a click on its Wage row opens and shuts it).
#[derive(Resource, Default)]
pub struct WageOpen(pub bool);

/// A town page's Wage row, which opens the card.
#[derive(Component)]
pub struct WageRow;

/// A click on a Wage row opens the card under it, or shuts it.
pub fn press_wage(q: Query<&Interaction, (Changed<Interaction>, With<WageRow>)>, mut open: ResMut<WageOpen>) {
    if q.iter().any(|i| *i == Interaction::Pressed) {
        open.0 = !open.0;
    }
}

/// A town page's Wage row: the term, a sign that it opens, and the wage.
pub fn wage_row(p: &mut ChildSpawnerCommands, f: &Handle<Font>, value: &str, t: Tip, open: bool) {
    // (resting on it shows the map mark that sends the wages to the map, as on every term the map shows)
    p.spawn((Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, column_gap: Val::Px(10.0), ..default() }, Interaction::default(), bevy::ui::FocusPolicy::Block, t, WageRow, crate::overlay::MarkRow)).with_children(|row| {
        row.spawn((text(f, "Wage", 14.0, MUTED), TextLayout::default().with_no_wrap()));
        row.spawn((text(f, if open { "\u{2013}" } else { "+" }, 12.0, MUTED), TextLayout::default().with_no_wrap()));
        crate::overlay::map_mark(row, f, crate::overlay::Sends::Term("Wage".to_string()));
        row.spawn(Node { flex_grow: 1.0, ..default() });
        row.spawn((text(f, value, 14.0, INK), TextLayout::default().with_no_wrap()));
    });
}

/// The year the core sent, as the card reads it.
pub fn year_of(tasks: Option<&TasksYear>, gauges: Option<&GaugeYear>) -> Option<Year> {
    if tasks.is_none() && gauges.is_none() {
        return None;
    }
    let mut y = Year { next_over: [f64::NAN; K], spend: [f64::NAN; 3], labour_in_machinery: f64::NAN, floor: f64::NAN, presence_today: f64::NAN, fork: [f64::NAN; 3], ..Default::default() };
    if let Some(t) = tasks {
        y.work = t.work;
        y.by_machine = std::array::from_fn(|k| share(t.held[k], t.work[k]));
        y.meant = std::array::from_fn(|k| share(t.aim[k], t.work[k]));
        // (a year opened from a save has no marks: nought there is none)
        y.next_over = t.next_over.map(|v| if v > 0.0 { v } else { f64::NAN });
        y.marks = !t.town_next.is_empty();
        y.towns = (0..t.town_work.len())
            .map(|i| {
                let work = t.town_work[i];
                let held = t.town_held.get(i).copied().unwrap_or([0.0; K]);
                TownYear {
                    work,
                    by_machine: std::array::from_fn(|k| share(held[k], work[k])),
                    meant: t.town_aim.get(i).copied().unwrap_or([f64::NAN; K]),
                    next: t.town_next.get(i).cloned().unwrap_or_default(),
                    other: t.town_unsplit.get(i).copied().unwrap_or(0.0),
                    spend: None,
                }
            })
            .collect();
        y.other = t.town_unsplit.iter().sum();
    }
    if let Some(g) = gauges {
        y.spend = [g.spend_work, g.spend_rent, g.spend_rest];
        y.labour_in_machinery = g.labour_in_machinery;
        y.floor = g.floor;
        y.presence_today = g.presence_today;
        y.fork = [g.fork_made, g.fork_raw, g.fork_all];
        for tg in &g.towns {
            if y.towns.len() <= tg.town {
                y.towns.resize(tg.town + 1, TownYear::default());
            }
            if let (Some(rent), Some(rest)) = (tg.spend_rent, tg.spend_rest) {
                y.towns[tg.town].spend = Some([tg.spend_work, rent, rest]);
            }
        }
    }
    Some(y)
}

/// Keep year `k` of the run in the replay's book.
pub fn take(r: &mut Replay, k: usize, tasks: Option<&TasksYear>, gauges: Option<&GaugeYear>) {
    if k >= r.ny {
        return;
    }
    if r.wages.len() < r.ny {
        r.wages.resize(r.ny, None);
    }
    r.wages[k] = year_of(tasks, gauges).map(Arc::new);
}

/// The year on the clock's place in the book.
fn at(r: &Replay, k: usize) -> Option<&Year> {
    r.wages.get(k).and_then(|y| y.as_deref())
}

/// The wage the card heads with: the town's year's mean, or the region's (its towns' weighted by
/// their people, the core's `wage` series).
pub fn wage(r: &Replay, k: usize, town: Option<usize>) -> Option<f32> {
    let w = match town {
        Some(t) => r.town_wage.get(k * r.n_towns + t).copied(),
        None => replay::yearly(r, "wage").get(k).copied(),
    };
    w.filter(|w| w.is_finite() && *w > 0.0)
}

fn pct(v: f64) -> String {
    if v.is_finite() { format!("{:.0}%", v * 100.0) } else { "–".to_string() }
}

fn tip(term: &str, value: Option<String>, says: &str, rows: Vec<(String, String)>) -> Tip {
    let g = crate::words::glossary();
    let rows = rows.into_iter().map(|(a, b)| (vec![Piece::Text(a)], vec![Piece::Text(b)])).collect();
    Tip::new(term, TipBody { term: term.to_string(), value, says: g.pieces(says, None), rows, ..default() })
}

fn heading(p: &mut ChildSpawnerCommands, f: &Handle<Font>, words: &str, t: Tip) {
    crate::town_page::heading(p, f, words, Some(t));
}

/// A line of a term and its figure, with a tooltip.
fn line(p: &mut ChildSpawnerCommands, f: &Handle<Font>, label: &str, value: &str, t: Tip) {
    p.spawn((Node { justify_content: JustifyContent::SpaceBetween, column_gap: Val::Px(10.0), ..default() }, Interaction::default(), t)).with_children(|row| {
        row.spawn((text(f, label, 14.0, MUTED), TextLayout::default().with_no_wrap()));
        row.spawn((text(f, value, 14.0, INK), TextLayout::default().with_no_wrap()));
    });
}

/// The card for town `town`, or for the region with None, at year `k`.
pub fn card(p: &mut ChildSpawnerCommands, f: &Handle<Font>, images: &mut Assets<Image>, r: &Replay, k: usize, town: Option<usize>) {
    let year = r.y0 + k as i32;
    let y = at(r, k);
    let w = wage(r, k, town);
    p.spawn(Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(2.0), margin: UiRect::vertical(Val::Px(4.0)), ..default() }).with_children(|p| {
        heading(p, f, &format!("The wage, {year}"), tip("The wage", None, "What a month's work pays, what holds it, who does the work, and where spending comes to rest.", Vec::new()));
        // 1. the wage (a town's stands in its page's Wage row above), and for the region what it
        // buys against 1750
        if let (Some(w), None) = (w, town) {
            let says = "What a month's work pays, the mean of the towns weighted by their people over the year.";
            line(p, f, "Wage", &format!("{}/mo", crate::overlay::coin(w)), tip("Wage", Some(format!("{}/mo", crate::overlay::coin(w))), says, Vec::new()));
        }
        // and for a town what its households can buy, against the region
        if let Some(t) = town {
            crate::town_page::living(p, f, r, k, t);
        }
        let Some(y) = y else {
            p.spawn(text(f, "No figures for this year", 13.0, MUTED));
            return;
        };
        if town.is_none() {
            for (i, (label, says)) in [
                ("Real wage, made goods", "What a month's wage buys of the goods firms make, against 1750."),
                ("Real wage, land goods", "What a month's wage buys of the land's goods, against 1750."),
                ("Real wage, all goods", "What a month's wage buys of all the goods households buy, against 1750."),
            ]
            .into_iter()
            .enumerate()
            {
                let v = y.fork[i];
                if v.is_finite() {
                    let fig = format!("{v:.2}\u{00d7}");
                    line(p, f, label, &fig, tip(label, Some(fig.clone()), &format!("{says} Prices are chained each year on what households bought."), Vec::new()));
                }
            }
        }
        holds(p, f, r, k, y, town);
        work(p, f, y, town);
        rest(p, f, images, r, k, y, town);
        machines(p, f, y);
    });
}

/// 2. What holds it: one scale in money a month, the wage marked, and above it each class's mark.
fn holds(p: &mut ChildSpawnerCommands, f: &Handle<Font>, r: &Replay, k: usize, y: &Year, town: Option<usize>) {
    heading(
        p,
        f,
        "What holds it",
        tip(
            "What holds it",
            None,
            "Each mark is the wage at which a machine would take a class's next task, not what machines do now. A mark at the wage is a class where machines take tasks now, and they hold the wage there. A mark above it is a class no machine takes more of until the wage climbs to it. No figure holds the wage up from below.",
            Vec::new(),
        ),
    );
    // the marks are December's: the town's wage then, or the region's (the core's series' December)
    let w = match town {
        Some(t) => y.towns.get(t).and_then(|ty| ty.next.iter().flatten().next()).map(|n| n.now),
        None => replay::monthly(r, "wage", k * 12 + 11, 1).first().map(|&v| f64::from(v)),
    };
    let by = match town {
        Some(t) => y.towns.get(t).map_or([0.0; K], |ty| ty.by_machine),
        None => y.by_machine,
    };
    if let Some(note) = no_marks(y) {
        p.spawn(text(f, note, 13.0, MUTED));
        return;
    }
    let none = if by.iter().any(|v| *v > 0.0) { NONE_FURTHER } else { NO_MACHINE };
    let Some(w) = w.filter(|w| w.is_finite() && *w > 0.0) else {
        p.spawn(text(f, none, 13.0, MUTED));
        return;
    };
    // each class's mark, in money a month, with its machine where the town's year names one
    let marks: Vec<(usize, f64, Option<&Next>)> = (0..K)
        .filter(|&c| c != PRESENCE)
        .filter_map(|c| match town {
            Some(t) => y.towns.get(t).and_then(|ty| ty.next[c].as_ref()).map(|n| (c, n.wage, Some(n))),
            None => Some(y.next_over[c]).filter(|v| v.is_finite()).map(|v| (c, v * w, None)),
        })
        .collect();
    if marks.is_empty() {
        p.spawn(text(f, none, 13.0, MUTED));
        return;
    }
    // a log scale from a little under the wage to a little over the highest mark
    let hi = marks.iter().map(|m| m.1).fold(w, f64::max) * 1.25;
    let lo = w / 1.25;
    let at = |v: f64| ((v / lo).ln() / (hi / lo).ln()).clamp(0.0, 1.0) as f32;
    let row = |p: &mut ChildSpawnerCommands, label: &str, mark: Option<f64>, value: &str, t: Tip| {
        p.spawn((Node { align_items: AlignItems::Center, column_gap: Val::Px(8.0), ..default() }, Interaction::default(), t)).with_children(|row| {
            row.spawn((text(f, label, 13.5, MUTED), Node { width: Val::Px(70.0), flex_shrink: 0.0, ..default() }));
            row.spawn((Node { width: Val::Px(SCALE_W), height: Val::Px(12.0), flex_shrink: 0.0, ..default() },)).with_children(|s| {
                // the scale's rule, the wage as a line across it, the mark as a dot
                s.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(0.0), top: Val::Px(5.5), width: Val::Px(SCALE_W), height: Val::Px(1.0), ..default() }, BackgroundColor(RULE)));
                s.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(at(w) * SCALE_W - 0.5), top: Val::Px(0.0), width: Val::Px(1.5), height: Val::Px(12.0), ..default() }, BackgroundColor(INK)));
                if let Some(m) = mark {
                    s.spawn((
                        Node { position_type: PositionType::Absolute, left: Val::Px(at(m) * SCALE_W - 4.0), top: Val::Px(2.0), width: Val::Px(8.0), height: Val::Px(8.0), border_radius: BorderRadius::all(Val::Px(4.0)), ..default() },
                        BackgroundColor(Color::srgb_u8(SHARE_INKS[2][0], SHARE_INKS[2][1], SHARE_INKS[2][2])),
                    ));
                }
            });
            row.spawn((text(f, value, 13.5, INK), TextLayout::default().with_no_wrap()));
        });
    };
    let coin = |v: f64| format!("{}/mo", crate::overlay::coin(v as f32));
    row(p, "December", None, &coin(w), tip("December", Some(coin(w)), &format!("The wage in December {}, the line across the scale. The wage named above it is the year's mean. Each dot is a class's mark at December's prices.", r.y0 + k as i32), Vec::new()));
    let mut marks = marks;
    marks.sort_by(|a, b| a.1.total_cmp(&b.1));
    for &(k, v, next) in &marks {
        let label = CLASS_LABELS[k];
        let at_wage = (v - w).abs() <= 1e-4 * w;
        let value = mark_value(at_wage, by[k], &coin(v));
        let mut rows = Vec::new();
        if let Some(n) = next {
            rows.push(("Next machine".to_string(), machine_word(&n.name)));
            rows.push(("Unit cost".to_string(), coin(n.cost)));
            rows.push(("Wage over unit cost".to_string(), format!("{:.2}", w / n.cost)));
        } else {
            rows.push(("Over the wage".to_string(), format!("{:.2}\u{00d7}", v / w)));
        }
        row(p, label, Some(v), &value, tip(label, Some(value.clone()), mark_says(at_wage, by[k]), rows));
    }
    // the classes machines work in that no machine reaches further in
    let done: Vec<&str> = (0..K).filter(|&c| c != PRESENCE && by[c] > 0.0 && !marks.iter().any(|m| m.0 == c)).map(|c| CLASS_LABELS[c]).collect();
    if !done.is_empty() {
        p.spawn(text(f, &format!("{}: {}", done.join(", "), NONE_FURTHER.to_lowercase()), 13.0, MUTED));
    }
}

const NO_MACHINE: &str = "No machine found for any task yet";
const NONE_FURTHER: &str = "No machine reaches past the tasks machines do now";
const NOT_KEPT: &str = "Not kept in a saved game: the years played since it was opened have them";

/// The line the card gives in place of the marks for a year that has none kept: one played
/// before the save it was opened from.
pub fn no_marks(y: &Year) -> Option<&'static str> {
    (!y.marks).then_some(NOT_KEPT)
}

/// A mark's figure on the card: "at the wage" where machines take the class's tasks now, and
/// otherwise the wage the next task goes at, called the first where machines do none of the class
/// yet (an 1899 card read "Clerking £39.8/mo" over 0% of clerking by machine, and was taken for
/// clerks' pay held there).
pub fn mark_value(at_wage: bool, by_machine: f64, coin: &str) -> String {
    if at_wage {
        "at the wage".to_string()
    } else if by_machine > 0.0 {
        format!("next at {coin}")
    } else {
        format!("first at {coin}")
    }
}

/// What a mark's tooltip says: a class where machines take tasks now, one where they have taken
/// some and would take the next above the wage, or one where they have taken none.
pub fn mark_says(at_wage: bool, by_machine: f64) -> &'static str {
    if at_wage {
        "Machines take this class's tasks now, up to where a worker and a machine cost the same. The wage cannot climb past it without their taking more."
    } else if by_machine > 0.0 {
        "Machines do some of this class's tasks. The next goes to a machine only once the wage climbs to this mark. Below it, workers do the task for less."
    } else {
        "No machine does this class's tasks yet. This is the wage at which one would take the first. It holds nothing until the wage climbs to it."
    }
}

/// A machine's name from the content's ("office_computing" as "Office computing").
pub fn machine_word(name: &str) -> String {
    let s = name.replace('_', " ");
    let mut c = s.chars();
    match c.next() {
        Some(first) => first.to_uppercase().collect::<String>() + c.as_str(),
        None => s,
    }
}

/// 3. Who does the work: five rows, one a class.
fn work(p: &mut ChildSpawnerCommands, f: &Handle<Font>, y: &Year, town: Option<usize>) {
    let (wk, by, meant, next, other) = match town {
        Some(t) => match y.towns.get(t) {
            Some(ty) => (ty.work, ty.by_machine, ty.meant, Some(&ty.next), ty.other),
            None => return,
        },
        None => (y.work, y.by_machine, y.meant, None, y.other),
    };
    let all: f64 = wk.iter().sum::<f64>() + other;
    if !(all > 0.0) {
        return;
    }
    heading(
        p,
        f,
        "Who does the work",
        tip(
            "Who does the work",
            Some(crate::ui::thousands(all as f32)),
            "Work in firms by class of task, as the workers it would take without machines. The bar is the share machines do. The tick is the share the firms mean them to do.",
            Vec::new(),
        ),
    );
    for k in 0..K {
        let label = CLASS_LABELS[k];
        let workers = crate::ui::thousands(wk[k] as f32);
        let by_m = if by[k].is_finite() { by[k] } else { 0.0 };
        let mut rows = vec![("Workers".to_string(), workers.clone()), ("By machine".to_string(), pct(by_m)), ("Meant".to_string(), pct(meant[k]))];
        if let Some(n) = next.and_then(|n| n[k].as_ref()) {
            rows.push(("Machine".to_string(), machine_word(&n.name)));
            rows.push(("Unit cost".to_string(), format!("{}/mo", crate::overlay::coin(n.cost as f32))));
            rows.push(("Wage over unit cost".to_string(), format!("{:.2}", n.wage / n.cost)));
        }
        let says = if k == PRESENCE {
            "Work only a person may do. No machine takes it."
        } else {
            "The workers at this class of task in firms. Machines take the easiest tasks first."
        };
        let t = tip(label, Some(workers.clone()), says, rows);
        p.spawn((Node { align_items: AlignItems::Center, column_gap: Val::Px(8.0), ..default() }, Interaction::default(), t)).with_children(|row| {
            row.spawn((text(f, label, 13.5, MUTED), Node { width: Val::Px(70.0), flex_shrink: 0.0, ..default() }));
            row.spawn((text(f, &workers, 13.5, INK), TextLayout::justify(Justify::Right), Node { width: Val::Px(62.0), flex_shrink: 0.0, ..default() }));
            row.spawn(Node { width: Val::Px(110.0), height: Val::Px(9.0), flex_shrink: 0.0, ..default() }).with_children(|b| {
                crate::town_page::bar(b, 110.0, by_m as f32, INK.with_alpha(0.6));
                if meant[k].is_finite() && meant[k] > 0.0 {
                    b.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(meant[k].clamp(0.0, 1.0) as f32 * 110.0 - 0.75), top: Val::Px(-2.0), width: Val::Px(1.5), height: Val::Px(11.0), ..default() }, BackgroundColor(INK)));
                }
            });
            let fig = if k == PRESENCE { "–".to_string() } else { pct(by_m) };
            row.spawn((text(f, &fig, 13.5, INK), TextLayout::default().with_no_wrap()));
        });
    }
    // the works whose method names no class of task
    if other > 0.5 {
        let workers = crate::ui::thousands(other as f32);
        let t = tip("Other work", Some(workers.clone()), "Work in firms whose method is not split into classes of task. No machine takes it.", Vec::new());
        p.spawn((Node { align_items: AlignItems::Center, column_gap: Val::Px(8.0), ..default() }, Interaction::default(), t)).with_children(|row| {
            row.spawn((text(f, "Other work", 13.5, MUTED), Node { width: Val::Px(70.0), flex_shrink: 0.0, ..default() }));
            row.spawn((text(f, &workers, 13.5, INK), TextLayout::justify(Justify::Right), Node { width: Val::Px(62.0), flex_shrink: 0.0, ..default() }));
        });
    }
}

/// Three shares as one bar, in the inks of wages, rent and the rest.
fn shares_bar(p: &mut ChildSpawnerCommands, f: &Handle<Font>, label: &str, s: [f64; 3], t: Tip) {
    p.spawn((Node { align_items: AlignItems::Center, column_gap: Val::Px(8.0), ..default() }, Interaction::default(), t)).with_children(|row| {
        row.spawn((text(f, label, 13.5, MUTED), Node { width: Val::Px(70.0), flex_shrink: 0.0, ..default() }));
        row.spawn(Node { width: Val::Px(SCALE_W), height: Val::Px(9.0), border_radius: BorderRadius::all(Val::Px(4.5)), overflow: Overflow::clip(), flex_shrink: 0.0, ..default() }).with_children(|bar| {
            for (v, [r, g, b]) in s.iter().zip(SHARE_INKS) {
                if v.is_finite() && *v > 0.0 {
                    bar.spawn((Node { width: Val::Percent(100.0 * *v as f32), ..default() }, BackgroundColor(Color::srgb_u8(r, g, b))));
                }
            }
        });
        row.spawn((text(f, &s.iter().map(|v| pct(*v)).collect::<Vec<_>>().join(" "), 12.5, INK), TextLayout::default().with_no_wrap()));
    });
}

/// The three shares of each year up to `k`, the region's or a town's.
pub fn share_lines(r: &Replay, k: usize, town: Option<usize>) -> [Vec<f32>; 3] {
    std::array::from_fn(|j| {
        (0..=k.min(r.ny.saturating_sub(1)))
            .map(|i| {
                let y = at(r, i);
                let v = match town {
                    Some(t) => y.and_then(|y| y.towns.get(t)).and_then(|ty| ty.spend).map(|s| s[j]),
                    None => y.map(|y| y.spend[j]),
                };
                v.map_or(f32::NAN, |v| v as f32)
            })
            .collect()
    })
}

/// 4. Where spending comes to rest: now, the town's beside the region's, and a chart from 1750.
fn rest(p: &mut ChildSpawnerCommands, f: &Handle<Font>, images: &mut Assets<Image>, r: &Replay, k: usize, y: &Year, town: Option<usize>) {
    let rows = |s: [f64; 3]| SHARE_LABELS.iter().zip(s).map(|(l, v)| (l.to_string(), pct(v))).collect::<Vec<_>>();
    if !y.spend.iter().any(|v| v.is_finite()) {
        return;
    }
    heading(
        p,
        f,
        "Where spending comes to rest",
        tip(
            "Where spending comes to rest",
            None,
            "Of everything bought, the share that ends as wages, as rent and as profit. Each good is followed back through everything it was made from. The three add to one.",
            Vec::new(),
        ),
    );
    p.spawn(Node { column_gap: Val::Px(10.0), margin: UiRect::bottom(Val::Px(2.0)), ..default() }).with_children(|key| {
        for (words, [r, g, b]) in SHARE_LABELS.iter().zip(SHARE_INKS) {
            key.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(4.0), ..default() }).with_children(|k| {
                k.spawn((Node { width: Val::Px(10.0), height: Val::Px(7.0), border_radius: BorderRadius::all(Val::Px(3.0)), ..default() }, BackgroundColor(Color::srgb_u8(r, g, b))));
                k.spawn(text(f, words, 12.0, MUTED));
            });
        }
    });
    if let Some(t) = town {
        match y.towns.get(t).and_then(|ty| ty.spend) {
            Some(s) => {
                let name = r.header.towns.get(t).map_or("Town", |x| x.name.as_str());
                shares_bar(p, f, name, s, tip(name, None, "What was bought in the town, followed back through what it was made from.", rows(s)))
            }
            None => {
                p.spawn(text(f, "The town's shares begin with the years played since this game was opened", 12.5, MUTED));
            }
        }
    }
    shares_bar(p, f, "Region", y.spend, tip("Region", None, "What was bought in every town, each through its own prices.", rows(y.spend)));
    // the chart from 1750: the town's own, or the region's
    let lines = share_lines(r, k, town);
    if lines[0].iter().filter(|v| v.is_finite()).count() >= 2 {
        let drawn: Vec<(&[f32], [u8; 3])> = lines.iter().zip(SHARE_INKS).map(|(v, c)| (&v[..], c)).collect();
        let c = Lines { width: CHART_W, height: CHART_H, lines: &drawn, mark: k, years: k + 1, first_year: r.y0, from_zero: true };
        p.spawn(Node { margin: UiRect::top(Val::Px(4.0)), ..default() }).with_children(|col| {
            chart::spawn_lines(col, f, images, &c, &|v| format!("{:.0}%", v * 100.0));
        });
    }
}

/// 5. Work inside the machines: the region's labour inside machinery and the floor.
fn machines(p: &mut ChildSpawnerCommands, f: &Handle<Font>, y: &Year) {
    if !y.labour_in_machinery.is_finite() && !y.floor.is_finite() {
        return;
    }
    heading(p, f, "Work inside machines", tip("Work inside machines", None, "The region's figures. Machines are made by work too, and some work no machine may do.", Vec::new()));
    if y.labour_in_machinery.is_finite() {
        let v = pct(y.labour_in_machinery);
        line(p, f, "Labour in machinery", &v, tip("Labour in machinery", Some(v.clone()), "Of the price of machinery, the share that ends as wages, through everything it is made from.", Vec::new()));
    }
    if y.floor.is_finite() {
        let v = pct(y.floor);
        let rows = vec![("Presence now".to_string(), pct(y.presence_today))];
        line(p, f, "Floor under wages", &v, tip("Floor under wages", Some(v.clone()), "Wages' share of spending if every task a machine may take cost nothing. Only the work of presence would still be paid.", rows));
    }
}

/// The town with the most people in its market area at year `k`, for a script's `print`.
pub fn largest(r: &Replay, k: usize) -> Option<usize> {
    (0..r.n_towns).filter(|&t| r.town_pop.get(k * r.n_towns + t).is_some_and(|p| p.is_finite())).max_by(|&a, &b| r.town_pop[k * r.n_towns + a].total_cmp(&r.town_pop[k * r.n_towns + b]))
}

/// What a script's `print` gives of the card: a line for the region or the town at year `k`.
pub fn said(r: &Replay, k: usize, town: Option<usize>) -> String {
    let year = r.y0 + k as i32;
    let who = match town {
        Some(t) => r.header.towns.get(t).map_or("a town".to_string(), |x| x.name.clone()),
        None => "region".to_string(),
    };
    let w = wage(r, k, town).map(f64::from);
    let Some(y) = at(r, k) else { return format!("wage card: {year} {who} | none") };
    let fig = |v: f64| if v.is_finite() { format!("{v:.4}") } else { "none".to_string() };
    let marks: Vec<String> = (0..K)
        .filter(|&c| c != PRESENCE)
        .map(|c| {
            let m = match town {
                Some(t) => y.towns.get(t).and_then(|ty| ty.next[c].as_ref()).map(|n| format!("{} at December's {} by {} (unit {})", fig(n.wage), fig(n.now), n.name, fig(n.cost))),
                None => Some(y.next_over[c]).filter(|v| v.is_finite()).map(|v| format!("x{} December's", fig(v))),
            };
            format!("{} {}", CLASS_LABELS[c].to_lowercase(), m.unwrap_or(if y.marks { "none" } else { "not kept" }.to_string()))
        })
        .collect();
    let (by, meant) = match town {
        Some(t) => y.towns.get(t).map_or(([f64::NAN; K], [f64::NAN; K]), |ty| (ty.by_machine, ty.meant)),
        None => (y.by_machine, y.meant),
    };
    let spend = match town {
        Some(t) => y.towns.get(t).and_then(|ty| ty.spend),
        None => Some(y.spend),
    };
    format!(
        "wage card: {year} {who} | wage {} | above: {} | by machine: {} | meant: {} | spending: {} | labour in machinery {} | floor {}",
        w.map_or("none".to_string(), fig),
        marks.join(", "),
        by.iter().map(|v| fig(*v)).collect::<Vec<_>>().join(" "),
        meant.iter().map(|v| fig(*v)).collect::<Vec<_>>().join(" "),
        spend.map_or("none".to_string(), |s| s.iter().map(|v| fig(*v)).collect::<Vec<_>>().join(" ")),
        fig(y.labour_in_machinery),
        fig(y.floor)
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use isostate_core::gauges::TownGauge;

    #[test]
    fn the_three_shares_add_to_one_and_the_classes_to_the_works() {
        let t = TasksYear {
            work: [10.0, 4.0, 1.0, 2.0, 3.0],
            held: [5.0, 1.0, 0.0, 0.0, 0.0],
            aim: [6.0, 2.0, 0.0, 0.0, 0.0],
            town_work: vec![[6.0, 3.0, 1.0, 2.0, 1.0], [4.0, 1.0, 0.0, 0.0, 2.0]],
            town_held: vec![[3.0, 1.0, 0.0, 0.0, 0.0], [2.0, 0.0, 0.0, 0.0, 0.0]],
            town_aim: vec![[0.6, 0.5, 0.0, 0.0, 0.0], [0.5, 0.0, f64::NAN, f64::NAN, 0.0]],
            ..Default::default()
        };
        let g = GaugeYear {
            spend_work: 0.6,
            spend_rent: 0.15,
            spend_rest: 0.25,
            towns: vec![TownGauge { town: 1, work_gross: 0.5, spend_work: 0.5, spend_rent: Some(0.2), spend_rest: Some(0.3) }],
            ..Default::default()
        };
        let y = year_of(Some(&t), Some(&g)).unwrap();
        assert!((y.spend.iter().sum::<f64>() - 1.0).abs() < 1e-12);
        assert!((y.towns[1].spend.unwrap().iter().sum::<f64>() - 1.0).abs() < 1e-12);
        // a town the gauges did not split (a year before a save was opened) has none
        assert_eq!(y.towns[0].spend, None);
        // the towns' classes add to the region's
        for k in 0..K {
            assert_eq!(y.towns.iter().map(|ty| ty.work[k]).sum::<f64>(), y.work[k]);
        }
        assert_eq!(y.by_machine[0], 0.5);
        assert_eq!(y.towns[0].by_machine[0], 0.5);
    }

    #[test]
    fn a_machine_s_name_reads_as_words() {
        assert_eq!(machine_word("office_computing"), "Office computing");
        assert_eq!(machine_word("drive"), "Drive");
    }

    // An explorer's 1924 card said "No machine found for any task" over hauling 38% by machine:
    // the year came from a save, which keeps no marks. Such a year says so; a year played has its
    // marks, and where machines work but none reaches further the card says that instead.
    #[test]
    fn a_year_from_a_save_says_its_marks_were_not_kept() {
        let mut t = TasksYear { work: [10.0, 4.0, 1.0, 2.0, 3.0], held: [4.0, 0.0, 2.0, 0.0, 0.0], ..Default::default() };
        let saved = year_of(Some(&t), None).unwrap();
        assert!(!saved.marks);
        assert_eq!(no_marks(&saved), Some(NOT_KEPT));
        t.town_next = vec![std::array::from_fn(|_| None)];
        let played = year_of(Some(&t), None).unwrap();
        assert!(played.marks);
        assert_eq!(no_marks(&played), None);
        assert!(!NOT_KEPT.contains("No machine") && !NONE_FURTHER.contains("found"));
    }

    // Another read "Clerks' pay is held at 5.6 times the wage by office machines" over 0% of
    // clerking by machine. The mark is where a machine would take the first task; the tooltip of a
    // class machines do none of must say it holds nothing yet, and only a mark at the wage holds it.
    #[test]
    fn a_mark_over_a_class_machines_do_none_of_holds_nothing_yet() {
        assert!(mark_says(false, 0.0).contains("No machine does this class's tasks yet"));
        assert!(mark_says(false, 0.0).contains("holds nothing"));
        assert!(mark_says(false, 0.2).contains("Machines do some"));
        assert!(mark_says(true, 0.2).contains("take this class's tasks now"));
        assert_eq!(mark_value(false, 0.0, "£39.8/mo"), "first at £39.8/mo");
        assert_eq!(mark_value(false, f64::NAN, "£39.8/mo"), "first at £39.8/mo");
        assert_eq!(mark_value(false, 0.1, "£7.66/mo"), "next at £7.66/mo");
        assert_eq!(mark_value(true, 0.1, "£6.35/mo"), "at the wage");
        // every line a mark can say keeps the house's words
        for says in [mark_says(true, 0.1), mark_says(false, 0.1), mark_says(false, 0.0), NO_MACHINE, NONE_FURTHER, NOT_KEPT] {
            for word in crate::words::NOT_USED {
                assert!(!says.to_lowercase().split(|c: char| !c.is_alphanumeric()).any(|w| w == word.to_lowercase()), "{says:?} uses {word:?}");
            }
        }
    }
}
