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

use crate::Works;
use crate::given::*;
use crate::memory::{Firm, WEEKS_IN_YEAR, Workplace};
use crate::prospect::Prospect;
use base::calendar::DAYS_IN_YEAR;
use base::*;
use board::{LivesOn, Look};
use judging::{Lived, Temper};
use serde::{Deserialize, Serialize};

/// What was promised of a plant, in pounds and pounds a year, and what it has kept since it was last told.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Promised {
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
    /// Others who have joined the row since, until the day on which theirs was to stand.
    joins: Vec<Promised>,
    /// All that it kept since that day, over how long: for whoever looks on.
    pub in_all: (f64, f64),
}

impl Promised {
    pub fn of(p: &Prospect, look: &Look, plant: f64) -> Promised {
        let hopes = if p.hopes > 0.0 { p.hopes } else { 1.0 };
        let takes = p.price_left / hopes * p.makes;
        let first = p.each * p.makes / WEEKS_IN_YEAR * look.given(&FIRST_STOCK) + p.lean + p.before.iter().map(|b| b.stock).sum::<f64>();
        Promised {
            from: look.day + (p.months / 12.0 * DAYS_IN_YEAR as f64).ceil() as i32,
            plant,
            outlay: p.outlay(),
            earns: (p.earns - (p.price_left * p.makes - takes)).max(0.0),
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
    let Some(p) = w.promised.as_mut().filter(|_| !w.homes) else { return };
    let (come, joins): (Vec<Promised>, Vec<Promised>) = std::mem::take(&mut p.joins).into_iter().partition(|j| j.from < look.day);
    p.joins = joins;
    for j in &come { p.and(j); }
    let m = &w.accounts.month;
    let kept = m.sales - m.goods - m.wages - m.own - m.table - m.dues - m.mending + std::mem::take(&mut p.kept_apart) + w.tab.stock - p.stock;
    let years = (look.day - p.seen).max(0) as f64 / DAYS_IN_YEAR as f64;
    // What a thing brings in rises with all prices, and nobody has done better for that. So the promise is kept in what coin buys (treaty 209).
    let dearer = 1.0 + cost::dearer(look) * years;
    (p.earns, p.takes) = (p.earns * dearer, p.takes * dearer);
    p.joins.iter_mut().for_each(|j| (j.earns, j.takes) = (j.earns * dearer, j.takes * dearer));
    // What was promised only from a day in the middle of the month on is held against that part of it.
    let held = if look.day <= p.from { 0.0 } else { ((look.day - p.from) as f64 / (look.day - p.seen).max(1) as f64).min(1.0) };
    (p.stock, p.seen) = (w.tab.stock, look.day);
    let part = if paid > 0.0 && p.with.is_none() { (p.plant / paid).min(1.0) } else { 1.0 };
    p.kept += kept * part * held;
    p.years += years * held;
    p.in_all = (p.in_all.0 + kept * part * held, p.in_all.1 + years * held);
}

impl Works {
    /// Somebody's plan goes ahead: from here on what comes of it is held against it. `founds`: whoever had the thought is no part of what stands there.
    pub(crate) fn promises(&mut self, works: WorksId, p: &Prospect, founds: bool, mines: &[WorksId], look: &Look) {
        if !founds { return; }
        let w = &mut self.works[works];
        let stands: f64 = w.lines.iter().map(|l| l.paid).sum();
        let new = Promised { stock: w.tab.stock, ..Promised::of(p, look, if p.buys.is_some() && !p.refits { stands } else { p.bill }) };
        match &mut w.promised { Some(old) if p.buys.is_none() => old.joins.push(new), other => *other = Some(new) }
        for m in mines { self.works[*m].promised = Some(Promised { from: look.day, seen: look.day, with: Some(works), ..Promised::default() }); }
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
            if p.years <= 0.0 || p.takes <= 0.0 || p.with.is_some() { continue; }
            let (kept, years) = (std::mem::take(&mut p.kept), std::mem::take(&mut p.years));
            let beside = (kept / years - p.earns) / p.takes;
            let out = p.outlay * years;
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
