//! What a year of weather does to the houses of a street, who mends them, and which fall.
//!
//! A house wears like everything else. Its landlord has it mended out of the rent: `towns` says
//! which of his houses are worth it, and `building` sends the menders of the town, who buy the
//! slates and hire the hands and are paid by him. What is not mended goes on wearing. The roof
//! goes first, and some years after the roof the walls.
//!
//! | The house | Its landlord |
//! |---|---|
//! | is let | mends it, while the rent is more than the mending |
//! | stands empty, where rooms are soon let | the same: somebody will come |
//! | stands empty, where few come | would mend it for nobody, and lets it go |
//! | was let go, and is wanted again | puts it right, as fast as a year's rent allows |
//! | has nobody who owns it | nobody |
//!
//! What stands empty is always the worst of a street (`rooms`), so the cold, far and old houses
//! are the first to fall. Nobody lives in a house that is nearly down, so none falls on anybody:
//! its people look for other rooms when their time is up, and it is not let again. When all houses
//! of a street are gone it is a path in the grass after some years (`streets`). So a town that
//! loses its living shrinks, from its edge and its bad streets inwards, as it once grew.

use crate::given::*;
use crate::homes;
use crate::memory::*;
use crate::today::{self, Today};
use base::*;
use board::{Call, Happening, HousesToMend, Look, RowToMend, Thing, Tray, What};
use land::{GroundAct, Houses, Street};

/// Further gone than this, in thousandths, and nobody rents a room in it.
pub(crate) const UNFIT: f64 = 750.0;

/// Of the houses of a row that stand empty, the share in which somebody could live.
pub(crate) fn fit(h: &Houses) -> f64 { 1.0 - h.past(1, UNFIT) }

/// How much further gone a house of such a row is after another year, in thousandths.
fn years_wear(look: &Look, h: &Houses) -> f64 { 1000.0 / cost::stands_unmended(look, h.build, h.material).max(1.0) }

/// A year's weather, and what comes down. Gives for each row of the street how many of its houses do.
pub(crate) fn a_year(look: &Look, a: &Along, t: &Town, sid: StreetId, s: &Street, luck: Chance, tray: &mut Tray) -> Vec<u32> {
    let (mut fell, mut oldest, mut kind) = (vec![0u32; s.houses.len()], i32::MAX, None);
    for (i, h) in s.houses.iter().enumerate() {
        let luck = luck.why("a year of rain").nth(i as i64);
        let whole = |x: f64, why: &str| (x + luck.why(why).unit()).floor();
        let by = whole(years_wear(look, h), "how much") as i32;
        tray.ground(h.owner, NO_ANSWER, GroundAct::Wear { street: sid, row: h.row(), by: [by, by] });
        // Where there is no town any more nobody lets rooms, and so nobody has counted those that the
        // last to go have left.
        if !t.stands() && h.empty < h.count { tray.ground(h.owner, NO_ANSWER, GroundAct::Empty { street: sid, row: h.row(), empty: h.count }); }

        // What is down after this winter. The worst go first, and only where nobody lives.
        let after = Houses { worn: h.worn.map(|w| (w as i32 + by).min(u16::MAX as i32) as u16), ..*h };
        let down = (whole(h.empty as f64 * after.past(1, 1000.0), "which are down") as u32).min(h.empty);
        if down > 0 {
            tray.ground(h.owner, NO_ANSWER, GroundAct::Fall { street: sid, row: h.row(), count: down });
            fell[i] = down;
            if h.built < oldest { (oldest, kind) = (h.built, Some(h.build)); }
        }
    }
    if let Some(kind) = kind {
        // A row of houses that comes down is an ordinary piece of news, like one that goes up.
        let all: u32 = fell.iter().sum();
        let weight = maths::sqrt(all as f64 / look.given(&ROW_FROM).max(1.0)) as f32;
        tray.tell(Happening {
            day: look.day,
            what: What::HousesFell,
            of: vec![Thing::Street(sid), Thing::Town(a.town)],
            at: s.line.at(s.line.length_m() / 2.0).map(|m| m.0),
            said: Said::new("towns.fell").with(Arg::Number(all as f64, Unit::Count)).with(Arg::Town(a.town)).with(Arg::Build(kind)).with(Arg::Year(oldest)),
            because: Some(match a.empty_since { Some(d) => Said::new("towns.fell.empty_since").with(Arg::Year(d.year())), None => Said::new("towns.fell.nobody_mended") }),
            weight,
        });
    }
    fell
}

