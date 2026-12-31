//! Whoever cannot buy bread goes to the overseer, and the parish makes up his loaf (design page 12, "Who is fed when they
//! cannot buy").
//!
//! Once a week the overseers of a town go round, each town's on a weekday of their own. They ask what the cheapest food costs that is
//! really to be had there, in such amounts as the poor need. They look into the purse and the larder of everybody who may lack
//! it, less what the landlord and the baker will fetch from that purse this week, and what is wanting to a week's bread they
//! bring on the same day. What it comes to is laid on the houses, the farmland and the
//! works of the town on that day too, by what these are worth in rent. So the rate for the poor is as high as the need of the week,
//! and falls again with it. Whoever is poor himself pays none of it, and nobody is left with less than a month's bread; what one cannot
//! pay falls on his neighbours.
//!
//! It was once worked out by the month from what somebody had earned in the last quarter, and paid out of the town's chest, which was mostly
//! empty: 23 pounds in two years for 40,000 people. Whoever fell got nothing, because he had earned something before he fell.
//!
//! The law says who is fed. Under the workhouse the old have their bread brought to them as before (in England three of four paupers were
//! never in a house, see [`ENTERS`]), and whoever could work has to go in: some do at once, and the others one after another as
//! the months of hunger go by. Whoever finds no bed there is fed at the door, for only a house can keep anybody off. Where the law feeds nobody the overseers do not go round. Then there are kin (`people`), the road to
//! another town, and begging, and the News says how many.

use crate::{State, council, given::*, laws::InForce, services::KINDS, sums};
use base::*;
use board::{Happening, Look, PoorLine, Thing, Tray, What};
use books::{Terms, Why};
use facts::Ware;
use serde::{Deserialize, Serialize};

/// What the overseers of one town know.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Poor {
    pub line: PoorLine,
    /// When the town last talked of each kind of it.
    pub told: [Option<Day>; TALKS],
}

/// What a town says of its poor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Talk { Fed, Short, StayOut, ByHead, Nobody }
const TALKS: usize = 5;

/// What was wanting to the bread of all who live in one way, in pounds of the last year: all of it, as a parish makes it up, and what a
/// workhouse would have given of it. Whoever asks what another law would have done asks this (`would`).
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Lacked { pub all: [f64; KINDS], pub in_house: [f64; KINDS] }

const WEEK: i32 = 7;

/// Somebody who cannot buy his bread this week: his purse, how many they are, pounds that are wanting, and how much of that the law
/// gives him; what he lives on, and how much a workhouse would give him.
struct Lacks { purse: PurseId, heads: f64, pounds: f64, given: f64, lives: usize, in_house: f64 }
/// Somebody who pays: his purse, what he has is worth in rent by the year, and how much he can spare.
struct Pays { purse: PurseId, worth: f64, spare: f64 }

pub(crate) fn today(s: &mut State, look: &Look, tray: &mut Tray, force: &InForce) {
    let towns = look.board.towns.len();
    s.poor.grow_to(towns, Poor::default());
    // Whose market is given up is counted with the town that he sells in now.
    for (t, p) in s.poor.iter_mut() { if look.board.towns.get(t).is_none_or(|l| l.gone.is_some()) { *p = Poor::default(); } }
    for n in s.lacked.all.iter_mut().chain(&mut s.lacked.in_house) { *n *= 1.0 - 1.0 / rate::YEAR; }
    let turns: Vec<bool> = (0..towns).map(|t| look.board.towns.get(TownId::new(t)).is_some_and(|l| l.gone.is_none() && look.day.of_week() == look.chance.who(l.key).why("the overseers go round").below(WEEK as u64) as i32)).collect();
    if !turns.contains(&true) { return; }
    let mut there: Vec<Vec<GroupId>> = vec![Vec::new(); towns];
    for (id, g) in look.board.groups_alive().filter(|(_, g)| g.gone.is_none()) { if turns.get(g.town.index()) == Some(&true) { there[g.town.index()].push(id); } }
    // What the works of each town stand on. Whoever owns them pays for it.
    let mut works: Vec<Vec<Pays>> = (0..towns).map(|_| Vec::new()).collect();
    for (id, f) in look.board.firms.iter().filter(|(_, f)| f.gone.is_none()) {
        for w in f.works.iter().filter_map(|w| look.board.works.get(*w)).filter(|w| turns.get(w.town.index()) == Some(&true)) {
            let Some(site) = w.site.and_then(|x| look.land.sites.get(x)).filter(|x| x.gone.is_none()) else { continue };
            let Some(purse) = crate::visits::pays_from(look, id) else { continue };
            let (here, worth) = (&mut works[w.town.index()], site.edge.area_m2() * look.board.towns[w.town].ground[1].to_f64().0);
            // For all that a firm has in this town it has one purse, and what lies there is counted once.
            match here.last_mut().filter(|p| p.purse == purse) { Some(p) => p.worth += worth, None => here.push(Pays { purse, worth, spare: look.books.can_pay(purse).to_f64() }) }
        }
    }
    let on_table = cost::eaten_at_home(look.facts);
    for (t, works) in works.into_iter().enumerate().filter(|(t, _)| turns[*t]) { goes_round(s, look, tray, force, TownId::new(t), &there[t], works, &on_table); }
}

