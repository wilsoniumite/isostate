//! The first screen and the two small screens reached from it.
//! The save screen uses the page's saved-game list; the planet is the globe's (globe.rs).

use super::*;

#[derive(Component)]
pub(super) struct Back;

/// The goods of the game's record, as the first screen says them: the game's content
/// (`tree::content` under `default_params`) counts them, and a test holds the two together.
/// Counting them here would make the whole content before the first screen.
pub(super) const GOODS: usize = 251;


/// Lexi's painting of the red house and the thatched cottage is the
/// largest entry in the game's icon, stored as a 256-pixel PNG.
pub(super) fn art(images: &mut Assets<Image>) -> Handle<Image> {
    use bevy::image::{CompressedImageFormats, ImageSampler, ImageType};
    let icon = include_bytes!("../../assets/icon.ico");
    let offset = u32::from_le_bytes(icon[18..22].try_into().unwrap()) as usize;
    let size = u32::from_le_bytes(icon[14..18].try_into().unwrap()) as usize;
    let image = Image::from_buffer(&icon[offset..offset + size], ImageType::Extension("png"), CompressedImageFormats::NONE, true, ImageSampler::Default, RenderAssetUsages::default())
        .expect("the largest entry of the game's icon is a PNG");
    images.add(image)
}

fn panel(width: f32) -> impl Bundle {
    ui::card(Node {
        width: Val::Px(width), max_width: Val::Percent(100.0),
        flex_direction: FlexDirection::Column, row_gap: Val::Px(14.0),
        padding: UiRect::all(Val::Px(28.0)), border_radius: BorderRadius::all(Val::Px(24.0)),
        ..default()
    })
}

pub(super) fn home(root: &mut ChildSpawnerCommands, f: &Handle<Font>, page: &Page, art: Handle<Image>) {
    root.spawn((ui::card(Node {
        padding: UiRect::all(Val::Px(36.0)), column_gap: Val::Px(42.0),
        align_items: AlignItems::Center, border_radius: BorderRadius::all(Val::Px(28.0)),
        ..default()
    }), Screen::Home)).with_children(|c| {
        c.spawn(Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: Val::Px(12.0), ..default() })
            .with_children(|title| {
                title.spawn((ImageNode::new(art), Node { width: Val::Px(256.0), height: Val::Px(256.0), border_radius: BorderRadius::all(Val::Px(28.0)), ..default() }));
                title.spawn(ui::text(f, "Isolated State", 44.0, INK));
                title.spawn(ui::text(f, &format!("Development build \u{b7} {GOODS} goods"), 15.0, MUTED));
            });
        c.spawn(Node { flex_direction: FlexDirection::Column, width: Val::Px(330.0), row_gap: Val::Px(9.0), ..default() }).with_children(|items| {
            let recent = page.latest().map(|i| {
                let s = &page.saves[i];
                format!("Planet {} · {}", s.seed, save_date(s))
            });
            let resume = if page.saves.is_empty() { "No saved games yet" } else { "No compatible saves" };
            for (label, item, aside) in [
                ("Start game", Some(Focus::Start), ""),
                ("Continue", Some(Focus::Continue), recent.as_deref().unwrap_or(resume)),
                ("On the globe", Some(Focus::Globe), "Choose a planet and region"),
                ("Load game", Some(Focus::Load), ""),
                ("Edit physics", None, "Coming soon"),
                ("Settings", Some(Focus::Settings), ""),
                ("Credits", Some(Focus::Credits), ""),
            ] {
                let active = item.filter(|&i| page.enabled(i));
                let primary = matches!(active, Some(Focus::Start | Focus::Continue));
                let fill = match active {
                    Some(Focus::Start) => CHOSEN,
                    Some(Focus::Continue) => Color::srgb(0.20, 0.35, 0.26),
                    Some(_) => BTN,
                    None => Color::NONE,
                };
                let ink = if primary { Color::WHITE } else if active.is_some() { INK } else { MUTED };
                let mut button = items.spawn((Node {
                    padding: UiRect::axes(Val::Px(16.0), Val::Px(9.0)),
                    border: UiRect::all(Val::Px(2.0)), border_radius: BorderRadius::all(Val::Px(13.0)),
                    flex_direction: FlexDirection::Column, row_gap: Val::Px(1.0),
                    ..default()
                }, BackgroundColor(fill), BorderColor::all(Color::NONE)));
                if let Some(item) = active {
                    // (the globe is opened by globe.rs, from its own press)
                    let press = if item == Focus::Globe { Press::Globe } else { Press::Menu(item) };
                    button.insert((Interaction::default(), FocusPolicy::Block, Focusable(item), press));
                    if !primary {
                        button.insert(ui::Hoverable);
                    }
                }
                button.with_children(|b| {
                    b.spawn(ui::text(f, label, if primary { 22.0 } else { 18.0 }, ink));
                    if !aside.is_empty() {
                        b.spawn(ui::text(f, aside, 14.0, ink));
                    }
                });
            }
        });
    });
}

