//! Reading the pages again: one figure over time, one measure everywhere on a day, and the
//! range of either.

use crate::codes::{read, together};
use crate::gather::Heap;
use crate::lately::{LINES, SAMPLES, Sample, TILES};
use crate::pack::{Kind, Sheet, Tile, kind};
use crate::place::{self, Cell, Level};
use crate::{ALL, At, Empty, Figure, MeasureId, Over, Page, Record, Sum, WHOLE, pairs};
use base::*;
use std::collections::BTreeMap;
use std::sync::Arc;

const NOTHING: f32 = f32::NAN;

fn some(v: f32) -> Option<f32> { (!v.is_nan()).then_some(v) }

// ---------------------------------------------------------------- pages

pub(crate) fn first(r: &Record) -> Option<Day> {
    let year = r.years.first().map(|p| Day::of(p.day.year(), Month(0), 31));
    [r.months.first().map(|p| p.day), year].into_iter().flatten().min()
}

pub(crate) fn last(r: &Record) -> Option<Day> { [r.months.last(), r.years.last()].into_iter().flatten().map(|p| p.day).max() }

/// The pages that are kept: years, and from where there are months, those.
fn kept(r: &Record) -> Vec<&Page> {
    let from = r.months.first().map_or(Day(i32::MAX), |p| p.day);
    r.years.iter().take_while(|p| p.day < from).chain(&r.months).collect()
}

/// The pages a line goes through: those that are kept, and between them months that were lived again.
pub(crate) fn pages(r: &Record) -> Vec<&Page> {
    let mut all = kept(r);
    if r.again.is_empty() { return all; }
    // The last month of a year and the year itself end on one day, and there the year stands.
    all.extend(r.again.iter().filter(|p| !p.day.is_year_end()));
    all.sort_by_key(|p| p.day);
    all.dedup_by_key(|p| p.day);
    all
}

/// The page that tells of a day: its month, or its year where the months are gone. After
/// the last page, the last one.
pub(crate) fn page_of(r: &Record, day: Day) -> Option<&Page> {
    if let Some(p) = r.again.iter().find(|p| p.day.month_count() == day.month_count()) { return Some(p); }
    let in_months = r.months.first().is_some_and(|p| begins(p) <= day);
    let list = if in_months || r.years.is_empty() { &r.months } else { &r.years };
    list.get(list.partition_point(|p| p.day < day)).or(list.last())
}

fn begins(p: &Page) -> Day {
    let d = p.day.date();
    if p.year { Day::of(d.year, Month(0), 1) } else { Day::of(d.year, d.month, 1) }
}

/// The page that this one is told as the difference to.
fn below<'a>(r: &'a Record, page: &Page) -> Option<&'a Page> {
    let day = page.base?;
    let list = if page.year { &r.years } else { &r.months };
    list.binary_search_by_key(&day, |p| p.day).ok().map(|i| &list[i])
}

pub(crate) fn until(r: &Record, day: Day) -> Record {
    let upto = |list: &[Page]| list[..list.partition_point(|p| p.day <= day)].to_vec();
    Record {
        years: upto(&r.years),
        told: r.told.until(day),
        family: r.family.until(day),
        edits: r.edits.iter().copied().filter(|d| *d <= day).collect(),
        months: upto(&r.months),
        again: upto(&r.again),
        lately: r.lately.clone(),
    }
}

// ---------------------------------------------------------------- one figure in one page

/// Gives a figure as a page has it, by measure and place in the page.
type Get<'a> = &'a mut dyn FnMut(&Page, MeasureId, Cell) -> f32;

/// By unpacking the tile round it and keeping that: for many figures of one page.
fn by_tile(r: &Record, page: &Page, id: MeasureId, cell: Cell) -> f32 {
    let kind = kind(id.measure(), cell.level);
    let (rows, cols, _) = Sheet(&page.packed).head(place::column(id, cell.level));
    if cell.row >= rows || cell.col >= cols { return NOTHING; }
    let t = tile_at(rows, cols, kind, cell.row / kind.high, cell.col / kind.broad);
    unpacked(r, page, id, cell.level, kind, t)[(cell.row - t.row) * t.broad + cell.col - t.col]
}

