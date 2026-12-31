//! What somebody looks for who studies a whole country: output in the prices of the first day, money and how often it
//! changes hands, who owes how much beside what is made in a year, what is saved and what is built, and how unequal
//! people are. Nothing in the game goes by any of it.
//!
//! A price level needs the year before, and a sight knows only its own day: `linked` works out `price_level` and
//! `deflator` when a page is taken. Which of these lines has its like in the public collections of our own time stands
//! in `like`.

use super::*;
use crate::{Grain::*, Over::*, Scale, Sum::*};
use board::{GroupLine, LivesOn, PaidLine, ProjectState, ProjectWhat, Who, Whose, WorksState};
use books::Why;
use facts::Ware;
use land::{Tract, Use};

pub(super) const LIST: &[Measure] = &[
    // ------------------------------------------------------------ prices
    // What families buy, against the same at the prices of the year before, linked from year to year; 100 at the end of the
    // first month. In a town: what the same costs there.
    Measure::new("price_level", Unit::OfGood, Towns, Scale::Ratio, Mean, WeighedBy("all_people"), nothing).grain(Fine),
    // The same for everything that is made, less the materials and the fuel in it, over twelve months; 100 in the first year.
    Measure::new("deflator", Unit::OfGood, Region, Scale::Ratio, Last, Last, nothing).grain(Fine),
    // What both of them stand on. How much of each ware families buy: their coin for it at the mean price of the month.
    Measure::passes("bought_many", Unit::OfGood, Wares, Scale::Ratio, Mean, Last, |s, put| {
        let mut coin = vec![ByYear::NONE; s.facts.wares.len()];
        for l in s.board.paid.iter().filter(|l| folk(l.from)) { if let Why::Bought(w) = l.why && let Some(sum) = coin.get_mut(w.index()) { *sum += l.coin.a_year_of_thirties(); } }
        for (w, coin) in coin.into_iter().enumerate().filter(|c| c.1.is_some()) {
            let w = WareId::new(w);
            if !matches!(s.facts.wares[w], Ware::Good(_) | Ware::Hours(_)) { continue; }
            // As the price of the region is a mean, by how much was sold. For what was paid (`Board::paid`) a month runs out slowly: long after the last of it was sold some coin still stands
            // there, and then it went for what it has gone for in these years. Left out it was coin for which nobody had got anything, and what families bought of it in that year
            // seemed to have cost a thousand times as much: a year of 100 stood at 370 when it was closed.
            let (mut sold, mut each) = ([0.0; 2], [0.0; 2]);
            for (t, _) in s.board.towns_alive().filter(|(t, _)| t.index() < s.board.wares.rows()) {
                let line = &s.board.wares[(t, w)];
                let Some(p) = line.went_for().or(line.slow).map(Price::to_f64).filter(|p| *p > 0.0) else { continue };
                let much = line.sold.to_f64().0;
                sold = [sold[0] + much, sold[1] + much * p];
                each = [each[0] + 1.0, each[1] + p];
            }
            if let Some([much, pounds]) = [sold, each].into_iter().find(|x| x[0] > 0.0) { put(At::Ware(w), (coin * much / pounds).kept()); }
        }
    })
    .nought(),
    // And what making each good adds, in the whole country: all of them together are `output`.
    Measure::passes("adds", Unit::Pounds, Wares, Scale::Sides, Mean, Last, |s, put| {
        let mut sums = vec![None; s.facts.goods.len()];
        super::money::added(s, |_, g, v| *sums[g.index()].get_or_insert(ByYear::NONE) += v);
        for (g, v) in sums.iter().enumerate() { if let Some(v) = v { put(At::Ware(s.facts.find.good_ware[GoodId::new(g)]), v.kept()); } }
    })
    .nought(),
    // ------------------------------------------------------------ output
    // Output in pounds of the first day; for each head; and for each hour of work.
    Measure::passes("output_steady", Unit::Pounds, Towns, Scale::Ratio, Mean, Add, nothing).two("output", "deflator", steady),
    Measure::passes("output_head_steady", Unit::Pounds, Towns, Scale::Ratio, Mean, Mean, nothing).two("output_head", "deflator", steady),
    Measure::new("output_hour", Unit::PoundsAnHour, Towns, Scale::Ratio, Mean, Mean, nothing).two("output_steady", "hours_worked", beside),
    // By everybody at work, on their own ground and for others, in a year as it is worked in their town.
    Measure::passes("hours_worked", Unit::Hours, Towns, Scale::Ratio, Mean, Add, |s, put| {
        let at_work = by_place(s, |g| g.at_work as f64);
        towns(s, put, |t, _| s.board.living.get(t).map(|l| at_work[t.index()] * l.works.all()).filter(|h| h.is_some()));
    }),
    Measure::new("wages_share", Unit::Share, Towns, Scale::Even, Mean, Mean, nothing).two("income_wages", "income", beside),
    // Of what the plants could make that stand ready, the part that they do; and of what all could make that stand, the part that is shut:
    // nobody has lit a fire there for months. Each weighed by the hands it has when all of it runs, also one that stands still.
    Measure::new("in_use", Unit::Share, Towns, Scale::Even, Mean, WeighedBy("works_hands"), |s, put| plants(s, put, |[does, ready, _]| (does, ready))).grain(Steps(0.005)),
    Measure::new("plants_shut", Unit::Share, Towns, Scale::Even, Mean, WeighedBy("works_hands"), |s, put| plants(s, put, |[_, ready, shut]| (shut, ready + shut))).grain(Steps(0.005)),
    // ------------------------------------------------------------ money
    // Coin wherever it lies, without the paper that banks have written.
    Measure::new("money_base", Unit::Pounds, Region, Scale::Ratio, Last, Last, |s, put| if counted(s) { put(At::Region, (s.board.lies.all() - paper(s)) as f32) }),
    // Coin and notes in all hands but the banks', and what lies at banks for them. All of it can be fetched on any day, so what
    // there is of money in a wider sense is the same.
    Measure::new("money_ready", Unit::Pounds, Region, Scale::Ratio, Last, Last, |s, put| if counted(s) { put(At::Region, ready(s) as f32) }),
    Measure::new("money_all", Unit::Pounds, Region, Scale::Ratio, Last, Last, |s, put| if counted(s) { put(At::Region, ready(s) as f32) }),
    // Pounds a year that went from one owner to another, for whatever reason.
    Measure::passes("paid_all", Unit::Pounds, Region, Scale::Ratio, Mean, Last, |s, put| put(At::Region, paid(s, changes_hands))),
    Measure::new("turns_output", Unit::Ratio, Region, Scale::Even, Mean, Last, nothing).two("output", "money_ready", beside),
    Measure::new("turns_paid", Unit::Ratio, Region, Scale::Even, Mean, Last, nothing).two("paid_all", "money_ready", beside),
    // Of all the coin and paper there is, what nobody has paid with for a year, families and banks among them.
    Measure::new("still_share", Unit::Share, Region, Scale::Even, Last, Last, |s, put| {
        let still: f64 = Whose::ALL.iter().map(|w| s.board.lies[*w].still.to_f64()).sum();
        if counted(s) { put(At::Region, (still / s.board.lies.all()) as f32); }
    }),
    // ------------------------------------------------------------ debt
    Measure::new("loans_deposits", Unit::Share, Banks, Scale::Even, Last, Last, nothing).two("lent", "deposits", beside),
    // What families, trades, councils and the state owe on loans and for goods they had on trust, to banks and to one another.
    Measure::new("debt_all", Unit::Pounds, Region, Scale::Ratio, Last, Last, |s, put| {
        let owes: f64 = Whose::ALL.iter().filter(|w| **w != Whose::Banks).map(|w| s.board.lies[*w].owes.to_f64()).sum();
        if counted(s) { put(At::Region, owes as f32); }
    }),
    Measure::new("debt_share", Unit::Share, Region, Scale::Even, Last, Last, nothing).two("debt_all", "output", beside),
    Measure::new("state_debt_share", Unit::Share, Region, Scale::Even, Last, Last, nothing).two("state_owes", "output", beside),
    // ------------------------------------------------------------ saving and building
    // Coin that families got for their work, their goods, their rooms and their ground, and as relief, less taxes.
    Measure::passes("families_get", Unit::Pounds, Region, Scale::Ratio, Mean, Last, |s, put| put(At::Region, paid(s, gets) - paid(s, taxed))),
    // And what of that they did not spend.
    Measure::passes("saving", Unit::Pounds, Region, Scale::Sides, Mean, Last, |s, put| put(At::Region, paid(s, gets) - paid(s, taxed) - paid(s, spends))),
    Measure::new("saving_rate", Unit::Share, Region, Scale::Sides, Mean, Last, nothing).two("saving", "families_get", beside),
    Measure::new("saving_share", Unit::Share, Region, Scale::Sides, Mean, Last, nothing).two("saving", "output", beside),
    // What went out of the purses of all that is being built and mended: for materials, hands and carts.
    Measure::passes("investment", Unit::Pounds, Region, Scale::Ratio, Mean, Last, |s, put| put(At::Region, paid(s, builds))),
    Measure::new("investment_share", Unit::Share, Region, Scale::Even, Mean, Last, nothing).two("investment", "output", beside),
    // Houses on which work began in the last 365 days, in streets and among the fields.
    Measure::new("homes_begun", Unit::Count, Towns, Scale::Ratio, Last, Add, |s, put| {
        let mut many = vec![0.0; s.board.towns.len()];
        // Not what is only planned, nor what was given up again before anything of it stood.
        let begun = |p: &&board::ProjectLine| p.risen.is_some_and(|d| s.board.day - d < DAYS_IN_YEAR) && (p.state != ProjectState::GivenUp || p.has_walls());
        for p in s.board.projects.rows().iter().filter(begun) {
            if let ProjectWhat::Homes { count, .. } | ProjectWhat::Farmhouse { count, .. } = p.what && let Some(n) = many.get_mut(p.town.index()) { *n += count as f64; }
        }
        by_town(s, put, &many);
    }),
    // ------------------------------------------------------------ how far it has come
    // What a century is asked for: how much of the land is taken in, how many live off it and how many each of them feeds, how many live in towns
    // and work in works, and how much of what is known is put to use. What is built stands above.
    Measure::new("land_farmed", Unit::SquareKm, Towns, Scale::Ratio, Last, Add, |s, put| farmed_land(s, put)),
    Measure::new("land_farmed_share", Unit::Share, Region, Scale::Even, Last, Last, |s, put| {
        let (mut farmed, mut all) = (0i64, 0i64);
        for (_, t) in s.land.in_use().filter(|(_, t)| !t.is_water()) { (farmed, all) = (farmed + taken_in(t), all + t.area_m2); }
        if all > 0 { put(At::Region, (farmed as f64 / all as f64) as f32); }
    }),
    Measure::new("land_people", Unit::Count, Towns, Scale::Ratio, Last, Add, |s, put| {
        by_town(s, put, &by_place(s, |g| if g.lives_on == LivesOn::Land { heads(g) } else { 0.0 }));
    }),
    Measure::new("land_people_share", Unit::Share, Towns, Scale::Even, Last, Mean, nothing).two("land_people", "all_people", beside),
    // Of the hours that everybody works, those that go to fields, beasts and woods, for oneself or for hire. A count of those who live off the land counts names: they
    // spin and weave too, and who is called a farmer may be at the bench for half of the year.
    Measure::passes("land_hours", Unit::Hours, Towns, Scale::Ratio, Mean, Add, |s, put| {
        let at_work = by_place(s, |g| g.at_work as f64);
        towns(s, put, |t, _| s.board.living.get(t).filter(|l| l.works.all().is_some()).map(|l| at_work[t.index()] * l.works.all() * l.on_the_land as f64));
    }),
    Measure::new("land_hours_share", Unit::Share, Towns, Scale::Even, Mean, Mean, nothing).two("land_hours", "hours_worked", beside),
    // All who live here for each of those whose work is on the land, by hours, himself among them: one where all work is farm work.
    Measure::new("feeds", Unit::Ratio, Towns, Scale::Ratio, Mean, Mean, nothing).two("hours_worked", "land_hours", beside),
    Measure::new("town_share", Unit::Share, Towns, Scale::Even, Last, Mean, nothing).two("people", "all_people", beside),
    Measure::new("works_share", Unit::Share, Towns, Scale::Even, Mean, Mean, nothing).two("works_hands", "at_work", beside),
    // Ideas by which somebody works, lives or farms. How many are known at all is `ideas_anywhere`.
    Measure::new("ideas_used", Unit::Count, Region, Scale::Even, Last, Last, |s, put| put(At::Region, super::others::ideas_used(s) as f32)),
    // ------------------------------------------------------------ how unequal
    // Nought where all have the same, one where a single house has everything. Between groups, a head counted a head:
    // what goes on within a group nobody writes down.
    Measure::new("unequal_income", Unit::Ratio, Towns, Scale::Even, Mean, WeighedBy("all_people"), |s, put| {
        unequal(s, put, |_, g| g.income.iter().map(|x| x.to_f64().0).sum::<f64>() * heads(g));
    }),
    // Coin, savings and shares of firms. What ground and houses would fetch is on nobody's list.
    Measure::new("unequal_wealth", Unit::Ratio, Towns, Scale::Even, Last, WeighedBy("all_people"), |s, put| {
        let mut shares = vec![0.0f64; s.board.groups.len()];
        for f in s.board.firms.rows().iter().filter(|f| f.gone.is_none() && f.worth.is_some()) {
            let all: f64 = f.owners.iter().map(|o| o.1 as f64).sum();
            for (who, parts) in &f.owners {
                if let Party::Group(g) = who && let Some(sum) = shares.get_mut(g.index()) { *sum += f.worth.to_f64() * *parts as f64 / all.max(1.0); }
            }
        }
        unequal(s, put, |id, g| g.coin.to_f64() + shares[id.index()]);
    }),
];

