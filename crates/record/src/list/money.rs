//! Works and mines, what turns their wheels, what is being built, and banks.

use super::*;
use crate::{Grain::*, Over::*, Scale, Sum::*};
use board::{Door, Power, ProjectState, Who, WorksLine, WorksState};
use books::Why;

pub(super) const LIST: &[Measure] = &[
    // Pounds a year: what is made, at its price, less the materials and the fuel in it.
    Measure::passes("output", Unit::Pounds, Towns, Scale::Ratio, Mean, Add, output),
    // For each head of all who live there, and for each km² of the land that sells there.
    Measure::passes("output_head", Unit::Pounds, Towns, Scale::Ratio, Mean, Mean, |s, put| {
        let mut all = vec![0.0f32; s.board.towns.len()];
        for (_, g) in s.board.groups_alive() { if let Some(n) = all.get_mut(g.town.index()) { *n += (g.women + g.men + g.children) as f32; } }
        output(s, &mut |at, v| {
            let At::Town(t) = at else { return };
            if let Some(n) = beside(Some(v.0), all.get(t.index()).copied()) { put(at, ByYear::of(n)); }
        });
    })
    .two("output", "all_people", beside),
    Measure::new("output_km2", Unit::PoundsASquareKm, Towns, Scale::Ratio, Mean, Mean, |s, put| {
        output(s, &mut |at, v| {
            let At::Town(t) = at else { return };
            if let Some(n) = beside(Some(v.0), Some(s.board.towns[t].area_km2)) { put(at, n); }
        });
    })
    .two("output", "market_area", beside),
    // ------------------------------------------------------------ each works
    Measure::new("hands", Unit::Count, Works, Scale::Ratio, Mean, Add, |s, put| works(s, |id, w| put(At::Works(id), w.hands))),
    // Of what it could make, the share it does.
    Measure::new("busy", Unit::Share, Works, Scale::Even, Mean, WeighedBy("hands"), |s, put| works(s, |id, w| put(At::Works(id), w.busy))).grain(Steps(0.005)),
    // Pounds a year: sales, less everything it took.
    Measure::passes("earns", Unit::Pounds, Works, Scale::Sides, Mean, Add, |s, put| works(s, |id, w| put(At::Works(id), w.earns))),
    // Pounds a year: everything it makes, at the price in its town.
    Measure::passes("works_makes", Unit::Pounds, Works, Scale::Ratio, Mean, Add, |s, put| {
        works(s, |id, w| {
            if w.town.index() >= s.board.wares.rows() { return; }
            let mut sum = ByYear::NONE;
            for o in &w.makes {
                let Some(good) = s.facts.recipes.get(o.recipe).and_then(|r| r.makes.first()).map(|m| m.0) else { continue };
                let line = &s.board.wares[(w.town, s.facts.find.good_ware[good])];
                sum += (o.a_month.to_f64() * line.went_for().or(line.slow).map_or(0.0, |p| p.to_f64())).a_year();
            }
            if sum.is_some() { put(At::Works(id), sum.kept()); }
        });
    })
    .nought(),
    // ------------------------------------------------------------ works by town
    Measure::new("works_count", Unit::Count, Towns, Scale::Ratio, Last, Add, |s, put| by_town(s, put, &sums(s, |w| w.how_many as f64))),
    Measure::new("works_hands", Unit::Count, Towns, Scale::Ratio, Mean, Add, |s, put| by_town(s, put, &sums(s, |w| w.hands as f64))),
    // Of all hands in works, the share that has water, wind, steam, an engine or a wire to
    // turn the wheels.
    Measure::new("power", Unit::Share, Towns, Scale::Even, Mean, WeighedBy("works_hands"), |s, put| {
        let mut all = vec![(0.0, 0.0); s.board.towns.len()];
        works(s, |_, w| {
            let Some(sum) = all.get_mut(w.town.index()) else { return };
            if !matches!(w.power, Power::Hands | Power::Horses) { sum.0 += w.hands as f64; }
            sum.1 += w.hands as f64;
        });
        mean_by_town(s, put, &all);
    }),
    // Hands in works, by what turns the wheels.
    Measure::new("power_hands", Unit::Count, Towns, Scale::Ratio, Mean, Add, |s, put| turned(s, put, Power::Hands)).nought(),
    Measure::new("power_horses", Unit::Count, Towns, Scale::Ratio, Mean, Add, |s, put| turned(s, put, Power::Horses)).nought(),
    Measure::new("power_water", Unit::Count, Towns, Scale::Ratio, Mean, Add, |s, put| turned(s, put, Power::Water)).nought(),
    Measure::new("power_wind", Unit::Count, Towns, Scale::Ratio, Mean, Add, |s, put| turned(s, put, Power::Wind)).nought(),
    Measure::new("power_steam", Unit::Count, Towns, Scale::Ratio, Mean, Add, |s, put| turned(s, put, Power::Steam)).nought(),
    Measure::new("power_engine", Unit::Count, Towns, Scale::Ratio, Mean, Add, |s, put| turned(s, put, Power::Engine)).nought(),
    Measure::new("power_wire", Unit::Count, Towns, Scale::Ratio, Mean, Add, |s, put| turned(s, put, Power::Wire)).nought(),
    // ------------------------------------------------------------ building
    Measure::new("building_hands", Unit::Count, Towns, Scale::Ratio, Mean, Add, |s, put| rising(s, put, |p| p.hands as f64)).nought(),
    // Pounds: the bills of everything that is going up, as far as they are not yet paid.
    Measure::new("building_bill", Unit::Pounds, Towns, Scale::Ratio, Mean, Add, |s, put| {
        rising(s, put, |p| p.bill.to_f64() * (1.0 - p.share_done as f64).clamp(0.0, 1.0));
    })
    .nought(),
    // ------------------------------------------------------------ goods had on trust
    Measure::new("on_trust", Unit::Pounds, Towns, Scale::Ratio, Last, Add, |s, put| trusted(s, put, |l| l.owes.to_f64())).nought(),
    Measure::new("on_trust_late", Unit::Pounds, Towns, Scale::Ratio, Last, Add, |s, put| trusted(s, put, |l| l.late.to_f64())).nought(),
    // ------------------------------------------------------------ banks
    Measure::new("deposits", Unit::Pounds, Banks, Scale::Ratio, Last, Add, |s, put| banks(s, put, |b| b.owes_savers.to_f64())),
    Measure::new("lent", Unit::Pounds, Banks, Scale::Ratio, Last, Add, |s, put| banks(s, put, |b| b.lent.to_f64())),
    // What lies there and what is lent out, together: how much of a bank it is.
    Measure::new("bank_moves", Unit::Pounds, Banks, Scale::Ratio, Last, Add, |s, put| banks(s, put, |b| b.owes_savers.to_f64() + b.lent.to_f64())).two("deposits", "lent", together),
    // What goes from hand to hand on their word alone.
    Measure::new("bank_notes", Unit::Pounds, Banks, Scale::Ratio, Last, Add, |s, put| banks(s, put, |b| b.notes.to_f64())),
    Measure::new("bank_own", Unit::Pounds, Banks, Scale::Ratio, Last, Add, |s, put| banks(s, put, |b| b.own.to_f64())),
    Measure::passes("bank_lost", Unit::Pounds, Banks, Scale::Ratio, Mean, Add, |s, put| banks(s, put, |b| b.lost.a_year())),
    // By the year: what savers get, what is asked for a safe loan and for a venture.
    Measure::new("savings_rate", Unit::ShareAYear, Banks, Scale::Even, Mean, WeighedBy("deposits"), |s, put| rates(s, put, |b| b.pays as f64)),
    Measure::new("loan_rate", Unit::ShareAYear, Banks, Scale::Even, Mean, WeighedBy("lent"), |s, put| rates(s, put, |b| b.asks[0] as f64)),
    Measure::new("venture_rate", Unit::ShareAYear, Banks, Scale::Even, Mean, WeighedBy("lent"), |s, put| rates(s, put, |b| b.asks[1] as f64)),
    // What stands behind these rates. A bank that lends no more leaves the mean and does not move it: how many have open doors, how many of them lend on
    // each, and what all of them have lent anew in a year.
    Measure::new("banks_open", Unit::Count, Region, Scale::Even, Last, Last, |s, put| put(At::Region, open(s, |_| true))),
    Measure::new("banks_lend", Unit::Count, Region, Scale::Even, Last, Last, |s, put| put(At::Region, open(s, |b| b.asks[0] > 0.0))),
    Measure::new("banks_venture", Unit::Count, Region, Scale::Even, Last, Last, |s, put| put(At::Region, open(s, |b| b.asks[1] > 0.0))),
    // Savings that nobody can fetch: what the houses owe whose doors are shut.
    Measure::new("savings_shut", Unit::Pounds, Region, Scale::Ratio, Last, Last, |s, put| {
        let owed: f64 = s.board.banks.rows().iter().filter(|b| b.gone.is_none() && b.door == Door::Shut).map(|b| b.owes_savers.to_f64()).sum();
        put(At::Region, owed as f32);
    }),
    Measure::passes("lent_anew", Unit::Pounds, Region, Scale::Ratio, Mean, Last, |s, put| {
        let coin: ByMonth<f64> = s.board.paid.iter().filter(|l| l.from == Who::Banks && l.to != Who::Banks && l.why == Why::Lent).map(|l| l.coin.to_f64()).sum();
        put(At::Region, coin.a_year().kept());
    }),
];