pub(super) fn settings(root: &mut ChildSpawnerCommands, f: &Handle<Font>) {
    root.spawn((panel(568.0), Screen::Settings)).with_children(|c| {
        heading(c, f, "Settings", "When a game opens", None);
        for field in Field::DISPLAY {
            field_row(c, f, field);
        }
    });
}

pub(super) fn credits(root: &mut ChildSpawnerCommands, f: &Handle<Font>) {
    root.spawn((panel(640.0), Screen::Credits)).with_children(|c| {
        heading(c, f, "Credits", &crate::build_line(), None);
        for (role, people) in [
            ("Game concept and direction", "Stella"),
            ("Economic research", "Johan Båge and Stella"),
            ("Game design, code, art and writing", "Stella, Claude, Codex and the Isolated State contributors"),
            ("Main menu illustration", "Lexi"),
            ("Engine and typeface", "Bevy and Fredoka"),
        ] {
            c.spawn(Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(1.0), ..default() }).with_children(|credit| {
                credit.spawn(ui::text(f, role, 14.0, MUTED));
                credit.spawn(ui::text(f, people, 18.0, INK));
            });
        }
        c.spawn((Node { height: Val::Px(1.0), ..default() }, BackgroundColor(RULE)));
        c.spawn(Node { align_items: AlignItems::Center, flex_wrap: FlexWrap::Wrap, column_gap: Val::Px(8.0), row_gap: Val::Px(6.0), ..default() }).with_children(|row| {
        // What's new, with its count once the devlog is read
        row.spawn((ui_button(), BackgroundColor(BTN), BorderColor::all(Color::NONE), Interaction::default(), FocusPolicy::Block, ui::Hoverable, Focusable(Focus::WhatsNew), crate::whats_new::OpenWhatsNew)).with_children(|b| {
            b.spawn(ui::text(f, "What's new", 14.0, INK));
            b.spawn((Node { padding: UiRect::axes(Val::Px(7.0), Val::Px(0.0)), border_radius: BorderRadius::all(Val::Px(8.0)), display: Display::None, ..default() }, BackgroundColor(crate::whats_new::NEW_INK), NewCount)).with_children(|n| {
                n.spawn(ui::text(f, "", 12.5, Color::WHITE));
            });
        });
        row.spawn((ui_button(), BackgroundColor(BTN), BorderColor::all(Color::NONE), Interaction::default(), FocusPolicy::Block, ui::Hoverable, Focusable(Focus::Backlog), crate::backlog_seen::OpenBacklog)).with_children(|b| {
            b.spawn(ui::text(f, "Backlog", 14.0, INK));
        });
        // everything the game draws, with no game (showcase.rs; Lexi, 1 December 2026)
        foot_button(row, f, "Showcase island", Focus::Showcase, Press::Showcase);
        foot_button(row, f, "Notes folder", Focus::Notes, Press::Notes);
        });
    });
}

#[cfg(test)]
mod tests {
    /// The first screen's count of goods is the game's own.
    #[test]
    fn the_count_of_goods_is_the_games() {
        let p = isostate_core::params::default_params();
        let c = isostate_core::tree::content(&p, isostate_core::default_content()).expect("the game's content lays");
        assert_eq!(super::GOODS, c.G, "the first screen says {} goods; the game has {}", super::GOODS, c.G);
    }
}