/// Of a figure that is made of two others, or that is worked out with the year before, a sight by itself says nothing.
fn nothing<V>(_: &Sight, _: Put<V>) {}

/// Pounds of the day as pounds of the first day.
fn steady(pounds: Option<f32>, level: Option<f32>) -> Option<f32> { both(pounds, level).filter(|v| v.1 > 0.0).map(|(p, l)| p / l * 100.0) }
fn beside(much: Option<f32>, many: Option<f32>) -> Option<f32> { both(much, many).filter(|v| v.1 > 0.0).map(|(v, n)| v / n) }

fn heads(g: &GroupLine) -> f64 { (g.women + g.men + g.children) as f64 }

fn by_place(s: &Sight, of: impl Fn(&GroupLine) -> f64) -> Vec<f64> {
    let mut sums = vec![0.0; s.board.towns.len()];
    for g in s.board.groups_alive().map(|g| g.1) { if let Some(sum) = sums.get_mut(g.town.index()) { *sum += of(g); } }
    sums
}

/// Square metres of a tract that are ploughed, mown, grazed or planted by somebody who holds them. A common that everybody grazes is taken in by nobody yet.
fn taken_in(t: &Tract) -> i64 { t.held.iter().filter(|h| matches!(h.what, Use::Plough | Use::Meadow | Use::Pasture | Use::Orchard)).map(|h| h.m2).sum() }

