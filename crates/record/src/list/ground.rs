//! Tracts, and the ground under towns: what the land is used for, what it yields, what it
//! is worth and whose it is.

use super::*;
use crate::{Grain::*, Over::*, Scale, Sum::*, number_of};
use board::TractLine;
use land::{Tract, Use};

/// Shares of a tract are kept to two fifths of a hundredth part.
const SHARE: crate::Grain = Steps(0.004);

pub(super) const LIST: &[Measure] = &[
    // What most of it is used for, as a number: read it back with `use_of`.
    Measure::new("land_use", Unit::Count, Tracts, Scale::Even, Last, Last, |s, put| {
        tracts(s, |id, t| {
            // The holdings of one use may have many holders.
            let mut much = [0i64; 13];
            for h in &t.held { much[h.what as usize] += h.m2; }
            let most = (0..much.len()).max_by_key(|u| (much[*u], std::cmp::Reverse(*u))).unwrap_or(0);
            put(At::Tract(id), most as f32);
        });
    })
    .grain(Whole),
    Measure::new("fields", Unit::Share, Tracts, Scale::Even, Mean, WeighedBy("area"), |s, put| shares(s, put, &[Use::Plough, Use::Orchard])).grain(SHARE).nought(),
    Measure::new("grass", Unit::Share, Tracts, Scale::Even, Mean, WeighedBy("area"), |s, put| shares(s, put, &[Use::Meadow, Use::Pasture, Use::Common])).grain(SHARE).nought(),
    Measure::new("woods", Unit::Share, Tracts, Scale::Even, Mean, WeighedBy("area"), |s, put| shares(s, put, &[Use::Wood, Use::Planted])).grain(SHARE).nought(),
    Measure::new("built", Unit::Share, Tracts, Scale::Even, Mean, WeighedBy("area"), |s, put| shares(s, put, &[Use::Town, Use::Site, Use::Way])).grain(SHARE).nought(),
    Measure::new("wild_land", Unit::Share, Tracts, Scale::Even, Mean, WeighedBy("area"), |s, put| shares(s, put, &[Use::Wild, Use::Idle])).grain(SHARE).nought(),
    // Dry land and rivers in it. Added up over a town, its market area.
    Measure::new("area", Unit::SquareKm, Tracts, Scale::Even, Last, Add, |s, put| tracts(s, |id, t| put(At::Tract(id), (t.area_m2 as f64 / 1.0e6) as f32))),
    // Pounds a hectare a year.
    Measure::passes("rent", Unit::PoundsAHectare, Tracts, Scale::Ratio, Mean, WeighedBy("area"), |s, put| farmed(s, put, |l| Some(l.rent))),
    Measure::new("soil", Unit::Share, Tracts, Scale::Even, Mean, WeighedBy("area"), |s, put| farmed(s, put, |l| (l.soil > 0.0).then_some(l.soil))).grain(SHARE),
    // Beside a usual year, which is 1. Some garden in a good year bears five times as much.
    Measure::new("harvest", Unit::Ratio, Tracts, Scale::Sides, Mean, WeighedBy("field_land"), |s, put| {
        farmed(s, put, |l| (!l.crops.is_empty()).then_some(l.harvest));
    })
    .grain(Steps(0.02)),
    // Hectares that bear a crop: what a harvest is weighed by.
    Measure::new("field_land", Unit::Hectares, Tracts, Scale::Ratio, Mean, Add, |s, put| {
        farmed(s, put, |l| {
            let tilled: f32 = l.crops.iter().map(|c| c.1).sum();
            (tilled > 0.0).then_some(tilled)
        });
    })
    .nought(),
    // Hectares in one field: how far a team or a machine goes before it has to turn.
    Measure::new("field_size", Unit::Hectares, Tracts, Scale::Ratio, Mean, WeighedBy("field_land"), |s, put| farmed(s, put, |l| (!l.crops.is_empty() && l.field_ha > 0.0).then_some(l.field_ha))),
    // The part of the fields and grass that families hold and work for themselves.
    Measure::new("own_ground", Unit::Share, Tracts, Scale::Even, Mean, WeighedBy("area"), |s, put| farmed(s, put, |l| (l.own > 0.0).then_some(l.own))).grain(SHARE),
    Measure::new("timber", Unit::CubicMetres, Tracts, Scale::Ratio, Last, Add, |s, put| farmed(s, put, |l| (l.timber_m3 > 0.0).then_some(l.timber_m3))).nought(),
    Measure::new("herds", Unit::Count, Tracts, Scale::Ratio, Mean, Add, |s, put| {
        farmed(s, put, |l| {
            let heads: f32 = l.herds.iter().map(|h| h.1).sum();
            (heads > 0.0).then_some(heads)
        });
    })
    .nought(),
    // People at work on the land.
    Measure::new("field_hands", Unit::Count, Tracts, Scale::Ratio, Mean, Add, |s, put| farmed(s, put, |l| (l.hands > 0.0).then_some(l.hands))).nought(),
    Measure::new("hands_km2", Unit::PerSquareKm, Tracts, Scale::Ratio, Mean, Mean, |s, put| {
        tracts(s, |id, t| {
            if let Some(n) = worked(s.board.tracts.get(id).map(|l| l.hands), Some((t.area_m2 as f64 / 1.0e6) as f32)) { put(At::Tract(id), n); }
        });
    })
    .two("field_hands", "area", worked),
    // People who live outside the towns.
    Measure::new("country_people", Unit::Count, Tracts, Scale::Ratio, Mean, Add, country_people).nought(),
    // For each km².
    Measure::new("people_km2", Unit::PerSquareKm, Tracts, Scale::Ratio, Mean, Mean, |s, put| {
        country_people(s, &mut |at, v| {
            let At::Tract(id) = at else { return };
            if let Some(n) = lived_on(Some(v), Some((s.land.tracts[id].area_m2 as f64 / 1.0e6) as f32)) { put(at, n); }
        });
    })
    .two("country_people", "area", lived_on),
    // The town it sells in, by its number.
    Measure::new("market", Unit::Count, Tracts, Scale::Even, Last, Last, |s, put| farmed(s, put, |l| l.market.map(|t| t.0 as f32))).grain(Whole),
    // Pounds to bring a tonne there, and how far that is.
    Measure::new("reach", Unit::Pounds, Tracts, Scale::Ratio, Mean, WeighedBy("area"), |s, put| farmed(s, put, |l| l.market.map(|_| l.reach))),
    Measure::new("market_km", Unit::Kilometres, Tracts, Scale::Even, Mean, WeighedBy("area"), |s, put| {
        tracts(s, |id, _| if let Some(r) = s.board.reach.get(id).filter(|r| r.near.is_some()) { put(At::Tract(id), r.km); });
    }),
    // Whoever holds most of it, as a number: read it back with `owner_of`.
    Measure::new("owner", Unit::Count, Tracts, Scale::Even, Last, Last, |s, put| {
        tracts(s, |id, t| {
            let mut much: Vec<(Party, i64)> = Vec::with_capacity(t.held.len());
            for h in &t.held {
                match much.iter_mut().find(|m| m.0 == h.holder) {
                    Some(m) => m.1 += h.m2,
                    None => much.push((h.holder, h.m2)),
                }
            }
            if let Some(most) = much.iter().max_by_key(|m| (m.1, std::cmp::Reverse(m.0))) { put(At::Tract(id), number_of(most.0)); }
        });
    })
    .grain(Fine),
    // ------------------------------------------------------------ the sky
    // Degrees and millimetres in this month of a usual year, to the whole degree and to five
    // millimetres: the sky of a place does not change, so nothing is lost by it.
    Measure::new("warmth", Unit::Degrees, Tracts, Scale::Even, Mean, WeighedBy("area"), |s, put| {
        let m = s.day.month().0 as usize;
        tracts(s, |id, t| put(At::Tract(id), t.warmth_c[m].round()));
    }),
    Measure::new("rain", Unit::Millimetres, Tracts, Scale::Even, Mean, WeighedBy("area"), |s, put| {
        let m = s.day.month().0 as usize;
        tracts(s, |id, t| put(At::Tract(id), (t.rain_mm[m] / 5.0).round() * 5.0));
    }),
    // How much of the ground it covers now.
    Measure::new("snow", Unit::Share, Tracts, Scale::Even, Mean, WeighedBy("area"), |s, put| farmed(s, put, |l| (l.snow > 0.0).then_some(l.snow))).grain(SHARE).nought(),
    // ------------------------------------------------------------ under towns
    // Pounds a hectare a year, in the middle of a town and at its edge.
    Measure::passes("town_rent", Unit::PoundsAHectare, Towns, Scale::Ratio, Mean, WeighedBy("built_land"), |s, put| {
        towns(s, put, |_, l| l.ground[0].is_some().then(|| l.ground[0].to_f64() * HECTARE));
    }),
    Measure::passes("town_rent_edge", Unit::PoundsAHectare, Towns, Scale::Ratio, Mean, WeighedBy("built_land"), |s, put| {
        towns(s, put, |_, l| l.ground[1].is_some().then(|| l.ground[1].to_f64() * HECTARE));
    }),
    Measure::new("built_land", Unit::Hectares, Towns, Scale::Ratio, Last, Add, |s, put| towns(s, put, |_, l| Some(l.built_m2 as f64 / HECTARE))),
    Measure::new("market_area", Unit::SquareKm, Towns, Scale::Ratio, Last, Add, |s, put| towns(s, put, |_, l| Some(l.area_km2 as f64))),
    Measure::new("rooms", Unit::Count, Towns, Scale::Ratio, Last, Add, |s, put| towns(s, put, |_, l| Some(l.rooms as f64))).grain(Fine),
    Measure::new("rooms_empty", Unit::Count, Towns, Scale::Ratio, Last, Add, |s, put| towns(s, put, |_, l| Some(l.rooms_empty as f64))).grain(Fine),
    // Rooms that families have on a lease, and what they really pay a month for one of them, whoever is behind paying none.
    Measure::new("rooms_let", Unit::Count, Towns, Scale::Ratio, Last, Add, |s, put| towns(s, put, |_, l| Some(l.on_lease.0 as f64))),
    Measure::new("rent_paid", Unit::Pounds, Towns, Scale::Ratio, Mean, WeighedBy("rooms_let"), |s, put| {
        towns(s, put, |_, l| (l.on_lease.0 > 0.0).then(|| l.on_lease.1.to_f64().0 / l.on_lease.0 as f64));
    }),
    // What one asks for a room today of whoever moves in: pounds a month in the streets of a town, and in the lanes of its villages.
    Measure::new("room_rent", Unit::Pounds, Towns, Scale::Ratio, Mean, WeighedBy("rooms"), |s, put| rents(s, put, facts::RoomKind::Home)),
    Measure::new("lane_rent", Unit::Pounds, Towns, Scale::Ratio, Mean, WeighedBy("rooms"), |s, put| rents(s, put, facts::RoomKind::Lane)),
];

