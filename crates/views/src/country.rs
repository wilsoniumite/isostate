//! The land by kinds: what it is used for, where it sells, who owns it. And the land
//! itself, pale or as a relief, for whoever wants nothing but water and ways under a view.

use crate::colour::{self, BARE, tint};
use crate::ground::{SOFT_TRACTS_M, markets as market_of, of_now, tracts_then};
use crate::lay::Laid;
use crate::outlines::{self, NO_AREA};
use crate::places::town_at;
use crate::{Asked, key};
use base::*;
use board::LivesOn;
use land::{Holding, Tract, Use};
use record::{owner_of as holder_of, use_of};
use scene::{Colour, Layer};

// ---------------------------------------------------------------- land use

/// Five kinds and no more, in the order of von Thünen's picture read from the town outward.
pub(crate) const KINDS_OF_USE: [&str; 5] = ["view.use.town", "view.use.crops", "view.use.wood", "view.use.pasture", "view.use.wild"];

pub(crate) fn kind_of_use(what: Use) -> Option<usize> {
    Some(match what {
        Use::Town | Use::Site | Use::Way => 0,
        Use::Plough | Use::Orchard => 1,
        Use::Wood | Use::Planted => 2,
        Use::Meadow | Use::Pasture | Use::Common => 3,
        Use::Wild | Use::Idle => 4,
        Use::Water => return None,
    })
}
/// Which tint each of them has: brick-rose for towns, straw for corn, umber for wood, and a
/// pale grey-green of its own for grass. Wild land has none: the ground is left as it is.
const USE_TINTS: [Option<fn(f32) -> Colour>; 5] = [Some(|solid| tint(1, solid)), Some(|solid| tint(0, solid)), Some(|solid| tint(4, solid)), Some(colour::grassland), None];

/// Shares of a tract by kind of use, water left out.
pub(crate) fn uses(tract: &Tract) -> [f32; 5] {
    let mut m2 = [0i64; 5];
    for h in &tract.held {
        if let Some(k) = kind_of_use(h.what) { m2[k] += h.m2; }
    }
    let all = m2.iter().sum::<i64>().max(1) as f32;
    m2.map(|v| v as f32 / all)
}

/// The use that takes most of a tract, more solid the more of it. Tints are never mixed:
/// half corn and half wood is no third thing.
pub(crate) fn land_use(asked: &Asked) -> Laid {
    let land = &asked.sight.land;
    let mut there = [false; 5];
    let mut by_tract: Vec<Colour> = vec![BARE; land.tracts.len()];
    // Of an earlier year the record says which use had most of a tract, and not how much.
    let then = if of_now(asked) { Vec::new() } else { tracts_then(asked, "land_use") };
    for (id, t) in land.in_use() {
        if t.is_water() { continue; }
        let had = then.get(id.index()).map(|v| use_of(*v).filter(|_| !v.is_nan()).and_then(kind_of_use).map(|k| (k, 0.7)));
        let Some((k, share)) = had.unwrap_or_else(|| most(&uses(t))) else { continue };
        there[k] = true;
        if let Some(tint) = USE_TINTS[k] { by_tract[id.index()] = tint(0.45 + 0.45 * share); }
    }
    let mut laid = Laid::new(asked, vec![Layer::Ground { by_tract, soft_m: SOFT_TRACTS_M * 0.5 }]);
    laid.key.unit = Unit::Share;
    laid.key.kinds = KINDS_OF_USE
        .iter()
        .zip(USE_TINTS)
        .zip(there)
        .filter(|(_, there)| *there)
        .map(|((name, n), _)| (Said::new(*name), n.map_or([1.0, 1.0, 1.0, 0.0], |tint| tint(1.0))))
        .collect();
    laid
}

fn most(shares: &[f32; 5]) -> Option<(usize, f32)> {
    shares.iter().copied().enumerate().max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0))).filter(|m| m.1 > 0.0)
}

pub(crate) fn says_use(asked: &Asked, at: Spot) -> Option<Said> {
    let shares = uses(&asked.sight.land.tracts[asked.sight.land.tract_at(at)?]);
    let (k, share) = most(&shares)?;
    Some(Said::new("view.says.use").with(Arg::Phrase(Word::new(KINDS_OF_USE[k]))).with(Arg::Number(share as f64, Unit::Share)))
}

// ---------------------------------------------------------------- where it sells

/// A tint and a border for the land that sells in each town.
pub(crate) fn markets(asked: &Asked) -> Laid {
    let land = &asked.sight.land;
    let area: Vec<u32> = market_of(asked)
        .iter()
        .enumerate()
        .map(|(i, m)| m.filter(|_| !land.tracts[TractId::new(i)].is_water()).map_or(NO_AREA, |t| t.0))
        .collect();
    if area.iter().all(|a| *a == NO_AREA) { return Laid::nothing(asked); }
    let tints = outlines::tints(land, &area);
    let soft = |a: u32, solid: f32| tints.get(&a).map_or(BARE, |n| tint(*n, solid));
    let chosen = asked.chosen.town.map(|t| t.0);
    // With a town chosen its own area stands out and the others step back.
    let solid = |a: u32| if chosen.is_none_or(|c| c == a) { 0.6 } else { 0.22 };
    let rings = outlines::rings(land, &area, &|a| if chosen == Some(a) { colour::charcoal(0.95) } else { colour::charcoal(0.55) });
    let ground = Layer::Ground { by_tract: area.iter().map(|a| if *a == NO_AREA { BARE } else { soft(*a, solid(*a)) }).collect(), soft_m: 0.0 };
    let mut laid = Laid::new(asked, vec![ground, Layer::Borders { rings }]);
    // Tints only part neighbours here and stand for nothing, so the key does not list them.
    laid.key.unit = Unit::SquareKm;
    laid.towns = asked.sight.board.towns_alive().map(|(t, l)| (t, l.area_km2)).filter(|t| t.1 > 0.0).collect();
    laid
}

