//! Each row's hours by the five classes of task, and the hand pass of the year's menu
//! (docs/designs/matter-labour.md, "Each row's hours by class"). The classes are the core's, in its order (`data/tasks.toml`): haul,
//! tend, clerk, judge and presence. Haul comes from `hauling::haul_hours`, tend, clerk and judge from
//! `tending`, presence from the row's kind (`kinds.rs`), and a class a kind does not read from its rows from
//! the kind's fallback split (`data/kinds.toml`). A `schedule` row gets its hand hours; a `keyed` row has its
//! written labour split by class without changing its total.
//!
//! Two ways of reaching a row's hand total:
//! - **read** (a schedule kind, unless its file says otherwise): the classes it reads are what they are, and
//!   each class it does not read takes its fallback share of the hours other than presence, so those hours
//!   are the read ones over one less the unread shares; presence is its share of the whole.
//! - **written** (every keyed kind, and the schedule kinds whose hours are already hand data stated by need:
//!   the land's year, animals kept, food, the household, the ways, tools and machinery): the row's written labour is the total.
//!   Presence takes its share; the classes read keep their hours (scaled down together if they come to more
//!   than is left); what remains goes to the unread classes by their fallback shares.
//!
//! Every hour is counted alike: matter's numeraire is the hour, and pay by class is not modelled.

use crate::era::EraCtx;
use crate::kinds::{self, Flag, ProcessKind};
use crate::menu::Menu;
use crate::tending::{self, KindHand};

/// The five classes, in the core's order.
pub const CLASSES: [&str; 5] = ["haul", "tend", "clerk", "judge", "presence"];

/// The classes closed to machines (the game's `closed`): only a person may do them.
pub const CLOSED: [&str; 1] = ["presence"];

/// A row's hours by class, in `CLASSES`' order.
pub type Split = [f64; 5];

/// A row's split with what it rests on.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RowSplit {
    /// its kind, an index into `kinds::all()`
    pub kind: Option<usize>,
    /// hours by class for one unit of the row's activity
    pub split: Split,
    /// of each class's hours, those resting on an estimated rate, a fallback share or presence set by hand
    pub est: Split,
    /// a drawn work whose fee could not be read (no price the decade before, nor a cost)
    pub no_price: bool,
}

/// Does a kind's row take its total from what is read (and not from its written hours)?
pub fn reads_total(k: &ProcessKind, h: &KindHand) -> bool {
    match h.total.as_deref() {
        Some("read") => true,
        Some(_) => false,
        None => k.flag == Flag::Schedule,
    }
}

/// The hours of a split that machines may be handed: the open classes, never a closed one.
pub fn open_hours(s: &Split) -> Vec<(&'static str, f64)> {
    CLASSES.iter().zip(s).filter(|(c, _)| !CLOSED.contains(c)).map(|(c, h)| (*c, *h)).collect()
}

