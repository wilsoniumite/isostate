//! NAMES (Lexi's notes 22 and 25, on her branch `contrib/lexi`): a town or a
//! family given another name, and the town ordered by hand given its name
//! before it is founded.
//!
//! A name is the simulation's (`State::town_name`, a family's `surname`), so a
//! new one is an edit by hand like any other (`Edit::RenameTown`,
//! `Edit::RenameFamily`, `Edit::NameOrderedTown`): carried out at once, kept
//! in the save with the game's orders, listed on the Hand tab and taken back
//! as any edit is. News written before it keeps the name the town had then.
//!
//! The way in: a click on a town's name at the top of its note, which is then
//! typed in its place, as a number on the start page is (Lexi 68; until 30
//! November 2026 a Rename button beside Close opened the card below);
//! a click on a family's name at the head of the Family panel or of a great
//! family's opened row, typed in its place in the same way (Lexi 84; until 30
//! November 2026 a Rename button opened the card);
//! and, after the Town tool's order is taken, the card opens by itself to name
//! the town to be (Escape lets the island name it). The card stands under the
//! clock with the name as typed; its Ok or Enter puts it in, Escape lets it go
//! (Lexi 144: "the whole window should have an Ok instead of only accepting
//! Enter"; and "Pick your crest" over the crests when a new family game asks
//! for its family's name). While it is open the keyboard is the card's: nothing
//! else in the game sees a key.
//!
//! What the viewer shows follows the simulation: the game's thread sends the
//! names with every answer (`Standing::town_names`, `surnames`), and they are
//! written into the run's list of towns and the families' rows here
//! (`take_names`), once nothing else holds the run.

// see the note at the top of ui.rs
#![allow(deprecated)]

use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;
use isostate_core::edits::Edit;

use crate::family::FamilyView;
use crate::game::Game;
use crate::live::{Cmd, Live};
use crate::ui::{card, text, UiState, INK, MUTED};
use crate::{Data, Timeline, Toasts, UiFont};

/// What is being named.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Town(usize),
    Family(usize),
    /// the town ordered by hand this year, to be founded at the year's end
    Ordered,
    /// the saved game itself, by its name on the card at the top left (Lexi 106, 107): kept beside
    /// the saves (`saves::names_in`), not an edit of the island's
    Save,
    /// the player's family's crest, chosen with a click (no name is typed): kept beside the saves
    /// (`saves::crest_given`), as a game's name is
    Crest,
}

/// The card: what is being named and the name as typed.
#[derive(Resource, Default)]
pub struct Naming {
    target: Option<Target>,
    typed: String,
    /// raised whenever the card is to be drawn again
    version: u64,
    /// an edit sent and not yet answered
    sent: bool,
    /// the name is typed in the note's title, not on the card
    inline: bool,
    /// the card asks a new family game for its family's name (Lexi 107: "a pop-up to name your
    /// family when first starting a new family save")
    first: bool,
    /// the name is typed in place on the card at the top left
    on_card: bool,
}

impl Naming {
    /// Open the card to name `target`, beginning from `from`.
    pub fn open(&mut self, target: Target, from: &str) {
        self.target = Some(target);
        self.typed = from.to_string();
        self.inline = false;
        self.first = false;
        self.on_card = false;
        self.version += 1;
    }

    /// Open the card to ask a new family game for its family's name.
    pub fn open_first(&mut self, family: usize) {
        self.open(Target::Family(family), "");
        self.first = true;
    }

    /// Open the card to choose the family's crest.
    pub fn open_crest(&mut self) {
        self.open(Target::Crest, "");
    }

    /// The name as typed in place on the card at the top left, while it is: the saved game's in a
    /// sandbox, the family's in a family game.
    pub fn card_typed(&self) -> Option<&str> {
        (self.on_card && self.target.is_some()).then_some(self.typed.as_str())
    }

