//! A town's page in the panel (docs/designs/screens.md, sections 1 and 2):
//! terms and figures where the note of a town was sentences. Its people, the
//! methods known there as a bar, and its trade as rows: a partner each, what
//! the town sold it and what it bought from it as two bars on one scale, and
//! the goods worth most each way. A partner's row picks that town.
//!
//! The figures are the run's, for the year on the clock, as the sentences'
//! were (`traffic::partners`, `goods_card::methods_count`).

// see the note at the top of ui.rs
#![allow(deprecated)]

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use bevy::ui::FocusPolicy;

use crate::replay::Replay;
use crate::spark::{Spark, Src, TownOf};
use crate::ui::{self, text, INK, MUTED, RULE};
use crate::{Data, Pick, Picked, Timeline, UiFont};

/// Where a town's page is drawn in the note of what was clicked (main.rs).
#[derive(Component)]
pub struct TownPage;

/// The ink of what a town sells, and of what it buys.
pub const SOLD: Color = Color::srgb(0.30, 0.55, 0.36);
pub const BOUGHT: Color = Color::srgb(0.78, 0.50, 0.24);

/// The widest a trade bar is drawn, on the panel's width.
const BAR_W: f32 = 120.0;

pub fn plugin(app: &mut App) {
    app.init_resource::<crate::wage_card::WageOpen>();
    app.add_systems(Update, (crate::wage_card::press_wage, draw.after(crate::inspect_panel)).chain());
}

#[allow(clippy::too_many_arguments)]
fn draw(mut commands: Commands, font: Res<UiFont>, picked: Res<Picked>, tl: Res<Timeline>, data: Res<Data>, sandbox: Option<Res<crate::sandbox::Sandbox>>, q: Query<Entity, With<TownPage>>, open: Res<crate::wage_card::WageOpen>, mut images: ResMut<Assets<Image>>, mut seen: Local<Option<(Option<Pick>, usize, usize, bool, bool)>>) {
    let k = (tl.t.floor() as usize).min(data.r.ny - 1);
    // in a game at the present the page ends with the hand's edits of the town (edit_here.rs)
    let hand = sandbox.is_some() && crate::edit_here::at_present(&tl, &data);
    let key = (picked.what, k, data.r.filled, hand, open.0);
    if *seen == Some(key) {
        return;
    }
    let Ok(e) = q.single() else { return };
    *seen = Some(key);
    let f = font.0.clone();
    commands.entity(e).despawn_children();
    if let Some(Pick::Town(t)) = picked.what {
        if t < data.r.header.towns.len() {
            commands.entity(e).with_children(|p| {
                page(p, &f, &mut images, &data.r, k, t, open.0);
                if hand {
                    crate::edit_here::town(p, &f, &data.r, &data.cen, t);
                }
            });
        }
    }
}

/// A term and its figure on one line, the term muted. Where a measure gives the figure
/// (`measure::sends_term`), resting on the line shows a map mark after the term, which sends it
/// to the map.
pub fn term(p: &mut ChildSpawnerCommands, f: &Handle<Font>, label: &str, value: &str) {
    term_tip(p, f, label, value, None);
}

/// `term`, with a tooltip on the line: its words, and the figure's history where it has one (spark.rs).
pub fn term_tip(p: &mut ChildSpawnerCommands, f: &Handle<Font>, label: &str, value: &str, tip: Option<crate::tips::Tip>) {
    let sends = crate::overlay::measure::sends_term(label);
    let mut line = p.spawn(Node { justify_content: JustifyContent::SpaceBetween, column_gap: Val::Px(10.0), ..default() });
    if sends {
        line.insert((Interaction::default(), crate::overlay::MarkRow));
    }
    if let Some(tip) = tip {
        line.insert((Interaction::default(), tip));
    }
    line.with_children(|row| {
        row.spawn((text(f, label, 14.0, MUTED), TextLayout::default().with_no_wrap(), Node { flex_shrink: 0.0, ..default() }));
        if sends {
            crate::overlay::map_mark(row, f, crate::overlay::Sends::Term(label.to_string()));
            row.spawn(Node { flex_grow: 1.0, ..default() });
        }
        // (a long figure wraps under itself, at the right)
        row.spawn((text(f, value, 14.0, INK), TextLayout::justify(Justify::Right), Node { flex_shrink: 1.0, ..default() }));
    });
}

