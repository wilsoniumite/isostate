//! What the land is called: its rivers, lakes, bays, headlands, hills, woods, moors and
//! plains, and the region itself (design page 14, "Names").
//!
//! A name is made of what one sees there first and of who came there, by the same words from
//! which towns are named, so names in the desert and in the jungle differ by themselves. Those
//! of the land are old on the first day. They hang on nothing that ever changes (the shape of
//! the ground, its sky, the first day's tracts), so they are never kept: whoever asks first has
//! them worked out, and every copy of the land then shares them.
//!
//! A country, such as a range of hills or a fen, is a patch of neighbouring tracts of one kind.
//! What is too small to be told of has no name.

use crate::{Land, ReachEnd, TractId, Under, Wet};
use base::*;
use rayon::prelude::*;
use std::collections::BTreeSet;

/// What kind of thing has the name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum LieKind { River, Lake, Bay, Head, Island, Summit, Mountains, Hills, Woods, Moor, Fen, Desert, Plain, Vale }

impl LieKind {
    /// Water, for whoever writes the names of water in another ink.
    pub fn is_water(self) -> bool { matches!(self, LieKind::River | LieKind::Lake | LieKind::Bay) }
    /// The key of its words.
    pub fn word(self) -> &'static str {
        match self {
            LieKind::River => "land.is.river",
            LieKind::Lake => "land.is.lake",
            LieKind::Bay => "land.is.bay",
            LieKind::Head => "land.is.head",
            LieKind::Island => "land.is.island",
            LieKind::Summit => "land.is.summit",
            LieKind::Mountains => "land.is.mountains",
            LieKind::Hills => "land.is.hills",
            LieKind::Woods => "land.is.woods",
            LieKind::Moor => "land.is.moor",
            LieKind::Fen => "land.is.fen",
            LieKind::Desert => "land.is.desert",
            LieKind::Plain => "land.is.plain",
            LieKind::Vale => "land.is.vale",
        }
    }
}

/// Something of the land with a name of its own.
#[derive(Clone, Debug)]
pub struct Lie {
    pub kind: LieKind,
    pub name: String,
    /// The bare name, for what is called after it: Tarrow of the River Tarrow.
    pub root: String,
    /// Where its name stands. A river has several such places along its course.
    pub at: Vec<Spot>,
    /// Of a river: which stretch of it each of those places lies on.
    pub reach: Vec<ReachId>,
    /// How far it reaches: the length of a river, or the side of a square as large.
    pub km: f64,
    /// The height of a summit or a lake.
    pub high_m: f32,
}

/// Every name the land has. Ask [`Land::names`].
#[derive(Clone, Debug, Default)]
pub struct Named {
    /// The region as a whole.
    pub region: String,
    pub all: Vec<Lie>,
    rivers: Vec<Option<u32>>,
    /// Of each stretch: how wide its river is where it is widest, whether it has a name or not.
    widest: Vec<f32>,
    lakes: Vec<Option<u32>>,
    countries: Vec<Option<u32>>,
    islands: Vec<Option<u32>>,
}

const NONE: u32 = u32::MAX;
/// Shorter rivers are the brook behind somebody's house.
const RIVER_KM: f64 = 7.0;
/// Along a long river its name is written again after so many kilometres.
const AGAIN_KM: f64 = 22.0;
/// The smallest country, and the size above which one is told in two, in square kilometres.
const COUNTRY_KM2: f64 = 45.0;
const LARGE_KM2: f64 = 2600.0;

impl Named {
    pub fn river(&self, reach: ReachId) -> Option<&Lie> { self.one(&self.rivers, reach.index()) }
    /// Metres across the river that a stretch is a part of, where that is widest, from its spring to where it runs into a stronger one. From afar
    /// the narrow ones cannot be seen, and this is the same for all of a river.
    pub fn widest_m(&self, reach: ReachId) -> f32 { self.widest.get(reach.index()).copied().unwrap_or(0.0) }
    pub fn lake(&self, lake: LakeId) -> Option<&Lie> { self.one(&self.lakes, lake.index()) }
    /// The range, moor, wood or vale a piece of land belongs to.
    pub fn country(&self, land: &Land, tract: TractId) -> Option<&Lie> { self.one(&self.countries, first(land, tract).index()) }
    pub fn island(&self, land: &Land, tract: TractId) -> Option<&Lie> { self.one(&self.islands, first(land, tract).index()) }
    /// The summit or the headland that stands on a piece of land.
    pub fn point(&self, land: &Land, tract: TractId) -> Option<&Lie> {
        let edge = &land.tracts.get(tract)?.edge;
        let bounds = edge.bounds();
        self.all.iter().filter(|l| matches!(l.kind, LieKind::Summit | LieKind::Head)).find(|l| l.at.first().is_some_and(|at| bounds.holds(*at) && edge.holds(*at)))
    }
    fn one(&self, of: &[Option<u32>], i: usize) -> Option<&Lie> { of.get(i).copied().flatten().and_then(|n| self.all.get(n as usize)) }
}

/// The piece of the first day that a tract was cut from.
fn first(land: &Land, mut tract: TractId) -> TractId {
    while let Some(from) = land.tracts.get(tract).and_then(|t| t.from) { tract = from; }
    tract
}

// ---------------------------------------------------------------- what one sees

