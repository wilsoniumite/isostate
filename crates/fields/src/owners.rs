//! Who owns the farms and the ground, and what each gets (design pages 11 and 14).
//!
//! The great farm of a town belongs by parts to those there who live from a business or from
//! rents. Some of the ground belongs to landlords: they have a lease each, over so many of the
//! town's hectares, and are paid what a hectare leaves. Ground that a family has won from the
//! wild is its own ([`crate::held`]), so at the frontier hardly anybody pays rent and in the old
//! country many do. When a common is fenced most of it goes to the landlords.
//!
//! A lease runs for some years. Before it is over the ground is let afresh on the town's
//! market for farmland, where everybody can see what a field pays. A landlord is no actor of
//! his own in the program, so he is spoken for here. Land is also sold outright ([`estates`]), and
//! passes on by fencing and by inheritance.
//!
//! Coin is kept for the weeks of wages until the next harvest is sold. What is over goes to
//! the owners a part at a time, so that the harvest is not spent in the week it is sold.

use crate::estates;
use crate::given::*;
use crate::held::Small;
use crate::lay::Lay;
use crate::prices;
use crate::town::*;
use base::*;
use board::{Call, LivesOn, Look, Plan, ProjectWhat, Tray};
use books::{BookAct, Deal, Leased, Terms};
use cost::roll::{Place, Roll};
use facts::{GroundKind, Ware};
use market::{Ask, Bid};
use std::collections::BTreeMap;

/// Ground that the farms of a town hold for a landlord.
pub(crate) struct Lease {
    pub id: DealId,
    pub key: Key,
    pub to: Party,
    pub to_purse: PurseId,
    pub tract: TractId,
    pub m2: i64,
    pub a_month: ByMonth<Coin>,
    pub until: Option<Day>,
}

impl Lease {
    fn of(id: DealId, d: &Deal) -> Option<Lease> {
        let Terms::Lease { what: Leased::Farm { tract, m2 }, a_month } = d.terms else { return None };
        Some(Lease { id, key: d.key, to: d.to, to_purse: d.to_purse, tract, m2, a_month, until: d.until })
    }
}

pub(crate) fn leases(look: &Look, who: Party) -> Vec<Lease> { look.books.owes(who).into_iter().filter_map(|id| Lease::of(id, look.books.deal(id))).collect() }

/// What one day makes of the leases of a town's farms.
///
/// Two people may buy of one estate on the same day, a part of it may be measured again, and the rent let
/// down for want of coin. The books still say what they said in the morning. So all of it is brought
/// to one table, and each lease is written once: whoever wrote it for every buyer by himself would
/// give the first one's field back to the seller when the second one comes.
///
/// What is let afresh does not come here: the books do that in one stroke with the trade ([`BookAct::LetAnew`]).
pub(crate) struct Notary {
    town: TownId,
    /// What landlords have let to the farms, fetched once a day and only when somebody asks.
    leases: Option<Vec<Lease>>,
    by_deal: BTreeMap<DealId, Moved>,
    /// Who has land here for the first time, with his purse and so many square metres. And for how much a
    /// square metre it is let and until when, where it was let before.
    new: BTreeMap<Party, (PurseId, i64, Option<(f64, Option<Day>)>)>,
    /// Of the ground that nobody has a rent of, so much has gone.
    pub own: i64,
}
#[derive(Default)]
struct Moved {
    goes: i64,
    comes: i64,
    /// Measured again: so many square metres. And let at so much for one.
    measured: Option<i64>,
    rent: Option<f64>,
}

impl Notary {
    pub fn of(town: TownId) -> Notary { Notary { town, leases: None, by_deal: BTreeMap::new(), new: BTreeMap::new(), own: 0 } }

    pub fn leases(&mut self, look: &Look) -> &[Lease] { self.leases.get_or_insert_with(|| leases(look, Party::Farms(self.town))) }

    /// Of all that a landlord has let to the farms so many square metres are his no longer.
    pub fn less(&mut self, look: &Look, by: Party, m2: i64) {
        self.leases(look);
        let mut left = m2;
        for l in self.leases.iter().flatten().filter(|l| l.to == by) {
            let m = self.by_deal.entry(l.id).or_default();
            let n = left.min(l.m2 - m.goes).max(0);
            m.goes += n;
            left -= n;
        }
    }

