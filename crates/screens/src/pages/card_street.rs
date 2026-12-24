//! The card of a street: who rents there, its houses and whose they are, and which works stand along it.
//! Who the tenants are the town knows from the leases (`towns`, card).

use super::Ctx;
use super::cards::{head, section, thing_link};
use crate::naming::{party, thing_of_party};
use crate::parts::*;
use base::*;
use board::{Thing, WorksState};
use land::{Houses, Street};
use ui::{El, TextLook};

use crate::act::Act;

/// The year in which a street came to be. In an old country the streets were entered on the evening
/// before the first day, and their houses say how old they are.
pub(crate) fn since(s: &Street) -> i32 { s.houses.iter().map(|h| h.built).chain(s.fallen.iter().map(|f| f.built)).chain([s.laid.year()]).min().unwrap_or(s.laid.year()) }

/// Rooms in one house of a row, by its storeys beside the usual.
fn rooms_in(c: &Ctx, h: &Houses) -> f64 {
    let Some(b) = c.facts().builds.get(h.build) else { return 0.0 };
    b.rooms * f64::from(h.storeys.max(1)) / ((f64::from(b.storeys[0].max(1)) + f64::from(b.storeys[1].max(1))) / 2.0)
}

pub(crate) fn card(c: &Ctx, id: StreetId, out: &mut Vec<El<Act>>) {
    let Some(s) = c.sight.land.streets.get(id) else { return };
    let b = c.board();
    out.push(head(c, Thing::Street(id), vec![thing_link(c, Thing::Town(s.town))]));
    out.extend(section(c, Thing::Street(id), "towns.card.who"));

    // What one sees standing there: each row of houses with its year and its height, and whose it is.
    out.push(term(c.w("street.standing"), TextLook::Heading, tip("street.standing")));
    let mut houses: Vec<&Houses> = s.houses.iter().filter(|h| h.count > 0).collect();
    houses.sort_by_key(|h| (h.build, h.storeys, h.built));
    // Those of one kind and height together, from the oldest to the newest.
    let mut rows: Vec<&[&Houses]> = houses.chunk_by(|a, b| a.build == b.build && a.storeys == b.storeys).collect();
    let many = |row: &[&Houses]| row.iter().map(|h| h.count).sum::<u32>();
    rows.sort_by_key(|r| std::cmp::Reverse(many(r)));
    out.extend(rows.iter().take(8).map(|r| {
        let (first, last) = (r[0], r[r.len() - 1]);
        let build = &c.facts().builds[first.build];
        let empty: u32 = r.iter().map(|h| h.empty).sum();
        let mut about = tip(format!("build.{}", build.name)).part("street.storeys", f64::from(first.storeys), Unit::Count).part("street.empty", f64::from(empty), Unit::Count);
        // Every one of them with its year, for whoever wants to know.
        if r.len() <= 12 && r.len() > 1 { for h in *r { about = about.part(Word::from(h.built.to_string()), f64::from(h.count), Unit::Count); } }
        let number = Arg::Number(f64::from(many(r)), Unit::Count);
        let said = if first.built == last.built { Said::new("street.houses").with(number).with(Arg::Year(first.built)) } else { Said::new("street.houses.of_years").with(number).with(Arg::Year(first.built)).with(Arg::Year(last.built)) };
        pair(term(c.arg(Arg::Build(first.build)), TextLook::Body, about), small(c.say(&said)))
    }));
    let mut owners: Vec<(Party, f64)> = Vec::new();
    for h in &houses {
        let n = rooms_in(c, h) * f64::from(h.count);
        match owners.iter_mut().find(|o| o.0 == h.owner) { Some(o) => o.1 += n, None => owners.push((h.owner, n)) }
    }
    owners.sort_by(|a, b| b.1.total_cmp(&a.1));
    if !owners.is_empty() {
        let whole: f64 = owners.iter().map(|o| o.1).sum::<f64>().max(1e-9);
        out.push(term(c.w("street.owners"), TextLook::Heading, tip("street.owners")));
        out.extend(owners.iter().take(5).map(|(o, n)| pair(thing_of_party(*o).map_or_else(|| small(c.say(&party(*o))), |t| thing_link(c, t)), small(c.num(n / whole, Unit::Share)))));
    }

    // The works whose gate opens on it.
    const BESIDE_M: f64 = 60.0;
    let along: Vec<(WorksId, f32)> = b
        .works
        .iter()
        .filter(|(_, w)| w.town == s.town && !matches!(w.state, WorksState::Gone | WorksState::Rising))
        .filter(|(_, w)| w.site.and_then(|x| c.sight.land.sites.get(x)).is_some_and(|x| s.line.nearest(x.gate).is_some_and(|n| n.2 <= BESIDE_M)))
        .map(|(id, w)| (id, w.hands))
        .collect();
    if !along.is_empty() {
        out.push(term(c.w("street.works"), TextLook::Heading, tip("street.works")));
        out.extend(along.iter().take(6).map(|(w, hands)| pair(thing_link(c, Thing::Works(*w)), small(c.say(&Said::new("street.hands").with(Arg::Number(f64::from(*hands).round(), Unit::Count)))))));
    }
}
