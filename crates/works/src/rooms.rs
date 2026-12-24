//! Rooms for the hands of a works that lies far from any.
//!
//! Whether houses by its gate come cheaper than wages for which people walk further is weighed by
//! `towns`, which knows where rooms stand empty and what a house costs (`towns::cottages`). Here it is
//! only seen that posts stay empty although there is work for them.

use crate::memory::*;
use base::*;
use board::{Call, Look, Tray, WorksState};

/// Of its posts, those that have to stand empty before somebody thinks of building for them. Fewer are the
/// usual coming and going.
const EMPTY_POSTS: f64 = 0.25;
/// Fewer hands than these find a bed in the village.
const SOME_HANDS: f64 = 4.0;
/// Days after it opened in which posts are being filled.
const QUARTER: i32 = 91;

/// Once a quarter.
pub fn asks(id: WorksId, w: &Workplace, look: &Look, tray: &mut Tray) {
    let runs = matches!(w.state, WorksState::Running | WorksState::Slack) && look.day - w.founded > QUARTER;
    if w.site.is_none() || !runs || !look.turn(w.key, QUARTER, "rooms for its hands") { return; }
    let day = cost::day_hours(look, w.town).max(1.0);
    let lacks = w.posts.iter().map(|p| (p.want - p.have).max(0.0)).sum::<f64>() / day;
    let all = w.hours() / day + lacks;
    if lacks < SOME_HANDS || lacks < EMPTY_POSTS * all { return; }
    // Within the town there are rooms, or somebody builds them for whoever pays the rent.
    if !look.board.towns.get(w.town).is_some_and(|t| t.is_out(w.at)) { return; }
    tray.call(Call::NeedsRooms { works: id, firm: w.firm, town: w.town, lacks: lacks as f32, all: all as f32 });
}
