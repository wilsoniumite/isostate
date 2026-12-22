//! Names for places. A name is made of two old words: what one sees there first, and what
//! kind of place it is. Oldmouth lies at the mouth of a river, Blackford at a ford,
//! Stratmoor by a moor. Both words are drawn from what the land at that spot is like, so
//! names in the desert and in the jungle sound different by themselves: there are palms
//! and dunes there and no birches. (The design leaves that open; I think the land should
//! say it, as it says everything else.)

use crate::place;
use base::*;
use land::{Land, Wet};

/// What one sees from the spot.
#[derive(Default)]
struct Sight {
    river: f64, wades: bool, mouth: bool, meeting: bool, sea: bool, head: bool, lake: bool,
    marsh: bool, poor: bool, high: bool, steep: bool, hollow: bool, rich: bool,
    cold: bool, cool: bool, warm: bool, hot: bool, dry: bool, wet: bool, desert: bool, falls: bool,
}

fn see(land: &Land, at: Spot) -> Sight {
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
            s.mouth = r.ends == land::ReachEnd::Sea && end.far(at) < 2500.0;
            let start = r.line.0.first().copied().unwrap_or(at);
            let joins = |e: Spot| land.reaches.iter().filter(|(_, o)| o.line.0.last() == Some(&e)).count() > 1;
            s.meeting = (end.far(at) < 900.0 && joins(end)) || (start.far(at) < 900.0 && joins(start));
        }
    }
    let round: Vec<Option<land::Under>> = (0..12).map(|k| land.under(at.step(maths::TAU * k as f64 / 12.0, 700.0))).collect();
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
    s
}

