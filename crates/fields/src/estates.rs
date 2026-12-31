//! Farmland that changes hands for coin (design pages 11 and 14).
//!
//! Five people sell ground, each for a reason of his own.
//!
//! * **Farmers after a bad year.** The barn is empty before the new corn is in, the wages are due,
//!   and no bank lends. They sell a field to somebody who has coin, and farm it on as his tenants.
//! * **A family that is behind with what it owes**, and has a field of its own to sell. If it is one
//!   of its neighbours who buys, he works it from then on. If it is somebody from the town the
//!   family stays, as his tenant. (A family that goes hungry does not wait for a buyer: `held::sales`.)
//! * **A landlord who lives beyond his rents.** When his purse is empty a part of the estate goes.
//! * **A lender who has taken land for a debt.** A bank is no farmer. It has the rent until somebody
//!   buys.
//! * **An heir who wants a trade and no field**: among his coin, since what the dead leave goes to
//!   those who come after them by parts (`people::passing`), and whoever of them is short sells.
//!
//! And whoever has more coin than he needs buys, if the rent is enough for him: `people` asks each
//! group, on a day of its own. So the ground of those who do badly goes to those who do well, and
//! a merchant's grandson is a squire.
//!
//! What a hectare costs is what it leaves its owner in a year, as the last years tell it
//! ([`TownFarm::land_rent`]), times the years that people pay for in one. In the months before a
//! harvest a farm has taken in next to nothing for a long time, and that is just when it sells: who
//! went by the last months alone would let ground go for pennies. Nobody sets the years. A seller
//! asks what the last one had. If nobody has come within a month he asks a little less, and
//! if all of it went in a week the next one asks a little more ([`TownFarm::land_years`]). He does not
//! come down below what keeping it is worth to him.
//!
//! A farmer who buys what he has rented until now pays no more rent for it. What he buys beyond
//! that he lets to whoever works it, like any landlord ([`into_hands`]).
//!
//! Coin and ground go from one to the other in the open: the buyer pays the seller's purse and says
//! so (`Call::GroundSold`), and that notary the rent is written in his name.

use crate::given::*;
use crate::held;
use crate::owners::{self, Notary, Lease};
use crate::plot::DAYS;
use crate::prices;
use crate::town::*;
use base::*;
use board::{Call, Happening, LivesOn, Look, Thing, Tray, What};
use books::{BookAct, Leased, Terms};
use facts::LoanKind;
use serde::{Deserialize, Serialize};

/// Why somebody sells.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Seller { Taken, BadYear, Behind, Spends }

impl Seller {
    fn word(self) -> &'static str {
        match self {
            Seller::Taken => "fields.sells.taken",
            Seller::BadYear => "fields.sells.bad_year",
            Seller::Behind => "fields.sells.behind",
            Seller::Spends => "fields.sells.spends",
        }
    }
}

/// Ground that is up for sale in a town. One seller at a time: a town has one notary.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Sale {
    pub by: Party,
    pub why: Seller,
    pub m2: i64,
    pub left: i64,
    pub since: Day,
}

