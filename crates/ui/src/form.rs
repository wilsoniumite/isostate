//! Where everything goes. Each box of a page keeps a node in a taffy tree from one picture
//! to the next. A page is written anew every time, and laid beside its nodes: what is the
//! same is left alone, and taffy works out only what has changed.

use crate::TextLook;
use crate::letters::{Fit, Letters};
use crate::look::rect;
use draw::Rect;
use taffy::{
    AlignItems, AvailableSpace, Dimension, Display, FlexDirection, FlexWrap, LengthPercentage, LengthPercentageAuto, NodeId,
    Overflow, Point, Size, Style, TaffyTree,
};

/// Which way the things in a box follow one another.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Way { #[default] Down, Along }

/// Where a thing lies across its box.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Across { #[default] Stretch, Middle, Start }

/// How one box is laid out. All that can be said about it, in points of the window.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Form {
    pub way: Way,
    pub gap: f32,
    /// Left, top, right, bottom.
    pub pad: [f32; 4],
    pub wide: Option<f32>,
    pub high: Option<f32>,
    /// Takes what is left in its row or column, beyond its own size.
    pub grows: bool,
    /// Its own size counts for nothing there: two such things share a row evenly.
    pub evenly: bool,
    /// At least as high as the box round it.
    pub full: bool,
    /// Never smaller than it wants to be.
    pub keeps: bool,
    /// May be lower than what is in it, because something in it scrolls.
    pub gives: bool,
    /// May be narrower than what is in it.
    pub narrows: bool,
    /// What sticks out below is out of sight and can be scrolled to.
    pub scrolls: bool,
    /// Goes on in a further line when a line is full.
    pub turns: bool,
    pub across: Across,
    /// Where this one lies across its box, if not like its neighbours.
    pub own: Option<Across>,
}

/// What a box without boxes in it holds, as far as its size goes.
#[derive(Clone, Debug, Default)]
pub(crate) enum Say {
    #[default]
    Nothing,
    Text { text: String, look: TextLook, one_line: bool },
    /// A text with a picture beside it, or above it where that would be too wide.
    /// In a column no wider than `rail` the picture always stands above.
    Pictured { text: String, icon: f32, gap: f32, stacks: bool, rail: f32 },
    /// So large, and as wide as it may be if it spreads.
    Room { wide: f32, high: f32, spreads: bool },
}

/// A box that has its place.
#[derive(Debug)]
pub(crate) struct Laid {
    pub node: NodeId,
    pub kids: Vec<Laid>,
    form: Form,
    mark: u64,
}

pub(crate) struct Layouts {
    tree: TaffyTree<Say>,
    changed: bool,
}

fn align(across: Across) -> AlignItems {
    match across {
        Across::Stretch => AlignItems::STRETCH,
        Across::Middle => AlignItems::CENTER,
        Across::Start => AlignItems::START,
    }
}

impl Form {
    fn style(&self) -> Style {
        let size = |v: Option<f32>| v.map_or(Dimension::auto(), Dimension::length);
        let least = |nought: bool| if nought { LengthPercentageAuto::length(0.0) } else { LengthPercentageAuto::auto() };
        let least_high = if self.full { LengthPercentageAuto::percent(1.0) } else { least(self.gives) };
        let [left, top, right, bottom] = self.pad.map(LengthPercentage::length);
        Style {
            display: Display::Flex,
            flex_direction: if self.way == Way::Along { FlexDirection::Row } else { FlexDirection::Column },
            flex_wrap: if self.turns { FlexWrap::Wrap } else { FlexWrap::NoWrap },
            size: Size { width: size(self.wide), height: size(self.high) },
            min_size: Size { width: least(self.narrows), height: least_high },
            flex_grow: if self.grows { 1.0 } else { 0.0 },
            flex_shrink: if self.keeps { 0.0 } else { 1.0 },
            flex_basis: if self.evenly { Dimension::length(0.0) } else { Dimension::auto() },
            padding: taffy::Rect { left, right, top, bottom },
            gap: Size {
                width: LengthPercentage::length(self.gap),
                // Lines of one row stand closer than what is beside each other in it.
                height: LengthPercentage::length(if self.way == Way::Along { self.gap * 0.5 } else { self.gap }),
            },
            align_items: align(self.across),
            align_self: self.own.map(align),
            overflow: if self.scrolls { Point { x: Overflow::Hidden, y: Overflow::Scroll } } else { Point { x: Overflow::Visible, y: Overflow::Visible } },
            ..Style::default()
        }
    }
}

impl Layouts {
    pub(crate) fn new() -> Layouts { Layouts { tree: TaffyTree::with_capacity(2048), changed: false } }

