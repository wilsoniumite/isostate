//! A heap of pieces, for what is kept again and again and changes little.
//!
//! The state of a region is kept every year, and a record goes on growing for three
//! hundred. Most of what stands in them stood there the last time. So whatever is kept is
//! cut into pieces of some tens of thousands of bytes, and a piece that lies in the heap
//! already is not written again. Where to cut is decided by the bytes themselves and not by
//! counting, so that something put in at the front moves the cuts along with it and all
//! that follows is still recognised.
//!
//! Each kept thing is one file. It names its pieces in their order and holds those that were
//! new. A file is never changed. When its thing is thrown away it stays as a remnant for as
//! long as anything else needs a piece out of it. A few pieces would so keep a whole file, and
//! three hundred files a disc: 69 GB lay on Stella's on 26 December 2026, of which 1 was needed.
//! So where the greater part of a remnant is needed by nothing, the rest of it is gathered into
//! a new file together with that of others, and the remnant goes.

use crate::HistoryId;
use crate::paper::{cannot, version, whole};
use base::chance::key_of;
use base::keep::{Unreadable, fingerprint, from_bytes, to_bytes};
use base::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

const MAGIC: [u8; 8] = *b"ISOPIECE";
/// No head is longer. A number above it means that this is some other file.
const LONGEST_HEAD: u32 = 1 << 28;
/// Bytes in the smallest and the largest piece, and how many zeros in a row end one: about
/// eighty thousand bytes in a usual piece.
const LEAST: usize = 16 << 10;
const MOST: usize = 256 << 10;
const ZEROS: u32 = 16;

/// What a kept thing is and when it was so.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub(crate) struct Label {
    pub what: What,
    pub history: HistoryId,
    /// What it is known by ([`crate::History::course`]).
    pub course: u64,
    /// The last day that had been lived.
    pub lived: Day,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub(crate) enum What {
    /// The state at the end of a year, or of the day before the first.
    Year,
    /// The state in which a history was left. Only the last one is kept.
    Left,
    /// What has happened until then. Only the last one is kept.
    Record,
}

/// A piece is known by two numbers made from all its bytes in two ways.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
struct Piece(u64, u64);

/// Where a piece lies: in which file, how far behind its head, how long, squeezed and not.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Place { file: u32, at: u64, squeezed: u32, long: u32 }

/// Where all pieces of a kept thing lie, in their order, and the files they lie in: where each
/// is and where its pieces begin.
#[derive(PartialEq)]
struct Lies { path: PathBuf, long: u64, mark: u64, places: Vec<Place>, files: BTreeMap<u32, (PathBuf, u64)> }

#[derive(Serialize, Deserialize)]
struct Head {
    version: String,
    label: Label,
    /// Of the whole thing, to see that it came back as it was.
    mark: u64,
    long: u64,
    order: Vec<Piece>,
    /// The pieces that lie in this file, one behind the other: squeezed and real length.
    here: Vec<(Piece, u32, u32)>,
}

struct Kept {
    path: PathBuf,
    /// None once the thing was thrown away.
    label: Option<Label>,
    /// What it was put there for, thrown away or not.
    was: Label,
    mark: u64,
    long: u64,
    order: Vec<Piece>,
    here: Vec<Piece>,
    body_at: u64,
    bytes: u64,
}

pub(crate) struct Heap {
    folder: PathBuf,
    inside: Mutex<Inside>,
    /// Held by whoever takes files away or needs them all to stay for a while.
    files_stay: Mutex<()>,
}

#[derive(Default)]
struct Inside { files: BTreeMap<u32, Kept>, places: BTreeMap<Piece, Place>, next: u32 }

impl Heap {
    /// Looks through a folder. What another version of the game has put there is let be: it could
    /// only be read wrongly here, and whoever still has that version can go on with it.
    pub fn open(folder: PathBuf) -> Heap {
        let mut inside = Inside::default();
        let mut paths: Vec<PathBuf> = fs::read_dir(&folder).into_iter().flatten().flatten().map(|e| e.path()).collect();
        paths.sort();
        for path in paths {
            let kept = match path.extension().and_then(|e| e.to_str()) {
                Some("kept") => true,
                Some("rest") => false,
                Some("part") => {
                    let _ = fs::remove_file(&path);
                    continue;
                }
                _ => continue,
            };
            match head_of(&path) {
                Ok((head, body_at, bytes)) if crate::paper::reads(&head.version) => inside.enter(path, head, body_at, bytes, kept),
                Ok(_) | Err(_) => {}
            }
        }
        // A thing with a piece missing cannot be put together any more.
        let Inside { files, places, .. } = &mut inside;
        for f in files.values_mut() {
            if !f.order.iter().all(|p| places.contains_key(p)) { f.label = None; }
        }
        Heap { folder, inside: Mutex::new(inside), files_stay: Mutex::new(()) }
    }

