//! What came of a works beside what its founder promised himself of it, for whoever thinks of such a thing next (design page 22,
//! "Fear and hope").
//!
//! The founder's sum says on which day it should stand and its buyers have come round, what it will take in a year from then on, and what it will keep of
//! that. From that day it is held to it, whether it stands by then or not. Every month its master sees what it kept, and every quarter the
//! firm remembers it ([`judging::Outcome`]) and tells it.
//!
//! **In what the books of a works had to be read anew.** `accounts` says what coin came and went, and is right about that. It is not what a works
//! earned:
//!
//! * What was laid in and lies on the shelves was paid for and is not used up. In its first months a mill does little but buy. So what its stock is worth
//!   more than a month ago counts as kept.
//! * The looms and the horses that the plan reckoned as outlay are bought in the market like yarn, and stand among the goods in the books. As many
//!   pounds of them as were in the plan are outlay here too, and what is bought beyond that is wear.
//! * The sum on its card is that of the last thing that was built there. So what was promised at the beginning is kept here.
//!
//! * In a small shop nobody is paid for the hours of its masters, and what hands and boys eat at their table is paid at home. Its founder had reckoned a wage for every
//!   hour. So both are taken off here as well, or every shop would do better than its sum by the hours of whoever sits in it, and people would hear of a success.
//!
//! **In what coin buys.** Where all prices rise every works takes more pounds than its founder thought, and nobody would be the richer for founding another. So the
//! promise rises with them ([`cost::dearer`]).
//!
//! **Against the plain sum.** He hoped for so many times what his sums said, and that is taken off again: what is told is how far sums can
//! be believed.
//! Where nothing would be left over without his hopes, the sum says that such a works had better stand still, and so that it will keep nothing. It does not
//! say that it will lose so much every year. Or a works that stands cold would have done better than it promised, and people would hear of a
//! success.
//!
//! **Whose sum counts.** Of whoever founded something new, put something else into old walls, bought an old works, or joined a row of
//! small ones with one more. What a works adds by itself is weighed by what it saves and not by what it sells for, and nobody could read in its books whether that came
//! true. Where a row has old ones in it, or a works has grown, the new plant has so large a part of all it keeps as it has of all that its plants
//! cost.
//!
//! **For as long as it stands or may yet stand.** When a shop of a row closes, as large a part of what was promised of the row goes with it as it had of what stood there: nobody can say
//! whose shop that was. And what a plan promised goes with the plan if nothing comes of it. While either stayed behind, ten shops that did just as they should were held to the earnings of
//! thirty that had once stood beside them or were never built, and everybody heard of a disappointment that grew from year to year.

use crate::Works;
use crate::given::*;
use crate::memory::{Firm, Workplace};
use crate::prospect::Prospect;
use base::*;
use board::{LivesOn, Look};
use judging::{Lived, Temper};
use serde::{Deserialize, Serialize};

/// What was promised of a plant, in pounds and pounds a year, and what it has kept since it was last told.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Promised {
    /// The day of the plan, by which it is found again if nothing comes of it ([`crate::memory::Coming::since`]).
    since: Day,
    /// From this day on it was to bring it.
    pub from: Day,
    /// What the plant was to cost, and with it its ground and its first stock.
    plant: f64,
    outlay: f64,
    /// By the plain sum: what it was to keep in a year, and what to take.
    pub earns: f64,
    pub takes: f64,
    /// Of the outlay, what is still to be laid out for machines; and what of this month's was laid out for them.
    machines: f64,
    kept_apart: f64,
    /// What lay on its shelves a month ago, and the day of that.
    stock: f64,
    seen: Day,
    /// Kept since the firm last asked, and in how many years.
    kept: f64,
    years: f64,
    /// It is a pit dug along with this works, and what it keeps was in that one's sum.
    with: Option<WorksId>,
    /// Others who have joined the row since, each until his shop stands and its day has come.
    joins: Vec<Promised>,
    /// All that it kept since that day, over how long: for whoever looks on.
    pub in_all: (f64, f64),
}