/// What one sees from a spot.
#[derive(Default)]
pub struct Sight {
    pub river: f64, pub wades: bool, pub mouth: bool, pub meeting: bool, pub sea: bool, pub head: bool, pub lake: bool,
    pub marsh: bool, pub poor: bool, pub high: bool, pub steep: bool, pub hollow: bool, pub rich: bool,
    pub cold: bool, pub cool: bool, pub warm: bool, pub hot: bool, pub dry: bool, pub wet: bool, pub desert: bool, pub falls: bool,
}

pub fn see(land: &Land, at: Spot) -> Sight {
    let mut s = Sight::default();
    let Some(under) = land.under(at) else { return s };
    let t = &land.tracts[under.tract];
    if let Some((r, m)) = land.river_from(at) {
        if m < 500.0 {
            let r = &land.reaches[r];
            s.river = r.wide_m as f64;
            s.wades = r.deep_m < 1.6;
            s.falls = r.fall_m as f64 / r.line.length_m().max(1.0) > 0.008;
            let end = r.line.0.last().copied().unwrap_or(at);
            s.mouth = r.ends == ReachEnd::Sea && end.far(at) < 2500.0;
            let start = r.line.0.first().copied().unwrap_or(at);
            let joins = |e: Spot| land.reaches.iter().filter(|(_, o)| o.line.0.last() == Some(&e)).count() > 1;
            s.meeting = (end.far(at) < 900.0 && joins(end)) || (start.far(at) < 900.0 && joins(start));
        }
    }
    let round: Vec<Option<Under>> = (0..12).map(|k| land.under(at.step(maths::TAU * k as f64 / 12.0, 700.0))).collect();
    let seas = round.iter().flatten().filter(|u| u.wet == Wet::Sea).count();
    s.sea = seas > 0;
    s.head = seas >= 7;
    s.lake = round.iter().flatten().any(|u| matches!(u.wet, Wet::Lake(_)));
    let mean = round.iter().flatten().map(|u| u.height_m as f64).sum::<f64>() / round.iter().flatten().count().max(1) as f64;
    s.high = under.height_m as f64 > mean + 25.0;
    s.hollow = (under.height_m as f64) < mean - 25.0;
    s.steep = t.slope > 0.16;
    s.marsh = t.wet > 0.65;
    s.poor = t.soil < 0.35 && t.height_m > 150.0;
    s.rich = t.soil > 0.6;
    sky(&mut s, t);
    s
}

fn sky(s: &mut Sight, t: &crate::Tract) {
    let coldest = t.warmth_c.iter().fold(f32::MAX, |a, b| a.min(*b));
    let warmest = t.warmth_c.iter().fold(f32::MIN, |a, b| a.max(*b));
    let rain: f32 = t.rain_mm.iter().sum();
    s.desert = rain < 280.0 && warmest > 18.0;
    s.dry = rain < 550.0;
    s.wet = rain > 1400.0;
    s.hot = coldest > 15.0;
    s.warm = !s.hot && coldest > 4.0 && warmest > 20.0;
    s.cold = coldest < -6.0;
    s.cool = !(s.hot || s.warm || s.cold);
}

pub type Words<'a> = Vec<(&'a str, f64)>;

pub fn put<'a>(to: &mut Words<'a>, weight: f64, words: &[&'a str]) {
    let each = weight / words.len().max(1) as f64;
    to.extend(words.iter().map(|w| (*w, each)));
}

/// The first half of a name, by how likely each is.
pub fn first_words(s: &Sight) -> Words<'static> {
    let mut w = Words::new();
    put(&mut w, 2.0, &["Old", "Long", "Broad", "High", "Low", "Fair", "White", "Black", "Grey", "Red", "Green", "Still", "Stony", "Bright", "Dark", "Hollow"]);
    // People who came first, half forgotten.
    put(&mut w, 1.6, &["Gar", "Wulf", "Hal", "Osric", "Ead", "Leof", "Tor", "Ulf", "Brand", "Sten", "Cuth", "Aldwin", "Edra", "Hild", "Wen", "Mar"]);
    put(&mut w, 0.5, &["Strat", "Street", "Cross", "Weather", "Wind", "Rain"]);
    if s.cool { put(&mut w, 2.4, &["Oak", "Ash", "Elm", "Birch", "Alder", "Hazel", "Thorn", "Holly", "Rowan", "Willow", "Hart", "Fox", "Otter", "Heron", "Raven", "Hare", "Crane", "Badger"]); }
    if s.cold { put(&mut w, 3.0, &["Pine", "Fir", "Larch", "Birch", "Frost", "Snow", "Elk", "Bear", "Wolf", "Raven", "Ice", "North", "Cold", "Winter", "Lynx"]); }
    if s.warm { put(&mut w, 2.6, &["Olive", "Cypress", "Cedar", "Fig", "Vine", "Thyme", "Almond", "Laurel", "Swallow", "Lark", "Amber", "Myrtle", "Sun"]); }
    if s.hot && s.wet { put(&mut w, 3.4, &["Fern", "Cane", "Palm", "Teak", "Orchid", "Ibis", "Parrot", "Liana", "Mango", "Ebony", "Tapir", "Rain", "Heron"]); }
    if s.hot && !s.wet { put(&mut w, 2.8, &["Acacia", "Baobab", "Grass", "Lion", "Crane", "Ochre", "Tawny", "Termite", "Dust", "Gazelle"]); }
    if s.desert { put(&mut w, 4.0, &["Dune", "Salt", "Sand", "Palm", "Tamarisk", "Amber", "Ochre", "Falcon", "Sun", "Dry", "Dust", "Agate"]); }
    if s.sea { put(&mut w, 1.6, &["Gull", "Seal", "Salt", "Storm", "Foam", "Wrack", "Herring", "Tide", "Shingle"]); }
    if s.river > 0.0 { put(&mut w, 0.9, &["Reed", "Swan", "Otter", "Trout", "Pike", "Deep", "Swift", "Eel", "Kingfisher"]); }
    if s.steep { put(&mut w, 1.4, &["Crag", "Eagle", "Ram", "Stone", "Echo", "Cloud"]); }
    if s.marsh { put(&mut w, 1.2, &["Reed", "Moss", "Bittern", "Mire", "Black"]); }
    if s.rich { put(&mut w, 0.9, &["Barley", "Corn", "Clover", "Ox", "Honey", "Orchard", "Meadow"]); }
    w
}

