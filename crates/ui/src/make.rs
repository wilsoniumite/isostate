//! From a page as it is written to boxes that can be laid out: which [`El`] takes how much
//! room, and how it shares what there is with its neighbours.

use crate::form::{Across, Form, Laid, Layouts, Say, Way};
use crate::look::Look;
use crate::marks::{mark, mix};
use crate::{El, ElId, LinkKind, TextLook};
use std::collections::BTreeMap;

/// How many choices stand open beside one another. More than these hang in a list.
pub(crate) const CHOICES_OPEN: usize = 6;
/// The room at the side of what scrolls, always kept, so that nothing moves aside when the
/// list grows too long.
pub(crate) const SCROLL_SIDE: f32 = 11.0;
/// How far the head and the inside of a fold stand in.
pub(crate) const FOLD_IN: f32 = 16.0;
/// The height of a table's heads.
pub(crate) const HEADS: f32 = 22.0;
/// The room before the first cell of a row, where the mark stands that a row has moved.
pub(crate) const ROW_SIDE: f32 = 12.0;
/// Round the text of a button, and beside it if it has a picture.
pub(crate) const BUTTON_PAD: [f32; 4] = [11.0, 5.0, 11.0, 5.0];
pub(crate) const BUTTON_ICON: f32 = 16.0;
pub(crate) const BUTTON_GAP: f32 = 6.0;
/// In a column narrower than this the picture of a button stands over its name, in all of
/// them alike: a short name that would fit beside its picture must not look like another kind
/// of button.
pub(crate) const RAIL: f32 = 110.0;
/// How far the words of a line that can be switched on stand in, for the mark before them,
/// and how high such a line is.
pub(crate) const CHECK_MARK: f32 = 21.0;
pub(crate) const CHECK_HIGH: f32 = 22.0;

/// The name a page gave to something, made safe from meeting a mark made by its place.
pub(crate) const fn named(id: ElId) -> u64 { mix(0x1d_0f, id) }

/// What [`El::Fill`] and [`El::Sized`] say about the thing inside them.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Mods { pub fills: bool, pub wide: Option<f32>, pub high: Option<f32> }

/// Takes the wrappings off.
pub(crate) fn peel<Act>(mut el: &El<Act>) -> (&El<Act>, Mods) {
    let mut mods = Mods::default();
    loop {
        match el {
            El::Fill(kid) => {
                mods.fills = true;
                el = &**kid;
            }
            El::Sized { wide, high, kid } => {
                mods.wide = mods.wide.or(*wide);
                mods.high = mods.high.or(*high);
                el = &**kid;
            }
            _ => return (el, mods),
        }
    }
}

/// Something that is not there at all. A `Fill` round nothing is there: it pushes others
/// apart.
pub(crate) fn is_absent<Act>(el: &El<Act>) -> bool { matches!(el, El::Nothing) }

/// Things that have a body, beside which others stand at the top and not in the middle. A
/// column of one line, or of nothing but tracks and bars, is no taller than a word beside it.
fn is_tall<Act>(el: &El<Act>) -> bool {
    match peel(el).0 {
        El::Panel { .. } | El::Scroll { .. } | El::Table(_) | El::Tree(_) | El::Fold { .. } => true,
        El::Shade { kid, .. } | El::Change { kid, .. } => is_tall(kid),
        El::Row { kids, .. } => kids.iter().any(is_tall),
        El::Column { kids, .. } => {
            let there = kids.iter().filter(|k| !is_absent(k)).count();
            kids.iter().any(is_tall) || (there > 1 && !kids.iter().all(is_flat))
        }
        _ => false,
    }
}
fn is_flat<Act>(el: &El<Act>) -> bool {
    matches!(peel(el).0, El::Slider { .. } | El::Bar { .. } | El::Pair { .. } | El::Rule | El::Space(_) | El::Nothing)
}