impl Promised {
    pub fn of(p: &Prospect, since: Day, look: &Look, plant: f64) -> Promised {
        let hopes = if p.hopes > 0.0 { p.hopes } else { 1.0 };
        let takes = p.price_left / hopes * p.makes;
        let first = p.each * p.makes / rate::WEEKS_IN_YEAR * look.given(&FIRST_STOCK) + p.lean + p.before.iter().map(|b| b.stock).sum::<f64>();
        Promised {
            since,
            from: look.day + (p.months / 12.0 * rate::YEAR).ceil() as i32,
            plant,
            outlay: p.outlay(),
            earns: (p.earns - (p.price_left * p.makes - takes) * crate::sums::keeps_of_a_pound(look, p.lode.as_ref(), p.at)).max(0.0),
            takes,
            machines: (p.stock - first).max(0.0),
            seen: look.day,
            ..Promised::default()
        }
    }

    /// One more in a row of small ones, whose day has come.
    fn and(&mut self, more: &Promised) {
        for (mine, theirs) in [(&mut self.plant, more.plant), (&mut self.outlay, more.outlay), (&mut self.earns, more.earns), (&mut self.takes, more.takes), (&mut self.machines, more.machines)] { *mine += theirs; }
    }

    /// What it is held to on a day: with what those promised who have joined since and whose day has come, whether their shops stand or not.
    pub fn on(&self, day: Day) -> Promised {
        let mut all = Promised { joins: Vec::new(), ..*self };
        for j in self.joins.iter().filter(|j| j.from < day) { all.and(j); }
        all
    }

    /// Those whose shops stand and whose day has come are one with the row. As long as a plan `rises` it may come to nothing, and its promise is kept by itself: also that of the first.
    fn grows_together(&mut self, day: Day, rises: impl Fn(Day) -> bool) {
        if rises(self.since) { return; }
        let (come, joins): (Vec<Promised>, Vec<Promised>) = std::mem::take(&mut self.joins).into_iter().partition(|j| j.from < day && !rises(j.since));
        self.joins = joins;
        for j in &come { self.and(j); }
    }

    /// So large a part of what stands there is no more, and as large a part of what the row has kept until today was theirs: or the others would be told as having done the better for it. What still rises is not touched by it.
    fn shrinks(&mut self, part: f64, rises: impl Fn(Day) -> bool) {
        let less = |p: &mut Promised| if !rises(p.since) { for x in [&mut p.plant, &mut p.outlay, &mut p.earns, &mut p.takes, &mut p.machines, &mut p.kept, &mut p.in_all.0] { *x *= 1.0 - part; } };
        self.joins.iter_mut().for_each(less);
        less(self);
    }

    /// What is left when nothing comes of the plan of that day. If it was the first, the next of those who have joined is the first now, and what lay on the shelves a month ago is still that.
    fn without(mut self, since: Day) -> Option<Promised> {
        if self.since != since {
            self.joins.retain(|j| j.since != since);
            return Some(self);
        }
        if self.joins.is_empty() { return None; }
        let next = self.joins.remove(0);
        Some(Promised { joins: self.joins, stock: self.stock, seen: self.seen, kept_apart: self.kept_apart, ..next })
    }

    /// Machines have been bought for so much: as far as they were in a plan they are outlay, and only the rest is a cost.
    pub fn buys_machines(&mut self, coin: f64) {
        let mut left = coin;
        for machines in std::iter::once(&mut self.machines).chain(self.joins.iter_mut().map(|j| &mut j.machines)) {
            let planned = left.min(*machines);
            *machines -= planned;
            left -= planned;
        }
        self.kept_apart += coin - left;
    }
}

