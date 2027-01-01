//! Long lists. Three hundred goods have three hundred rows, of which some thirty can be
//! seen; only those are made.
//!
//! A row keeps its place. The order in which a table was opened, or last sorted, stands
//! until somebody clicks a head. Until then the numbers in the rows change and the rows do
//! not, and a small mark says which would by now stand higher or lower.

use crate::form::{Across, Form};
use crate::hand::Does;
use crate::inside::Show;
use crate::look::{Look, grown, rect};
use crate::make::{HEADS, ROW_SIDE, SCROLL_SIDE, columns, named, peel};
use crate::marks::mix;
use crate::pen::{Point, Side};
use crate::{El, Table, TableRow, TextLook};
use base::Key;
use draw::Rect;
use std::collections::BTreeMap;

impl<Act: Clone> Show<'_, Act> {
    pub(crate) fn table(&mut self, t: &Table<Act>, at: Rect) {
        let z = self.z;
        let id = named(t.id);
        let order = self.order_of(t, id);
        let line = (t.row_high * z).max(1.0);
        let heads = HEADS * z;
        let content = line * order.len() as f32;
        let room = (at.h - heads).max(0.0);

        // The heads stay in sight while the rows run under them, also when it is the page round
        // the table that is scrolled.
        let seen = self.pen.seen();
        let head_y = seen.y.clamp(at.y, (at.y + at.h - heads - line).max(at.y));
        let body = rect(at.x, head_y + heads, at.w, (at.y + at.h - head_y - heads).max(0.0));
        let scrolls = content > room + 1.0;
        let off = if scrolls {
            let (off, moving) = self.memory.roll(id, content, room, self.seconds);
            self.again |= moving;
            off
        } else {
            0.0
        };
        let room_for = (at.w - (ROW_SIDE + SCROLL_SIDE) * z).max(1.0);
        let mut gone = vec![false; t.heads.len()];
        while t.heads.iter().zip(&gone).filter(|(_, g)| !**g).map(|(h, _)| h.wide * z).sum::<f32>() > room_for * 1.02 {
            let Some((n, _)) = t.heads.iter().enumerate().filter(|(n, h)| !gone[*n] && h.spare > 0).max_by_key(|(n, h)| (h.spare, *n)) else { break };
            gone[n] = true;
        }
        let asked: Vec<f32> = t.heads.iter().zip(&gone).filter(|(_, g)| !**g).map(|(h, _)| h.wide).collect();
        let mut some = columns(&asked, z, room_for).into_iter();
        // A column that is gone has no width, and nothing in it is drawn.
        let wide: Vec<f32> = gone.iter().map(|g| if *g { 0.0 } else { some.next().unwrap_or(0.0) }).collect();

        self.pen.clip(body);
        if scrolls {
            self.zone(id, body, Does::Scroll { id }, None);
        }
        let seen = self.pen.seen();
        let top = at.y + heads - off;
        let first = ((seen.y - top) / line).floor().max(0.0) as usize;
        let last = (((seen.y + seen.h - top) / line).ceil().max(0.0) as usize).min(order.len());
        for n in first..last {
            let (row, moved) = order[n];
            let on = rect(at.x, top + n as f32 * line, at.w - SCROLL_SIDE * z, line);
            // Every other row on darker paper, so that the eye finds the number that belongs to a name.
            if n % 2 == 1 { self.pen.fill(on, Look::stripe(), 0.0); }
            self.row(t, &t.rows[row], moved, &wide, on, id);
        }
        self.pen.unclip();
        if scrolls {
            self.scroll_bar(id, body, content, off);
        }
        self.heads(t, &wide, rect(at.x, head_y, at.w, heads), id);
    }

    fn heads(&mut self, t: &Table<Act>, wide: &[f32], at: Rect, table: u64) {
        let z = self.z;
        let mut x = at.x + ROW_SIDE * z;
        for (n, (head, w)) in t.heads.iter().zip(wide).enumerate() {
            if *w <= 0.0 {
                continue;
            }
            let cell = rect(x, at.y, (w - 8.0 * z).max(1.0), at.h - 2.0 * z);
            x += w;
            let id = mix(table, 0x4ead_0000 + n as u64);
            let hot = head.sort.is_some() && self.is_hot(id);
            if let Some(act) = &head.sort {
                self.press(id, act);
            }
            let ink = if hot { Look::navy() } else { Look::faint() };
            let on = self.pen.label(&head.text, TextLook::Small, ink, cell, if head.right { Side::Right } else { Side::Left });
            if hot {
                self.pen.across(on.x, on.y + on.h, on.w, z.max(self.pen.hair()), ink);
            }
            self.reached(id, on);
            let does = if head.sort.is_some() { Does::Sort { table } } else { Does::Tells };
            self.zone(id, cell, does, head.tip.as_ref());
        }
        self.pen.across(at.x + ROW_SIDE * z, at.y + at.h - 2.0 * z, at.w - (ROW_SIDE + SCROLL_SIDE) * z, self.pen.hair(), Look::edge());
    }

    fn row(&mut self, t: &Table<Act>, row: &TableRow<Act>, moved: i8, wide: &[f32], at: Rect, table: u64) {
        let z = self.z;
        let id = mix(table, row.key.0);
        if row.chosen {
            self.pen.fill(at, Look::tan_warm(), 4.0 * z);
        } else if row.act.is_some() && self.pointed_at(at) {
            self.pen.fill(at, Look::tan(), 4.0 * z);
        }
        if let Some(act) = &row.act {
            self.press(id, act);
            self.zone(id, at, Does::Press, None);
            self.reached(id, grown(at, -2.0 * z));
        }
        let middle = [at.x + ROW_SIDE * z * 0.45, at.y + at.h / 2.0];
        match moved {
            0 => {}
            m if m > 0 => self.pen.wedge(middle, 5.0 * z, Point::Up, Look::rises()),
            _ => self.pen.wedge(middle, 5.0 * z, Point::Down, Look::falls()),
        }
        // A good that nobody makes any more turns grey and keeps its row.
        let pale = std::mem::replace(&mut self.pen.pale, if row.grey { 0.45 } else { 1.0 });
        let mut x = at.x + ROW_SIDE * z;
        for (n, (cell, w)) in row.cells.iter().zip(wide).enumerate() {
            if *w <= 0.0 {
                continue;
            }
            let on = rect(x, at.y, (w - 8.0 * z).max(1.0), at.h);
            x += w;
            let right = t.heads.get(n).is_some_and(|h| h.right);
            self.cell(cell, on, if right { Side::Right } else { Side::Left }, mix(id, n as u64 + 1));
        }
        self.pen.pale = pale;
    }

    /// What stands in one cell. One word, number or bar is put straight in its place. Only
    /// what is put together from several things has to be laid out.
    fn cell(&mut self, el: &El<Act>, at: Rect, side: Side, id: u64) {
        let z = self.z;
        let (core, mods) = peel(el);
        let wide = mods.wide.map_or(at.w, |w| (w * z).min(at.w));
        let x = if side == Side::Right { at.x + at.w - wide } else { at.x };
        let middle = |high: f32| rect(x, at.y + (at.h - high.min(at.h)) / 2.0, wide, high.min(at.h));
        match core {
            El::Nothing | El::Space(_) => {}
            El::Change { act, tip, kid } => {
                self.cell(kid, at, side, mix(id, 1));
                self.changeable(act.as_ref(), tip, rect(at.x - z, at.y + 4.0 * z, at.w + 2.0 * z, (at.h - 8.0 * z).max(1.0)), id);
            }
            El::Text { .. } | El::Term { .. } | El::Link { .. } => self.words_in(core, at, id, Some(side)),
            El::Bar { parts, high } => self.bar(parts, middle(high * z), id),
            El::Pair { a, b, hatched } => self.pair(*a, *b, *hatched, middle(13.0 * z)),
            El::Graph { graph, pick, .. } => self.graph(graph, rect(x, at.y + z, wide, (at.h - 2.0 * z).max(1.0)), id, *pick),
            El::Icon { icon, size, tip, act } => {
                let s = (size * z).min(at.h);
                let x = if side == Side::Right { at.x + at.w - s } else { at.x };
                self.icon_el(*icon, tip.as_ref(), act.as_ref(), rect(x, at.y + (at.h - s) / 2.0, s, s), id);
            }
            _ => {
                let old = self.memory.cells.remove(&id).map(|c| c.0);
                // On the left it may take the whole width, so that a bar in it lines up with those
                // above and below. On the right it is as wide as it is, and pushed over.
                let across = if side == Side::Right { Across::Start } else { Across::Stretch };
                self.in_cell = true;
                let (laid, size) = self.alone(el, old, Form { across, wide: Some(at.w), ..Form::default() });
                let x = if side == Side::Right { at.x + (at.w - size[0]).max(0.0) } else { at.x };
                let y = at.y + ((at.h - size[1]) / 2.0).max(0.0);
                self.kids(std::slice::from_ref(el), &laid, [x, y], id);
                self.in_cell = false;
                self.memory.cells.insert(id, (laid, self.picture));
            }
        }
    }

    /// Which row stands where, and whether it would by now stand higher (above nought) or
    /// lower.
    fn order_of(&mut self, t: &Table<Act>, id: u64) -> Vec<(usize, i8)> {
        let picture = self.picture;
        let kept = self.memory.tables.entry(id).or_default();
        // A table that was not there in the last picture has been opened anew.
        let opened = kept.order.is_empty() || kept.seen + 1 < picture;
        if opened || kept.anew_at.is_some_and(|p| picture >= p) {
            kept.order.clear();
            kept.order.extend(t.rows.iter().map(|r| r.key));
            kept.anew_at = None;
        }
        kept.seen = picture;

        // Mostly the rows come as they stand.
        let same = kept.order.len() == t.rows.len() && kept.order.iter().zip(&t.rows).all(|(k, r)| *k == r.key);
        if same {
            return t.rows.iter().enumerate().map(|(n, r)| (n, r.moved)).collect();
        }
        let given: BTreeMap<Key, usize> = t.rows.iter().enumerate().map(|(n, r)| (r.key, n)).collect();
        let mut taken = vec![false; t.rows.len()];
        let mut order = Vec::with_capacity(t.rows.len());
        // Who is missing today keeps its place, in case it comes back.
        for key in &kept.order {
            if let Some(&n) = given.get(key) {
                if !std::mem::replace(&mut taken[n], true) {
                    order.push((n, 0i8));
                }
            }
        }
        let old = order.len();
        // Who is new stands at the end, where it pushes nobody aside.
        for (n, row) in t.rows.iter().enumerate() {
            if !taken[n] {
                order.push((n, 0));
                kept.order.push(row.key);
            }
        }
        // If the page marks the rows itself, its marks stand. Otherwise the order in which it
        // hands them over is the order they would have today. One good that climbs from the
        // tenth place to the first moves nine others down by one, and that is not worth a mark
        // on each of them.
        let marked = t.rows.iter().any(|r| r.moved != 0);
        let worth = 2 + old / 40;
        for (now, (n, moved)) in order.iter_mut().enumerate() {
            *moved = if marked {
                t.rows[*n].moved
            } else if now < old && now >= *n + worth {
                1
            } else if now < old && *n >= now + worth {
                -1
            } else {
                0
            };
        }
        order
    }
}

