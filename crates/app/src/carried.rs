//! The words the game carries inside itself, put here by `build.rs`; those that somebody has
//! put into another language, in files beside the kept games; and the folder in which recorded
//! sounds would lie.
//!
//! ```text
//! languages/Deutsch.toml    "start.continue" = "Weiter", one line for each phrase
//! ```

use screens::{Tongue, Tongues};
use std::path::{Path, PathBuf};
use ui::Words;

/// Language, file, text; sorted.
static WORDS: &[(&str, &str, &str)] = &include!(concat!(env!("OUT_DIR"), "/words.rs"));

/// Every phrase is written in this one first.
const FIRST: &str = "en";

pub fn languages() -> Vec<&'static str> {
    let mut all: Vec<&str> = WORDS.iter().map(|w| w.0).collect();
    all.dedup();
    all
}

/// The words of a language. What nobody has put into it yet stands there in English.
pub fn words(language: &str) -> Result<Words, String> {
    let of = |l: &str| -> Vec<(String, String)> { WORDS.iter().filter(|w| w.0 == l).map(|w| (format!("{}/{}", w.0, w.1), w.2.to_string())).collect() };
    let mut texts = of(FIRST);
    // The later of two phrases with one key is the one that counts.
    if language != FIRST { texts.extend(of(language)); }
    Words::load(&texts, language)
}

/// The words of a language, carried or in a file of the player's own.
pub fn words_of(language: &str, folder: &Path) -> Result<Words, String> {
    if languages().contains(&language) { return words(language); }
    let file = folder.join("languages").join(format!("{language}.toml"));
    let text = std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
    // A program for plain text may put a mark before the first letter that is no letter.
    let text = text.trim_start_matches('\u{feff}').to_string();
    let mine = Words::load(&[(file.display().to_string(), text)], language)?;
    Ok(words(FIRST)?.over(mine))
}

/// Every language there is: those the game carries, by the name each gives itself, and the
/// files, by theirs.
pub fn tongues(folder: &Path) -> Vec<Tongue> {
    let own = languages().into_iter().map(|key| {
        let name = words(key).ok().and_then(|w| w.find("language.name").map(str::to_string));
        Tongue { key: key.to_string(), name: name.unwrap_or_else(|| key.to_string()) }
    });
    let mut files: Vec<String> = std::fs::read_dir(folder.join("languages"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "toml"))
        .filter_map(|p| Some(p.file_stem()?.to_str()?.to_string()))
        .filter(|name| !languages().contains(&name.as_str()))
        .collect();
    files.sort();
    own.chain(files.into_iter().map(|name| Tongue { key: name.clone(), name })).collect()
}

/// Every phrase in English, one to a line, in a new file that takes no other's place.
pub fn write_words(folder: &Path) -> Result<PathBuf, String> {
    let folder = folder.join("languages");
    std::fs::create_dir_all(&folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    let named = |n: u32| folder.join(if n == 1 { "New language.toml".to_string() } else { format!("New language {n}.toml") });
    let file = (1..).map(named).find(|p| !p.exists()).ok_or("the folder is full")?;
    let head = "# Every phrase of Isolated State. Write your own words behind the equals signs, between the\n\
                # quotation marks. {0} and {1} are where a name or a number goes. Lines that you leave out\n\
                # are shown in English. Give the file the name of your language and pick it in the settings.\n\n";
    std::fs::write(&file, format!("{head}{}", words(FIRST)?.written())).map_err(|e| format!("{}: {e}", file.display()))?;
    Ok(file)
}

/// The same for the screens, which ask when somebody opens the settings.
pub const TONGUES: Tongues = Tongues { all: tongues, words: words_of, write: write_words };

/// Where recorded sounds would lie: beside the program, or in the project while it is being
/// worked on. There are none, and the folder need not be there: every sound is put together
/// by rules when it is first wanted, and one that is recorded later takes its place.
pub fn sounds() -> PathBuf {
    let program = std::env::current_exe().ok();
    let beside = program.as_ref().and_then(|p| p.parent()).map(|f| f.join("sounds"));
    let in_project = program.iter().flat_map(|p| p.ancestors()).map(|f| f.join("assets").join("sounds"));
    beside.iter().cloned().chain(in_project).find(|f| f.is_dir()).or(beside).unwrap_or_else(|| PathBuf::from("sounds"))
}
