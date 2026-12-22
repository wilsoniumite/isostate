//! What founders are called. A firm carries its founder's name, and so do its works; what
//! they make is said beside it by whoever writes the sign. Put together from old parts of
//! names, so that there are more of them than anybody meets in one game.

use base::*;

const FIRST: [&str; 44] = [
    "Ash", "Brad", "Cop", "Dal", "Ever", "Fair", "Garth", "Hart", "Holl", "Kirk", "Lang", "Mar", "Nor", "Oak", "Pem", "Raw", "Sel", "Thorn", "Under",
    "Wake", "Whit", "Wol", "Barn", "Black", "Cald", "Clay", "Crow", "Den", "Eld", "Far", "Green", "Hay", "Har", "Lud", "Mel", "Nether", "Pres", "Ruth",
    "Stan", "Tarn", "Tyl", "Up", "Wain", "Win",
];
const SECOND: [&str; 26] = [
    "worth", "ley", "ton", "by", "field", "ford", "ham", "stead", "well", "wood", "bridge", "croft", "den", "thwaite", "wick", "bourne", "cliffe", "gate", "low", "man",
    "more", "shaw", "stock", "ridge", "land", "er",
];

/// A name for somebody, always the same for the same one.
pub fn surname(luck: Chance) -> String {
    let a = FIRST[luck.why("first half of a name").below(FIRST.len() as u64) as usize];
    let b = SECOND[luck.why("second half of a name").below(SECOND.len() as u64) as usize];
    format!("{a}{b}")
}