/// Who of the owners of a town's ground needs coin more than ground, with how much of it he would
/// part with, his purse and the reason.
fn who_sells(look: &Look, town: TownId, tf: &TownFarm, leases: &[Lease]) -> Option<(Party, PurseId, i64, Seller)> {
    // A bank first: it has no use for land.
    if let Some(l) = leases.iter().filter(|l| matches!(l.to, Party::Bank(_)) && l.m2 > 0).max_by_key(|l| (l.m2, l.id)) { return Some((l.to, l.to_purse, l.m2, Seller::Taken)); }
    // The farmers themselves, when neither the purse nor a loan brings them to the next harvest.
    let purse = tf.purse?;
    let coin = look.books.can_pay(purse).to_f64();
    let reserve = tf.outlay as f64 * look.given(&KEEP_WEEKS);
    let theirs = unlet(tf, leases);
    let price = tf.land_m2();
    if coin < reserve * 0.3 && price > 0.0 && theirs > 0.0 && tf.rent > 0.0 {
        let m2 = ((reserve * 0.6 - coin) / price).min(theirs * look.given(&SELLS_AT_ONCE));
        if m2 >= SMALLEST_M2 { return Some((Party::Farms(town), purse, m2 as i64, Seller::BadYear)); }
    }
    // A family that has not paid for two quarters. The one that has most of its own sells first.
    let behind = |h: &held::Held| {
        let who = Party::Group(h.group);
        look.books.owes(who).into_iter().map(|d| look.books.deal(d)).any(|d| d.to == Party::Farms(town) && d.missed > 1 && matches!(d.terms, Terms::Lease { .. }))
    };
    let owns = tf.small.held.iter().filter(|h| h.owned as f64 * 10_000.0 * look.given(&SELLS_AT_ONCE) >= SMALLEST_M2 && behind(h)).max_by(|a, b| a.owned.total_cmp(&b.owned).then(b.group.cmp(&a.group)));
    if let Some((h, purse)) = owns.and_then(|h| Some((h, look.books.purse_at(Party::Group(h.group), town)?))) {
        return Some((Party::Group(h.group), purse, (h.owned as f64 * 10_000.0 * look.given(&SELLS_AT_ONCE)) as i64, Seller::Behind));
    }
    // Then a landlord whose purse is nearly empty, the one with least in it for what he spends.
    let poor = |l: &Lease| -> Option<f64> {
        let Party::Group(g) = l.to else { return None };
        let g = look.board.groups.get(g).filter(|g| g.gone.is_none())?;
        let a_year = (g.income.iter().copied().sum::<ByYear<f32>>() * (g.women + g.men + g.children) as f32).to_f64();
        let months = g.coin.to_f64() / a_year.0.max(1e-6) * 12.0;
        (a_year.is_some() && months < look.given(&SELLS_BELOW_MONTHS)).then_some(months)
    };
    let (l, _) = leases.iter().filter_map(|l| Some((l, poor(l)?))).min_by(|a, b| a.1.total_cmp(&b.1).then(a.0.id.cmp(&b.0.id)))?;
    let m2 = (l.m2 as f64 * look.given(&SELLS_AT_ONCE)).max(SMALLEST_M2.min(l.m2 as f64));
    (m2 >= SMALLEST_M2).then_some((l.to, l.to_purse, m2 as i64, Seller::Spends))
}
/// Square metres that neither a landlord nor a family has: the great farm's own.
fn unlet(tf: &TownFarm, leases: &[Lease]) -> f64 { ((tf.farmed_ha - tf.small.owned()) as f64 * 10_000.0 - leases.iter().map(|l| l.m2 as f64).sum::<f64>()).max(0.0) }

/// A field of an acre or so. Nobody rides to the notary for less.
const SMALLEST_M2: f64 = 4000.0;

/// Once a month: the last sale is looked at, and whoever needs coin puts ground up.
pub(crate) fn month(look: &Look, town: TownId, tf: &mut TownFarm, out: &mut Tray) {
    let leaves = (owners::leaves_m2(tf) * 10_000.0) as f32;
    if tf.land_years <= 0.0 { (tf.land_years, tf.land_rent) = (look.given(&LAND_YEARS) as f32, leaves); }
    tf.land_rent += (leaves - tf.land_rent) * (28.0 / DAYS as f64 / look.given(&LAND_REMEMBERS)) as f32;
    if let Some(s) = tf.sale.take() {
        // Half of it gone is what a seller hopes for in a month. More, and he was too cheap.
        let gone = 1.0 - s.left as f64 / s.m2.max(1) as f64;
        let by = 1.0 + (gone - 0.5) * 2.0 * look.given(&LAND_MOVES);
        // But nobody sells for less than the ground is worth to him if he keeps it and has its rent
        // year by year. Then it stays unsold, and he has to find his coin elsewhere.
        tf.land_years = (tf.land_years as f64 * by).max(1.0 / prices::patience(look, tf.key).max(0.01)) as f32;
    }
    let leases = owners::leases(look, Party::Farms(town));
    let Some((by, purse, m2, why)) = who_sells(look, town, tf, &leases) else { return };
    let price = tf.land_m2();
    let coin = Coin::from_f64(price * m2 as f64);
    if coin.is_none() { return; }
    tf.sale = Some(Sale { by, why, m2, left: m2, since: look.day });
    let a_year = ByYear::of(tf.land_rent as f64 / 10_000.0 * m2 as f64).kept();
    out.call(Call::GroundForSale { by, purse, town, m2, coin, a_year, until: look.day + 21, why: Said::new(why.word()).with(Arg::Town(town)) });
}

