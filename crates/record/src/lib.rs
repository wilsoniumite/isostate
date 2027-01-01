//! What has happened (design page 21, "What is remembered").
//!
//! Knows: every figure on the board, by the month for the last ten years and by the
//! year for ever; every happening with its reason.
//! Does not know: how any of it came about. It never works anything out that the economy
//! did not post; it only adds up.
//! Promises: one figure has one source. Map views, graphs, tables, cards, news and
//! stories all ask here, by the name of a [`Measure`].
//!
//! # Asking
//!
//! | Question | Ask |
//! |---|---|
//! | One number over time | [`Record::line`]; by whole years [`Record::yearly`] |
//! | One number on a day | [`Record::value`] |
//! | A map, or a ranking | [`Record::everywhere`]; added up by town [`Record::by_town`] |
//! | The ends of a scale | [`Record::range`] |
//! | What happened, and why | [`Record::about`], [`Record::news`], [`Record::story`], [`Record::chronicle`] |
//!
//! What was asked lately is kept at hand, by all copies of a record together. A line over
//! three hundred years takes some milliseconds the first time and next to nothing after
//! that, and a map changes as fast as the timeline can be pulled.
//!
//! # How it is kept
//!
//! `list/` says what is remembered. At the end of a month `gather` reads it all from the
//! sight and adds it up by town and region, `pack` writes it into a [`Page`], and `fold`
//! makes a year of twelve months; `linked` works out the price levels, which need the year before. A page is cut into tiles of a few thousand figures, each
//! pressed by itself, so one figure is found without unpacking the rest; most pages hold
//! only what is unlike an earlier one, the first of its year or of its decade. `ask` and
//! `lately` read them again, `like` names the series of our own time that a line has its like in, `family` knows which tract was cut from which, `told` keeps
//! the happenings. `marks` notices what no single part of the economy could: that a price
//! has run away, or that a town has passed ten thousand. `known` says what a town is known for. `then` puts the figures of an earlier
//! month back into a board. `twins` finds a figure of one
//! history in another, where the same town may have another number. `says` turns a month into a few numbers, by which two programs are held
//! against one another.

mod ask;
mod causes;
mod chronicle;
mod codes;
mod family;
mod fold;
mod gather;
mod heaps;
mod known;
mod lately;
pub mod like;
mod linked;
mod list;
mod marks;
pub mod measures;
pub mod news;
mod pack;
mod pairs;
mod papers;
mod place;
mod says;
mod scale;
mod steady;
mod story;
mod then;
mod told;
mod turned;
mod turns;
pub mod twins;

pub use chronicle::{Beside, Chronicle};
pub use heaps::MANY;
pub use list::earned_and_moved;
pub use measures::{ALL, At, Empty, Grain, Measure, MeasureId, Over, Scale, Sum, Two, WHOLE, measures, owner_of, use_of};
pub use news::{Item, Story, Turn};
pub use says::{HAPPENED, Says};
pub use then::NOT_PUT_BACK;
pub use turned::GaveUp;

use base::*;
use board::{Board, Happening, Thing};
use facts::Catalogue;
use land::Land;
use measures::number_of;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::Arc;
use ways::Ways;

/// A region as it stood on one day: all that the picture and the screens may see of it.
/// Copies are cheap to hand about and never change.
#[derive(Clone)]
pub struct Sight {
    pub day: Day,
    pub facts: Arc<Catalogue>,
    pub land: Arc<Land>,
    pub ways: Arc<Ways>,
    pub board: Arc<Board>,
}