pub(crate) fn says_market(asked: &Asked, at: Spot) -> Option<Said> {
    let tract = asked.sight.land.tract_at(at)?;
    let town = asked.sight.board.tracts.get(tract)?.market?;
    let km = asked.sight.board.towns.get(town)?.middle.far(at) / 1000.0;
    Some(Said::new("view.says.market").with(Arg::Town(town)).with(Arg::Number(km, Unit::Kilometres)))
}

// ---------------------------------------------------------------- whose it is

const KINDS_OF_OWNER: [&str; 6] = ["view.owner.farmers", "view.owner.landlords", "view.owner.firms", "view.owner.public", "view.owner.common", "view.owner.others"];

/// Which kind of owner a piece has. Land that nobody holds has none.
fn kind_of_owner(asked: &Asked, h: &Holding) -> Option<usize> {
    if h.what == Use::Water { return None; }
    if h.what == Use::Common { return Some(4); }
    Some(match h.holder {
        Party::Nobody => return None,
        Party::Group(g) => match asked.sight.board.groups.get(g).map(|g| g.lives_on) {
            Some(LivesOn::Land) => 0,
            Some(LivesOn::Property | LivesOn::Savings) => 1,
            _ => 5,
        },
        Party::Farms(_) => 0,
        Party::Works(_) | Party::Firm(_) | Party::Merchant(_) | Party::Bank(_) | Party::Project(_) => 2,
        Party::Council(_) | Party::State => 3,
        Party::Hand => 5,
    })
}

/// The kind that holds most of a tract, and its share of all that is held there.
fn owner_of(asked: &Asked, tract: &Tract) -> Option<(usize, f32)> {
    // Who has a mole in a bay does not hold the bay.
    if tract.is_water() { return None; }
    let mut m2 = [0i64; 6];
    for h in &tract.held {
        if let Some(k) = kind_of_owner(asked, h) { m2[k] += h.m2; }
    }
    let all: i64 = m2.iter().sum();
    // Where most of it is nobody's the tract is still wild.
    if all * 2 < tract.area_m2 - tract.m2_of(Use::Water) { return None; }
    m2.iter().enumerate().max_by_key(|(k, v)| (**v, 6 - *k)).filter(|(_, v)| **v > 0).map(|(k, v)| (k, *v as f32 / all as f32))
}

pub(crate) fn owners(asked: &Asked) -> Laid {
    let land = &asked.sight.land;
    let mut area = vec![NO_AREA; land.tracts.len()];
    let mut m2 = [0.0f64; 6];
    let then = if of_now(asked) { Vec::new() } else { tracts_then(asked, "owner") };
    for (id, t) in land.in_use() {
        let held = |v: &f32| (!v.is_nan()).then(|| Holding { what: Use::Wild, m2: t.area_m2, holder: holder_of(*v), since: asked.day });
        let had = then.get(id.index()).map(|v| held(v).and_then(|h| kind_of_owner(asked, &h)).map(|k| (k, 1.0)));
        if let Some((k, _)) = had.unwrap_or_else(|| owner_of(asked, t)) {
            area[id.index()] = k as u32;
            m2[k] += t.area_m2 as f64;
        }
    }
    if m2.iter().all(|v| *v == 0.0) { return Laid::nothing(asked); }
    let of = |a: u32, solid: f32| if a == NO_AREA { BARE } else { tint(a as usize, solid) };
    let rings = outlines::rings(land, &area, &|a| {
        // The border has the ink of its kind, darkened, so it still tells when the tint has
        // given way to a colour of another view.
        let c = tint(a as usize, 1.0);
        [c[0] * 0.55, c[1] * 0.55, c[2] * 0.55, 0.85]
    });
    let ground = Layer::Ground { by_tract: area.iter().map(|a| of(*a, 0.66)).collect(), soft_m: 0.0 };
    let mut laid = Laid { layers: vec![ground, Layer::Borders { rings }], key: key::bare(asked), towns: Vec::new() };
    laid.key.unit = Unit::Share;
    laid.key.kinds = (0..6).filter(|k| m2[*k] > 0.0).map(|k| (Said::new(KINDS_OF_OWNER[k]), tint(k, 1.0))).collect();
    laid
}

pub(crate) fn says_owner(asked: &Asked, at: Spot) -> Option<Said> {
    let (k, share) = owner_of(asked, &asked.sight.land.tracts[asked.sight.land.tract_at(at)?])?;
    let town = town_at(asked, at);
    let said = Said::new(if town.is_some() { "view.says.owner_near" } else { "view.says.owner" })
        .with(Arg::Phrase(Word::new(KINDS_OF_OWNER[k])))
        .with(Arg::Number(share as f64, Unit::Share));
    Some(match town {
        Some(t) => said.with(Arg::Town(t)),
        None => said,
    })
}

// ---------------------------------------------------------------- the land itself

pub(crate) fn pale(asked: &Asked) -> Laid { Laid::new(asked, vec![Layer::Pale { much: 0.7, relief: false }]) }
pub(crate) fn relief(asked: &Asked) -> Laid { Laid::new(asked, vec![Layer::Pale { much: 1.0, relief: true }]) }
