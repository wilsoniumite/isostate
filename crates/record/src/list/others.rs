//! Ore, ideas, councils and the state.

use super::*;
use crate::{Grain::*, Over::*, Scale, Sum::*};
use board::CouncilLine;
use books::Why;

pub(super) const LIST: &[Measure] = &[
    // ------------------------------------------------------------ below
    // Tonnes known of. What nobody has found is told by `ore_left` alone.
    Measure::new("ore_known", Unit::Tonnes, Beds, Scale::Ratio, Last, Add, |s, put| {
        for (id, l) in s.board.lodes.iter().filter(|(_, l)| l.found.is_some()) { put(At::Bed(id), l.known_t as f32); }
    }),
    Measure::new("ore_left", Unit::Tonnes, Beds, Scale::Ratio, Last, Add, |s, put| {
        for (id, l) in s.land.beds.iter() { put(At::Bed(id), l.left.iter().copied().sum::<Amount>().to_f64() as f32); }
    }),
    // Dug in the last year.
    Measure::passes("ore_dug", Unit::Tonnes, Beds, Scale::Ratio, Last, Add, |s, put| {
        for (id, l) in s.board.lodes.iter().filter(|(_, l)| l.dug_t.is_some()) { put(At::Bed(id), l.dug_t.kept()); }
    })
    .nought(),
    Measure::new("years_left", Unit::Years, Beds, Scale::Ratio, Last, WeighedBy("ore_dug"), |s, put| {
        for (id, l) in s.board.lodes.iter() { if let Some(y) = l.years_left { put(At::Bed(id), y); } }
    }),
    // ------------------------------------------------------------ ideas
    // How well a town can do it, 1 being as well as anybody.
    Measure::new("skill", Unit::Share, TownIdeas, Scale::Even, Mean, Mean, |s, put| known(s, |t, i, k| put(At::TownIdea(t, i), k.skill))).grain(Steps(0.004)),
    // The year it learnt it, and the number of the town that taught it.
    Measure::new("learnt", Unit::Year, TownIdeas, Scale::Even, Last, Last, |s, put| known(s, |t, i, k| put(At::TownIdea(t, i), k.since.year() as f32))).grain(Whole),
    Measure::new("taught_by", Unit::Count, TownIdeas, Scale::Even, Last, Last, |s, put| {
        known(s, |t, i, k| if let Some(from) = k.from { put(At::TownIdea(t, i), from.0 as f32); });
    })
    .grain(Whole),
    // One for each town that can: in how many towns an idea is known.
    Measure::new("towns_that_know", Unit::Count, TownIdeas, Scale::Even, Last, Add, |s, put| known(s, |t, i, _| put(At::TownIdea(t, i), 1.0))).grain(Whole).nought(),
    // Of the work that an idea could change, in hands, how much there is where it is known, and how
    // much of it is done by it. Both add up, so that a region is weighed by its work and not by its
    // towns; how much of all there could be follows from the towns that know (`screens`).
    Measure::new("idea_could", Unit::Count, TownIdeas, Scale::Ratio, Mean, Add, |s, put| uses(s, |t, i, could, _| put(At::TownIdea(t, i), could as f32))).nought(),
    Measure::new("idea_does", Unit::Count, TownIdeas, Scale::Ratio, Mean, Add, |s, put| uses(s, |t, i, _, does| put(At::TownIdea(t, i), does as f32))).nought(),
    // Of that work in one town, the share that is done by it.
    Measure::new("idea_use", Unit::Share, TownIdeas, Scale::Even, Mean, WeighedBy("idea_could"), |s, put| uses(s, |t, i, could, does| put(At::TownIdea(t, i), (does / could) as f32))).grain(Steps(0.004)),
    Measure::new("ideas_known", Unit::Count, Towns, Scale::Even, Last, Mean, |s, put| {
        let mut many = vec![0.0; s.board.towns.len()];
        known(s, |t, _, _| many[t.index()] += 1.0);
        // The region's figure is the mean of its towns, and no sum.
        super::towns(s, put, |t, _| many.get(t.index()).copied());
    }),
    Measure::new("ideas_anywhere", Unit::Count, Region, Scale::Even, Last, Last, |s, put| {
        let mut any = vec![false; s.facts.ideas.len()];
        known(s, |_, i, _| any[i.index()] = true);
        put(At::Region, any.iter().filter(|a| **a).count() as f32);
    }),
    // ------------------------------------------------------------ councils
    // What a council takes of the rent of the ground.
    Measure::new("council_rate", Unit::Share, Towns, Scale::Even, Mean, WeighedBy("people"), |s, put| councils(s, put, |c| c.rate as f64)),
    Measure::new("poor_rate", Unit::Share, Towns, Scale::Even, Mean, WeighedBy("people"), |s, put| towns(s, put, |t, _| s.board.councils.get(t).map(|c| c.poor.rate as f64))),
    Measure::new("no_bread", Unit::Count, Towns, Scale::Ratio, Mean, Add, |s, put| towns(s, put, |t, _| s.board.councils.get(t).map(|c| c.poor.lacks as f64))),
    Measure::new("fed_by_parish", Unit::Count, Towns, Scale::Ratio, Mean, Add, |s, put| towns(s, put, |t, _| s.board.councils.get(t).map(|c| c.poor.fed as f64))),
    Measure::new("council_coin", Unit::Pounds, Towns, Scale::Ratio, Last, Add, |s, put| councils(s, put, |c| c.coin.to_f64())),
    // The share of people who have it.
    Measure::new("piped_water", Unit::Share, Towns, Scale::Even, Mean, WeighedBy("people"), |s, put| councils(s, put, |c| c.water as f64)),
    Measure::new("drains", Unit::Share, Towns, Scale::Even, Mean, WeighedBy("people"), |s, put| councils(s, put, |c| c.drains as f64)),
    Measure::new("school_places", Unit::Share, Towns, Scale::Even, Mean, WeighedBy("people"), |s, put| councils(s, put, |c| c.schools as f64)),
    Measure::new("hospital_beds", Unit::Share, Towns, Scale::Even, Mean, WeighedBy("people"), |s, put| councils(s, put, |c| c.beds as f64)),
    Measure::new("parks", Unit::Hectares, Towns, Scale::Ratio, Last, Add, |s, put| councils(s, put, |c| c.parks_m2 as f64 / HECTARE)),
    Measure::new("public_worth", Unit::Share, Towns, Scale::Even, Mean, WeighedBy("people"), |s, put| councils(s, put, |c| c.worth as f64)),
    Measure::new("watch", Unit::Share, Towns, Scale::Even, Mean, WeighedBy("people"), |s, put| councils(s, put, |c| c.watch as f64)),
    Measure::new("public_buildings", Unit::Count, Towns, Scale::Even, Last, Add, |s, put| councils(s, put, |c| c.public.len() as f64)),
    // ------------------------------------------------------------ the state
    Measure::new("order", Unit::Share, Towns, Scale::Even, Mean, WeighedBy("people"), |s, put| councils(s, put, |c| c.order as f64)),
    Measure::new("treasury", Unit::Pounds, Region, Scale::Ratio, Last, Last, |s, put| put(At::Region, s.board.treasury.coin.to_f64() as f32)),
    Measure::new("state_owes", Unit::Pounds, Region, Scale::Ratio, Last, Last, |s, put| put(At::Region, s.board.treasury.owes.to_f64() as f32)),
    // Taxes alone, and everything that was spent, by the year.
    Measure::passes("taxes", Unit::Pounds, Region, Scale::Ratio, Mean, Last, |s, put| {
        put(At::Region, coin(&s.board.treasury.took, |w| w == Why::Tax));
    }),
    Measure::passes("state_spends", Unit::Pounds, Region, Scale::Ratio, Mean, Last, |s, put| {
        put(At::Region, coin(&s.board.treasury.spent, |w| !only_moves(&s.board.treasury, &s.facts, w)));
    }),
    Measure::new("state_hands", Unit::Count, Region, Scale::Ratio, Mean, Last, |s, put| put(At::Region, s.board.treasury.hands)),
    Measure::new("state_clerks", Unit::Share, Region, Scale::Even, Mean, Last, |s, put| put(At::Region, s.board.treasury.clerks)),
    // Whose the coin is, beside families and banks; and what of it has not gone out for a year.
    Measure::new("coin_shops", Unit::Pounds, Region, Scale::Ratio, Last, Last, |s, put| put(At::Region, s.board.lies[board::Whose::Shops].coin.to_f64() as f32)),
    Measure::new("coin_works", Unit::Pounds, Region, Scale::Ratio, Last, Last, |s, put| put(At::Region, s.board.lies[board::Whose::Works].coin.to_f64() as f32)),
    Measure::new("coin_merchants", Unit::Pounds, Region, Scale::Ratio, Last, Last, |s, put| put(At::Region, s.board.lies[board::Whose::Merchants].coin.to_f64() as f32)),
    Measure::new("coin_farms", Unit::Pounds, Region, Scale::Ratio, Last, Last, |s, put| put(At::Region, s.board.lies[board::Whose::Farms].coin.to_f64() as f32)),
    Measure::new("coin_building", Unit::Pounds, Region, Scale::Ratio, Last, Last, |s, put| put(At::Region, s.board.lies[board::Whose::Sites].coin.to_f64() as f32)),
    Measure::new("coin_menders", Unit::Pounds, Region, Scale::Ratio, Last, Last, |s, put| put(At::Region, s.board.lies[board::Whose::Menders].coin.to_f64() as f32)),
    Measure::new("coin_lines", Unit::Pounds, Region, Scale::Ratio, Last, Last, |s, put| put(At::Region, s.board.lies[board::Whose::Lines].coin.to_f64() as f32)),
    Measure::new("coin_councils", Unit::Pounds, Region, Scale::Ratio, Last, Last, |s, put| put(At::Region, s.board.lies[board::Whose::Councils].coin.to_f64() as f32)),
    Measure::new("coin_state", Unit::Pounds, Region, Scale::Ratio, Last, Last, |s, put| put(At::Region, s.board.lies[board::Whose::State].coin.to_f64() as f32)),
    Measure::new("coin_nobody", Unit::Pounds, Region, Scale::Ratio, Last, Last, |s, put| put(At::Region, s.board.lies[board::Whose::Nobody].coin.to_f64() as f32)),
    Measure::new("still_shops", Unit::Pounds, Region, Scale::Ratio, Last, Last, |s, put| put(At::Region, s.board.lies[board::Whose::Shops].still.to_f64() as f32)),
    Measure::new("still_works", Unit::Pounds, Region, Scale::Ratio, Last, Last, |s, put| put(At::Region, s.board.lies[board::Whose::Works].still.to_f64() as f32)),
    Measure::new("still_merchants", Unit::Pounds, Region, Scale::Ratio, Last, Last, |s, put| put(At::Region, s.board.lies[board::Whose::Merchants].still.to_f64() as f32)),
    Measure::new("still_farms", Unit::Pounds, Region, Scale::Ratio, Last, Last, |s, put| put(At::Region, s.board.lies[board::Whose::Farms].still.to_f64() as f32)),
    Measure::new("still_building", Unit::Pounds, Region, Scale::Ratio, Last, Last, |s, put| put(At::Region, s.board.lies[board::Whose::Sites].still.to_f64() as f32)),
    Measure::new("still_menders", Unit::Pounds, Region, Scale::Ratio, Last, Last, |s, put| put(At::Region, s.board.lies[board::Whose::Menders].still.to_f64() as f32)),
    Measure::new("still_lines", Unit::Pounds, Region, Scale::Ratio, Last, Last, |s, put| put(At::Region, s.board.lies[board::Whose::Lines].still.to_f64() as f32)),
    Measure::new("still_councils", Unit::Pounds, Region, Scale::Ratio, Last, Last, |s, put| put(At::Region, s.board.lies[board::Whose::Councils].still.to_f64() as f32)),
    Measure::new("still_state", Unit::Pounds, Region, Scale::Ratio, Last, Last, |s, put| put(At::Region, s.board.lies[board::Whose::State].still.to_f64() as f32)),
    Measure::new("still_nobody", Unit::Pounds, Region, Scale::Ratio, Last, Last, |s, put| put(At::Region, s.board.lies[board::Whose::Nobody].still.to_f64() as f32)),
    Measure::new("coin_stuck", Unit::Pounds, Region, Scale::Ratio, Last, Last, |s, put| put(At::Region, s.board.lies.stuck() as f32)),
    Measure::new("dearer", Unit::ShareAYear, Region, Scale::Sides, Mean, Last, |s, put| put(At::Region, s.board.dearer)),
    Measure::new("court", Unit::Share, Region, Scale::Even, Mean, Last, |s, put| put(At::Region, s.board.treasury.court)),
];