/// What a box has to know of the boxes inside it.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Needs {
    /// Something in it scrolls, so it may be lower than what is in it.
    gives: bool,
    /// Something in it takes all the height there is, so it has to be given all there is.
    reaches: bool,
}
impl Needs {
    const NONE: Needs = Needs { gives: false, reaches: false };
    fn and(self, o: Needs) -> Needs { Needs { gives: self.gives || o.gives, reaches: self.reaches || o.reaches } }
}

pub(crate) struct Maker<'a> {
    layouts: &'a mut Layouts,
    folds: &'a BTreeMap<u64, bool>,
    z: f32,
    /// What is made next lies in something that scrolls, and is as high as it likes.
    loose: bool,
    /// It lies in a cell of a table, whose rows are all equally high: each text keeps to one line and is cut where that is too long.
    in_cell: bool,
}

impl<'a> Maker<'a> {
    pub(crate) fn new(layouts: &'a mut Layouts, folds: &'a BTreeMap<u64, bool>, z: f32, in_cell: bool) -> Maker<'a> { Maker { layouts, folds, z, loose: false, in_cell } }

    /// Lays things beside the boxes that stood there before. Says as well what they need, and
    /// whether the boxes are the same ones as before.
    pub(crate) fn kids<Act>(&mut self, els: &[El<Act>], old: Vec<Laid>, way: Way) -> (Vec<Laid>, Needs, bool) {
        let had = old.len();
        let mut old = old.into_iter();
        let mut laid = Vec::with_capacity(els.len());
        let mut needs = Needs::NONE;
        for el in els.iter().filter(|e| !is_absent(e)) {
            let (one, its) = self.make(el, old.next(), way);
            laid.push(one);
            needs = needs.and(its);
        }
        for gone in old {
            self.layouts.forget(gone);
        }
        let same = laid.len() == had;
        (laid, needs, same)
    }

