//! Rooms for the hands of a works that lies far from any.
//!
//! Whether houses by its gate come cheaper than wages for which people walk further is weighed by
//! `towns`, which knows where rooms stand empty and what a house costs (`towns::cottages`). Here it is
//! only seen that nobody comes, although it is wanted.

use crate::memory::*;
use base::*;
use board::{Call, Look, Tray, WorksState};

/// Markets in a row at which a post was offered to nobody. After that it is no bad week.
const IN_VAIN: u16 = 3;
/// Fewer than these find a bed in the village.
const SOME_HANDS: f64 = 4.0;

/// Once a quarter.
pub fn asks(id: WorksId, w: &Workplace, look: &Look, tray: &mut Tray) {
    if w.site.is_none() || !matches!(w.state, WorksState::Running | WorksState::Slack) || !look.turn(w.key, 91, "rooms for its hands") { return; }
    let day = cost::day_hours(look, w.town).max(1.0);
    let lacks = w.posts.iter().filter(|p| p.vain >= IN_VAIN).map(|p| (p.want - p.have).max(0.0)).sum::<f64>() / day;
    if lacks < SOME_HANDS { return; }
    // Within the town there are rooms, or somebody builds them for whoever pays the rent.
    if !look.board.towns.get(w.town).is_some_and(|t| t.is_out(w.at)) { return; }
    tray.call(Call::NeedsRooms { works: id, firm: w.firm, town: w.town, lacks: lacks as f32, all: (w.hours() / day + lacks) as f32 });
}