fn tile_at(rows: usize, cols: usize, kind: Kind, down: usize, across: usize) -> Tile {
    let (row, col) = (down * kind.high, across * kind.broad);
    Tile { down, across, row, col, high: kind.high.min(rows - row), broad: kind.broad.min(cols - col) }
}

fn unpacked(r: &Record, page: &Page, id: MeasureId, level: Level, kind: Kind, t: Tile) -> Arc<Vec<f32>> {
    let column = place::column(id, level);
    let name = (page.id, column as u32, (t.down as u32) << 16 | t.across as u32);
    if let Some(found) = r.lately.desk().tiles.get(name) { return found; }
    let figures = Arc::new(Sheet(&page.packed).figures(column, kind, below(r, page).map(|b| Sheet(&b.packed)), t));
    r.lately.desk().tiles.put(name, figures.clone(), TILES);
    figures
}

/// By reading that one figure and nothing else: for one figure of many pages.
struct Along<'a> {
    r: &'a Record,
    raw: Vec<u8>,
    /// Codes in the pages below, which ten or more pages stand on.
    under: BTreeMap<(u64, usize, usize, usize), u32>,
}

impl Along<'_> {
    fn get(&mut self, page: &Page, id: MeasureId, cell: Cell) -> f32 {
        let (column, kind) = (place::column(id, cell.level), kind(id.measure(), cell.level));
        let Some(apart) = Sheet(&page.packed).one(column, kind, cell.row, cell.col, &mut self.raw) else { return NOTHING };
        let from = match below(self.r, page) {
            None => 0,
            Some(b) => {
                let raw = &mut self.raw;
                *self.under.entry((b.id, column, cell.row, cell.col)).or_insert_with(|| {
                    Sheet(&b.packed).one(column, kind, cell.row, cell.col, raw).map_or(0, |d| together(d, 0, kind.wide))
                })
            }
        };
        read(kind.grain, together(apart, from, kind.wide))
    }
}

/// The second or first of two figures that a third is made of. Where it is known for towns
/// alone, that of the town, and for the region alone, that.
fn part(key: &str, at: At) -> Option<Figure> {
    let measure = MeasureId::of(key)?;
    Some(Figure { measure, at: known_at(measure.measure().over, at) })
}

/// The nearest place round another at which a figure is known: the place itself, its town, or the whole region, as the price
/// level is by which a town's output is told in the pounds of the first day.
fn known_at(over: Over, at: At) -> At {
    if over == Over::Pairs || place::find(over, at).is_some() { return at; }
    let town = town_of(at);
    if over == Over::Region && place::find(over, town).is_none() { At::Region } else { town }
}

fn town_of(at: At) -> At {
    match at {
        At::Living(WHOLE, _) | At::Ware(_) | At::Idea(_) => At::Region,
        At::TownWare(t, _) | At::TownIdea(t, _) | At::Living(t, _) => At::Town(t),
        other => other,
    }
}

/// A figure in a page. Not a number where nothing is known.
fn resolve(r: &Record, f: Figure, page: &Page, get: Get) -> f32 {
    let m = f.measure.measure();
    if let Some(two) = m.two {
        let mut of = |key| part(key, f.at).map(|p| resolve(r, p, page, get)).and_then(some);
        let (a, b) = (of(two.a), of(two.b));
        return (two.with)(a, b).unwrap_or(NOTHING);
    }
    let v = match (m.over, f.at) {
        (Over::Pairs, At::Between(from, to, ware)) => {
            let Some(key) = pairs::key(from, to, ware) else { return NOTHING };
            pairs::one(Sheet(&page.packed), place::column(f.measure, Level::Place), key)
        }
        (Over::Tracts, At::Tract(t)) => tract(r, f.measure, t, page, get),
        _ => {
            let Some(cell) = place::find(m.over, f.at) else { return NOTHING };
            get(page, f.measure, cell)
        }
    };
    if !v.is_nan() || m.empty == Empty::Gap { return v; }
    // None of it: nought if there is such a place, and a gap if not.
    match place::there(f.at).and_then(|(key, at)| MeasureId::of(key).map(|measure| Figure { measure, at })) {
        Some(there) if resolve(r, there, page, get).is_nan() => NOTHING,
        _ => 0.0,
    }
}

