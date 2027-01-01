//! A roof of one's own (design pages 8, 9, 14 and 17).
//!
//! Most people rent, by the room ([`crate::rooms`]). But whoever holds ground lives on it, in the house
//! that goes with it; whoever clears a field beyond the last house has to put one up himself; and in a
//! street a cottager may own his cottage and a master the house over his shop. A group keeps count of the
//! rooms of both kinds that are its own ([`Roofs`]): those **on the farms**, which stand in the land's book
//! as the farmers' of the town, like the fields, and those **in the streets**, where the book has the
//! group's name on them.
//!
//! # Putting one up
//!
//! `towns` says what can be built out of what lies on the ground where houses are lacking, and how many
//! hours it takes (`Board::cabins`). A family without a roof gives most of its days to one until it
//! stands: neighbours raise one cabin after the other, so some of them are under a roof in the first week.
//! Whoever has one thinks once a year whether a room more, or one that costs no rent, is worth the weeks
//! it takes. The sum is the same for all of them, for one room and one year: the hours at what an hour is
//! worth to them, and the coin, spread over the years it stands at their own patience; what keeps it up;
//! and what it is colder; beside the rent and what it is worth to them not to be put out in a bad year.
//!
//! # Buying one
//!
//! In a street a family buys the house it lives in, or one that stands empty, when a landlord would sell
//! (`Board::houses_for_sale`), and weighs it in the same way. A part is paid on the day and the rest stands on
//! the house, owed to whoever sold it ([`Mortgage`]). Whoever pays nothing for a year loses the house. In need
//! people borrow on the one they have ([`borrow_on_them`]).
//!
//! # Without one
//!
//! In one room no more can lie down than lay in one. Those who are over find a corner with others,
//! as long as anybody has one. The rest have no roof. Their fire warms the sky, a fever finds them
//! sooner, and in a frost they die of it ([`crate::dying`]). So nobody goes out to clear ground so late in
//! the year that no house would stand by the winter ([`in_time`]), and whoever has none by then goes back
//! to where rooms are to be had ([`crate::moving`]).

use crate::TAG_ROOMS;
use crate::given::*;
use crate::group::Group;
use crate::near::{IN_TOWN, ON_THE_LAND};
use crate::purse::units;
use crate::town::{Ctx, Out, Town};
use base::*;
use board::{CabinLine, Call, HouseLine, LivesOn, Thing, Tray, What};
use books::{BookAct, Deal, Leased, Pledge, Terms, Why};
use land::GroundAct;
use market::Bid;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Houses that are a group's own, and the one that it is putting up.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Roofs {
    /// Rooms on the farms and in the streets of its town, and of how many hearths they are the house.
    pub farm: [f32; 2],
    pub street: [f32; 2],
    /// Which house it is putting up, how many rooms more it means to have, hours of a working day that it
    /// gives to them, and hours that lie in the walls so far.
    pub builds: Option<BuildId>,
    pub wants: f32,
    pub raises: f32,
    pub put_in: f32,
    /// Those of the hours a day in `raises` that only keep up the houses they have.
    pub mends: f32,
    /// Houses that they would have of a mason and a joiner, and since when these are at work on some of them.
    pub of_masons: f32,
    pub ordered: Option<Day>,
    /// The part of its people who sleep in the house that they serve in.
    pub serves: f32,
    /// People who sleep in a corner of somebody else's house, those who have no roof at all, and since
    /// when some of them have had none.
    pub lodged: f32,
    pub out: f32,
    pub since: Option<Day>,
    /// Pounds a year that have to be paid on what stands on their houses, and what they are behind with.
    pub pays_off: f32,
}

impl Roofs {
    pub fn rooms(&self) -> f32 { self.farm[0] + self.street[0] }
    /// And so many hearths have one of them for their home.
    fn houses(&self) -> f64 { (self.farm[1] + self.street[1]) as f64 }
    /// So large a part of the houses goes along with its people, or stays. Both go on with the house that they were putting up, with what they
    /// have ordered, and with where they sleep.
    pub fn keeps_part(&mut self, by: f32) {
        let Roofs { farm, street, wants, raises, put_in, mends, of_masons, lodged, out, pays_off, builds: _, ordered: _, serves: _, since: _ } = self;
        for x in farm.iter_mut().chain(street).chain([wants, of_masons, pays_off, raises, mends, put_in, lodged, out]) { *x *= by; }
    }
    /// They go on with one house, whichever of them had begun one. How many of all of them live with a master is asked in their next week.
    pub fn joins(&mut self, theirs: &Roofs) {
        let Roofs { farm, street, wants, raises, put_in, mends, of_masons, lodged, out, pays_off, builds, ordered, since, serves: _ } = self;
        let t = theirs;
        for (x, y) in farm.iter_mut().zip(t.farm).chain(street.iter_mut().zip(t.street)) { *x += y; }
        for (x, y) in [(wants, t.wants), (of_masons, t.of_masons), (pays_off, t.pays_off), (raises, t.raises), (mends, t.mends), (put_in, t.put_in), (lodged, t.lodged), (out, t.out)] { *x += y; }
        *builds = builds.or(t.builds);
        *ordered = ordered.or(t.ordered);
        *since = match (*since, t.since) { (Some(a), Some(b)) => Some(a.min(b)), (a, b) => a.or(b) };
    }
    /// The farm goes to those who come after, and as large a part of the houses on it.
    pub fn farm_goes(&mut self, share: f32) -> [f32; 2] {
        let goes = self.farm.map(|x| x * share.clamp(0.0, 1.0));
        for (x, y) in self.farm.iter_mut().zip(goes) { *x -= y; }
        goes
    }
}

/// What a town knows of the houses on its farms and of those who have none.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Farms {
    /// Rooms that were put up these last days and are not on the board yet.
    recent: Vec<(Day, f32)>,
    /// Houses in the streets that were bought today and still stand in the land's book as they did before.
    bought: Vec<(Day, StreetId, land::Row, u32)>,
    /// Rooms on the farms in which nobody lives.
    pub open: f32,
    /// Days on which there have been fewer than people said they live in.
    over: u8,
    /// Of those who find no place in their own rooms, the part who find one with others.
    pub lodging: f32,
    /// When people without a roof were last talked of.
    told: Option<Day>,
}

impl Farms {
    /// How many of these houses a family has bought today.
    fn sold(&self, street: StreetId, row: land::Row) -> u32 { self.bought.iter().filter(|b| b.1 == street && b.2 == row).map(|b| b.3).sum() }
    /// Rooms of a street in which nobody lives this morning, less those of houses that were bought there today.
    fn free(&self, ctx: &Ctx, street: StreetId) -> f64 {
        cost::not_let(&ctx.look, street) - self.bought.iter().filter(|b| b.1 == street).map(|b| b.3 as f64 * cost::rooms_in(ctx.look.facts, b.2.build, b.2.storeys)).sum::<f64>()
    }
}

impl Group {
    /// The part of its people who sleep under a roof.
    pub fn roofed(&self) -> f64 { 1.0 - (self.sums.roofs.out as f64 / (self.heads() as f64).max(1.0)).clamp(0.0, 1.0) }
}

/// Of the hearths of a group, the part that has no house of its own.
pub(crate) fn tenants(g: &Group) -> f64 { (1.0 - (g.sums.roofs.farm[1] + g.sums.roofs.street[1]) as f64 / g.hearths().max(1e-6)).max(0.0) }

/// Of the hearths of a group, the part that has a house of its own in the streets, and the part that has it in a lane or on a farm.
fn owners(ctx: &Ctx, g: &Group) -> [f64; 2] {
    let [_, _, inside] = ctx.look.board.at_home.get(g.id).copied().unwrap_or_default();
    let streets = (inside / g.sums.roofs.street[0].max(1e-6)).clamp(0.0, 1.0) as f64;
    let part = 1.0 / (g.hearths().max(1e-6)).max((g.sums.roofs.farm[1] + g.sums.roofs.street[1]) as f64);
    [g.sums.roofs.street[1] as f64 * streets * part, (g.sums.roofs.street[1] as f64 * (1.0 - streets) + g.sums.roofs.farm[1] as f64) * part]
}

