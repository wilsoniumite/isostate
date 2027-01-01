//! Coin for somebody who means to begin something ([`board::Call::Stake`]).
//!
//! A mill, a line or a bank begins with other people's coin. Whoever means to begin one says
//! in a town how much it takes, what it should earn and until when they wait. Every group of
//! that town thinks about it once, on its own day of the week. It joins with a part of what it
//! has beyond what it keeps in the drawer, if the thing should earn more than the group asks for
//! waiting: the more it should earn, the larger the part, and never all, so what is to spare
//! is spread over several of those who ask. Those of its homes join whose part brings more, beyond what they ask, than the hours are worth that it costs them
//! ([`cost::Part`]): the well-off home comes in and its neighbour stays out. Whoever joins pays and has its share written down
//! on the same day.
//!
//! It is told what the thing should earn, and believes it, but for what such promises have cost it so far:
//! that comes on top of what it asks for waiting ([`judging::asks`], [`crate::placed`]). So after calm
//! years any mill finds its coin, and after a crash not even a good one. And some always believe more than they are told, and
//! some less (`judging::Temper::hopes`), so a folly finds its owners among those who think well of everything.
//!
//! A line is another matter for whoever holds ground beside it. His corn is cheaper to cart and his
//! field worth more once it is there, and so he puts coin into a road that nobody else would touch:
//! as much as makes up, with what it earns, for what he asks for waiting, and no more than his part of
//! the ground is of all of it. What a road does for his neighbour he leaves to his neighbour.
//!
//! What was put in is no loss of income. It comes back as shares, and those are income.
//!
//! **Farmland** is offered in the same way ([`board::Call::GroundForSale`]). It cannot burn or fail,
//! so people ask far less of it than of a mill: a farmer who has done well, a merchant who has made
//! his fortune and a widow with some coin buy ground, and live from its rent.

use crate::TAG_STAKE;
use crate::given::*;
use crate::group::{Group, whole};
use crate::placed::PutIn;
use crate::town::{Ctx, Town};
use base::*;
use board::{Call, Look, Tray};
use books::{BookAct, Deal, Terms, Why};
use facts::{GroundKind, Ware};
use serde::{Deserialize, Serialize};

/// Somebody who asks this town for coin.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub(crate) struct Asker {
    pub by: Party,
    pub purse: PurseId,
    /// Coin asked for in all, and what is still lacking.
    pub coin: Coin,
    pub lacks: Coin,
    /// What a pound in it should earn in a year.
    pub earns: f64,
    /// Pounds a year that it would bring all who hold the ground of this town together, beside that.
    pub along: ByYear<f64>,
    /// Parts in the thing for all that coin.
    pub parts: u32,
    /// Square metres of farmland, if that is what is for sale.
    pub m2: i64,
    /// Whose own shop it is to be, if it is one.
    pub whose: Option<GroupId>,
    pub heard: Day,
    pub until: Day,
}

/// Days in which every group of a town has had its day.
const ROUND: i32 = 7;
/// A share never falls due by the calendar; its owners are paid when something is left over.
const NEVER: i32 = i32::MAX / 4;

impl Town {
    /// Those who have what they wanted, or wait no longer, are forgotten; and who is no more himself, for a part in him would be lost on the day it is paid for. What ground
    /// he had put up is for sale all the same, by whoever has it now.
    pub(crate) fn askers_leave(&mut self, look: &Look) {
        let day = look.day;
        self.askers.retain(|a| a.lacks.is_some() && day <= a.until && day - a.heard <= ROUND && (a.m2 > 0 || look.board.gone_since(a.by).is_none()));
        // Whose the ground is matters only while somebody asks who would gain by a way, and is looked up afresh for the next.
        if !self.askers.iter().any(|a| a.along.is_some()) { self.ground = cost::Ground::default(); }
    }
}

/// What the homes of a group have beyond what each of them keeps in the drawer.
///
/// A group is some hundreds of homes, and of these some have put by ten times as much as others ([`HOMES_DIFFER`]). Reckoned by the mean, nobody in it would have
/// a pound for a mill until all of them together had more than they keep. So it is added up over all of them, as if what they own lay about the middle one by ratio. What
/// is out with others already belongs to those who have most, and is no more there.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Spare {
    /// Pounds, of all of them together; how many homes that is; and what the best off of them has of it.
    pub coin: f64,
    pub homes: f64,
    pub most: f64,
}

impl Spare { pub const NONE: Spare = Spare { coin: 0.0, homes: 0.0, most: 0.0 }; }

/// How likely somebody lies under so many times the usual distance from the middle.
fn under(x: f64) -> f64 { 1.0 / (1.0 + maths::exp(-1.702 * x)) }

/// All that lies in homes of which each has at least so many pounds of it: whether a part in something is worth the trouble everybody asks for his own home, and not for the
/// mean of his street. With nothing asked of them it is all that anybody has beyond the drawer.
pub(crate) fn to_spare(givens: &Givens, g: &Group, least: f64) -> Spare {
    let out = g.holds.placed.iter().map(|p| p.coin.to_f64()).sum::<f64>();
    among([g.homes().max(1.0), g.sums.last_coin.to_f64().max(0.0), out, (g.sums.drawer as f64).max(1e-6)], givens.get(&HOMES_DIFFER).max(0.01), least)
}