    fn make<Act>(&mut self, el: &El<Act>, old: Option<Laid>, above: Way) -> (Laid, Needs) {
        let z = self.z;
        let (core, mods) = peel(el);
        let mut old = old;
        let before = old.as_mut().map(|o| std::mem::take(&mut o.kids)).unwrap_or_default();
        let along = if above == Way::Along { mods.wide } else { mods.high };
        let loose = std::mem::take(&mut self.loose);
        // Words that fill a row still ask for the room they need, so that a tooltip opens wide
        // enough for them. Columns that fill one share it evenly.
        let is_words = matches!(core, El::Text { .. } | El::Term { .. } | El::Link { .. });
        let form = Form {
            wide: mods.wide.map(|w| w * z),
            high: mods.high.map(|h| h * z),
            grows: mods.fills,
            evenly: mods.fills && above == Way::Along && !is_words,
            keeps: loose || along.is_some(),
            narrows: above == Way::Along && (mods.fills || self.in_cell && is_words),
            ..Form::default()
        };
        // What this box is to whoever holds it, and how it is laid out for that.
        let fit = |form: Form, needs: Needs| -> (Form, Needs) {
            let form = Form {
                gives: needs.gives && !loose,
                grows: form.grows || (needs.reaches && above == Way::Down),
                full: loose && needs.reaches,
                ..form
            };
            (form, Needs { gives: needs.gives, reaches: needs.reaches || (mods.fills && above == Way::Down) })
        };
        // Beside others, a bar or a graph takes the room that is left.
        let grows = mods.fills || (above == Way::Along && mods.wide.is_none());
        let start = if above == Way::Down { Some(Across::Start) } else { None };

        match core {
            El::Column { gap, kids } => {
                let (kids, needs, same) = self.kids(kids, before, Way::Down);
                let (form, needs) = fit(Form { way: Way::Down, gap: gap * z, ..form }, needs);
                (self.layouts.settle(old, form, 0, || Say::Nothing, kids, same), needs)
            }
            El::Row { gap, kids: els } => {
                let tall = els.iter().any(is_tall);
                // What only pushes the others apart does not keep them on one line where there is no room for them.
                let fills = els.iter().map(peel).any(|(core, mods)| mods.fills && !is_absent(core));
                let (kids, needs, same) = self.kids(els, before, Way::Along);
                let form = Form {
                    way: Way::Along,
                    gap: gap * z,
                    across: if tall { Across::Stretch } else { Across::Middle },
                    turns: !tall && !fills && !self.in_cell,
                    ..form
                };
                let (form, needs) = fit(form, needs);
                (self.layouts.settle(old, form, 0, || Say::Nothing, kids, same), needs)
            }
            El::Panel { pad, kid } => {
                let (kids, needs, same) = self.kids(std::slice::from_ref(&**kid), before, Way::Down);
                let (form, needs) = fit(Form { pad: [pad * z; 4], ..form }, needs);
                (self.layouts.settle(old, form, 0, || Say::Nothing, kids, same), needs)
            }
            El::Change { kid, .. } => {
                let (kids, needs, same) = self.kids(std::slice::from_ref(&**kid), before, Way::Down);
                let (form, needs) = fit(form, needs);
                (self.layouts.settle(old, form, 0, || Say::Nothing, kids, same), needs)
            }
            El::Shade { pad: [side, above], kid, .. } => {
                let (kids, needs, same) = self.kids(std::slice::from_ref(&**kid), before, Way::Down);
                let (form, needs) = fit(Form { pad: [side * z, above * z, side * z, above * z], ..form }, needs);
                (self.layouts.settle(old, form, 0, || Say::Nothing, kids, same), needs)
            }
            El::Scroll { kid, .. } => {
                self.loose = true;
                let (kids, inside, same) = self.kids(std::slice::from_ref(&**kid), before, Way::Down);
                self.loose = false;
                // Something that takes all the height, such as what pushes the foot of the rail down,
                // does so inside a scroll as well, as long as there is height to take.
                let (form, needs) = fit(Form { pad: [0.0, 0.0, SCROLL_SIDE * z, 0.0], scrolls: true, narrows: true, ..form }, Needs { gives: true, reaches: inside.reaches });
                (self.layouts.settle(old, form, 0, || Say::Nothing, kids, same), needs)
            }
            El::Fold { id, head, open_at_first, kid } => {
                let open = self.folds.get(&named(*id)).copied().unwrap_or(*open_at_first);
                let mut before = before.into_iter();
                let mut old_head = before.next();
                let had_head = old_head.is_some();
                let in_head = old_head.as_mut().map(|o| std::mem::take(&mut o.kids)).unwrap_or_default();
                let (in_head, _, same) = self.kids(std::slice::from_ref(&**head), in_head, Way::Along);
                let head_form = Form { way: Way::Along, pad: [FOLD_IN * z, 2.0 * z, 0.0, 2.0 * z], across: Across::Middle, ..Form::default() };
                let mut kids = vec![self.layouts.settle(old_head, head_form, 0, || Say::Nothing, in_head, same)];
                let rest: Vec<Laid> = before.collect();
                let had = rest.len();
                let mut needs = Needs::NONE;
                if open {
                    let (inside, its, _) = self.kids(std::slice::from_ref(&**kid), rest, Way::Down);
                    needs = its;
                    kids.extend(inside);
                } else {
                    for gone in rest {
                        self.layouts.forget(gone);
                    }
                }
                let same = had_head && kids.len() == had + 1;
                let (form, needs) = fit(Form { gap: 4.0 * z, ..form }, needs);
                (self.layouts.settle(old, form, 0, || Say::Nothing, kids, same), needs)
            }
            El::Choices { choices, hang: false, .. } if choices.len() <= CHOICES_OPEN => {
                let had = before.len();
                let mut before = before.into_iter();
                let pad = [10.0 * z, 4.0 * z, 10.0 * z, 4.0 * z];
                let kids: Vec<Laid> = choices
                    .iter()
                    .map(|(text, ..)| self.text(before.next(), Form { pad, keeps: true, ..Form::default() }, text, TextLook::Body, true))
                    .collect();
                for gone in before {
                    self.layouts.forget(gone);
                }
                let same = kids.len() == had;
                let form = Form { way: Way::Along, gap: 5.0 * z, across: Across::Middle, turns: true, ..form };
                (self.layouts.settle(old, form, 0, || Say::Nothing, kids, same), Needs::NONE)
            }

            // Everything below has no boxes in it.
            _ => {
                for gone in before {
                    self.layouts.forget(gone);
                }
                let one = self.leaf(core, old, form, grows, start, above);
                let gives = matches!(core, El::Table(_) | El::Tree(_));
                (one, Needs { gives, reaches: mods.fills && above == Way::Down })
            }
        }
    }