    /// Open a name for typing in place: a town's in its note's title, a family's in its title in
    /// the Family panel.
    pub fn open_inline(&mut self, target: Target, from: &str) {
        self.open(target, from);
        self.inline = true;
    }

    /// The card is open: the keyboard is its.
    pub fn typing(&self) -> bool {
        self.target.is_some()
    }
}

/// The card's root.
#[derive(Component)]
struct NamingCard;
#[derive(Component)]
struct NamingTitle;
#[derive(Component)]
struct NamingField;
#[derive(Component)]
struct NamingFoot;
/// The card's field, hidden while a crest is chosen.
#[derive(Component)]
struct NamingBox;

/// The card itself: as wide as it must be, or, while it offers the crests, a set width, so that a
/// crest clicked (which changes the words under them) does not move the row under the pointer.
#[derive(Component)]
struct NamingFace;
/// The row of crests on the card, shown when a new family game is named and when the crest is chosen.
#[derive(Component)]
struct CrestRow;
/// One crest offered, by its place in `icons::CRESTS`.
#[derive(Component)]
struct CrestChoice(usize);
/// "Pick your crest" over the crests, when a new family game asks for its family's name (Lexi 144).
#[derive(Component)]
struct CrestLabel;
/// The card's Ok, which does what Enter does (Lexi 144).
#[derive(Component)]
struct NamingOk;

/// The title of the note on what was clicked (main.rs): a town's name there is typed in place.
#[derive(Component)]
pub struct RenameTitle;

/// A family's name as a title in the Family panel (family.rs): a click types a new one in its
/// place, as a town's is (Lexi 84).
#[derive(Component)]
pub struct FamilyTitle(pub usize);

pub fn plugin(app: &mut App) {
    app.init_resource::<Naming>().init_resource::<Outgoing>().init_resource::<SaveName>()
        .add_systems(Update, (keep_save_name, crest_clicks))
        .add_systems(PostStartup, spawn_card)
        .add_systems(PreUpdate, keys.after(bevy::input::InputSystems).after(crate::tips::escape).before(crate::ui::esc_card).before(crate::note::keys))
        .add_systems(Update, (ok_clicks, open_from_buttons, draw, title_in_place, family_titles, answered, take_names).chain().after(crate::game::pump));
}

fn spawn_card(mut commands: Commands, font: Res<UiFont>, icons: Option<Res<crate::icons::Icons>>) {
    let f = &font.0;
    commands
        .spawn((crate::window_memory::HudTop::default(), Node { position_type: PositionType::Absolute, top: Val::Px(150.0), left: Val::Px(0.0), right: Val::Px(0.0), justify_content: JustifyContent::Center, ..default() }, Visibility::Hidden, NamingCard, GlobalZIndex(40)))
        .with_children(|row| {
            row.spawn((card(Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(6.0), padding: UiRect::axes(Val::Px(18.0), Val::Px(12.0)), min_width: Val::Px(380.0), border_radius: BorderRadius::all(Val::Px(14.0)), ..default() }), NamingFace))
                .with_children(|c| {
                    c.spawn((text(f, "", 17.0, INK), NamingTitle));
                    c.spawn((Node { padding: UiRect::axes(Val::Px(10.0), Val::Px(5.0)), border: UiRect::all(Val::Px(2.0)), border_radius: BorderRadius::all(Val::Px(8.0)), ..default() }, BorderColor::all(INK), BackgroundColor(Color::WHITE), NamingBox))
                        .with_children(|b| {
                            b.spawn((text(f, "", 20.0, INK), NamingField));
                        });
                    // the crests, each on a little shield, the family's own ringed, under their heading
                    c.spawn((Node { display: Display::None, margin: UiRect::top(Val::Px(4.0)), ..default() }, CrestLabel)).with_children(|l| {
                        l.spawn(text(f, "Pick your crest", 14.0, INK));
                    });
                    if let Some(icons) = &icons {
                        c.spawn((Node { column_gap: Val::Px(8.0), margin: UiRect::vertical(Val::Px(2.0)), display: Display::None, ..default() }, CrestRow)).with_children(|row| {
                            for (i, img) in icons.crests.iter().enumerate() {
                                row.spawn((
                                    Node { width: Val::Px(44.0), height: Val::Px(50.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(Val::Px(3.0)), border_radius: BorderRadius::new(Val::Px(7.0), Val::Px(7.0), Val::Px(22.0), Val::Px(22.0)), ..default() },
                                    BackgroundColor(MUTED),
                                    BorderColor::all(Color::NONE),
                                    Interaction::default(),
                                    bevy::ui::FocusPolicy::Block,
                                    CrestChoice(i),
                                ))
                                .with_children(|b| {
                                    b.spawn(crate::icons::icon(img, crate::icons::CREST_SIZE, Color::WHITE));
                                });
                            }
                        });
                    }
                    c.spawn((text(f, "", 12.0, MUTED), NamingFoot));
                    c.spawn(Node { justify_content: JustifyContent::End, margin: UiRect::top(Val::Px(2.0)), ..default() }).with_children(|row| {
                        crate::ui::small_button(row, f, "Ok", NamingOk);
                    });
                });
        });
}