    /// Somebody has so much more. Beside what he has already it is one lease with that, the one that runs longest.
    pub fn more(&mut self, look: &Look, to: Party, to_purse: PurseId, m2: i64) {
        self.leases(look);
        match self.leases.iter().flatten().filter(|l| l.to == to).max_by_key(|l| (l.until, l.id)) {
            Some(l) => self.by_deal.entry(l.id).or_default().comes += m2,
            None => self.new.entry(to).or_insert((to_purse, 0, None)).1 += m2,
        }
    }

    /// The land of these leases sells in a town that had no farms of its own yet. It has the landlords that it
    /// had, at the rent that they had, wherever they live. Of all that is let there each has a part by what
    /// was his. Without them all of it fell to whoever was the first to come there to live on rents.
    pub fn along(&mut self, leases: Vec<(Lease, f32)>, m2: i64) {
        let weights: Vec<f64> = leases.iter().map(|(l, share)| l.m2 as f64 * *share as f64).collect();
        for ((l, _), n) in leases.into_iter().zip(share_out(m2, &weights)) {
            if n <= 0 || l.m2 <= 0 { continue; }
            let rent = l.a_month.a_year().0 / l.m2 as f64;
            self.new.entry(l.to).or_insert((l.to_purse, 0, Some((rent, l.until)))).1 += n;
        }
    }

    /// Writes it all down, as so much more or less on each lease and not as new terms, since what was sold last night is written
    /// on the same morning. What has come is let at the rent for which it was bought. If the farms
    /// cannot pay that the new landlord lets off a part, as every landlord does ([`month`]).
    pub fn write(self, look: &Look, tf: &TownFarm, out: &mut Tray) {
        let who = Party::Farms(self.town);
        for (id, m) in self.by_deal {
            let Some(l) = Lease::of(id, look.books.deal(id)) else { continue };
            let left = (m.measured.unwrap_or(l.m2) - m.goes).max(0);
            // A corner of a hundredth is not worth a lease of its own.
            if m.goes > 0 && m.comes == 0 && left * 100 <= l.m2 {
                estates::ends(who, id, out);
                continue;
            }
            let had = m.rent.unwrap_or(l.a_month.a_year().0 / l.m2.max(1) as f64);
            let a_year = had * left as f64 + tf.land_rent as f64 / 10_000.0 * m.comes as f64;
            out.book(who, TAG_DEAL, BookAct::Fields { deal: id, m2: left + m.comes - l.m2, a_month: ByYear::of(a_year).a_month().kept() - l.a_month, until: None });
        }
        let (Some(purse), Some(tract)) = (tf.purse, home_tract(look, self.town)) else { return };
        for (to, (to_purse, m2, was)) in self.new {
            let key = tf.key.and(key_of("bought").0).and(books::key_of_party(to).0).and(look.day.0 as i64 as u64);
            let years = look.given(&LEASE_YEARS) * look.chance.who(key).why("let for").between(0.7, 1.3);
            let (rent, until) = was.unwrap_or((tf.land_rent as f64 / 10_000.0, None));
            let lease = deal(key, who, purse, to, to_purse, estates::terms(tract, m2, rent), 91, look.day);
            out.book(who, TAG_DEAL, BookAct::Agree(Deal { until: until.or(Some(look.day + (years * rate::YEAR) as i32)), ..lease }));
        }
    }
}