    fn leaf<Act>(&mut self, core: &El<Act>, old: Option<Laid>, form: Form, grows: bool, start: Option<Across>, above: Way) -> Laid {
        let z = self.z;
        match core {
            El::Text { text, look } => self.text(old, form, text, *look, *look == TextLook::Number),
            El::Term { text, look, .. } => self.text(old, Form { own: start, ..form }, text, *look, *look == TextLook::Number),
            El::Link { text, kind, .. } => {
                let pad = if *kind == LinkKind::Web { [0.0, 0.0, 11.0 * z, 0.0] } else { [0.0; 4] };
                self.text(old, Form { own: start, pad, ..form }, text, TextLook::Body, false)
            }
            El::Button { text, icon, .. } => {
                let pad = BUTTON_PAD.map(|p| p * z);
                match icon {
                    None => self.text(old, Form { own: start, pad, ..form }, text, TextLook::Body, true),
                    Some(_) if text.is_empty() => {
                        let form = Form { own: start, pad: [6.0 * z, pad[1], 6.0 * z, pad[3]], keeps: true, ..form };
                        self.room(old, form, BUTTON_ICON * z, BUTTON_ICON * z, false)
                    }
                    // One below another they are all as wide as their column, like the rail; and where
                    // that is too narrow for picture and text beside each other, the text goes below.
                    Some(_) => {
                        let stacks = above == Way::Down;
                        let (icon, gap) = (BUTTON_ICON * z, BUTTON_GAP * z);
                        let m = mix(mark(77, text), (z * 64.0) as u64 * 2 + stacks as u64) | 1;
                        self.layouts.settle(old, Form { pad, narrows: stacks, ..form }, m, || Say::Pictured { text: text.to_string(), icon, gap, stacks, rail: RAIL * z }, Vec::new(), true)
                    }
                }
            }
            El::Check { text, .. } => self.text(old, Form { pad: [CHECK_MARK * z, (CHECK_HIGH - 19.0) / 2.0 * z, 4.0 * z, (CHECK_HIGH - 19.0) / 2.0 * z], narrows: true, ..form }, text, TextLook::Body, true),
            El::Icon { size, .. } => self.room(old, Form { own: start, keeps: true, ..form }, size * z, size * z, false),
            El::Picture { wide, high, .. } => self.room(old, Form { own: start, keeps: true, ..form }, wide * z, high * z, false),
            El::Bar { high, .. } => self.room(old, Form { grows, narrows: true, ..form }, 120.0 * z, high * z, true),
            El::Pair { .. } => self.room(old, Form { grows, narrows: true, ..form }, 90.0 * z, 13.0 * z, true),
            El::Graph { high, .. } | El::Flows { high, .. } => self.room(old, Form { grows, narrows: true, gives: form.grows, ..form }, 200.0 * z, high * z, true),
            El::Tree(_) => self.room(old, Form { grows, narrows: true, gives: true, ..form }, 480.0 * z, 460.0 * z, true),
            El::Table(t) => {
                let wide: f32 = t.heads.iter().map(|h| h.wide.max(60.0)).sum::<f32>() + ROW_SIDE;
                let high = HEADS + t.rows.len() as f32 * t.row_high;
                self.room(old, Form { grows, narrows: true, gives: true, ..form }, wide * z, high * z, true)
            }
            El::Slider { .. } => self.room(old, Form { grows, narrows: true, ..form }, 160.0 * z, 26.0 * z, true),
            El::Input { .. } => self.room(old, Form { grows, narrows: true, ..form }, 180.0 * z, 28.0 * z, true),
            El::Choices { choices, .. } => {
                // As wide as the longest of them, so that the box keeps its size whatever is chosen.
                let longest = choices.iter().map(|c| c.0.as_str()).max_by_key(|t| t.chars().count()).unwrap_or("");
                self.text(old, Form { own: start, pad: [10.0 * z, 4.0 * z, 24.0 * z, 4.0 * z], ..form }, longest, TextLook::Body, true)
            }
            El::Space(s) => self.room(old, Form { keeps: true, ..form }, s * z, s * z, false),
            El::Rule if above == Way::Along => self.room(old, Form { own: Some(Across::Stretch), keeps: true, ..form }, 1.0, 0.0, false),
            El::Rule => self.room(old, Form { own: Some(Across::Stretch), keeps: true, ..form }, 0.0, 1.0, true),
            _ => self.layouts.settle(old, form, 0, || Say::Nothing, Vec::new(), true),
        }
    }