/// A tract before it was cut out answers with its parent, and after it was cut with its
/// children, put together as places are.
fn tract(r: &Record, id: MeasureId, t: TractId, page: &Page, get: Get) -> f32 {
    let cell = |t: TractId| Cell { level: Level::Place, row: 0, col: t.index() };
    let then = r.family.as_of(t, page.day);
    if then != t { return get(page, id, cell(then)); }
    let v = get(page, id, cell(t));
    if !v.is_nan() { return v; }
    let pieces = r.family.pieces(t, page.day);
    if pieces.len() < 2 { return v; }
    let m = id.measure();
    let weight = if let Sum::WeighedBy(key) = m.places { MeasureId::of(key) } else { None };
    let mut heap = Heap::default();
    for p in pieces {
        let w = weight.map_or(1.0, |w| get(page, w, cell(p)));
        heap.add(m, get(page, id, cell(p)), w);
    }
    // What does not add up, such as an owner, has no answer for several pieces at once.
    heap.end(m.places)
}

// ---------------------------------------------------------------- over time

/// The figure in each of these pages, from what was asked lately as far as that goes.
fn figures(r: &Record, f: Figure, pages: &[&Page]) -> Vec<f32> {
    let known = r.lately.desk().lines.get(f).unwrap_or_default();
    let of = |p: &Page| known.binary_search_by_key(&p.id, |k| k.0).ok().map(|i| known[i].1);
    let mut along = Along { r, raw: Vec::new(), under: BTreeMap::new() };
    let mut new = false;
    let out: Vec<f32> = pages
        .iter()
        .map(|p| of(p).unwrap_or_else(|| {
            new = true;
            resolve(r, f, p, &mut |page, id, cell| along.get(page, id, cell))
        }))
        .collect();
    if new {
        let mut line: Vec<(u64, f32)> = pages.iter().zip(&out).map(|(p, v)| (p.id, *v)).collect();
        line.sort_unstable_by_key(|l| l.0);
        r.lately.desk().lines.put(f, Arc::new(line), LINES);
    }
    out
}

pub(crate) fn line(r: &Record, f: Figure) -> Vec<(Day, Option<f32>)> {
    let pages = pages(r);
    pages.iter().map(|p| p.day).zip(figures(r, f, &pages).into_iter().map(some)).collect()
}

pub(crate) fn yearly(r: &Record, f: Figure) -> Vec<(i32, Option<f32>)> {
    let mut line = figures(r, f, &kept(r)).into_iter();
    let mut out: Vec<(i32, Option<f32>)> = Vec::with_capacity(r.years.len() + 1);
    // The years that have lost their months come first in the line; the others have a page
    // of their own as well.
    let from = r.months.first().map_or(Day(i32::MAX), |p| p.day);
    for p in &r.years {
        let v = if p.day < from { line.next().unwrap_or(NOTHING) } else { on_page(r, f, p) };
        out.push((p.day.year(), some(v)));
    }
    // This year so far: by its months that are over, and in January by the one at hand.
    let now = r.months.last().map(|p| p.day.year()).filter(|y| r.years.last().is_none_or(|p| p.day.year() < *y));
    if let Some(year) = now {
        let so_far: Vec<(bool, f32)> = r.months.iter().zip(line).filter(|(p, v)| p.day.year() == year && !v.is_nan()).map(|(p, v)| (p.day.is_month_end(), v)).collect();
        let any_over = so_far.iter().any(|m| m.0);
        let over: Vec<f32> = so_far.iter().filter(|m| m.0 || !any_over).map(|m| m.1).collect();
        let v = match f.measure.measure().months {
            Sum::Last => so_far.last().map(|m| m.1),
            _ => (!over.is_empty()).then(|| over.iter().sum::<f32>() / over.len() as f32),
        };
        out.push((year, v));
    }
    out
}

