//! The panel's trail (docs/designs/screens.md, section 1): one panel beside
//! the rail, and at its head the way that led to what it shows, as "Goods ›
//! Melbeck › Metals". A page of the rail is its first step; a town, a works or
//! a square clicked on the map is the next; a good or a goods group opened
//! from there, and the goods opened from that, the last. Each step is a
//! button that goes back to it.
//!
//! The pages are three cards in the panel's one place (layout.rs), each over
//! the one before: the rail's page (ui.rs), the note of what was clicked
//! (main.rs) and the good's page (goods_card.rs). This file draws the trail at
//! the head of the second and third, and takes the presses on it.

// see the note at the top of ui.rs
#![allow(deprecated)]

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use bevy::ui::FocusPolicy;

use crate::ui::{self, text, UiState, MUTED};
use crate::{Picked, UiFont};

/// A step of the trail, which a press goes back to.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub enum Crumb {
    /// the rail's page: what was clicked and the good are put away
    Page,
    /// what was clicked: the good is put away
    Thing,
    /// a good or group the walk went through: the `i`th of the goods' trail
    Good(usize),
}

/// The words of the trail's first two steps, as they stand.
#[derive(Resource, Default, Clone, PartialEq, Debug)]
pub struct Head {
    /// the rail's page open, or "Region" with none
    pub page: String,
    /// the name of what was clicked, where something is
    pub thing: Option<String>,
}

/// Where the note of what was clicked has its trail (main.rs).
#[derive(Component)]
pub struct ThingTrail;

pub fn plugin(app: &mut App) {
    app.init_resource::<Head>().add_systems(Update, (head, clicks, thing_trail).chain());
}

/// The first step's word for a page open (or none).
pub fn page_word(ui: &UiState) -> String {
    match ui.tab {
        Some(t) if t != ui::Tab::Ideas => t.label(ui.markets).to_string(),
        _ => "Region".to_string(),
    }
}

/// The trail's first two steps, from the page open and what was clicked (the note's title).
fn head(ui: Res<UiState>, picked: Res<Picked>, title: Query<&Text, With<crate::InspectTitle>>, mut h: ResMut<Head>) {
    let thing = picked.what.and_then(|_| title.iter().next()).map(|t| t.0.clone()).filter(|t| !t.is_empty());
    let want = Head { page: page_word(&ui), thing };
    if *h != want {
        *h = want;
    }
}

/// A press on a step goes back to it.
fn clicks(q: Query<(&Interaction, &Crumb), Changed<Interaction>>, mut ui: ResMut<UiState>, mut picked: ResMut<Picked>) {
    for (i, c) in &q {
        if *i != Interaction::Pressed {
            continue;
        }
        match *c {
            Crumb::Page => {
                (picked.what, picked.at) = (None, None);
                ui.card = default();
            }
            Crumb::Thing => ui.card = default(),
            Crumb::Good(n) => ui.card.back_to(n),
        }
    }
}

/// The note's trail: its page, then the note's own title under it.
fn thing_trail(mut commands: Commands, h: Res<Head>, font: Res<UiFont>, q: Query<Entity, With<ThingTrail>>, mut drawn: Local<Option<String>>) {
    let Ok(e) = q.single() else { return };
    if drawn.as_deref() == Some(h.page.as_str()) {
        return;
    }
    *drawn = Some(h.page.clone());
    commands.entity(e).despawn_children().with_children(|row| {
        step(row, &font.0, &h.page, Crumb::Page);
    });
}

/// One step: its words as a button, and the mark after it.
pub fn step(p: &mut ChildSpawnerCommands, f: &Handle<Font>, words: &str, to: Crumb) {
    p.spawn((
        Node { padding: UiRect::axes(Val::Px(4.0), Val::Px(1.0)), border_radius: BorderRadius::all(Val::Px(6.0)), ..default() },
        BackgroundColor(Color::NONE),
        Interaction::default(),
        FocusPolicy::Block,
        ui::Hoverable,
        ui::ClearAtRest,
        to,
    ))
    .with_children(|b| {
        b.spawn((text(f, words, 13.0, MUTED), TextLayout::default().with_no_wrap()));
    });
    p.spawn((text(f, "\u{203a}", 13.0, MUTED), TextLayout::default().with_no_wrap()));
}

/// The node a trail stands in: a row that wraps.
pub fn row() -> Node {
    Node { flex_wrap: FlexWrap::Wrap, align_items: AlignItems::Center, column_gap: Val::Px(2.0), row_gap: Val::Px(2.0), flex_shrink: 0.0, ..default() }
}