fn known(s: &Sight, mut each: impl FnMut(TownId, IdeaId, &board::Known)) {
    let rows = s.board.known.rows();
    for (t, _) in s.board.towns_alive().filter(|(t, _)| t.index() < rows) {
        for (i, k) in s.board.known.row(t).iter().enumerate().filter(|k| k.1.skill > 0.0) { each(t, IdeaId::new(i), k); }
    }
}

fn uses(s: &Sight, mut each: impl FnMut(TownId, IdeaId, f64, f64)) {
    let engines = board::Engines::of(&s.board, &s.facts);
    for (t, _) in s.board.towns_alive() {
        let Some(lines) = s.board.uses.get(t) else { continue };
        // The lines of one idea lie beside one another.
        for of in lines.chunk_by(|a, b| a.idea == b.idea) {
            let (could, does) = of.iter().fold((0.0, 0.0), |a, l| (a.0 + l.could(), a.1 + l.does()));
            if could > 0.0 { each(t, of[0].idea, could, if engines.runs(t, of[0].idea) { does } else { 0.0 }); }
        }
    }
}

/// In how many of the ideas that somebody knows some work is done. What is only heard of is none of them.
pub(super) fn ideas_used(s: &Sight) -> usize {
    let mut any = vec![false; s.facts.ideas.len()];
    uses(s, |_, i, _, does| if does > 0.0 { any[i.index()] = true; });
    any.iter().filter(|a| **a).count()
}