fn beside(much: Option<f32>, many: Option<f32>) -> Option<f32> { both(much, many).filter(|v| v.1 > 0.0).map(|(v, n)| v / n) }
fn together(a: Option<f32>, b: Option<f32>) -> Option<f32> { both(a, b).map(|(a, b)| a + b) }

/// Every works that stands, also those that are cold or falling in, and the small ones that
/// are counted together.
fn works(s: &Sight, mut each: impl FnMut(WorksId, &WorksLine)) {
    for (id, w) in s.board.works.iter() {
        if !matches!(w.state, WorksState::Gone | WorksState::Rising) && w.how_many > 0 { each(id, w); }
    }
}

fn sums(s: &Sight, of: impl Fn(&WorksLine) -> f64) -> Vec<f64> {
    let mut sums = vec![0.0; s.board.towns.len()];
    works(s, |_, w| if let Some(sum) = sums.get_mut(w.town.index()) { *sum += of(w); });
    sums
}

fn turned(s: &Sight, put: Put, by: Power) {
    let sums = sums(s, |w| if w.power == by { w.hands as f64 } else { 0.0 });
    towns(s, put, |t, _| Some(sums[t.index()]).filter(|v| *v > 0.0));
}

/// Whoever buys goods on trust, by the town he is at home in.
fn trusted(s: &Sight, put: Put, of: impl Fn(&board::TrustLine) -> f64) {
    let mut sums = vec![0.0; s.board.towns.len()];
    for (_, l) in &s.board.trust { if let Some(sum) = sums.get_mut(l.town.index()) { *sum += of(l); } }
    towns(s, put, |t, _| Some(sums[t.index()]).filter(|v| *v > 0.0));
}

