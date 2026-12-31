//! Who holds a wood, and for how long he can wait (design pages 5, 11 and 14).
//!
//! Timber is slow. A pound put into an oak at ten in a hundred has to bring back three hundred after
//! sixty years, so a farmer who counts like that fells what he has, cuts what comes up again for
//! his hearth, and plants nothing. Three kinds of people hold woods, and they count the years
//! differently.
//!
//! * **Farmers** ask for their waiting what they ask of a plough.
//! * **An estate** is let and inherited, not run, and its owner borrows and reckons as safe loans
//!   do. At four in a hundred spruce on poor ground pays, and a stand is felled when it is grown.
//! * **The state's foresters** ask nothing for waiting. They count what the whole forest gives in a
//!   year, fell each year as much as grows, and plant again where they have felled. The two ways of
//!   counting are those of Faustmann (1849) and of the forest rent, about which foresters quarrelled
//!   for a century, and both are here because each belongs to somebody.
//!
//! Nobody's woods are felled by whoever comes first. So where timber has grown dear and somebody
//! knows what a forester knows, the state takes them into keeping ([`Eye::keeps_a_wood`]).
//!
//! What a keeper does with a stand follows from one sum, for every age at which it could be felled:
//! what it brings then, what the thinnings bring on the way, and what planting costs
//! ([`woodman`]).

use crate::given::*;
use crate::plot::*;
use base::*;
use board::{Happening, Look, Thing, Tray, What};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Keeper {
    /// Nobody has asked yet whose it is.
    #[default]
    Unasked,
    Farmers,
    Estate,
    State,
}

impl Keeper {
    pub fn word(self) -> &'static str {
        match self {
            Keeper::Unasked | Keeper::Farmers => "fields.keeper.farmers",
            Keeper::Estate => "fields.keeper.estate",
            Keeper::State => "fields.keeper.state",
        }
    }
}

/// What a stand would bring to whoever holds it.
#[derive(Clone, Copy, Debug)]
pub struct Stand {
    /// Timber on a hectare grown up, and years to get there.
    pub m3: f64,
    pub years: f64,
    /// Pounds that a cubic metre leaves on the stump: as timber, for which it has to be nearly
    /// grown; and as firewood, for which any size will do.
    pub timber: f64,
    pub cords: f64,
    /// Pounds to plant a hectare. Nought for what comes up again by itself.
    pub planting: f64,
}

/// What he decides about it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Woodman {
    /// The age, as a place in [`Woods::ages`], from which on he fells it.
    pub fells: u8,
    /// Pounds that a hectare of it leaves in a year, felled and grown again for ever.
    pub leaves: f64,
}

impl Stand {
    /// The years a stand has when it is of this age, in the middle of its class.
    pub fn old(&self, age: usize) -> f64 { (age as f64 + 0.5) * self.years / (RIPE + 1) as f64 }
    fn fells_for(&self, age: usize) -> f64 { self.m3 * GROWN[age] as f64 * if age >= RIPE { self.timber.max(self.cords) } else { self.cords } }
}

/// For somebody who asks so much a year for his waiting; nought for whoever counts only what the
/// forest gives. None if no age is worth the axe.
///
/// `thins` is the share of a young stand that is taken out in a year so that the rest can grow.
pub fn woodman(s: &Stand, asks: f64, thins: f64) -> Option<Woodman> {
    let mut best: Option<Woodman> = None;
    for age in 1..AGES {
        let old = s.old(age);
        // Thinning begins when the first quarter of its life is over.
        let thinned: f64 = (1..age.min(RIPE)).map(|a| thins * s.m3 * GROWN[a] as f64 * s.cords.max(0.0) * s.years / (RIPE + 1) as f64 * later(asks, s.old(a))).sum();
        let brings = s.fells_for(age) * later(asks, old) + thinned - s.planting;
        let leaves = if asks > 1e-6 { asks * brings / (1.0 - later(asks, old)).max(1e-9) } else { brings / old };
        if leaves > 0.0 && best.is_none_or(|b| leaves > b.leaves) { best = Some(Woodman { fells: age as u8, leaves }); }
    }
    best
}
fn later(asks: f64, years: f64) -> f64 { if asks > 1e-6 { maths::exp(-asks * years) } else { 1.0 } }

/// What somebody asks for a year's waiting for wood, if he asks `own` for everything else.
pub fn asks(given: &Givens, keeper: Keeper, own: f64) -> f64 {
    match keeper {
        Keeper::Unasked | Keeper::Farmers => own,
        // As patient beside other landlords as this one is beside other people.
        Keeper::Estate => given.get(&ESTATE_WAITS) * own / given.get(&cost::given::WAITING),
        Keeper::State => 0.0,
    }
}

/// What the state's foresters have taken into keeping round a town is told of when it has come to
/// something, and not wood by wood.
pub fn tell(look: &Look, town: TownId, kept_ha: &mut f32, tray: &mut Tray) {
    if *kept_ha < 300.0 || !look.turn(key_of("woods").and(town.0 as u64), 365, "tells of the forests") { return; }
    let ha = std::mem::take(kept_ha) as f64;
    tray.tell(Happening {
        day: look.day,
        what: What::WoodKept,
        of: vec![Thing::Town(town)],
        at: look.board.towns.get(town).map(|t| t.middle),
        said: Said::new("fields.forest.kept").with(Arg::Number(ha, Unit::Hectares)).with(Arg::Town(town)),
        because: Some(Said::new("fields.because.timber_dear")),
        weight: (ha / 3000.0).min(2.0) as f32,
    });
}

/// Of the trees on a tract that came by themselves, the share that somebody holds: they stand on
/// wild and idle ground as well.
pub fn held(g: &Ground) -> f64 { (g[WOOD] / (g[WOOD] + g[WILD] + g[IDLE]).max(1e-3)) as f64 }

/// Which part of a stand of this age may be felled this week, when it is wanted, and which part is
/// only thinned.
///
/// `years` is what its kind takes to grow up.
pub fn may_fell(w: &Woods, g: &Ground, planted: bool, age: usize, years: f64) -> [f64; 2] {
    let from = w.fells[planted as usize] as usize;
    // Nobody spares what is nobody's, or what is no use to whoever holds it.
    let kept = if from == 0 { 0.0 } else if planted { 1.0 } else { held(g) };
    if age < from { return [1.0 - kept, kept]; }
    // The foresters fell as fast as the class below grows into this one, and no faster because
    // timber is dear this year.
    let a_week = if w.keeper == Keeper::State { ((RIPE + 1) as f64 / years.max(1.0) / rate::WEEKS_IN_YEAR).min(1.0) } else { 1.0 };
    [1.0 - kept + kept * a_week, 0.0]
}