#[allow(clippy::too_many_arguments)]
fn goes_round(s: &mut State, look: &Look, tray: &mut Tray, force: &InForce, t: TownId, groups: &[GroupId], mut pays: Vec<Pays>, on_table: &[f64]) {
    let there = council::there(s, look, t);
    let beds = s.councils.get(t).map_or(0.0, |c| c.shown.poor_beds as f64).clamp(0.0, 1.0);
    let offered = offered(look, t, on_table);
    let town: f64 = groups.iter().map(|g| sums::heads(&look.board.groups[*g])).sum();
    // By the cheapest there is first, and then by what as much of it costs as they lack all together.
    let cheapest = offered.first().map_or(s.poor[t].line.bread as f64, |o| o.0);
    if cheapest <= 0.0 { return; }
    let first = asks(look, force, t, groups, &there, beds, cheapest, on_table);
    let bread = costs(&offered, first.lack).unwrap_or(cheapest);
    let round = if bread > cheapest { asks(look, force, t, groups, &there, beds, bread, on_table) } else { first };
    let list = round.poor;
    for l in &list {
        s.lacked.all[l.lives] += l.pounds;
        s.lacked.in_house[l.lives] += l.pounds * l.in_house;
    }
    let need: f64 = list.iter().map(|l| l.pounds * l.given).sum();
    let mut line = PoorLine { bread: bread as f32, lacks: list.iter().map(|l| l.heads).sum::<f64>() as f32, ..PoorLine::default() };
    let chest = s.councils.get(t).filter(|c| c.stands).and_then(|c| c.hall.purse);
    if let (Some(chest), true) = (chest, need > 0.0) {
        pays.extend(round.pays);
        if let Some(purse) = look.books.purses_of(Party::Farms(t)).first() {
            pays.push(Pays { purse: *purse, worth: council::great_farm(s, look, t), spare: look.books.can_pay(*purse).to_f64() });
        }
        pays.retain(|p| p.worth > 0.0 && p.spare > 0.0);
        let (rate, comes) = laid(look, &pays, need);
        let share = (comes / need).min(1.0);
        let me = Party::Council(t);
        for p in &pays { s.slips.pay(tray, look.day, me, [p.purse, chest], pays_at(look, p, rate), Why::Tax, 0.0); }
        // The council sets its own rate by how much comes in of all that is asked for at its doors, and this is asked for as well.
        if let Some(c) = s.councils.get_mut(t) { c.hall.asks += comes; }
        for l in &list { s.slips.pay(tray, look.day, me, [chest, l.purse], l.pounds * l.given * share, Why::Relief, 0.0); }
        line.rate = sums::brings(look, rate) as f32;
        line.fed = list.iter().map(|l| l.heads * l.given * share).sum::<f64>() as f32;
        line.gives = ByWeek::of(need * share).kept();
    }
    let asks: f64 = list.iter().map(|l| l.heads * l.given).sum();
    tells(&mut s.poor[t], look, tray, force.relief_to, chest.is_some(), t, line, [asks, town]);
    s.poor[t].line = line;
}

/// What the overseers find on their way: who lacks bread, who can pay for it, and million kilocalories that are lacking.
#[derive(Default)]
struct Round { poor: Vec<Lacks>, pays: Vec<Pays>, lack: f64 }

