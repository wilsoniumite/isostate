//! Everything at the showcase that has a name, and where it is (in cells: x across, z down the
//! map). It is what the card's Go to and the tour go to, what `--showcase --list` prints, and what
//! `--showcase --go NAME` puts the camera on, so that a picture of any one thing needs no numbers:
//!
//! ```text
//! isostate-viewer --showcase --go "coke furnace 1760 38" --shot coke.png
//! ```
//!
//! A thing is found by its name with what it is in before it ("Works: coke furnace, at each new
//! look: founded 1760, size 38 and up"): the first whose name is the words given, in any case, or
//! else the first that has every one of them. The stops are looked through first, then the
//! districts of the land of biomes, the blocks, the swatches, the vehicles and the places of the
//! water bay, and the things in the blocks last, so a short word finds the larger thing ("coke"
//! the coke furnace's block). A word is found with or without its marks: "ornskoldsvik" finds
//! Örnsköldsvik, and "donana" Doñana.

use bevy::math::Vec2;

use super::fair::{Fair, DEPOT, VEHICLES};

/// What a found thing is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    /// a district of the fair
    District,
    /// the swatches of ground, all together
    Ground,
    /// the vehicles at rest, all together
    Vehicles,
    /// the water bay: the places the map names
    Bay,
    /// a town, and what moves round it
    Town,
    /// a block of the fair: a sheet, or a kind of works at its looks
    Block,
    /// one thing in a block, by its label
    Thing,
    /// one swatch of ground
    Swatch,
    /// one vehicle at rest
    Vehicle,
    /// a place the map names
    Place,
    /// the land of biomes, all together
    Biomes,
    /// one district of the land of biomes
    Biome,
    /// a real place's land: an island the map names after a place of the catalogue (wilds.rs)
    Wild,
}

impl What {
    pub fn word(self) -> &'static str {
        match self {
            What::District => "district",
            What::Ground => "ground",
            What::Vehicles => "vehicles",
            What::Bay => "bay",
            What::Town => "town",
            What::Block => "block",
            What::Thing => "thing",
            What::Swatch => "swatch",
            What::Vehicle => "vehicle",
            What::Place => "place",
            What::Biomes => "biomes",
            What::Biome => "biome",
            What::Wild => "land",
        }
    }
}

/// A thing at the showcase: what it is, its name, the box it takes (a point for a town or a
/// place), how far off the camera stands to see it whole, and what it is in, by its place in the
/// list.
#[derive(Clone, Debug)]
pub struct Found {
    pub what: What,
    pub name: String,
    pub lo: Vec2,
    pub hi: Vec2,
    pub dist: f32,
    pub within: Option<usize>,
}

impl Found {
    pub fn middle(&self) -> Vec2 {
        (self.lo + self.hi) * 0.5
    }

    /// Whether the card's Go to and the tour go to it.
    pub fn is_stop(&self) -> bool {
        matches!(self.what, What::District | What::Ground | What::Vehicles | What::Bay | What::Biomes | What::Wild | What::Town)
    }
}

/// How far off to stand to see a box whole, between `least` and `most`.
fn whole(lo: Vec2, hi: Vec2, least: f32, most: f32) -> f32 {
    let s = hi - lo;
    (s.x.max(s.y * 1.4) * 1.3).clamp(least, most)
}