/// Of the hearths of a group, the part that has a house of its own in the one place and has had its work in the other for some months: those who should have a room in the streets, and those
/// who should have one in the lanes. A clothier whose cottage is in a village and whose work has come to be in the town takes a room there and lets the cottage.
pub(crate) fn moves_to_work(ctx: &Ctx, g: &Group) -> [f64; 2] {
    let [streets, lanes] = owners(ctx, g);
    [lanes * g.means.near[IN_TOWN] as f64, streets * g.means.near[ON_THE_LAND] as f64]
}

/// Whoever has taken a room by his work leaves the house that he has elsewhere, and from then on it is let or sold like any other. One family has one home: as many houses go as there
/// are more of them, with the rooms that others of the group rent, than families.
fn leaves_his_house(ctx: &Ctx, town: TownId, g: &Group, homes: f64, tray: &mut Tray) {
    if g.sums.roofs.street[1] < 1.0 || !ctx.luck(g.key, "lets the house he has left").happens(1.0 / 4.0) { return; }
    let Some(room) = ctx.kit.room else { return };
    let each = (g.sums.wants[room].plan as f64 / homes.max(1e-6)).max(0.2);
    let rent = g.sums.leased.map(|n| n as f64 / each);
    let mut over = (g.sums.roofs.houses() + rent[0] + rent[1] - homes).max(0.0).floor() as u32;
    for (here, theirs) in [IN_TOWN, ON_THE_LAND].into_iter().zip(rent) {
        let mut moved = over.min(theirs.min(homes * g.means.near[here] as f64) as u32);
        if moved == 0 { continue; }
        for (street, h) in own_rows(ctx, town, g).into_iter().filter(|x| crate::near::place_of(&ctx.look, x.0) != here) {
            let less = moved.min(h.own);
            if less == 0 { continue; }
            (moved, over) = (moved - less, over - less);
            tray.ground(g.party(), TAG_ROOMS, GroundAct::LivesIn { street, row: h.row(), own: h.own - less });
        }
    }
}

/// Hearths that need a roof of their own: servants sleep where they serve.
fn homes(ctx: &Ctx, g: &Group) -> f64 { g.hearths() * (1.0 - crate::servants::live_in(ctx, g)) }

/// Whoever has put up a house says so today. `towns` hears it tomorrow night and has it entered on the
/// day after, so on the third morning it stands in the land's book.
const IN_THE_BOOK: i32 = 3;

/// Once a day for each town: do the houses on its farms and those who say they live in them agree, who could
/// take somebody in, and does the town talk of those who have no roof?
pub(crate) fn day(ctx: &Ctx, town: &mut Town, groups: &mut [Group], out: &mut Out) {
    let there = ctx.look.board.farm_homes.get(town.id).copied().unwrap_or_default();
    let f = &mut town.farms;
    f.recent.retain(|r| ctx.day - r.0 < IN_THE_BOOK);
    f.bought.retain(|r| r.0 == ctx.day);
    let all = there.rooms + f.recent.iter().map(|r| r.1).sum::<f32>();
    let lived: f32 = groups.iter().map(|g| g.sums.roofs.farm[0]).sum();
    f.open = (all - lived).max(0.0);
    // Some have fallen, or the land they stand on sells elsewhere. When land has only just changed its
    // market its people are still on their way.
    f.over = if lived > all * 1.002 + 0.5 { f.over.saturating_add(1) } else { 0 };
    const SOME_DAYS: u8 = 6;
    if f.over > SOME_DAYS {
        f.over = 0;
        let by = all / lived;
        for g in groups.iter_mut().filter(|g| g.sums.roofs.farm[0] > 0.0) {
            let less = g.sums.roofs.farm[0] * (1.0 - by);
            g.sums.roofs.farm_goes(1.0 - by);
            (g.sums.rooms, g.sums.lasting) = ((g.sums.rooms - less).max(0.0), (g.sums.lasting - less).max(0.0));
            g.days.touched = ctx.day;
        }
    }
    let (lie, takes_in) = (ctx.given(&LIE_IN_A_ROOM), ctx.given(&TAKES_IN));
    let (mut need, mut places, mut roofless) = (0.0, 0.0, 0.0);
    for g in groups.iter() {
        let n = sleeps(ctx, g);
        need += (n - g.sums.rooms as f64 * lie).max(0.0);
        places += (g.sums.rooms as f64 * takes_in - n).max(0.0);
        roofless += g.sums.roofs.out as f64;
    }
    f.lodging = if need > 0.0 { (places / need).min(1.0) as f32 } else { 1.0 };
    if (ctx.day.0 + town.id.0 as i32).rem_euclid(7) == 3 && (lived > 0.0 || there.houses > 0.0) {
        out.tray.call(Call::FarmsLivedIn { town: town.id, rooms: groups.iter().map(|g| g.sums.roofs.farm[0]).sum() });
    }
    // Said once in the autumn, when it begins to matter.
    let month = ctx.month.0;
    let cold = town.warmth[month].min(town.warmth[(month + 1) % 12]);
    const SOME: f64 = 20.0;
    if roofless >= SOME && (cold as f64) < ctx.given(&NO_ROOF_FROM) / 2.0 && f.told.is_none_or(|d| ctx.day - d > 200) && !groups.iter().all(|g| ctx.day - g.days.since < 60) {
        f.told = Some(ctx.day);
        out.tray.tell(board::Happening {
            day: ctx.day,
            what: What::NoRoof,
            of: vec![Thing::Town(town.id)],
            at: ctx.look.board.towns.get(town.id).map(|t| t.middle),
            said: Said::new("people.told.no_roof").with(Arg::Number(roofless.round(), Unit::Count)).with(Arg::Town(town.id)),
            because: None,
            weight: 1.0,
        });
    }
}

/// Rooms that they rent in the streets of another town, from before the land they live from came to this one,
/// and will have to leave within the weeks that a house takes to build.
fn left_behind(ctx: &Ctx, town: TownId, g: &Group) -> f64 {
    let soon = ctx.day + (ctx.given(&LOOKS_AHEAD_DAYS) + 7.0 * ctx.given(&RAISES_WEEKS)) as i32;
    g.holds.leases.iter().map(|id| ctx.look.books.deal(*id)).filter(|d| d.until.is_some_and(|u| u <= soon)).map(|d| match d.terms {
        Terms::Lease { what: Leased::Rooms { street, rooms }, .. } if ctx.look.land.streets.get(street).is_some_and(|s| s.town != town) => rooms as f64,
        _ => 0.0,
    }).sum()
}

/// People of a group who look for a place to sleep.
fn sleeps(ctx: &Ctx, g: &Group) -> f64 { g.heads() as f64 * (1.0 - crate::servants::live_in(ctx, g)) }

/// Is the ground of this month hard with frost?
fn frozen(town: &Town, month: usize) -> bool { town.warmth[month] <= 0.0 }

/// Is there no room to let in this town for a group that lacks so many: fewer stand empty than all who sleep in the open here would fill, or they have looked for some
/// weeks in vain, or one would take more of what a home has in a year than anybody gives for his rent? Then whoever has none puts one up himself.
pub(crate) fn none_to_let(ctx: &Ctx, town: &Town, g: &Group, lack: f64) -> bool {
    let all_lack = ctx.look.board.living.get(town.id).map_or(0.0, |l| l.roofless as f64) / ctx.given(&LIE_IN_A_ROOM);
    let in_vain = g.sums.roofs.since.is_some_and(|d| (ctx.day - d) as f64 > ctx.given(&LOOKS_AHEAD_DAYS));
    let too_dear = town.shelf.rents[ON_THE_LAND].min(town.shelf.rents[IN_TOWN]).a_year().0 > ctx.given(&RENT_AT_MOST) * g.yearly() / homes(ctx, g).max(1.0);
    in_vain || too_dear || ctx.look.board.towns.get(town.id).is_some_and(|t| (t.rooms_empty as f64) < all_lack.max(lack))
}

