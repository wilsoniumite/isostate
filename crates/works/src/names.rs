//! What founders are called. A firm carries its founder's name, and so do its works; what
//! they make is said beside it by whoever writes the sign. Put together from old parts of
//! names, so that there are more of them than anybody meets in one game.
//!
//! A mine stands where the ore is, and is called after its hill or its village as often as after
//! its owner (design page 14).

use base::*;
use board::Look;
use land::name::LieKind;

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

/// What people call a mine at a spot: by the hill it goes into or the village its miners come
/// from. None where there is neither near by, where another has the name, or where they call it
/// after whoever owns it.
pub(crate) fn of_mine(look: &Look, at: Spot, key: Key, taken: &dyn Fn(&str) -> bool) -> Option<String> {
    const HILL_M: f64 = 3500.0;
    const VILLAGE_M: f64 = 2500.0;
    let luck = look.chance.who(key).why("what a mine is called after");
    if luck.why("its owner").happens(1.0 / 3.0) { return None; }
    let near = |s: Spot, most: f64| Some(s.far(at)).filter(|m| *m < most);
    let hill = look.land.names().all.iter().filter(|l| l.kind == LieKind::Summit).filter_map(|l| Some((near(*l.at.first()?, HILL_M)?, l.name.as_str())));
    let village = look.board.villages_alive().filter_map(|(_, v)| Some((near(v.at, VILLAGE_M)?, v.name.as_str())));
    let first = |all: &mut dyn Iterator<Item = (f64, &str)>| all.min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(b.1))).map(|x| x.1.to_string()).filter(|n| !taken(n));
    first(&mut { hill }).or_else(|| first(&mut { village }))
}
