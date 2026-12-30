//! What's new: a few short items for each version. "Anytime a changelog is funny, it makes
//! it into the release notes" (Stella, 15 Dec 2026).

use super::{State, place};
use crate::act::Act;
use crate::parts::*;
use ui::{Place, TextLook};

/// The version each item came with, and the key of its words. The newest stand first, and a
/// new one is put at the top.
pub(crate) const ITEMS: [(&str, &str); 108] = [
    ("0.18.16", "new.broken_up"),
    ("0.18.15", "new.heaps"),
    ("0.18.14", "new.goes_on"),
    ("0.18.13", "new.old_ages"),
    ("0.18.12", "new.old_countries"),
    ("0.18.11", "new.fewer_stutters"),
    ("0.18.10", "new.idle_hands"),
    ("0.18.9", "new.money_moves"),
    ("0.18.8", "new.forty_streets"),
    ("0.18.7", "new.one_purse"),
    ("0.18.6", "new.parish_lane"),
    ("0.18.5", "new.half_built"),
    ("0.18.4", "new.side_by_side"),
    ("0.18.3", "new.canal_wonder"),
    ("0.18.2", "new.idle_works"),
    ("0.18.1", "new.menders_count"),
    ("0.18", "new.beds"),
    ("0.18", "new.jam"),
    ("0.18", "new.soil"),
    ("0.18", "new.one_coat"),
    ("0.18", "new.oxen_sum"),
    ("0.18", "new.canal"),
    ("0.18", "new.babies"),
    ("0.18", "new.steam"),
    ("0.18", "new.no_silver"),
    ("0.18", "new.goat_suits"),
    ("0.18", "new.force_law"),
    ("0.18", "new.half"),
    ("0.17.1", "new.rye"),
    ("0.17.1", "new.cabbage_pound"),
    ("0.17.1", "new.coal_trains"),
    ("0.17.1", "new.students_eat"),
    ("0.17", "new.profit"),
    ("0.17", "new.hold_ctrl"),
    ("0.17", "new.supply_met"),
    ("0.17", "new.mad_line"),
    ("0.17", "new.short_cards"),
    ("0.16.2", "new.kingdom"),
    ("0.16.2", "new.handcart"),
    ("0.16.2", "new.oxen_drill"),
    ("0.16.1", "new.figures"),
    ("0.16.1", "new.grey"),
    ("0.16", "new.matter"),
    ("0.16", "new.menders"),
    ("0.16", "new.banks_lend"),
    ("0.16", "new.all_the_land"),
    ("0.16", "new.still_16"),
    ("0.15", "new.enough"),
    ("0.15", "new.settlers"),
    ("0.15", "new.quill"),
    ("0.15", "new.horses_1990"),
    ("0.15", "new.diesel_dam"),
    ("0.15", "new.maize"),
    ("0.15", "new.thirty_metres"),
    ("0.14", "new.masters"),
    ("0.14", "new.stayed_in_town"),
    ("0.14", "new.heard_of_it"),
    ("0.14", "new.own_flour"),
    ("0.14", "new.ice"),
    ("0.14", "new.clerk"),
    ("0.14", "new.wet"),
    ("0.14", "new.cabbage"),
    ("0.14", "new.june"),
    ("0.14", "new.known_for"),
    ("0.14", "new.asks_nothing"),
    ("0.14", "new.round"),
    ("0.13", "new.eats"),
    ("0.13", "new.remembers"),
    ("0.13", "new.follies"),
    ("0.13", "new.law"),
    ("0.13", "new.told"),
    ("0.13", "new.door"),
    ("0.13", "new.nineteen_hundred"),
    ("0.13", "new.milk"),
    ("0.13", "new.seven_pounds"),
    ("0.13", "new.steer"),
    ("0.13", "new.no_pop"),
    ("0.13", "new.mac"),
    ("0.13", "new.every_need"),
    ("0.13", "new.sources"),
    ("0.13", "new.still_13"),
    ("0.12", "new.grows"),
    ("0.12", "new.founding"),
    ("0.12", "new.hall"),
    ("0.12", "new.any_year"),
    ("0.12", "new.inn"),
    ("0.12", "new.school"),
    ("0.12", "new.quicker"),
    ("0.12", "new.past"),
    ("0.12", "new.film"),
    ("0.12", "new.trust"),
    ("0.12", "new.first_cart"),
    ("0.12", "new.wage"),
    ("0.12", "new.still_12"),
    ("0.11", "new.first"),
    ("0.11", "new.ground"),
    ("0.11", "new.first_day"),
    ("0.11", "new.ferry"),
    ("0.11", "new.still"),
    ("0.11", "new.names"),
    ("0.11", "new.ready"),
    ("0.11", "new.night"),
    ("0.11", "new.planet"),
    ("0.11", "new.everything_costs"),
    ("0.11", "new.locks"),
    ("0.11", "new.why"),
    ("0.11", "new.two_histories"),
    ("0.11", "new.no_squares"),
];

pub(crate) fn places(st: &State) -> Vec<Place<Act>> {
    let mut out = Vec::new();
    let mut version = "";
    for (v, key) in ITEMS {
        if v != version {
            version = v;
            out.push(term(v, TextLook::Heading, tip("new.version")));
        }
        out.push(body(st.w(key)));
    }
    let page = column(10.0, vec![row(8.0, vec![button(st.w("back"), Act::Close), fill(title(st.w("start.whats_new")))]), fill(scroll("whats_new", column(8.0, out)))]);
    vec![place(st.middle(520.0 * st.settings.text.clamp(1.0, 2.0).sqrt(), 460.0), panel(page))]
}
