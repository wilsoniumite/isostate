//! What each kind of way costs whoever asks today: the carriers' rates, narrowed to one
//! sort of load or to travellers, and which kinds a carrier can go on along without
//! being unloaded.

use crate::given::*;
use crate::pack::{OPEN, Weight};
use crate::{Rate, Rates, When};
use base::*;
use facts::{Carrier, Catalogue, Medium, Travels, WayKind};

/// Pounds for one kind of way, for a tonne or for a traveller with his time.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Fare {
    pub km: f64,
    pub up: f64,
    /// To get on or off once.
    pub load: f64,
    pub hours_km: f64,
    pub hours_load: f64,
    /// Beyond that for a kilometre between houses: pounds and hours.
    pub among: f64,
    pub hours_among: f64,
    /// Somebody goes there at all.
    pub runs: bool,
    /// A boat that finds no quay has to be loaded over the beach.
    pub boat: bool,
}

/// All of them. Kinds that share their vehicles are one family: a load goes on from one to
/// the other as it is. Between families it is taken off and put on again.
#[derive(Clone, Debug)]
pub(crate) struct Fares {
    /// By kind, open ground last.
    of: Vec<Fare>,
    family: Vec<u8>,
    pub families: usize,
    /// Which toll is asked: 0 for loads, 1 for people.
    who: usize,
    when: When,
}

/// Pounds for a kilometre that nobody can mean as a price. Whoever has no carrier for a kind
/// of way may say so by such a rate, or by none.
const NO_PRICE: f64 = 1.0e5;

impl Fares {
    pub fn for_loads(rates: &Rates, travels: Travels, all: &Catalogue) -> Fares {
        let kinds = all.way_kinds.rows();
        let mut of: Vec<Fare> = kinds
            .iter()
            .enumerate()
            .map(|(i, k)| match rates.by_kind.get(WayKindId::new(i)) {
                Some(r) if carries(k.medium, travels) && r.tonne_km > 0.0 && r.tonne_km < NO_PRICE => fare(r, k.medium),
                _ => Fare::default(),
            })
            .collect();
        let on_ground = !matches!(travels, Travels::Never | Travels::Wire | Travels::Pipe | Travels::Signal);
        of.push(if on_ground && rates.open.tonne_km > 0.0 { fare(&rates.open, Medium::Road) } else { Fare::default() });
        let mut f = Fares::with(of, rates, all, 0);
        if travels == Travels::OnFoot && rates.open.tonne_km > 0.0 { f.walk(kinds, rates); }
        f
    }

    /// Beasts go on their own feet wherever there is ground, for a drover's wage, and are
    /// neither loaded nor unloaded. Trains and ships take them like anything else.
    fn walk(&mut self, kinds: &[WayKind], rates: &Rates) {
        let km = rates.open.tonne_km * WALKS.value;
        let last = self.of.len() - 1;
        for i in 0..=last {
            let ground = i == last || kinds[i].medium == Medium::Road && kinds[i].carriers.iter().any(|c| c.vehicle.is_none());
            if !ground { continue; }
            self.of[i] = Fare { km, up: km / 1000.0 * OPEN_CLIMB.value, load: 0.0, hours_km: rates.open.hours_km, runs: true, ..Fare::default() };
            self.family[i] = self.family[last];
        }
    }

    pub fn for_people(rates: &Rates, hour: f64, all: &Catalogue) -> Fares {
        let person = |r: &Rate, climb: f64, medium: Medium| {
            let km = r.person(hour);
            Fare {
                km,
                up: km / 1000.0 * climb,
                load: hour * r.hours_load,
                hours_km: r.hours_km,
                hours_load: r.hours_load,
                among: r.among(hour)[1],
                hours_among: r.hours_among,
                // Time is always spent, so nobody has told a rate that takes none.
                runs: r.hours_km > 0.0 && km > 0.0 && km < NO_PRICE,
                boat: matches!(medium, Medium::River | Medium::Sea),
            }
        };
        let mut of: Vec<Fare> = all
            .way_kinds
            .rows()
            .iter()
            .enumerate()
            .map(|(i, k)| match rates.by_kind.get(WayKindId::new(i)) {
                Some(r) if k.carriers.iter().any(|c| c.seats > 0.0) => person(r, k.carriers.get(r.carrier as usize).map_or(0.0, |c| c.climb), k.medium),
                _ => Fare::default(),
            })
            .collect();
        of.push(person(&rates.open, OPEN_CLIMB.value, Medium::Road));
        let mut f = Fares::with(of, rates, all, 1);
        f.on_foot_or_in_a_seat(rates, all);
        f
    }

    /// Whoever comes on foot goes on foot from one road on to the next, and whoever sits in a coach stays in it.
    /// But from the one to the other he has to wait for it, like for a train. What carts do for loads on
    /// those roads says nothing of that.
    fn on_foot_or_in_a_seat(&mut self, rates: &Rates, all: &Catalogue) {
        let feet = self.of.len() - 1;
        let ground = self.family[feet];
        let seated = self.families as u8;
        for (i, k) in all.way_kinds.rows().iter().enumerate() {
            if k.medium != Medium::Road { continue; }
            let walks = rates.by_kind.get(WayKindId::new(i)).is_none_or(|r| r.weary > 1.0);
            self.family[i] = if walks { ground } else { seated };
        }
        self.families += 1;
    }