/// Pounds a year that a room of such a house comes to for this group, if it has the use of it for so many
/// years, and the coin that each house takes, as far as what it needs from a shop is to be had.
fn a_room(ctx: &Ctx, town: &Town, g: &Group, c: &CabinLine, years: f64) -> (f64, f64) { a_room_at(ctx, town, g, c, years, (g.sums.own.hour as f64).max(0.0)) }

/// Pounds a year that a room of one's own comes to in the cheapest house that a family here puts up without a mason and without coin: the most that anybody gives for one that is
/// to let because he has to have one. The hours go at the common wage, for as much is paid for them in a house that somebody else has built. And a room to let is the better one.
pub(crate) fn room_of_his_own(ctx: &Ctx, town: &Town, g: &Group) -> f64 {
    let hour = crate::working::common_hour(ctx, town);
    let worse = |c: &CabinLine| if ctx.look.facts.builds[c.build].for_oneself { 1.0 + ctx.given(&CABINS_ARE_WORSE) } else { 1.0 };
    let cabins = ctx.look.board.cabins.get(town.id).map_or(&[][..], |c| c);
    cabins.iter().filter(|c| c.coin <= 0.0).map(|c| a_room_at(ctx, town, g, c, c.years as f64, hour).0 * worse(c)).filter(|a| *a > 0.0).fold(f64::INFINITY, f64::min)
}

/// The same with an hour of his at so many pounds.
fn a_room_at(ctx: &Ctx, town: &Town, g: &Group, c: &CabinLine, years: f64, hour: f64) -> (f64, f64) {
    let coin: f64 = c.buys.iter().map(|(good, n)| *n as f64 * asked(ctx, town.id, *good).unwrap_or(0.0)).sum();
    let coin = coin + c.coin as f64;
    let whole = c.hours as f64 * hour + coin;
    ((whole / maths::annuity(g.temper.patience().max(0.01), years.min(c.years as f64)) + c.keep.to_f64().0 * hour + c.keep_coin.to_f64().0) / c.rooms.max(0.1) as f64 + c.colder.to_f64().0, coin)
}

/// Pounds a year by which a room of logs or clay with a hole for the smoke is worse to live in than one with
/// boards, a pane and a chimney, beside the fire that it takes.
fn worse(ctx: &Ctx, town: &Town, c: &CabinLine) -> f64 {
    if ctx.look.facts.builds[c.build].for_oneself { town.shelf.rents[ON_THE_LAND].a_year().0 * ctx.given(&CABINS_ARE_WORSE) } else { 0.0 }
}

/// What a good sells for here, if it has been sold lately.
fn asked(ctx: &Ctx, town: TownId, good: GoodId) -> Option<f64> {
    let line = &ctx.look.board.wares[(town, ctx.look.facts.find.good_ware[good])];
    line.going.or(line.price).map(|p| p.to_f64()).filter(|p| *p > 0.0)
}