/// Everything at the showcase: the fair, the places the map names (in cells), the towns (their
/// names and middles, in cells).
pub fn everything(fair: &Fair, names: &[(Vec2, String)], towns: &[(String, Vec2)]) -> Vec<Found> {
    let mut out: Vec<Found> = Vec::new();
    let add = |out: &mut Vec<Found>, what: What, name: String, lo: Vec2, hi: Vec2, dist: f32, within: Option<usize>| {
        out.push(Found { what, name, lo, hi, dist, within });
        out.len() - 1
    };
    // the stops, in the card's order
    let districts: Vec<usize> = fair.districts.iter().map(|d| add(&mut out, What::District, d.name.clone(), d.lo, d.hi, whole(d.lo, d.hi, 4.0, 30.0), None)).collect();
    let ground = match (fair.swatches.first(), fair.swatches.last()) {
        (Some(a), Some(b)) => {
            let (lo, hi) = (a.lo, b.lo + Vec2::splat(super::fair::SWATCH as f32));
            Some(add(&mut out, What::Ground, "The ground of each kind".into(), lo, hi, (hi.x - lo.x) * 1.1, None))
        }
        _ => None,
    };
    let vehicles = add(&mut out, What::Vehicles, "The vehicles at rest".into(), fair.depot.0, fair.depot.1, 1.6, None);
    // the water bay: the places the map names, but for those on a real place's land, which are
    // that place's (the Wrekin, Sagar Island), and stood over with it; the box round them all had
    // the bay framed from the land of biomes down to the Sundarbans
    let on_wild = |p: Vec2| fair.wilds.iter().position(|w| w.covers(p.x, p.y));
    let bay_names: Vec<Vec2> = names.iter().map(|(p, _)| *p).filter(|p| on_wild(*p).is_none()).collect();
    let bay = (!bay_names.is_empty()).then(|| {
        let (lo, hi) = bay_names.iter().fold((Vec2::splat(f32::MAX), Vec2::splat(f32::MIN)), |(a, b), p| (a.min(*p), b.max(*p)));
        add(&mut out, What::Bay, "The water bay".into(), lo, hi, ((hi - lo).max_element() * 1.3).clamp(4.0, 40.0), None)
    });
    let land = &fair.biomes;
    let biomes = (!land.districts.is_empty()).then(|| add(&mut out, What::Biomes, "The land of biomes".into(), land.lo, land.hi, whole(land.lo, land.hi, 4.0, 40.0), None));
    let wilds: Vec<usize> = fair.wilds.iter().map(|w| add(&mut out, What::Wild, w.name.clone(), w.lo, w.hi, whole(w.lo, w.hi, 4.0, 40.0), None)).collect();
    for (name, at) in towns {
        add(&mut out, What::Town, format!("{name}, and what moves"), *at, *at, 6.0, None);
    }
    // the land of biomes' districts before the blocks, so a biome's word finds it ("ice" the ice,
    // not the offices)
    let cat = crate::living::Catalogue::standard();
    for d in &land.districts {
        add(&mut out, What::Biome, d.name(cat), d.lo, d.hi, whole(d.lo, d.hi, 3.0, 12.0), biomes);
    }
    // what is in them
    for b in &fair.blocks {
        let block = add(&mut out, What::Block, b.source.name(), b.lo, b.hi, whole(b.lo, b.hi, 1.5, 30.0), districts.get(b.district).copied());
        for s in &b.slots {
            add(&mut out, What::Thing, s.label.replace('\n', ", "), s.lo, s.hi, whole(s.lo, s.hi, 0.6, 4.0) * 1.4, Some(block));
        }
    }
    for s in &fair.swatches {
        add(&mut out, What::Swatch, s.name.to_string(), s.lo, s.lo + Vec2::splat(super::fair::SWATCH as f32), 2.6, ground);
    }
    for (name, along) in VEHICLES {
        let p = Vec2::new(fair.depot.0.x + along, (fair.depot.0.y + fair.depot.1.y) * 0.5);
        add(&mut out, What::Vehicle, name.to_string(), p - DEPOT * 0.15, p + DEPOT * 0.15, 0.8, Some(vehicles));
    }
    for (at, name) in names {
        add(&mut out, What::Place, name.clone(), *at, *at, 3.0, on_wild(*at).map_or(bay, |k| Some(wilds[k])));
    }
    out
}

/// Where the camera stands to see a thing whole: the point it looks at (a little behind the
/// thing's middle, so the thing is in the middle of the picture) and how far off. `--go` and a
/// script's `go:` stand there.
pub fn camera_on(f: &Found) -> ((f32, f32), f32) {
    ((f.middle().x, f.middle().y + f.dist * 0.08), f.dist)
}

/// A thing's name with what it is in before it: "Works: coke furnace, at each new look".
pub fn full_name(all: &[Found], i: usize) -> String {
    match all[i].within {
        Some(p) => format!("{}: {}", full_name(all, p), all[i].name),
        None => all[i].name.clone(),
    }
}