    fn with(of: Vec<Fare>, rates: &Rates, all: &Catalogue, who: usize) -> Fares {
        let (family, families) = families(rates, all);
        Fares { of, family, families, who, when: When::Usual }
    }

    /// The same at another time of the year.
    pub fn at(self, when: When) -> Fares { Fares { when, ..self } }

    /// Kilometres as they feel at that time.
    #[inline]
    pub fn far(&self, w: &Weight) -> f64 { w.felt[self.when as usize] as f64 }

    #[inline]
    fn place(&self, kind: u16) -> usize { if kind == OPEN { self.of.len() - 1 } else { (kind as usize).min(self.of.len() - 1) } }
    #[inline]
    pub fn of(&self, kind: u16) -> &Fare { &self.of[self.place(kind)] }
    #[inline]
    pub fn family(&self, kind: u16) -> usize { self.family[self.place(kind)] as usize }

    /// Pounds to go along something, the toll with it.
    #[inline]
    pub fn along(&self, kind: u16, w: &Weight) -> f64 {
        let f = self.of(kind);
        self.far(w) * f.km + w.among as f64 * f.among + w.up as f64 * f.up + w.toll[self.who] as f64
    }
    /// Hours to go along it.
    #[inline]
    pub fn hours(&self, kind: u16, w: &Weight) -> f64 {
        let f = self.of(kind);
        self.far(w) * f.hours_km + w.among as f64 * f.hours_among
    }
    /// Pounds to get on or off a vehicle of a family, by the easiest of its ways.
    pub fn handling(&self, family: usize) -> f64 {
        let of = self.of.iter().zip(&self.family).filter(|(f, x)| f.runs && **x as usize == family);
        of.map(|(f, _)| f.load).fold(f64::INFINITY, f64::min)
    }
    /// Pounds to get on or off at a place.
    #[inline]
    pub fn load(&self, kind: u16, bare: bool) -> f64 {
        let f = self.of(kind);
        if bare && f.boat && self.who == 0 { f.load * BEACH.value } else { f.load }
    }
}

fn fare(r: &Rate, medium: Medium) -> Fare {
    Fare {
        km: r.tonne_km,
        up: r.tonne_m_up.max(0.0),
        load: r.tonne_load.max(0.0),
        hours_km: r.hours_km,
        hours_load: r.hours_load,
        among: r.tonne_among.max(0.0),
        hours_among: r.hours_among,
        runs: true,
        boat: matches!(medium, Medium::River | Medium::Sea),
    }
}

/// Which ways take which loads. Gas goes by pipe and current by wire, and neither takes
/// anything else. Oil goes by pipe, or in casks and tank wagons like any other load.
fn carries(medium: Medium, travels: Travels) -> bool {
    match (medium, travels) {
        (_, Travels::Never | Travels::Signal) => false,
        (Medium::Wire, t) => t == Travels::Wire,
        (_, Travels::Wire) => false,
        (Medium::Pipe, t) => matches!(t, Travels::Pipe | Travels::Tank),
        (_, Travels::Pipe) => false,
        _ => true,
    }
}

/// What a carrier rolls or floats on: his vehicle, and the wagons that wear out behind an
/// engine. A horse is a beast and no vehicle, so a pack is taken off it at the cart.
fn vehicles<'a>(c: &'a Carrier, all: &'a Catalogue) -> impl Iterator<Item = GoodId> + 'a {
    let is = move |g: &GoodId| all.goods.get(*g).is_some_and(|g| g.family == "vehicle");
    c.vehicle.into_iter().chain(c.burns.iter().map(|b| b.0)).filter(is)
}

/// Puts kinds together on which a load can stay in its vehicle.
fn families(rates: &Rates, all: &Catalogue) -> (Vec<u8>, usize) {
    let kinds = all.way_kinds.rows();
    let n = kinds.len();
    let best: Vec<Vec<GoodId>> = kinds
        .iter()
        .enumerate()
        .map(|(i, k)| {
            let c = rates.by_kind.get(WayKindId::new(i)).map_or(0, |r| r.carrier as usize);
            k.carriers.get(c).map(|c| vehicles(c, all).collect()).unwrap_or_default()
        })
        .collect();
    let any: Vec<Vec<GoodId>> = kinds.iter().map(|k| k.carriers.iter().flat_map(|c| vehicles(c, all)).collect()).collect();
    let shares = |a: &[GoodId], b: &[GoodId]| a.iter().any(|g| b.contains(g));
    let mut of: Vec<usize> = (0..=n).collect();
    let join = |of: &mut Vec<usize>, a: usize, b: usize| {
        let (x, y) = (of[a].min(of[b]), of[a].max(of[b]));
        for f in of.iter_mut() { if *f == y { *f = x; } }
    };
    for a in 0..n {
        // On somebody's back it goes on from the open ground on to a path, and back.
        if kinds[a].medium == Medium::Road && best[a].is_empty() { join(&mut of, a, n); }
        for b in a + 1..n {
            // The best cart here can go on over there, though another is better there.
            if shares(&best[a], &any[b]) || shares(&best[b], &any[a]) { join(&mut of, a, b); }
        }
    }
    let mut names: Vec<usize> = of.clone();
    names.sort_unstable();
    names.dedup();
    let place = |f: usize| names.binary_search(&f).unwrap_or(0) as u8;
    (of.iter().map(|f| place(*f)).collect(), names.len())
}