/// Two old words as one, if anybody could say it.
pub fn join(first: &str, last: &str) -> Option<String> {
    let end = first.chars().last()?;
    let begin = last.chars().next()?;
    // Nobody can say Elmmere or Darkkirk twice running.
    if end == begin { return None; }
    let vowel = |c: char| "aeiouy".contains(c);
    if vowel(end) && vowel(begin) { return None; }
    if first.to_lowercase().ends_with(last) || first.len() + last.len() > 14 { return None; }
    Some(format!("{first}{last}"))
}

pub fn pick<'a>(words: &Words<'a>, luck: Chance) -> &'a str {
    let weights: Vec<f64> = words.iter().map(|w| w.1).collect();
    luck.pick(&weights).map_or("Old", |i| words[i].0)
}

/// Rivers, hills and countries there really are that these words would make.
const REAL: &[&str] = &[
    "Alden", "Arden", "Calder", "Derwent", "Dover", "Severn", "Tamar", "Tavy", "Tiber", "Volga", "Wear", "Wye", "Eden", "Esk", "Nidd", "Ouse", "Trent", "Thames", "Elbe", "Oder",
    "Weser", "Loire", "Rhone", "Black Hills", "Blackwater", "Whitewater", "Redwater", "Black Forest", "Black Mountains", "White Mountains", "Green Mountains", "Broad Bay", "Long Island",
    "Long Bay", "Green Bay", "Shingle Head", "Salt Lake", "Deepwater", "Marland", "Wenland", "Greenland", "Highland", "Lowland", "Arran", "Arwen", "Morwen", "Torridon", "Kelvin",
];

// ---------------------------------------------------------------- the naming

struct Namer<'a> { land: &'a Land, taken: BTreeSet<String>, luck: Chance }

impl Namer<'_> {
    fn free(&mut self, name: &str) -> bool { !REAL.iter().any(|r| r.eq_ignore_ascii_case(name)) && self.taken.insert(name.to_string()) }

    /// A river's name is the oldest there is, and nobody knows any more what it means.
    fn old(&mut self, key: Key) -> String {
        const BEGIN: [&str; 24] = ["Tar", "Der", "Wen", "Ar", "Nid", "Al", "Cal", "El", "Lun", "Or", "Sev", "Ber", "Is", "Tam", "Wey", "Mor", "Eth", "Cam", "Far", "Hur", "Yar", "Vel", "Sul", "Dun"];
        const END: [&str; 14] = ["ow", "ent", "en", "a", "ill", "er", "on", "ey", "ick", "une", "eth", "ock", "ane", "ive"];
        for i in 0.. {
            let luck = self.luck.who(key).nth(i).why("an old name");
            let mut name = format!("{}{}", BEGIN[luck.why("begin").below(24) as usize], END[luck.why("end").below(14) as usize]);
            // There are three hundred of these; beyond that one is told from the other.
            if i > 60 { name = format!("{} {name}", ["Upper", "Nether", "Little", "West", "East"][(i % 5) as usize]); }
            if self.free(&name) { return name; }
        }
        unreachable!("there is no end to the numbers")
    }

    /// Two words from what one sees there: what it is like, and what it is.
    fn seen(&mut self, key: Key, at: Spot, last: &[&str], apart: bool) -> (String, String) {
        let sight = see(self.land, at);
        self.told(key, &sight, last, apart)
    }
    fn told(&mut self, key: Key, sight: &Sight, last: &[&str], apart: bool) -> (String, String) {
        let words = first_words(sight);
        for i in 0i64.. {
            let luck = self.luck.who(key).nth(i).why("name of the land");
            let (a, b) = (pick(&words, luck.why("first")), last[luck.why("last").below(last.len().max(1) as u64) as usize]);
            let name = if apart { Some(format!("{a} {b}")) } else { join(a, b) };
            let Some(name) = name else { continue };
            let name = if i > 200 { format!("{} {name}", ["Upper", "Nether", "Little", "Great", "Far"][(i % 5) as usize]) } else { name };
            // Words that end alike and stand apart, such as Stony Stones, are nobody's name.
            if apart && b.to_lowercase().contains(&a.to_lowercase()) { continue; }
            if self.free(&name) { return (name, a.to_string()); }
            if i > 4000 { let old = self.old(key); return (format!("{old} {b}"), old); }
        }
        unreachable!("there is no end to the numbers")
    }
}

