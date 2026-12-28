//! The words after the command: `--name value`, `--name=value`, flags, and the rest in
//! their order. Each command takes what it knows, and what is left over is a fault, so that
//! a slip of the pen does not run for an hour with the wrong setting.

use std::fmt::Display;
use std::str::FromStr;

pub(crate) struct Args { left: Vec<String> }

impl Args {
    pub fn new(words: Vec<String>) -> Args {
        let left = words
            .into_iter()
            .flat_map(|w| match w.split_once('=') {
                // Only the first of them parts name and value: `--set=land=0.4`.
                Some((name, value)) if name.starts_with("--") => vec![name.to_string(), value.to_string()],
                _ => vec![w],
            })
            .collect();
        Args { left }
    }

    /// The next word that belongs to no option.
    pub fn next(&mut self) -> Option<String> { (!self.left.is_empty() && !self.left[0].starts_with("--")).then(|| self.left.remove(0)) }

    pub fn flag(&mut self, name: &str) -> bool {
        let at = self.place(name);
        at.map(|at| self.left.remove(at)).is_some()
    }

    pub fn text(&mut self, name: &str) -> Result<Option<String>, String> {
        let Some(at) = self.place(name) else { return Ok(None) };
        self.left.remove(at);
        // A value may begin with a minus, but not with two.
        if at >= self.left.len() || self.left[at].starts_with("--") { return Err(format!("--{name} wants something after it")); }
        Ok(Some(self.left.remove(at)))
    }

    /// An option that can be given several times.
    pub fn texts(&mut self, name: &str) -> Result<Vec<String>, String> {
        let mut all = Vec::new();
        while let Some(text) = self.text(name)? { all.push(text); }
        Ok(all)
    }

    pub fn number<T: FromStr>(&mut self, name: &str, usual: T) -> Result<T, String>
    where
        T::Err: Display,
    {
        match self.text(name)? {
            None => Ok(usual),
            Some(text) => text.parse().map_err(|e| format!("--{name} {text}: {e}")),
        }
    }

    /// Numbers with commas between them.
    pub fn numbers(&mut self, name: &str) -> Result<Option<Vec<f64>>, String> {
        let Some(text) = self.text(name)? else { return Ok(None) };
        numbers(&text).map(Some).ok_or(format!("--{name} {text}: numbers with commas between them"))
    }

    /// For an option that two readers want to see.
    pub fn put_back(&mut self, name: &str, value: &str) { self.left.extend([format!("--{name}"), value.to_string()]); }

    /// Puts the words of something that has a name before those of the line. What the line says itself holds, but for what
    /// can be said several times: that is taken in the order in which it stands, so the last word is the line's.
    pub fn stands_for(&mut self, words: &str) {
        let mut before = Args::new(words.split_whitespace().map(str::to_string).collect()).left;
        let mut all: Vec<Vec<String>> = Vec::new();
        for word in before.drain(..) {
            if word.starts_with("--") { all.push(vec![word]); } else if let Some(last) = all.last_mut() { last.push(word); }
        }
        let mut words: Vec<String> = all.into_iter().filter(|w| ["--set", "--given"].contains(&w[0].as_str()) || !self.left.contains(&w[0])).flatten().collect();
        words.append(&mut self.left);
        self.left = words;
    }

    /// Call when everything known has been taken.
    pub fn done(&mut self) -> Result<(), String> {
        match self.left.first() {
            None => Ok(()),
            Some(word) => Err(format!("nobody knows what to do with \"{word}\"; --help says what there is")),
        }
    }

    fn place(&self, name: &str) -> Option<usize> { self.left.iter().position(|w| w.strip_prefix("--") == Some(name)) }
}

pub(crate) fn numbers(text: &str) -> Option<Vec<f64>> { text.split(',').map(|n| n.trim().parse::<f64>().ok().filter(|n| n.is_finite())).collect() }
