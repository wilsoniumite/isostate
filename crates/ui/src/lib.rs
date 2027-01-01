//! The toolkit the screens are made with: words, layout, tooltips inside tooltips,
//! graphs, lists of three hundred rows that hold still (design page 18).
//!
//! Knows: boxes, letters, the mouse, the keys, and the words of a language.
//! Does not know: what a town, a good or a price is.
//! Promises: a page is written as a tree of [`El`]s from what is to be shown, and
//! nothing on it jumps: a row keeps its place while its numbers change.
//!
//! **How a picture comes about.** [`Ui::hear`] settles at once what a click or a key means,
//! by what the last picture showed. [`Ui::show`] then takes the page as it is now, lays it
//! beside the boxes of the last picture (`make`), lets taffy work out what has changed
//! (`form`), and draws it (`page`, and one file for each larger kind of thing). Whatever was
//! clicked is found again by its mark and gives back its act.
//!
//! **Sizes.** Everything a page says is in points at the usual size of text. When the player
//! wants larger text, all that stands in a [`Place`] grows with it: letters, rows, gaps and
//! columns alike. The place itself does not, so a page that has room to give should make its
//! panels wider by [`Ui::times`].

pub mod graph;
pub mod icons;
pub mod look;
pub mod tips;
pub mod words;

mod controls;
mod faces;
mod flows;
mod form;
mod hand;
mod inside;
mod letters;
mod make;
mod marks;
mod numbers;
mod page;
mod pen;
mod plot;
mod reading;
mod scale;
mod spread;
mod stack;
mod table;
mod tree;

pub use graph::{Graph, GraphLine, RightScale, Shade, Tick};
pub use icons::Icons;
pub use letters::Ruler;
pub use look::Look;
pub use reading::{Written, Wrong};
pub use tips::tip_page;
pub use words::{Nameless, Named, Words};

use base::*;
use draw::Sheet;

/// A name for something on the screen that lasts from one picture to the next.
pub type ElId = u64;