/// The thing the words name: the first whose name, or full name, is the words (in any case), else
/// the first whose full name has every one of them; the things in blocks looked through last.
pub fn find(all: &[Found], words: &str) -> Option<usize> {
    let asked = plain(words.trim());
    let names: Vec<String> = (0..all.len()).map(|i| plain(&full_name(all, i))).collect();
    let order: Vec<usize> = (0..all.len()).filter(|&i| all[i].what != What::Thing).chain((0..all.len()).filter(|&i| all[i].what == What::Thing)).collect();
    let words: Vec<&str> = asked.split_whitespace().collect();
    order.iter().copied().find(|&i| plain(&all[i].name) == asked || names[i] == asked).or_else(|| order.iter().copied().find(|&i| !words.is_empty() && words.iter().all(|w| names[i].contains(w))))
}

/// Words in small letters and without their marks, to be matched: "Örnsköldsvik" is "ornskoldsvik",
/// "Doñana" "donana".
fn plain(words: &str) -> String {
    words
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'å' | 'ä' | 'à' | 'á' | 'â' | 'ã' => 'a',
            'ö' | 'ø' | 'ó' | 'ô' | 'ò' | 'õ' => 'o',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'ü' | 'ú' | 'ù' => 'u',
            'í' | 'ï' | 'ì' => 'i',
            'ñ' => 'n',
            'ç' => 'c',
            c => c,
        })
        .collect()
}