/// The keyboard while the card is open: letters, spaces, hyphens and
/// apostrophes; Backspace; Enter puts the name in; Escape lets it go. Every
/// key is then hidden from the rest of the game for the frame.
fn keys(mut typed: MessageReader<KeyboardInput>, mut keys: ResMut<ButtonInput<KeyCode>>, mut naming: ResMut<Naming>, mut out: ResMut<Outgoing>) {
    let pressed: Vec<Key> = typed.read().filter(|k| k.state.is_pressed()).map(|k| k.logical_key.clone()).collect();
    if naming.target.is_none() {
        return;
    }
    for k in pressed {
        // (a crest is chosen with a click: the keys only close the card)
        if naming.target == Some(Target::Crest) && !matches!(k, Key::Enter | Key::Escape) {
            continue;
        }
        match k {
            Key::Character(c) => {
                // (a saved game's name may have figures and a few marks in it too: "Planet 7, rivers")
                let save = naming.target == Some(Target::Save);
                let longest = if save { crate::saves::NAME_LONGEST } else { isostate_core::edits::NAME_LONGEST };
                for ch in c.chars().filter(|ch| ch.is_alphabetic() || matches!(ch, ' ' | '-' | '\'' | '.') || (save && (ch.is_alphanumeric() || ",&!?()".contains(*ch)))) {
                    if naming.typed.chars().count() < longest {
                        naming.typed.push(ch);
                    }
                }
                naming.version += 1;
            }
            Key::Space => {
                naming.typed.push(' ');
                naming.version += 1;
            }
            Key::Backspace => {
                naming.typed.pop();
                naming.version += 1;
            }
            Key::Enter => {
                put_in(&mut naming, &mut out);
                break;
            }
            Key::Escape => {
                naming.target = None;
                naming.version += 1;
                break;
            }
            _ => {}
        }
    }
    keys.reset_all();
}

/// The name as typed put in, by Enter or the card's Ok, and the card closed: nothing is put in
/// for a name left empty, nor on the card that only offers the crests (a crest is kept as it is
/// clicked).
fn put_in(naming: &mut Naming, out: &mut Outgoing) {
    let name = naming.typed.trim().to_string();
    if let Some(target) = naming.target.take() {
        if !name.is_empty() {
            match target {
                Target::Town(town) => out.0 = Some(Edit::RenameTown { town, name }),
                Target::Family(family) => out.0 = Some(Edit::RenameFamily { family, name }),
                Target::Ordered => out.0 = Some(Edit::NameOrderedTown { name }),
                Target::Save => out.1 = Some(name),
                Target::Crest => {}
            }
        }
    }
    naming.version += 1;
}