/// What a page is made of. `Act` is the screen's own list of things that can happen; a
/// click gives back the one written on what was clicked.
#[derive(Clone, Debug)]
pub enum El<Act> {
    Column { gap: f32, kids: Vec<El<Act>> },
    Row { gap: f32, kids: Vec<El<Act>> },
    /// Grows to fill what is left in its row or column.
    Fill(Box<El<Act>>),
    Sized { wide: Option<f32>, high: Option<f32>, kid: Box<El<Act>> },
    Panel { pad: f32, kid: Box<El<Act>> },
    /// Darker paper, or none, behind something, with so much room round it: at the sides, and above and below. For every
    /// other row of a list, for a headline number, for a warning.
    Shade { pad: [f32; 2], ink: Option<[f32; 4]>, kid: Box<El<Act>> },
    /// Scrolls when it is higher than its place. Remembers where by its id.
    Scroll { id: ElId, kid: Box<El<Act>> },
    /// A long list, of which only the rows in view are made.
    Table(Table<Act>),
    Text { text: String, look: TextLook },
    /// Something with a name or a number that answers when the pointer rests on it.
    Term { text: String, look: TextLook, tip: Tip, act: Option<Act> },
    Link { text: String, kind: LinkKind, act: Act, tip: Option<Tip> },
    Button { text: String, icon: Option<Icon>, on: bool, off: bool, act: Act, tip: Option<Tip> },
    /// A line in a list of things that can be switched on. `one` says that only one of its
    /// kind can be on at a time.
    Check { text: String, on: bool, one: bool, off: bool, act: Act, tip: Option<Tip> },
    Icon { icon: Icon, size: f32, tip: Option<Tip>, act: Option<Act> },
    /// A picture in many colours, handed over once with [`Ui::keep_picture`]: a kept game as it
    /// was left, a planet. Until it is there an empty plate stands in its place. `on` is a frame
    /// round the one of several that is chosen.
    Picture { picture: PictureId, wide: f32, high: f32, on: bool, tip: Option<Tip>, act: Option<Act> },
    /// Parts of a whole.
    Bar { parts: Vec<(f32, [f32; 4], Option<Tip>)>, high: f32 },
    /// Two bars back to back or side by side: made and used. Shares of the longest bar in
    /// the list, 0 to 1. `hatched` is the share of what was made, 0 to 1, that never left the
    /// walls it was made in.
    Pair { a: f32, b: f32, hatched: f32 },
    Graph { graph: Graph, high: f32, pick: Option<fn(Day) -> Act> },
    Flows { flows: Sankey<Act>, high: f32 },
    Tree(Tree<Act>),
    Slider { id: ElId, lo: f64, hi: f64, at: f64, ticks: Vec<(f64, [f32; 4])>, act: fn(f64) -> Act },
    Input { id: ElId, text: String, hint: String, act: fn(String) -> Act },
    /// One of several. They stand open side by side, or `hang` in a list that opens; more than
    /// six always hang.
    Choices { id: ElId, choices: Vec<(String, Act, bool)>, hang: bool },
    Fold { id: ElId, head: Box<El<Act>>, open_at_first: bool, kid: Box<El<Act>> },
    /// Something that can be changed where it stands. As long as the key for changing is held, it has a bright edge, a click on
    /// it does this and nothing else, and its tooltip says what. Without an act it cannot be changed, and the tooltip says why.
    Change { act: Option<Act>, tip: Tip, kid: Box<El<Act>> },
    Space(f32),
    Rule,
    Nothing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TextLook {
    Title, Heading, #[default] Body, Small, Faint, Number, Good, Bad,
    /// Names written straight on the land and on the water, without paper under them.
    OnLand, OnWater,
}

/// A term of the game, a thing in the region, a page of Wikipedia.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkKind { Term, Place, Web }

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Icon(pub u32);

/// A picture, by a number that its owner has chosen for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PictureId(pub u32);

/// What a tooltip will show; made only when it opens. The order of a tooltip is always:
/// term, value, line, parts, sentences, links.
#[derive(Clone, Debug, PartialEq)]
pub struct Tip { pub term: Word, pub value: Option<Said>, pub figure: Option<TipFigure>, pub parts: Vec<(Word, f64, Unit)>, pub about: Vec<(Word, Said)> }
/// A name by which `screens` finds the line to draw. `ui` hands it back unread.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TipFigure(pub [u32; 4]);

#[derive(Clone, Debug)]
pub struct Table<Act> {
    pub id: ElId,
    pub heads: Vec<Head<Act>>,
    /// Rows keep the order they were given when the table was opened or last sorted.
    pub rows: Vec<TableRow<Act>>,
    pub row_high: f32,
}
#[derive(Clone, Debug)]
pub struct Head<Act> {
    pub text: String,
    pub wide: f32,
    pub right: bool,
    pub sort: Option<Act>,
    pub tip: Option<Tip>,
    /// Which columns go first where there is not room for all, as when the letters are large:
    /// the highest number first, and those with 0 never.
    pub spare: u8,
}
#[derive(Clone, Debug)]
pub struct TableRow<Act> { pub key: Key, pub cells: Vec<El<Act>>, pub act: Option<Act>, pub grey: bool, pub moved: i8, pub chosen: bool }

/// Streams as wide as their value, from left through the middle to right. A stream names its
/// two ends by number, counted through all knots: first those on the left, then those in
/// the middle, then those on the right. It may also join two in the middle.
#[derive(Clone, Debug)]
pub struct Sankey<Act> { pub left: Vec<Knot<Act>>, pub middle: Vec<Knot<Act>>, pub right: Vec<Knot<Act>>, pub streams: Vec<(usize, usize, f64, [f32; 4])> }
#[derive(Clone, Debug)]
pub struct Knot<Act> { pub text: String, pub value: f64, pub act: Option<Act>, pub tip: Option<Tip> }

/// Boxes that hang from what they need, top to bottom, with years down the side. A join goes
/// from what is needed to what needs it. `fill` is the share of the box that is filled in, 0
/// to 1.
#[derive(Clone, Debug)]
pub struct Tree<Act> { pub id: ElId, pub boxes: Vec<TreeBox<Act>>, pub joins: Vec<(usize, usize)>, pub rows: Vec<String> }
#[derive(Clone, Debug)]
pub struct TreeBox<Act> { pub icon: Option<Icon>, pub text: String, pub under: String, pub row: usize, pub fill: f32, pub near: bool, pub faint: bool, pub act: Act, pub tip: Option<Tip>, pub change: Option<(Act, Tip)> }

/// What the player did, in plain terms; made from the window's events by `app`. Places are in
/// points of the window. One notch of the wheel away from the player is 1.
#[derive(Clone, Debug, PartialEq)]
pub enum Doing { Move([f32; 2]), Press(Button), Release(Button), Wheel(f32), Key { key: KeyName, down: bool, shift: bool, ctrl: bool }, Typed(String), Resized([f32; 2]), Leave,
    /// The key for changing things went down or up: Ctrl, or ⌘ on a Mac.
    Changing(bool),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button { Left, Right, Middle }
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum KeyName { Letter(char), Space, Enter, Escape, Tab, Back, Delete, Up, Down, Left, Right, Home, End, F(u8), Plus, Minus }

/// The toolkit's own memory: what is open, scrolled, typed, pointed at.
pub struct Ui { pub(crate) inside: Box<inside::Inside> }

/// One part of the screen, in the order they lie over one another. What stands in it is as
/// high as it needs to be and at most as high as the place. It takes the whole height as soon
/// as anything in it does: a [`El::Fill`] in a column. A place without a height reaches down
/// to the foot of the window.
/// `shown` is 1 for whatever is there, and less for what comes or goes by degrees.
/// From one picture to the next a place is known by where it stands. One that moves with the land needs a name by which it is
/// known wherever it has gone, or a click on it is lost.
pub struct Place<Act> { pub at: draw::Rect, pub el: El<Act>, pub shown: f32, pub named: Option<ElId> }

pub struct Outcome<Act> {
    pub acts: Vec<Act>,
    /// The pointer is over the sheet, so the map should not hear it.
    pub over: bool,
    /// Something is still moving or about to open: draw again soon.
    pub again: bool,
}

impl Ui {
    pub fn new(words: Words) -> Ui { Ui { inside: Box::new(inside::Inside::new(words)) } }
    pub fn words(&self) -> &Words { &self.inside.words }
    pub fn icons(&self) -> &Icons { &self.inside.icons }
    /// For whoever has to know how long a word will be before it is laid out.
    pub fn ruler(&mut self) -> Ruler { self.inside.letters.ruler() }
    /// Another language.
    pub fn speak(&mut self, words: Words) { self.inside.words = words; }

