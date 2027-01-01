//! Every word the player reads, found by its key, in one language at a time.
//!
//! A phrase holds places for its arguments:
//!
//! | In the phrase | What stands there |
//! |---|---|
//! | `{0}` | the first argument, written in full |
//! | `{0:short}` | short: "£867k", "1861" for a day |
//! | `{0:bare}` | a number without its unit |
//! | `{0:low}`, `{0:cap}` | with a small or a large first letter |
//! | `{0\|person\|people}` | the word that goes with so many |
//! | `[{0} bridges hurt. ]` | nothing at all, where its first argument is nought or was not given |
//!
//! Three things are put right by themselves, as far as the language's own file asks for it.
//! A common noun loses its capital inside a sentence ("opened, making Wheat" becomes
//! "making wheat"), a word after the number one stands in the singular if the file has
//! a line `one.<word>`, and "a" before a name that begins with a vowel becomes "an".

use base::*;
use std::borrow::Cow;
use std::collections::BTreeMap;

/// The files under `words/<language>/`, read into one list: `good.wheat`, `news.head.…`,
/// `tip.price`. A phrase holds places for its arguments: `{0} founded`, `{1:short}`.
#[derive(Clone, Debug, Default)]
pub struct Words { pub language: String, pub(crate) all: BTreeMap<String, String> }

/// Whoever can say what a town, a works or a good is called. `screens` does.
pub trait Named {
    fn name(&self, arg: &Arg) -> Option<String>;
}

/// Knows nobody's name. For phrases in which none occurs.
pub struct Nameless;
impl Named for Nameless {
    fn name(&self, _: &Arg) -> Option<String> { None }
}

const MONTHS: [&str; 12] = [
    "month.january", "month.february", "month.march", "month.april", "month.may", "month.june",
    "month.july", "month.august", "month.september", "month.october", "month.november", "month.december",
];