#[cfg(test)]
mod tests {
    use crate::{El, Head, Place, Table, TableRow, TextLook, Ui, Words};
    use base::key_of;
    use draw::Rect;

    fn one(text: &str) -> El<u8> { El::Text { text: text.to_string(), look: TextLook::Body } }
    fn drawn(el: El<u8>, wide: f32) -> Ui {
        let mut ui = Ui::new(Words::default());
        ui.note(true);
        ui.show(vec![Place { at: Rect { x: 0.0, y: 0.0, w: wide, h: 200.0 }, el, shown: 1.0, named: None }], 0.02, &mut |_| El::Nothing);
        ui
    }

    /// A name that is too long for its cell is cut, and does not run into the row below.
    #[test]
    fn a_cell_keeps_to_its_row() {
        let heads = vec![Head { text: "Good".to_string(), wide: 110.0, right: false, sort: None, tip: None, spare: 0 }];
        let pictured = || El::Row { gap: 5.0, kids: vec![El::Space(17.0), El::Fill(Box::new(one("Salted and smoked fish")))] };
        let over = || El::Column { gap: 0.0, kids: vec![one("Cement works, Acaciakopje"), one("Cement")] };
        let rows = [pictured(), over(), pictured()].into_iter().enumerate().map(|(n, cell)| TableRow { key: key_of(&n.to_string()), cells: vec![cell], act: None, grey: false, moved: 0, chosen: false }).collect();
        let ui = drawn(El::Table(Table { id: 1, heads, rows, row_high: 40.0 }), 133.0);
        let of: Vec<_> = ui.written().iter().skip(1).collect();
        assert!(of.iter().all(|w| w.at.h < 25.0), "{of:?}");
        assert!(of.iter().any(|w| w.text == "Cement"), "{of:?}");
    }

    /// What is pushed to the other side goes into a second line where there is no room for it.
    #[test]
    fn a_row_with_a_spring_turns() {
        let row = || El::Row { gap: 8.0, kids: vec![one("Outward from a town"), El::Fill(Box::new(El::Nothing)), one("The country in figures")] };
        let places = |wide: f32| { let ui = drawn(row(), wide); let w = ui.written(); [w[0].at, w[1].at] };
        let [a, b] = places(400.0);
        assert!(a.y == b.y && b.x + b.w > 398.0, "{a:?} {b:?}");
        let [a, b] = places(200.0);
        assert!(b.y > a.y && b.x + b.w <= 200.0, "{a:?} {b:?}");
    }
}
