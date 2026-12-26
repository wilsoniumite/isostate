//! What is stolen from the shops and stores of a town.
//!
//! It is why anybody pays for constables and for lamps in the streets (design page 12, "Towns").
//! A small part of what lies there goes every week, less where somebody keeps watch and where
//! there is light. Merchants reckon with it as with any other loss, so goods are a little dearer
//! where nobody is afraid of being seen.
//!
//! What is taken is not gone. It lies in the house of whoever took it, and those who have not
//! enough to eat take more than others. What no household has a use for is sold out of the region.

use crate::common::{Common, WEEKS_IN_YEAR};
use crate::given::*;
use crate::house::{House, Out};
use base::*;
use board::Look;
use books::{BookAct, Why};

/// Of what lies in the stores of a town, the share that is stolen in a year.
pub(crate) fn take(look: &Look, town: TownId) -> f64 {
    let (watch, lit) = look.board.councils.get(town).map_or((0.0, 0.0), |c| (c.watch as f64, c.lit as f64));
    look.given(&STOLEN) * (1.0 - look.given(&WATCH_KEEPS) * watch) * (1.0 - look.given(&LAMPS_KEEP) * lit)
}

/// Who has not enough to eat, town by town. Looked up once a week for all houses together.
pub(crate) fn look_for_hungry(look: &Look, common: &mut Common) {
    if look.day.0 % 7 != 0 && !common.hungry.is_empty() { return; }
    let mut list: Table<TownId, Vec<(GroupId, f64)>> = Table::filled(look.board.towns.len(), Vec::new());
    for (id, g) in look.board.groups_alive() {
        let heads = (g.women + g.men) as f64;
        if g.gone.is_some() || heads <= 0.0 { continue; }
        // Few of those who have enough steal at all.
        if let Some(l) = list.get_mut(g.town) { l.push((id, heads * (0.05 + g.hungry_months.max(0.0) as f64))); }
    }
    common.hungry = list;
}

/// One night of the week in each store of a house: something of one kind goes, worth as much as a
/// week's part of everything that lies there.
pub(crate) fn week(house: &House, look: &Look, common: &Common, out: &mut Out) {
    for (n, desk) in house.desks.iter().enumerate() {
        let Some(store) = desk.store else { continue };
        let luck = look.luck(house.key, "thieves").nth(desk.town.0 as i64);
        // Not where a load of the same is on its way: what is under seal lies with the rest.
        let lies: Vec<(GoodId, f64, f64)> = (0..house.shelves.len())
            .map(|i| (i, &house.shelves[i]))
            .filter(|(_, s)| s.desk as usize == n && s.road <= 0.0 && s.under <= 0.0)
            .map(|(i, s)| (s.good, house.lies(look, i), s.worth.max(s.paid) as f64))
            .collect();
        let worths: Vec<f64> = lies.iter().map(|l| (l.1 * l.2).max(0.0)).collect();
        let whole: f64 = worths.iter().sum();
        let Some(i) = luck.pick(&worths) else { continue };
        let (good, there, _) = lies[i];
        let much = there * (whole * take(look, desk.town) / WEEKS_IN_YEAR / worths[i]).min(1.0);
        let much = Amount::from_f64(much);
        if !much.is_some() { continue; }
        let useful = !look.facts.goods[good].serves.is_empty();
        let who = common.hungry.get(desk.town).filter(|_| useful).and_then(|l| {
            let weights: Vec<f64> = l.iter().map(|x| x.1).collect();
            luck.nth(1).pick(&weights).map(|n| l[n].0)
        });
        let theirs = who.and_then(|g| look.books.store_at(Party::Group(g), desk.town));
        out.tray.book(house.party(), 0, match theirs {
            Some(to) => BookAct::Move { from: store, to, good, most: much, why: Why::Lost },
            None => BookAct::Run { store, takes: vec![(good, much)], gives: Vec::new(), why: Why::Lost, rest: books::Rest::Usual },
        });
    }
}