/// All names of a land. The same for the same land, whenever and wherever it is asked.
pub(crate) fn all(land: &Land) -> Named {
    let mut out = Named { rivers: vec![None; land.reaches.len()], widest: vec![0.0; land.reaches.len()], lakes: vec![None; land.lakes.len()], countries: vec![None; land.tracts.len()], islands: vec![None; land.tracts.len()], ..Default::default() };
    if land.tracts.is_empty() { return out; }
    let mut n = Namer { land, taken: BTreeSet::new(), luck: Chance::new(key_of("the names of the land").0) };
    let whole = land.tracts.ids().next().map_or(key_of("nothing"), |t| land.tracts[t].key);
    let root = n.old(whole);
    out.region = match n.luck.who(whole).why("a region").below(4) {
        0 => format!("{root}land"),
        1 => format!("{root}mark"),
        2 => format!("{root} Country"),
        _ => format!("{root}shire"),
    };
    rivers(land, &mut n, &mut out);
    lakes(land, &mut n, &mut out);
    islands(land, &mut n, &mut out);
    bays(land, &mut n, &mut out);
    heads(land, &mut n, &mut out);
    countries(land, &mut n, &mut out);
    summits(land, &mut n, &mut out);
    out
}

/// A river keeps its name upstream along the stronger of two arms, and the weaker has a name
/// of its own.
fn rivers(land: &Land, n: &mut Namer, out: &mut Named) {
    let many = land.reaches.len();
    let water = |r: usize| land.reaches.rows()[r].flow.iter().sum::<f32>() / 12.0;
    let mut up: Vec<Vec<usize>> = vec![Vec::new(); many];
    let mut mouths: Vec<usize> = Vec::new();
    for (id, r) in land.reaches.iter() {
        match r.down { Some(d) if d.index() < many && d != id => up[d.index()].push(id.index()), _ => mouths.push(id.index()) }
    }
    // Each river as its reaches from the mouth up.
    let mut courses: Vec<Vec<usize>> = Vec::new();
    let mut seen = vec![false; many];
    while let Some(mouth) = mouths.pop() {
        let mut course = Vec::new();
        let mut at = Some(mouth);
        while let Some(r) = at.filter(|r| !seen[*r]) {
            seen[r] = true;
            course.push(r);
            let main = up[r].iter().copied().max_by(|a, b| water(*a).total_cmp(&water(*b)).then(b.cmp(a)));
            mouths.extend(up[r].iter().copied().filter(|u| Some(*u) != main));
            at = main;
        }
        courses.push(course);
    }
    for c in &courses {
        let widest = c.iter().map(|r| land.reaches.rows()[*r].wide_m).fold(0.0, f32::max);
        for r in c { out.widest[*r] = widest; }
    }
    let long = |c: &Vec<usize>| c.iter().map(|r| land.reaches.rows()[*r].line.length_m()).sum::<f64>() / 1000.0;
    let mut courses: Vec<(f32, f64, Vec<usize>)> = courses.into_iter().filter(|c| !c.is_empty()).map(|c| (water(c[0]), long(&c), c)).filter(|c| c.1 >= RIVER_KM).collect();
    courses.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.2[0].cmp(&b.2[0])));
    for (flow, km, course) in courses {
        let rows = land.reaches.rows();
        let key = rows[course[0]].key;
        let middle = &rows[course[course.len() / 2]].line.0;
        let at = middle.get(middle.len() / 2).copied().unwrap_or_default();
        // A great river has an old name. A beck is called after what drinks from it.
        let great = flow > 4.0 || km > 35.0;
        let sight = see(land, at);
        let (name, root) = if great || n.luck.who(key).why("an old river").happens(0.25) {
            let old = n.old(key);
            (format!("River {old}"), old)
        } else {
            let last: &[&str] = if sight.desert { &["wash", "gully", "creek"] } else if sight.hot { &["creek", "water", "run"] } else if sight.cold || sight.steep { &["beck", "burn", "gill", "water"] } else { &["brook", "bourne", "beck", "burn", "water"] };
            let (name, _) = n.told(key, &sight, last, false);
            (name.clone(), name)
        };
        let id = out.all.len() as u32;
        for r in &course { out.rivers[*r] = Some(id); }
        // Its name stands along its course, the first time well above the mouth.
        let (mut stands, mut reach) = (Vec::new(), Vec::new());
        let (mut gone, mut next) = (0.0, (km / 2.0).min(AGAIN_KM / 2.0));
        for r in &course {
            let line = &rows[*r].line;
            let here = line.length_m() / 1000.0;
            while next < gone + here {
                // Reaches run down and the course is told from the mouth up.
                if let Some((s, _)) = line.at((here - (next - gone)) * 1000.0) { stands.push(s); reach.push(ReachId::new(*r)); }
                next += AGAIN_KM;
            }
            gone += here;
        }
        if stands.is_empty() { stands.push(at); reach.push(ReachId::new(course[course.len() / 2])); }
        out.all.push(Lie { kind: LieKind::River, name, root, at: stands, reach, km, high_m: 0.0 });
    }
}

fn lakes(land: &Land, n: &mut Namer, out: &mut Named) {
    let mut lakes: Vec<(f64, usize)> = land.lakes.iter().filter(|(_, l)| l.dam.is_none()).map(|(id, l)| (l.edge.area_m2() / 1.0e6, id.index())).filter(|l| l.0 > 0.15).collect();
    lakes.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    for (km2, i) in lakes {
        let lake = &land.lakes.rows()[i];
        let shore = lake.edge.0.first().copied().unwrap_or_default();
        let sight = see(land, shore);
        let (name, root) = if km2 > 60.0 {
            let old = n.old(lake.key);
            (format!("Lake {old}"), old)
        } else {
            let last: &[&str] = if lake.salt { &["pan", "salt", "flats"] } else if sight.hot { &["pool", "lagoon", "water"] } else if sight.steep || sight.high { &["tarn", "water", "mere"] } else { &["mere", "water", "broad"] };
            n.told(lake.key, &sight, last, lake.salt || sight.hot)
        };
        out.lakes[i] = Some(out.all.len() as u32);
        let mut at = lake.edge.middle();
        if !lake.edge.holds(at) { at = shore; }
        out.all.push(Lie { kind: LieKind::Lake, name, root, at: vec![at], reach: Vec::new(), km: maths::sqrt(km2), high_m: lake.level_m });
    }
}

