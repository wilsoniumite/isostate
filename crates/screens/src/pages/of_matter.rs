//! Where the country's matter is. Nothing of it is ever made or lost: what was in the ground is in ploughs and roofs, then in
//! ruins and heaps, and at last in the soil, the rivers and the air, and any of it can be had again for the hours it takes.
//!
//! First every element that is watched, by the place in which it is now; then one of them by itself, with the largest heaps that hold
//! it; and the goods of which the most had been something else before.

use super::cards::thing_link;
use super::{Ctx, pictured};
use crate::act::{Act, Side};
use crate::inks;
use crate::parts::*;
use base::*;
use board::{MatterPage, Thing};
use facts::stuffs::{REST, WATCHED};
use ui::{El, TextLook};

/// The places above the ground, in the order of [`MatterPage::PLACES`]. What lies in the ground, the soil and the air is so much more
/// that a bar of all would show nothing else.
const ABOVE: [usize; 4] = [4, 5, 6, 7];

fn word_of(e: usize) -> String { format!("element.{}", WATCHED[e]) }

pub(super) fn page(c: &Ctx, one: Option<u8>) -> El<Act> {
    let m = &c.board().matter;
    let mut out = vec![heading(c.w("matter.page")), faint(c.w("matter.page.about"))];
    if m.on.is_none() || m.elements.len() < MatterPage::PLACES.len() {
        out.push(faint(c.w("matter.page.not_yet")));
        return column(8.0, out);
    }
    let at = |place: usize, e: usize| m.elements[place].get(e).copied().unwrap_or(0.0).max(0.0) as f64;
    // What each colour is.
    out.push(row(10.0, ABOVE.iter().enumerate().map(|(i, p)| row(4.0, vec![wide(10.0, El::Bar { parts: vec![(1.0, inks::part(i), None)], high: 10.0 }), term(c.w(PLACE_WORDS[*p]), TextLook::Small, tip(PLACE_WORDS[*p]))])).collect()));
    for e in 0..REST {
        let above: f64 = ABOVE.iter().map(|p| at(*p, e)).sum();
        let mut about = tip(word_of(e));
        for (p, word) in PLACE_WORDS.iter().enumerate() { about = about.part(*word, at(p, e), Unit::Tonnes); }
        let parts = ABOVE.iter().enumerate().map(|(i, p)| (at(*p, e), inks::part(i), Some(about.clone()))).collect();
        let on = one == Some(e as u8);
        out.push(row(8.0, vec![
            wide(96.0, El::Term { text: c.w(&word_of(e)), look: if on { TextLook::Heading } else { TextLook::Body }, tip: about, act: Some(Act::Show(Side::Matter(if on { None } else { Some(e as u8) }))) }),
            fill(if above > 0.0 { bar(parts, 12.0) } else { El::Nothing }),
            right(92.0, El::Text { text: c.num(above, Unit::Tonnes), look: TextLook::Number }),
        ]));
        if on { out.push(alone(c, e)); }
    }
    out.push(old_goods(c));
    scroll("matter", column(7.0, out))
}

const PLACE_WORDS: [&str; 8] = ["matter.in.ground", "matter.in.soil", "matter.in.air", "matter.in.water", "matter.in.goods", "matter.in.walls", "matter.in.heaps", "matter.in.coin"];

/// One element: how much of it is where, and the heaps that hold the most.
fn alone(c: &Ctx, e: usize) -> El<Act> {
    let m = &c.board().matter;
    let mut out: Vec<El<Act>> = (0..PLACE_WORDS.len())
        .filter(|p| m.elements[*p].get(e).is_some_and(|x| x.abs() >= 0.5))
        .map(|p| pair(term(c.w(PLACE_WORDS[p]), TextLook::Small, tip(PLACE_WORDS[p])), small(c.num(m.elements[p][e] as f64, Unit::Tonnes))))
        .collect();
    let (land, f) = (&c.sight.land, c.facts());
    let mut heaps: Vec<(f64, HeapId)> = land
        .heaps
        .iter()
        .map(|(id, h)| {
            let mut row = f.stuffs.row_of(h.whole.iter().copied());
            for (a, b) in row.iter_mut().zip(&h.stuffs) { *a += b; }
            (f.stuffs.bare(&row)[e], id)
        })
        .filter(|x| x.0 >= 0.1)
        .collect();
    heaps.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    if !heaps.is_empty() { out.push(term(c.w("matter.richest"), TextLook::Faint, tip("matter.richest"))); }
    out.extend(heaps.into_iter().take(5).map(|(t, id)| pair(thing_link(c, Thing::Heap(id)), small(c.num(t, Unit::Tonnes)))));
    panel(column(3.0, out))
}

/// Of these the most had been something else before.
fn old_goods(c: &Ctx) -> El<Act> {
    let (m, f) = (&c.board().matter, c.facts());
    let mut all: Vec<(f32, GoodId)> = f.goods.ids().filter(|g| f.goods[*g].left_of.is_none()).filter_map(|g| Some((*m.old.get(g.index())?, g))).filter(|x| x.0 >= 0.005).collect();
    if all.is_empty() { return El::Nothing; }
    all.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    let mut out = vec![term(c.w("matter.old_goods"), TextLook::Heading, tip("matter.old_goods"))];
    out.extend(all.into_iter().take(16).map(|(x, g)| {
        row(8.0, vec![wide(150.0, pictured::filled(c, Thing::Good(g), 18.0, thing_link(c, Thing::Good(g)))), fill(gauge(x as f64, inks::part(2), 8.0)), right(54.0, small(c.num(x as f64, Unit::Share)))])
    }));
    column(3.0, out)
}