/// The card's Ok does what Enter does.
fn ok_clicks(q: Query<&Interaction, (Changed<Interaction>, With<NamingOk>)>, mut naming: ResMut<Naming>, mut out: ResMut<Outgoing>) {
    if q.iter().any(|i| *i == Interaction::Pressed) && naming.target.is_some() && !naming.inline {
        put_in(&mut naming, &mut out);
    }
}

/// A name put in: an edit to be sent to the game's thread, or the saved game's name to be kept.
#[derive(Resource, Default)]
pub struct Outgoing(Option<Edit>, Option<String>);

/// The families' names given in this game, as (what it was, what it is), in the order given. A
/// decision's words are written by the simulation when the decision is made, with the family's name
/// then; the first comes with the game, before a new family game asks for its name (Lexi 107). Its
/// words are shown with the name as it is now (`FormerNames::now`).
#[derive(Clone, Debug, Default)]
pub struct FormerNames(pub Vec<(String, String)>);

impl FormerNames {
    /// Words with every family's name as it now stands: "the Fairfax family" written before the
    /// family took the name Ashworth is "the Ashworth family".
    pub fn now(&self, words: &str) -> String {
        let mut out = words.to_string();
        for (was, is) in &self.0 {
            out = out.replace(&format!("the {was} family"), &format!("the {is} family")).replace(&format!("The {was} family"), &format!("The {is} family"));
        }
        out
    }
}

/// The saved game's name as the player gave it, if they did (`saves::name_given`), read once the
/// game is there; None for its own name ("Fairfax Family", "Planet 7": `saves::save_name`).
#[derive(Resource, Default)]
pub struct SaveName {
    pub given: Option<String>,
    /// the family's crest, if one was chosen (`saves::crest_given`); else its name gives it one
    pub crest: Option<usize>,
    read: bool,
}

/// A click on a town's or a family's name opens it for typing in its place, and so does a click on
/// the saved game's name on the card at the top left.
#[allow(clippy::too_many_arguments)]
fn open_from_buttons(
    card: Query<&Interaction, (Changed<Interaction>, With<crate::ui::FamilyNameText>)>,
    shield: Query<&Interaction, (Changed<Interaction>, With<crate::ui::Crest>)>,
    fam: Option<Res<FamilyView>>,
    sandbox: Option<Res<crate::sandbox::Sandbox>>,
    town: Query<&Interaction, (Changed<Interaction>, With<RenameTitle>)>,
    family: Query<(&Interaction, &FamilyTitle), Changed<Interaction>>,
    picked: Res<crate::Picked>,
    ui: Res<UiState>,
    data: Res<Data>,
    live: Option<Res<Live>>,
    tl: Res<Timeline>,
    mut naming: ResMut<Naming>,
) {
    let present = live.is_some() && (tl.t.floor() as usize) >= data.latest();
    // a click on the name on the card at the top left: in a family game the family's (the card is
    // the family's, whatever the game is called, at the present as in the Family panel); in a
    // sandbox the saved game's, whatever year the clock is on (the name is not the island's)
    if card.iter().any(|i| *i == Interaction::Pressed) && live.is_some() && naming.target.is_none() {
        match fam.as_ref().and_then(|v| v.player()).filter(|_| sandbox.is_none()) {
            Some(me) if present => naming.open_inline(Target::Family(me.rep.index), ""),
            Some(_) => {}
            None => naming.open_inline(Target::Save, ""),
        }
        naming.on_card = naming.target.is_some();
    }
    // a click on the family's shield offers the crests (in a family game: a sandbox's shield
    // bears the island's number)
    if shield.iter().any(|i| *i == Interaction::Pressed) && live.is_some() && naming.target.is_none() && sandbox.is_none() && fam.as_ref().is_some_and(|v| v.player().is_some()) {
        naming.open_crest();
    }
    // a click on a town's name in its note, in a game at the present
    if town.iter().any(|i| *i == Interaction::Pressed) && present && naming.target.is_none() {
        // (begun empty, as a number typed on the start page is: Enter with nothing typed leaves the name)
        if let Some(crate::Pick::Town(t)) = picked.what {
            naming.open_inline(Target::Town(t), "");
        }
    }
    // and on a family's name in the Family panel
    for (i, f) in &family {
        if *i == Interaction::Pressed && present && naming.target.is_none() {
            naming.open_inline(Target::Family(f.0), "");
        }
    }
    // a name typed in place is let go when what it stands in goes: another thing picked for a
    // town's, another panel for a family's
    let gone = match naming.target.filter(|_| naming.inline) {
        Some(Target::Town(t)) => picked.what != Some(crate::Pick::Town(t)),
        Some(Target::Family(_)) => !naming.on_card && ui.tab != Some(crate::ui::Tab::Family),
        Some(Target::Save) => false,
        _ => false,
    };
    if gone {
        naming.target = None;
        naming.inline = false;
        naming.version += 1;
    }
}