    /// Everything here goes into a folder beside this one, whole and unread, and the heap begins
    /// empty: nothing of it could be read back, and it is not for this program to throw it away.
    pub fn set_aside(&self) -> io::Result<()> {
        let mut inside = self.lock();
        let aside = (1..).map(|n| self.folder.with_file_name(if n == 1 { "years in an older form".to_string() } else { format!("years in an older form {n}") })).find(|p| !p.exists());
        if let Some(aside) = aside { fs::rename(&self.folder, aside)?; }
        *inside = Inside::default();
        Ok(())
    }

    /// The first bytes of the first state kept in a folder: they say in which form its years are
    /// written. None where no year has been kept.
    pub fn form(folder: &Path) -> Option<[u8; 4]> {
        let mut paths: Vec<PathBuf> = fs::read_dir(folder).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "kept")).collect();
        paths.sort();
        paths.iter().take(8).find_map(|path| {
            let (head, body_at, _) = head_of(path).ok()?;
            if head.label.what == What::Record { return None; }
            let (first, squeezed, long) = *head.here.first()?;
            if head.order.first() != Some(&first) { return None; }
            let mut file = File::open(path).ok()?;
            file.seek(SeekFrom::Start(body_at)).ok()?;
            let mut bytes = vec![0u8; squeezed as usize];
            file.read_exact(&mut bytes).ok()?;
            lz4_flex::block::decompress(&bytes, long as usize).ok()?.first_chunk::<4>().copied()
        })
    }

    fn lock(&self) -> MutexGuard<'_, Inside> { self.inside.lock().unwrap_or_else(|e| e.into_inner()) }

    pub fn labels(&self) -> Vec<Label> { self.lock().files.values().filter_map(|f| f.label).collect() }
    pub fn has(&self, label: &Label) -> bool { self.lock().files.values().any(|f| f.label.as_ref() == Some(label)) }
    /// Bytes on the disc.
    pub fn room(&self) -> u64 { self.lock().files.values().map(|f| f.bytes).sum() }

    /// Puts something on the heap. Only one thread may do this, and the throwing away.
    pub fn put(&self, label: Label, bytes: &[u8]) -> io::Result<()> {
        if self.has(&label) { return Ok(()); }
        let cuts = cut(bytes);
        let order: Vec<Piece> = cuts.iter().map(|r| piece_of(&bytes[r.clone()])).collect();
        let mut seen = BTreeSet::new();
        let new: Vec<usize> = {
            let inside = self.lock();
            (0..order.len()).filter(|&i| !inside.places.contains_key(&order[i]) && seen.insert(order[i])).collect()
        };
        let squeezed: Vec<Vec<u8>> = new.iter().map(|&i| lz4_flex::block::compress(&bytes[cuts[i].clone()])).collect();
        let head = Head {
            version: version().to_string(),
            label,
            mark: fingerprint(bytes),
            long: bytes.len() as u64,
            here: new.iter().zip(&squeezed).map(|(&i, s)| (order[i], s.len() as u32, cuts[i].len() as u32)).collect(),
            order,
        };
        let number = { let mut inside = self.lock(); inside.next += 1; inside.next };
        let path = self.folder.join(format!("{number:06}-{}.kept", name_of(&label)));
        let written = to_bytes(&head);
        whole(&path, |to| {
            to.write_all(&MAGIC)?;
            to.write_all(&(written.len() as u32).to_le_bytes())?;
            to.write_all(&written)?;
            squeezed.iter().try_for_each(|s| to.write_all(s))
        })?;
        let body_at = MAGIC.len() as u64 + 4 + written.len() as u64;
        let bytes = body_at + squeezed.iter().map(|s| s.len() as u64).sum::<u64>();
        self.lock().enter(path, head, body_at, bytes, true);
        Ok(())
    }

    pub fn get(&self, label: &Label) -> Result<Vec<u8>, Unreadable> {
        // Only where everything lies is looked up under the lock; the disc is read without. So
        // a piece can be gathered into another file in the meantime, and is looked for again.
        let mut lies = self.lies(label)?;
        loop {
            let why = match put_together(label, &lies) {
                Ok(bytes) => return Ok(bytes),
                Err(why) => why,
            };
            let now = self.lies(label)?;
            if now == lies { return Err(why); }
            lies = now;
        }
    }

    fn lies(&self, label: &Label) -> Result<Lies, Unreadable> {
        let inside = self.lock();
        let kept = inside.files.values().find(|f| f.label.as_ref() == Some(label)).ok_or_else(|| Unreadable(format!("{} was never kept", name_of(label))))?;
        let places: Option<Vec<Place>> = kept.order.iter().map(|p| inside.places.get(p).copied()).collect();
        let places = places.ok_or_else(|| cannot(&kept.path, "a piece is missing"))?;
        let files = places.iter().map(|p| p.file).collect::<BTreeSet<u32>>().into_iter().filter_map(|n| inside.files.get(&n).map(|f| (n, (f.path.clone(), f.body_at)))).collect();
        Ok(Lies { path: kept.path.clone(), long: kept.long, mark: kept.mark, places, files })
    }

    /// Throws away whatever is not to stay, and every remnant that nothing needs any more. Only
    /// the thread that puts may do this.
    pub fn only(&self, stays: impl Fn(&Label) -> bool) -> io::Result<()> {
        let _files = self.files_stay.lock().unwrap_or_else(|e| e.into_inner());
        {
            let mut inside = self.lock();
            let mut any = false;
            for f in inside.files.values_mut() {
                if f.label.as_ref().is_some_and(|l| !stays(l)) {
                    f.label = None;
                    any = true;
                    let rest = f.path.with_extension("rest");
                    if fs::rename(&f.path, &rest).is_ok() { f.path = rest; }
                }
            }
            if !any { return Ok(()); }
            inside.sweep();
        }
        self.gather()
    }

    /// Writes what is still needed of the emptiest remnants into one new file, and throws them
    /// away. Nothing is written twice before as much again has become free.
    fn gather(&self) -> io::Result<()> {
        let (moves, from, label) = {
            let inside = self.lock();
            let needed = inside.needed();
            let mut moves: Vec<(Piece, Place)> = Vec::new();
            let mut from: BTreeMap<u32, (PathBuf, u64)> = BTreeMap::new();
            let mut label = None;
            for (&number, f) in inside.files.iter().filter(|(_, f)| f.label.is_none()) {
                let lives: Vec<(Piece, Place)> = f.here.iter().filter(|p| needed.contains(p)).filter_map(|p| inside.places.get(p).filter(|at| at.file == number).map(|at| (*p, *at))).collect();
                if lives.is_empty() || 2 * lives.iter().map(|(_, at)| at.squeezed as u64).sum::<u64>() > f.bytes { continue; }
                moves.extend(lives);
                from.insert(number, (f.path.clone(), f.body_at));
                label = Some(f.was);
            }
            (moves, from, label)
        };
        let Some(label) = label else { return Ok(()) };
        let head = Head {
            version: version().to_string(),
            label,
            mark: 0,
            long: 0,
            order: Vec::new(),
            here: moves.iter().map(|(p, at)| (*p, at.squeezed, at.long)).collect(),
        };
        let number = { let mut inside = self.lock(); inside.next += 1; inside.next };
        let path = self.folder.join(format!("{number:06}-gathered.rest"));
        let written = to_bytes(&head);
        whole(&path, |to| {
            to.write_all(&MAGIC)?;
            to.write_all(&(written.len() as u32).to_le_bytes())?;
            to.write_all(&written)?;
            let mut open: Option<(u32, File, u64)> = None;
            let mut squeezed = Vec::new();
            // They come file by file, in the order of the files.
            for (_, at) in &moves {
                if open.as_ref().is_none_or(|o| o.0 != at.file) {
                    let (path, body_at) = from.get(&at.file).ok_or(io::ErrorKind::NotFound)?;
                    open = Some((at.file, File::open(path)?, *body_at));
                }
                let Some((_, file, body_at)) = &mut open else { continue };
                squeezed.resize(at.squeezed as usize, 0);
                file.seek(SeekFrom::Start(*body_at + at.at))?;
                file.read_exact(&mut squeezed)?;
                to.write_all(&squeezed)?;
            }
            Ok(())
        })?;
        let body_at = MAGIC.len() as u64 + 4 + written.len() as u64;
        let bytes = body_at + moves.iter().map(|(_, at)| at.squeezed as u64).sum::<u64>();
        let mut inside = self.lock();
        for (p, _) in &moves { inside.places.remove(p); }
        inside.enter(path, head, body_at, bytes, false);
        inside.sweep();
        Ok(())
    }

    /// Puts every file into another folder as well. They never change, so where the disc
    /// allows it both folders share the same bytes.
    pub fn copy_to(&self, folder: &Path) -> io::Result<()> {
        fs::create_dir_all(folder)?;
        let _files = self.files_stay.lock().unwrap_or_else(|e| e.into_inner());
        let paths: Vec<PathBuf> = self.lock().files.values().map(|f| f.path.clone()).collect();
        for from in paths {
            let Some(name) = from.file_name() else { continue };
            match share(&from, &folder.join(name)) {
                Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
                _ => {}
            }
        }
        Ok(())
    }
}