/// Once a month, before the books are closed for it.
pub(crate) fn month(w: &mut Workplace, look: &Look) {
    let paid: f64 = w.lines.iter().map(|l| l.paid).sum();
    // A mill in which people live is held to nothing any more. Else it would be told every quarter for good how badly such works do.
    if w.has_homes() { return; }
    let Some(p) = &mut w.promised else { return };
    p.grows_together(look.day, |since| w.coming.iter().any(|c| c.since == since));
    let m = &w.accounts.month;
    let kept = m.sales - m.goods - m.wages - m.own - m.table - m.dues - m.mending + std::mem::take(&mut p.kept_apart) + w.tab.stock - p.stock;
    let years = (look.day - p.seen).max(0) as f64 / rate::YEAR;
    // What a thing brings in rises with all prices, and nobody has done better for that. So the promise is kept in what coin buys (treaty 209).
    let dearer = 1.0 + cost::dearer(look) * years;
    (p.earns, p.takes) = (p.earns * dearer, p.takes * dearer);
    p.joins.iter_mut().for_each(|j| (j.earns, j.takes) = (j.earns * dearer, j.takes * dearer));
    // What was promised only from a day in the middle of the month on is held against that part of it.
    let held = if look.day <= p.from { 0.0 } else { ((look.day - p.from) as f64 / (look.day - p.seen).max(1) as f64).min(1.0) };
    (p.stock, p.seen) = (w.tab.stock, look.day);
    let part = if paid > 0.0 && p.with.is_none() { (p.on(look.day).plant / paid).min(1.0) } else { 1.0 };
    p.kept += kept * part * held;
    p.years += years * held;
    p.in_all = (p.in_all.0 + kept * part * held, p.in_all.1 + years * held);
}

/// Shops of a row close, and so many of the pounds that it cost go with them. To be told before they are taken off. What a large works promised it is held to whatever its firm has put in the place of the first plant.
pub(crate) fn shops_go(w: &mut Workplace, paid: f64) {
    let all: f64 = w.lines.iter().map(|l| l.paid).sum();
    if !w.small || all <= 0.0 { return; }
    // What a pit has kept belongs to the sum of the works for which it was dug, and that one goes on.
    if let Some(p) = w.promised.as_mut().filter(|p| p.with.is_none()) { p.shrinks((paid / all).min(1.0), |since| w.coming.iter().any(|c| c.since == since)); }
}

impl Works {
    /// Nothing comes of a plan of that day: its founder has thought better of it, or the builders have given it up. Not of a step that was only to serve it. A pit that was dug for it goes on by itself, and nobody promised anything of that alone.
    pub(crate) fn comes_to_nothing(&mut self, id: WorksId, since: Day, recipe: RecipeId, look: &Look) {
        let w = &mut self.works[id];
        if look.facts.recipes[recipe].main() != w.good { return; }
        w.promised = w.promised.take().and_then(|p| p.without(since));
        for pit in &self.firms[w.firm].works {
            let p = &mut self.works[*pit].promised;
            if p.as_ref().is_some_and(|p| p.with == Some(id) && p.since == since) { *p = None; }
        }
    }

    /// Somebody's plan of that day goes ahead: from here on what comes of it is held against it. `founds`: whoever had the thought is no part of what stands there.
    pub(crate) fn promises(&mut self, works: WorksId, p: &Prospect, since: Day, founds: bool, mines: &[WorksId], look: &Look) {
        if !founds { return; }
        let w = &mut self.works[works];
        let stands: f64 = w.lines.iter().map(|l| l.paid).sum();
        let new = Promised { stock: w.tab.stock, ..Promised::of(p, since, look, if p.buys.is_some() && !p.refits { stands } else { p.bill }) };
        match &mut w.promised { Some(old) if p.buys.is_none() => old.joins.push(new), other => *other = Some(new) }
        for m in mines { self.works[*m].promised = Some(Promised { since, from: look.day, seen: look.day, with: Some(works), ..Promised::default() }); }
    }