/// The first day's tracts with whoever lies beside them.
struct Net { ids: Vec<TractId>, beside: Vec<Vec<(usize, f32)>> }

fn net(land: &Land) -> Net {
    let ids: Vec<TractId> = land.tracts.iter().filter(|(_, t)| t.from.is_none()).map(|(id, _)| id).collect();
    let mut place = vec![NONE; land.tracts.len()];
    for (i, id) in ids.iter().enumerate() { place[id.index()] = i as u32; }
    let beside = ids
        .iter()
        .map(|id| {
            let mut all: Vec<(usize, f32)> = land.tracts[*id].beside.iter().map(|b| (place[first(land, b.tract).index()] as usize, b.border_m)).collect();
            all.sort_by_key(|b| b.0);
            all.dedup_by(|b, a| { let same = a.0 == b.0; if same { a.1 += b.1; } same });
            all
        })
        .collect();
    Net { ids, beside }
}

/// Patches of neighbours that are of one kind, each with its places in the net.
fn patches<K: Copy + PartialEq>(net: &Net, kind: &[Option<K>]) -> Vec<(K, Vec<usize>)> {
    let mut seen = vec![false; kind.len()];
    let mut out = Vec::new();
    for i in 0..kind.len() {
        let Some(k) = kind[i].filter(|_| !seen[i]) else { continue };
        seen[i] = true;
        let mut patch = vec![i];
        let mut next = 0;
        while next < patch.len() {
            for (j, _) in &net.beside[patch[next]] {
                if !seen[*j] && kind[*j] == Some(k) { seen[*j] = true; patch.push(*j); }
            }
            next += 1;
        }
        out.push((k, patch));
    }
    out
}

fn is_sea(land: &Land, id: TractId) -> bool { land.wet(land.tracts[id].middle) == Some(Wet::Sea) }
fn km2(land: &Land, net: &Net, patch: &[usize]) -> f64 { patch.iter().map(|i| land.tracts[net.ids[*i]].area_m2 as f64).sum::<f64>() / 1.0e6 }

/// The tract of a patch that lies nearest to its middle, for a name has to stand on what it names.
fn heart(land: &Land, net: &Net, patch: &[usize]) -> TractId {
    let (mut x, mut y, mut all) = (0.0, 0.0, 0.0);
    for i in patch {
        let t = &land.tracts[net.ids[*i]];
        let (m, w) = (t.middle.m(), t.area_m2 as f64);
        x += m.0 * w;
        y += m.1 * w;
        all += w;
    }
    let middle = Spot::from_m(x / all.max(1.0), y / all.max(1.0));
    let near = patch.iter().min_by(|a, b| land.tracts[net.ids[**a]].middle.far(middle).total_cmp(&land.tracts[net.ids[**b]].middle.far(middle)).then(a.cmp(b)));
    net.ids[near.copied().unwrap_or(0)]
}

fn islands(land: &Land, n: &mut Namer, out: &mut Named) {
    let net = net(land);
    let dry: Vec<Option<()>> = net.ids.par_iter().map(|id| (!is_sea(land, *id)).then_some(())).collect();
    let mut lands: Vec<(f64, Vec<usize>)> = patches(&net, &dry).into_iter().map(|(_, p)| (km2(land, &net, &p), p)).collect();
    lands.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1[0].cmp(&b.1[0])));
    // The largest is the land itself, and what goes on beyond the edge of the region is not
    // known to be an island.
    let edge = land.region.outline.bounds().grown(-4000.0);
    for (area, patch) in lands.into_iter().skip(1) {
        if area < 2.0 || patch.iter().any(|i| !edge.holds(land.tracts[net.ids[*i]].middle)) { continue; }
        let heart = heart(land, &net, &patch);
        let (key, at) = (land.tracts[heart].key, land.tracts[heart].middle);
        let (name, root) = if area > 250.0 {
            let old = n.old(key);
            (format!("Isle of {old}"), old)
        } else {
            n.seen(key, at, if area > 30.0 { &["Island", "Isle", "Holm"] } else { &["Holm", "Skerry", "Isle", "Eyot"] }, true)
        };
        let id = out.all.len() as u32;
        for i in &patch { out.islands[net.ids[*i].index()] = Some(id); }
        out.all.push(Lie { kind: LieKind::Island, name, root, at: vec![at], reach: Vec::new(), km: maths::sqrt(area), high_m: 0.0 });
    }
}

/// Sea with land most of the way round: looked for on a grid, and the parts that hang together
/// are one bay.
fn bays(land: &Land, n: &mut Namer, out: &mut Named) {
    // A gulf that takes a day to cross looks like open sea from its middle to whoever sees no
    // farther than a bay is wide, so there are two looks: with large steps, and with small.
    bays_of(land, n, out, 8000.0, 700.0);
    bays_of(land, n, out, 3000.0, 18.0);
}