/// Reads all pieces of a kept thing and lays them one behind the other.
fn put_together(label: &Label, lies: &Lies) -> Result<Vec<u8>, Unreadable> {
    let mut open: BTreeMap<u32, (File, u64)> = BTreeMap::new();
    for (n, (path, body_at)) in &lies.files { open.insert(*n, (File::open(path).map_err(|e| cannot(path, e))?, *body_at)); }
    let mut out = vec![0u8; lies.long as usize];
    let mut rest = &mut out[..];
    let mut squeezed = Vec::new();
    for p in &lies.places {
        let path = lies.files.get(&p.file).map_or(lies.path.as_path(), |f| f.0.as_path());
        let (file, body_at) = open.get_mut(&p.file).ok_or_else(|| cannot(path, "a piece is missing"))?;
        squeezed.resize(p.squeezed as usize, 0);
        file.seek(SeekFrom::Start(*body_at + p.at)).and_then(|_| file.read_exact(&mut squeezed)).map_err(|e| cannot(path, e))?;
        let (to, after) = std::mem::take(&mut rest).split_at_mut_checked(p.long as usize).ok_or_else(|| cannot(path, "damaged"))?;
        rest = after;
        let n = lz4_flex::block::decompress_into(&squeezed, to).map_err(|e| cannot(path, e))?;
        if n != to.len() { return Err(cannot(path, "damaged")); }
    }
    if !rest.is_empty() || fingerprint(&out) != lies.mark { return Err(Unreadable(format!("{} did not come back as it was", name_of(label)))); }
    Ok(out)
}