pub(crate) fn sum_line(r: &Record, list: &[Figure]) -> Vec<(Day, Option<f32>)> {
    let pages = pages(r);
    let mut out: Vec<(Day, Option<f32>)> = pages.iter().map(|p| (p.day, None)).collect();
    for f in list {
        for (to, v) in out.iter_mut().zip(figures(r, *f, &pages)) {
            if !v.is_nan() { *to.1.get_or_insert(0.0) += v; }
        }
    }
    out
}

/// Has a line that begins on a day (or as early as anything is known) to be told by its years? It has where the months of its first years are gone:
/// a month after a hundred yearly means swings as no year does, and whoever saw both in one line took the last ten years for a storm.
pub(crate) fn by_years(r: &Record, from: Option<Day>) -> bool {
    let (Some(first), Some(known), false) = (r.months.first(), first(r), r.years.is_empty()) else { return false };
    // Ten years that end with a December begin on the evening before the first of their months, and nothing is gone.
    begins(first) > from.map_or(known, |f| f.max(known)) + 1
}

/// The figures added up, by the months from first to last or by the years from first to last, and then the last twelve months that are over where a
/// year is not.
pub(crate) fn drawn(r: &Record, list: &[Figure], from: Option<Day>) -> Vec<(Day, Option<f32>)> {
    let kept = |line: Vec<(Day, Option<f32>)>| line.into_iter().filter(|p| from.is_none_or(|f| p.0 >= f)).collect();
    if !by_years(r, from) { return kept(sum_line(r, list)); }
    let mut pages: Vec<&Page> = r.years.iter().collect();
    let over = pages.last().map_or(Day(i32::MIN), |p| p.day);
    // A month that is still going on says how many there are today, and nothing of what passes in a year: last year's harvest would be gone and this one not in.
    let at_hand = usize::from(r.months.last().is_some_and(|p| !p.day.is_month_end()));
    let late: Vec<&Page> = if r.months.last().is_some_and(|p| p.day > over) { r.months.iter().rev().take(12 + at_hand).rev().collect() } else { Vec::new() };
    let years = pages.len();
    pages.extend(&late);
    let mut out: Vec<(Day, Option<f32>)> = pages[..years].iter().map(|p| (p.day, None)).chain(late.last().map(|p| (p.day, None))).collect();
    for f in list {
        let all = figures(r, *f, &pages);
        let of_late: Vec<f32> = all[years..].iter().zip(&late).filter(|(v, p)| !v.is_nan() && p.day.is_month_end()).map(|(v, _)| *v).collect();
        let now = match f.measure.measure().months {
            Sum::Last => all[years..].last().copied().and_then(some),
            _ => (!of_late.is_empty()).then(|| of_late.iter().sum::<f32>() / of_late.len() as f32),
        };
        for (to, v) in out.iter_mut().zip(all[..years].iter().copied().map(some).chain(late.last().map(|_| now))) { if let Some(v) = v { *to.1.get_or_insert(0.0) += v; } }
    }
    kept(out)
}

pub(crate) fn on_page(r: &Record, f: Figure, page: &Page) -> f32 { resolve(r, f, page, &mut |page, id, cell| by_tile(r, page, id, cell)) }

pub(crate) fn value(r: &Record, f: Figure, day: Day) -> Option<f32> {
    let page = page_of(r, day)?;
    let known = r.lately.desk().lines.get(f).and_then(|l| l.binary_search_by_key(&page.id, |k| k.0).ok().map(|i| l[i].1));
    some(known.unwrap_or_else(|| on_page(r, f, page)))
}