/// Once a week, when a group knows what it rents: how many are without a roof, what goes on with the house it
/// is putting up, and whether it would have another.
pub(crate) fn week(ctx: &Ctx, town: &mut Town, g: &mut Group, tray: &mut Tray) {
    let farmer = g.kind.lives == LivesOn::Land;
    g.sums.roofs.serves = crate::servants::live_in(ctx, g) as f32;
    let homes = homes(ctx, g);
    let takes = |g: &mut Group, rooms: f32, houses: f32| {
        // One hearth has one house. A second cabin beside the first is a room more.
        let all = (g.sums.roofs.farm[1] + houses).min(g.sums.roofs.farm[1].max(homes as f32));
        g.sums.roofs.farm = [g.sums.roofs.farm[0] + rooms, all];
        (g.sums.rooms, g.sums.lasting) = (g.sums.rooms + rooms, g.sums.lasting + rooms);
    };
    // Children have gone and the old have died: whoever sets up a home finds the house.
    if g.sums.roofs.farm[1] as f64 > homes * 1.1 + 0.5 || (!farmer && g.sums.roofs.farm[1] > 0.0) {
        let stays = if farmer { (homes / g.sums.roofs.farm[1] as f64) as f32 } else { 0.0 };
        let goes = g.sums.roofs.farm_goes(1.0 - stays);
        (g.sums.rooms, g.sums.lasting) = ((g.sums.rooms - goes[0]).max(0.0), (g.sums.lasting - goes[0]).max(0.0));
        town.farms.open += goes[0];
    }
    // Families that have not a room each. First of all they take what stands empty on the land they farm.
    let mut lack = (homes - g.sums.rooms as f64).max(0.0);
    let holds = farmer && ctx.look.board.holds(g.id).is_some_and(|h| h.all_ha() as f64 > 0.1 * homes);
    let room = lack as f32 + g.sums.roofs.wants;
    if room > 0.0 && holds && town.farms.open >= 1.0 {
        let there = ctx.look.board.farm_homes.get(town.id).copied().unwrap_or_default();
        let each = if there.houses > 0.0 { (there.rooms / there.houses).max(1.0) } else { 1.0 };
        let houses = (room / each).min(town.farms.open / each);
        takes(g, houses * each, houses);
        g.sums.roofs.wants = (g.sums.roofs.wants - (houses * each - lack as f32).max(0.0)).max(0.0);
        town.farms.open -= houses * each;
        lack = (homes - g.sums.rooms as f64).max(0.0);
    }

    // Whoever is short of a roof has no time to compare: he looks for a room every week, and meanwhile builds.
    // Whoever has no ground builds only where nobody has a room to let: fewer stand empty than all who sleep
    // in the open here would fill, or he has looked for some weeks in vain.
    let none_to_let = none_to_let(ctx, town, g, lack);
    // Who still lives in the lane of a neighbouring district looks for his next room here, and where there is none
    // he does not wait until the lease is over.
    if none_to_let { lack = lack.max(homes - g.sums.rooms as f64 + left_behind(ctx, town.id, g)); }
    let far = if farmer { ctx.look.board.cabins.get(town.id).and_then(|c| c.iter().find(|c| c.coin <= 0.0)).map_or(0.0, |c| by_the_field(ctx, town, g, c, homes)) } else { 0.0 };
    let builds = holds || none_to_let || far > 0.0;
    let month = ctx.month.0;
    let cabins = ctx.look.board.cabins.get(town.id).map_or(&[][..], |c| c);
    let can = |c: &&CabinLine| !(c.of_earth && frozen(town, month));
    let coin = g.sums.last_coin.to_f64().max(0.0);
    let pick = |g: &Group, c: &CabinLine| { let (a, coin) = a_room(ctx, town, g, c, c.years as f64); (a, coin / c.rooms.max(0.1) as f64) };
    // The best to live in that they can pay for; in need the one that stands soonest.
    let chosen = if !builds { None } else if lack > 0.05 {
        cabins.iter().filter(can).filter(|c| c.coin <= 0.0).min_by(|a, b| a.hours.total_cmp(&b.hours).then(a.build.cmp(&b.build)))
    } else {
        cabins.iter().filter(can).filter(|c| c.coin <= 0.0 && pick(g, c).1 * g.sums.roofs.wants.max(c.rooms) as f64 <= coin * 0.5).min_by(|a, b| (pick(g, a).0 + worse(ctx, town, a)).total_cmp(&(pick(g, b).0 + worse(ctx, town, b))).then(a.build.cmp(&b.build)))
    };
    // Whoever has a roof looks once a year at all there is, what a mason would build among it.
    const GIVEN_UP: i32 = 3 * 365;
    if g.sums.roofs.ordered.is_some_and(|d| ctx.day - d > GIVEN_UP) { g.sums.roofs.ordered = None; }
    if holds && lack <= 0.05 && ctx.luck(g.key, "a house of one's own").happens(rate::WEEK_IN_YEARS) {
        g.sums.roofs.wants = chosen.map_or(0.0, |c| wishes(ctx, town, g, c, homes)) as f32;
        g.sums.roofs.of_masons = masons(ctx, town, g, cabins, chosen, homes);
    }
    if lack <= 0.05 { g.sums.roofs.wants = g.sums.roofs.wants.max(far as f32); }
    if g.sums.roofs.of_masons >= 1.0 && g.sums.roofs.ordered.is_none() && g.means.hungry_months <= 0.0 && !g.habits.poor { orders(ctx, town, g, cabins, chosen, tray); }

    // The last week's work lies in the walls, but for hours that somebody has hired since: they stood in the market all the same, or nobody without a roof would find a place.
    g.sums.roofs.put_in += (g.sums.roofs.raises - g.sums.roofs.mends).clamp(0.0, g.free().iter().sum()) * books::WORKING_DAYS as f32;
    (g.sums.roofs.raises, g.sums.roofs.mends) = (0.0, 0.0);
    let mut wants = (lack + g.sums.roofs.wants as f64) / chosen.map_or(1.0, |c| c.rooms.max(1.0) as f64);
    if let Some(c) = chosen.filter(|_| wants > 0.02) {
        let each = c.hours.max(1.0);
        let mut n = (g.sums.roofs.put_in / each).floor();
        n = n.min(wants.ceil() as f32);
        if n >= 1.0 {
            g.sums.roofs.put_in -= n * each;
            g.sums.roofs.wants = (g.sums.roofs.wants - (n * c.rooms - lack as f32).max(0.0)).max(0.0);
            wants = (wants - n as f64).max(0.0);
            if farmer { takes(g, n * c.rooms, n); } else {
                g.sums.roofs.street = [g.sums.roofs.street[0] + n * c.rooms, g.sums.roofs.street[1] + n];
                (g.sums.rooms, g.sums.lasting) = (g.sums.rooms + n * c.rooms, g.sums.lasting + n * c.rooms);
            }
            if farmer { town.farms.recent.push((ctx.day, n * c.rooms)); }
            tray.call(Call::Cabins { by: g.id, town: town.id, build: c.build, material: c.material, count: n as u32 });
            // The nails and the door that they could buy go into it.
            if let Some(store) = g.store {
                let used: Vec<(GoodId, Amount)> = c.buys.iter().map(|(good, m)| (*good, Amount::from_f64((*m * n) as f64).min(ctx.look.books.has(store, *good)))).filter(|x| x.1.is_some()).collect();
                if !used.is_empty() { tray.book(g.party(), TAG_ROOMS, BookAct::Run { store, takes: used, gives: Vec::new(), why: Why::Built, rest: books::Rest::Stands }); }
            }
        }
        g.sums.roofs.builds = Some(c.build);
        // Hours a day until all of them stand in some weeks; whoever sleeps in the open leaves the field for it.
        let left = (wants * each as f64 - g.sums.roofs.put_in as f64).max(0.0);
        let days = ctx.given(&RAISES_WEEKS) * books::WORKING_DAYS as f64;
        let [own, other] = g.free();
        let free = (own + other) as f64;
        let most = if lack > 0.05 { free * ctx.given(&ROOF_FIRST) } else { g.idle() * 0.5 };
        g.sums.roofs.raises = (left / days).min(most) as f32;
    } else {
        g.sums.roofs.builds = None;
        if lack <= 0.0 && g.sums.roofs.wants <= 0.0 { g.sums.roofs.put_in = 0.0; }
    }
    // What is their own they keep up by themselves, in the weeks that nobody needs.
    let keep = cabins.first().map_or(ctx.given(&KEEPS_UP), |c| c.keep.to_f64().0);
    g.sums.roofs.mends = ((g.sums.roofs.farm[1] as f64 * keep / cost::WORK_DAYS).min(g.idle() * 0.5)) as f32;
    g.sums.roofs.raises += g.sums.roofs.mends;

    // Who sleeps where.
    let over = (sleeps(ctx, g) - g.sums.rooms as f64 * ctx.given(&LIE_IN_A_ROOM)).max(0.0);
    g.sums.roofs.lodged = (over * town.farms.lodging as f64) as f32;
    g.sums.roofs.out = (over as f32 - g.sums.roofs.lodged).max(0.0);
    // The dead are counted once in two months, and by then most have a roof again. What the nights did stays.
    g.means.froze += (freezes(ctx, town, g) * rate::WEEK_IN_YEARS) as f32;
    if g.sums.roofs.out < 1.0 { (g.sums.roofs.out, g.sums.roofs.since) = (0.0, None); } else if g.sums.roofs.since.is_none() { g.sums.roofs.since = Some(ctx.day); }

    is_put_out(ctx, town, g, tray);
    house_in_the_street(ctx, town, g, homes, tray);
}

/// After some good years there is coin for a mason and a joiner. If a house of theirs is the cheaper to live in
/// for what it is, all that it costs and saves put together, so many families whose ground is their own mean to
/// have one: those who live in cabins that they put up themselves, or crowd, a part of them in one year. The cabin
/// stands empty when they have moved, or a daughter has it.
fn masons(ctx: &Ctx, town: &Town, g: &Group, cabins: &[CabinLine], by_hand: Option<&CabinLine>, homes: f64) -> f32 {
    let Some((c, _)) = of_a_mason(ctx, town, g, cabins, by_hand) else { return 0.0 };
    let theirs = ctx.look.board.holds(g.id).map_or(0.0, |h| ((h.owned + h.stakes) / h.all_ha().max(1e-6)).clamp(0.0, 1.0) as f64);
    let small = (homes * ctx.given(&HOUSE_ROOMS) - g.sums.roofs.rooms() as f64).max(0.0) / c.rooms.max(0.1) as f64;
    (small * theirs).min(homes * ctx.given(&BUILDS_A_YEAR)) as f32
}

/// The best house of a mason that they can pay for, if it is better for them than another cabin or a rented
/// room, and pounds that they can lay out.
fn of_a_mason<'a>(ctx: &Ctx, town: &Town, g: &Group, cabins: &'a [CabinLine], by_hand: Option<&CabinLine>) -> Option<(&'a CabinLine, f64)> {
    let spare = (g.sums.last_coin.to_f64() - g.sums.drawer as f64).max(0.0).min(ctx.look.books.can_pay(g.purse?).to_f64());
    let rent = town.shelf.rents[ON_THE_LAND].a_year().0 * (1.0 + ctx.given(&OWN_MASTER));
    let hand = by_hand.map_or(f64::INFINITY, |c| a_room(ctx, town, g, c, c.years as f64).0 + worse(ctx, town, c));
    let of = |c: &CabinLine| a_room(ctx, town, g, c, c.years as f64).0;
    let can = cabins.iter().filter(|c| c.coin > 0.0 && c.coin as f64 * MASONS_ASK <= spare && of(c) < hand.min(rent));
    can.min_by(|a, b| of(a).total_cmp(&of(b)).then(a.build.cmp(&b.build))).map(|c| (c, spare))
}
/// What has to lie ready beside what a house is thought to cost, before anybody sends for them.
const MASONS_ASK: f64 = 1.2;

