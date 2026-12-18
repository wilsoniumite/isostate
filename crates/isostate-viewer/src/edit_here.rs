//! The hand's edits on the page of the thing they change (docs/designs/screens.md,
//! section 1). The tray of tools under the clock is gone: a town's page has its
//! money, its people, its harvest and its university; a works' page has Close;
//! a square of open ground has Found a town and Build a works; the ground's
//! brush is on the Deposits view (sandbox.rs draws its choices there); and the
//! Edit page keeps what changes the whole region, for testing.
//!
//! Each chip carries its edit, made here from the thing whose page it is on, and
//! a press sends it under the hand's guards (`sandbox::send_as`): the clock at the
//! present, nothing else asked of the simulation. Its answer goes up as a toast,
//! as the tray's did. The chips show only at the present, in a game.

// see the note at the top of ui.rs
#![allow(deprecated)]

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use isostate_core::edits::{Edit, Purse};

use crate::game::Game;
use crate::live::Live;
use crate::replay::Replay;
use crate::sandbox::{Sandbox, Tool, HAND_INK};
use crate::ui::{chip_button, text, MUTED};
use crate::{Data, Pick, Picked, Timeline, Toasts, UiFont};

/// A chip that sends its edit when pressed.
#[derive(Component, Clone)]
pub struct EditChip {
    pub tool: Tool,
    pub edit: Edit,
}

/// Build a works on this square: the choices of what may stand there follow (sandbox.rs).
#[derive(Component, Clone, Copy)]
pub struct BuildOn(pub usize);

/// Where the works' and the open ground's edits are drawn in the note of what was clicked (main.rs).
#[derive(Component)]
pub struct ThingEdits;

/// The money's and the people's steps, and the harvest's, as the tray had them.
const MONEY: [(&str, f64); 5] = [("+10%", 1.1), ("+50%", 1.5), ("\u{00d7}2", 2.0), ("\u{2212}10%", 0.9), ("\u{00f7}2", 0.5)];
const PEOPLE: [(&str, f64); 4] = [("+10%", 1.1), ("+50%", 1.5), ("\u{2212}10%", 0.9), ("\u{00f7}2", 0.5)];
const HARVEST: [(&str, f64); 3] = [("\u{2212}10%", 0.9), ("\u{2212}30%", 0.7), ("+10%", 1.1)];
const PURSES: [(&str, Purse); 3] = [("Households", Purse::Households), ("Landlords", Purse::Landlords), ("Merchants", Purse::Merchants)];

pub fn plugin(app: &mut App) {
    app.add_systems(Update, (press, thing_edits).run_if(resource_exists::<Sandbox>).run_if(resource_exists::<Live>));
}

/// Whether the hand may show its chips: in a game, with the clock at the present.
pub fn at_present(tl: &Timeline, data: &Data) -> bool {
    (tl.t.floor() as usize) >= data.latest() && data.r.filled < data.r.ny
}

#[allow(clippy::too_many_arguments)]
fn press(q: Query<(&Interaction, &EditChip), Changed<Interaction>>, builds: Query<(&Interaction, &BuildOn), Changed<Interaction>>, mut sb: ResMut<Sandbox>, tl: Res<Timeline>, data: Res<Data>, live: Res<Live>, mut game: ResMut<Game>, mut toasts: ResMut<Toasts>, time: Res<Time>) {
    for (i, c) in &q {
        if *i == Interaction::Pressed {
            if let Err(why) = crate::sandbox::send_as(c.tool, c.edit.clone(), &mut sb, &tl, &data, &live, &mut game) {
                toasts.say("orders_refused", why, "By hand", time.elapsed_secs());
            }
        }
    }
    for (i, b) in &builds {
        if *i == Interaction::Pressed {
            sb.build_on(b.0);
        }
    }
}

/// A row: a term, then a chip for each step, each sending its edit.
fn row(p: &mut ChildSpawnerCommands, f: &Handle<Font>, label: &str, chips: Vec<(&str, Tool, Edit)>) {
    p.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(5.0), row_gap: Val::Px(4.0), flex_wrap: FlexWrap::Wrap, ..default() }).with_children(|r| {
        r.spawn((Node { width: Val::Px(92.0), flex_shrink: 0.0, ..default() },)).with_children(|l| {
            l.spawn((text(f, label, 13.5, MUTED), TextLayout::default().with_no_wrap()));
        });
        for (words, tool, edit) in chips {
            chip_button(r, f, words, false, HAND_INK, EditChip { tool, edit });
        }
    });
}

fn tip(term: &str, says: &str) -> crate::tips::Tip {
    crate::tips::Tip::new(term, crate::tips::TipBody { term: term.to_string(), says: crate::words::glossary().pieces(says, None), ..default() })
}