// ---------------------------------------------------------------- everywhere

pub(crate) fn everywhere(r: &Record, id: MeasureId, of: At, day: Day) -> Vec<(At, f32)> {
    page_of(r, day).map_or(Vec::new(), |page| every(r, page, id, of))
}

pub(crate) fn by_town(r: &Record, id: MeasureId, day: Day) -> Vec<(TownId, f32)> {
    let (Some(page), Some(people)) = (page_of(r, day), MeasureId::of("people")) else { return Vec::new() };
    let towns = Sheet(&page.packed).head(place::column(people, Level::Place)).1;
    (0..towns)
        .map(TownId::new)
        .filter_map(|t| some(on_page(r, Figure { measure: id, at: At::Town(t) }, page)).filter(|v| *v != 0.0 || id.measure().empty == Empty::Gap).map(|v| (t, v)))
        .collect()
}

/// Which row or column of which part of a page a question means.
fn meant(over: Over, of: At) -> Option<(Level, Option<usize>, Option<usize>)> {
    let row = |i: usize| Some((Level::Place, Some(i), None));
    let col = |i: usize| Some((Level::Place, None, Some(i)));
    match (over, of) {
        (Over::TownWares, At::TownWare(_, w) | At::Ware(w) | At::Between(_, _, w)) => row(w.index()),
        (Over::TownIdeas, At::TownIdea(_, i) | At::Idea(i)) => row(i.index()),
        (Over::Livings, At::Living(_, k)) => row(k as usize),
        (Over::GroupWants, At::GroupWant(_, w)) => row(w.index()),
        (Over::TownWares | Over::TownIdeas | Over::Livings, At::Town(t)) => col(t.index()),
        (Over::GroupWants, At::Group(g)) => col(g.index()),
        (Over::TownWares | Over::TownIdeas | Over::Livings, _) => Some((Level::Whole, None, None)),
        (Over::GroupWants, _) => None,
        _ => Some((Level::Place, None, None)),
    }
}

/// In the order of the places.
pub(crate) fn every(r: &Record, page: &Page, id: MeasureId, of: At) -> Vec<(At, f32)> {
    let m = id.measure();
    if m.two.is_some() { return every_of_two(r, page, id, of); }
    let mut out = Vec::new();
    if m.over == Over::Pairs {
        every_pair(page, id, of, &mut out);
        return out;
    }
    let Some((level, row, col)) = meant(m.over, of) else { return out };
    let kind = kind(m, level);
    let (rows, cols, _) = Sheet(&page.packed).head(place::column(id, level));
    // Only the tiles that hold any of what is asked for.
    let (downs, acrosses) = (rows.div_ceil(kind.high), cols.div_ceil(kind.broad));
    let downs = row.map_or(0..downs, |r| r / kind.high..(r / kind.high + 1).min(downs));
    let acrosses = col.map_or(0..acrosses, |c| c / kind.broad..(c / kind.broad + 1).min(acrosses));
    for down in downs {
        // Row after row, though a row may run through several tiles.
        let tiles: Vec<(Tile, Arc<Vec<f32>>)> = acrosses
            .clone()
            .map(|across| tile_at(rows, cols, kind, down, across))
            .map(|t| (t, unpacked(r, page, id, level, kind, t)))
            .collect();
        let from = down * kind.high;
        for y in (from..(from + kind.high).min(rows)).filter(|y| row.is_none_or(|r| r == *y)) {
            for (t, figures) in &tiles {
                let of_row = &figures[(y - t.row) * t.broad..(y - t.row + 1) * t.broad];
                for (i, v) in of_row.iter().enumerate().filter(|v| !v.1.is_nan()) {
                    let cell = Cell { level, row: y, col: t.col + i };
                    if col.is_none_or(|c| c == cell.col) { out.push((place::name(m.over, cell), *v)); }
                }
            }
        }
    }
    out
}

