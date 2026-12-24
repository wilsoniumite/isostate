//! Names for places. A name is made of two old words: what one sees there first, and what
//! kind of place it is. Oldmouth lies at the mouth of a river, Blackford at a ford,
//! Stratmoor by a moor. Both words are drawn from what the land at that spot is like, so
//! names in the desert and in the jungle sound different by themselves: there are palms
//! and dunes there and no birches. (The design leaves that open; I think the land should
//! say it, as it says everything else.) The land itself is named by the same words, in
//! `land::name`.

use crate::place;
use base::*;
use land::Land;
use land::name::{Sight, Words, first_words, join, pick, put, see};

/// The first half of a name. A place by a river that has a name is often called after it, as
/// long as anybody could say it.
fn first_of<'a>(land: &'a Land, at: Spot, s: &Sight) -> Words<'a> {
    let mut w: Words<'a> = first_words(s);
    if let Some((r, m)) = land.river_from(at)
        && m < 500.0
        && let Some(river) = land.names().river(r)
        && river.root.len() <= 7
    {
        let all: f64 = w.iter().map(|x| x.1).sum();
        put(&mut w, all * 0.25, &[&river.root]);
    }
    w
}

/// The second half: what kind of place it is. The rarer the thing, the likelier that the
/// place is called after it.
fn last_words(s: &Sight) -> Words<'static> {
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

pub(crate) fn name(land: &Land, at: Spot, taken: &dyn Fn(&str) -> bool, luck: Chance) -> String {
    let sight = see(land, at);
    let (first, last) = (first_of(land, at, &sight), last_words(&sight));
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