/// Everything, as `--showcase --list` prints it: each thing under what it is in, with where it is.
pub fn list(all: &[Found]) -> String {
    let mut out = String::new();
    fn under(all: &[Found], parent: Option<usize>, depth: usize, out: &mut String) {
        for (i, f) in all.iter().enumerate().filter(|(_, f)| f.within == parent) {
            let m = f.middle();
            let size = f.hi - f.lo;
            let at = if size.max_element() > 0.0 { format!("at {:.1},{:.1}, {:.1} by {:.1}", m.x, m.y, size.x, size.y) } else { format!("at {:.1},{:.1}", m.x, m.y) };
            out.push_str(&format!("{}{:<9}{}  ({at})\n", "  ".repeat(depth), f.what.word(), f.name));
            under(all, Some(i), depth + 1, out);
        }
    }
    under(all, None, 0, &mut out);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn island() -> Vec<Found> {
        let look = crate::look::Look::standard();
        let m = super::super::parse(super::super::STANDARD_MAP).unwrap();
        let fair = super::super::fair::plan(&m, &look.palette);
        // (as main.rs: a real place's mark names its land, not a place of the water bay)
        let names: Vec<(Vec2, String)> = m.names.iter().filter(|(_, n)| !fair.wilds.iter().any(|w| &w.name == n)).map(|(k, n)| (Vec2::new((k % m.fw) as f32 / 4.0, (k / m.fw) as f32 / 4.0), n.clone())).collect();
        everything(&fair, &names, &[("Showhaven".into(), Vec2::new(48.0, 15.0))])
    }

    #[test]
    fn everything_is_found_by_its_name_and_a_few_words_find_a_thing() {
        let all = island();
        for (i, f) in all.iter().enumerate() {
            // (a sheet and a swatch may share a name, as "woods" and "Woods" do: the first is found)
            if f.what != What::Thing {
                assert_eq!(find(&all, &f.name).map(|j| all[j].name.to_lowercase()), Some(f.name.to_lowercase()), "{}", full_name(&all, i));
            }
            assert!(find(&all, &full_name(&all, i)).is_some_and(|j| full_name(&all, j) == full_name(&all, i)), "{}", full_name(&all, i));
        }
        // a word finds the larger thing first, more words the thing
        let coke = find(&all, "coke").unwrap();
        assert_eq!((all[coke].what, all[coke].name.as_str()), (What::Block, "coke furnace, at each new look"));
        let big = find(&all, "COKE furnace 1760 and up").unwrap();
        assert_eq!(all[big].what, What::Thing);
        assert_eq!(all[big].within, Some(coke));
        assert!(find(&all, "the L-bend").is_some_and(|i| all[i].what == What::Place));
        assert!(find(&all, "american engine").is_some_and(|i| all[i].what == What::Vehicle));
        assert!(find(&all, "passenger carriage").is_some_and(|i| all[i].what == What::Vehicle));
        assert!(find(&all, "no such thing at all").is_none());
        // the land of biomes and each of its districts, by the biome or by the place
        assert!(find(&all, "the land of biomes").is_some_and(|i| all[i].what == What::Biomes && all[i].is_stop()));
        assert!(find(&all, "rainforest").is_some_and(|i| all[i].what == What::Biome && all[i].name == "Rainforest, as at Singapore"));
        assert!(find(&all, "yakutsk").is_some_and(|i| all[i].name == "Boreal forest, as at Yakutsk"));
        assert!(find(&all, "ice").is_some_and(|i| all[i].name == "Ice, as at Summit Camp"));
        assert_eq!(all.iter().filter(|f| f.what == What::Biome).count(), 10);
        // a real place's land, by its name with or without its marks, and not among the water bay's
        for (place, words) in [("Örnsköldsvik", ["Örnsköldsvik", "ornskoldsvik", "ORNSKÖLDSVIK"]), ("Doñana", ["Doñana", "donana", "DOÑANA"]), ("Hustai", ["Hustai", "hustai", "HUSTAI"]), ("Tarim", ["Tarim", "tarim", "TARIM"]), ("Svalbard", ["Svalbard", "svalbard", "SVALBARD"]), ("Tadoba", ["Tadoba", "tadoba", "TADOBA"])] {
            for words in words {
                assert!(find(&all, words).is_some_and(|i| all[i].what == What::Wild && all[i].name == place && all[i].is_stop()), "{words}");
            }
        }
        assert_eq!(all.iter().filter(|f| f.name == "Örnsköldsvik").count(), 1);
        // a real place's other marks are its own and not the water bay's, which is framed over the
        // showcase island's coast alone, north of the land of biomes
        let bay = all.iter().position(|f| f.what == What::Bay);
        let wild = |name: &str| all.iter().position(|f| f.what == What::Wild && f.name == name);
        for (mark, place) in [("The Wrekin", "Coalbrookdale"), ("Itacolomi", "Ouro Preto"), ("The Point", "Pittsburgh"), ("Mount Washington", "Pittsburgh"), ("Sagar Island", "Sundarbans"), ("El Rocío", "Doñana"), ("Laguna de Santa Olalla", "Doñana"), ("Khushuut", "Hustai"), ("The Tuul", "Hustai"), ("The West forest", "Hustai"), ("The Taklamakan", "Tarim"), ("An oxbow lake", "Tarim"), ("The desert's edge", "Tarim"), ("The Adventelva's delta", "Svalbard"), ("Platåberget", "Svalbard"), ("plataberget", "Svalbard"), ("Endalen", "Svalbard"), ("Hiorthfjellet", "Svalbard"), ("Tadoba lake", "Tadoba"), ("The Chimur hills", "Tadoba"), ("chimur hills", "Tadoba"), ("The Andhari", "Tadoba"), ("Kolsa", "Tadoba")] {
            let i = find(&all, mark).unwrap_or_else(|| panic!("{mark} is not found"));
            assert_eq!((all[i].what, all[i].within), (What::Place, wild(place)), "{mark}");
        }
        assert!(find(&all, "the L-bend").is_some_and(|i| all[i].within == bay));
        let (bay, land) = (&all[bay.unwrap()], all.iter().find(|f| f.what == What::Biomes).unwrap());
        assert!(bay.hi.y < land.lo.y, "the water bay reaches down to {}, the land of biomes begins at {}", bay.hi.y, land.lo.y);
        // and south of the fair: its lake's mark was once put by another lake's numbers (the map's
        // maker reused a name), up among the fair's districts, and the stop framed them as well
        let fair = all.iter().filter(|f| f.what == What::District).fold(f32::MIN, |a, f| a.max(f.hi.y));
        assert!(bay.lo.y > fair, "the water bay reaches up to {}, the fair's districts down to {}", bay.lo.y, fair);
        // each thing lies in what it is in
        for f in &all {
            if let Some(p) = f.within {
                let p = &all[p];
                if matches!(p.what, What::District | What::Block | What::Biomes) {
                    assert!(f.lo.cmpge(p.lo - 0.01).all() && f.hi.cmple(p.hi + 0.01).all(), "{} is outside {}", f.name, p.name);
                }
            }
        }
        // and the list has every one, once
        let listed = list(&all);
        assert_eq!(listed.lines().count(), all.len());
    }
}