/// By the town that each tract sells in; and what sells nowhere counts for the country all the same.
fn farmed_land(s: &Sight, put: Put) {
    const KM2: f64 = 1.0e6;
    let (mut sums, mut all) = (vec![0.0; s.board.towns.len()], 0.0);
    for (id, t) in s.land.in_use().filter(|(_, t)| !t.is_water()) {
        let km2 = taken_in(t) as f64 / KM2;
        all += km2;
        if let Some(sum) = s.board.tracts.get(id).and_then(|l| l.market).and_then(|m| sums.get_mut(m.index())) { *sum += km2; }
    }
    put(At::Region, all as f32);
    towns(s, put, |t, _| sums.get(t.index()).copied());
}

// ---------------------------------------------------------------- money

/// Coin is counted once a week, and on an evening before the first count there is nothing to say.
fn counted(s: &Sight) -> bool { s.board.lies.all() > 0.0 }

fn paper(s: &Sight) -> f64 { s.board.banks.rows().iter().map(|b| b.notes.to_f64()).sum() }

fn ready(s: &Sight) -> f64 { Whose::ALL.iter().filter(|w| **w != Whose::Banks).map(|w| s.board.lies[*w]).map(|l| l.coin.to_f64() + l.at_bank.to_f64()).sum() }

/// Added up over what was paid.
fn paid(s: &Sight, counts: impl Fn(&PaidLine) -> bool) -> ByYear<f32> { s.board.paid.iter().filter(|l| counts(l)).map(|l| l.coin.to_f64()).sum::<ByMonth<f64>>().a_year_of_thirties().kept() }