/// A heading inside the page, with a rule over it.
pub fn heading(p: &mut ChildSpawnerCommands, f: &Handle<Font>, words: &str, tip: Option<crate::tips::Tip>) {
    let mut h = p.spawn((Node { border: UiRect::top(Val::Px(1.0)), padding: UiRect::top(Val::Px(6.0)), margin: UiRect::top(Val::Px(6.0)), ..default() }, BorderColor::all(RULE)));
    h.with_children(|h| {
        let mut t = h.spawn(text(f, words, 15.5, INK));
        if let Some(tip) = tip {
            t.insert(tip);
        }
    });
}

/// A bar of `share` (0 to 1) of `width`, in `ink` on the rule's colour.
pub fn bar(p: &mut ChildSpawnerCommands, width: f32, share: f32, ink: Color) {
    p.spawn((Node { width: Val::Px(width), height: Val::Px(7.0), border_radius: BorderRadius::all(Val::Px(3.5)), overflow: Overflow::clip(), ..default() }, BackgroundColor(RULE))).with_children(|b| {
        b.spawn((Node { width: Val::Percent((share.clamp(0.0, 1.0) * 100.0).max(if share > 0.0 { 2.0 } else { 0.0 })), height: Val::Percent(100.0), ..default() }, BackgroundColor(ink)));
    });
}

fn tip(term: &str, says: &str) -> crate::tips::Tip {
    crate::tips::Tip::new(term, crate::tips::TipBody { term: term.to_string(), says: crate::words::glossary().pieces(says, None), ..default() })
}

/// A tooltip of words with a figure's history under them.
fn spark_tip(term: &str, says: &str, spark: Spark) -> crate::tips::Tip {
    crate::tips::Tip::new(term, crate::tips::TipBody { term: term.to_string(), says: crate::words::glossary().pieces(says, None), spark: Some(spark), ..default() })
}

/// When the town was founded: its year, or "before" the run's first year for one older than the run.
pub fn founded(r: &Replay, t: usize) -> String {
    let town = &r.header.towns[t];
    if town.founded < r.y0 { format!("before {}", r.y0) } else { town.founded.to_string() }
}

fn page(p: &mut ChildSpawnerCommands, f: &Handle<Font>, images: &mut Assets<Image>, r: &Replay, k: usize, t: usize, wage_open: bool) {
    let i = k * r.n_towns + t;
    let year = r.y0 + k as i32;
    term(p, f, "Founded", &founded(r, t));
    // each figure with its history in its tooltip (spark.rs)
    let people = |term: &str, says: &str, of: TownOf| spark_tip(term, says, Spark::one(Src::Town(t, of)));
    term_tip(p, f, "Market area", &crate::fmt_pop(r.town_pop.get(i).copied().unwrap_or(0.0)), Some(people("Market area", "Everyone who buys and sells at the town's market, in the town and the country round it.", TownOf::People)));
    term_tip(p, f, "Town", &crate::fmt_pop(r.town_urban.get(i).copied().unwrap_or(0.0)), Some(people("Town", "Those who live on its built ground.", TownOf::Dwellers)));
    if let Some(w) = r.town_wage.get(i).copied().filter(|w| w.is_finite() && *w > 0.0) {
        // a click opens the wage card under the row (wage_card.rs); the figure is the year's mean,
        // named so, since the card under it gives December's and the town's small lines the
        // month on the clock (until 21 December 2026 it read "£6.24 · 1899" beside a card's
        // £6.35 and a month's £6.46, three wages for one town)
        let tip = people("Wage", "What a month's work paid in the town and its market area, on the mean of the year. A click opens what holds it.", TownOf::Wage);
        crate::wage_card::wage_row(p, f, &format!("{} \u{b7} mean of {year}", crate::overlay::coin(w)), tip, wage_open);
    }
    living(p, f, r, k, t);
    if let Some((here, all)) = crate::goods_card::methods_count(r, k, t) {
        p.spawn((Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, column_gap: Val::Px(10.0), ..default() }, tip("Methods", "The methods known in this town, of those known anywhere in the region that year."), crate::overlay::MarkRow)).with_children(|row| {
            row.spawn((text(f, "Methods", 14.0, MUTED), TextLayout::default().with_no_wrap()));
            crate::overlay::map_mark(row, f, crate::overlay::Sends::Measure(crate::overlay::M::METHODS, None));
            row.spawn(Node { flex_grow: 1.0, ..default() });
            row.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(8.0), ..default() }).with_children(|r| {
                bar(r, 110.0, here as f32 / all.max(1) as f32, INK.with_alpha(0.6));
                r.spawn((text(f, &format!("{here}/{all}"), 14.0, INK), TextLayout::default().with_no_wrap()));
            });
        });
    }
    // the wage card, opened by the Wage row, under the town's figures (wage_card.rs)
    if wage_open {
        crate::wage_card::card(p, f, images, r, k, Some(t));
    }
    trade(p, f, r, k, t, year);
}