pub fn month(look: &Look, lay: &Lay, town: TownId, tf: &mut TownFarm, notary: &mut Notary, out: &mut Tray) {
    let Some(purse) = tf.purse else { return };
    let who = Party::Farms(town);
    let books = look.books;
    let coin = books.can_pay(purse).to_f64();

    let mut hands = Roll::of(books, who);
    let a_week = |p: &Place| p.hours * p.wage * books::WORKING_DAYS as f64;
    let wages: f64 = hands.iter().map(a_week).sum();
    let mut rents = ByMonth::NONE;
    let (mut leases, mut loans, mut owners) = (Vec::new(), Vec::new(), Vec::new());
    for id in books.owes(who) {
        let d = books.deal(id);
        match &d.terms {
            Terms::Lease { a_month, .. } => {
                rents += a_month.to_f64();
                leases.extend(Lease::of(id, d));
            }
            Terms::Loan { owed, .. } => loans.push((id, *owed)),
            Terms::Owned { of, parts } if *of == who => owners.push((id, *parts)),
            _ => {}
        }
    }
    // For goods what they have bought, and not what they would like to: by the wants of the week, with all that stood in the yard already, a town that lacked one horse kept coin back for the
    // whole team, and by what was lacking alone for tractors that nobody had for sale. Its owners and landlords went without.
    let outlay = wages + (rents + tf.trust.a_month.to_f64()).0 / rate::WEEKS_IN_MONTH;
    tf.outlay = if tf.outlay <= 0.0 { outlay as f32 } else { tf.outlay + (outlay as f32 - tf.outlay) * 0.3 };
    let reserve = tf.reserve(look);

    // Who cannot pay next month's hands lets some of them go now, the last hired first.
    if wages > 0.0 && coin < wages * 2.0 {
        hands.oldest_first();
        let mut left = wages;
        while left * 2.0 > coin && let Some(p) = hands.last_goes(|_| true, |act| out.book(who, TAG_DEAL, act)) { left -= a_week(&p); }
    }

    // What the month has really left, as a year of such months, gliding over a year.
    let a_year = (std::mem::take(&mut tf.took) as f64 - wages * 4.0) * rate::YEAR / 28.0;
    let hoped = (tf.rent * pays_ha(tf, &tf.small)) as f64;
    tf.left = if tf.left == 0.0 { hoped as f32 } else { tf.left + ((a_year - tf.left as f64) * 28.0 / rate::YEAR) as f32 };

    // A tenant who has not in his purse what it takes to come to the next harvest goes to his
    // landlord, and pays from now on what the ground leaves. In the bad years from 1730 to 1750
    // most English landlords let off a part of the rent: ground without a tenant pays nothing. (What stands
    // against him from more than half a year ago is struck out by the books, for every tenant: `books::RENT_STANDS`.)
    let fair = leaves_m2(tf);
    if coin < reserve {
        // One that goes on for another year today has this rent already, and what is written are amounts: it would come down twice.
        for l in leases.iter().filter(|l| l.a_month.a_year().0 > fair * l.m2 as f64 * 1.02 && !goes_on(look, town, l)) {
            notary.by_deal.entry(l.id).or_default().rent = Some(fair);
        }
    }
    // What is let is measured again in a poor town as in a rich one, or tenants go on paying for ground that they gave up years ago.
    if coin >= reserve || !leases.is_empty() { landlords(look, town, tf, purse, &leases, notary, out); }
    if owners.is_empty() {
        share_farms(look, town, tf, purse, 1000.0, out);
    } else if tf.won > 0.5 {
        let parts: f64 = owners.iter().map(|o| o.1 as f64).sum();
        let new = (tf.won / tf.farmed_ha.max(tf.won)).min(0.5) as f64;
        share_farms(look, town, tf, purse, parts * new / (1.0 - new), out);
    }

    // Debts first, then the owners.
    let mut spare = coin - reserve * 0.7;
    for (id, owed) in loans {
        let pays = spare.min(owed.to_f64());
        if pays <= 0.0 { break; }
        spare -= pays;
        out.book(who, TAG_PAY, BookAct::Settle { deal: id, coin: Coin::from_f64(pays) });
    }
    let spare = spare.min(coin - reserve);
    if spare > 0.0 && !owners.is_empty() {
        let pays = Coin::from_f64(spare * look.given(&SHARED_A_MONTH));
        let weights: Vec<f64> = owners.iter().map(|o| o.1 as f64).collect();
        for ((deal, _), n) in owners.iter().zip(share_out(pays.0, &weights)) {
            if n > 0 { out.book(who, TAG_PAY, BookAct::Settle { deal: *deal, coin: Coin(n) }); }
        }
    }
    // Short before the harvest: what lies in the barn is a pledge a bank understands, and so
    // is ground.
    let store = tf.store.map_or(0.0, |s| books.store(s).goods.iter().map(|(g, n)| lay.good(*g).map_or(0.0, |k| tf.price(k)) * n.to_f64()).sum::<f64>());
    tf.barn_worth = (store * 0.6) as f32;
    tf.borrow = if coin < reserve * look.given(&SHORT_OF_COIN) { (reserve * BORROWS_UP_TO - coin).min(store * 0.6 + (tf.rent * pays_ha(tf, &tf.small)) as f64 * 0.5).max(0.0) as f32 } else { 0.0 };

    barns(look, lay, town, tf, purse, coin, out);
    estates::month(look, town, tf, out);
}

/// The part of its reserve up to which a farm borrows.
const BORROWS_UP_TO: f64 = 0.6;