fn rents(s: &Sight, put: Put, kind: facts::RoomKind) {
    let ware = s.facts.ware(facts::Ware::Room(kind));
    towns(s, put, |t, _| (t.index() < s.board.wares.rows()).then(|| s.board.went_for(t, ware)).flatten().map(|p| p.to_f64()));
}

/// Every tract in use that is not water through and through.
fn tracts(s: &Sight, mut each: impl FnMut(TractId, &Tract)) {
    for (id, t) in s.land.in_use().filter(|(_, t)| !t.is_water()) { each(id, t); }
}

fn farmed<V>(s: &Sight, put: Put<V>, of: impl Fn(&TractLine) -> Option<V>) {
    tracts(s, |id, _| if let Some(v) = s.board.tracts.get(id).and_then(&of) { put(At::Tract(id), v); });
}

fn shares(s: &Sight, put: Put, of: &[Use]) {
    tracts(s, |id, t| {
        let m2: i64 = t.held.iter().filter(|h| of.contains(&h.what)).map(|h| h.m2).sum();
        if m2 > 0 && t.area_m2 > 0 { put(At::Tract(id), (m2 as f64 / t.area_m2 as f64) as f32); }
    });
}

fn beside(much: Option<f32>, km2: Option<f32>) -> Option<f32> { both(much, km2).filter(|v| v.0 > 0.0 && v.1 > 0.0).map(|(n, a)| n / a) }
/// Who works there and who lives there, for each km². Of a herd that has gone a millionth of a cow stays behind in the sums, and with it as much of a
/// hand and of whoever lives by it: less than a day's work in the year is nobody at work, and less than half of a person nobody.
fn worked(hands: Option<f32>, km2: Option<f32>) -> Option<f32> { beside(hands.filter(|h| h * DAYS_IN_YEAR as f32 >= 1.0), km2) }
fn lived_on(people: Option<f32>, km2: Option<f32>) -> Option<f32> { beside(people.filter(|p| *p >= 0.5), km2) }

/// The board says how many people live on the land of a town and how many hands each tract
/// takes. People are taken to live where they work; where nobody is at work yet, evenly.
fn country_people(s: &Sight, put: Put) {
    let many = s.board.towns.len();
    let people: Vec<f64> = s.board.towns.rows().iter().map(|t| if t.gone.is_none() { t.country as f64 } else { 0.0 }).collect();
    let of = |id: TractId, t: &Tract| {
        let line = s.board.tracts.get(id)?;
        let town = line.market.filter(|m| m.index() < many)?;
        Some((town.index(), line.hands.max(0.0) as f64, t.area_m2 as f64))
    };
    let mut all = vec![[0.0f64; 2]; many];
    tracts(s, |id, t| if let Some((town, hands, m2)) = of(id, t) { all[town][0] += hands; all[town][1] += m2; });
    tracts(s, |id, t| {
        let Some((town, hands, m2)) = of(id, t) else { return };
        let share = if all[town][0] > 0.0 { hands / all[town][0] } else { m2 / all[town][1].max(1.0) };
        let here = people[town] * share;
        if here > 0.0 { put(At::Tract(id), here as f32); }
    });
}