/// Some of them send for the masons: a few houses at a time, where houses are lacking now.
fn orders(ctx: &Ctx, town: &Town, g: &mut Group, cabins: &[CabinLine], by_hand: Option<&CabinLine>, tray: &mut Tray) {
    let (Some(purse), Some((c, spare))) = (g.purse, of_a_mason(ctx, town, g, cabins, by_hand)) else { return };
    const AT_ONCE: f64 = 4.0;
    let each = c.coin as f64 * MASONS_ASK;
    let n = (g.sums.roofs.of_masons as f64).min(AT_ONCE).min(spare / each).floor();
    if n < 1.0 { return; }
    // What it brings in a year is the rent of as many rooms, less what keeps it up: so anybody would reckon who
    // is asked for a loan on it.
    let brings = (town.shelf.rents[ON_THE_LAND].a_year() * c.rooms as f64 - c.keep_coin.to_f64()).at_least_none() * n;
    tray.call(Call::Build(Box::new(board::Plan {
        for_whom: g.party(),
        purse,
        town: town.id,
        what: board::ProjectWhat::Farmhouse { build: c.build, tract: c.tract, count: n as u32, storeys: c.storeys },
        plot: None,
        cost: Coin::from_f64(n * c.coin as f64),
        a_year: brings.kept(),
        own: Coin::from_f64(n * each),
        why: Said::new("people.builds.farmhouse"),
    })));
    g.sums.roofs.of_masons -= n as f32;
    g.sums.roofs.ordered = Some(ctx.day);
}

/// The masons have gone, and the family moves in; or they never came.
pub(crate) fn built(look: &board::Look, g: &mut Group, what: &board::ProjectWhat, stands: bool) {
    let board::ProjectWhat::Farmhouse { build, count, storeys, .. } = what else { return };
    g.sums.roofs.ordered = None;
    // Whoever has seen it fail thinks it over again before he sends for them a second time.
    if !stands {
        g.sums.roofs.of_masons = 0.0;
        return;
    }
    let rooms = cost::rooms_in(look.facts, *build, *storeys) as f32 * *count as f32;
    // As many cabins are left as there are families who move.
    let leaves = (*count as f32).min(g.sums.roofs.farm[1]);
    let each = if g.sums.roofs.farm[1] > 0.0 { (g.sums.roofs.farm[0] / g.sums.roofs.farm[1]).min(1.0) } else { 0.0 };
    g.sums.roofs.farm = [g.sums.roofs.farm[0] + rooms - leaves * each, g.sums.roofs.farm[1] + *count as f32 - leaves];
    (g.sums.rooms, g.sums.lasting) = (g.sums.rooms + rooms - leaves * each, g.sums.lasting + rooms - leaves * each);
}

/// How many more rooms in houses of this kind a group would have on its ground: as many as it would like at
/// what such a room costs it, beside those it has, and those too for which it pays a dearer rent now. A
/// part of its homes takes such a step in one year.
///
/// What stands on let ground is the landlord's when the lease runs out, so a tenant reckons with those
/// years alone, and that is why few tenants build. And a room is no use cold or dirty: the fire in it is in
/// the sum, and beyond a usual home so is the sweeping.
fn wishes(ctx: &Ctx, town: &Town, g: &Group, c: &CabinLine, homes: f64) -> f64 {
    let Some(room) = ctx.kit.room else { return 0.0 };
    let Some(hold) = ctx.look.board.holds(g.id).filter(|h| h.all_ha() > 0.0) else { return 0.0 };
    let theirs = ((hold.owned + hold.stakes) / hold.all_ha()).clamp(0.0, 1.0) as f64;
    let rent = town.shelf.rents[ON_THE_LAND].a_year().0 * (1.0 + ctx.given(&OWN_MASTER));
    let usual = homes * ctx.given(&HOUSE_ROOMS);
    let sweeping = g.sums.able.house as f64 * rate::YEAR / (g.sums.rooms as f64).max(usual).max(1e-6) * ctx.given(&HOME_HOUR) * (g.sums.own.hour as f64).max(0.0);
    let would = |a_year: f64| {
        let a_year = a_year.max(1.0e-6);
        let (least, more) = units(&ctx.kit.wants[room], &g.sums.wants[room], g.habits.ln_worth, false, town.shelf.needs(ctx.kit, room, a_year), a_year, maths::ln(a_year));
        least + more
    };
    let let_to_them = (g.sums.rooms - g.sums.roofs.rooms()).max(0.0) as f64;
    let mut out = 0.0;
    for (part, years) in [(theirs, c.years as f64), (1.0 - theirs, ctx.given(&LEASE_LEFT))] {
        if part <= 0.0 { continue; }
        let own = a_room(ctx, town, g, c, years).0 + worse(ctx, town, c);
        let warm = c.warm.to_f64().0;
        let all = would(own + warm);
        let all = if all > usual { would(own + warm + sweeping).max(usual) } else { all };
        let has = g.sums.roofs.rooms() as f64 + if rent <= own { let_to_them } else { 0.0 };
        out += part * (all - has).max(0.0);
    }
    out.min(homes * ctx.given(&BUILDS_A_YEAR) * c.rooms as f64)
}

/// Rooms that those of a group would put up by the fields on which they work, their own or for hire, where more hands are wanted than have a bed near by, if the way there every morning from
/// the next village with more people than work costs them more than such a house. They do not think about that once a year: whoever has an hour to go to his work looks for a bed by it now.
fn by_the_field(ctx: &Ctx, town: &Town, g: &Group, c: &CabinLine, homes: f64) -> f64 {
    if c.far_homes < 0.1 || homes <= 0.0 { return 0.0; }
    // As many of them as of all who live from the land.
    let all: f64 = ctx.look.board.groups_in(town.id).filter(|(_, g)| g.lives_on == LivesOn::Land).map(|(_, g)| (g.women + g.men) as f64).sum();
    let far = (c.far_homes as f64 * g.grown_ups() as f64 / all.max(1.0)).min(homes);
    let walk = 2.0 * cost::WORK_DAYS * c.far_km as f64 * cost::about_km(&ctx.look, town.id, crate::working::common_hour(ctx, town)) * g.sums.able.hands as f64 / homes;
    let house = (a_room(ctx, town, g, c, ctx.given(&LEASE_LEFT)).0 + worse(ctx, town, c)) * c.rooms as f64;
    if walk > house { far * c.rooms as f64 } else { 0.0 }
}

