//! One file: a short head that can be read alone, and a body squeezed small. A file is
//! written beside the old one and then put in its place, so that a computer that stops in
//! the middle leaves the old one whole.

use base::keep::{Unreadable, fingerprint, from_bytes, to_bytes};
use rayon::prelude::*;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::{self, BufWriter, Read, Write};
use std::path::{Path, PathBuf};

const MAGIC: [u8; 8] = *b"ISOSTATE";
/// Squeezed and let out again in blocks of this size, several at once.
const BLOCK: usize = 4 << 20;
/// No head is longer. A number above it means that this is some other file.
const LONGEST_HEAD: u32 = 1 << 28;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Kind { Planet, Game, Facts, Ground }

/// The version of this program, for what it writes.
pub(crate) fn version() -> &'static str { env!("CARGO_PKG_VERSION") }

/// The first version whose files this program can read. Whoever changes what a game keeps, in whatever crate, sets it to the version that he makes (and `world::kept::FORM` one higher): what was
/// written in another form would be read as nonsense. The mends of 31 December 2026 changed what is kept (form 76) and what an order holds.
///
/// Until 30 December 2026 a program read only files of its own version, though nothing in them had changed, and whoever took a new one lost his game.
const READS_FROM: [u32; 3] = [0, 18, 40];

/// Can this program read what that version has written? Nothing of a later one: what it kept nobody here knows.
pub(crate) fn reads(written_by: &str) -> bool {
    let number = |v: &str| { let mut n = v.split('.').map(|n| n.parse::<u32>().ok()); Some([n.next()??, n.next()??, n.next()??]) };
    written_by == version() || number(written_by).zip(number(version())).is_some_and(|(that, own)| (READS_FROM..=own).contains(&that))
}

#[derive(Serialize, Deserialize)]
struct Cover {
    version: String,
    kind: Kind,
    /// What the body is known by, and its length before it was squeezed.
    mark: u64,
    long: u64,
    blocks: Vec<u32>,
    head: Vec<u8>,
}

pub(crate) fn cannot(path: &Path, why: impl std::fmt::Display) -> Unreadable { Unreadable(format!("{}: {why}", path.display())) }

/// Writes a file whole or not at all.
pub(crate) fn whole(path: &Path, write: impl FnOnce(&mut BufWriter<File>) -> io::Result<()>) -> io::Result<()> {
    if let Some(folder) = path.parent() { fs::create_dir_all(folder)?; }
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(".part");
    let beside: PathBuf = path.with_file_name(name);
    let written = (|| {
        let mut to = BufWriter::with_capacity(1 << 20, File::create(&beside)?);
        write(&mut to)?;
        to.flush()?;
        to.get_ref().sync_all()
    })();
    match written.and_then(|_| fs::rename(&beside, path)) {
        Ok(()) => Ok(()),
        Err(e) => {
            let _ = fs::remove_file(&beside);
            Err(e)
        }
    }
}

/// Gives back what the body is known by.
pub(crate) fn write<H: Serialize>(path: &Path, kind: Kind, head: &H, body: &[u8]) -> io::Result<u64> {
    let blocks: Vec<Vec<u8>> = body.par_chunks(BLOCK).map(lz4_flex::block::compress).collect();
    let cover = Cover {
        version: version().to_string(),
        kind,
        mark: fingerprint(body),
        long: body.len() as u64,
        blocks: blocks.iter().map(|b| b.len() as u32).collect(),
        head: to_bytes(head),
    };
    let mark = cover.mark;
    let cover = to_bytes(&cover);
    whole(path, |to| {
        to.write_all(&MAGIC)?;
        to.write_all(&(cover.len() as u32).to_le_bytes())?;
        to.write_all(&cover)?;
        blocks.iter().try_for_each(|b| to.write_all(b))
    })?;
    Ok(mark)
}

fn open(path: &Path, kind: Kind) -> Result<(File, Cover), Unreadable> {
    let mut file = File::open(path).map_err(|e| cannot(path, e))?;
    let mut start = [0u8; 12];
    file.read_exact(&mut start).map_err(|e| cannot(path, e))?;
    let long = u32::from_le_bytes([start[8], start[9], start[10], start[11]]);
    if start[..8] != MAGIC || long > LONGEST_HEAD { return Err(cannot(path, "not a file of this game")); }
    let mut cover = vec![0u8; long as usize];
    file.read_exact(&mut cover).map_err(|e| cannot(path, e))?;
    let cover: Cover = from_bytes(&cover).map_err(|e| cannot(path, e.0))?;
    if cover.kind != kind { return Err(cannot(path, "another kind of file")); }
    if !reads(&cover.version) { return Err(cannot(path, format!("kept by version {} of the game", cover.version))); }
    Ok((file, cover))
}

/// Which version of the game wrote a file. None if it is no file of this game, or one so old
/// that not even that can be read.
pub(crate) fn written_by(path: &Path) -> Option<String> {
    let mut file = File::open(path).ok()?;
    let mut start = [0u8; 12];
    file.read_exact(&mut start).ok()?;
    let long = u32::from_le_bytes([start[8], start[9], start[10], start[11]]);
    if start[..8] != MAGIC || long > LONGEST_HEAD { return None; }
    let mut cover = vec![0u8; long as usize];
    file.read_exact(&mut cover).ok()?;
    from_bytes::<Cover>(&cover).ok().map(|c| c.version)
}

/// Only the head, and what the body is known by. Quick, however long the body.
pub(crate) fn head<H: DeserializeOwned>(path: &Path, kind: Kind) -> Result<(H, u64), Unreadable> {
    let (_, cover) = open(path, kind)?;
    Ok((from_bytes(&cover.head).map_err(|e| cannot(path, e.0))?, cover.mark))
}

pub(crate) fn read<H: DeserializeOwned>(path: &Path, kind: Kind) -> Result<(H, Vec<u8>), Unreadable> {
    let (mut file, cover) = open(path, kind)?;
    let mut squeezed = Vec::new();
    file.read_to_end(&mut squeezed).map_err(|e| cannot(path, e))?;
    let long = cover.long as usize;
    let mut parts: Vec<&[u8]> = Vec::with_capacity(cover.blocks.len());
    let mut rest = &squeezed[..];
    for b in &cover.blocks {
        let (part, after) = rest.split_at_checked(*b as usize).ok_or_else(|| cannot(path, "cut short"))?;
        parts.push(part);
        rest = after;
    }
    if parts.len() != long.div_ceil(BLOCK) { return Err(cannot(path, "cut short")); }
    let mut body = vec![0u8; long];
    body.par_chunks_mut(BLOCK)
        .zip(parts.par_iter())
        .try_for_each(|(to, part)| match lz4_flex::block::decompress_into(part, to) {
            Ok(n) if n == to.len() => Ok(()),
            Ok(_) => Err("damaged".to_string()),
            Err(e) => Err(e.to_string()),
        })
        .map_err(|e| cannot(path, e))?;
    if fingerprint(&body) != cover.mark { return Err(cannot(path, "damaged")); }
    Ok((from_bytes(&cover.head).map_err(|e| cannot(path, e.0))?, body))
}