fn councils(s: &Sight, put: Put, of: impl Fn(&CouncilLine) -> f64) {
    towns(s, put, |t, _| s.board.councils.get(t).filter(|c| c.stands).map(&of));
}

/// Coin that the government neither earns nor spends: what is lent and comes back, what is laid by and fetched again, and the silver of its mint, which is
/// coin again two days later. All of it goes both ways, and with one way alone counted a treasury looks empty that only paid back a loan with the next one.
pub(crate) fn only_moves(t: &board::TreasuryLine, all: &facts::Catalogue, why: Why) -> bool {
    matches!(why, Why::Lent | Why::Repaid | Why::Saved | Why::Drawn) || t.mint.is_some_and(|m| why == Why::Bought(all.find.good_ware[m.0]))
}

/// What the government took in or paid out, and beside it what of that only moved ([`only_moves`]).
pub fn earned_and_moved<'a>(t: &board::TreasuryLine, all: &facts::Catalogue, lines: &'a [(Why, ByMonth<Coin>)]) -> [Vec<&'a (Why, ByMonth<Coin>)>; 2] {
    let (moved, earned) = lines.iter().filter(|l| l.1.is_some()).partition(|l| only_moves(t, all, l.0));
    [earned, moved]
}

fn coin(lines: &[(Why, ByMonth<Coin>)], counts: impl Fn(Why) -> bool) -> ByYear<f32> {
    lines.iter().filter(|l| counts(l.0)).map(|l| l.1.to_f64()).sum::<ByMonth<f64>>().a_year().kept()
}