/// In a street: once a year, whether to buy the house they live in, or another that stands empty; and whether
/// all that is their own is still lived in.
fn house_in_the_street(ctx: &Ctx, town: &mut Town, g: &mut Group, homes: f64, tray: &mut Tray) {
    let Some(purse) = g.purse else { return };
    // The lane of a house of theirs sells in another town by now, and they have stayed with this one, as landlords do
    // ([`crate::along`]). Within some months somebody else can have it.
    if ctx.luck(g.key, "a house where another market is").happens(1.0 / 13.0) {
        for street in ctx.look.land.houses_of(g.party()) {
            let Some(s) = ctx.look.land.streets.get(street).filter(|s| s.gone.is_none() && s.town != town.id) else { continue };
            for h in s.houses.iter().filter(|h| h.owner == g.party() && h.own > 0) { tray.ground(g.party(), TAG_ROOMS, GroundAct::LivesIn { street, row: h.row(), own: 0 }); }
        }
    }
    // More than they have homes for, and more rooms than they would live in: some are let from now on, or sold by
    // whoever sells houses. A landlord's own house is as large as some of those that he lets, and stands in the row as
    // so many; by the same wish he moves into one that is empty ([`into_his_own`]).
    let wish = ctx.kit.room.map_or(0.0, |r| g.sums.wants[r].plan as f64);
    let [rooms, houses] = g.sums.roofs.street.map(|x| x as f64);
    if houses > homes * 1.2 + 1.0 && rooms > wish * 1.2 && ctx.luck(g.key, "a house too many").happens(1.0 / 13.0) {
        let mut over = (houses - homes).min((rooms - wish) * houses / rooms.max(1e-6)) as u32;
        for (street, h) in own_rows(ctx, town.id, g) {
            let less = over.min(h.own);
            if less == 0 { continue; }
            over -= less;
            tray.ground(g.party(), TAG_ROOMS, GroundAct::LivesIn { street, row: h.row(), own: h.own - less });
        }
        return;
    }
    leaves_his_house(ctx, town.id, g, homes, tray);
    if matches!(g.kind.lives, LivesOn::Property | LivesOn::Study) || g.means.hungry_months > 0.5 || g.habits.poor || !ctx.luck(g.key, "buys a house").happens(rate::WEEK_IN_YEARS) { return; }
    let let_to_them = (g.sums.rooms - g.sums.roofs.rooms()).max(0.0) as f64;
    if let_to_them < 1.0 { return; }
    let rent = town.shelf.rents.map(|r| r.a_year().0 * (1.0 + ctx.given(&OWN_MASTER)));
    // Nobody buys a house where he cannot live for his work.
    let place = |h: &HouseLine| crate::near::place_of(&ctx.look, h.street);
    let could_live = |h: &HouseLine| g.means.near[1 - place(h)] < 0.5;
    let streets: Vec<(DealId, StreetId, u32)> = g.holds.leases.iter().filter_map(|id| if let Terms::Lease { what: Leased::Rooms { street, rooms }, .. } = ctx.look.books.deal(*id).terms { Some((*id, street, rooms)) } else { None }).collect();
    // A part is paid on the day. The rest stands on the house, owed to whoever sold it.
    let on = Mortgage::of(ctx, town);
    let own = on.down * g.temper.patience().max(0.01) + (1.0 - on.down) * on.rate;
    // For one room and one year: what it costs beside the rent of the usual one.
    let a_year = |h: &HouseLine| (h.price as f64 / maths::annuity(own, 60.0) + h.keep.to_f64().0) / h.rooms.max(0.1) as f64 - h.better.to_f64().0;
    // What is kept for bad weeks is not put into walls, and nobody takes on more than he can pay out of a
    // usual year.
    let spare = (g.sums.last_coin.to_f64() - g.sums.drawer as f64).max(0.0).min(ctx.look.books.can_pay(purse).to_f64());
    let bears = (g.net() * ctx.given(&RENT_AT_MOST) - g.sums.rent as f64 * 0.5).max(0.0);
    let instalment = |h: &HouseLine| h.price as f64 * (1.0 - on.down) / maths::annuity(on.rate, on.years) + h.keep.to_f64().0;
    let lines = ctx.look.board.houses_for_sale.get(town.id).map_or(&[][..], |l| l);
    // Whole houses for which they pay rent in that street. In the others somebody else lives.
    let theirs = |h: &HouseLine| (streets.iter().filter(|s| s.1 == h.street).map(|s| s.2 as f64).sum::<f64>() / h.rooms.max(0.1) as f64) as u32;
    // The list is a week old, and somebody may have been quicker. Where one stood empty the price is that of an empty one, for whoever lives in the street as well.
    let left = |h: &HouseLine| { let [all, empty] = still_there(ctx, town, h); if h.empty == 0 { h.count.min(all).min(theirs(h)) } else { h.empty.min(empty) } };
    let can = |h: &&HouseLine| h.price as f64 * on.down <= spare && instalment(h) <= bears && a_year(h) < rent[place(h)] && could_live(h) && left(h) > 0;
    let Some(h) = lines.iter().filter(can).min_by(|a, b| a_year(a).total_cmp(&a_year(b)).then(a.street.cmp(&b.street))) else { return };
    let most = left(h);
    let n = ((spare / (h.price as f64 * on.down).max(1e-6)).min(bears / instalment(h).max(1e-6)).floor() as u32).min(most).min((let_to_them / h.rooms.max(0.1) as f64).ceil() as u32).min((homes * ctx.given(&BUILDS_A_YEAR)).ceil() as u32);
    if n == 0 { return; }
    let price = n as f64 * h.price as f64;
    // Whoever has it all pays it all.
    let pays = if spare >= price { price } else { price * on.down };
    // The price of a house is no rent, and nobody who has sold one lives from it (`income_of`): it goes by the plot on which it stands, as that of half-built walls does.
    let plot = ctx.look.facts.ware(facts::Ware::Ground(facts::GroundKind::Town));
    tray.book(g.party(), TAG_ROOMS, BookAct::Pay { from: purse, to: h.purse, most: Coin::from_f64(pays), why: Why::Bought(plot) });
    let left_on_it = Coin::from_f64(price - pays);
    if left_on_it.to_f64() >= cost::least_deed(&ctx.look) {
        let days = (on.years * rate::YEAR) as i32;
        let terms = Terms::Loan { kind: facts::LoanKind::Safe, lent: left_on_it, owed: left_on_it, rate: Price::from_f64(on.rate), days, against: Pledge::Houses(h.street) };
        let key = g.key.and(key_of("a house").0).and(h.street.0 as u64).and(ctx.day.0 as i64 as u64);
        tray.book(g.party(), TAG_ROOMS, BookAct::Agree(Deal { key, from: g.party(), from_purse: purse, to: h.row.owner, to_purse: h.purse, terms, since: ctx.day, until: Some(ctx.day + days), every: 30, behind: Coin::NONE, missed: 0, ended: None }));
    }
    // The houses are their own from tonight, and they live in them.
    let (me, mine) = (g.party(), land::Row { owner: g.party(), ..h.row });
    let had = ctx.look.land.streets[h.street].houses.iter().find(|x| x.row() == mine).map_or(0, |x| x.own);
    tray.ground(me, TAG_ROOMS, GroundAct::HandHouses { street: h.street, row: h.row, count: n, to: me });
    tray.ground(me, TAG_ROOMS, GroundAct::LivesIn { street: h.street, row: mine, own: had + n });
    tray.call(Call::HouseBought { by: g.id, street: h.street, row: h.row, count: n });
    town.farms.bought.push((ctx.day, h.street, h.row, n));
    g.sums.last_coin -= Coin::from_f64(pays);
    let rooms = n as f32 * h.rooms;
    g.sums.roofs.street = [g.sums.roofs.street[0] + rooms, g.sums.roofs.street[1] + n as f32];
    (g.sums.rooms, g.sums.lasting) = (g.sums.rooms + rooms, g.sums.lasting + rooms);
    // The rooms they rented are given up as far as these take their place, those in this street first, and there those of whoever has sold: he has as many fewer to let. Rooms are
    // rented whole, and a part of one goes with the house.
    let mut left = (rooms - 1.0e-3).ceil() as u32;
    let mut order = streets;
    order.sort_by_key(|s| (s.1 != h.street, ctx.look.books.deal(s.0).to != h.row.owner, s.0));
    for (id, _, let_) in order {
        let less = left.min(let_);
        if less == 0 { break; }
        left -= less;
        crate::rooms::move_out(ctx, g, id, less, tray);
    }
}

/// Of the houses of a line those that nobody has bought since it was written, in which their owner does not live, and how
/// many of them stand empty.
fn still_there(ctx: &Ctx, town: &Town, h: &HouseLine) -> [u32; 2] {
    let now = ctx.look.land.streets.get(h.street).filter(|s| s.gone.is_none()).and_then(|s| s.houses.iter().find(|x| x.row() == h.row));
    let sold = town.farms.sold(h.street, h.row);
    let free = if h.empty > 0 { (town.farms.free(ctx, h.street) / h.rooms.max(0.1) as f64) as u32 } else { 0 };
    now.map_or([0; 2], |x| [x.for_others().saturating_sub(sold), x.empty.saturating_sub(sold).min(free)])
}

/// How a house can be had by somebody who has not all of its price: so much on the day, the rest over some
/// years at the rate at which a safe loan is had here.
///
/// In 1750 the seller left it standing, or the attorney found a widow with coin; both ask for a third on the
/// day. A society of builders, and later the state behind it, lends to people with less.
struct Mortgage { down: f64, rate: f64, years: f64 }

