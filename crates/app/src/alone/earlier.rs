//! Is an earlier day told alike wherever it is told? The game rests on going back and asking why, and
//! nobody who finds three numbers of people for one town on one day will believe any of them.
//!
//! A game is lived into its second year and turned back to April of the first. There one town is
//! asked for its people in four places: on its card, in the tooltip of the word, on the line over the
//! years and on the map. It is asked twice: at once, while the day is told from what was written down,
//! and when its month has been lived again.

use super::setup::Setup;
use super::view::{run_to, wait};
use super::walk::Walk;
use base::*;
use board::{Thing, WorksState};
use draw::Painter;
use game::Player;
use record::{At, Figure};
use screens::Settings;
use std::path::PathBuf;
use ui::TextLook;
use views::{Asked, Chosen};

/// What one town says of itself in one place.
type Said = (&'static str, f64);

pub(crate) fn told_alike(setup: &Setup, folder: &std::path::Path, painter: &mut Painter) -> Result<String, String> {
    let (then, now) = (Day::of(1750, Month(3), 15), Day::of(1751, Month(1), 10));
    let player = Player::begin_in(setup.game("Earlier"), folder);
    wait(&player, "the region", |p| p.sight())?;
    run_to(&player, now)?;
    let out = |name: &str| PathBuf::from(format!("{name}.png"));
    let shelf = game::Shelf { folder: folder.join("no shelf") };
    let mut walk = Walk::begin(painter, shelf, Settings::default(), [1600, 900], &out)?;
    walk.play(player);
    walk.choose("town:largest")?;
    let Some(Thing::Town(town)) = walk.screens.chosen() else { return Err("no town could be chosen".to_string()) };

    walk.go("glance 1750-04-15; map people; wait 0.2")?;
    let early = walk.screens.standing().and_then(|s| s.earlier).ok_or("nobody says what the day is told from")?;
    if early.month != Day::of(1750, Month(3), 30) { return Err(format!("the figures of 15 April are said to be of the month that ends on day {}", early.month.0)); }
    let first = places(&mut walk, town)?;
    board_and_record(&walk).map_err(|why| format!("as it was written down: {why}"))?;
    walk.settle()?;
    let late = walk.screens.standing().and_then(|s| s.earlier).ok_or("nobody says what the day is told from")?;
    if late.state != late.month { return Err(format!("the month was not lived again: it is still told from day {}, and at first it was from day {}", late.state.0, early.state.0)); }
    let second = places(&mut walk, town)?;
    for (when, all) in [("at once", &first), ("once its month was lived again", &second)] {
        if all.iter().any(|s| (s.1 - all[0].1).abs() > 0.5) { return Err(format!("{when} one town has on one day: {}", all.iter().map(|(place, n)| format!("{n:.0} people {place}")).collect::<Vec<_>>().join(", "))); }
    }
    if first[0].1 != second[0].1 { return Err(format!("the card says {:.0} people at once and {:.0} when the month has been lived again", first[0].1, second[0].1)); }
    let everywhere = board_and_record(&walk)?;
    // Back in the present nothing is of an earlier day.
    walk.go("look now")?;
    if walk.screens.standing().is_some_and(|s| s.earlier.is_some()) { return Err("in the present it is still told of an earlier day".to_string()); }
    let today = places(&mut walk, town)?;
    if today.iter().any(|s| (s.1 - today[0].1).abs() > 0.5) { return Err(format!("today: {today:?}")); }
    Ok(format!("{:.0} people in April and {:.0} ten months later, in four places each; {everywhere}", second[0].1, today[0].1))
}

/// How many people a town has on the day on show, wherever that is told.
fn places(walk: &mut Walk, town: TownId) -> Result<Vec<Said>, String> {
    let mut out: Vec<Said> = Vec::new();
    // The card: the word, and the number at the end of its line.
    walk.go("wait 0.1")?;
    let (at, card) = beside(walk, "People", TextLook::Body, TextLook::Number).ok_or("the card of the town has no line for its people")?;
    out.push(("on its card", card));
    // The tooltip of the word has the word again, as a heading.
    walk.go(&format!("hover {},{}", at[0], at[1]))?;
    let (_, tip) = beside(walk, "People", TextLook::Heading, TextLook::Number).ok_or("no tooltip opens over the word on the card, or it has no number")?;
    out.push(("in the tooltip", tip));
    walk.go("hover 800,2")?;

    let sight = walk.screens.sight().ok_or("there is no region")?;
    let record = walk.screens.record().ok_or("there is no record")?;
    let figure = Figure::of("people", At::Town(town)).ok_or("nobody keeps the people of towns")?;
    // The line, at the end of the month or, in the month that is not over, at its last point.
    let line = record.line(figure);
    let point = line.iter().find(|p| p.0 >= sight.day).or(line.last()).and_then(|p| p.1).ok_or("the line has a gap")?;
    out.push(("on the line", f64::from(point)));

    let chosen = Chosen::plain(views::find("people").ok_or("there is no map of people")?);
    let asked = Asked { chosen: &chosen, sight: &sight, record: &record, other: None, day: sight.day, metres_a_point: 10.0 };
    let middle = sight.board.towns.get(town).ok_or("the town is not on the board")?.middle;
    // Where the map shows how thick people live, it is asked for the number behind the shade.
    let (of, map) = views::under(&asked, middle).ok_or("the map says nothing of the middle of the town")?;
    let map = if of.measure == figure.measure && of.at == figure.at { f64::from(map) } else { record.value(figure, sight.day).map(f64::from).ok_or("the record says nothing on that day")? };
    out.push(("on the map", map));
    out.push(("on the board", f64::from(sight.board.towns[town].people)));
    Ok(out)
}

/// The number that stands at the end of the line on which a word stands.
fn beside(walk: &mut Walk, word: &str, look: TextLook, number: TextLook) -> Option<([f32; 2], f64)> {
    let all = walk.screens.ui().written();
    all.iter().filter(|w| w.text == word && w.look == look && w.seen.w > 1.0).find_map(|w| {
        let value = all.iter().filter(|n| n.look == number && (n.at.y + n.at.h / 2.0 - w.at.y - w.at.h / 2.0).abs() < 6.0 && n.at.x > w.at.x && n.at.x < w.at.x + 560.0).min_by(|a, b| a.at.x.total_cmp(&b.at.x))?;
        let plain: String = value.text.chars().filter(|c| c.is_ascii_digit() || *c == '.').collect();
        Some(([w.seen.x + 4.0, w.seen.y + w.seen.h / 2.0], plain.parse().ok()?))
    })
}

/// Do the board and the record of an earlier month say the same of every town, price and works?
fn board_and_record(walk: &Walk) -> Result<String, String> {
    let sight = walk.screens.sight().ok_or("there is no region")?;
    let record = walk.screens.record().ok_or("there is no record")?;
    let of = |key: &str, at: At| Figure::of(key, at).and_then(|f| record.value(f, sight.day)).map(f64::from);
    let alike = |a: f64, b: f64| (a - b).abs() <= 0.002 * a.abs().max(b.abs());
    let (mut prices, mut works) = (0, 0);
    for (t, line) in sight.board.towns_alive() {
        let people = of("people", At::Town(t));
        if people != Some(f64::from(line.people)) { return Err(format!("{} has {} people on the board and {people:?} in the record", line.name, line.people)); }
        for (w, l) in sight.board.wares.row(t).iter().enumerate() {
            let (board, written) = (l.price.map(|p| p.to_f64()), of("price", At::TownWare(t, WareId::new(w))));
            let same = match (board, written) { (Some(a), Some(b)) => alike(a, b), (a, b) => a.is_none() && b.is_none() };
            if !same { return Err(format!("ware {w} in {} costs {board:?} on the board and {written:?} in the record", line.name)); }
            prices += usize::from(board.is_some());
        }
    }
    for (w, l) in sight.board.works.iter().filter(|(_, l)| l.state != WorksState::Gone) {
        let Some(hands) = of("hands", At::Works(w)) else { continue };
        if !alike(f64::from(l.hands), hands) { return Err(format!("{} has {} hands on the board and {hands} in the record", l.name, l.hands)); }
        works += 1;
    }
    Ok(format!("{prices} prices and the hands of {works} works are the same on the board and in the record"))
}