/// What the landlords have mended of it. `rent` is what the usual room of the town brings in a year, `fell` how many of each row have just come down, and `clears` the houses
/// that are to make way for something better: nobody mends what he is about to pull down.
#[allow(clippy::too_many_arguments)]
pub(crate) fn mend(look: &Look, today: &Today, a: &Along, t: &Town, sid: StreetId, s: &Street, rent: f64, fell: &[u32], clears: Option<&Clearing>, tray: &mut Tray) {
    let chance = to_be_let(look, today, a, t);
    let mut mends: Vec<HousesToMend> = Vec::new();
    let mut goes = clears.map_or(0, |c| c.count);
    for (h, down) in s.houses.iter().zip(fell).filter(|(h, _)| h.owner != Party::Nobody) {
        let Some(home) = homes::standing(look, a.town, t, h.build, h.storeys, a.village.is_some()) else { continue };
        if home.keep <= 0.0 { continue; }
        // The bill is for the usual height, and the same house higher has more to mend.
        let rooms = homes::rooms_in(look.facts, h.build, h.storeys);
        let keep = home.keep as f64 * rooms / (home.rooms as f64).max(0.1);
        let better = t.better(a.village.is_some(), home.warm as f64, a.saves as f64);
        let brings = (rent + better) * rooms;
        // This year's wear, and what was let go before, as far as a year's rent goes.
        let step = years_wear(look, h);
        let years_of = |which: usize, brings: f64| if brings < keep { 0.0 } else { (1.0 + h.worn[which] as f64 / step).min(brings / keep) };
        let years = [years_of(0, brings), years_of(1, brings * chance)];
        let (mut let_out, mut empty) = (h.count - h.empty.min(h.count), h.empty - down);
        if clears.is_some_and(|c| c.is_of(h, rooms)) {
            // They are pulled down as they fall free, so those that are empty go first.
            let first = goes.min(empty);
            let then = (goes - first).min(let_out);
            (empty, let_out, goes) = (empty - first, let_out - then, goes - first - then);
        }
        // So many houses, each for a year.
        let work = (let_out as f64 * years[0] + empty as f64 * years[1]) * rooms / look.facts.builds[h.build].rooms.max(0.1);
        if work <= 0.0 { continue; }
        let row = RowToMend { row: h.row(), work, by: years.map(|y| (y * step).round() as i32) };
        match mends.iter_mut().find(|m| m.owner == h.owner) {
            Some(m) => m.rows.push(row),
            None => mends.push(HousesToMend { street: sid, owner: h.owner, town: a.town, rows: vec![row] }),
        }
    }
    for m in mends { tray.call(Call::MendHouses(Box::new(m))); }
}

/// How likely it is that a house in this street which stands empty is let within a year: as many
/// rooms as the town lets in a year beside those that wait for it, and less where this street is
/// emptier than the others.
fn to_be_let(look: &Look, today: &Today, a: &Along, t: &Town) -> f64 {
    let lane = a.village.is_some();
    let [rooms, empty] = t.stock(lane);
    if empty <= 0.0 { return 1.0; }
    let sold = if today::posted(look, a.town) { look.board.wares[(a.town, today.wares.rooms(lane))].sold.a_year() } else { ByYear::NONE };
    let beside = if a.rooms > 0.0 && rooms > 0.0 { ((a.rooms - a.let_out) / a.rooms).max(0.0) / (empty / rooms) } else { 1.0 };
    (sold.0 / empty as f64 / (beside as f64).max(0.1)).min(1.0)
}