/// Somebody has paid for some of it. The rent is his from tonight.
#[allow(clippy::too_many_arguments)]
pub(crate) fn sold(look: &Look, town: TownId, tf: &mut TownFarm, by: Party, to: Party, to_purse: PurseId, m2: i64, coin: Coin, notary: &mut Notary, out: &mut Tray) {
    let who = Party::Farms(town);
    let why = match &mut tf.sale {
        Some(s) if s.by == by => {
            s.left = (s.left - m2).max(0);
            s.why
        }
        _ => if by == who { Seller::BadYear } else { Seller::Spends },
    };
    let sold = m2 as f32 / 10_000.0;
    // What was his before is so much less.
    let works = matches!(to, Party::Group(g) if look.board.groups.get(g).is_some_and(|g| g.lives_on == LivesOn::Land));
    let mut left = sold;
    // Whoever put it up may have moved in with others since then. They have his coin and his ground, and it goes off theirs.
    let owner = match by { Party::Group(g) => Party::Group(look.board.heir_of(g).unwrap_or(g)), _ => by };
    match (why, owner) {
        (Seller::Behind, Party::Group(g)) => {
            let old = tf.small.row(g);
            let ha = sold.min(old.owned);
            old.owned -= ha;
            // To a neighbour the field itself goes, and not only the rent of it.
            if works { old.ha -= ha; }
            if let (true, Party::Group(buyer)) = (works, to) {
                let new = tf.small.row(buyer);
                (new.ha, new.owned) = (new.ha + ha, new.owned + ha);
                left -= ha;
            }
        }
        (Seller::BadYear, _) => {
            notary.own += m2;
            left -= into_hands(tf, to, works, sold);
        }
        _ => {
            notary.less(look, owner, m2);
            let his = into_hands(tf, to, works, sold);
            left -= his;
            tf.let_share = (tf.let_share - his / tf.farmed_ha.max(1.0)).max(0.0);
        }
    }
    if left > 1e-3 {
        notary.more(look, to, to_purse, (left as f64 * 10_000.0) as i64);
        // What was let before and is let still is no more of it.
        if matches!(why, Seller::BadYear | Seller::Behind) { tf.let_share = (tf.let_share + left / tf.farmed_ha.max(1.0)).min(1.0); }
    }
    let ha = m2 as f64 / 10_000.0;
    let name = |p: Party| match p {
        Party::Group(g) => Arg::Group(g),
        Party::Bank(_) => Arg::Phrase(Word::new("fields.who.bank")),
        _ => Arg::Phrase(Word::new("fields.who.farmers")),
    };
    out.tell(Happening {
        day: look.day,
        what: What::LandSold,
        of: vec![Thing::Town(town)],
        at: look.board.towns.get(town).map(|t| t.middle),
        said: Said::new("fields.land.sold").with(name(to)).with(Arg::Number(ha, Unit::Hectares)).with(Arg::Town(town)).with(Arg::Coin(coin)).with(name(by)),
        because: Some(Said::new(why.word()).with(Arg::Town(town))),
        weight: (ha / tf.farmed_ha.max(1.0) as f64 * 100.0).min(2.0) as f32,
    });
}