    /// Once a quarter a firm looks back: each of its works beside what was promised of it.
    pub(crate) fn looks_back(&mut self, id: FirmId, look: &Look) {
        let mine: Vec<WorksId> = self.firms[id].works.clone();
        for w in &mine {
            let Some(p) = &mut self.works[*w].promised else { continue };
            let Some(with) = p.with else { continue };
            let kept = std::mem::take(&mut p.kept);
            p.years = 0.0;
            // A pit whose furnace is gone goes on by itself, and nobody ever promised anything of it alone.
            if let Some(p) = self.works[with].promised.as_mut().filter(|p| p.years > 0.0) { p.kept += kept; p.in_all.0 += kept; }
        }
        for w in mine {
            let w = &mut self.works[w];
            let Some(p) = &mut w.promised else { continue };
            let held_to = p.on(look.day);
            // Also where nothing is promised just now, for the last shop of a row has closed and the next is not ready: those months are not for him to answer for.
            let (kept, years) = (std::mem::take(&mut p.kept), std::mem::take(&mut p.years));
            if years <= 0.0 || held_to.takes <= 0.0 || p.with.is_some() { continue; }
            let beside = (kept / years - held_to.earns) / held_to.takes;
            let out = held_to.outlay * years;
            self.firms[id].lived.sees(look.givens, look.day, key_of(&look.facts.goods[w.good].family), out, out * beside);
        }
    }

    /// How much better or worse than the plain sums a thing of this kind will turn out, as it looks to somebody of this temper who lives so in this
    /// town; `firm` if he has one, by what became of its own works as well.
    pub fn hopes_of(&self, look: &Look, temper: &Temper, town: TownId, lives: LivesOn, firm: Option<FirmId>, kind: Key) -> f64 {
        if temper.hopes <= 0.0 { return 1.0; }
        temper.hopes_of(look.givens, kind, self.came_of(look, town, lives, firm.map(|f| &self.firms[f]), kind))
    }

    /// The part of that which he has by what he heard and saw: a tenth more is 0.1.
    pub fn came_of(&self, look: &Look, town: TownId, lives: LivesOn, firm: Option<&Firm>, kind: Key) -> f64 {
        match firm {
            Some(f) => look.board.hopes(look.givens, town, lives, kind, &f.lived, f.had(look.givens, look.day, look.books)),
            None => look.board.hopes(look.givens, town, lives, kind, &Lived::default(), 0.0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A shop that cost a hundred pounds and is to keep thirty of the hundred that it takes in a year.
    fn shop(since: i32, from: i32) -> Promised { Promised { since: Day(since), from: Day(from), plant: 100.0, outlay: 150.0, earns: 30.0, takes: 100.0, ..Promised::default() } }
    fn is(p: &Promised, shops: f64) -> bool { [(p.plant, 100.0), (p.outlay, 150.0), (p.earns, 30.0), (p.takes, 100.0)].iter().all(|(x, one)| (x - one * shops).abs() < 1e-6) }

    /// Thirty families open shops in a row over the years, and twenty of the shops close. One more is being built, and is none of those that close. What those keep that are left is what was promised of them, though they
    /// had twenty beside them for most of the quarter.
    #[test]
    fn a_shop_that_has_closed_is_promised_no_more() {
        let rises = |since: Day| since == Day(90);
        let mut row = shop(0, 10);
        row.joins.extend((1..30).map(|n| shop(n, n + 10)));
        row.joins.push(shop(90, 110));
        row.grows_together(Day(100), rises);
        assert!(row.joins.len() == 1 && is(&row.on(Day(100)), 30.0));
        (row.kept, row.years) = (30.0 * 30.0 * 0.25, 0.25);
        for left in (11..=30).rev() { row.shrinks(1.0 / left as f64, rises); }
        assert!(is(&row.on(Day(100)), 10.0) && is(&row.on(Day(111)), 11.0));
        assert!((row.kept / row.years - row.on(Day(100)).earns).abs() < 1e-6);
    }

    /// Three plans of which the builders give up the last, though its day has come, and then the first. A plan that is late is held to its day until then.
    #[test]
    fn a_plan_that_comes_to_nothing_has_promised_nothing() {
        let mut row = shop(0, 10);
        row.joins = vec![shop(1, 11), shop(2, 12)];
        row.grows_together(Day(50), |since| since != Day(1));
        assert!(is(&row.on(Day(50)), 3.0));
        let row = row.without(Day(2)).expect("two of them go on");
        assert!(is(&row.on(Day(50)), 2.0));
        let row = row.without(Day(0)).expect("the second goes on");
        assert!(row.from == Day(11) && is(&row.on(Day(50)), 1.0));
        assert_eq!(row.without(Day(1)), None);
    }
}
