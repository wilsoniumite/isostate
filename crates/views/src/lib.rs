//! The map views and the graphs (design page 19).
//!
//! Knows: which figure each view lays over the land, and how.
//! Does not know: how the figure came about, or how a colour gets onto the card.
//! Promises: one more view is one more line in [`views`], and one more graph one more in
//! [`graphs`]. `figures` has the shelves of lines to look up. Map, graph, card and the number under the pointer all read the record.
//!
//! # How a view comes about
//!
//! `list.rs` holds the views. Most are a line and nothing else: the name of a measure and
//! how it is drawn. `numbers.rs` fetches that measure at every place, narrows it to a good
//! or a group, and turns it into change where a trend is asked for. `ends.rs` finds the two
//! ends of the scale, `colour.rs` the inks, `key.rs` the card beside it, and `lay.rs` puts
//! everything over the land in the one order in which it stays readable.
//!
//! A view that no single measure can fill has a function of its own, named in its line:
//! `goods.rs`, `country.rs`, `folk.rs`, `roads.rs`, `below.rs`, `change.rs`. Loads that
//! share a road are gathered into streams by `streams.rs`.
//!
//! # Drifting and not jumping
//!
//! Everything here follows smoothly from the figures. The ends of a scale on the ground are taken
//! over years, and an extreme year comes in and goes out of them by degrees. Widths and discs
//! are measured by the mean of the few largest, never by a round figure that would flip
//! from one to the next. Only what the key *says* is round.

mod below;
mod change;
pub mod colour;
mod country;
pub mod gate;
mod ends;
pub mod figures;
mod folk;
mod goods;
pub mod graphs;
mod ground;
mod journeys;
mod key;
mod lay;
mod list;
mod numbers;
mod outlines;
mod places;
mod roads;
mod streams;
pub mod years;

pub use colour::{Inks, Range};
pub use graphs::{GraphKind, GraphSpec, graphs};
pub use years::{YearCell, YearSheet, in_years};

use base::*;
use board::Thing;
use record::{At, Figure, MeasureId, Record, Sight};
use scene::Layer;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ViewId(pub u16);

/// What a view asks to be told before it can draw.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Needs { Nothing, Good, Idea, Town, GoodAndTown, WayKind, GroupOfPeople }

/// How it is drawn; which of them can lie over one another follows from this.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Drawn { Land, Ground, Contours, Hatch, Borders, Flows, Arcs, Discs, Squares, Figures }

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Fold { Good, Land, People, Work, Ways, Water, Ground, Ideas, Government, Change }

pub struct View {
    /// "price", "traffic". Its words stand under `view.`: the name and the question.
    pub key: &'static str,
    pub fold: Fold,
    pub drawn: Drawn,
    pub needs: Needs,
    pub measure: Option<&'static str>,
    /// Taken for each head, each km², or as it is.
    pub per: Per,
    /// For what no single measure gives: seams, tunnels, travel times.
    pub special: Option<fn(&Asked) -> Vec<Layer>>,
    /// What the key can narrow it to besides what it needs: traffic to one good, trade to
    /// one town.
    pub may: &'static [Needs],
    pub(crate) hooks: list::Hooks,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Per { AsIs, Head, Km2, Hectare }

impl View {
    /// "view.price": what it is called.
    pub fn name(&self) -> Word { Word::from(format!("view.{}", self.key)) }
    /// By what it can be measured, with a word for each, the usual one first. Empty where there is only one way.
    pub fn counts(&self) -> &'static [(Count, &'static str)] {
        match self.key {
            "works" => &[(Count::Usual, "count.hands"), (Count::Tonnes, "count.tonnes"), (Count::Pounds, "count.pounds")],
            "traffic" => &[(Count::Usual, "count.tonnes"), (Count::Pounds, "count.pounds")],
            _ => &[],
        }
    }
    /// "view.price.asks": the question it answers.
    pub fn question(&self) -> Word { Word::from(format!("view.{}.asks", self.key)) }
}
impl Fold {
    pub const ALL: [Fold; 10] =
        [Fold::Good, Fold::Land, Fold::People, Fold::Work, Fold::Ways, Fold::Water, Fold::Ground, Fold::Ideas, Fold::Government, Fold::Change];
    pub fn name(self) -> Word {
        Word::new(match self {
            Fold::Good => "view.fold.good",
            Fold::Land => "view.fold.land",
            Fold::People => "view.fold.people",
            Fold::Work => "view.fold.work",
            Fold::Ways => "view.fold.ways",
            Fold::Water => "view.fold.water",
            Fold::Ground => "view.fold.ground",
            Fold::Ideas => "view.fold.ideas",
            Fold::Government => "view.fold.government",
            Fold::Change => "view.fold.change",
        })
    }
}