type Words = Vec<(&'static str, f64)>;

fn put(to: &mut Words, weight: f64, words: &[&'static str]) {
    let each = weight / words.len().max(1) as f64;
    to.extend(words.iter().map(|w| (*w, each)));
}

/// The first half of a name, by how likely each is.
fn first_words(s: &Sight) -> Words {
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

/// The second half: what kind of place it is. The rarer the thing, the likelier that the
/// place is called after it.
fn last_words(s: &Sight) -> Words {
    let mut w = Words::new();
    if s.mouth { put(&mut w, 7.0, &["mouth", "mouth", "bar", "haven"]); }
    if s.meeting { put(&mut w, 4.0, &["meet", "waters", "fork"]); }
    if s.head { put(&mut w, 5.0, &["ness", "head", "point", "foreland"]); }
    else if s.sea { put(&mut w, 4.0, &["haven", "hythe", "wick", "strand", "bay", "cove"]); }
    if s.lake { put(&mut w, 4.5, &["mere", "mere", "water"]); }
    if s.river >= 12.0 { put(&mut w, 4.0, if s.wades { &["ford", "ford", "wath"] } else { &["bridge", "ferry", "staithe"] }); }
    else if s.river > 0.0 { put(&mut w, 1.4, if s.falls { &["linn", "force", "mill"] } else { &["brook", "beck", "bourne"] }); }
    if s.marsh { put(&mut w, 3.0, &["fen", "moss", "carr", "marsh"]); }
    if s.poor { put(&mut w, 3.0, &["moor", "moor", "heath", "fell"]); }
    if s.steep { put(&mut w, 2.0, &["cliff", "scar", "tor", "crag"]); }
    if s.high { put(&mut w, 2.0, &["down", "law", "hill", "ridge"]); }
    if s.hollow { put(&mut w, 2.0, &["dale", "den", "combe", "bottom"]); }
    if s.desert { put(&mut w, 5.0, &["well", "wells", "sands", "rock", "gorge", "spring"]); return w; }
    if s.hot && s.wet { put(&mut w, 2.5, &["grove", "creek", "landing", "clearing", "bank"]); }
    else if s.hot { put(&mut w, 2.5, &["pan", "plain", "kraal", "kopje", "spring"]); }
    else { put(&mut w, 1.6, &["wood", "holt", "shaw", "hurst", "ley"]); }
    if !s.hot { put(&mut w, 2.4, &["field", "ham", "stead", "worth", "ton", "thorpe", "croft", "garth", "bury", "cote"]); }
    w
}

/// Towns there really are that two of these words would make.
const REAL: &[&str] = &[
    "Ashbourne", "Ashbury", "Ashby", "Ashfield", "Ashford", "Ashley", "Ashton", "Ashwood", "Blackburn", "Blackpool", "Blackrock", "Blackwater",
    "Blackwell", "Blackwood", "Broadbridge", "Broadwater", "Broadwell", "Cedarburg", "Cranbrook", "Cranfield", "Crossfield", "Crosshill", "Deepdale",
    "Eastbourne", "Fairfield", "Fairhaven", "Fairhope", "Fairwater", "Ferndale", "Fernwood", "Foxborough", "Foxton", "Garfield", "Garforth",
    "Greenfield", "Greenford", "Greenock", "Greensboro", "Greenville", "Greenwich", "Greenwood", "Halifax", "Halstead", "Halton", "Harefield",
    "Hartford", "Hartley", "Hartwell", "Hazelwood", "Highbury", "Highfield", "Highland", "Highwood", "Hollywood", "Lakewood", "Laurelton", "Longbridge",
    "Longfield", "Longford", "Longmont", "Longview", "Longwood", "Lowbridge", "Maidstone", "Marbury", "Marfield", "Marham", "Marley", "Marston", "Marton",
    "Marwick", "Newbury", "Newhaven", "Newport", "Northfield", "Northampton", "Northwood", "Norwich", "Oakdale", "Oakfield", "Oakham", "Oakhurst",
    "Oakley", "Oakwood", "Oldbury", "Oldham", "Oxford", "Palmdale", "Pinewood", "Portsmouth", "Redbridge", "Redcar", "Redcliff", "Redditch", "Redfield",
    "Redford", "Redhill", "Redwood", "Rockford", "Rowley", "Saltash", "Saltcoats", "Salthill", "Sandwell", "Sandwich", "Seaford", "Seaham",
    "Snowdon", "Springfield", "Stenhousemuir", "Stonehaven", "Strathaven", "Stratford", "Stratton", "Streetly", "Sunderland", "Swanage", "Swansea",
    "Swanwick", "Thornbury", "Thornhill", "Thornley", "Thornton", "Torbay", "Torpoint", "Trowbridge", "Wembley", "Wenham", "Westbury", "Whitby",
    "Whitefield", "Whitehaven", "Whitehill", "Whitewater", "Willowbrook", "Windham", "Windhoek", "Winterthur", "Wolfsburg", "Worcester",
];

fn join(first: &str, last: &str) -> Option<String> {
    let end = first.chars().last()?;
    let begin = last.chars().next()?;
    // Nobody can say Elmmere or Darkkirk twice running.
    if end == begin { return None; }
    let vowel = |c: char| "aeiouy".contains(c);
    if vowel(end) && vowel(begin) { return None; }
    if first.to_lowercase().ends_with(last) || first.len() + last.len() > 14 { return None; }
    Some(format!("{first}{last}"))
}

fn pick(words: &Words, luck: Chance) -> &'static str {
    let weights: Vec<f64> = words.iter().map(|w| w.1).collect();
    luck.pick(&weights).map_or("Old", |i| words[i].0)
}

pub(crate) fn name(land: &Land, at: Spot, taken: &dyn Fn(&str) -> bool, luck: Chance) -> String {
    let sight = see(land, at);
    let (first, last) = (first_words(&sight), last_words(&sight));
    let free = |n: &str| !taken(n) && !REAL.iter().any(|r| r.eq_ignore_ascii_case(n));
    let luck = luck.why("name of a place");
    let draw = |i: i64| join(pick(&first, luck.nth(i).why("first")), pick(&last, luck.nth(i).why("last")));
    for i in 0..300 {
        if let Some(n) = draw(i) { if free(&n) { return n; } }
    }
    // Every plain name of this kind is taken: the younger place is told from the older.
    const TOLD_FROM: [&str; 8] = ["Upper", "Nether", "Little", "Great", "West", "East", "New", "Far"];
    for i in 300..3000 {
        let Some(n) = draw(i) else { continue };
        let n = format!("{} {n}", TOLD_FROM[luck.nth(i).why("told from").below(8) as usize]);
        if free(&n) { return n; }
    }
    // A name nobody can explain any more. There is no end to these.
    const BITS: [&str; 16] = ["ar", "el", "wen", "mor", "tha", "ril", "os", "ber", "lin", "dra", "gol", "ne", "sul", "vey", "hem", "kir"];
    let mut i = 0i64;
    loop {
        let long = 2 + (i / 64) as usize;
        let mut n: String = (0..long).map(|k| BITS[luck.nth(i).nth(k as i64).why("a bit").below(16) as usize]).collect();
        if let Some(c) = n.get_mut(0..1) { c.make_ascii_uppercase(); }
        n.push_str(if place::has_landing(land, at) { "wick" } else { "stead" });
        if free(&n) { return n; }
        i += 1;
    }
}