/// The town's real income beside the region's, on its page and on its wage card: the number people
/// weigh when they move (`measure::living`).
pub fn living(p: &mut ChildSpawnerCommands, f: &Handle<Font>, r: &Replay, k: usize, t: usize) {
    use crate::overlay::measure::{living, living_region, times, why_move};
    let (Some(here), Some(region)) = (living(r, k, t), living_region(r, k)) else { return };
    let name = r.header.towns.get(t).map_or("Town", |x| x.name.as_str());
    let g = crate::words::glossary();
    let rows = vec![crate::tips::row(name, times(here)), crate::tips::row("Region", times(region)), crate::tips::row("Against the region", format!("{:+.0}%", 100.0 * (here / region - 1.0)))];
    let says = format!("What a worker's household can spend after house rent, over the cost of a bare living at the town's prices. {}", why_move(r, k));
    let body = crate::tips::TipBody { term: "Real income".into(), value: Some(times(here)), says: g.pieces(&says, Some("real_income")), rows, spark: Some(Spark::one(Src::Town(t, TownOf::Living))), ..default() };
    term_tip(p, f, "Real income", &format!("{} \u{b7} region {}", times(here), times(region)), Some(crate::tips::Tip::new("Real income", body)));
}

/// The town's trade: its largest partners, each a row with two bars on one scale.
fn trade(p: &mut ChildSpawnerCommands, f: &Handle<Font>, r: &Replay, k: usize, t: usize, year: i32) {
    let ps = crate::traffic::partners(r, k, t, crate::traffic::PARTNERS);
    if ps.is_empty() {
        return;
    }
    heading(p, f, &format!("Trade, {year}"), Some(tip("Trade", "The town's largest partners in the year: what it sold each (green) and what it bought from each (amber), worth at the seller's prices, on one scale. The goods named are those worth most each way. A row opens that town.")));
    let most = ps.iter().flat_map(|q| [q.sold.map_or(0.0, |s| s.value), q.bought.map_or(0.0, |b| b.value)]).fold(0.0f32, f32::max).max(1.0);
    p.spawn(Node { column_gap: Val::Px(12.0), margin: UiRect::bottom(Val::Px(2.0)), ..default() }).with_children(|key| {
        for (words, ink) in [("Sold", SOLD), ("Bought", BOUGHT)] {
            key.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(5.0), ..default() }).with_children(|k| {
                k.spawn((Node { width: Val::Px(10.0), height: Val::Px(7.0), border_radius: BorderRadius::all(Val::Px(3.0)), ..default() }, BackgroundColor(ink)));
                k.spawn(text(f, words, 12.5, MUTED));
            });
        }
    });
    for q in &ps {
        let name = r.header.towns.get(q.town).map_or("another town", |t| t.name.as_str());
        p.spawn((
            Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(2.0), padding: UiRect::axes(Val::Px(6.0), Val::Px(4.0)), border_radius: BorderRadius::all(Val::Px(6.0)), ..default() },
            BackgroundColor(Color::NONE),
            Interaction::default(),
            FocusPolicy::Block,
            ui::TownRow(q.town),
        ))
        .with_children(|row| {
            row.spawn((text(f, name, 14.5, INK), TextLayout::default().with_no_wrap()));
            for (side, ink) in [(q.sold, SOLD), (q.bought, BOUGHT)] {
                let Some(side) = side.filter(|s| s.value >= 0.5) else { continue };
                row.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(8.0), ..default() }).with_children(|line| {
                    bar(line, BAR_W, side.value / most, ink);
                    line.spawn((Node { width: Val::Px(56.0), justify_content: JustifyContent::End, flex_shrink: 0.0, ..default() },)).with_children(|v| {
                        v.spawn((text(f, &ui::money(side.value), 13.0, INK), TextLayout::default().with_no_wrap()));
                    });
                    let goods = lead_goods(r, &side);
                    line.spawn((text(f, &goods, 12.5, MUTED), TextLayout::default().with_no_wrap(), Node { flex_shrink: 1.0, overflow: Overflow::clip_x(), ..default() }));
                });
            }
        });
    }
}

/// The goods worth most in one way of a trade, by their labels.
fn lead_goods(r: &Replay, p: &isostate_core::traffic::Pair) -> String {
    p.lead.iter().filter(|&&g| g != isostate_core::traffic::NO_GOOD).filter_map(|&g| r.header.goods.get(g as usize)).map(|g| g.label.to_lowercase()).collect::<Vec<_>>().join(", ")
}