/// `step_m` is the side of a square of the grid, and shore counts within some five of them.
fn bays_of(land: &Land, n: &mut Namer, out: &mut Named, step_m: f64, least_km2: f64) {
    let b = land.region.outline.bounds();
    let ((x0, y0), (x1, y1)) = (b.lo.m(), b.hi.m());
    let (wide, tall) = (((x1 - x0) / step_m).max(1.0) as usize, ((y1 - y0) / step_m).max(1.0) as usize);
    let at = |i: usize| Spot::from_m(x0 + (i % wide) as f64 * step_m + step_m / 2.0, y0 + (i / wide) as f64 * step_m + step_m / 2.0);
    // In how many of sixteen directions there is land within some kilometres.
    let shut: Vec<u8> = (0..wide * tall)
        .into_par_iter()
        .map(|i| {
            if land.wet(at(i)) != Some(Wet::Sea) { return 0; }
            (0..16).filter(|k| (1..=7).any(|s| land.wet(at(i).step(maths::TAU * *k as f64 / 16.0, s as f64 * step_m * 0.7)).is_some_and(|w| w != Wet::Sea))).count() as u8
        })
        .collect();
    let mut seen = vec![false; shut.len()];
    let mut found: Vec<Vec<usize>> = Vec::new();
    for i in 0..shut.len() {
        if shut[i] < 11 || seen[i] { continue; }
        seen[i] = true;
        let (mut bay, mut next) = (vec![i], 0);
        while next < bay.len() {
            let (x, y) = (bay[next] % wide, bay[next] / wide);
            for (nx, ny) in [(x.wrapping_sub(1), y), (x + 1, y), (x, y.wrapping_sub(1)), (x, y + 1)] {
                let j = ny.wrapping_mul(wide).wrapping_add(nx);
                if nx < wide && ny < tall && shut[j] >= 11 && !seen[j] { seen[j] = true; bay.push(j); }
            }
            next += 1;
        }
        if bay.len() as f64 * step_m * step_m / 1.0e6 >= least_km2 { found.push(bay); }
    }
    found.sort_by_key(|b| (std::cmp::Reverse(b.len()), b[0]));
    for bay in found {
        let area = bay.len() as f64 * step_m * step_m / 1.0e6;
        // Its name stands where the shore is farthest off on all sides.
        let (mx, my) = bay.iter().map(|i| at(*i).m()).fold((0.0, 0.0), |s, m| (s.0 + m.0, s.1 + m.1));
        let middle = Spot::from_m(mx / bay.len() as f64, my / bay.len() as f64);
        let stands = bay.iter().map(|i| at(*i)).min_by(|a, b| a.far(middle).total_cmp(&b.far(middle)).then(a.cmp(b))).unwrap_or(middle);
        let key = land.tract_at(stands).map_or(key_of("a bay"), |t| land.tracts[first(land, t)].key).and(bay[0] as u64);
        let closed = bay.iter().filter(|i| shut[**i] >= 15).count() * 2 > bay.len();
        // What people see of it they see from its shore.
        let shore = (0..16).filter_map(|k| (1..=7).map(|s| stands.step(maths::TAU * k as f64 / 16.0, s as f64 * step_m * 0.7)).find(|p| land.wet(*p).is_some_and(|w| w != Wet::Sea))).min_by(|a, b| a.far(stands).total_cmp(&b.far(stands)));
        let (name, root) = if area > 900.0 {
            let old = n.old(key);
            (if closed { format!("The Sound of {old}") } else { format!("Gulf of {old}") }, old)
        } else {
            n.seen(key, shore.unwrap_or(stands), if closed { &["Sound", "Firth", "Water"] } else if area < 60.0 { &["Cove", "Bay", "Haven"] } else { &["Bay", "Bay", "Bight"] }, true)
        };
        out.all.push(Lie { kind: LieKind::Bay, name, root, at: vec![stands], reach: Vec::new(), km: maths::sqrt(area), high_m: 0.0 });
    }
}

/// Land with sea nearly all round. The boldest within some kilometres has the name.
fn heads(land: &Land, n: &mut Namer, out: &mut Named) {
    const APART_M: f64 = 14_000.0;
    let mut all: Vec<(usize, TractId)> = land
        .tracts
        .rows()
        .par_iter()
        .enumerate()
        .filter(|(_, t)| t.from.is_none() && t.by_sea)
        .filter_map(|(i, t)| {
            let id = TractId(i as u32);
            if is_sea(land, id) { return None; }
            let round = (0..24).filter(|k| land.wet(t.middle.step(maths::TAU * *k as f64 / 24.0, 3500.0)) == Some(Wet::Sea)).count();
            (15..24).contains(&round).then_some((round, id))
        })
        .collect();
    all.sort_by_key(|a| (std::cmp::Reverse(a.0), a.1));
    let mut taken: Vec<Spot> = Vec::new();
    for (_, id) in all {
        let t = &land.tracts[id];
        if taken.iter().any(|s| s.far(t.middle) < APART_M) || out.islands[id.index()].is_some() { continue; }
        taken.push(t.middle);
        let sight = see(land, t.middle);
        let (name, root) = n.told(t.key, &sight, if sight.hot || sight.warm { &["Point", "Cape", "Head"] } else { &["Ness", "Head", "Point", "Bill"] }, true);
        out.all.push(Lie { kind: LieKind::Head, name, root, at: vec![t.middle], reach: Vec::new(), km: 4.0, high_m: 0.0 });
    }
}