    /// How large all text is, and everything with it: 1 to 2.
    pub fn scale(&mut self, times: f32) {
        let times = if times.is_finite() { times.clamp(0.5, 4.0) } else { 1.0 };
        if times != self.inside.times {
            self.inside.times = times;
            self.inside.measure_anew();
        }
    }
    pub fn times(&self) -> f32 { self.inside.times }
    /// How many dots of the screen a point has: 1 on an ordinary screen, 2 on a fine one.
    /// Letters are cut for it, and it goes along with every sheet as [`Sheet::scale`], by which
    /// the painter multiplies. Whoever knows the window has to say it, also when the window is
    /// moved to another screen.
    pub fn dots(&mut self, a_point: f32) {
        let dots = if a_point.is_finite() { a_point.clamp(0.25, 8.0) } else { 1.0 };
        if dots != self.inside.dots {
            self.inside.dots = dots;
            self.inside.measure_anew();
        }
    }
    /// Hands over a picture that pages may show from now on, or a new one under an old number.
    /// It goes to the graphics card with the next sheet.
    pub fn keep_picture(&mut self, picture: draw::Picture) {
        self.inside.pictures.insert(PictureId(picture.id));
        self.inside.new_pictures.push(picture);
    }
    /// For a new graphics card: hands over every letter once more with the next sheet.
    pub fn letters_again(&mut self) { self.inside.letters.again(); self.inside.painted.clear(); }

    pub fn hear(&mut self, doing: &Doing) { self.inside.hear(doing); }
    /// Would the toolkit use this key itself, because somebody is typing or a tooltip is open?
    /// Then it should mean nothing to the game. To be asked before [`Ui::hear`].
    pub fn takes(&self, doing: &Doing) -> bool { self.inside.takes(doing) }
    /// Is somebody typing in a box?
    pub fn typing(&self) -> bool { self.inside.hand.typing.is_some() }
    /// Is somebody typing in this one?
    pub fn typing_in(&self, id: ElId) -> bool { self.inside.hand.typing.as_ref().is_some_and(|t| t.id == make::named(id)) }
    /// Is the pointer on something of the toolkit's? The same as in the last [`Outcome`], but
    /// known as soon as the mouse has moved.
    pub fn over(&self) -> bool { self.inside.over() }
    /// Puts the player into a box to type in, with all that stands in it marked.
    pub fn focus(&mut self, id: ElId) {
        self.inside.leave_box();
        self.inside.hand.focus = Some(make::named(id));
    }
    /// Forgets where a scroll, a fold, a table or a tree stood, so that it opens afresh.
    pub fn forget(&mut self, id: ElId) {
        let id = make::named(id);
        let memory = &mut self.inside.memory;
        memory.scrolls.remove(&id);
        memory.folds.remove(&id);
        memory.tables.remove(&id);
        memory.trees.remove(&id);
    }

    /// Lays out and draws the places, opens tooltips by asking `tell` what is in them,
    /// and gives back what was clicked.
    ///
    /// `tell` is asked again for each picture while a tooltip is open, so that its numbers
    /// move along with the years.
    pub fn show<Act: Clone>(&mut self, places: Vec<Place<Act>>, seconds: f32, tell: &mut dyn FnMut(&Tip) -> El<Act>) -> (Sheet, Outcome<Act>) {
        self.inside.show(&places, seconds, tell)
    }
}
