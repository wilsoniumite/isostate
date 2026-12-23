//! The card of a thing, put together from what every part has to say of it.

use crate::World;
use crate::parts::{BANKS, BUILDING, FIELDS, KNOWING, PEOPLE, STATE, TOWNS, TRADE, WORKS};
use board::{Block, Card, Thing};
use land::SiteUse;

/// Whose thing it is. That part speaks first.
fn owner(w: &World, of: Thing) -> usize {
    match of {
        Thing::Town(_) | Thing::Village(_) | Thing::Street(_) => TOWNS,
        Thing::Tract(_) | Thing::Plant(_) | Thing::Animal(_) => FIELDS,
        Thing::Site(id) => match w.land.sites.get(id).map(|s| s.what) {
            // Who keeps a public house open has more to say of it than who built it.
            Some(SiteUse::Public(_) | SiteUse::Park) => STATE,
            Some(SiteUse::Works | SiteUse::Mine | SiteUse::Pit | SiteUse::Tip) => WORKS,
            Some(SiteUse::Farm) => FIELDS,
            Some(SiteUse::Station | SiteUse::Harbour | SiteUse::Reservoir | SiteUse::Way(_)) | None => BUILDING,
        },
        Thing::Link(_) | Thing::Project(_) => BUILDING,
        Thing::Works(_) | Thing::Firm(_) | Thing::Recipe(_) => WORKS,
        Thing::Group(_) | Thing::Trade(_) | Thing::Want(_) => PEOPLE,
        Thing::Good(_) | Thing::WayKind(_) => TRADE,
        Thing::Bank(_) => BANKS,
        Thing::Law(_) | Thing::Region => STATE,
        Thing::Bed(_) | Thing::Idea(_) | Thing::Reach(_) | Thing::Lake(_) => KNOWING,
    }
}

pub(crate) fn card(w: &World, of: Thing) -> Option<Card> {
    let look = look!(w);
    let cards = w.parts.cards(&look, of, owner(w, of));
    if cards.is_empty() {
        return None;
    }
    let mut blocks = Vec::new();
    let mut story = false;
    for block in cards.into_iter().flat_map(|c| c.blocks) {
        // A thing has one story, and it stands at the end.
        if matches!(block, Block::Story) { story = true } else { blocks.push(block) }
    }
    if story {
        blocks.push(Block::Story);
    }
    Some(Card { of, blocks })
}