/// How wide the card is while it offers the crests: the words under them wrap within it.
const CREST_CARD_WIDTH: f32 = 560.0;

/// The card drawn as the name is typed.
#[allow(clippy::type_complexity)]
#[allow(clippy::too_many_arguments)]
fn draw(
    naming: Res<Naming>,
    data: Res<Data>,
    fam: Option<Res<FamilyView>>,
    save_name: Res<SaveName>,
    mut boxes: Query<&mut Node, (With<NamingBox>, Without<CrestRow>)>,
    mut rows: Query<&mut Node, (With<CrestRow>, Without<NamingBox>)>,
    mut faces: Query<&mut Node, (With<NamingFace>, Without<NamingBox>, Without<CrestRow>)>,
    mut label: Query<&mut Node, (With<CrestLabel>, Without<NamingFace>, Without<NamingBox>, Without<CrestRow>)>,
    mut choices: Query<(&CrestChoice, &mut BorderColor, &mut BackgroundColor)>,
    mut root: Query<&mut Visibility, With<NamingCard>>,
    mut title: Query<&mut Text, (With<NamingTitle>, Without<NamingField>, Without<NamingFoot>)>,
    mut field: Query<&mut Text, (With<NamingField>, Without<NamingTitle>, Without<NamingFoot>)>,
    mut foot: Query<&mut Text, (With<NamingFoot>, Without<NamingTitle>, Without<NamingField>)>,
    mut drawn: Local<Option<u64>>,
) {
    // (drawn once at the first frame and then as the naming changes: until 3 December 2026 it was
    // drawn every frame until the first naming, the first version being 0)
    if *drawn == Some(naming.version) {
        return;
    }
    *drawn = Some(naming.version);
    for mut v in &mut root {
        v.set_if_neq(if naming.target.is_some() && !naming.inline { Visibility::Inherited } else { Visibility::Hidden });
    }
    let Some(target) = naming.target else { return };
    // the crests offered when a new family game is named and when the crest is chosen, the
    // family's own ringed in its colour; no field to type in while only the crest is chosen
    let crests = naming.first || target == Target::Crest;
    for mut n in &mut rows {
        n.display = if crests { Display::Flex } else { Display::None };
    }
    // (the card that only offers the crests says so in its title)
    for mut n in &mut label {
        n.display = if naming.first { Display::Flex } else { Display::None };
    }
    for mut n in &mut faces {
        n.width = if crests { Val::Px(CREST_CARD_WIDTH) } else { Val::Auto };
    }
    for mut n in &mut boxes {
        n.display = if target == Target::Crest { Display::None } else { Display::Flex };
    }
    let me = fam.as_ref().and_then(|v| v.player());
    let own = crate::saves::crest_of(save_name.crest, me.map_or("", |p| p.name.as_str()));
    let accent = me.map_or(INK, |p| p.colour);
    for (c, mut ring, mut bg) in &mut choices {
        let chosen = c.0 == own;
        *ring = BorderColor::all(if chosen { INK } else { Color::NONE });
        *bg = BackgroundColor(if chosen { accent } else { MUTED });
    }
    let (head, said) = match target {
        Target::Town(t) => (format!("Rename {}", data.r.header.towns.get(t).map_or("the town", |x| x.name.as_str())), "Ok or Enter gives it the name; Escape leaves it as it is."),
        Target::Family(f) => (
            format!("Rename the {} family", fam.as_ref().and_then(|v| v.families.iter().find(|r| r.rep.index == f)).map_or("", |r| r.rep.surname.as_str())),
            "Ok or Enter gives them the name; Escape leaves it as it is.",
        ),
        Target::Ordered => ("Name the new town".to_string(), "Ok or Enter gives it the name; Escape lets the game name it."),
        Target::Save => ("Rename the game".to_string(), "Ok or Enter gives it the name; Escape leaves it as it is."),
        Target::Crest => ("Choose your family's crest".to_string(), ""),
    };
    let bear = crate::icons::CREST_NAMES[own].to_lowercase();
    // a new family game asks for its family's name, the island's standing until another is typed
    let (head, said) = match (naming.first, target) {
        (true, Target::Family(f)) => {
            let surname = fam.as_ref().and_then(|v| v.families.iter().find(|r| r.rep.index == f)).map_or(String::new(), |r| r.rep.surname.clone());
            ("Name your family".to_string(), format!("The game calls them the {surname} family. Type a name and press Ok or Enter, or Escape to keep it. They bear {bear}."))
        }
        (_, Target::Crest) => (head, format!("They bear {bear}. Click another for them to bear; Escape leaves it as it is.")),
        _ => (head, said.to_string()),
    };
    for mut t in &mut title {
        t.0 = head.clone();
    }
    for mut t in &mut field {
        t.0 = format!("{}|", naming.typed);
    }
    for mut t in &mut foot {
        t.0 = said.clone();
    }
}