/// What kind of country a tract is in, by itself.
fn kind_of(land: &Land, id: TractId) -> Option<LieKind> {
    let t = &land.tracts[id];
    if !matches!(land.wet(t.middle), Some(Wet::Dry | Wet::River(_))) { return None; }
    let mut s = Sight::default();
    sky(&mut s, t);
    let warmest = t.warmth_c.iter().fold(f32::MIN, |a, b| a.max(*b));
    let rain: f32 = t.rain_mm.iter().sum();
    Some(if t.slope > 0.22 || t.height_m > 1500.0 {
        LieKind::Mountains
    } else if s.desert {
        LieKind::Desert
    } else if t.wet > 0.7 && t.slope < 0.04 {
        LieKind::Fen
    } else if t.slope > 0.10 {
        LieKind::Hills
    } else if t.soil < 0.35 && t.height_m > 150.0 && !s.hot {
        LieKind::Moor
    } else if rain > 420.0 && warmest > 10.0 && t.soil < 0.5 {
        // The best soil was cleared so long ago that nobody calls it a wood.
        LieKind::Woods
    } else if s.dry {
        LieKind::Plain
    } else {
        LieKind::Vale
    })
}

fn countries(land: &Land, n: &mut Namer, out: &mut Named) {
    let net = net(land);
    let mut kind: Vec<Option<LieKind>> = net.ids.par_iter().map(|id| kind_of(land, *id)).collect();
    // One steep field does not make a range: each piece goes with most of what lies round it.
    for _ in 0..4 {
        kind = (0..kind.len())
            .into_par_iter()
            .map(|i| {
                let own = kind[i]?;
                let mut said: Vec<(LieKind, f32)> = vec![(own, land.tracts[net.ids[i]].edge.round_m() as f32 * 0.35)];
                for (j, border) in &net.beside[i] {
                    let Some(k) = kind[*j] else { continue };
                    match said.iter_mut().find(|s| s.0 == k) { Some(s) => s.1 += border, None => said.push((k, *border)) }
                }
                said.into_iter().max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0))).map(|s| s.0)
            })
            .collect();
    }
    let mut found: Vec<(f64, LieKind, Vec<usize>)> = Vec::new();
    for (k, patch) in patches(&net, &kind) {
        for part in parted(land, &net, patch) {
            let area = km2(land, &net, &part);
            if area >= COUNTRY_KM2 { found.push((area, k, part)); }
        }
    }
    found.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.2[0].cmp(&b.2[0])));
    let mut called_after = BTreeSet::new();
    for (area, kind, patch) in found {
        let heart = heart(land, &net, &patch);
        let (key, at) = (land.tracts[heart].key, land.tracts[heart].middle);
        let mut sight = Sight::default();
        sky(&mut sight, &land.tracts[heart]);
        (sight.steep, sight.marsh, sight.rich) = (kind == LieKind::Mountains, kind == LieKind::Fen, kind == LieKind::Vale);
        // A vale has the name of the river that made it.
        let river = matches!(kind, LieKind::Vale | LieKind::Plain | LieKind::Fen).then(|| river_through(land, &net, &patch, out)).flatten().filter(|r| called_after.insert(*r));
        let (name, root) = if let Some(r) = river {
            let root = out.all[r as usize].root.clone();
            let name = match kind {
                LieKind::Vale => if root.len() < 8 && n.luck.who(key).why("a dale").happens(0.5) { join(&root, "dale").unwrap_or(format!("Vale of {root}")) } else { format!("Vale of {root}") },
                LieKind::Fen => format!("{root} Fen"),
                _ => format!("{root} Plain"),
            };
            n.taken.insert(name.clone());
            (name, root)
        } else {
            let last: &[&str] = match kind {
                LieKind::Mountains => &["Mountains", "Range", "Heights"],
                LieKind::Hills if sight.cool || sight.cold => &["Hills", "Fells", "Downs", "Wolds"],
                LieKind::Hills => &["Hills", "Ridges", "Hills"],
                LieKind::Woods if sight.hot => &["Forest", "Jungle", "Forest"],
                LieKind::Woods if area < 200.0 => &["Wood", "Chase", "Holt"],
                LieKind::Woods => &["Forest", "Weald", "Forest"],
                LieKind::Moor => &["Moor", "Heath", "Moors"],
                LieKind::Fen => &["Fen", "Marshes", "Levels", "Carrs"],
                LieKind::Desert => &["Desert", "Sands", "Waste"],
                LieKind::Plain if sight.hot => &["Savanna", "Plain", "Veld"],
                LieKind::Plain => &["Plain", "Levels", "Steppe"],
                _ => &["Vale", "Fields", "Lowlands"],
            };
            n.told(key, &sight, last, true)
        };
        let id = out.all.len() as u32;
        for i in &patch { out.countries[net.ids[*i].index()] = Some(id); }
        out.all.push(Lie { kind, name, root, at: vec![at], reach: Vec::new(), km: maths::sqrt(area), high_m: 0.0 });
    }
}

/// The named river with most of its shore in a patch.
fn river_through(land: &Land, net: &Net, patch: &[usize], out: &Named) -> Option<u32> {
    let mut rivers: Vec<(u32, u32)> = Vec::new();
    for i in patch {
        let Some(r) = land.tracts[net.ids[*i]].river.and_then(|r| out.rivers.get(r.index()).copied().flatten()) else { continue };
        match rivers.iter_mut().find(|x| x.0 == r) { Some(x) => x.1 += 1, None => rivers.push((r, 1)) }
    }
    rivers.into_iter().filter(|r| r.1 as usize * 12 > patch.len()).max_by(|a, b| a.1.cmp(&b.1).then(b.0.cmp(&a.0))).map(|r| r.0)
}

