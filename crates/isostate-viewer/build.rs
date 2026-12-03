//! Tells the viewer which commit and branch it was built from, so that a note
//! typed at the window (src/note.rs) can say which build it was seen in, and
//! the game can name its build (`build_line`). It asks git
//! and nothing else; with no git to ask the commit is "unknown". It runs again
//! when a commit is made or checked out, and when the viewer's sources change,
//! so the words "with changes not committed" say how things stood at the last
//! build of the viewer.
//!
//! On Windows it also gives the program its icon, `assets/icon.ico` (see
//! `icon` below and src/window_icon.rs).

use std::process::Command;

fn git(args: &[&str]) -> Option<String> {
    let out = Command::new("git").args(args).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn main() {
    let commit = git(&["rev-parse", "--short=12", "HEAD"]).filter(|c| !c.is_empty());
    let changed = commit.is_some() && git(&["status", "--porcelain", "--untracked-files=no"]).is_some_and(|s| !s.is_empty());
    let said = match commit {
        Some(c) if changed => format!("{c}, with changes not committed"),
        Some(c) => c,
        None => "unknown".to_string(),
    };
    println!("cargo:rustc-env=ISOSTATE_COMMIT={said}");
    // the branch it was built from ("HEAD" when none is checked out), for the line naming the build
    let branch = git(&["rev-parse", "--abbrev-ref", "HEAD"]).filter(|b| !b.is_empty()).unwrap_or_else(|| "unknown".to_string());
    println!("cargo:rustc-env=ISOSTATE_BRANCH={branch}");
    for path in ["HEAD", "logs/HEAD"] {
        if let Some(p) = git(&["rev-parse", "--git-path", path]).filter(|p| !p.is_empty()) {
            println!("cargo:rerun-if-changed={p}");
        }
    }
    println!("cargo:rerun-if-changed=src");
    println!("cargo:rerun-if-changed=build.rs");
    icon();
}

/// The number the program's icon goes by among its resources; src/window_icon.rs
/// loads it by the same number.
const ICON_GROUP: u16 = 1;
const RT_ICON: u16 = 3;
const RT_GROUP_ICON: u16 = 14;

/// The program's icon on Windows: `assets/icon.ico` written out as a compiled
/// resource file (.res) and handed to the linker, which takes a .res as it
/// takes an object file. Explorer, a shortcut and a button pinned to the
/// taskbar show the first icon in a program's resources. Nothing is asked of
/// the Windows SDK and nothing is added to the dependencies: the .res is
/// written here from the .ico's own bytes. Only the MSVC linker is given it;
/// elsewhere (Linux, a Mac, the GNU toolchain) the program has no icon, as before.
fn icon() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    let var = |name: &str| std::env::var(name).unwrap_or_default();
    if var("CARGO_CFG_TARGET_OS") != "windows" || var("CARGO_CFG_TARGET_ENV") != "msvc" {
        return;
    }
    let path = std::path::Path::new(&var("CARGO_MANIFEST_DIR")).join("assets").join("icon.ico");
    let ico = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let res = res_of_ico(&ico).unwrap_or_else(|| panic!("{} is not an icon file", path.display()));
    let out = std::path::Path::new(&var("OUT_DIR")).join("icon.res");
    std::fs::write(&out, res).unwrap_or_else(|e| panic!("{}: {e}", out.display()));
    println!("cargo:rustc-link-arg-bins={}", out.display());
}

/// A .res holding an .ico: each of its pictures as an icon numbered from 1,
/// and the group that lists them, numbered `ICON_GROUP`. The group's entries
/// are the .ico's own, with the picture's number in place of where the .ico
/// kept it. None if the bytes are not an .ico.
fn res_of_ico(ico: &[u8]) -> Option<Vec<u8>> {
    let u16_at = |i: usize| Some(u16::from_le_bytes(ico.get(i..i + 2)?.try_into().ok()?));
    let u32_at = |i: usize| Some(u32::from_le_bytes(ico.get(i..i + 4)?.try_into().ok()?));
    if u16_at(0)? != 0 || u16_at(2)? != 1 {
        return None;
    }
    let count = u16_at(4)?;
    // a .res begins with an empty entry, which says what kind of file it is
    let mut res = Vec::new();
    res.extend(0u32.to_le_bytes());
    res.extend(32u32.to_le_bytes());
    res.extend([0xFF, 0xFF, 0, 0, 0xFF, 0xFF, 0, 0]);
    res.extend([0; 16]);
    let mut group = Vec::new();
    group.extend([0u16, 1, count].iter().flat_map(|v| v.to_le_bytes()));
    for k in 0..count {
        let at = 6 + 16 * k as usize;
        let (size, offset) = (u32_at(at + 8)? as usize, u32_at(at + 12)? as usize);
        let picture = ico.get(offset..offset.checked_add(size)?)?;
        push_resource(&mut res, RT_ICON, k + 1, picture);
        // width, height, colours, a zero, planes, bits a pixel, bytes; then its number
        group.extend_from_slice(ico.get(at..at + 12)?);
        group.extend((k + 1).to_le_bytes());
    }
    push_resource(&mut res, RT_GROUP_ICON, ICON_GROUP, &group);
    Some(res)
}

/// One resource in a .res: its header (its kind and number as numbers, in no
/// language in particular), its bytes, and zeros to the next four-byte boundary.
fn push_resource(res: &mut Vec<u8>, kind: u16, number: u16, data: &[u8]) {
    res.extend((data.len() as u32).to_le_bytes());
    res.extend(32u32.to_le_bytes());
    res.extend([0xFF, 0xFF]);
    res.extend(kind.to_le_bytes());
    res.extend([0xFF, 0xFF]);
    res.extend(number.to_le_bytes());
    res.extend(0u32.to_le_bytes()); // data version
    res.extend(0x1010u16.to_le_bytes()); // movable and discardable, as rc writes an icon
    res.extend(0u16.to_le_bytes()); // language: neutral
    res.extend(0u32.to_le_bytes()); // version
    res.extend(0u32.to_le_bytes()); // characteristics
    res.extend_from_slice(data);
    while res.len() % 4 != 0 {
        res.push(0);
    }
}
