//! A month becomes a page, twelve months a year, and months older than ten years go.
//!
//! A year is folded as soon as it is over, and for ten years its months stand beside it.
//! So nothing is worked out twice: when the months go, their year is there already.

use crate::gather::{Figures, Heap, gather};
use crate::pack::{Kind, Packed, Sheet, Tile, bind, columns, is_kept, is_pairs, kind, pack};
use crate::place::{self, Level};
use crate::scale::{self, Country};
use crate::{Measure, MeasureId, Over, Page, Record, Sight, Sum, heaps, known, linked, marks, pairs};
use base::*;
use rayon::prelude::*;
use std::collections::BTreeMap;
use std::sync::Arc;

/// The last ten years are kept by the month (design page 21).
const YEARS_OF_MONTHS: i32 = 10;
/// How many pages of years stand on one whole page. More of them press better while little
/// has changed since, and worse after that.
const ON_ONE_YEAR: usize = 10;
/// Of all that goes from town to town of one good, the page of a year holds the largest
/// flows that together make up this share. What is left out is thousands of handcarts that
/// no map could draw. The months have them all, and `went` counts every load.
const DRAWN: f64 = 0.98;

/// The board of a day in the middle of a month, on a page that only stands until the month is over.
/// Whoever pauses there sees the region of that day, and the lines go up to it.
pub(crate) fn so_far(r: &mut Record, s: &Sight) {
    let day = s.day;
    r.months.retain(|p| p.day < day && p.day.is_month_end());
    r.years.retain(|p| p.day < day);
    if r.months.is_empty() && r.years.is_empty() {
        marks::of_old(r, s);
        known::begins(r, s);
    }
    r.told.stands(Country::of(s));
    r.family.take(&s.land);
    let mut figures = gather(s);
    linked::fill(r, s, &mut figures);
    // The first month of a year is written whole, and the others beside it.
    let page = month(day, r.months.iter().find(|p| p.day.year() == day.year() && p.base.is_none()), &figures, s);
    r.months.push(page);
    marks::price_of_a_town(r, s);
}

/// A month by itself, on a page that stands on no other.
pub(crate) fn again(r: &mut Record, s: &Sight) {
    let mut figures = gather(s);
    linked::of_its_year(r, s, &mut figures);
    let page = month(s.day, None, &figures, s);
    // Of one year at a time: the line of a year long gone by should not keep the bits of every visit.
    r.again.retain(|p| p.day != s.day && p.day.year() == s.day.year());
    r.again.insert(r.again.partition_point(|p| p.day < s.day), page);
}

pub(crate) fn take(r: &mut Record, s: &Sight) {
    let day = s.day;
    so_far(r, s);
    // What was told of the month until now stood by itself. The small ones are added up.
    let country = Country::of(s);
    let before = Day::of_month_count(day.month_count()) - 1;
    r.told.put_after(before, |month| heaps::add_up(month, |h| scale::size(h, false, &country), day));
    if day.is_year_end() {
        let page = year(r, day, |page| Some((MeasureId::of("price_level")?, linked::close(r, page, s.facts.wares.len())? as f32)));
        r.years.push(page);
        r.months.retain(|p| p.day.year() > day.year() - YEARS_OF_MONTHS);
    }
    marks::look(r, s);
}

fn bound(day: Day, year: bool, base: Option<&Page>, columns: &[Packed]) -> Page {
    let packed = bind(columns);
    let id = Key(base::keep::fingerprint(&packed)).and(day.0 as u32 as u64).and(base.map_or(0, |b| b.id)).0;
    Page { day, year, base: base.map(|b| b.day), id, packed: Arc::new(packed) }
}

fn month(day: Day, base: Option<&Page>, all: &[Figures], s: &Sight) -> Page {
    let below = base.map(|b| Sheet(&b.packed));
    let list: Vec<_> = columns().collect();
    let packed: Vec<Packed> = list
        .par_iter()
        .map(|&(column, id, m, level)| {
            if !is_kept(m) { return Packed::default(); }
            let figures = &all[id.0 as usize];
            if is_pairs(m, level) { return pairs::pack(&figures.pairs); }
            let (rows, cols) = place::size(m.over, level, s);
            let v = figures.level(level);
            if v.is_empty() || v.len() != rows * cols { return Packed::default(); }
            pack(rows, cols, kind(m, level), below.map(|b| (b, column)), |t, out| {
                for (r, to) in out.chunks_mut(t.broad).enumerate() {
                    let from = (t.row + r) * cols + t.col;
                    to.copy_from_slice(&v[from..from + t.broad]);
                }
            })
        })
        .collect();
    bound(day, false, base, &packed)
}

/// The months of one year, each with the page it stands on.
type Months<'a> = [(Sheet<'a>, Option<Sheet<'a>>)];