/// A farmer who buys has first of all what he works already and paid rent for. Gives those hectares.
fn into_hands(tf: &mut TownFarm, to: Party, works: bool, ha: f32) -> f32 {
    let (true, Party::Group(buyer)) = (works, to) else { return 0.0 };
    let h = tf.small.row(buyer);
    let his = ha.min((h.ha - h.owned).max(0.0));
    h.owned += his;
    his
}

/// A lender (`by`, with his purse) takes ground of `from` for a debt that was not paid. It is his at what it would have
/// fetched, and whoever worked it works it on and pays him rent until he has sold it: the farms, or the family whose field
/// it was, who are his tenants from tonight. A neighbour is told what the ground does not cover, for only that is lost to him.
pub(crate) fn taken(look: &Look, town: TownId, tf: &mut TownFarm, [(by, to_purse), (from, _)]: [(Party, PurseId); 2], coin: Coin, notary: &mut Notary, out: &mut Tray) {
    let price = tf.land_m2();
    let own = notary.own as f64;
    // Another lender may have been there before him tonight.
    let has = if let Party::Group(g) = from { tf.small.row(g).owned.max(0.0) as f64 * 10_000.0 } else { (unlet(tf, notary.leases(look)) - own).max(0.0) };
    let m2 = if price > 0.0 { (coin.to_f64() / price).min(has) as i64 } else { 0 };
    let lost = coin - Coin::from_f64(m2 as f64 * price);
    if matches!(by, Party::Group(_)) && lost >= Coin(ONE) { out.call(Call::NotPaid { who: from, to: by, lost, lent: Some(LoanKind::Safe) }); }
    if m2 <= 0 { return; }
    if let Party::Group(g) = from { tf.small.row(g).owned -= m2 as f32 / 10_000.0; } else { notary.own += m2; }
    notary.more(look, by, to_purse, m2);
    let ha = m2 as f64 / 10_000.0;
    tf.let_share = (tf.let_share + ha as f32 / tf.farmed_ha.max(1.0)).min(1.0);
    out.tell(Happening {
        day: look.day,
        what: What::LandTaken,
        of: vec![Thing::Town(town)],
        at: look.board.towns.get(town).map(|t| t.middle),
        said: match from {
            Party::Group(g) => Said::new("fields.land.taken_of").with(Arg::Number(ha, Unit::Hectares)).with(Arg::Town(town)).with(Arg::Coin(coin)).with(Arg::Group(g)),
            _ => Said::new("fields.land.taken").with(Arg::Number(ha, Unit::Hectares)).with(Arg::Town(town)).with(Arg::Coin(coin)),
        },
        because: Some(Said::new(if matches!(from, Party::Group(_)) { "fields.because.debt_of_family" } else { "fields.because.debt" })),
        weight: (ha / tf.farmed_ha.max(1.0) as f64 * 50.0).min(3.0) as f32,
    });
}

impl TownFarm {
    /// Pounds for a square metre of farmland round here.
    pub fn land_m2(&self) -> f64 { self.land_rent as f64 / 10_000.0 * self.land_years as f64 }
    /// Pounds for a hectare of a piece that is let for so much, where most is let at `rent`.
    pub fn land_ha(&self, let_for: f32) -> f64 { self.land_m2() * 10_000.0 * (let_for.max(0.0) / self.rent.max(1e-3)) as f64 }
}

/// What a lease comes to for so many square metres at the rent of today.
pub(crate) fn terms(tract: TractId, m2: i64, a_m2: f64) -> Terms { Terms::Lease { what: Leased::Farm { tract, m2 }, a_month: ByYear::of(a_m2 * m2 as f64).a_month().kept() } }

/// Ends a deal of the farms.
pub(crate) fn ends(who: Party, deal: DealId, out: &mut Tray) { out.book(who, TAG_DEAL, BookAct::End { deal }); }