    fn text(&mut self, old: Option<Laid>, form: Form, text: &str, look: TextLook, one_line: bool) -> Laid {
        // The size of the letters is in the mark, so that a new size is measured anew.
        let one_line = one_line || self.in_cell;
        let m = mix(mark(look.index() as u64 + 1, text), (self.z * 64.0) as u64 * 2 + one_line as u64) | 1;
        self.layouts.settle(old, form, m, || Say::Text { text: text.to_string(), look, one_line }, Vec::new(), true)
    }

    fn room(&mut self, old: Option<Laid>, form: Form, wide: f32, high: f32, spreads: bool) -> Laid {
        let m = mix(mix(wide.to_bits() as u64, high.to_bits() as u64), spreads as u64) | 1;
        self.layouts.settle(old, form, m, || Say::Room { wide, high, spreads }, Vec::new(), true)
    }
}

/// How wide each column of a table is, in points of the window. Those that ask for nothing
/// share what is left, or else the widest takes it, which is mostly the one with the names;
/// and when there is too little that one gives way before the others do.
pub(crate) fn columns(asked: &[f32], z: f32, wide: f32) -> Vec<f32> {
    let mut out: Vec<f32> = asked.iter().map(|w| w.max(0.0) * z).collect();
    let open = asked.iter().filter(|w| **w <= 0.0).count();
    let left = wide - out.iter().sum::<f32>();
    let widest = (0..out.len()).max_by(|a, b| out[*a].total_cmp(&out[*b]));
    if left >= 0.0 && open > 0 {
        for (o, a) in out.iter_mut().zip(asked) {
            if *a <= 0.0 {
                *o = left / open as f32;
            }
        }
    } else if left >= 0.0 {
        if let Some(w) = widest {
            out[w] += left;
        }
    } else {
        if let Some(w) = widest {
            out[w] = (out[w] + left).max(out[w].min(80.0 * z));
        }
        let sum: f32 = out.iter().sum();
        if sum > wide && sum > 0.0 {
            out.iter_mut().for_each(|o| *o *= wide / sum);
        }
    }
    out
}

/// The ink of a link's text.
pub(crate) fn link_ink(kind: LinkKind) -> draw::Rgba {
    match kind {
        LinkKind::Term => Look::term(),
        LinkKind::Place => Look::place(),
        LinkKind::Web => Look::web(),
    }
}