/// `close` looks at the year once it is folded and says of one measure how many times the mean of its months it is.
fn year(r: &Record, day: Day, close: impl Fn(&Page) -> Option<(MeasureId, f32)>) -> Page {
    let of_year: Vec<&Page> = r.months.iter().filter(|p| p.day.year() == day.year()).collect();
    let months: Vec<(Sheet, Option<Sheet>)> = of_year
        .iter()
        .map(|p| (Sheet(&p.packed), p.base.and_then(|b| of_year.iter().find(|o| o.day == b)).map(|o| Sheet(&o.packed))))
        .collect();
    let base = r.years.iter().rposition(|p| p.base.is_none()).filter(|i| r.years.len() - i < ON_ONE_YEAR).map(|i| &r.years[i]);
    let below = base.map(|b| Sheet(&b.packed));
    let list: Vec<_> = columns().collect();
    let folded = |column: usize, m: &Measure, level: Level, times: f32| {
        if !is_kept(m) { return Packed::default(); }
        if is_pairs(m, level) { return pairs::pack(&flows(&months, column)); }
        let Some((last, _)) = months.last() else { return Packed::default() };
        let (rows, cols, _) = last.head(column);
        let (kind, weights) = (kind(m, level), weights(m, level));
        pack(rows, cols, kind, below.map(|b| (b, column)), |t, out| {
            fold(m, column, kind, weights, &months, t, out);
            if m.over == Over::Tracts && level == Level::Place { only_in_use(&months, t, out); }
            if times != 1.0 { out.iter_mut().for_each(|v| *v *= times); }
        })
    };
    let mut packed: Vec<Packed> = list.par_iter().map(|&(column, _, m, level)| folded(column, m, level, 1.0)).collect();
    let page = bound(day, true, base, &packed);
    let Some((id, times)) = close(&page) else { return page };
    for (to, &(column, of, m, level)) in packed.iter_mut().zip(&list) { if of == id { *to = folded(column, m, level, times); } }
    bound(day, true, base, &packed)
}

/// Where the figures stand by which the months are weighed, if they are.
fn weights(m: &Measure, level: Level) -> Option<(usize, Kind)> {
    let Sum::WeighedBy(key) = m.months else { return None };
    let id = MeasureId::of(key)?;
    let w = id.measure();
    (w.over == m.over && is_kept(w)).then(|| (place::column(id, level), kind(w, level)))
}

fn fold(m: &Measure, column: usize, how: Kind, weights: Option<(usize, Kind)>, months: &Months, t: Tile, out: &mut [f32]) {
    if m.months == Sum::Last {
        if let Some((sheet, under)) = months.last() { out.copy_from_slice(&sheet.figures(column, how, *under, t)); }
        return;
    }
    let mut heaps = vec![Heap::default(); out.len()];
    for (sheet, under) in months {
        let figures = sheet.figures(column, how, *under, t);
        let weights = weights.map(|(column, how)| sheet.figures(column, how, *under, t));
        // A town that was founded in May counts from May.
        let there = sheet.head(column).1.saturating_sub(t.col);
        for (i, heap) in heaps.iter_mut().enumerate().filter(|h| h.0 % t.broad < there) {
            heap.add(m, figures[i], weights.as_ref().map_or(1.0, |w| w[i]));
        }
    }
    let rule = if m.months == Sum::Add { Sum::Add } else { Sum::WeighedBy("") };
    for (to, heap) in out.iter_mut().zip(&heaps) { *to = heap.end(rule); }
}

/// A tract that was cut in two during the year is told by its children at the end of it, or
/// the ground would be on the map twice.
fn only_in_use(months: &Months, t: Tile, out: &mut [f32]) {
    let (Some((sheet, under)), Some(id)) = (months.last(), MeasureId::of("area")) else { return };
    let area = sheet.figures(place::column(id, Level::Place), kind(id.measure(), Level::Place), *under, t);
    for (to, a) in out.iter_mut().zip(area) { if a.is_nan() { *to = f32::NAN; } }
}

fn flows(months: &Months, column: usize) -> Vec<(u64, f32)> {
    let mut sums: BTreeMap<u64, f64> = BTreeMap::new();
    for (sheet, _) in months { pairs::each(*sheet, column, 0, u64::MAX, |key, v| *sums.entry(key).or_default() += v as f64); }
    let all: Vec<(u64, f64)> = sums.into_iter().collect();
    let many = months.len().max(1) as f64;
    let mut out = Vec::with_capacity(all.len());
    // The ware stands first in the name, so all flows of one stand together.
    for of_ware in all.chunk_by(|a, b| a.0 >> 32 == b.0 >> 32) {
        let mut largest: Vec<(u64, f64)> = of_ware.to_vec();
        largest.sort_unstable_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        let whole: f64 = largest.iter().map(|f| f.1).sum();
        let mut so_far = 0.0;
        for (key, v) in largest {
            if so_far > whole * DRAWN { break; }
            so_far += v;
            out.push((key, (v / many) as f32));
        }
    }
    out.sort_unstable_by_key(|f| f.0);
    out
}