/// A town's name in the title of its note: as typed, with a mark where the next letter goes,
/// while it is typed there; and the town's name as it now stands otherwise, so that a name given
/// shows there as soon as the simulation has it. Under the pointer it is in the accent, to say a
/// click does something.
#[allow(clippy::type_complexity)]
fn title_in_place(
    naming: Res<Naming>,
    picked: Res<crate::Picked>,
    data: Res<Data>,
    live: Option<Res<Live>>,
    mut title: Query<(&mut Text, &mut TextColor, &Interaction), With<RenameTitle>>,
) {
    let Some(crate::Pick::Town(t)) = picked.what else { return };
    let Ok((mut text, mut ink, hover)) = title.single_mut() else { return };
    let typing = naming.inline && naming.target == Some(Target::Town(t));
    let want = if typing { format!("{}|", naming.typed) } else { data.r.header.towns.get(t).map_or(String::new(), |x| x.name.clone()) };
    if text.0 != want {
        text.0 = want;
    }
    let colour = if typing || (live.is_some() && *hover != Interaction::None) { crate::sandbox::HAND_INK } else { INK };
    if ink.0 != colour {
        ink.0 = colour;
    }
}

/// Each family's name in the Family panel: as typed, with a mark where the next letter goes,
/// while it is typed there, and else as it now stands; in the hand's ink under the pointer.
fn family_titles(naming: Res<Naming>, fam: Option<Res<FamilyView>>, live: Option<Res<Live>>, mut titles: Query<(&mut Text, &mut TextColor, Option<&Interaction>, &FamilyTitle)>) {
    for (mut text, mut ink, hover, f) in &mut titles {
        let typing = naming.inline && naming.target == Some(Target::Family(f.0));
        let surname = if typing { format!("{}|", naming.typed) } else { fam.as_ref().and_then(|v| v.families.iter().find(|r| r.rep.index == f.0)).map_or(String::new(), |r| r.rep.surname.clone()) };
        let want = format!("The {surname} family");
        if text.0 != want {
            text.0 = want;
        }
        let colour = if typing || (live.is_some() && hover.is_some_and(|h| *h != Interaction::None)) { crate::sandbox::HAND_INK } else { INK };
        if ink.0 != colour {
            ink.0 = colour;
        }
    }
}