    /// Fits a box of the last picture to what stands there now, or makes a new one. `same`
    /// says that its boxes inside are the very ones it had.
    pub(crate) fn settle(&mut self, old: Option<Laid>, form: Form, mark: u64, say: impl FnOnce() -> Say, kids: Vec<Laid>, same: bool) -> Laid {
        let Some(mut laid) = old else {
            self.changed = true;
            let nodes: Vec<NodeId> = kids.iter().map(|k| k.node).collect();
            let node = self.tree.new_with_children(form.style(), &nodes).expect("taffy never refuses a new node");
            if mark != 0 {
                let _ = self.tree.set_node_context(node, Some(say()));
            }
            return Laid { node, kids, form, mark };
        };
        // What stood in the old box and was not taken over by anybody goes. Left behind, it would
        // still take room there without ever being drawn.
        for gone in std::mem::take(&mut laid.kids) {
            self.forget(gone);
        }
        if laid.form != form {
            let _ = self.tree.set_style(laid.node, form.style());
            laid.form = form;
            self.changed = true;
        }
        if laid.mark != mark {
            let _ = self.tree.set_node_context(laid.node, if mark == 0 { None } else { Some(say()) });
            laid.mark = mark;
            self.changed = true;
        }
        if !same {
            let nodes: Vec<NodeId> = kids.iter().map(|k| k.node).collect();
            let _ = self.tree.set_children(laid.node, &nodes);
            self.changed = true;
        }
        laid.kids = kids;
        laid
    }

    /// Gives a box and everything in it back.
    pub(crate) fn forget(&mut self, laid: Laid) {
        for kid in laid.kids {
            self.forget(kid);
        }
        let _ = self.tree.remove(laid.node);
        self.changed = true;
    }

    /// Has anything been changed since this was last asked?
    pub(crate) fn changed(&mut self) -> bool { std::mem::take(&mut self.changed) }

    /// Finds the place of everything under a root that has so much room.
    pub(crate) fn compute(&mut self, root: &Laid, room: [Option<f32>; 2], letters: &mut Letters) {
        let space = |v: Option<f32>| v.map_or(AvailableSpace::MaxContent, AvailableSpace::Definite);
        let space = Size { width: space(room[0]), height: space(room[1]) };
        let _ = self.tree.compute_layout_with_measure(root.node, space, |inputs, _, say, style| {
            taffy::compute_leaf_layout(inputs, style, |_, _| 0.0, |known, space| measure(say, known, space, &mut *letters))
        });
    }

    /// Its place in the box that holds it.
    pub(crate) fn at(&self, laid: &Laid) -> Rect {
        self.tree.layout(laid.node).map_or(rect(0.0, 0.0, 0.0, 0.0), |l| rect(l.location.x, l.location.y, l.size.width, l.size.height))
    }
}

/// How large something is that has no boxes in it. Always whole points, so that rounding
/// never takes away the hair's breadth that a last word needs.
fn measure(say: Option<&mut Say>, known: Size<Option<f32>>, space: Size<AvailableSpace>, letters: &mut Letters) -> Size<f32> {
    let (wide, high) = match say {
        None | Some(Say::Nothing) => (0.0, 0.0),
        Some(Say::Room { wide, high, spreads }) => {
            let wide = match space.width {
                AvailableSpace::Definite(room) if *spreads => room,
                _ => *wide,
            };
            (wide, *high)
        }
        Some(Say::Text { text, look, one_line }) => {
            let free = letters.set(text, *look, Fit::Free);
            let (wide, high, least) = { let s = letters.of(free); (s.wide.ceil(), s.high.ceil(), s.least.ceil()) };
            let room = known.width.unwrap_or(match space.width {
                AvailableSpace::Definite(room) => room.max(least),
                AvailableSpace::MinContent => least,
                AvailableSpace::MaxContent => wide,
            });
            if *one_line || room >= wide {
                (wide, high)
            } else {
                let key = letters.set(text, *look, Fit::Wrap(room));
                let s = letters.of(key);
                (s.wide.ceil().max(least), s.high.ceil())
            }
        }
        Some(Say::Pictured { text, icon, gap, stacks, rail }) => {
            let free = letters.set(text, TextLook::Body, Fit::Free);
            let (wide, high) = { let s = letters.of(free); (s.wide.ceil(), s.high.ceil()) };
            let beside = *icon + *gap + wide;
            let room = known.width.or(space.width.into_option()).unwrap_or(f32::INFINITY);
            if *stacks && room + 0.5 < beside.max(*rail) {
                let small = letters.set(text, TextLook::Small, Fit::Free);
                let s = letters.of(small);
                (s.wide.ceil().max(*icon).min(room), (*icon + s.high).ceil() + 2.0)
            } else {
                (beside, high.max(*icon))
            }
        }
    };
    Size { width: known.width.unwrap_or(wide), height: known.height.unwrap_or(high) }
}