impl Sight {
    /// A song, a haircut and electricity are gone as they are sold.
    fn is_gone_as_sold(&self, ware: WareId) -> bool { matches!(self.facts.wares[ware], facts::Ware::Good(g) if self.facts.goods[g].spoils_a_day > 0.99) }
    /// What was used here of a ware. What is gone as it is sold is used by whoever bought it, and nobody writes that down a second time
    /// ([`board::WareLine::used`] does not know it): of this it is all that was sold and did not go to another town.
    pub fn used(&self, ware: WareId, l: &board::WareLine) -> ByMonth<Amount> { if self.is_gone_as_sold(ware) { l.used.max(l.sold - l.went) } else { l.used } }
    /// What lies here of a ware for a later day. Of what is gone as it is sold that is none, though tonight a week's current for tomorrow's market may be
    /// on somebody's shelf.
    pub fn stored(&self, ware: WareId, l: &board::WareLine) -> Amount { if self.is_gone_as_sold(ware) { Amount::NONE } else { l.stored } }
    /// Hours a day of work in a town that nobody was found for, in all trades together. As many as at one market: whoever finds nobody asks for the same hours
    /// again at the next.
    pub fn hours_wanted(&self, town: TownId) -> Option<f64> {
        if town.index() >= self.board.wares.rows() { return None; }
        let row = self.board.wares.row(town);
        Some(self.facts.trades.ids().map(|t| row[self.facts.ware(facts::Ware::Hours(t)).index()].lacking().to_f64()).sum::<ByMonth<f64>>().a_week().0)
    }
    /// The same as places for so many people, each of whom works as long as is usual in the town.
    pub fn places_open(&self, town: TownId) -> Option<f64> {
        let year = self.board.living.get(town)?.works;
        // Hours are hired for all days but Sundays, whether or not a holiday is among them.
        let a_day = year.all().0 / (year.days() + year.off());
        if a_day > 0.0 { Some(self.hours_wanted(town)? / a_day) } else { None }
    }
}

/// The memory of one history. A copy costs little: it shares pages, happenings and what
/// was asked lately with the one it was made from.
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Record {
    // What only grows stands first, so that whoever keeps a record again and again finds
    // most of its bytes where they were.
    /// Every year that is over. The last ten also have their months.
    pub(crate) years: Vec<Page>,
    pub(crate) told: told::Told,
    pub(crate) family: family::Family,
    /// Days on which the player changed something.
    pub(crate) edits: Vec<Day>,
    /// Whole years of months, the oldest first, and the months of this year so far.
    pub(crate) months: Vec<Page>,
    /// Months out of years of which only the year is kept, for somebody who looks at one of them and
    /// has had it lived again. They are never put away.
    #[serde(skip)]
    pub(crate) again: Vec<Page>,
    #[serde(skip)]
    pub(crate) lately: lately::Lately,
}

/// All measures at the end of one month or year, packed. Pages are shared between
/// histories up to the day they part.
#[derive(Clone, Serialize, Deserialize)]
pub struct Page {
    /// Its last day.
    pub day: Day,
    /// Does it stand for a year?
    pub(crate) year: bool,
    /// The last day of the page of the same kind that this one is told as the difference to.
    pub(crate) base: Option<Day>,
    /// A name made from all that is in it. Two pages with one name say the same.
    pub(crate) id: u64,
    pub(crate) packed: Arc<Vec<u8>>,
}

/// A figure asked for: of what, where, and of which ware, idea or kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Figure {
    pub measure: MeasureId,
    pub at: At,
}

impl Figure {
    /// By the name of the measure. None if there is no such measure.
    pub fn of(key: &str, at: At) -> Option<Figure> { MeasureId::of(key).map(|measure| Figure { measure, at }) }
}

impl Record {
    /// Takes down the board at the end of a month, and folds months older than ten
    /// years into their years.
    ///
    /// A page of the same day or a later one is thrown away first: then an earlier day is
    /// being lived again. Tell the happenings of the month before this, so that everything
    /// stands in the order of its days.
    pub fn take(&mut self, sight: &Sight) { fold::take(self, sight) }
    /// Takes down the board in the middle of a month, for as long as nothing later comes: so that a
    /// game that rests there says the same on a line as on a card. Nothing is noticed on such a day;
    /// that waits for the end of the month.
    pub fn take_so_far(&mut self, sight: &Sight) {
        // A game that is taken up again on the last evening of a month has that month already, and its
        // year if it was the last of one.
        if self.last() != Some(sight.day) { fold::so_far(self, sight) }
    }
    /// Takes down a month that has been lived again and that the record had let go. In every answer
    /// it stands for itself from then on, and its year for the other months.
    pub fn take_again(&mut self, sight: &Sight) { fold::again(self, sight) }
    pub fn tell(&mut self, happenings: Vec<Happening>) { self.told.add(happenings) }
    pub fn edited(&mut self, day: Day) { self.edits.push(day); }
    /// The end of the first month that is known, also when only its year is kept.
    pub fn first(&self) -> Option<Day> { ask::first(self) }
    pub fn last(&self) -> Option<Day> { ask::last(self) }