impl Mortgage {
    fn of(ctx: &Ctx, town: &Town) -> Mortgage {
        let effect = |what: &str| ctx.look.board.effects.to(Some(town.id), what, None);
        let down = cost::house_down(&ctx.look, town.id);
        let years = ["home.years", "law.home_years"].into_iter().filter_map(effect).fold(ctx.given(&PAID_OFF_YEARS), f64::max).max(1.0);
        let rate = cost::lends_at(&ctx.look, town.id, facts::LoanKind::Safe).unwrap_or(ctx.given(&cost::WAITING));
        Mortgage { down, rate: cost::interest_most(&ctx.look).map_or(rate, |m| rate.min(m)).max(0.001), years }
    }
}

/// On the days on which loans meet: whoever goes hungry, or has less in the drawer than it would keep there, and has a house of
/// his own in a street with nothing standing on it, asks for a loan on it. He asks for what half a year costs him,
/// and for no more than he could pay back; what the walls bear the lender sees for himself.
pub(crate) fn borrow_on_them(ctx: &Ctx, town: &Town, groups: &[Group], tray: &mut Tray) {
    let ware = ctx.look.facts.ware(facts::Ware::Loan(facts::LoanKind::Safe));
    if !ctx.look.meets(town.id, ware) { return; }
    for g in groups.iter().filter(|g| g.sums.roofs.street[1] >= 1.0 && (g.means.hungry_months > 0.0 || g.habits.poor)) {
        let Some(purse) = g.purse else { continue };
        let year = town.shelf.bare * crate::purse::mouths(g);
        let lacks = year * ctx.given(&BORROWS_YEARS) - g.sums.last_coin.to_f64();
        if g.means.hungry_months <= 0.0 && g.sums.last_coin.to_f64() > g.sums.drawer as f64 { continue; }
        let on = Mortgage::of(ctx, town);
        let most = g.net() * ctx.given(&RENT_AT_MOST) * maths::annuity(on.rate, on.years);
        let lacks = lacks.min(most);
        if lacks < cost::least_deed(&ctx.look) { continue; }
        let owes = ctx.look.books.owes(g.party()).into_iter().any(|d| matches!(ctx.look.books.deal(d).terms, Terms::Loan { .. }));
        if owes { continue; }
        // One deed for one house, or for a row of them.
        let rooms = |h: &land::Houses| cost::rooms_in(ctx.look.facts, h.build, h.storeys) * h.own as f64;
        let Some((street, _)) = own_rows(ctx, town.id, g).into_iter().filter(|r| r.1.own > 0).max_by(|a, b| rooms(&a.1).total_cmp(&rooms(&b.1)).then(b.0.cmp(&a.0))) else { continue };
        let step = |rate: f64, share: f64| (Price::from_f64(g.temper.patience().max(0.01) * rate), Amount::from_f64(lacks * share));
        tray.bid(town.id, ware, market::Bid {
            who: g.party(),
            purse,
            store: None,
            steps: [step(2.0, 0.4), step(1.5, 0.3), step(1.0, 0.2), step(0.7, 0.1)],
            spend: Coin::from_f64(lacks),
            days: (on.years * rate::YEAR) as i32,
            pledge: Some(Pledge::Houses(street)),
        });
    }
}

/// Whoever has not paid for a year what stands on his house loses it to whoever lent on it, as many houses of a
/// group as the debt comes to at what they would let for, and at least one. With that the debt is done with. A
/// debt whose house has fallen goes on standing.
///
/// The seller lent, and no bank knows of it: so he comes for it himself (`banks` looks after its own loans).
fn is_put_out(ctx: &Ctx, town: &Town, g: &mut Group, tray: &mut Tray) {
    let me = g.party();
    if g.sums.roofs.street[1] <= 0.0 { return; }
    for id in ctx.look.books.owes(me) {
        let deal = ctx.look.books.deal(id);
        let Terms::Loan { owed, against: Pledge::Houses(street), .. } = deal.terms else { continue };
        if (deal.missed as f64) < ctx.given(&HOUSE_WAITED_FOR) || matches!(deal.to, Party::Bank(_)) { continue; }
        let Some(s) = ctx.look.land.streets.get(street).filter(|s| s.gone.is_none()) else { continue };
        let waits = cost::lends_at(&ctx.look, town.id, facts::LoanKind::Safe).unwrap_or(ctx.given(&cost::WAITING));
        let (mut left, mut any) = (owed.to_f64(), false);
        for h in s.houses.iter().filter(|h| h.owner == me && h.own > 0) {
            if left <= 0.0 { break; }
            let rooms = cost::rooms_in(ctx.look.facts, h.build, h.storeys);
            let each = (town.shelf.rents[crate::near::place_of(&ctx.look, street)].a_year().0 * rooms * maths::annuity(waits, 60.0)).max(1e-6);
            let n = ((left / each).ceil().max(1.0) as u32).min(h.own);
            left -= n as f64 * each;
            any = true;
            // Nobody lives in them when they are handed over, and in the others they live as before.
            tray.ground(me, TAG_ROOMS, GroundAct::LivesIn { street, row: h.row(), own: 0 });
            tray.ground(me, TAG_ROOMS, GroundAct::HandHouses { street, row: h.row(), count: n, to: deal.to });
            if h.own > n { tray.ground(me, TAG_ROOMS, GroundAct::LivesIn { street, row: h.row(), own: h.own - n }); }
            let gone = (n as f64 * rooms) as f32;
            g.sums.roofs.street = [(g.sums.roofs.street[0] - gone).max(0.0), (g.sums.roofs.street[1] - n as f32).max(0.0)];
            (g.sums.rooms, g.sums.lasting) = ((g.sums.rooms - gone).max(0.0), (g.sums.lasting - gone).max(0.0));
        }
        if any { tray.book(me, TAG_ROOMS, BookAct::WriteOff { deal: id, coin: owed }); }
    }
}

/// Rows in the streets of its town that belong to a group.
fn own_rows<'a>(ctx: &Ctx<'a>, town: TownId, g: &Group) -> Vec<(StreetId, land::Houses)> {
    let land = ctx.look.land;
    let mut out = Vec::new();
    for street in land.houses_of(g.party()) {
        let Some(s) = land.streets.get(street).filter(|s| s.gone.is_none() && s.town == town) else { continue };
        out.extend(s.houses.iter().filter(|h| h.owner == g.party()).map(|h| (street, *h)));
    }
    out
}

/// Before anybody looks for a room to rent he moves into a house of his own that stands empty there, from which he could go to his work. He does so on the last day before rooms are let there on
/// which none are let anywhere in the town: on the market day itself the same house was offered for rent that morning, and he and a tenant had it.
pub(crate) fn into_their_own(ctx: &Ctx, town: &Town, groups: &mut [Group], tray: &mut Tray) {
    let Some(room) = ctx.kit.room else { return };
    let market = [(IN_TOWN, ctx.kit.rooms), (ON_THE_LAND, ctx.kit.lanes)].map(|(place, ware)| (place, ctx.look.market_day(town.id, ware)));
    let lets = |ahead: i32| market.iter().any(|m| m.1 == (ctx.day + ahead).of_week());
    // Rooms that are left in the streets of which anybody has thought so far: two landlords may have houses in one.
    let mut free: BTreeMap<StreetId, f64> = BTreeMap::new();
    for (place, day) in market {
        let until = (day - ctx.day.of_week()).rem_euclid(7);
        if until == 0 || lets(0) || (1..until).any(|n| !lets(n)) { continue; }
        for g in groups.iter_mut().filter(|g| g.habits.ln_worth != 0.0 && (g.sums.roofs.street[1] > 0.0 || !g.holds.lets.is_empty())) {
            let (own, wish) = (g.sums.roofs.rooms() as f64, g.sums.wants[room].plan as f64);
            let more = wish * (1.0 - tenants(g)) - own;
            let lacks = if more > 0.0 { more } else { wish - g.sums.lasting as f64 } * (1.0 - g.means.near[1 - place] as f64);
            if lacks <= 0.0 { continue; }
            let [rooms, houses] = into_his_own(ctx, town, g, place, lacks, &mut free, tray);
            if houses <= 0.0 { continue; }
            g.days.touched = ctx.day;
            g.sums.roofs.street = [g.sums.roofs.street[0] + rooms, g.sums.roofs.street[1] + houses];
            (g.sums.rooms, g.sums.lasting) = (g.sums.rooms + rooms, g.sums.lasting + rooms);
        }
    }
}