/// Signs that no text of ours has: before a key, between it and its phrase, and after that.
const OPENS: char = '\u{E000}';
const SAYS: char = '\u{E001}';
const ENDS: char = '\u{E002}';
/// Where the text itself begins, behind the keys of marked phrases.
fn after_marks(text: &str) -> usize {
    let mut at = 0;
    while text[at..].starts_with(OPENS) && let Some(n) = text[at..].find(SAYS) { at += n + SAYS.len_utf8(); }
    at
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Way { Full, Short, Bare, Low, Cap }

impl Words {
    /// Each text is the name of its file and what stands in it.
    pub fn load(texts: &[(String, String)], language: &str) -> Result<Words, String> {
        let mut all = BTreeMap::new();
        for (file, text) in texts {
            let table: toml::Table = text.parse().map_err(|e| format!("{file}: {e}"))?;
            gather("", &table, &mut all);
        }
        Ok(Words { language: language.to_string(), all })
    }

    /// Lays the phrases of another language over these. What it does not have stays as it is.
    pub fn over(mut self, mine: Words) -> Words {
        self.all.extend(mine.all);
        self.language = mine.language;
        self
    }
    /// Every phrase as the lines of a file, for whoever puts them into a language of their own.
    pub fn written(&self) -> String {
        let quoted = |t: &str| toml::Value::String(t.to_string()).to_string();
        self.all.iter().map(|(key, text)| format!("{} = {}\n", quoted(key), quoted(text))).collect()
    }

    /// Every phrase with its key written into it, so that a text on the screen tells of which phrases it was put
    /// together. What builds numbers and dates, and what is about grammar, stays as it is.
    pub fn marked(mut self) -> Words {
        const PLAIN: [&str; 8] = ["grammar.", "one.", "number.", "unit.", "date.", "month.", "a.", "language."];
        for (key, text) in &mut self.all {
            if !PLAIN.iter().any(|p| key.starts_with(p)) { *text = format!("{OPENS}{key}{SAYS}{text}{ENDS}"); }
        }
        self
    }

    /// The phrase itself. A key without a phrase is shown as the key, so that it is seen
    /// and mended.
    pub fn get<'a>(&'a self, key: &'a str) -> &'a str { self.all.get(key).map_or(key, String::as_str) }
    pub fn has(&self, key: &str) -> bool { self.all.contains_key(key) }
    /// Nothing, where there is no phrase: for tooltips that nobody has written yet.
    pub fn find(&self, key: &str) -> Option<&str> { self.all.get(key).map(String::as_str) }
    /// All keys that begin so, with their phrases: for the box that finds anything by name.
    pub fn under<'a>(&'a self, start: &'a str) -> impl Iterator<Item = (&'a str, &'a str)> + 'a {
        self.all
            .range(start.to_string()..)
            .take_while(move |(k, _)| k.starts_with(start))
            .map(|(k, v)| (k.as_str(), v.as_str()))
    }

    pub fn say(&self, said: &Said, named: &dyn Named) -> String {
        self.fill(self.get(&said.word.0), &said.args, named)
    }

    fn fill(&self, phrase: &str, args: &[Arg], named: &dyn Named) -> String {
        let phrase = &*without_noughts(phrase, args);
        let mut out = String::with_capacity(phrase.len() + 24);
        let mut rest = phrase;
        while let Some(open) = rest.find('{') {
            out.push_str(&rest[..open]);
            let Some(long) = rest[open..].find('}') else {
                rest = &rest[open..];
                break;
            };
            let hole = &rest[open + 1..open + long];
            let after = &rest[open + long + 1..];
            match self.hole(hole, args, named, begins(&out)) {
                Some(text) => {
                    self.goes_before(&text, &mut out);
                    out.push_str(&text);
                    rest = self.one_of_it(hole, args, after, &mut out);
                }
                None => {
                    // Shown as it stands, so that a wrong phrase is seen and mended.
                    out.push_str(&rest[open..=open + long]);
                    rest = after;
                }
            }
        }
        out.push_str(rest);
        out
    }

    /// The article that stands before a name goes by how the name begins: "work on a mill", "work on an engine works".
    fn goes_before(&self, text: &str, out: &mut String) {
        let Some(article) = self.all.get("grammar.article") else { return };
        let Some(so_far) = out.strip_suffix(' ') else { return };
        let Some(before) = so_far.len().checked_sub(article.len()).filter(|n| so_far.is_char_boundary(*n)) else { return };
        if !so_far[before..].eq_ignore_ascii_case(article) || so_far[..before].ends_with(char::is_alphanumeric) { return; }
        let begins = text[after_marks(text)..].to_lowercase();
        let any = |key: &str| self.all.get(key).is_some_and(|all| all.split_whitespace().any(|b| begins.starts_with(b)));
        if !any("grammar.article.vowels") || any("grammar.article.but") { return; }
        out.truncate(before + article.len());
        out.push_str(self.get("grammar.article.adds"));
        out.push(' ');
    }

    /// After "1", "people" becomes "person" where the language's file says so.
    fn one_of_it<'a>(&self, hole: &str, args: &[Arg], after: &'a str, out: &mut String) -> &'a str {
        let is_one = hole.parse::<usize>().ok().and_then(|n| args.get(n)).and_then(count_of).is_some_and(|n| n == 1.0);
        let Some(next) = after.strip_prefix(' ').filter(|_| is_one) else { return after };
        let long = next.find(|c: char| !c.is_alphabetic()).unwrap_or(next.len());
        match self.all.get(&format!("one.{}", &next[..long])) {
            Some(single) => {
                out.push(' ');
                out.push_str(single);
                &next[long..]
            }
            None => after,
        }
    }

    fn hole(&self, hole: &str, args: &[Arg], named: &dyn Named, first: bool) -> Option<String> {
        if let Some((n, forms)) = hole.split_once('|') {
            let arg = args.get(n.trim().parse::<usize>().ok()?)?;
            let forms: Vec<&str> = forms.split('|').collect();
            return Some(forms[which_form(count_of(arg)?, forms.len())].to_string());
        }
        let (n, way) = match hole.split_once(':') {
            None => (hole, Way::Full),
            Some((n, "short")) => (n, Way::Short),
            Some((n, "bare")) => (n, Way::Bare),
            Some((n, "low")) => (n, Way::Low),
            Some((n, "cap")) => (n, Way::Cap),
            Some(_) => return None,
        };
        let arg = args.get(n.trim().parse::<usize>().ok()?)?;
        Some(self.arg(arg, way, first, named))
    }

    fn arg(&self, arg: &Arg, way: Way, first: bool, named: &dyn Named) -> String {
        let number = |v: f64, unit: Unit| match way {
            Way::Short => self.short(v, unit),
            Way::Bare => self.bare(v, unit),
            _ => self.number(v, unit),
        };
        let text = match arg {
            Arg::Number(v, unit) => return number(*v, *unit),
            Arg::Coin(c) => return number(c.to_f64(), Unit::Pounds),
            Arg::Price(p) => return number(p.to_f64(), Unit::PoundsEach),
            Arg::Amount(_, a) => return named.name(arg).unwrap_or_else(|| number(a.to_f64(), Unit::OfGood)),
            Arg::Day(d) if way == Way::Short => return d.year().to_string(),
            Arg::Day(d) => return self.date(*d),
            Arg::Year(y) => return y.to_string(),
            Arg::Name(n) => n.clone(),
            Arg::Phrase(w) => self.fill(self.get(&w.0), &[], named),
            _ => named.name(arg).unwrap_or_else(|| self.get("ui.unnamed").to_string()),
        };
        match way {
            Way::Cap => with_large(&text),
            Way::Low => with_small(&text),
            _ if !first && is_common(arg) && self.lowers(&text) => with_small(&text),
            _ => text,
        }
    }

    /// Does the language write its nouns small inside a sentence, and is this one no name?
    fn lowers(&self, text: &str) -> bool {
        self.all.get("grammar.lower_inside").is_some_and(|y| y == "yes") && {
            let word = text[after_marks(text)..].split_whitespace().next().unwrap_or("").trim_end_matches(ENDS);
            // "PVC", "X-rays" and "AI work" keep their capitals, and so does Portland cement.
            word.chars().nth(1).is_none_or(char::is_lowercase)
                && !self.all.get("grammar.proper").is_some_and(|p| p.split_whitespace().any(|w| w == word))
        }
    }

    /// "March 1861".
    pub fn date(&self, day: Day) -> String {
        let d = day.date();
        self.dated("date.month", "{1} {0}", &[&d.year.to_string(), self.month(d.month)])
    }
    /// "14 March 1861", where the day itself matters.
    pub fn date_in_full(&self, day: Day) -> String {
        let d = day.date();
        self.dated("date.day", "{2} {1} {0}", &[&d.year.to_string(), self.month(d.month), &d.day.to_string()])
    }
    /// "March 1861, week 3", as the clock shows it.
    pub fn date_with_week(&self, day: Day) -> String {
        let d = day.date();
        self.dated("date.week", "{1} {0} · {2}", &[&d.year.to_string(), self.month(d.month), &d.week.to_string()])
    }
    fn dated(&self, key: &str, usual: &str, parts: &[&str]) -> String {
        let mut text = self.all.get(key).map_or(usual, String::as_str).to_string();
        for (n, part) in parts.iter().enumerate() {
            text = text.replace(&format!("{{{n}}}"), part);
        }
        text
    }
    pub fn month(&self, month: Month) -> &str { self.get(MONTHS[month.0 as usize % 12]) }
}