/// The same file under a second name, or a copy where that cannot be done.
pub(crate) fn share(from: &Path, to: &Path) -> io::Result<()> {
    if fs::exists(to)? { return Ok(()); }
    fs::hard_link(from, to).or_else(|_| fs::copy(from, to).map(|_| ()))
}

impl Inside {
    /// Every piece of what has not been thrown away.
    fn needed(&self) -> BTreeSet<Piece> { self.files.values().filter(|f| f.label.is_some()).flat_map(|f| f.order.iter().copied()).collect() }

    /// Throws away the remnants out of which nothing is needed.
    fn sweep(&mut self) {
        let needed = self.needed();
        let Inside { files, places, .. } = self;
        files.retain(|number, f| {
            let has = |p: &Piece| needed.contains(p) && places.get(p).is_some_and(|at| at.file == *number);
            let stays = f.label.is_some() || f.here.iter().any(has) || fs::remove_file(&f.path).is_err();
            if !stays {
                for p in &f.here {
                    if places.get(p).is_some_and(|at| at.file == *number) { places.remove(p); }
                }
            }
            stays
        });
    }

    fn enter(&mut self, path: PathBuf, head: Head, body_at: u64, bytes: u64, kept: bool) {
        let number = path.file_name().and_then(|n| n.to_str()).and_then(|n| n.get(..6)).and_then(|n| n.parse().ok()).unwrap_or(self.next + 1);
        self.next = self.next.max(number);
        let mut at = 0u64;
        for (piece, squeezed, long) in &head.here {
            self.places.entry(*piece).or_insert(Place { file: number, at, squeezed: *squeezed, long: *long });
            at += *squeezed as u64;
        }
        let here = head.here.iter().map(|h| h.0).collect();
        let label = kept.then_some(head.label);
        self.files.insert(number, Kept { path, label, was: head.label, mark: head.mark, long: head.long, order: head.order, here, body_at, bytes });
    }
}

fn name_of(l: &Label) -> String {
    let what = match l.what { What::Year => "year", What::Left => "left", What::Record => "record" };
    let d = l.lived.date();
    format!("{what}-{}-{:04}-{:02}-{:02}", l.history.0, d.year, d.month.0 + 1, d.day)
}