/// Is it another's after that? What somebody takes to the bank and fetches there stays his own, and so does what a bank lends and gets
/// back: it is no money before it goes out and none when it is in.
fn changes_hands(l: &PaidLine) -> bool {
    let of_banks = matches!(l.why, Why::Lent | Why::Repaid) && (l.from == Who::Banks || l.to == Who::Banks);
    !of_banks && !matches!(l.why, Why::Saved | Why::Drawn | Why::Moved | Why::ByHand | Why::Inherited)
}

/// Coin that comes or goes for good, and not because somebody saves, borrows, founds a house or dies.
fn for_good(why: Why) -> bool { !matches!(why, Why::Saved | Why::Drawn | Why::Lent | Why::Repaid | Why::Moved | Why::ByHand | Why::Inherited | Why::Founded | Why::WoundUp | Why::Called) }

fn folk(w: Who) -> bool { matches!(w, Who::People(_)) }
fn gets(l: &PaidLine) -> bool { folk(l.to) && !folk(l.from) && for_good(l.why) }
fn taxed(l: &PaidLine) -> bool { folk(l.from) && l.why == Why::Tax }
/// What is paid to somebody who builds for one is not spent but put into a house.
fn spends(l: &PaidLine) -> bool { folk(l.from) && !folk(l.to) && l.to != Who::Projects && l.why != Why::Tax && for_good(l.why) }
fn builds(l: &PaidLine) -> bool { l.from == Who::Projects && l.to != Who::Projects && for_good(l.why) }