/// The phrase without its parts in square brackets of which there is none to tell, and without the
/// brackets of the others.
fn without_noughts<'a>(phrase: &'a str, args: &[Arg]) -> Cow<'a, str> {
    if !phrase.contains('[') { return Cow::Borrowed(phrase); }
    let is_some = |part: &str| {
        let digits: String = part.split_once('{').map_or("", |p| p.1).chars().take_while(char::is_ascii_digit).collect();
        // Under a half is written as nought.
        digits.parse::<usize>().ok().and_then(|n| args.get(n)).is_some_and(|a| count_of(a).is_none_or(|n| n.abs() >= 0.5))
    };
    let (mut out, mut rest) = (String::with_capacity(phrase.len()), phrase);
    while let Some((before, (part, after))) = rest.split_once('[').and_then(|(b, r)| Some((b, r.split_once(']')?))) {
        out.push_str(before);
        if is_some(part) { out.push_str(part); }
        rest = after;
    }
    out.push_str(rest);
    out.truncate(out.trim_end().len());
    Cow::Owned(out)
}

/// Reads a file's lines, whether written flat or in tables, into one list.
fn gather(before: &str, table: &toml::Table, all: &mut BTreeMap<String, String>) {
    for (key, value) in table.iter() {
        let key = if before.is_empty() { key.clone() } else { format!("{before}.{key}") };
        match value {
            toml::Value::String(s) => { all.insert(key, s.clone()); }
            toml::Value::Table(t) => gather(&key, t, all),
            other => { all.insert(key, other.to_string()); }
        }
    }
}

