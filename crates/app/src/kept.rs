//! The settings on disc: one plain file that a person can read and mend.

use screens::Settings;
use std::path::{Path, PathBuf};
use toml::{Table, Value};

fn file(folder: &Path) -> PathBuf { folder.join("settings.toml") }

/// The kept settings, or the usual ones. Whatever a newer version has added is at its
/// usual value; a file that cannot be read is laid aside and not thrown away. The second
/// half says what went wrong, for the log.
pub fn fetch(folder: &Path) -> (Settings, Option<String>) {
    let usual = |trouble| (Settings::default(), trouble);
    let path = file(folder);
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return usual(None),
        Err(e) => return usual(Some(format!("{} cannot be read: {e}", path.display()))),
    };
    match over_the_usual(&text) {
        Ok(settings) => (settings, None),
        Err(why) => {
            let aside = folder.join("settings.unreadable.toml");
            let _ = std::fs::rename(&path, &aside);
            usual(Some(format!("the settings could not be read and lie in {} now: {why}", aside.display())))
        }
    }
}

fn over_the_usual(text: &str) -> Result<Settings, String> {
    let mine: Table = text.parse().map_err(|e: toml::de::Error| e.to_string())?;
    let mut all = Table::try_from(Settings::default()).map_err(|e| e.to_string())?;
    lay_over(&mut all, mine);
    let mut settings: Settings = all.try_into().map_err(|e: toml::de::Error| e.to_string())?;
    // A file written by hand can hold anything.
    settings.hills = held(settings.hills, 1.0, 3.0);
    settings.text = held(settings.text, 0.5, 2.0);
    settings.at_most = settings.at_most.filter(|n| *n > 0);
    Ok(settings)
}

fn held(x: f32, lo: f32, hi: f32) -> f32 { if x.is_finite() { x.clamp(lo, hi) } else { lo } }

fn lay_over(all: &mut Table, mine: Table) {
    for (key, value) in mine {
        match (all.get_mut(&key), value) {
            (Some(Value::Table(under)), Value::Table(over)) => lay_over(under, over),
            (_, value) => { all.insert(key, value); }
        }
    }
}

/// Written beside and then put in place, so that a computer that stops in the middle
/// leaves the old ones.
pub fn keep(folder: &Path, settings: &Settings) -> Result<(), String> {
    let mut all = Table::try_from(settings).map_err(|e| e.to_string())?;
    // "As many as the screen shows" has no number, and what is not in the file comes back at
    // its usual value. So it is written as nought.
    all.entry("at_most").or_insert(Value::Integer(0));
    short(&mut all);
    let text = toml::to_string_pretty(&all).map_err(|e| e.to_string())?;
    let (path, part) = (file(folder), folder.join("settings.part"));
    std::fs::create_dir_all(folder).and_then(|_| std::fs::write(&part, text)).and_then(|_| std::fs::rename(&part, &path)).map_err(|e| format!("{} cannot be written: {e}", path.display()))
}

/// 0.7 and not 0.699999988: somebody may read this.
fn short(table: &mut Table) {
    for (_, value) in table.iter_mut() {
        match value {
            Value::Float(x) => *x = (*x * 1000.0).round() / 1000.0,
            Value::Table(under) => short(under),
            _ => {}
        }
    }
}

pub fn same(a: &Settings, b: &Settings) -> bool {
    a.language == b.language
        && a.full_screen == b.full_screen
        && a.quality == b.quality
        && a.at_most == b.at_most
        && a.hills == b.hills
        && a.text == b.text
        && a.loud == b.loud
        && a.news == b.news
        && a.keys == b.keys
}