/// From door to door, when a million kilocalories cost so much and there are beds for such a part of those who would go in.
#[allow(clippy::too_many_arguments)]
fn asks(look: &Look, force: &InForce, t: TownId, groups: &[GroupId], there: &sums::There, beds: f64, bread: f64, on_table: &[f64]) -> Round {
    let mut out = Round::default();
    let Some(want) = look.facts.want("food").map(|w| &look.facts.wants[w]) else { return out };
    for id in groups {
        let g = &look.board.groups[*id];
        let Some(purse) = look.books.purse_at(Party::Group(*id), t) else { continue };
        let (hungry, coin) = (g.hungry_months > 0.0, look.books.can_pay(purse).to_f64());
        let mouths = (g.women + g.men) as f64 + g.children as f64 * want.young;
        let eats = want.least * mouths / rate::WEEKS_IN_YEAR;
        // The law's part of a bare living is reckoned for a usual year. In a dear one the bread alone costs more, and nobody
        // is fed by a part of a loaf.
        let law = if hungry && matches!(force.relief_to, 1 | 2) { force.relief * there.bare * mouths / rate::WEEKS_IN_YEAR } else { 0.0 };
        let needs = (eats * bread).max(law);
        // Whoever is well has his wages at the end of the week. On whoever is not they have been too little.
        let comes = if hungry { 0.0 } else { g.income[..RELIEF].iter().map(|i| i.at_least_none().to_f64().0).sum::<f64>() * sums::heads(g) / rate::WEEKS_IN_YEAR };
        // An overseer who finds a family thin orders the week's bread. What they have in the house and in the purse has not kept them
        // fed, whatever it comes to on paper, unless it is a month's bread and more: that is nobody whom his neighbours feed.
        let thin = hungry && coin < eats * bread * look.given(&LEFT_WEEKS);
        // The landlord and the baker come for theirs before he can buy anything.
        let lacks = if thin { needs } else { needs - (coin + comes - soon_gone(look, *id, on_table)).max(0.0) };
        let at_home = if lacks > 0.0 && !thin { (larder(look, *id, on_table) - g.at_bench as f64).clamp(0.0, eats) } else { 0.0 };
        if lacks > at_home * bread {
            out.lack += eats - at_home;
            out.poor.push(Lacks { purse, heads: sums::heads(g), pounds: lacks - at_home * bread, given: given(look, g, force.relief_to, beds), lives: g.lives_on as usize, in_house: given(look, g, 2, 1.0) });
        } else if !hungry {
            // The collector passes by a door behind which people starve.
            let field = look.board.holds(*id).map_or(0.0, |h| h.ha.max(0.0) as f64);
            out.pays.push(Pays { purse, worth: sums::worth_of(sums::rooms_at(g), there.rents) + field * there.hectare, spare: coin - eats * bread * look.given(&LEFT_WEEKS) });
        }
    }
    out
}

/// Pounds that somebody has to pay within the week for his roof, and for what he has eaten on the slate.
fn soon_gone(look: &Look, id: GroupId, on_table: &[f64]) -> f64 {
    look.books.owes(Party::Group(id)).into_iter().map(|d| look.books.deal(d)).map(|d| match &d.terms {
        Terms::Lease { .. } => d.behind.to_f64() + d.a_year().0 / rate::WEEKS_IN_YEAR,
        Terms::Trust { owed, good, .. } if on_table[good.index()] > 0.0 && (d.missed > 0 || d.until.is_some_and(|u| u - look.day <= WEEK)) => owed.to_f64(),
        _ => 0.0,
    }).sum()
}

/// The place of relief among what somebody lives on ([`board::GroupLine::income`]).
const RELIEF: usize = 4;

/// What the law (`by`, [`InForce::relief_to`]) gives of all that is wanting to him.
fn given(look: &Look, g: &board::GroupLine, by: u8, beds: f64) -> f64 {
    match by {
        1 => 1.0,
        2 => {
            let old = sums::older(g, look.given(&OLD_AT)) / ((g.women + g.men) as f64).max(1.0);
            let goes_in = 1.0 - maths::pow(1.0 - look.given(&ENTERS).clamp(0.0, 1.0), 1.0 + g.hungry_months.max(0.0) as f64);
            old + (1.0 - old) * (1.0 - beds * (1.0 - goes_in))
        }
        _ => 0.0,
    }
}

/// Million kilocalories in the larder of a group, with what lies there for its benches, and what comes into it this week out of its ricks. A sheaf is no bread before it is threshed, and the
/// flails go all winter: whoever had a week's bread in his rick and nothing in the house was once passed by week after week, and starved.
fn larder(look: &Look, id: GroupId, on_table: &[f64]) -> f64 {
    let there: f64 = look.books.stores_of(Party::Group(id)).into_iter().flat_map(|s| look.books.store(s).goods.iter()).map(|(g, a)| a.to_f64() * on_table[g.index()]).sum();
    there + look.board.holds(id).map_or(0.0, |h| h.threshed.at_least_none().to_f64().0)
}