/// Is what comes next the beginning of a sentence or a label?
fn begins(so_far: &str) -> bool {
    // Behind a mark that has just been opened nothing has been said yet.
    let so_far = so_far.trim_end_matches(ENDS);
    let so_far = if so_far.ends_with(SAYS) { &so_far[..so_far.rfind(OPENS).unwrap_or(0)] } else { so_far };
    so_far.trim_end().chars().next_back().is_none_or(|c| matches!(c, '.' | '!' | '?' | '·' | '"' | '“'))
}

/// Names of kinds of thing, which a language may write small. Towns, people and firms are
/// called by names of their own.
fn is_common(arg: &Arg) -> bool {
    matches!(
        arg,
        Arg::Good(_) | Arg::Recipe(_) | Arg::Build(_) | Arg::Trade(_) | Arg::Want(_) | Arg::Idea(_) | Arg::Law(_)
            | Arg::Ore(_) | Arg::WayKind(_) | Arg::Ware(_) | Arg::Phrase(_)
    )
}

fn count_of(arg: &Arg) -> Option<f64> {
    match arg {
        Arg::Number(v, _) => Some(*v),
        Arg::Amount(_, a) => Some(a.to_f64()),
        Arg::Coin(c) => Some(c.to_f64()),
        Arg::Year(y) => Some(*y as f64),
        _ => None,
    }
}

/// Which of the forms goes with a number. Two forms are one and many. Three are those of
/// the Slavic languages: 1, 21; 2 to 4, 22 to 24; and all others.
pub(crate) fn which_form(n: f64, forms: usize) -> usize {
    let whole = n.fract() == 0.0;
    let n = n.abs() as u64;
    match forms {
        0 | 1 => 0,
        2 => usize::from(!(whole && n == 1)),
        _ => match (n % 10, n % 100) {
            (1, t) if t != 11 && whole => 0,
            (2..=4, t) if !(12..=14).contains(&t) && whole => 1,
            _ => 2,
        },
    }
}

fn with_small(text: &str) -> String {
    let (marks, text) = text.split_at(after_marks(text));
    let mut c = text.chars();
    c.next().map_or_else(String::new, |f| marks.chars().chain(f.to_lowercase()).chain(c).collect())
}
fn with_large(text: &str) -> String {
    let (marks, text) = text.split_at(after_marks(text));
    let mut c = text.chars();
    c.next().map_or_else(String::new, |f| marks.chars().chain(f.to_uppercase()).chain(c).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_article_goes_by_the_name_that_follows() {
        let text = r#"
            "grammar.article" = "a"
            "grammar.article.adds" = "n"
            "grammar.article.vowels" = "a e i o u"
            "grammar.article.but" = "uni"
            "one.storeys" = "storey"
            "stopped" = "Work on a {0} in {1} has stopped"
            "here" = "A {0} here"
            "gives" = "Tea {0}"
            "house" = "{0}, {1} storeys"
        "#;
        let words = Words::load(&[("test".to_string(), text.to_string())], "en").unwrap();
        let say = |key: &str, args: &[&str]| words.say(&args.iter().fold(Said::new(Word::from(key.to_string())), |s, a| s.with(Arg::Name(a.to_string()))), &Nameless);
        assert_eq!(say("stopped", &["engine works", "Ash"]), "Work on an engine works in Ash has stopped");
        assert_eq!(say("stopped", &["mill", "Ash"]), "Work on a mill in Ash has stopped");
        assert_eq!(say("here", &["ice house"]), "An ice house here");
        assert_eq!(say("here", &["university"]), "A university here");
        assert_eq!(say("gives", &["inns"]), "Tea inns");
        assert_eq!(words.say(&Said::new("house").with(Arg::Name("Cottage".to_string())).with(Arg::Number(1.0, Unit::Count)), &Nameless), "Cottage, 1 storey");
    }
}