fn every_pair(page: &Page, id: MeasureId, of: At, out: &mut Vec<(At, f32)>) {
    let (sheet, column) = (Sheet(&page.packed), place::column(id, Level::Place));
    let ware = match of {
        At::Between(_, _, w) | At::TownWare(_, w) | At::Ware(w) => Some(w),
        _ => None,
    };
    let of_town = |at: &At| match (of, at) {
        (At::Town(t), At::Between(from, to, _)) => t == *from || t == *to,
        _ => true,
    };
    let mut gather = |lo, hi| pairs::each(sheet, column, lo, hi, |key, v| {
        let at = pairs::name(key);
        if of_town(&at) { out.push((at, v)); }
    });
    // People who move, and all trade together, are of no ware, whatever one is asked for.
    let some = |w| pairs::of_ware(w).unwrap_or((1, 0));
    let no_ware = matches!(id.measure().key, "moved" | "trade");
    match ware {
        _ if no_ware => { let (lo, hi) = some(ALL); gather(lo, hi) }
        Some(w) => { let (lo, hi) = some(w); gather(lo, hi) }
        None => gather(0, u64::MAX),
    }
    out.sort_unstable_by_key(|f| f.0);
}

fn every_of_two(r: &Record, page: &Page, id: MeasureId, of: At) -> Vec<(At, f32)> {
    let Some(two) = id.measure().two else { return Vec::new() };
    // Of the whole region there is one, whatever its parts are taken over.
    if id.measure().over == Over::Region { return some(on_page(r, Figure { measure: id, at: At::Region }, page)).map(|v| (At::Region, v)).into_iter().collect(); }
    let (Some(a), Some(b)) = (MeasureId::of(two.a), MeasureId::of(two.b)) else { return Vec::new() };
    let of_a = every(r, page, a, of);
    // A figure at a place, as `list` has it; nought where there is none of it but the place
    // is there, which it is if the other of the two knows it.
    let find = |list: &[(At, f32)], id: MeasureId, at: At| match list.binary_search_by_key(&at, |f| f.0) {
        Ok(i) => Some(list[i].1),
        Err(_) => (id.measure().empty == Empty::Nought).then_some(0.0),
    };
    let same = a.measure().over == b.measure().over;
    // Nothing of it is no entry on a map, though it is a figure on a line.
    let counts = |v: &f32| *v != 0.0 || id.measure().empty == Empty::Gap;
    let mut out = Vec::with_capacity(of_a.len());
    if same {
        let of_b = every(r, page, b, of);
        let mut names: Vec<At> = of_a.iter().chain(&of_b).map(|f| f.0).collect();
        names.sort_unstable();
        names.dedup();
        for at in names {
            if let Some(v) = (two.with)(find(&of_a, a, at), find(&of_b, b, at)).filter(counts) { out.push((at, v)); }
        }
    } else {
        let mut towns: BTreeMap<At, Option<f32>> = BTreeMap::new();
        for (at, v) in of_a {
            let there = known_at(b.measure().over, at);
            let other = *towns.entry(there).or_insert_with(|| some(on_page(r, Figure { measure: b, at: there }, page)));
            if let Some(v) = (two.with)(Some(v), other).filter(counts) { out.push((at, v)); }
        }
    }
    out
}

// ---------------------------------------------------------------- the range

/// How many figures are picked from a page to stand for all of them, and how many are
/// looked at to pick them.
const PICKED: usize = 65;
const LOOKED_AT: usize = 4096;
/// Pages looked at for a measure of tens of thousands of places. A land changes slowly, and
/// two dozen looks find the ends of its scale.
const LOOKS: usize = 24;

