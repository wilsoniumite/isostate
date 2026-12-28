//! A farm of one's own: what it takes to come onto it, and what whoever leaves it is paid.
//!
//! Beasts, corn, seed and ground of one's own have an owner ([`board::HoldLine::worth`]), and are taken over like a shop ([`crate::shop`]) or a house.
//!
//! * **Who goes** into another trade, to another town or to rest is paid for his part by those of his own who stay and have it from then on, as far as they have coin beyond
//!   their drawers ([`leaves`]). What they cannot pay for he keeps while he lives in the same town: a weaver with a cow is nothing strange.
//! * **Children** have their portion when they leave home: in kind if they farm in the same town, in coin if they do anything else ([`portion`]). So whoever takes over the farm pays
//!   out his brothers, and nobody pays his parents.
//! * **Who comes** has laid by what a holding costs that a home can live from ([`beginning`]), or he stays what he is. He weighs it once a year like any other change of trade
//!   (`learning::change_trade`), by what he would have there himself, as a beginner, on ground that he can get. Whoever has nothing goes to work for a farmer, or out to where nobody
//!   has been, and claims what he can break ([`crate::own`]).
//!
//! Until 28 December 2026 whoever had idle hours became a farmer within weeks, and had an equal part of what all of them had.

use crate::given::*;
use crate::group::{Group, MEN, WOMEN};
use crate::hours::effect;
use crate::stakes::{could_lay_out, to_spare};
use crate::town::{Ctx, Town};
use base::*;
use board::HoldLine;

/// What a group has on the land of the town in which it lives.
fn holds<'a>(ctx: &'a Ctx, g: &Group) -> Option<&'a HoldLine> { ctx.look.board.holds(g.id).filter(|h| h.town == g.kind.town && h.worth > 0.0) }

/// Pounds for which what each home of a group has on the land would go.
pub(crate) fn each_has(ctx: &Ctx, g: &Group) -> f64 { holds(ctx, g).map_or(0.0, |h| h.worth as f64) / g.homes().max(1e-6) }

/// So large a part of a group goes, and gives up its part of what all of them have on the land. The coin that those who stay pay for it, and the part of all of it that nobody has paid
/// for: that is theirs still if they stay `near`.
pub(crate) fn leaves(ctx: &Ctx, g: &mut Group, share: f64, near: bool) -> (Coin, f32) {
    let Some(h) = holds(ctx, g) else { return (Coin::NONE, 0.0) };
    let theirs = h.worth as f64 * share.clamp(0.0, 1.0);
    let pays = Coin::from_f64(theirs.min(to_spare(ctx.look.givens, g).coin)).min(g.sums.last_coin.at_least_none());
    g.sums.last_coin -= pays;
    (pays, if near && theirs > 0.0 { (share * (1.0 - pays.to_f64() / theirs).clamp(0.0, 1.0)) as f32 } else { 0.0 })
}

/// So large a part of what a family has on the land is the portion of those who leave home: the ground itself with all that is on it for whoever farms here, and
/// coin for whoever does not.
pub(crate) fn portion(ctx: &Ctx, g: &mut Group, share: f64, farms_here: bool) -> (Coin, f32) {
    if farms_here { (Coin::NONE, if holds(ctx, g).is_some() { share.clamp(0.0, 1.0) as f32 } else { 0.0 }) } else { (leaves(ctx, g, share, false).0, 0.0) }
}

/// A farm as it looks to somebody who has never had one.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Beginning {
    /// Pounds that he has to lay out for the beasts and the seed of a holding.
    pub needs: f64,
    /// Pounds that a home would have there in a year: from the ground, and for the hours that it leaves.
    pub pays: f64,
    /// The part of the homes of his group that could lay out so much.
    pub able: f64,
}

/// What it would be for a home of this group to begin on a holding that feeds one. None where nobody farms, or none is to be had.
pub(crate) fn beginning(ctx: &Ctx, town: &Town, g: &Group) -> Option<Beginning> {
    let line = ctx.look.board.to_farm.get(town.id).filter(|l| l.stock > 0.0 && l.place > 0.0)?;
    let (field, ha) = (ctx.kit.field?, ctx.given(&FARM_HA));
    let asks = ctx.kit.trade(field).strength;
    // Hours of a year that two people have for it, as work of a hand that knows it.
    let hours = crate::working::year(town) * (effect(ctx, town, MEN, asks) + ctx.given(&HER_YEAR) * effect(ctx, town, WOMEN, asks));
    let begins = crate::hours::grade(ctx, ctx.given(&NEW_HAND));
    // What a hectare brings those who know how, less the rent, and as a beginner does it.
    let ground = (line.brings as f64 * begins - line.rent as f64) * ha;
    // The rest of the year he works for others, as a farm hand and as far as one finds a place.
    let now = &town.trades[field.index()];
    let hire = (hours - ha * line.hours as f64).max(0.0) * now.hour * now.place.min(1.0) * begins;
    // A farm hand who has a cow already brings her along.
    let needs = (line.stock as f64 * ha - each_has(ctx, g)).max(0.0);
    // Of those who ask some find none, and have what a farm hand has.
    let pays = line.place as f64 * ground.max(0.0) + hire + (1.0 - line.place as f64) * (hours.min(ha * line.hours as f64)) * now.hour * now.place.min(1.0) * begins;
    Some(Beginning { needs, pays, able: if needs > 0.0 { could_lay_out(ctx.look.givens, g, needs) } else { 1.0 } })
}