/// Every view there is.
pub fn views() -> &'static [View] { list::VIEWS }

/// The view of a name: "price".
pub fn find(key: &str) -> Option<ViewId> { views().iter().position(|v| v.key == key).map(|i| ViewId(i as u16)) }

impl ViewId {
    pub fn view(self) -> &'static View { &views()[(self.0 as usize).min(views().len() - 1)] }
}

/// A view that is on, narrowed as the player has it. Begin with [`Chosen::plain`]: there
/// may be more to choose one day.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Chosen {
    pub view: ViewId,
    pub ware: Option<WareId>,
    pub idea: Option<IdeaId>,
    pub town: Option<TownId>,
    pub way_kind: Option<WayKindId>,
    pub lives_on: Option<board::LivesOn>,
    pub range: Range,
    /// Coloured by change since so many years, in place of level.
    pub trend: Option<u16>,
    pub unknown_too: bool,
    /// Coloured by change since a day picked on the timeline. Goes before `trend`.
    #[serde(default)]
    pub since: Option<Day>,
    /// The switch in the key: steps by ratio, or even. None leaves it as the measure has it.
    #[serde(default)]
    pub ratio: Option<bool>,
    /// A number that would colour the ground is drawn as lines of equal value instead, so
    /// that it can lie over another.
    #[serde(default)]
    pub lines: bool,
    /// Coloured by what this history has more, or less, than the other one.
    #[serde(default)]
    pub against: bool,
    /// What its squares and widths are measured by, where there is more than one way ([`View::counts`]).
    #[serde(default)]
    pub count: Count,
}

/// By what a thing is large.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Count {
    /// As the view has it by itself: people in a works, tonnes on a road.
    #[default]
    Usual,
    Tonnes,
    Pounds,
}

/// Everything a view may read.
#[derive(Clone, Copy)]
pub struct Asked<'a> {
    pub chosen: &'a Chosen,
    pub sight: &'a Sight,
    pub record: &'a Record,
    pub other: Option<(&'a Sight, &'a Record)>,
    pub day: Day,
    pub metres_a_point: f64,
}

/// The key of a view: what stands beside it on the screen.
#[derive(Clone, Debug)]
pub struct KeyCard {
    pub view: ViewId,
    pub unit: Unit,
    pub ends: Option<(f32, f32)>,
    pub middle: Option<(f32, Said)>,
    /// Round figures between the ends: where lines of equal value are drawn.
    pub steps: Vec<f32>,
    /// The colours of the map from the lower end to the upper.
    pub bar: Vec<scene::Colour>,
    pub kinds: Vec<(Said, scene::Colour)>,
    /// How much of the whole the drawn flows are.
    pub shown: Option<f32>,
    /// The three that rose and the three that fell most.
    pub movers: Vec<(Thing, f32)>,
    pub empty_because: Option<Said>,
    /// The day it tells of, and the day since which it tells of change.
    pub day: Day,
    pub since: Option<Day>,
    /// Are the steps by ratio? None where there is nothing to switch.
    pub ratio: Option<bool>,
    /// Do its ends go by the years that the player chooses ([`Chosen::range`])?
    pub by_years: bool,
    /// What a line so many points wide, and a disc so many points across, stand for. They
    /// count in `sizes`, which is not always the `unit` of the colours: people as discs lie
    /// over people to the km².
    pub widths: Vec<(f32, f32)>,
    pub discs: Vec<(f32, f32)>,
    pub sizes: Unit,
}