/// A click on a crest: the family bears it from now, kept beside the saves at once. The card that
/// only offers crests closes; the one that names a new family stays for the name.
fn crest_clicks(q: Query<(&Interaction, &CrestChoice), Changed<Interaction>>, mut naming: ResMut<Naming>, mut name: ResMut<SaveName>, live: Option<Res<Live>>, mut toasts: ResMut<Toasts>, time: Res<Time>) {
    let Some(live) = live else { return };
    for (i, c) in &q {
        if *i != Interaction::Pressed || naming.target.is_none() {
            continue;
        }
        match crate::saves::set_crest(&crate::saves::folder(), live.started, c.0) {
            Ok(()) => name.crest = Some(c.0),
            Err(e) => toasts.say("orders_refused", &format!("The crest could not be kept: {}", crate::saves::plainly(&e)), "The game", time.elapsed_secs()),
        }
        if naming.target == Some(Target::Crest) {
            naming.target = None;
        }
        naming.version += 1;
    }
}

/// The saved game's name: read from beside the saves once the game is there, and a name put in
/// kept there at once (it is the player's, not the island's: nothing is sent to the game's thread,
/// and taking an edit back leaves it). Its own name typed again lets it follow its own again.
fn keep_save_name(mut out: ResMut<Outgoing>, mut name: ResMut<SaveName>, live: Option<Res<Live>>, fam: Option<Res<FamilyView>>, data: Res<Data>, mut toasts: ResMut<Toasts>, time: Res<Time>) {
    let Some(live) = live else {
        out.1 = None;
        return;
    };
    let folder = crate::saves::folder();
    if !name.read {
        name.given = crate::saves::name_given(&folder, live.started);
        name.crest = crate::saves::crest_given(&folder, live.started);
        name.read = true;
    }
    if let Some(typed) = out.1.take() {
        let family = fam.as_ref().and_then(|v| v.player()).map_or(String::new(), |p| p.name.clone());
        let own = crate::saves::save_name(None, &family, data.r.header.meta.seed);
        let given = (typed != own).then_some(typed);
        match crate::saves::set_name(&folder, live.started, given.as_deref().unwrap_or("")) {
            Ok(()) => name.given = given,
            Err(e) => toasts.say("orders_refused", &format!("The name could not be kept: {}", crate::saves::plainly(&e)), "The game", time.elapsed_secs()),
        }
    }
}

/// A name put in goes to the game's thread, under the hand's guards (the
/// present, nothing else out); its answer goes up as a toast.
#[allow(clippy::too_many_arguments)]
#[allow(clippy::too_many_arguments)]
fn answered(mut out: ResMut<Outgoing>, mut naming: ResMut<Naming>, live: Option<Res<Live>>, mut game: Option<ResMut<Game>>, tl: Res<Timeline>, data: Res<Data>, mut toasts: ResMut<Toasts>, time: Res<Time>, fam: Option<ResMut<FamilyView>>) {
    let now = time.elapsed_secs();
    let (Some(live), Some(game)) = (live, game.as_mut()) else {
        out.0 = None;
        return;
    };
    if let Some(edit) = out.0.take() {
        if (tl.t.floor() as usize) < data.latest() {
            toasts.say("orders_refused", crate::sandbox::PAST, "By hand", now);
        } else if game.busy || live.turning() {
            toasts.say("orders_refused", crate::sandbox::BUSY, "By hand", now);
        } else {
            // (a family's name as it was, for a decision's words written before: `FormerNames`)
            if let (Edit::RenameFamily { family, name }, Some(mut fam)) = (&edit, fam) {
                let was = fam.families.iter().find(|r| r.rep.index == *family).map(|r| r.rep.surname.clone());
                if let Some(was) = was.filter(|w| w != name) {
                    fam.former.0.push((was, name.clone()));
                }
            }
            live.send(Cmd::ByHand(edit));
            game.busy = true;
            game.note = None;
            naming.sent = true;
        }
        return;
    }
    if naming.sent && !game.busy {
        naming.sent = false;
        if let Some((ok, line)) = &game.note {
            toasts.say(if *ok { "hand" } else { "orders_refused" }, line, "By hand", now);
        }
    }
}

