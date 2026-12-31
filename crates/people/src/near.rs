//! Where somebody has his work, and so where he would have his room.
//!
//! A clerk of the council, a merchant's carter and the hands of a mill by the bridge have their work in the town, and a
//! farmhand, a miner and a ploughman theirs out on the land. A weaver, a widow and somebody who lives from rents can do what they do
//! in one as well as in the other. On foot nobody goes twenty kilometres to work every morning ([`Way`]), so the first look for a room
//! in the streets, the second in the lanes, and the third where it is cheaper to live, with the ways to market, the garden and the sicknesses of
//! the streets in the sum ([`Choice`]). Both have a rent of their own. It makes no difference whether somebody has a house of his own in the other of the two:
//! he takes a room by his work, and lets the house ([`crate::roofs::moves_to_work`]).
//!
//! That is what makes a town: work that is only there. If there is more of it, rooms in the streets are asked for and get dear, weavers move out
//! to a village and landlords build; if a mill closes, its hands take a room elsewhere when they have found work there. Nobody
//! changes house for a job of some weeks, so what counts is where the work has been for some months.
//!
//! Where one gets further in an hour than on foot, a part of the villages is as good as the town, and in the end all of them are
//! (`TownLine::near`).

use crate::given::*;
use crate::group::Group;
use crate::town::{Ctx, Town};
use crate::working;
use base::*;
use board::{LivesOn, Look};
use books::Terms;

/// The streets of the town, and the lanes out on its land.
pub(crate) const PLACES: [usize; 2] = [IN_TOWN, ON_THE_LAND];
pub(crate) const IN_TOWN: usize = 0;
pub(crate) const ON_THE_LAND: usize = 1;

/// Is it a lane of a village, or a street of the town?
pub(crate) fn place_of(look: &Look, street: StreetId) -> usize { if look.board.rooms_of(street) == facts::RoomKind::Lane { ON_THE_LAND } else { IN_TOWN } }

/// What somebody who looks for a room goes by: the last market, and where nobody took one there, what was asked, or the mean of three years.
pub(crate) fn asked(line: &board::WareLine) -> Option<Price> { line.price.or(line.next).or(line.slow) }

/// The part of a group's people who have their work in the town, and the part who have it out on its land, by the promises in the books
/// as they stand today.
///
/// A smith finds enough to do in one village and stays there. Of doctors, printers and clockmakers there are fewer than villages, since none of these
/// keeps one by itself: they sit where the people of all of them come on market day.
pub(crate) fn works_at(ctx: &Ctx, town: &Town, g: &Group) -> [f64; 2] {
    if g.kind.lives == LivesOn::Land { return [0.0, 1.0]; }
    let (look, books) = (&ctx.look, ctx.look.books);
    // How much of whoever pays them is out there. None for a small workshop: that is where those live who work in it.
    let works = |w: WorksId| look.board.works.get(w).filter(|w| w.site.is_some()).map(|_| look.board.out_there(Party::Works(w), look.land));
    let place = |who: Party| match who {
        Party::Works(w) => works(w),
        Party::Firm(f) => {
            let all: Vec<f64> = look.board.firms.get(f).map_or(Vec::new(), |f| f.works.iter().filter_map(|w| works(*w)).collect());
            (!all.is_empty()).then(|| all.iter().sum::<f64>() / all.len() as f64)
        }
        _ => Some(look.board.out_there(who, look.land)),
    };
    let serves = g.kind.trade.is_some() && g.kind.trade == ctx.kit.serves;
    let (mut hours, mut owns, mut all_owned) = ([0.0f64; 2], [0.0f64; 2], 0.0);
    for id in books.is_owed(g.party()) {
        let d = books.deal(id);
        if d.ended.is_some() { continue; }
        match d.terms {
            // Servants sleep where they serve. Whoever is at work in another town for some weeks has his home here all the same.
            Terms::Job { .. } if serves && matches!(d.from, Party::Group(_)) => {}
            Terms::Job { .. } if books.get_purse(d.from_purse).is_none_or(|p| p.home != g.kind.town) => {}
            Terms::Job { hours_a_day, .. } => if let Some(out) = place(d.from) {
                let n = hours_a_day.to_f64();
                hours = [hours[0] + n * (1.0 - out), hours[1] + n * out];
            },
            // A master lives by his works, a merchant by his store, and whose the great farm is out on it. (By the parts as they are written, which
            // are a thousand of a merchant's house and some hundreds of a farm.)
            Terms::Owned { of: of @ (Party::Firm(_) | Party::Works(_) | Party::Merchant(_) | Party::Bank(_) | Party::Farms(_)), parts } if g.kind.lives == LivesOn::Business => {
                let n = parts as f64;
                all_owned += n;
                if let Some(out) = place(of) { owns = [owns[0] + n * (1.0 - out), owns[1] + n * out]; }
            }
            _ => {}
        }
    }
    let on_ground: f64 = g.on_ground().iter().sum();
    hours[1] += on_ground;
    if all_owned > 0.0 { return owns.map(|n| n / all_owned); }
    // The family goes with whoever has learnt its trade; where nobody has, by all that they do. Hours that he has at a bench of his own, or has no
    // work for, hold him nowhere: a widow digs a garden, and could dig one elsewhere.
    let theirs = if g.sums.able.own > 0.0 { g.sums.able.own } else { g.sums.able.other } as f64;
    let of = theirs.max(hours[0] + hours[1]).max(1e-9);
    let [inside, outside] = hours.map(|h| h / of);
    let villages = look.board.towns.get(town.id).map_or(0, |t| t.villages) as f64;
    let rare = g.kind.trade.filter(|_| villages > 0.0 && !serves).and_then(|t| town.trades.get(t.index())).map_or(0.0, |t| (1.0 - t.hands / town.times.day_hours.max(1.0) / villages).max(0.0));
    [inside + (1.0 - inside - outside).max(0.0) * rare, outside]
}

