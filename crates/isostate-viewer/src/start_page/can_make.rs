//! The new game's "Can make" row: how many of the game's goods the region's
//! ground can ever make, and the grounds it lacks, said where the player
//! chooses the region (the core's `can_make`, docs/designs/made-when.md). A
//! region is not given what it lacks and nothing comes from outside (the
//! manager's decision of 18 December 2026, which Stella had left to it), and
//! the game warns at the pick (her wish of that day: "warn the player
//! basically that a region is missing an important ore"). Planet 7, the
//! default, can make 145 of 237 and is the poorest of fourteen counted.
//!
//! The planets a release carries are said from `CARRIED` at once, which a
//! test holds to the core's reading; any other region is read on a thread
//! from its kept land (`can_make::of_kept`, a few seconds), and one not yet
//! made says so: making it takes a minute or more, and the game makes it at
//! Start game.

use std::sync::mpsc::{channel, Receiver};

use isostate_core::can_make::Said;

use super::*;

/// What each planet a release carries can make (carried.rs: the first
/// game's, then `READY`), by its number and knobs: the goods its ground can
/// ever make, and each ground it lacks with the goods that hang on it, the
/// most first, as `can_make::of_kept` read them on 21 December 2026 (after the market's rework: 237 goods). The test
/// `the_carried_planets_say_what_the_core_reads` holds them to it.
pub(super) const CARRIED: [(u64, &str, usize, &[(&str, usize)]); 6] = [
    (7, "", 145, &[("gas", 26), ("sulfur", 20), ("cryolite", 7), ("tin", 4), ("tungsten", 4), ("nickel", 2), ("platinum", 2), ("gold", 2), ("cobalt arsenide", 2), ("chromite", 1)]),
    (30, "", 165, &[("gas", 46), ("sulfur", 25), ("cryolite", 7), ("tin", 4), ("cobalt arsenide", 4)]),
    (1, "", 212, &[("cobalt arsenide", 10), ("barite", 7), ("carbonatite", 1)]),
    (34, "", 182, &[("gas", 13), ("cobalt arsenide", 5), ("nickel", 4), ("barite", 3), ("platinum", 2), ("gold", 2), ("lead and zinc", 1)]),
    (38, "", 189, &[("gas", 14), ("cobalt arsenide", 5), ("nickel", 4), ("barite", 3)]),
    (39, "", 174, &[("gas", 49), ("sulfur", 26), ("oil", 2)]),
];

/// What the row says of the region chosen.
#[derive(Clone, Debug, PartialEq)]
pub enum Reading {
    /// read: the count and what it lacks
    Read(Said),
    /// being read on its thread
    Reading,
    /// the region is not made yet (Start game makes it), or it cannot be read
    NotMade,
}

/// The land a choice is on, as the row reads it: the planet's number and the
/// island's settings that lay its land (`Choices::ready`'s, the people's left
/// out). The start does not move what the ground can make.
fn land_of(c: &Choices) -> (u64, Island) {
    (c.seed, Island { people: None, towns: None, density: None, ..c.island_said() })
}

/// A carried planet's reading, from `CARRIED`.
pub(super) fn carried(seed: u64, island: &Island) -> Option<Said> {
    CARRIED.iter().find(|(s, knobs, ..)| *s == seed && Island::parse(knobs).ok().as_ref() == Some(island)).map(|&(_, _, can, lacks)| Said {
        can,
        of: menu::GOODS,
        lacks: lacks.iter().map(|&(w, n)| (w.to_string(), n)).collect(),
    })
}

/// The row's reading and the thread that makes it. Begun again each time the menu is entered
/// (`start_page::enter`), with the page: the reading is written on the row only when it changes, and
/// a region that was not made may have been made by the game just left.
#[derive(Resource, Default)]
pub(super) struct Row {
    /// the land read, and what it says
    on: Option<(u64, Island)>,
    pub(super) reading: Option<Reading>,
    rx: Option<std::sync::Mutex<Receiver<((u64, Island), Reading)>>>,
}

impl Row {
    /// Whether the reading is on its thread (a picture of the page waits for it).
    pub(super) fn pending(&self) -> bool {
        self.rx.is_some()
    }
}