/// The names as the game's thread last sent them, written into the run's
/// towns and the families' rows: at once if nothing else holds the run, or
/// on a later frame.
fn take_names(live: Option<Res<Live>>, mut data: ResMut<Data>, fam: Option<ResMut<FamilyView>>, mut ui: ResMut<UiState>) {
    let Some(live) = live else { return };
    let names = &live.standing.town_names;
    let differ = data.r.header.towns.iter().zip(names).any(|(t, n)| t.name != *n);
    if differ {
        if let Some(r) = std::sync::Arc::get_mut(&mut data.r) {
            for (t, n) in r.header.towns.iter_mut().zip(names) {
                if t.name != *n {
                    t.name = n.clone();
                }
            }
            ui.dirty += 1;
        }
    }
    if let Some(mut fam) = fam {
        let surnames = &live.standing.surnames;
        let mut changed = false;
        for row in fam.families.iter_mut() {
            if let Some(n) = surnames.get(row.rep.index) {
                if row.rep.surname != *n {
                    row.rep.surname = n.clone();
                    changed = true;
                }
            }
        }
        if changed {
            ui.dirty += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_decision_written_before_the_family_was_named_says_its_name_as_it_is_now() {
        let former = FormerNames(vec![("Fairfax".into(), "Ashworth".into()), ("Ashworth".into(), "Hale".into())]);
        assert_eq!(former.now("Which trade does the Fairfax family start in, at Sandmere?"), "Which trade does the Hale family start in, at Sandmere?");
        assert_eq!(former.now("The Ashworth family's seat"), "The Hale family's seat");
        // (a name that only begins the same is left)
        assert_eq!(former.now("the Fairfaxes"), "the Fairfaxes");
    }

    /// Lexi 144: "In the "name your family" window there should be a "Pick your crest" text above
    /// the crests, and the whole window should have an Ok instead of only accepting Enter".
    #[test]
    fn the_naming_card_has_its_crests_heading_and_an_ok_that_puts_the_name_in() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default())).init_asset::<Font>();
        app.insert_resource(crate::UiFont(Handle::default())).init_resource::<Naming>().init_resource::<Outgoing>().add_systems(Startup, spawn_card).add_systems(Update, ok_clicks);
        app.update();
        let world = app.world_mut();
        // the heading, over the crests' row and folded away until a new family game asks
        let (label, shown) = world.query_filtered::<(Entity, &Node), With<CrestLabel>>().single(world).map(|(e, n)| (e, n.display)).unwrap();
        assert_eq!(shown, Display::None);
        let words: Vec<String> = world.query::<(&Text, &ChildOf)>().iter(world).filter(|(_, c)| c.parent() == label).map(|(t, _)| t.0.clone()).collect();
        assert_eq!(words, ["Pick your crest"]);
        // Ok does what Enter does: the name as typed put in, and the card closed
        world.resource_mut::<Naming>().open(Target::Town(2), "Ashby");
        let ok = world.query_filtered::<Entity, With<NamingOk>>().single(world).unwrap();
        world.entity_mut(ok).insert(Interaction::Pressed);
        app.update();
        assert_eq!(app.world().resource::<Outgoing>().0, Some(Edit::RenameTown { town: 2, name: "Ashby".into() }));
        assert!(!app.world().resource::<Naming>().typing());
        // and nothing is put in for a name left empty
        let mut naming = Naming::default();
        let mut out = Outgoing::default();
        naming.open(Target::Ordered, "  ");
        put_in(&mut naming, &mut out);
        assert!(out.0.is_none() && naming.target.is_none());
    }
}