/// Each row's hours by class with what they rest on, given every row's kind.
pub fn split_with(cx: &EraCtx, m: &Menu, of: &[Option<usize>]) -> Vec<RowSplit> {
    let haul = crate::hauling::haul_hours(m, cx.d, cx.pr);
    let read = tending::per_activity(cx, m, of);
    let ks = kinds::all();
    let hs = tending::kinds();
    let mut out = vec![RowSplit::default(); m.rows.len()];
    for (r, row) in m.rows.iter().enumerate() {
        let Some(k) = of.get(r).copied().flatten() else { continue };
        let (pk, kh) = (&ks[k], &hs[k]);
        let a = &read[r];
        // what is read, for one unit of activity, and the part of it resting on estimates
        let q = row.out_of(row.main);
        let h = if q > 0.0 && haul[r].is_finite() { haul[r] * q } else { 0.0 };
        let got = [h, a.tend, a.clerk, a.judge];
        let got_est = [0.0, a.tend_est, a.clerk, a.judge_est];
        let mut v = [0.0f64; 5];
        let mut e = [0.0f64; 5];
        let rd: [bool; 4] = [kh.reads("haul"), kh.reads("tend"), kh.reads("clerk"), kh.reads("judge")];
        let f: [f64; 4] = ["haul", "tend", "clerk", "judge"].map(|c| pk.fallback.get(c).copied().unwrap_or(0.0));
        let s = pk.presence.unwrap_or(0.0);
        let sum_read: f64 = (0..4).filter(|&i| rd[i]).map(|i| got[i]).sum();
        let unread: f64 = (0..4).filter(|&i| !rd[i]).map(|i| f[i]).sum();
        if reads_total(pk, kh) {
            let n = if unread < 1.0 { sum_read / (1.0 - unread) } else { 0.0 };
            for i in 0..4 {
                if rd[i] {
                    v[i] = got[i];
                    e[i] = got_est[i];
                } else {
                    v[i] = f[i] * n;
                    e[i] = v[i];
                }
            }
            v[4] = if s < 1.0 { s / (1.0 - s) * n } else { 0.0 };
            e[4] = v[4];
        } else {
            let l = if row.labour.is_finite() { row.labour.max(0.0) } else { 0.0 };
            let n = (1.0 - s) * l;
            v[4] = s * l;
            e[4] = v[4];
            if sum_read > n && sum_read > 0.0 {
                let sc = n / sum_read;
                for i in 0..4 {
                    if rd[i] {
                        v[i] = got[i] * sc;
                        e[i] = got_est[i] * sc;
                    }
                }
            } else {
                for i in 0..4 {
                    if rd[i] {
                        v[i] = got[i];
                        e[i] = got_est[i];
                    }
                }
                let rest = n - sum_read;
                if unread > 0.0 {
                    for i in 0..4 {
                        if !rd[i] {
                            v[i] = rest * f[i] / unread;
                            e[i] = v[i];
                        }
                    }
                } else if sum_read > 0.0 {
                    // every class is read: what remains goes to them as they stand
                    for i in 0..4 {
                        if rd[i] {
                            let add = rest * got[i] / sum_read;
                            v[i] += add;
                            e[i] += add;
                        }
                    }
                } else {
                    // nothing read and no unread class: the remainder by the fallback over what it reads
                    let fr: f64 = (0..4).filter(|&i| rd[i]).map(|i| f[i]).sum();
                    let nr = rd.iter().filter(|x| **x).count() as f64;
                    for i in 0..4 {
                        if rd[i] {
                            v[i] = if fr > 0.0 { rest * f[i] / fr } else { rest / nr.max(1.0) };
                            e[i] = v[i];
                        }
                    }
                }
            }
        }
        out[r] = RowSplit { kind: Some(k), split: v, est: e, no_price: a.no_price };
    }
    out
}

/// Each row's hours by class for one unit of the row's activity (`Row.labour`'s unit: rows are scaled at
/// `Menu::add_row`), a side table beside `m.rows`. A row with no kind has none (all nought).
pub fn split(cx: &EraCtx, m: &Menu) -> Vec<Split> {
    let of = kinds::of_menu(m, cx.d, cx.pr);
    split_with(cx, m, &of).into_iter().map(|s| s.split).collect()
}

/// The hand pass of the year's menu, the first of `era::menu_at`'s, under `p.era.hand` (or `tasks`): a
/// `schedule` row's labour becomes the sum of its classes; `keyed` rows keep theirs. It changes hours
/// only, never inputs, goods or rows.
pub fn hand_pass(cx: &EraCtx, m: &mut Menu) {
    let of = kinds::of_menu(m, cx.d, cx.pr);
    let sp = split_with(cx, m, &of);
    let ks = kinds::all();
    for (row, s) in m.rows.iter_mut().zip(&sp) {
        let Some(k) = s.kind else { continue };
        if ks[k].flag == Flag::Schedule {
            row.labour = s.split.iter().sum();
        }
    }
}
