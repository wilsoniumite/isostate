//! Whose a small shop is, or the yard of a town's menders: of those who live there by the trade, those who are of an age to have
//! something of their own. Asked by `works` for the shops of the first day, and by `building` for the menders' yards.

use base::*;
use board::{Look, LivesOn};

/// Ages at which people have a shop of their own: from when a journeyman has saved enough until his strength goes. How likely one of so many years is a
/// master beside another at the best age for it.
fn of_an_age(years: f64) -> f64 { maths::ease(22.0, 35.0, years) * (1.0 - maths::ease(58.0, 72.0, years)) }

/// Which groups of a town would have so many shops of a kind, and how many parts in a thousand each. `crafts` are the trades that do the work, each with
/// its part in it. `luck` belongs to whoever asks.
pub fn could_be(look: &Look, town: TownId, crafts: &[(TradeId, f64)], shops: u32, luck: Chance) -> Vec<(GroupId, u32)> {
    let year = look.day.year() as f64;
    let here = || look.board.groups_alive().filter(|(_, g)| g.town == town && g.gone.is_none() && g.women + g.men > 0);
    let many = |g: &board::GroupLine| (g.women + g.men) as f64 * of_an_age(year - g.born as f64 - 5.0);
    let by_trade = |g: &board::GroupLine| g.trade.and_then(|t| crafts.iter().find(|c| c.0 == t)).map_or(0.0, |c| c.1);
    let mut some: Vec<(GroupId, f64)> = here().map(|(id, g)| (id, many(g) * by_trade(g))).filter(|g| g.1 > 0.0).collect();
    // He mends clocks, and the town has one of him: he is counted with those who live as he does.
    if some.is_empty() { some = here().filter(|(_, g)| g.lives_on == LivesOn::Shopwork).map(|(id, g)| (id, many(g))).filter(|g| g.1 > 0.0).collect(); }
    if some.is_empty() { some = here().filter(|(_, g)| matches!(g.lives_on, LivesOn::Land | LivesOn::Business)).map(|(id, g)| (id, many(g))).filter(|g| g.1 > 0.0).collect(); }
    // Of one shop there is one master, and of ten there are ten, each with luck of his own.
    let mut parts: Vec<(GroupId, u32)> = Vec::new();
    let weights: Vec<f64> = some.iter().map(|s| s.1).collect();
    let draws = shops.clamp(1, 1000);
    for n in 0..draws {
        let Some(k) = luck.nth(n as i64).pick(&weights) else { break };
        let more = 1000 / draws + u32::from(n < 1000 % draws);
        match parts.iter_mut().find(|p| p.0 == some[k].0) { Some(p) => p.1 += more, None => parts.push((some[k].0, more)) }
    }
    parts
}
