//! Which key does what. The player can change every one of them on the page of settings.

use std::collections::BTreeMap;
use ui::KeyName;

/// What a key can do, and the key it has until the player gives it another. The words for
/// the first stand under `key.`.
pub(crate) const USUAL: [(&str, &str); 31] = [
    ("play", "Space"),
    ("faster", "Up"),
    ("slower", "Down"),
    ("month_on", "Right"),
    ("month_back", "Left"),
    ("year_on", "Shift+Right"),
    ("year_back", "Shift+Left"),
    ("north", "W"),
    ("south", "S"),
    ("west", "A"),
    ("east", "D"),
    ("turn_left", "Q"),
    ("turn_right", "E"),
    ("tip_up", "R"),
    ("tip_down", "F"),
    ("nearer", "Plus"),
    ("further", "Minus"),
    ("whole", "Home"),
    ("views", "M"),
    ("slice", "C"),
    ("note", "N"),
    ("back", "Back"),
    ("undo", "Ctrl+Z"),
    ("find", "Ctrl+F"),
    ("save", "Ctrl+S"),
    ("hide", "Tab"),
    ("full_screen", "F11"),
    ("picture", "F12"),
    ("ideas", "I"),
    ("night", "L"),
    ("focus", "O"),
];

/// Those that move the view for as long as they are held down.
const HELD: [&str; 10] = ["north", "south", "west", "east", "turn_left", "turn_right", "tip_up", "tip_down", "nearer", "further"];

pub(crate) fn usual() -> BTreeMap<String, String> {
    USUAL.iter().map(|(what, key)| (what.to_string(), key.to_string())).collect()
}

/// How a key is written on the page of settings and in their file.
pub(crate) fn written(key: &KeyName, shift: bool, ctrl: bool) -> String {
    let name = match key {
        KeyName::Letter(c) => c.to_uppercase().collect::<String>(),
        KeyName::F(n) => format!("F{n}"),
        other => format!("{other:?}"),
    };
    format!("{}{}{name}", if ctrl { "Ctrl+" } else { "" }, if shift { "Shift+" } else { "" })
}

/// What a key does. With Shift held, a key that has no meaning of its own with Shift does
/// what it does without.
pub(crate) fn does<'a>(keys: &'a BTreeMap<String, String>, key: &KeyName, shift: bool, ctrl: bool) -> Option<&'a str> {
    let find = |text: String| keys.iter().find(|(_, k)| **k == text).map(|(what, _)| what.as_str());
    find(written(key, shift, ctrl)).or_else(|| if shift { find(written(key, false, ctrl)) } else { None })
}

/// What the keys that are down now do, each with its key. That alone says when it is let go of: Shift may have come up
/// before it, and the page of settings may have given it to something else meanwhile.
#[derive(Default)]
pub(crate) struct Down { on: BTreeMap<String, KeyName> }

impl Down {
    pub fn press(&mut self, what: &str, key: KeyName) -> bool {
        if !HELD.contains(&what) { return false; }
        self.on.insert(what.to_string(), key);
        true
    }
    pub fn lift(&mut self, key: &KeyName) { self.on.retain(|_, k| k != key); }
    pub fn clear(&mut self) { self.on.clear(); }
    /// Minus one, nought or one, for two keys that pull against each other.
    pub fn pull(&self, less: &str, more: &str) -> f64 {
        f64::from(self.on.contains_key(more) as i8 - self.on.contains_key(less) as i8)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A key that was given with Shift is let go of without it.
    #[test]
    fn a_key_with_shift_comes_up_again() {
        let keys = BTreeMap::from([("north".to_string(), written(&KeyName::Letter('w'), true, false))]);
        let mut down = Down::default();
        let what = does(&keys, &KeyName::Letter('w'), true, false).expect("it has a key");
        assert!(down.press(what, KeyName::Letter('w')));
        assert_eq!(down.pull("south", "north"), 1.0);
        down.lift(&KeyName::Letter('w'));
        assert_eq!(down.pull("south", "north"), 0.0);
    }
}
