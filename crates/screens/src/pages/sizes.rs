//! How large a region? Three sizes by name, what each is for, and what a year of it takes on this computer. They
//! stand on the card of the region and once more on the page of beginnings, where start and year change the answer.
//! Whoever wants another size draws it.

use super::State;
use crate::act::Act;
use crate::parts::*;
use base::*;
use game::pace::Country;
use planet::Size;
use ui::{El, TextLook, Tip};

const SIZES: [(Size, &str); 3] = [(Size::Small, "region.small"), (Size::Usual, "region.usual"), (Size::Large, "region.large")];

/// So much of an offered region is land, as long as its card is not there: some three quarters on thirty-six planets.
const LAND: f64 = 0.75;
/// The later year of which something is said, and the last that anybody plays.
const LATER: i32 = 100;
const LAST: i32 = 2050;

/// The three names in a row, the present one pressed.
pub(super) fn names(st: &State) -> El<Act> { row(4.0, SIZES.iter().map(|(size, word)| name(st, *size, word)).collect()) }

/// The same with room for what each is for and for what its years take.
pub(super) fn beside_each_other(st: &State) -> El<Act> {
    row(12.0, SIZES.iter().map(|(size, word)| {
        let mut kids = vec![name(st, *size, word), small(st.w(&format!("{word}.short")))];
        kids.extend(takes(st, land_km2(st, Some(*size))).into_iter().map(|(year, s)| faint(st.say(&Said::new("region.year_takes").with(Arg::Year(year)).with(Arg::Name(lasts(st, s)))))));
        fill(column(2.0, kids))
    }).collect())
}

/// What the present one is for, if it has a name, and what a year in it takes.
pub(super) fn of_the_region(st: &State) -> El<Act> {
    let size = st.globe.sized();
    let word = SIZES.iter().find(|s| size == Some(s.0)).map(|s| s.1);
    let land = land_km2(st, size);
    let mut kids = vec![small(st.w(&word.map_or("region.drawn.short".to_string(), |w| format!("{w}.short"))))];
    if let [(first, a), rest @ ..] = &takes(st, land)[..] {
        let said = Said::new(if rest.is_empty() { "region.takes.once" } else { "region.takes" }).with(Arg::Year(*first)).with(Arg::Name(lasts(st, *a)));
        let said = rest.iter().fold(said, |said, (year, s)| said.with(Arg::Year(*year)).with(Arg::Name(lasts(st, *s))));
        kids.push(term(st.say(&said), TextLook::Small, whence(st, tip("region.year"), land)));
    }
    column(2.0, kids)
}

fn name(st: &State, size: Size, word: &str) -> El<Act> {
    let [wide, tall] = size.km();
    let about = tip(word.to_string()).said(Said::new("region.size").with(Arg::Number(wide, Unit::Kilometres)).with(Arg::Number(tall, Unit::Kilometres)));
    toggle(st.w(word), st.globe.sized() == Some(size), Act::SizeRegion(size), Some(whence(st, about, land_km2(st, Some(size)))))
}

/// How long the first hundred years take, and from what that is known.
fn whence(st: &State, about: Tip, land_km2: f64) -> Tip {
    let Some(pace) = &st.pace else { return about };
    let begin = st.begin.beginning();
    let many = (LAST - begin.year).min(LATER);
    let about = if many > 1 && land_km2 > 0.0 {
        about.says(Said::new("region.takes.all").with(Arg::Number(f64::from(many), Unit::Count)).with(Arg::Name(lasts(st, pace.years(&Country::begins(land_km2, &begin), many)))))
    } else { about };
    about.says(match pace.lived() {
        0 => Said::new("region.takes.guess"),
        n => Said::new("region.takes.lived").with(Arg::Number(n as f64, Unit::Count)),
    })
}

/// Square kilometres of land in a region of this size, or in the one that was drawn: what the card found, and until it has looked what is to be expected.
fn land_km2(st: &State, size: Option<Size>) -> f64 {
    let [wide, tall] = size.map(Size::km).or_else(|| st.globe.region_km()).unwrap_or([0.0, 0.0]);
    st.globe.land_km2().filter(|_| st.globe.sized() == size).unwrap_or(wide * tall * LAND)
}

/// The year in which it begins and one a century later, with the seconds that a year takes then.
fn takes(st: &State, land_km2: f64) -> Vec<(i32, f64)> {
    let begin = st.begin.beginning();
    let Some(pace) = st.pace.as_ref().filter(|_| land_km2 > 0.0) else { return Vec::new() };
    let later = (begin.year + LATER).min(LAST);
    let country = Country::begins(land_km2, &begin);
    [begin.year, later].into_iter().take(if later > begin.year { 2 } else { 1 }).map(|year| (year, pace.after(&country, year - begin.year))).collect()
}

/// Seconds as somebody says them who does not know them to the last one.
fn lasts(st: &State, seconds: f64) -> String {
    let to = |x: f64, step: f64| (x / step).round() * step;
    let (word, n) = match seconds {
        s if s < 9.5 => ("time.seconds", s.round().max(1.0)),
        s if s < 57.0 => ("time.seconds", to(s, 5.0)),
        s if s < 165.0 => ("time.minutes", to(s / 60.0, 0.5)),
        s if s < 570.0 => ("time.minutes", (s / 60.0).round()),
        s if s < 3420.0 => ("time.minutes", to(s / 60.0, 5.0)),
        s if s < 9.0 * 3600.0 => ("time.hours", to(s / 3600.0, 0.5)),
        s => ("time.hours", (s / 3600.0).round()),
    };
    st.say(&Said::new(word).with(Arg::Number(n, Unit::Count)))
}