// ---------------------------------------------------------------- works

/// More than so much of it runs: then the hands in it are those that the work needs. Where little runs its master sits there all the same,
/// and by him a shop would seem to want a hundred.
const RUNS_WELL: f32 = 0.5;

/// Hands that all plants have when all of them runs: those that are at work, those for which there would be work in a plant that stands ready,
/// and those for whom there would be in one that is shut. Town by town.
///
/// A row of small shops stands on one line, whose size is that of all of them together. Once it was taken as many times over as there were shops in it, and in
/// 1750, when nearly every works was such a row, forty shops counted for fifteen hundred.
fn hands_by_town(s: &Sight) -> Vec<[f64; 3]> {
    // A ruin could make nothing if somebody lit a fire in it.
    let shut = |w: &board::WorksLine| w.state == WorksState::Cold || w.how_many == 0;
    let all = || s.board.works.rows().iter().filter(|w| !matches!(w.state, WorksState::Gone | WorksState::Rising | WorksState::Derelict | WorksState::Homes));
    let size = |w: &board::WorksLine| w.size as f64;
    // Hands to each measure of size, for every kind of plant, when all of it runs.
    let mut full = vec![(0.0f64, 0.0f64); s.facts.builds.len()];
    for w in all().filter(|w| w.busy > RUNS_WELL) { if let Some(sum) = w.plant.and_then(|p| full.get_mut(p.index())) { *sum = (sum.0 + w.hands as f64, sum.1 + size(w) * w.busy as f64); } }
    let mut sums = vec![[0.0; 3]; s.board.towns.len()];
    for w in all() {
        // Of a kind that nowhere runs well, by the hands that are there.
        let could = w.plant.and_then(|p| full.get(p.index())).filter(|f| f.1 > 0.0).map_or(w.hands as f64, |(hands, runs)| hands / runs * size(w));
        let Some(sum) = sums.get_mut(w.town.index()) else { continue };
        if shut(w) { sum[2] += could; } else { (sum[0], sum[1]) = (sum[0] + could * w.busy as f64, sum[1] + could); }
    }
    sums
}

