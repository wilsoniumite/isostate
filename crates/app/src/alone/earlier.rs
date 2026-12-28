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

/// From here on a map writes "12k", and that is no witness for 12,149.
const WRITTEN_SHORT: u32 = 10_000;

/// What one town says of itself in one place.
type Said = (&'static str, f64);

pub(crate) fn told_alike(setup: &Setup, folder: &std::path::Path, painter: &mut Painter) -> Result<String, String> {
    let (then, now) = (Day::of(1750, Month(3), 15), Day::of(1751, Month(1), 10));
    let player = Player::begin_in(setup.game("Earlier"), folder);
    wait(&player, "the region", |p| p.sight())?;
    run_to(&player, now)?;
    let out = |name: &str| PathBuf::from(format!("{name}.png"));
    let shelf = game::Shelf { folder: folder.join("no shelf") };
    let mut walk = Walk::begin(painter, shelf, Settings::default(), [1600, 900], false, &out)?;
    walk.play(player);
    walk.choose("town:largest")?;
    // The largest that a map writes out in full.
    let sight = walk.screens.sight().ok_or("there is no region")?;
    let (town, name) = sight.board.towns_alive().filter(|(_, t)| (1..WRITTEN_SHORT * 8 / 10).contains(&t.people)).max_by_key(|(_, t)| t.people).map(|(id, t)| (id, t.name.clone())).ok_or("no town has a few thousand people")?;
    walk.choose(&format!("town:{}", town.0))?;
    if walk.screens.chosen() != Some(Thing::Town(town)) { return Err(format!("{name} could not be chosen")); }

    // A piece of country round it, for what is drawn today has to answer for a day on which some of its fields
    // were not cut out yet.
    walk.go(&format!("at \"{name}\" 20000; click \"Area\"; draw 760,250 1000,220 1240,260 1260,450 1200,640 1000,680 760,640 740,450; wait 0.5"))?;
    let area = |walk: &mut Walk| -> Result<f64, String> {
        walk.go("open area; wait 0.2")?;
        let n = beside(walk, "People", TextLook::Heading, TextLook::Number).ok_or("the area that was drawn does not say how many live in it")?.1;
        walk.go("open nothing; wait 0.1")?;
        Ok(n)
    };
    area(&mut walk)?;
    walk.choose(&format!("town:{}", town.0))?;

    walk.go(&format!("at \"{name}\" 20000; glance 1750-04-15; map people; wait 0.4"))?;
    let early = walk.screens.standing().and_then(|s| s.earlier).ok_or("nobody says what the day is told from")?;
    if early.month != Day::of(1750, Month(3), 30) { return Err(format!("the figures of 15 April are said to be of the month that ends on day {}", early.month.0)); }
    let first = places(&mut walk, town)?;
    let inside = area(&mut walk)?;
    walk.choose(&format!("town:{}", town.0))?;
    let at_once = board_and_record(&walk, record::NOT_PUT_BACK).map_err(|why| format!("as it was written down: {why}"))?;
    walk.settle()?;
    let late = walk.screens.standing().and_then(|s| s.earlier).ok_or("nobody says what the day is told from")?;
    if late.state != late.month { return Err(format!("the month was not lived again: it is still told from day {}, and at first it was from day {}", late.state.0, early.state.0)); }
    let second = places(&mut walk, town)?;
    for (when, all) in [("at once", &first), ("once its month was lived again", &second)] {
        if all.iter().any(|s| (s.1 - all[0].1).abs() > 0.5) { return Err(format!("{when} one town has on one day: {}", all.iter().map(|(place, n)| format!("{n:.0} people {place}")).collect::<Vec<_>>().join(", "))); }
    }
    if first[0].1 != second[0].1 { return Err(format!("the card says {:.0} people at once and {:.0} when the month has been lived again", first[0].1, second[0].1)); }
    let everywhere = board_and_record(&walk, &[])?;
    if at_once != everywhere { return Err(format!("at once {at_once}, and once the month was lived again {everywhere}")); }
    let again = area(&mut walk)?;
    if inside < first[0].1 || inside != again { return Err(format!("{inside:.0} people live in the area round {name} at once, and {again:.0} once the month was lived again")); }
    walk.choose(&format!("town:{}", town.0))?;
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
    // The card: the word, and the number that stands under it as a headline.
    walk.go("wait 0.1")?;
    let (at, card) = below(walk, "People").ok_or("the card of the town has no headline number for its people")?;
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

    // The map of people writes under the name of each town how many live there. It is read off the
    // window, beside the panels, and not asked of whoever drew it.
    let name = &sight.board.towns.get(town).ok_or("the town is not on the board")?.name;
    out.push(("on the map", under_the_name(walk, name).ok_or_else(|| format!("the map of people writes no number under {name}"))?));
    out.push(("on the board", f64::from(sight.board.towns[town].people)));
    Ok(out)
}

/// The number that a map writes under the name of a town, which stands over the land and not on a panel.
fn under_the_name(walk: &mut Walk, name: &str) -> Option<f64> {
    const PANELS_END: f32 = 660.0;
    let all = walk.screens.ui().written();
    let on_map = |w: &&ui::Written| w.at.x > PANELS_END && w.at.x < 1300.0;
    let title = all.iter().filter(on_map).find(|w| w.text == name && matches!(w.look, TextLook::Title | TextLook::Heading | TextLook::Small))?;
    let middle = title.at.x + title.at.w / 2.0;
    let under = all.iter().filter(on_map).find(|w| w.look == TextLook::Faint && (w.at.x + w.at.w / 2.0 - middle).abs() < 12.0 && (title.at.y..title.at.y + 40.0).contains(&w.at.y) && w.at.y > title.at.y)?;
    under.text.replace(',', "").parse().ok()
}

/// The headline number under a word on a card.
fn below(walk: &mut Walk, word: &str) -> Option<([f32; 2], f64)> {
    let all = walk.screens.ui().written();
    all.iter().filter(|w| w.text == word && w.look == TextLook::Faint && w.seen.w > 1.0).find_map(|w| {
        let value = all.iter().find(|n| n.look == TextLook::Heading && (n.at.x - w.at.x).abs() < 4.0 && n.at.y > w.at.y && n.at.y < w.at.y + 36.0)?;
        Some(([w.seen.x + 4.0, w.seen.y + w.seen.h / 2.0], value.text.replace(',', "").parse().ok()?))
    })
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

/// Do the region on show and the record of an earlier month say the same: of every town, price and works, and
/// of whatever else is written down, but for some figures?
fn board_and_record(walk: &Walk, but: &[&str]) -> Result<String, String> {
    let sight = walk.screens.sight().ok_or("there is no region")?;
    let record = walk.screens.record().ok_or("there is no record")?;
    let of = |key: &str, at: At| Figure::of(key, at).and_then(|f| record.value(f, sight.day)).map(f64::from);
    let alike = |a: f64, b: f64| (a - b).abs() <= 0.002 * a.abs().max(b.abs());
    let (mut prices, mut works) = (0, 0);
    for (t, line) in sight.board.towns_alive() {
        let people = of("people", At::Town(t));
        if people != Some(f64::from(line.people)) { return Err(format!("{} has {} people on the board and {people:?} in the record", line.name, line.people)); }
        for (w, l) in sight.board.wares.row(t).iter().enumerate() {
            let (board, written) = (l.went_for().map(|p| p.to_f64()), of("price", At::TownWare(t, WareId::new(w))));
            let same = match (board, written) { (Some(a), Some(b)) => alike(a, b), (a, b) => a.is_none() && b.is_none() };
            if !same { return Err(format!("ware {w} in {} costs {board:?} on the board and {written:?} in the record", line.name)); }
            prices += usize::from(board.is_some());
        }
    }
    // Every works that is written down stands on the board, and with as many hands.
    for (w, l) in sight.board.works.iter() {
        let stands = !matches!(l.state, WorksState::Gone | WorksState::Rising);
        let Some(hands) = of("hands", At::Works(w)) else { continue };
        if !stands || !alike(f64::from(l.hands), hands) { return Err(format!("{} stands: {stands}, with {} hands on the board and {hands} in the record", l.name, l.hands)); }
        works += 1;
    }
    // And all the rest. A few pieces of ground and of road have been parted since, and answer for a whole.
    let wrong: Vec<String> = record.unlike(&sight, sight.day).into_iter().filter(|(key, all, other)| other * 20 > *all && !but.contains(key)).map(|(key, all, other)| format!("{key} at {other} of {all} places")).collect();
    if !wrong.is_empty() { return Err(format!("not as in the record: {}", wrong.join(", "))); }
    Ok(format!("{prices} prices and the hands of {works} works are the same on the board and in the record"))
}