/// So many homes have so many pounds in the purse and out with others, and keep so many in the drawer, all of them together.
fn among([homes, coin, out, keeps]: [f64; 4], differ: f64, least: f64) -> Spare {
    let own = coin + out;
    if own <= 0.0 { return Spare::NONE; }
    let far = (maths::ln(own / (keeps + least * homes)) + 0.5 * differ * differ) / differ;
    let they = homes * under(far - differ);
    // Less than one home is nobody.
    if least > 0.0 && they < 1.0 { return Spare::NONE; }
    let beyond = own * under(far) - keeps * under(far - differ);
    let spare = (beyond - out).clamp(0.0, coin);
    // The best off of so many lies about so far from the middle.
    let steps = maths::sqrt(2.0 * maths::ln(homes.max(2.0)));
    let best = own / homes * maths::exp(differ * steps - 0.5 * differ * differ) - keeps / homes;
    Spare { coin: spare, homes: they.max(1.0), most: best.clamp(0.0, spare) }
}

/// The same for its line on the board: pounds, and how many of its homes have any.
pub(crate) fn spares(givens: &Givens, g: &Group) -> [f32; 2] {
    if g.purse.is_none() || g.kind.lives == board::LivesOn::Study { return [0.0; 2]; }
    let spare = to_spare(givens, g, 0.0);
    [spare.coin, spare.homes].map(|n| n as f32)
}

/// The most of that which goes into any one thing: the bold put in more.
pub(crate) fn into_one(givens: &Givens, g: &Group) -> f64 { (givens.get(&INTO_ONE) * g.temper.bold).min(1.0) }

/// Pounds that the best off of its homes could lay out for a shop of its own ([`GroupLine::one_home`]).
pub(crate) fn one_home(givens: &Givens, g: &Group) -> f64 { if g.purse.is_none() || g.kind.lives == board::LivesOn::Study { 0.0 } else { to_spare(givens, g, 0.0).most } }

/// Of its homes the part that could each lay out so much beyond what it keeps in the drawer, by how homes of one group differ ([`to_spare`]). What is out with others already is
/// not at hand.
pub(crate) fn could_lay_out(givens: &Givens, g: &Group, pounds: f64) -> f64 {
    let homes = g.homes().max(1.0);
    let coin = g.sums.last_coin.to_f64().max(0.0) / homes;
    if coin <= 0.0 || g.purse.is_none() { return 0.0; }
    let differ = givens.get(&HOMES_DIFFER).max(0.01);
    let needs = pounds + (g.sums.drawer as f64).max(0.0) / homes;
    if needs <= 0.0 { return 1.0; }
    // They lie about the middle one by ratio, and the mean of such homes stands above the middle one.
    under((maths::ln(coin / needs) - 0.5 * differ * differ) / differ)
}

/// Pounds that a group would put into one thing that earned without end, for its line on the board, and how many of its homes would. Whose part would not be worth
/// the hours that it costs keeps out ([`cost::Part`]). What a thing earns nobody knows yet, so it is asked of the usual one.
pub(crate) fn at_most(givens: &Givens, day: Day, g: &Group, part: cost::Part) -> Spare {
    if g.purse.is_none() || g.kind.lives == board::LivesOn::Study { return Spare::NONE; }
    let into_one = into_one(givens, g);
    let least = part.usual(judging::asks(g.temper.patience(), g.fears(givens, day, judging::On::Share)));
    let spare = to_spare(givens, g, least / (into_one * cost::parts::HALF_JOINS).max(1e-9));
    Spare { coin: spare.coin * into_one, ..spare }
}

