//! The first engine of a line.
//!
//! Whoever laid a railway bought its first engines with the rails: a line on which nothing runs earns nothing, and no carter of a country town orders an engine for a
//! line that he has never seen. So they stand on the bill, the company orders them when the work begins, and whoever is to build them hears of it while the navvies dig. On the
//! day on which the line is open they are for sale in the town where the company has its office. Carriers buy as much of them as their loads take (`trade/drives.rs`), and more
//! from whoever makes them when the loads grow.
//!
//! (That the company ran its trains itself would be truer still. It would need crews, coal, fares and a yard of its own, all that a town's carriers have; `.claude/reports` says what that
//! would take.)

use crate::buying::{self, Buyer, Need};
use crate::{Building, company, prices, roads};
use base::*;
use board::{Look, Tray};
use facts::Ware;
use market::Ask;

/// The vehicles that the first loads on a line take, whole ones: none where carts and barges come by themselves, and none where a line of its kind leads on from one of its ends, since those who drive there
/// come here too. `loads` are tonnes and travellers in a year. None where it takes an engine and nobody could make one or drive it at any price.
pub(crate) fn first(me: &Building, look: &Look, town: TownId, kind: WayKindId, towns: [TownId; 2], km: f64, loads: [f64; 2]) -> Option<Vec<(GoodId, f64)>> {
    let leads_on = |(l, t): (&LinkId, &[TownId; 2])| t.iter().any(|t| towns.contains(t)) && look.ways.links.get(*l).is_some_and(|l| l.closed.is_none() && l.kind == kind);
    if me.link_towns.iter().any(leads_on) || cost::by_anybody(look, town, kind) { return Some(Vec::new()); }
    Some(whole(for_loads(look, town, kind, km, loads))).filter(|e| !e.is_empty() || loads.iter().all(|l| *l <= 0.0))
}

/// As much of them as the loads of a year take, wherever the line leads.
pub(crate) fn for_loads(look: &Look, town: TownId, kind: WayKindId, km: f64, loads: [f64; 2]) -> Vec<(GoodId, f64)> {
    let Some(k) = look.facts.way_kinds.get(kind) else { return Vec::new() };
    if cost::by_anybody(look, town, kind) { return Vec::new(); }
    let mut out: Vec<(GoodId, f64)> = Vec::new();
    for (n, much) in loads.into_iter().enumerate().filter(|l| l.1 > 0.0) {
        let carries = |c: &facts::Carrier| if n == 0 { c.carries_t } else { c.seats };
        let can = k.carriers.iter().filter(|c| c.vehicle.is_some() && carries(c) > 0.0 && prices::knows(look, town, &c.knows) && cost::may_spare(look, town, &c.spares));
        let can = can.filter(|c| roads::has_fuel(look, town, c) && c.vehicle.is_some_and(|v| prices::good(look, town, v).is_some()));
        let asks = can.map(|c| (!c.vehicle.is_some_and(|v| cost::is_to_be_had(look, town, v)), roads::a_km(look, town, c).unwrap_or(f64::MAX) / carries(c), c));
        let Some((_, _, c)) = asks.min_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1))) else { continue };
        let a_year = c.km_an_hour * c.hours_a_day * look.given(&cost::given::UNDER_WAY) * rate::YEAR;
        if let Some(v) = c.vehicle { crate::bill::put(&mut out, v, much * km / carries(c) / a_year.max(1.0)); }
    }
    out
}

/// Nobody buys half an engine.
pub(crate) fn whole(mut engines: Vec<(GoodId, f64)>) -> Vec<(GoodId, f64)> {
    for e in &mut engines { e.1 = e.1.ceil().max(1.0); }
    engines
}

/// Pounds for them. What nobody can price is left out, like anything else on a bill.
pub(crate) fn costs(look: &Look, town: TownId, engines: &[(GoodId, f64)]) -> f64 { engines.iter().map(|(g, n)| prices::good(look, town, *g).unwrap_or(0.0) * n).sum() }

impl Building {
    /// A market day of a company that has still to get its first engines, or has some left that nobody has wanted yet.
    pub(crate) fn mind_engines(&mut self, look: &Look, tray: &mut Tray) {
        for c in self.companies.iter_mut().filter(|c| !c.engines.is_empty() && c.standing != company::Standing::Folded) {
            let (Some(purse), Some(yard)) = (c.purse, look.books.store_at(Party::Project(c.id), c.town)) else { continue };
            let by = Buyer { party: Party::Project(c.id), town: c.town, purse, yard, habit: &c.habit };
            let open = !c.links.is_empty();
            for (good, wants) in &c.engines {
                let ware = look.facts.ware(Ware::Good(*good));
                let has = look.books.has(yard, *good);
                if look.meets(c.town, ware) && open && has.is_some() {
                    // For what one costs, no more and no less: it is there so that the line has loads.
                    let least = prices::good(look, c.town, *good).map(Price::from_f64).filter(|p| p.0 > 0).unwrap_or(Price(1));
                    tray.ask(c.town, ware, Ask { who: by.party, purse, store: Some(yard), amount: has, least, each: None, what: None });
                } else if *wants > 0.0 {
                    let all = has.to_f64() + wants;
                    let need = Need { good: *good, soon: [all; 4], whole: all, weeks_each: 0.0, holds_up: true };
                    let free = look.books.can_pay(purse).to_f64();
                    buying::goods(look, tray, &by, [&need], free, 0.0);
                    if look.turn(c.key, 7, "sends for an engine") { buying::sends(look, tray, &by, &[need], free, 0.0); }
                }
            }
            // All of them are sold, and the line has its trains.
            c.engines.retain(|(g, wants)| *wants > 1e-6 || look.books.has(yard, *g).is_some() || !open);
        }
    }
}

impl company::Company {
    /// So much of an engine has come.
    pub(crate) fn got(&mut self, good: GoodId, much: f64) { if let Some(e) = self.engines.iter_mut().find(|e| e.0 == good) { e.1 = (e.1 - much).max(0.0); } }
}