fn head_of(path: &Path) -> Result<(Head, u64, u64), Unreadable> {
    let mut file = File::open(path).map_err(|e| cannot(path, e))?;
    let bytes = file.metadata().map_err(|e| cannot(path, e))?.len();
    let mut start = [0u8; 12];
    file.read_exact(&mut start).map_err(|e| cannot(path, e))?;
    let long = u32::from_le_bytes([start[8], start[9], start[10], start[11]]);
    if start[..8] != MAGIC || long > LONGEST_HEAD { return Err(cannot(path, "not a file of this game")); }
    let mut head = vec![0u8; long as usize];
    file.read_exact(&mut head).map_err(|e| cannot(path, e))?;
    let head: Head = from_bytes(&head).map_err(|e| cannot(path, e.0))?;
    let body_at = 12 + long as u64;
    let body: u64 = head.here.iter().map(|h| h.1 as u64).sum();
    if body_at + body != bytes { return Err(cannot(path, "cut short")); }
    Ok((head, body_at, bytes))
}

/// A number of its own for each of the 256 bytes.
static GEAR: [u64; 256] = {
    let mut gear = [0u64; 256];
    let mut i = 0;
    while i < 256 {
        gear[i] = key_of("where to cut").and(i as u64).0;
        i += 1;
    }
    gear
};

/// Where a run of bytes is cut. What decides is the last 64 bytes before the cut.
fn cut(bytes: &[u8]) -> Vec<Range<usize>> {
    let mut out = Vec::with_capacity(bytes.len() / (LEAST * 4) + 1);
    let mut from = 0;
    while from < bytes.len() {
        let end = (from + MOST).min(bytes.len());
        let mut at = (from + LEAST).min(end);
        let mut h = 0u64;
        for b in &bytes[at.saturating_sub(64).max(from)..at] { h = (h << 1).wrapping_add(GEAR[*b as usize]); }
        while at < end {
            h = (h << 1).wrapping_add(GEAR[bytes[at] as usize]);
            at += 1;
            if h >> (64 - ZEROS) == 0 { break; }
        }
        out.push(from..at);
        from = at;
    }
    out
}

fn piece_of(bytes: &[u8]) -> Piece {
    let mut h = 0xa076_1d64_78bd_642f ^ bytes.len() as u64;
    let mut eights = bytes.chunks_exact(8);
    for c in &mut eights {
        let v = c.iter().rev().fold(0u64, |v, b| (v << 8) | *b as u64);
        h = (h.rotate_left(23) ^ v).wrapping_mul(0x9fb2_1c65_1e98_df25);
    }
    for b in eights.remainder() { h = (h.rotate_left(5) ^ *b as u64).wrapping_mul(0x9fb2_1c65_1e98_df25); }
    Piece(fingerprint(bytes), h ^ (h >> 32))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Something that changes a little every day, kept every day, of which only every tenth
    /// stays: what is gone gives its room back, and what stays comes back as it was.
    #[test]
    fn what_is_thrown_away_gives_its_room_back() {
        let folder = std::env::temp_dir().join(format!("isolated-state-smoke-heap-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let label = |day: i32| Label { what: What::Year, history: HistoryId(0), course: 1, lived: Day(day) };
        let noise = |n: u64, much: u64| (0..much / 8).flat_map(move |i| key_of("noise").and(n).and(i).0.to_le_bytes());
        let mut now: Vec<u8> = noise(0, 8 << 20).collect();
        let mut kept: BTreeMap<i32, Vec<u8>> = BTreeMap::new();
        let mut heap = Heap::open(folder.clone());
        for day in 1..=60 {
            let at = key_of("where").and(day as u64).0 as usize % (now.len() - (1 << 20));
            now.splice(at..at + (1 << 20), noise(day as u64, 1 << 20));
            heap.put(label(day), &now).unwrap();
            kept.insert(day, now.clone());
            kept.retain(|&d, _| d == day || d % 10 == 0);
            heap.only(|l| kept.contains_key(&l.lived.0)).unwrap();
            if day % 7 == 0 { heap = Heap::open(folder.clone()); }
            for (&d, was) in &kept { assert!(heap.get(&label(d)).unwrap() == *was, "day {d} on day {day}"); }
            let needed: u64 = { let inside = heap.lock(); let needed = inside.needed(); inside.places.iter().filter(|(p, _)| needed.contains(p)).map(|(_, at)| at.squeezed as u64).sum() };
            assert!(heap.room() < 2 * needed + (1 << 20), "{} bytes on day {day}, of which {needed} are needed", heap.room());
        }
        let on_disc: u64 = fs::read_dir(&folder).unwrap().map(|e| e.unwrap().metadata().unwrap().len()).sum();
        assert_eq!(on_disc, heap.room());
        fs::remove_dir_all(&folder).unwrap();
    }
}