/// Of what was begun and is not ready. A plan that waits for its coin is not going up, and many wait until they are given up.
fn rising(s: &Sight, put: Put, of: impl Fn(&board::ProjectLine) -> f64) {
    let mut sums = vec![0.0; s.board.towns.len()];
    for p in s.board.projects.rows().iter().filter(|p| matches!(p.state, ProjectState::Rising | ProjectState::Stopped)) {
        if let Some(sum) = sums.get_mut(p.town.index()) { *sum += of(p); }
    }
    towns(s, put, |t, _| Some(sums[t.index()]).filter(|v| *v > 0.0));
}

/// Rates only of those who pay or ask any: an attorney does neither, and a bank may lend to nobody for a while.
fn rates(s: &Sight, put: Put, of: impl Fn(&board::BankLine) -> f64) {
    for (id, b) in s.board.banks.iter().filter(|(_, b)| b.serves() && of(b) > 0.0) { put(At::Bank(id), of(b) as f32); }
}

fn open(s: &Sight, counts: impl Fn(&board::BankLine) -> bool) -> f32 { s.board.banks.rows().iter().filter(|b| b.serves() && counts(b)).count() as f32 }

fn banks<T: Told>(s: &Sight, put: Put<T::Kept>, of: impl Fn(&board::BankLine) -> T) {
    for (id, b) in s.board.banks.iter().filter(|(_, b)| b.gone.is_none()) { put(At::Bank(id), of(b).told()); }
}

fn output(s: &Sight, put: Put<ByYear<f32>>) {
    let mut sums = vec![None; s.board.towns.len()];
    added(s, |t, _, v| *sums[t.index()].get_or_insert(ByYear::NONE) += v);
    towns(s, put, |t, _| if t.index() < s.board.wares.rows() { sums[t.index()].or(Some(ByYear::NONE)) } else { None });
}

/// What making each good adds in each town, in pounds: at what it went for in the month ([`board::WareLine::went_for`]). Materials and fuel are
/// taken at what they cost by the cheapest way known in the town: the board says that, and not which works used what. Of what a run takes each of the
/// things that come of it bears its part.
pub(super) fn added(s: &Sight, mut each: impl FnMut(TownId, GoodId, ByYear<f64>)) {
    let rows = s.board.wares.rows();
    for (t, _) in s.board.towns_alive().filter(|(t, _)| t.index() < rows) {
        let costs = (t.index() < s.board.costs.rows()).then(|| s.board.costs.row(t));
        let row = s.board.wares.row(t);
        for g in s.facts.goods.ids() {
            let line = &row[s.facts.find.good_ware[g].index()];
            if !line.made.is_some() { continue; }
            let cost = costs.and_then(|c| c.get(g.index()));
            let Some(price) = line.went_for().or(line.slow).or(cost.and_then(|c| c.shown.cost)) else { continue };
            let within = cost.map_or(0.0, |c| (c.shown.parts.goods + c.shown.parts.fuel) as f64);
            each(t, g, line.made.a_year() * (price.to_f64() - within));
        }
    }
}