/// The part of a group's people who sleep in the streets of the town, if that is so large a part of its own rooms. Those who live in are where
/// the houses are in which they serve.
pub(crate) fn with_masters(ctx: &Ctx, g: &Group, rooms: f64) -> f64 {
    let serves = crate::servants::live_in(ctx, g);
    if serves <= 0.0 { return rooms; }
    let (mut hours, mut inside) = (0.0, 0.0);
    for d in ctx.look.books.is_owed(g.party()).into_iter().map(|d| ctx.look.books.deal(d)).filter(|d| d.ended.is_none()) {
        let (Party::Group(of), Terms::Job { hours_a_day, .. }) = (d.from, &d.terms) else { continue };
        let n = hours_a_day.to_f64();
        (hours, inside) = (hours + n, inside + n * ctx.look.board.groups.get(of).map_or(0.0, |l| l.inside as f64));
    }
    maths::lerp(rooms, inside / hours.max(1e-9), serves)
}

/// Once a week: where the work of a group has been these last months.
pub(crate) fn week(ctx: &Ctx, town: &Town, g: &mut Group) {
    let now = works_at(ctx, town, g);
    // Those who have only just come here go by what they have found so far.
    let weeks = ctx.given(&MOVES_FOR_WORK_WEEKS).min(1.0 + (ctx.day - g.days.since).max(0) as f64 / 7.0);
    let part = (1.0 / weeks) as f32;
    for (x, now) in g.means.near.iter_mut().zip(now) { *x += (now as f32 - *x) * part; }
}

/// What it takes to have one's work in the one of the two places and one's bed in the other, too far off for a walk every morning.
///
/// Whoever has five kilometres to go walks them twice a day. Whoever has twenty takes a bed there for the week and goes home on Saturday. He does what costs him
/// less, and either costs him something.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Way {
    /// Hours of each working day that he is on the road, and pounds a year that they and the bed are worth, for each hand.
    pub hours: f64,
    pub pounds: f64,
}

impl Way {
    /// `km` is how far they are apart by road, and `bed` pounds a year for one.
    pub fn of(ctx: &Ctx, town: &Town, km: f64, bed: f64) -> Way {
        let kmh = ctx.look.board.living.get(town.id).map_or(0.0, |l| l.about.kmh as f64).max(ctx.given(&cost::WALKS_KMH));
        let hour = working::common_hour(ctx, town) * ctx.given(&cost::HOUR_WALKING);
        let day = 2.0 * km / kmh;
        let (daily, weekly) = (day, day / books::WORKING_DAYS as f64);
        let [on_foot, lodges] = [daily, weekly].map(|h| h * cost::WORK_DAYS * hour);
        if on_foot <= lodges + bed { Way { hours: daily, pounds: on_foot } } else { Way { hours: weekly, pounds: lodges + bed } }
    }

    /// Between the town and the usual village on its land.
    pub fn out_there(ctx: &Ctx, town: &Town) -> Way {
        let bed = town.shelf.rents[IN_TOWN].a_year().0 / ctx.given(&TAKES_IN);
        ctx.look.board.towns.get(town.id).map_or(Way::default(), |t| Way::of(ctx, town, t.way_km as f64, bed))
    }
}