/// A town's edits, on its page: each purse's money, its people, its district's harvest, its university.
pub fn town(p: &mut ChildSpawnerCommands, f: &Handle<Font>, r: &Replay, cen: &[(f32, f32)], t: usize) {
    crate::town_page::heading(p, f, "Edit", Some(tip("Edit", "Changes made by hand to this town, at once or at the year's turn. Each goes into the news and the Edit page, and Ctrl+Z takes the last back.")));
    for (name, purse) in PURSES {
        let chips = MONEY.iter().map(|&(w, factor)| (w, Tool::Money, Edit::Money { purse, town: Some(t), factor })).collect();
        row(p, f, name, chips);
    }
    let people = PEOPLE.iter().map(|&(w, factor)| (w, Tool::People, Edit::People { town: t, factor })).collect();
    p.spawn((Node::default(), tip("People", "Those who arrive come with nothing; those who stay inherit what the others had."))).with_children(|p| row(p, f, "People", people));
    let harvest = HARVEST.iter().map(|&(w, factor)| (w, Tool::Harvest, Edit::Harvest { town: Some(t), factor })).collect();
    p.spawn((Node::default(), tip("Harvest", "The rest of this year's crop in the town's market area."))).with_children(|p| row(p, f, "Harvest", harvest));
    let mut uni = vec![("Close", Tool::Works, Edit::CloseUniversity { town: t })];
    if let Some(&(x, z)) = r.header.towns.get(t).and_then(|town| cen.get(town.node)) {
        uni.insert(0, ("Found", Tool::Works, Edit::FoundUniversity { cell: crate::pick::cell_at(r, x, z) }));
    }
    p.spawn((Node::default(), tip("University", "Founded by the treasury, or closed, at the year's turn."))).with_children(|p| row(p, f, "University", uni));
}

/// The region's edits, on the Edit page: every town's money, the whole region's harvest.
pub fn region(p: &mut ChildSpawnerCommands, f: &Handle<Font>) {
    p.spawn((text(f, "Whole region", 15.0, crate::ui::INK), tip("Whole region", "Edits that change every town at once, for testing. A town's own edits are on its page.")));
    for (name, purse) in PURSES {
        let chips = MONEY.iter().map(|&(w, factor)| (w, Tool::Money, Edit::Money { purse, town: None, factor })).collect();
        row(p, f, name, chips);
    }
    let harvest = HARVEST.iter().map(|&(w, factor)| (w, Tool::Harvest, Edit::Harvest { town: None, factor })).collect();
    row(p, f, "Harvest", harvest);
}

/// The edits of a works or of a square of open ground, under its note, at the present.
#[allow(clippy::too_many_arguments)]
fn thing_edits(mut commands: Commands, font: Res<UiFont>, picked: Res<Picked>, tl: Res<Timeline>, data: Res<Data>, sb: Res<Sandbox>, q: Query<Entity, With<ThingEdits>>, mut seen: Local<Option<(Option<Pick>, bool, bool)>>) {
    let present = at_present(&tl, &data);
    let building = sb.building();
    let key = (picked.what, present, building);
    if *seen == Some(key) {
        return;
    }
    let Ok(e) = q.single() else { return };
    *seen = Some(key);
    let f = font.0.clone();
    commands.entity(e).despawn_children();
    if !present {
        return;
    }
    commands.entity(e).with_children(|p| match picked.what {
        Some(Pick::Firm(w)) => {
            crate::town_page::heading(p, &f, "Edit", None);
            p.spawn((Node::default(), tip("Close", "The works closes at the year's turn, and its cash goes to its owners."))).with_children(|p| row(p, &f, "Works", vec![("Close", Tool::Works, Edit::CloseWorks { works: w })]));
        }
        Some(Pick::Place { cell, .. }) => {
            crate::town_page::heading(p, &f, "Edit", None);
            p.spawn((Node::default(), tip("Found a town", "A town is founded on this square at the year's end, if the founding rule allows it here. A stake marks the square until then."))).with_children(|p| row(p, &f, "Town", vec![("Found a town here", Tool::Town, Edit::FoundTown { cell })]));
            if !building {
                p.spawn(Node { align_items: AlignItems::Center, column_gap: Val::Px(5.0), ..default() }).with_children(|r| {
                    r.spawn((Node { width: Val::Px(92.0), flex_shrink: 0.0, ..default() },)).with_children(|l| {
                        l.spawn((text(&f, "Works", 13.5, MUTED), TextLayout::default().with_no_wrap()));
                    });
                    chip_button(r, &f, "Build a works", false, HAND_INK, BuildOn(cell));
                });
            }
        }
        _ => {}
    });
}