/// How many rooms and houses that gives him. What he has sold today is his no more.
fn into_his_own(ctx: &Ctx, town: &Town, g: &Group, place: usize, wants: f64, free: &mut BTreeMap<StreetId, f64>, tray: &mut Tray) -> [f32; 2] {
    let (mut left, mut moved) = (wants, [0.0; 2]);
    for (street, h) in own_rows(ctx, town.id, g).into_iter().filter(|x| x.1.empty > 0 && crate::near::place_of(&ctx.look, x.0) == place) {
        let each = cost::rooms_in(ctx.look.facts, h.build, h.storeys).max(0.1);
        let n = ((left / each).round().max(0.0) as u32).min(h.empty.saturating_sub(town.farms.sold(street, h.row())));
        if n == 0 { continue; }
        let there = free.entry(street).or_insert_with(|| town.farms.free(ctx, street));
        let n = n.min((*there / each) as u32);
        if n == 0 { continue; }
        *there -= n as f64 * each;
        left -= n as f64 * each;
        moved = [moved[0] + n as f32 * each as f32, moved[1] + n as f32];
        tray.ground(g.party(), TAG_ROOMS, GroundAct::LivesIn { street, row: h.row(), own: h.own + n });
    }
    moved
}

/// On the market days of nails and doors, those who are putting up a house buy what they can. Nobody waits
/// for it: a hide and some pegs do as well.
pub(crate) fn buys_for_it(ctx: &Ctx, town: &Town, groups: &[Group], tray: &mut Tray) {
    let cabins = ctx.look.board.cabins.get(town.id).map_or(&[][..], |c| c);
    if cabins.is_empty() { return; }
    for g in groups.iter().filter(|g| g.sums.roofs.builds.is_some() && g.sums.roofs.raises > g.sums.roofs.mends) {
        let (Some(purse), Some(store), Some(c)) = (g.purse, g.store, cabins.iter().find(|c| Some(c.build) == g.sums.roofs.builds)) else { continue };
        let houses = ((g.sums.roofs.put_in + (g.sums.roofs.raises - g.sums.roofs.mends) * 24.0) / c.hours.max(1.0)).ceil().max(1.0) as f64;
        for (good, n) in &c.buys {
            let ware = ctx.look.facts.find.good_ware[*good];
            if !town.shelf.meets_today(ctx, ware) { continue; }
            let lacks = houses * *n as f64 - ctx.look.books.has(store, *good).to_f64();
            let (Some(price), true) = (asked(ctx, town.id, *good), lacks > 0.0) else { continue };
            // A twentieth of what is in the purse at the most.
            let spend = Coin::from_f64((g.sums.last_coin.to_f64().max(0.0) / 20.0).min(lacks * price * 1.3));
            let (amount, none) = (Amount::from_f64(lacks), (Price::default(), Amount::NONE));
            if spend.is_some() && amount.is_some() { tray.bid(town.id, ware, Bid { who: g.party(), purse, store: Some(store), steps: [(Price::from_f64(price * 1.3), amount), none, none, none], spend, days: market::NO_TRUST, pledge: None }); }
        }
    }
}

/// Could somebody who goes out to clear ground today have a roof before the frost? He has one already, or
/// there are some weeks left in which to build.
pub(crate) fn in_time(ctx: &Ctx, town: &Town, g: &Group) -> bool {
    if g.sums.rooms as f64 >= homes(ctx, g) { return true; }
    by_hand(ctx, town)
}

/// Can one be put up here by hand, and is there time for it this year?
pub(crate) fn by_hand(ctx: &Ctx, town: &Town) -> bool { stands_by_the_frost(&ctx.look, town, ctx.month.0) && ctx.look.board.cabins.get(town.id).is_some_and(|c| !c.is_empty()) }

/// Is a house that is begun in this month up before the ground freezes?
fn stands_by_the_frost(look: &board::Look, town: &Town, month: usize) -> bool {
    let ahead = (look.given(&RAISES_WEEKS) / rate::WEEKS_IN_MONTH).ceil() as usize + 1;
    !(0..=ahead).any(|m| frozen(town, (month + m) % 12))
}

/// Whoever sails to a country where he has to build his house first does so in the months in which it can be
/// built: how many come in this one, beside the mean of the year. Where rooms stand empty all months are alike.
pub(crate) fn sails(look: &board::Look, town: &Town, empty: f64) -> f64 {
    let open = (0..12).filter(|m| stands_by_the_frost(look, town, *m)).count() as f64;
    let rooms = maths::ease(0.0, look.given(&ROOMS_ENOUGH), empty);
    if open <= 0.0 { return 1.0; }
    let now = if stands_by_the_frost(look, town, look.day.month().0 as usize) { 12.0 / open } else { 0.0 };
    maths::lerp(now, 1.0, rooms)
}

/// The part of a group that has no roof when it is freezing or soon will be.
pub(crate) fn winter_finds(ctx: &Ctx, town: &Town, g: &Group) -> f64 {
    let near = (0..2).any(|m| frozen(town, (ctx.month.0 + m) % 12));
    if near { 1.0 - g.roofed() } else { 0.0 }
}

/// What the cold does to those who sleep in the open this month: a rate of dying in a year for somebody of
/// twenty-five who has no roof ([`crate::dying`]).
pub(crate) fn freezes(ctx: &Ctx, town: &Town, g: &Group) -> f64 {
    let t = town.warmth[ctx.month.0] as f64;
    (1.0 - g.roofed()) * ctx.given(&NO_ROOF_KILLS) * ((ctx.given(&NO_ROOF_FROM) - t) / 10.0).max(0.0)
}

/// On the evening on which an old country is laid out: the farmers' houses are theirs, by homes, and
/// those in the streets of whoever stands in the book.
pub(crate) fn as_ever(ctx: &Ctx, first: &board::FirstTown, town: &mut Town) {
    let land = ctx.look.land;
    let mut farms = [0.0f64; 2];
    for h in first.tracts.iter().filter_map(|t| land.tracts.get(*t)).flat_map(|t| &t.homes) {
        farms = [farms[0] + cost::rooms_in(ctx.look.facts, h.build, h.storeys) * h.count as f64, farms[1] + h.count as f64];
    }
    let is_farmer = |g: &Group| g.kind.lives == LivesOn::Land && g.kind.trade.is_none();
    let homes: f64 = town.groups.iter().filter(|g| is_farmer(g)).map(Group::hearths).sum();
    for g in &mut town.groups {
        if is_farmer(g) && homes > 0.0 { g.sums.roofs.farm = farms.map(|x| (x * g.hearths() / homes) as f32); }
        let own = own_rows(ctx, town.id, g);
        g.sums.roofs.street = own.iter().fold([0.0; 2], |s, (_, h)| [s[0] + cost::rooms_in(ctx.look.facts, h.build, h.storeys) as f32 * h.own as f32, s[1] + h.own as f32]);
        (g.sums.rooms, g.sums.lasting) = (g.sums.rooms + g.sums.roofs.rooms(), g.sums.lasting + g.sums.roofs.rooms());
        let in_town: f64 = own.iter().filter(|(street, _)| crate::near::place_of(&ctx.look, *street) == crate::near::IN_TOWN).map(|(_, h)| cost::rooms_in(ctx.look.facts, h.build, h.storeys) * h.own as f64).sum();
        g.means.inside = (in_town / (g.sums.rooms as f64).max(1e-6)) as f32;
    }
}
