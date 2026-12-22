//! Notes. One key opens a line to write in while the game runs. The note is kept with its
//! date, its place and, if ticked, a picture, and the list of notes leads back to each.

use super::Ctx;
use crate::act::Act;
use crate::parts::*;
use base::*;
use ui::{El, LinkKind};

/// The line to write in, over the foot of the window.
pub(crate) fn line(c: &Ctx) -> El<Act> {
    let text = c.run.writing.clone().unwrap_or_default();
    let keep = if text.trim().is_empty() { off(c.w("note.keep"), tip("note.keep")) } else { button(c.w("note.keep"), Act::KeepNote) };
    let with = c.run.note_picture;
    column(6.0, vec![
        El::Input { id: id("note"), text, hint: c.w("note.hint"), act: |t| Act::Typed("note".to_string(), t) },
        row(6.0, vec![
            toggle(c.w("note.picture"), with, Act::Put("note.picture".to_string(), if with { "no" } else { "yes" }.to_string()), Some(tip("note.picture"))),
            faint(c.arg(Arg::Day(c.run.day()))),
            spring(),
            button(c.w("note.leave"), Act::WriteNote),
            keep,
        ]),
    ])
}

pub(crate) fn page(c: &Ctx) -> El<Act> {
    let notes = &c.run.game.notes;
    let mut out = vec![row(8.0, vec![fill(heading(c.w("page.notes"))), tipped(c.w("note.write"), Act::WriteNote, tip("note.write"))])];
    if notes.is_empty() { out.push(small(c.w("note.none"))); }
    // By the time they tell of, the latest first.
    let mut list: Vec<(usize, &game::Note)> = notes.iter().enumerate().collect();
    list.sort_by_key(|(n, note)| (std::cmp::Reverse(note.day), std::cmp::Reverse(*n)));
    out.extend(list.into_iter().map(|(n, note)| {
        column(1.0, vec![
            row(8.0, vec![
                El::Link { text: c.arg(Arg::Day(note.day)), kind: LinkKind::Place, act: Act::GoToNote(n), tip: Some(tip("note.go")) },
                faint(c.arg(Arg::Spot(note.at))),
                spring(),
                if note.picture.is_some() { El::Icon { icon: c.icon("picture"), size: 14.0, tip: Some(tip("note.has_picture").says(Said::new("a.name").with(Arg::Name(note.picture.as_ref().map_or_else(String::new, |p| p.display().to_string()))))), act: None } } else { El::Nothing },
            ]),
            body(note.text.clone()),
        ])
    }));
    column(9.0, out)
}