fn all_plants(sums: &[[f64; 3]]) -> [f64; 3] { sums.iter().fold([0.0; 3], |a, b| [a[0] + b[0], a[1] + b[1], a[2] + b[2]]) }

/// The same three for the whole country.
pub(crate) fn hands_of_plants(s: &Sight) -> [f64; 3] { all_plants(&hands_by_town(s)) }

/// A share out of the three.
fn plants(s: &Sight, put: Put, of: impl Fn([f64; 3]) -> (f64, f64)) {
    let sums = hands_by_town(s);
    let (part, whole) = of(all_plants(&sums));
    if whole > 0.0 { put(At::Region, (part / whole) as f32); }
    let sums: Vec<(f64, f64)> = sums.into_iter().map(of).collect();
    mean_by_town(s, put, &sums);
}

// ---------------------------------------------------------------- how unequal

/// The figure of Corrado Gini, for the country and for each town. `of` gives what a whole group has.
fn unequal(s: &Sight, put: Put, of: impl Fn(GroupId, &GroupLine) -> f64) {
    let mut all: Vec<(TownId, f64, f64)> = s
        .board
        .groups
        .iter()
        .filter(|(_, g)| g.gone.is_none() && heads(g) > 0.0)
        .map(|(id, g)| (g.town, heads(g), of(id, g).max(0.0)))
        .collect();
    // From the poorest to the richest, a head. In the order of their numbers where two have the same.
    all.sort_by(|a, b| (a.2 / a.1).total_cmp(&(b.2 / b.1)));
    if let Some(g) = gini(all.iter().map(|x| (x.1, x.2))) { put(At::Region, g as f32); }
    let mut of_town: Vec<Vec<(f64, f64)>> = vec![Vec::new(); s.board.towns.len()];
    for (t, n, has) in all { if let Some(list) = of_town.get_mut(t.index()) { list.push((n, has)); } }
    towns(s, put, |t, _| gini(of_town[t.index()].iter().copied()));
}

/// Twice the space between the line of even shares and that of the shares there are.
fn gini(from_the_poorest: impl Iterator<Item = (f64, f64)>) -> Option<f64> {
    let (mut heads, mut has, mut under) = (0.0, 0.0, 0.0);
    for (n, v) in from_the_poorest {
        under += n * (has + v / 2.0);
        heads += n;
        has += v;
    }
    (heads > 0.0 && has > 0.0).then(|| 1.0 - 2.0 * under / (heads * has))
}