/// Lays the chosen views, in the one order in which they stay readable. There is one key
/// for each view, in the order asked.
///
/// Some milliseconds for each view that colours the ground. Call it when the day, the
/// choice or the height of the eye has changed, and not for every picture.
///
/// One history less another is shown on the last day that both have come to, and
/// [`KeyCard::day`] says which.
pub fn lay(asked: &[Asked]) -> (Vec<Layer>, Vec<KeyCard>) { lay::lay(&together(asked)) }
/// The same views twice, side by side: another year, another good or another history to
/// the right of a line across the window. Both sides share one scale, so that a colour
/// means the same on either.
pub fn beside(left: &[Asked], right: &[Asked], at: f32) -> (Vec<Layer>, Vec<KeyCard>, Vec<KeyCard>) { lay::beside(&together(left), &together(right), at) }
/// Which of the views that are on have to go when another is put on.
pub fn gives_way(on: &[Chosen], new: ViewId) -> Vec<usize> { lay::gives_way(on, new) }
/// The number under the pointer, for each view that is on.
pub fn under(asked: &Asked, at: Spot) -> Option<(Figure, f32)> { places::under(&asked.together(), at) }
/// The same in words, also where it is no number of the record: "Pasture", "6 hours from
/// Blackford", "Limestone".
pub fn says(asked: &Asked, at: Spot) -> Option<Said> { places::says(&asked.together(), at) }
fn together<'a>(asked: &[Asked<'a>]) -> Vec<Asked<'a>> { asked.iter().map(Asked::together).collect() }
/// The view that shows a measure, for the small map mark beside a number.
pub fn view_of(measure: MeasureId) -> Option<ViewId> { list::view_of(measure) }

/// Views kept together under a name. A few come with the game.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Set { pub name: Word, pub views: Vec<Chosen> }
pub fn sets(sight: &Sight) -> Vec<Set> { list::sets(sight) }

impl Chosen {
    pub fn plain(view: ViewId) -> Chosen {
        Chosen {
            view,
            ware: None,
            idea: None,
            town: None,
            way_kind: None,
            lives_on: None,
            range: Range::ThirtyYears,
            trend: None,
            unknown_too: false,
            since: None,
            ratio: None,
            lines: false,
            against: false,
            count: Count::Usual,
        }
    }
    /// The figure it shows at a place.
    pub fn at(&self, place: At) -> Option<Figure> { places::figure(self, place) }
    /// Does it show change, and since when?
    pub fn changed_since(&self, day: Day) -> Option<Day> {
        self.since.or(self.trend.map(|y| day - y as i32 * calendar::DAYS_IN_YEAR)).filter(|d| *d < day)
    }
}

impl<'a> Asked<'a> {
    pub(crate) fn view(&self) -> &'static View { self.chosen.view.view() }
    /// The day since which change is to be shown, where the view has any to show.
    pub(crate) fn since(&self) -> Option<Day> { self.chosen.changed_since(self.day).filter(|_| numbers::can_change(self.view())) }
    /// The good it is narrowed to, if what was chosen is a good.
    pub(crate) fn good(&self) -> Option<GoodId> {
        match self.sight.facts.wares.get(self.chosen.ware?)? {
            facts::Ware::Good(g) => Some(*g),
            _ => None,
        }
    }
    /// The same question about another day, or with something else chosen.
    pub(crate) fn with<'b>(&'b self, chosen: &'b Chosen, day: Day) -> Asked<'b> { Asked { chosen, day, ..*self } }
    /// Where one history is taken from the other, the last day that both have come to. The
    /// other one often lags years behind while it is lived, and what the played one grew by in
    /// those years is not what the change did.
    pub(crate) fn together(&self) -> Asked<'a> {
        let behind = self.other.map(|(there, _)| there.day).filter(|d| self.day - *d > 31);
        let less_the_other = self.chosen.against || self.view().key == list::THE_OTHER;
        Asked { day: behind.filter(|_| less_the_other).unwrap_or(self.day), ..*self }
    }
}