impl TownFarm {
    /// Pounds that go out in the weeks for which the farms keep coin. What is due for goods that were had on trust is not theirs to share out.
    pub fn reserve(&self, look: &Look) -> f64 { self.outlay as f64 * look.given(&KEEP_WEEKS) + self.bound as f64 }
    /// Pounds of the loan for which they have asked since the month was counted that they still lack today.
    pub fn borrows(&self, look: &Look, coin: f64) -> f64 { (self.borrow as f64).min(self.reserve(look) * BORROWS_UP_TO - coin) }
}

/// Hectares from which the farms' purse has anything: what the great farm works and what it lets to
/// families. What families own brings it nothing, nor does a common on which their cows stand.
fn pays_ha(tf: &TownFarm, small: &Small) -> f32 { (tf.farmed_ha - small.owned() - small.grazes).max(0.1) }

/// What a square metre leaves in a year when everything but its owner is paid: what the farmers
/// hope for, and no more than what it has left of late.
pub fn leaves_m2(tf: &TownFarm) -> f64 { leaves_beside(tf, &tf.small) }

/// The same beside what the families have by this, for whoever has taken that out of the town.
pub fn leaves_beside(tf: &TownFarm, small: &Small) -> f64 {
    let hoped = tf.rent as f64;
    let left = if tf.left != 0.0 && tf.farmed_ha > 0.0 { (tf.left / pays_ha(tf, small)) as f64 } else { hoped };
    hoped.min(left).max(0.0) / 10_000.0
}

/// Square metres that landlords have here. What families have of their own is nobody's to let.
pub(crate) fn is_let(tf: &TownFarm) -> i64 { ((tf.farmed_ha * tf.let_share).min(tf.farmed_ha - tf.small.owned()).max(0.0) as f64 * 10_000.0) as i64 }

/// Landlords' ground grows and shrinks with what the town farms. Each lease is measured
/// again once a year; what it pays for a square metre stands until it is let afresh. Where
/// there are landlords and none has a lease yet they are made.
fn landlords(look: &Look, town: TownId, tf: &mut TownFarm, purse: PurseId, leases: &[Lease], notary: &mut Notary, out: &mut Tray) {
    let who = Party::Farms(town);
    let m2 = is_let(tf);
    if !leases.is_empty() {
        let weights: Vec<f64> = leases.iter().map(|l| l.m2 as f64).collect();
        for (l, m2) in leases.iter().zip(share_out(m2, &weights)) {
            let mine = look.chance.who(l.key).why("rent day").below(13) as i32;
            if look.day.0.div_euclid(28).rem_euclid(13) != mine { continue; }
            notary.by_deal.entry(l.id).or_default().measured = Some(m2);
        }
        return;
    }
    // What a family has sold or let this morning has its landlord already.
    let m2 = m2 - notary.new.values().map(|n| n.1).sum::<i64>();
    if m2 <= 0 { return; }
    let lords = groups(look, town, LivesOn::Property);
    let Some(tract) = home_tract(look, town) else { return };
    let weights: Vec<f64> = lords.iter().map(|l| l.2).collect();
    for ((group, to_purse, _), m2) in lords.iter().zip(share_out(m2, &weights)) {
        if m2 <= 0 { continue; }
        let a_month = ByYear::of(leaves_m2(tf) * m2 as f64).a_month().kept();
        let key = tf.key.and(key_of("lease").0).and(group.0 as u64);
        let lease = deal(key, who, purse, Party::Group(*group), *to_purse, Terms::Lease { what: Leased::Farm { tract, m2 }, a_month }, 91, look.day);
        // They were not all let in one year, so they do not all run out in one.
        let still = look.given(&LEASE_YEARS) * look.chance.who(key).why("how long the lease still runs").between(0.1, 1.0);
        out.book(who, TAG_DEAL, BookAct::Agree(Deal { until: Some(look.day + (still * rate::YEAR) as i32), ..lease }));
    }
}

/// Days before the end of a lease on which nobody waits any longer for somebody who takes the ground.
const LAST_DAYS: i32 = 14;

/// Does it go on for another year today, as nobody has come for it ([`let_ground`])?
fn goes_on(look: &Look, town: TownId, l: &Lease) -> bool { look.meets(town, look.facts.ware(Ware::Ground(GroundKind::Farm))) && l.until.is_some_and(|u| u - look.day <= LAST_DAYS) }

