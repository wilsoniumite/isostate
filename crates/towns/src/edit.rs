//! What a player can do to towns by hand: found one, name one, end one, clear a street.
//! After that it is subject to the same rules as any other. A town set down where nobody
//! comes will not last.

use crate::Towns;
use crate::ground;
use crate::markets;
use crate::memory::NO_ANSWER;
use crate::place::Cause;
use crate::villages::{SHUT_M, Site};
use crate::today::Today;
use base::*;
use board::{EditWhat, Happening, Look, Thing, Tray, What};
use land::{GroundAct, Wet};

fn by_hand(look: &Look, of: Vec<Thing>, at: Option<Spot>, said: Said) -> Happening {
    Happening { day: look.day, what: What::ByHand, of, at, said, because: None, weight: 0.5 }
}

pub(crate) fn edit(me: &mut Towns, look: &Look, edit: &EditWhat, tray: &mut Tray) -> bool {
    match edit {
        EditWhat::FoundTown { at, .. } => {
            let dry = look.land.under(*at).filter(|u| u.wet == Wet::Dry);
            let taken = me.towns.iter().any(|(_, t)| t.stands() && t.at.far(*at) < 1000.0);
            if dry.is_none() || taken {
                tray.tell(by_hand(look, Vec::new(), Some(*at), Said::new("towns.by_hand.no_room")));
                return true;
            }
            // Where the player ended one, the player may begin one.
            me.shut.retain(|s| s.far(*at) > SHUT_M);
            let today = Today::of(me, look);
            // A market is given to a village: the one that was meant, or one that begins here
            // where there is none for a mile.
            const MEANT_M: f64 = 1500.0;
            let Some(village) = me.village_near(*at, MEANT_M).or_else(|| me.begin_village(look, *at)) else { return true };
            let tract = me.villages[village].tract;
            // The land comes to it that has it nearer, and at least the ground it stands on.
            // Out of reach of any other it begins as a post, like anybody's.
            let draws = ground::draws(me, look, &today, tract);
            let what = markets::least(draws.next_km, look.givens);
            let mut comes = me.with_their_fields(look, draws.comes);
            if comes.is_empty() { comes.push(tract); }
            let id = me.raise(look, &today, Site { village, what, cause: Cause::ByHand, comes }, tray);
            tray.tell(by_hand(look, vec![Thing::Town(id)], Some(*at), Said::new("towns.by_hand.founded").with(Arg::Town(id))));
            true
        }
        EditWhat::Rename { thing: Thing::Town(id), name } => {
            if me.towns.get(*id).is_none() { return false; }
            let village = me.towns[*id].village;
            if name.trim().is_empty() || me.villages.iter().any(|(v, x)| v != village && x.name == name.trim()) {
                tray.tell(by_hand(look, vec![Thing::Town(*id)], None, Said::new("towns.by_hand.name_taken").with(Arg::Name(name.clone()))));
            } else {
                // It keeps the name when its market has gone.
                me.towns[*id].name = name.trim().to_string();
                me.villages[village].name = name.trim().to_string();
            }
            true
        }
        EditWhat::Rename { thing: Thing::Village(id), name } => {
            let Some(v) = me.villages.get(*id) else { return false };
            if let Some(t) = v.market { return crate::edit::edit(me, look, &EditWhat::Rename { thing: Thing::Town(t), name: name.clone() }, tray); }
            let new = name.trim().to_string();
            if new.is_empty() || me.villages.iter().any(|(v, x)| v != *id && x.name == new) {
                tray.tell(by_hand(look, vec![Thing::Village(*id)], None, Said::new("towns.by_hand.name_taken").with(Arg::Name(name.clone()))));
            } else {
                me.villages[*id].name = new;
            }
            true
        }
        EditWhat::Close { thing: Thing::Town(id) } => {
            let Some(at) = me.towns.get(*id).filter(|t| t.stands()).map(|t| t.at) else { return false };
            me.end(look, *id, Said::new("towns.gone.by_hand"), tray);
            me.shut.push(at);
            true
        }
        EditWhat::Close { thing: Thing::Street(id) } => {
            let Some(s) = look.land.streets.get(*id).filter(|s| s.gone.is_none()) else { return false };
            let middle = s.line.at(s.line.length_m() / 2.0).map(|m| m.0);
            tray.ground(Party::Hand, NO_ANSWER, GroundAct::EndStreet { street: *id });
            // The families look for rooms elsewhere: their leases end with the houses.
            if let Some(town) = me.streets.get(*id).and_then(|a| a.as_ref()).map(|a| a.town) {
                for l in me.towns[town].lets.iter().filter(|l| l.street == *id) {
                    let deal = look.books.deal(l.deal);
                    if deal.ended.is_none() { tray.book(deal.to, NO_ANSWER, books::BookAct::End { deal: l.deal }); }
                }
            }
            tray.tell(by_hand(look, vec![Thing::Street(*id)], middle, Said::new("towns.by_hand.street_cleared")));
            true
        }
        _ => false,
    }
}