/// The part of a group's people who have their work in the one place and their bed in the other, and could not walk there and home again in a day.
pub(crate) fn far_from_work(look: &Look, town: TownId, g: &Group) -> f64 {
    let near = look.board.towns.get(town).map_or(0.0, |t| t.near.clamp(0.0, 1.0)) as f64;
    let (inside, [town, land]) = (g.means.inside as f64, g.means.near.map(|n| n as f64));
    ((town - inside).max(0.0) + (land - (1.0 - inside)).max(0.0)) * (1.0 - near)
}

/// What somebody who looks for a room weighs beside the rents: pounds a year for each of his rooms.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Choice {
    /// What it costs him to live in the lanes: his ways to market and those of the carrier who comes out from there, and what the usual house there takes more to
    /// warm than one in the streets, less what its garden gives (`TownLine::walk`).
    pub lanes: f64,
    /// What it costs him to live in the streets: people are buried there who would have lived on the land.
    pub streets: f64,
    /// The part of the lanes from which one gets to work in the town and home again in a day; and so large a part of the fields can be worked from the town.
    pub near: f64,
    /// What it costs whoever sleeps in the one and works in the other, where that is too far.
    pub way: f64,
}

impl Choice {
    /// How a group weighs them that would have so many rooms, and pays the carrier so much for each of them out there.
    pub fn of(ctx: &Ctx, town: &Town, g: &Group, rooms: f64, carrier: f64) -> Choice {
        let Some(t) = ctx.look.board.towns.get(town.id) else { return Choice::default() };
        let rooms = rooms.max(1.0);
        Choice {
            lanes: t.walk.to_f64().0 + carrier,
            streets: dies_sooner(&ctx.look, town.id) * ctx.given(&DEATHS_SHUNNED) * g.yearly() / rooms,
            near: t.near.clamp(0.0, 1.0) as f64,
            way: Way::out_there(ctx, town).pounds * g.sums.able.hands as f64 / rooms,
        }
    }

    /// The part of a group's rooms that it would have in the streets of the town, if a room costs so many pounds a year there and so many in
    /// the lanes.
    ///
    /// Whoever has his work in one of the two would have to come from the other every week. Whoever is bound to neither goes where it costs him less to live, everything
    /// counted. Families differ in what they like, so not all of them do the same (a logit; D. McFadden 1978, "Modelling the choice of
    /// residential location"). How many rooms there are of each kind does not come into it: where people would rather live than rooms can be had they get dear, and
    /// whoever has coin builds there (`towns`, `purses`).
    pub fn in_town(&self, givens: &Givens, works_at: [f32; 2], rents: [f64; 2]) -> f64 {
        let costs = [rents[IN_TOWN] + self.streets, rents[ON_THE_LAND] + self.lanes];
        // By the lesser of the two rents: whatever is asked in the one, nobody likes it so much the better.
        let unlike = rents[IN_TOWN].min(rents[ON_THE_LAND]).max(1e-6) * givens.get(&STREETS_OR_LANES);
        // Those few lanes that are near have no more rooms than they have.
        let way = -unlike * maths::ln((self.near + (1.0 - self.near) * maths::exp(-self.way / unlike)).max(1e-12));
        let rather = |a: f64, b: f64| 1.0 / (1.0 + maths::exp(((a - b) / unlike).clamp(-20.0, 20.0)));
        let [town, land] = works_at.map(|n| n.clamp(0.0, 1.0) as f64);
        let [streets, lanes] = costs;
        (town * rather(streets, lanes + way) + land * rather(streets + way, lanes) + (1.0 - town - land).max(0.0) * rather(streets, lanes)).clamp(0.0, 1.0)
    }
}

/// How many more of those who live in the streets of a town die in a year than of those who live on its land, as a share of them: the parson counts his burials, and everybody
/// knows of which parish they were.
fn dies_sooner(look: &Look, town: TownId) -> f64 {
    let (Some(l), Some(t)) = (look.board.living.get(town), look.board.towns.get(town)) else { return 0.0 };
    let (streets, all) = (l.in_streets[1].to_f64().0, l.in_a_year[1].to_f64().0);
    // Of a handful of houses nobody can say.
    const SOME: f64 = 20.0;
    if streets < SOME || t.people == 0 || t.country == 0 { return 0.0; }
    (streets / t.people as f64 - (all - streets).max(0.0) / t.country as f64).max(0.0)
}