/// On the market day of farmland: every landlord whose lease will soon be over offers his
/// ground, and the farms bid for it what it leaves them. At first he asks what he has had, or
/// what it is worth now if that is more; as the day comes near he comes down, since ground
/// that nobody holds pays nothing. What was sold last night is only being written down this morning, and he may ask
/// for more than is his by noon: the books let no more of it than he has.
pub fn let_ground(look: &Look, town: TownId, tf: &TownFarm, purse: PurseId, out: &mut Tray) {
    let ware = look.facts.ware(Ware::Ground(GroundKind::Farm));
    if !look.meets(town, ware) { return; }
    let who = Party::Farms(town);
    let notice = look.given(&LET_AHEAD_DAYS).max(28.0);
    let (fair, last) = (leaves_m2(tf), LAST_DAYS as f64);
    let mut asked: Vec<Party> = Vec::new();
    let mut whole = 0.0;
    // A landlord brings what runs out first, and that is what the books take it from when it is let.
    let mut all = leases(look, who);
    all.sort_by_key(|l| (l.until, l.id));
    for l in all {
        let Some(left) = l.until.map(|u| (u - look.day) as f64).filter(|d| *d <= notice) else { continue };
        if goes_on(look, town, &l) {
            // Nobody has come for it, or it is worth next to nothing. It goes on for another
            // year at what it leaves.
            let a_month = ByYear::of(fair * l.m2 as f64).a_month().kept() - l.a_month;
            out.book(who, TAG_DEAL, BookAct::Fields { deal: l.id, m2: 0, a_month, until: Some(look.day + 365) });
            continue;
        }
        if l.m2 <= 0 || asked.contains(&l.to) { continue; }
        let had = l.a_month.a_year().0 / l.m2 as f64;
        let low = fair * BIDS[BIDS.len() - 1].0;
        let least = maths::lerp(low, had.max(fair), (left - last) / (notice - last));
        asked.push(l.to);
        whole += l.m2 as f64;
        out.ask(town, ware, Ask {
            who: l.to,
            purse: l.to_purse,
            store: None,
            amount: Amount::from_f64(l.m2 as f64),
            least: Price::from_f64(least).max(Price(1)),
            each: None, what: Some(Leased::Farm { tract: l.tract, m2: l.m2 }),
        });
    }
    if whole <= 0.0 || fair <= 0.0 { return; }
    let years = look.given(&LEASE_YEARS) * look.luck(tf.key, "let for").between(0.7, 1.3);
    out.bid(town, ware, Bid {
        who,
        purse,
        store: None,
        steps: BIDS.map(|(rent, share)| (Price::from_f64(fair * rent), Amount::from_f64(whole * share))),
        // It is paid by the quarter, out of what the ground brings.
        spend: Coin::from_f64(fair * whole * 1.1),
        days: (years * rate::YEAR) as i32,
        pledge: None,
    });
}

/// How farmers differ in what they would give: beside what the ground leaves, and for how
/// much of it.
const BIDS: [(f64, f64); 4] = [(1.0, 0.4), (0.95, 0.3), (0.9, 0.2), (0.85, 0.1)];

/// Gives so many parts of the great farm to those who live from a business or from rents here, by
/// heads: the farmer who took the lease and whoever put coin into it. Most who work on it have no
/// part of it. They have their wage, and what their own ground bears (`crate::held`).
fn share_farms(look: &Look, town: TownId, tf: &mut TownFarm, purse: PurseId, parts: f64, out: &mut Tray) {
    let who = Party::Farms(town);
    let mut owners = groups(look, town, LivesOn::Business);
    owners.extend(groups(look, town, LivesOn::Property));
    // On new land there is nobody of the kind, and it belongs to those who began it.
    if owners.is_empty() { owners = groups(look, town, LivesOn::Land); }
    let weights: Vec<f64> = owners.iter().map(|o| o.2).collect();
    for ((group, to_purse, _), n) in owners.iter().zip(share_out(parts.round() as i64, &weights)) {
        if n <= 0 { continue; }
        let key = tf.key.and(key_of("owner").0).and(group.0 as u64).and(look.day.0 as i64 as u64);
        out.book(who, TAG_DEAL, BookAct::Agree(deal(key, who, purse, Party::Group(*group), *to_purse, Terms::Owned { of: who, parts: n as u32 }, 30, look.day)));
    }
    if !owners.is_empty() { tf.won = 0.0; }
}

#[allow(clippy::too_many_arguments)]
fn deal(key: Key, from: Party, from_purse: PurseId, to: Party, to_purse: PurseId, terms: Terms, every: i32, since: Day) -> Deal {
    Deal { key, from, from_purse, to, to_purse, terms, since, until: None, every, behind: Coin::NONE, missed: 0, ended: None }
}