/// What there was to eat at the last market of a town that somebody can live on who has nothing but a fire: pounds for a million
/// kilocalories and how many of them, the cheapest first.
fn offered(look: &Look, t: TownId, on_table: &[f64]) -> Vec<(f64, f64)> {
    let mut out: Vec<(f64, f64)> = look.facts.goods.iter().filter(|(g, good)| on_table[g.index()] > 0.0 && good.needs_at_home.is_empty() && good.at_most >= 1.0).filter_map(|(g, _)| {
        let line = crate::ware(look, t, look.facts.ware(Ware::Good(g)))?;
        let price = line.price.or(line.next).filter(|p| p.0 > 0)?.to_f64() / on_table[g.index()];
        Some((price, line.offered.a_week().0 * on_table[g.index()])).filter(|x| x.1 > 0.0)
    }).collect();
    out.sort_by(|a, b| a.0.total_cmp(&b.0).then(b.1.total_cmp(&a.1)));
    out
}

/// Pounds for each of so many million kilocalories, taken from the cheapest up. Where there is less, by what the last of it costs.
fn costs(offered: &[(f64, f64)], many: f64) -> Option<f64> {
    let last = offered.last()?.0;
    if many <= 0.0 { return offered.first().map(|o| o.0); }
    let (mut left, mut pounds) = (many, 0.0);
    for (price, there) in offered {
        let takes = there.min(left);
        (left, pounds) = (left - takes, pounds + takes * price);
        if left <= 0.0 { break; }
    }
    Some((pounds + left * last) / many)
}

/// What one of them pays this week at a rate.
fn pays_at(look: &Look, p: &Pays, rate: f64) -> f64 { (sums::brings(look, rate) * p.worth / rate::WEEKS_IN_YEAR).min(p.spare).max(0.0) }

/// How high the rate has to be so that so much comes in this week, and what does. No higher than the height at which a rate brings in
/// most, since from there on more of it stays away than is added.
fn laid(look: &Look, pays: &[Pays], need: f64) -> (f64, f64) {
    let comes = |rate: f64| pays.iter().map(|p| pays_at(look, p, rate)).sum::<f64>();
    let top = sums::level(look, &[sums::Laid::new(1.0, 1.0)], f64::MAX);
    let all = comes(top);
    if all <= need { return (top, all); }
    let (mut low, mut high) = (0.0, top);
    for _ in 0..24 {
        let middle = 0.5 * (low + high);
        if comes(middle) >= need { high = middle } else { low = middle }
    }
    (high, comes(high))
}

/// The town talks of its poor when they are many, or when many are not fed, once in a year for each. Does the law have them
/// fed (`by`, [`InForce::relief_to`]), and is there a council that could lay a rate for it? `asks` are those who take what the law gives, and go into the house for
/// it where they have to.
#[allow(clippy::too_many_arguments)]
fn tells(p: &mut Poor, look: &Look, tray: &mut Tray, by: u8, council: bool, t: TownId, line: PoorLine, [asks, town]: [f64; 2]) {
    let many = look.given(&POOR_TOLD) * town;
    let (lacks, fed) = (line.lacks as f64, line.fed as f64);
    let (talk, heads) = match by {
        1 | 2 if !council => (Talk::Short, lacks),
        1 | 2 if asks - fed > many => (Talk::Short, asks - fed),
        1 | 2 if lacks - asks > many => (Talk::StayOut, lacks - asks),
        1 | 2 => (Talk::Fed, fed),
        3 => (Talk::ByHead, lacks),
        _ => (Talk::Nobody, lacks),
    };
    if heads <= many { return; }
    let told = &mut p.told[talk as usize];
    if told.is_some_and(|day| look.day - day < calendar::DAYS_IN_YEAR) { return; }
    *told = Some(look.day);
    let people = Arg::Number(heads.round(), Unit::Count);
    let (said, because) = match talk {
        Talk::Fed => (Said::new("state.poor.fed").with(Arg::Town(t)).with(people).with(Arg::Number(line.rate as f64, Unit::Share)), "state.because.no_bread"),
        Talk::Short => (Said::new("state.poor.short").with(Arg::Town(t)).with(people), if council { "state.because.no_rate_enough" } else { "state.because.no_council" }),
        Talk::StayOut => (Said::new("state.poor.stay_out").with(Arg::Town(t)).with(people), "state.because.workhouse"),
        Talk::ByHead => (Said::new("state.poor.by_head").with(Arg::Town(t)).with(people), "state.because.by_head"),
        Talk::Nobody => (Said::new("state.poor.nobody").with(Arg::Town(t)).with(people), "state.because.no_relief"),
    };
    tray.tell(Happening {
        day: look.day,
        what: What::Hunger,
        of: vec![Thing::Town(t)],
        at: look.board.towns.get(t).map(|l| l.middle),
        said,
        because: Some(Said::new(because)),
        weight: 0.4 + 4.0 * (heads / town.max(1.0)) as f32,
    });
}