fn sample(r: &Record, page: &Page, id: MeasureId, of: At) -> Arc<Sample> {
    let name = (page.id, Figure { measure: id, at: of });
    if let Some(found) = r.lately.desk().samples.get(name) { return found; }
    let mut all: Vec<f32> = every(r, page, id, of).into_iter().map(|f| f.1).filter(|v| v.is_finite()).collect();
    // Numbers of tracts are strewn over the land, so every so-manieth is a fair choice.
    let step = all.len().div_ceil(LOOKED_AT).max(1);
    let many = all.len();
    if step > 1 { all = all.into_iter().step_by(step).collect(); }
    all.sort_unstable_by(f32::total_cmp);
    let sorted = if all.len() <= PICKED { all } else { (0..PICKED).map(|i| all[i * (all.len() - 1) / (PICKED - 1)]).collect() };
    let sample = Arc::new(Sample { sorted, many });
    r.lately.desk().samples.put(name, sample.clone(), SAMPLES);
    sample
}

pub(crate) fn range(r: &Record, id: MeasureId, of: At, from: Day, to: Day, leave_out: f32) -> Option<(f32, f32)> {
    let mut list: Vec<&Page> = pages(r).into_iter().filter(|p| p.day >= from && begins(p) <= to).collect();
    if list.is_empty() { list.extend(page_of(r, to)); }
    if list.len() > LOOKS && is_wide(list[list.len() - 1], id, of) {
        // Chosen by their own number and not by counting from the first, so that while the
        // years run one page comes and one goes, and the others stay.
        let every = list.len().div_ceil(LOOKS) as i32;
        let last = list[list.len() - 1].day;
        list.retain(|p| p.day == last || (if p.year { p.day.year() } else { p.day.month_count() }).rem_euclid(every) == 0);
    }
    let mut all: Vec<(f32, f64)> = Vec::new();
    for page in list {
        let s = sample(r, page, id, of);
        let weight = s.many as f64 / s.sorted.len().max(1) as f64;
        all.extend(s.sorted.iter().map(|v| (*v, weight)));
    }
    if all.is_empty() { return None; }
    all.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
    let whole: f64 = all.iter().map(|v| v.1).sum();
    let out = (leave_out.clamp(0.0, 0.49) as f64 * whole).min(whole / 2.0);
    Some((past(all.iter(), out)?, past(all.iter().rev(), out)?))
}

/// The first figure behind so many that are left out.
fn past<'a>(list: impl Iterator<Item = &'a (f32, f64)>, out: f64) -> Option<f32> {
    let mut so_far = 0.0;
    for (v, w) in list {
        so_far += w;
        if so_far > out { return Some(*v); }
    }
    None
}

/// Has it so many places that reading every page would be felt?
fn is_wide(page: &Page, id: MeasureId, of: At) -> bool {
    let id = id.measure().two.and_then(|t| MeasureId::of(t.a)).unwrap_or(id);
    let Some((level, row, col)) = meant(id.measure().over, of) else { return false };
    let (rows, cols, _) = Sheet(&page.packed).head(place::column(id, level));
    row.map_or(rows, |_| 1) * col.map_or(cols, |_| 1) > LOOKED_AT
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whoever asks for ten years has their months, on every evening of a year and on its last too; and whoever asks for more has one point a year.
    #[test]
    fn ten_years_have_their_months() {
        let page = |day: Day, year: bool| Page { day, year, base: None, id: 0, packed: Arc::default() };
        let month = |year: i32, month: i32| Day::of_month_count(Day::of(year, Month(0), 1).month_count() + month + 1) - 1;
        // As it stands in January, when the last December is the last that is known, and in the June after that.
        for late in [0, 6] {
            let years = (1750..1780).map(|y| page(month(y, 11), true)).collect();
            let months: Vec<Page> = (0..120 + late).map(|n| page(month(1770, n), false)).collect();
            let r = Record { years, months, ..Record::default() };
            let ago = |years: i32| last(&r).map(|to| to - years * calendar::DAYS_IN_YEAR);
            assert!(!by_years(&r, ago(10)) && by_years(&r, ago(11)) && by_years(&r, None));
        }
    }
}