/// Groups of a town that live on something, with their purse and their grown people.
fn groups(look: &Look, town: TownId, lives_on: LivesOn) -> Vec<(GroupId, PurseId, f64)> {
    look.board
        .groups
        .iter()
        .filter(|(_, g)| g.town == town && g.lives_on == lives_on && g.gone.is_none())
        .filter_map(|(id, g)| Some((id, *look.books.purses_of(Party::Group(id)).first()?, (g.women + g.men) as f64)))
        .filter(|g| g.2 > 0.0)
        .collect()
}

pub fn home_tract(look: &Look, town: TownId) -> Option<TractId> { look.land.tract_at(look.board.towns.get(town)?.middle) }

/// Barns, byres and cart sheds: about one yard for forty hectares. They wear out like
/// everything that is built, and new ground needs new ones.
fn barns(look: &Look, lay: &Lay, town: TownId, tf: &mut TownFarm, purse: PurseId, coin: f64, out: &mut Tray) {
    let Some(build) = lay.ids.farmyard.filter(|b| prices::knows(look, town, &look.facts.builds[*b].knows)) else { return };
    tf.barns *= 1.0 - (28.0 / rate::YEAR / look.given(&BARN_YEARS)) as f32;
    let needs = tf.farmed_ha / look.given(&BARN_HA) as f32;
    let lacks = (needs - tf.barns).min(tf.barns * 0.1 + 2.0);
    if tf.barns_rising || lacks < 0.5 || lacks < needs * 0.02 { return; }
    let Some(bill) = cost::build(look, town, build, lacks as f64) else { return };
    // Without a roof over it a harvest is worth a good part less, and the roof has to be kept.
    let a_year = tf.rent.max(0.0) as f64 * look.given(&BARN_HA) * lacks as f64 * 0.5 - bill.upkeep.0;
    if a_year < bill.coin * prices::patience(look, tf.key) * 0.5 || coin * 0.3 < bill.coin * 0.2 { return; }
    tf.barns_rising = true;
    out.call(Call::Build(Box::new(Plan {
        for_whom: Party::Farms(town),
        purse,
        town,
        what: ProjectWhat::Plant { build, size: lacks, recipes: Vec::new(), lode: None, deep_m: 0.0, onto: None, rooms: false },
        plot: None,
        cost: Coin::from_f64(bill.coin),
        a_year: ByYear::of(a_year).kept(),
        own: Coin::from_f64((coin * 0.3).min(bill.coin)),
        why: Said::new("fields.builds.barn").with(Arg::Town(town)),
    })));
}

/// Has the law fenced the commons since last month, or opened them? Fenced ground has an
/// owner, and it is seldom the man whose cow stood there. The fences themselves go up
/// tract by tract, each on its own day. What was shared out once and has no fence yet when the judges are
/// gone, and with them the law, is not shared out again when there are judges again.
pub(crate) fn law_of_commons(look: &Look, rows: &crate::week::Rows, town: TownId, tf: &mut TownFarm, list: &[u32]) {
    let open = common_open(look, town);
    if open == tf.common_open { return; }
    let commons_ha: f32 = list.iter().map(|i| rows.ground[*i as usize][crate::plot::COMMON]).sum();
    // The cows that stood there are still theirs who had them: with the grass they go over to whoever has it now, and he owes for them.
    let theirs = |tf: &TownFarm| crate::takes::beasts_with(look, rows, town, tf, list, crate::held::on_common(look, tf));
    let had = theirs(tf);
    tf.common_open = open;
    let shifts = theirs(tf) - had;
    tf.small.turned += shifts;
    if open || tf.farmed_ha <= 0.0 || tf.let_share <= 0.0 { return; }
    let new = (commons_ha - tf.shared_out).max(0.0);
    tf.shared_out = commons_ha;
    let share = (new / tf.farmed_ha).min(1.0);
    let to_lords = look.board.effects.to(Some(town), "law.common_to_lords", None).unwrap_or(0.0).clamp(0.0, 1.0) as f32;
    tf.let_share += (1.0 - tf.let_share) * share * to_lords;
    // Whoever had the right to graze a cow there has the rest of it, once it is hedged.
    tf.small.awards += new * (1.0 - to_lords);
}
pub fn common_open(look: &Look, town: TownId) -> bool { look.board.effects.to(Some(town), "law.common", None).unwrap_or(1.0) > 0.5 }