/// A country too large for one name, as the parts people tell it in: each piece goes to the
/// nearest of some hearts that lie as far from each other as they can.
fn parted(land: &Land, net: &Net, patch: Vec<usize>) -> Vec<Vec<usize>> {
    let area = km2(land, net, &patch);
    let many = (area / (LARGE_KM2 * 0.7)).ceil() as usize;
    if area < LARGE_KM2 || many < 2 { return vec![patch]; }
    let at = |i: usize| land.tracts[net.ids[i]].middle;
    let mut hearts = vec![at(patch[0])];
    // The first is only where one began to look.
    for k in 0..many {
        let next = patch.iter().copied().max_by(|a, b| {
            let near = |i: usize| hearts.iter().map(|h| h.far(at(i))).fold(f64::INFINITY, f64::min);
            near(*a).total_cmp(&near(*b)).then(b.cmp(a))
        });
        if let Some(i) = next { if k == 0 { hearts[0] = at(i); } else { hearts.push(at(i)); } }
    }
    let mut out = vec![Vec::new(); hearts.len()];
    for i in patch {
        let near = (0..hearts.len()).min_by(|a, b| hearts[*a].far(at(i)).total_cmp(&hearts[*b].far(at(i)))).unwrap_or(0);
        out[near].push(i);
    }
    out.retain(|p| !p.is_empty());
    out
}

/// A piece of land higher than everything for some kilometres round, and well above it.
fn summits(land: &Land, n: &mut Namer, out: &mut Named) {
    const ALONE_M: f64 = 6000.0;
    const ABOVE_M: f32 = 90.0;
    let mut high: Vec<(f32, TractId)> = land.tracts.iter().filter(|(_, t)| t.from.is_none() && t.height_m > ABOVE_M).map(|(id, t)| (t.height_m, id)).collect();
    high.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    // From the highest down, on a grid, so that each asks only its neighbours.
    let cell = |s: Spot| { let (x, y) = s.m(); ((x / ALONE_M).floor() as i64, (y / ALONE_M).floor() as i64) };
    let mut there: std::collections::BTreeMap<(i64, i64), Vec<Spot>> = Default::default();
    for (_, id) in high {
        let t = &land.tracts[id];
        let c = cell(t.middle);
        let lower = !(-1..=1).flat_map(|x| (-1..=1).map(move |y| (x, y))).any(|(x, y)| there.get(&(c.0 + x, c.1 + y)).is_some_and(|l| l.iter().any(|s| s.far(t.middle) < ALONE_M)));
        there.entry(c).or_default().push(t.middle);
        if !lower { continue; }
        // The top itself lies somewhere in the piece.
        let round = (0..12).map(|k| land.height(t.middle.step(maths::TAU * k as f64 / 12.0, ALONE_M * 0.7))).sum::<f32>() / 12.0;
        if t.height_m - round < ABOVE_M { continue; }
        let top = (0..5).flat_map(|r| (0..8).map(move |k| (r, k))).map(|(r, k)| t.middle.step(maths::TAU * k as f64 / 8.0, r as f64 * 180.0)).max_by(|a, b| land.height(*a).total_cmp(&land.height(*b))).unwrap_or(t.middle);
        let mut sight = see(land, top);
        sight.steep |= t.slope > 0.12;
        let last: &[&str] = if t.height_m > 1400.0 { &["Horn", "Peak", "Tooth", "Mount"] } else if sight.steep { &["Pike", "Crag", "Fell", "Tor", "Scar"] } else { &["Hill", "Law", "Knoll", "Beacon", "Rigg"] };
        let (name, root) = n.told(t.key, &sight, last, true);
        let name = if let Some(first) = name.strip_suffix(" Mount") { format!("Mount {first}") } else { name };
        out.all.push(Lie { kind: LieKind::Summit, name, root, at: vec![top], reach: Vec::new(), km: ((t.height_m - round) as f64 / 60.0).clamp(1.5, 25.0), high_m: land.height(top) });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Reach;

    /// Of a river that is narrow at its spring, wide in the middle and narrow again in a gorge, every stretch is as wide as it is at its widest; the brook that comes into it is a river of its own.
    #[test]
    fn a_river_is_one_from_its_spring_to_its_mouth() {
        let mut land = Land::default();
        let spot = |km: f64| Spot::from_m(km * 1000.0, 0.0);
        let mut add = |from: Spot, to: Spot, down: Option<u32>, wide_m: f32, flow: f32| {
            let ends = if down.is_some() { ReachEnd::River } else { ReachEnd::Sea };
            land.reaches.add(Reach { key: Key(wide_m as u64), line: Line(vec![from, to]), down: down.map(ReachId), ends, flow: [flow; 12], wide_m, deep_m: 1.0, fall_m: 5.0, tidal: false, salt: false })
        };
        let stem = [add(spot(0.0), spot(5.0), Some(1), 3.0, 1.0), add(spot(5.0), spot(10.0), Some(2), 20.0, 2.0), add(spot(10.0), spot(15.0), None, 9.0, 3.0)];
        let brook = add(Spot::from_m(5000.0, 2000.0), spot(5.0), Some(1), 4.0, 0.5);
        land.wake();
        let mut named = Named { rivers: vec![None; 4], widest: vec![0.0; 4], ..Named::default() };
        rivers(&land, &mut Namer { land: &land, taken: BTreeSet::new(), luck: Chance::new(1) }, &mut named);
        assert_eq!(stem.map(|r| named.widest_m(r)), [20.0; 3]);
        assert_eq!(named.widest_m(brook), 4.0);
    }
}