    /// One figure over time, oldest first. A gap in what is known is a gap in the line.
    ///
    /// Years stand on their last day and months on theirs. What passes is told by the year
    /// in both, so the line has no step where the months begin. A tract that was cut from
    /// another begins with that one's figures, and one that has been cut since goes on with
    /// its children's.
    pub fn line(&self, figure: Figure) -> Vec<(Day, Option<f32>)> { ask::line(self, figure) }
    /// The same by whole years, without months: also for the last ten years.
    pub fn yearly(&self, figure: Figure) -> Vec<(i32, Option<f32>)> { ask::yearly(self, figure) }
    /// Several figures added up over time. A gap only where none of them is known.
    pub fn sum_line(&self, figures: &[Figure]) -> Vec<(Day, Option<f32>)> { ask::sum_line(self, figures) }
    /// The same to be drawn from a day on, or from the first: one kind of point from end to end. By the months where all of them are kept, and
    /// otherwise by the years, whose last point is that of the twelve months that ended last. Whoever wants the months asks for ten years.
    pub fn drawn(&self, figures: &[Figure], from: Option<Day>) -> Vec<(Day, Option<f32>)> { ask::drawn(self, figures, from) }
    /// What the works of a firm earned together, each as long as it was the firm's, to be drawn in the same way.
    pub fn firm_earned(&self, id: FirmId, firm: &board::FirmLine, from: Option<Day>) -> Vec<(Day, Option<f32>)> { story::firm_earned(self, id, firm, |list| self.drawn(list, from)) }
    /// Is that told by its years?
    pub fn drawn_by_years(&self, from: Option<Day>) -> bool { ask::by_years(self, from) }
    /// The day on which the page ends that tells of a day: the last of its month, or of its year
    /// where the months are gone.
    pub fn told_on(&self, day: Day) -> Option<Day> { ask::page_of(self, day).map(|p| p.day) }
    /// Is the month a day lies in written down by itself, and not only as a part of its year?
    pub fn has_month(&self, day: Day) -> bool { ask::page_of(self, day).is_some_and(|p| !p.year && p.day.month_count() == day.month_count()) }
    /// The last of the months in it that were lived again, if there are any.
    pub fn last_again(&self) -> Option<Day> { self.again.last().map(|p| p.day) }
    /// The same record told by whole years alone: whoever asks it for the last day of a year hears of the
    /// year and not of its December. This year so far is not in it.
    pub fn by_years(&self) -> Record { Record { months: Vec::new(), again: Vec::new(), ..self.clone() } }
    /// The same record with the months that another one had lived again.
    pub fn with_months_of(&self, other: &Record) -> Record { Record { again: other.again.clone(), ..self.clone() } }
    /// A figure in the month a day lies in, or in its year where the months are gone. In a
    /// month that is not over it is the last one's.
    pub fn value(&self, figure: Figure, day: Day) -> Option<f32> { ask::value(self, figure, day) }
    /// One measure everywhere on one day, for a map. `of` narrows it to a ware, an idea,
    /// a kind; its place is not looked at.
    ///
    /// Where `of` names no ware, idea or kind and the measure has one, it is a ranking:
    /// `At::Region` gives every ware for the whole region (`At::Ware`), `At::Town` every
    /// ware in that town, `At::Group` every want of that group. Places that have none of it
    /// are left out, so a town that makes no nails is not in the list of `made`.
    pub fn everywhere(&self, measure: MeasureId, of: At, day: Day) -> Vec<(At, f32)> { ask::everywhere(self, measure, of, day) }
    /// What each good usually costs, in the pounds of the first year: the middle of its prices over all its years,
    /// with the rise of all prices taken out. For holding goods against one another.
    pub fn steady_prices(&self) -> BTreeMap<WareId, f64> { steady::prices(self) }
    /// How many pounds of a day bought what one bought in the beginning.
    pub fn level_on(&self, day: Day) -> f64 { ask::page_of(self, day).map_or(1.0, |p| steady::level(self, p)) }
    /// Tracts, works, groups or banks added up for each town, by the rule of the measure.
    pub fn by_town(&self, measure: MeasureId, day: Day) -> Vec<(TownId, f32)> { ask::by_town(self, measure, day) }
    /// The range of a measure over a stretch of time, leaving out this share of the most
    /// extreme places at each end.
    pub fn range(&self, measure: MeasureId, of: At, from: Day, to: Day, leave_out: f32) -> Option<(f32, f32)> { ask::range(self, measure, of, from, to, leave_out) }