pub(crate) fn week(ctx: &Ctx, town: &mut Town, g: &mut Group, tray: &mut Tray) {
    let Some(purse) = g.purse else { return };
    if town.askers.is_empty() || g.kind.lives == board::LivesOn::Study {
        return;
    }
    // Ground does not fail.
    let (waits, fears) = (g.temper.patience(), g.fears(ctx.look.givens, ctx.day, judging::On::Share));
    let into_one = into_one(ctx.look.givens, g);
    let Spare { coin: mut spare, most, .. } = to_spare(ctx.look.givens, g, 0.0);
    let mut has = ctx.look.books.can_pay(purse);
    let luck = ctx.luck(g.key, "coin for a venture");
    let ground = if town.askers.iter().any(|a| a.along.is_some()) { town.ground.part(&ctx.look, g.id) } else { 0.0 };
    let hopes = if g.temper.hopes > 0.0 { g.temper.hopes } else { 1.0 };
    for (n, a) in town.askers.iter_mut().enumerate() {
        if spare <= 0.0 || !has.is_some() {
            return;
        }
        // Heard on one evening, thought about on one of the seven days after it.
        let theirs = (1..=ROUND).contains(&(ctx.day - a.heard)) && ctx.day <= a.until;
        // Ground is as safe as anything there is, where a court says whose it is.
        let asks = if a.m2 > 0 { waits * ctx.given(&GROUND_ASKS) / cost::by_court(&ctx.look).max(0.1) } else { judging::asks(waits, fears) };
        // What a field brings anybody can see.
        let earns = if a.m2 > 0 { a.earns } else { a.earns * hopes };
        // Whoever means to have a shop of his own asks nobody but himself. He puts in all that he has.
        if a.whose.is_some_and(|w| w != g.id) { continue; }
        let his = a.whose.is_some();
        if !theirs || a.parts == 0 || a.by == g.party() || (earns <= asks && !(ground * a.along).is_some()) {
            continue;
        }
        // People weigh a plan differently. Not everybody likes the look of it.
        let likes = luck.nth(n as i64).between(0.0, 2.0);
        let of_it = if earns > asks { into_one * (1.0 - asks / earns) * likes } else { 0.0 };
        // A home that joins has a part that is worth its hours, and keeps out where it is not. Land it buys by the acre, and one deed is written for all.
        let for_its_shares = if his { most } else if a.m2 > 0 || of_it <= 0.0 { spare * of_it } else { (to_spare(ctx.look.givens, g, town.times.part.least(asks, earns) / of_it).coin * of_it).min(spare) };
        let for_its_road = if (ground * a.along).is_some() {
            // The list is cried out every fortnight. What they gave the last time they have given.
            let has: u32 = ctx.look.books.owners(a.by).iter().filter(|o| o.1 == g.party()).map(|o| o.3).sum();
            let gave = has as f64 * a.coin.to_f64() / a.parts as f64;
            (cost::would_put_in(ground * a.along, earns, asks).min(a.coin.to_f64() * ground + gave) - gave).clamp(0.0, spare)
        } else {
            0.0
        };
        let gives = for_its_shares.max(for_its_road);
        // Whole parts, each for its share of the coin asked for. The odd one goes by luck, so
        // that those who can spare less than a part each still bring together what they would.
        let wants = gives.min(a.lacks.to_f64()) * a.parts as f64 / a.coin.to_f64().max(1e-9);
        let costs = |parts: u32| Coin(((a.coin.0 as i128 * parts as i128 + a.parts as i128 - 1) / a.parts as i128) as i64);
        let most = Coin::from_f64(spare).min(a.lacks).min(has);
        let parts = Some(whole(wants, luck.nth(1000 + n as i64))).filter(|p| costs(*p) <= most).unwrap_or(wants as u32);
        let pays = costs(parts);
        if parts == 0 || pays > most {
            continue;
        }
        if a.m2 > 0 {
            let farmland = ctx.look.facts.ware(Ware::Ground(GroundKind::Farm));
            tray.book(g.party(), TAG_STAKE, BookAct::Pay { from: purse, to: a.purse, most: pays, why: Why::Bought(farmland) });
            let m2 = (a.m2 as i128 * parts as i128 / a.parts as i128) as i64;
            tray.call(Call::GroundSold { by: a.by, to: g.party(), to_purse: purse, town: town.id, m2, coin: pays });
            a.lacks -= pays;
            g.sums.last_coin -= pays;
            has -= pays;
            spare -= pays.to_f64();
            continue;
        }
        tray.book(g.party(), TAG_STAKE, BookAct::Pay { from: purse, to: a.purse, most: pays, why: Why::Founded });
        tray.book(
            g.party(),
            TAG_STAKE,
            BookAct::Agree(Deal {
                key: g.key.and(books::key_of_party(a.by).0).and(ctx.day.0 as i64 as u64),
                from: a.by,
                from_purse: a.purse,
                to: g.party(),
                to_purse: purse,
                terms: Terms::Owned { of: a.by, parts },
                since: ctx.day,
                until: None,
                every: NEVER,
                behind: Coin::NONE,
                missed: 0,
                ended: None,
            }),
        );
        a.lacks -= pays;
        g.sums.last_coin -= pays;
        has -= pays;
        spare -= pays.to_f64();
        g.holds.owns = true;
        g.holds.put_in.push(PutIn { with: a.by, coin: pays, day: ctx.day });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Three hundred homes that all together have next to nothing beyond their drawers.
    #[test]
    fn the_well_off_home_comes_in_and_its_neighbour_stays_out() {
        let asked = |least: f64| among([300.0, 300.0, 0.0, 290.0], 0.9, least);
        let (any, one) = (asked(0.0), asked(1.0));
        assert!(any.coin > 0.0 && any.homes > one.homes && one.homes >= 1.0, "{any:?} {one:?}");
        assert!(one.coin < any.coin && one.coin >= one.homes, "each of them has a pound: {one:?}");
        assert_eq!(asked(1000.0).coin, 0.0);
        // In a land with a thousandth of the coin an hour is worth a thousandth, and the same homes come.
        let poor = among([300.0, 0.3, 0.0, 0.29], 0.9, 0.001);
        assert!((poor.homes - one.homes).abs() < 1e-6 && (poor.coin * 1000.0 - one.coin).abs() < 1e-6);
    }
}