/// The row's figure, its line under it, and its tooltip's rows: each ground
/// lacking, with the goods that wait on it.
pub(super) fn words(r: &Reading) -> (String, String, Vec<(String, String)>) {
    match r {
        Reading::Read(s) => {
            let figure = format!("{} of {} goods", s.can, s.of);
            let names: Vec<&str> = s.lacks.iter().take(4).map(|(w, _)| w.as_str()).collect();
            let line = match (names.len(), s.lacks.len()) {
                (0, _) => "Its ground holds all the game's goods need.".to_string(),
                (n, all) if all > n => format!("No {} and more.", names.join(", ")),
                _ => format!("No {}.", and_list(&names)),
            };
            let rows = s.lacks.iter().map(|(w, n)| (format!("No {w}"), crate::clock::count(*n, "good"))).collect();
            (figure, line, rows)
        }
        Reading::Reading => ("\u{2026}".into(), "Reading the region's ground.".into(), Vec::new()),
        Reading::NotMade => ("Not known yet".into(), "Known once the region is made, at Start game.".into(), Vec::new()),
    }
}

/// "a, b and c".
fn and_list(names: &[&str]) -> String {
    match names {
        [] => String::new(),
        [one] => one.to_string(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// What the row's tooltip says (docs/designs/words.md: three sentences at most).
pub const CAN_MAKE_SAYS: &str = "How many of the game's goods this region's ground can ever make, whatever ideas come. Below, each ground it lacks and the goods that wait on it. A region is not given what it lacks, and nothing comes from outside.";

/// The marks of the row's figure and line.
#[derive(Component)]
pub(super) struct CanMakeFigure;
#[derive(Component)]
pub(super) struct CanMakeLine;
#[derive(Component)]
pub(super) struct CanMakeTip;

/// The row, in a field's own style (`field_row`): its term, its figure and its line.
pub(super) fn row(p: &mut ChildSpawnerCommands, f: &Handle<Font>) {
    p.spawn((Node { flex_direction: FlexDirection::Column, padding: UiRect::axes(Val::Px(8.0), Val::Px(4.0)), border: UiRect::all(Val::Px(2.0)), border_radius: BorderRadius::all(Val::Px(10.0)), row_gap: Val::Px(1.0), flex_shrink: 0.0, ..default() }, BorderColor::all(Color::NONE), Fits::Field))
        .with_children(|r| {
            r.spawn((Node { align_items: AlignItems::Center, column_gap: Val::Px(10.0), ..default() }, Interaction::default(), CanMakeTip, tip("Can make", CAN_MAKE_SAYS))).with_children(|line| {
                line.spawn(Node { width: Val::Px(84.0), flex_shrink: 0.0, ..default() }).with_children(|l| {
                    l.spawn(ui::text(f, "Can make", 14.5, MUTED));
                });
                line.spawn((ui::text(f, "", 17.0, INK), Node { padding: UiRect::axes(Val::Px(4.0), Val::Px(1.0)), ..default() }, CanMakeFigure));
            });
            r.spawn((ui::text(f, "", 13.0, MUTED), Node { margin: UiRect::left(Val::Px(94.0)), ..default() }, CanMakeLine));
        });
}

/// Read the land chosen where it changed (at once for a carried planet, else
/// on a thread), and say the reading on the row.
#[allow(clippy::type_complexity)]
pub(super) fn draw_row(
    page: Res<Page>,
    mut row: ResMut<Row>,
    mut figure: Query<&mut Text, (With<CanMakeFigure>, Without<CanMakeLine>)>,
    mut line: Query<&mut Text, (With<CanMakeLine>, Without<CanMakeFigure>)>,
    mut tips: Query<&mut crate::tips::Tip, With<CanMakeTip>>,
) {
    let on = land_of(&page.choices);
    let mut changed = false;
    if row.on.as_ref() != Some(&on) {
        let reading = match carried(on.0, &on.1) {
            Some(s) => Reading::Read(s),
            None => {
                let (tx, rx) = channel();
                let asked = on.clone();
                std::thread::Builder::new()
                    .name("can make".into())
                    .spawn(move || {
                        let got = match isostate_core::can_make::of_kept(asked.0, &asked.1) {
                            Ok(Some(s)) => Reading::Read(s),
                            _ => Reading::NotMade,
                        };
                        let _ = tx.send((asked, got));
                    })
                    .ok();
                row.rx = Some(std::sync::Mutex::new(rx));
                Reading::Reading
            }
        };
        row.on = Some(on.clone());
        row.reading = Some(reading);
        changed = true;
    }
    let got = row.rx.as_ref().and_then(|rx| rx.lock().ok()?.try_recv().ok());
    if let Some((asked, reading)) = got {
        row.rx = None;
        if Some(&asked) == row.on.as_ref() {
            row.reading = Some(reading);
            changed = true;
        }
    }
    if !changed {
        return;
    }
    let Some(reading) = row.reading.as_ref() else { return };
    let (fig, ln, rows) = words(reading);
    for mut t in &mut figure {
        t.0 = fig.clone();
    }
    for mut t in &mut line {
        t.0 = ln.clone();
    }
    for mut t in &mut tips {
        *t = tip_of(&fig, &rows);
    }
}

/// The row's tooltip: its figure, what it is, and each ground lacking.
pub(super) fn tip_of(figure: &str, rows: &[(String, String)]) -> crate::tips::Tip {
    let g = crate::words::glossary();
    let rows = rows.iter().map(|(a, b)| (crate::words::plain(a.clone()), crate::words::plain(b.clone()))).collect();
    crate::tips::Tip::new("Can make", crate::tips::TipBody { term: "Can make".into(), value: Some(figure.to_string()), says: g.pieces(CAN_MAKE_SAYS, None), rows, ..default() })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Back at the menu after a game, the page laid anew says the same planet's count again.
    #[test]
    fn the_row_is_filled_again_when_the_menu_is_entered_again() {
        let mut app = App::new();
        app.init_resource::<crate::loading::Loading>().add_systems(Update, draw_row);
        for time in ["at first", "after a game"] {
            super::super::enter(app.world_mut());
            app.world_mut().resource_mut::<Page>().choices = Choices::default();
            let figure = app.world_mut().spawn((Text::default(), CanMakeFigure)).id();
            app.update();
            assert_eq!(app.world().get::<Text>(figure).unwrap().0, "145 of 237 goods", "{time}");
            app.world_mut().despawn(figure);
        }
        isostate_core::globeland::hold_planets(false);
    }

    /// The planets a release carries say on the page what the core reads of their land.
    #[test]
    fn the_carried_planets_say_what_the_core_reads() {
        assert_eq!(CARRIED.len(), crate::carried::planets().len());
        let mut wrong = Vec::new();
        for (seed, knobs) in crate::carried::planets() {
            let island = Island::parse(knobs).unwrap();
            let said = carried(seed, &island).unwrap_or_else(|| panic!("planet {seed} {knobs:?} is carried and has no row in CARRIED"));
            let read = isostate_core::can_make::of_kept(seed, &island).expect("the land reads");
            let Some(read) = read else {
                // (a machine that has not made this planet: the gate's has them all)
                eprintln!("planet {seed} {knobs:?} is not kept here: not checked");
                continue;
            };
            if said != read {
                // (the row CARRIED should hold, to be pasted)
                wrong.push(format!("({seed}, {knobs:?}, {}, &{:?}),", read.can, read.lacks));
            }
        }
        assert!(wrong.is_empty(), "CARRIED against the core's reading; it should be:\n{}", wrong.join("\n"));
    }

    #[test]
    fn the_row_says_a_count_and_the_grounds_lacking() {
        let s = carried(7, &Island::default()).unwrap();
        let (fig, line, rows) = words(&Reading::Read(s));
        assert_eq!(fig, "145 of 237 goods");
        assert_eq!(line, "No gas, sulfur, cryolite, tin and more.");
        assert_eq!(rows[..2], [("No gas".to_string(), "26 goods".to_string()), ("No sulfur".to_string(), "20 goods".to_string())]);
        assert_eq!(crate::words::sentences(CAN_MAKE_SAYS).len(), 3);
        // the page's default choices are planet 7's own region
        assert_eq!(carried(land_of(&Choices::default()).0, &land_of(&Choices::default()).1).map(|s| s.can), Some(145));
    }
}