    /// The region in the month a day lies in, as far as it is written down: that of a later day with
    /// what is kept by the month put back into its board and its ways, and without whatever came
    /// afterwards. The rest is that of the later day: the land, and the figures in [`NOT_PUT_BACK`].
    pub fn sight_of(&self, later: &Sight, day: Day) -> Sight { then::sight_of(self, later, day) }
    /// The figures that a sight tells otherwise than they are written down for a day: how many places have
    /// each, and at how many of them it differs. The smoke test on earlier days asks.
    pub fn unlike(&self, sight: &Sight, day: Day) -> Vec<(&'static str, usize, usize)> { then::unlike(self, sight, day) }
    /// Does a board tell of the month a day lies in what was written down then? Asked of a month
    /// that has been lived again.
    pub fn agrees(&self, board: &Board, day: Day) -> bool {
        let Some(people) = MeasureId::of("people") else { return false };
        // Where only the year is written down there is nothing to hold it against.
        if !self.has_month(day) { return true; }
        let then = self.everywhere(people, At::Region, day);
        let now: Vec<(At, f32)> = board.towns_alive().map(|(t, l)| (At::Town(t), l.people as f32)).collect();
        !then.is_empty() && then == now
    }

    /// What a town used less of in the last year because it had grown dear, out of all that serves one
    /// want, and what it took in its place. None where nothing gave way, or before two years are over.
    pub fn gave_up(&self, sight: &Sight, town: TownId, want: WantId) -> Option<GaveUp> { turned::turned(self, sight, town, want) }

    /// What a town is known for in the country: the good of which it has sent most away in the last five years.
    pub fn known_for(&self, sight: &Sight, town: TownId) -> Option<GoodId> { known::known_for(self, sight, town) }

    /// All that is said of a month, as a number for each measure and one for what happened: two histories whose numbers are the
    /// same tell the same, however either of them is kept (`says`). Empty where only the year of it is written down.
    pub fn says(&self, month: Day) -> Vec<Says> { says::says(self, month) }
    /// The last days of the months of a year that are written down by themselves.
    pub fn months_of(&self, year: i32) -> Vec<Day> { says::months(self, year) }

    pub fn happenings(&self) -> &[Happening] { self.told.all() }
    /// How large a piece of news something is that was told, on the one scale of all news (`scale`): from 1 on it is worth a headline.
    pub fn how_large(&self, h: &Happening) -> f32 { self.told.size_of(h, false) }
    /// What happened after one day and up to another.
    pub fn between(&self, from: Day, to: Day) -> &[Happening] { self.told.between(from, to) }
    /// Everything that names a thing, oldest first.
    pub fn about(&self, thing: Thing) -> Vec<&Happening> { self.told.about(thing) }
    pub fn edits(&self) -> &[Day] { &self.edits }
    /// A copy that stops at a day, for a history that begins there. Shares its pages.
    pub fn until(&self, day: Day) -> Record { ask::until(self, day) }
}
