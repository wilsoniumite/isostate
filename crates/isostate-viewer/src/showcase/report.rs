//! `--places`: what the showcase grows and keeps at each of its real places and in each district
//! of the land of biomes, and the months they go by, written out with no window; and what the
//! catalogue would grow and take at each of its stations, which are drawn nowhere. A round that
//! changes the catalogue or its rules writes it before and after, and the two side by side show
//! what the change did at every place at once, before a picture is taken; a new place's ground,
//! plants and animals are read off it while they are tuned.

use std::fmt::Write;


use super::fair::Fair;
use crate::living::{middle_of, Catalogue, Climate, Cover, Leafing, OwnYear, Place, Site};

/// The months, January first, at the head of the report's columns.
const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

/// The report: a part for each real place, in the map's order, one for the land of biomes, and
/// one for the catalogue's stations, where it has any.
pub fn places(fair: &Fair, cat: &Catalogue, lk: &crate::look::Look, g: &crate::world::Ground) -> String {
    use rayon::prelude::*;
    // each place's part grown and written on its own, and the parts set down in the map's order
    let st = crate::woods::Standing::of(cat, lk);
    let parts: Vec<String> = fair.wilds.par_iter().map(|w| {
        let mut out = String::new();
        let place = &cat.places[w.place];
        let grown = super::wilds::grow(w, cat, &st, lk, g);
        let [first, lean, year] = super::wilds::keep(w, cat, g, &grown);
        let land: usize = grown.sites.iter().sum();
        let _ = writeln!(out, "== {}", w.name);
        months(&mut out, cat, place);
        let _ = writeln!(out, "the ground: {}, of {land} slots", super::wilds::kinds_of_ground(&grown.sites));
        let _ = writeln!(out, "plants, {} of them:", grown.counts.iter().sum::<usize>());
        for l in super::biomes::what_grows(cat, &grown.counts, land) {
            let _ = writeln!(out, "  {l}");
        }
        // (and the woods' second layer, where the place has one: `Catalogue::under`)
        if grown.under.iter().any(|&n| n > 0) {
            let _ = writeln!(out, "under the trees, {} more:", grown.under.iter().sum::<usize>());
            for l in super::biomes::what_grows(cat, &grown.under, land) {
                let _ = writeln!(out, "  {l}");
            }
        }
        for (i, l) in super::wilds::what_lives(cat, &first.counts, &lean.counts, &year.counts, place.seasons()).iter().enumerate() {
            let _ = writeln!(out, "{}{l}", if i == 0 { "" } else { "  " });
        }
        grounds(&mut out, cat, place, &grown.sites);
        out.push('\n');
        out
    }).collect();
    let mut out = parts.concat();
    let land = &fair.biomes;
    if !land.districts.is_empty() {
        let _ = writeln!(out, "== The land of biomes");
        let ground = |x: f32, z: f32| crate::world::height_at(g, x, z).max(0.0);
        for d in &land.districts {
            let (_, counts) = super::biomes::plants(d, cat, &st, lk, &ground, &|a, b| crate::woods::of_a_piece(g, a, b));
            let slots = d.across().pow(2);
            let _ = writeln!(out, "{}: {}", d.name(cat), super::biomes::what_grows(cat, &counts, slots).join(", "));
        }
    }
    if !cat.stations.is_empty() {
        out.push('\n');
        stations(&mut out, cat);
    }
    out
}

/// A place's months, and what its year makes of them: a line of what it is, a line of its
/// climate (`Place::climate`), and a column to each month: each read at its middle, but its
/// flowers, how much of it each is in flower (`IN_A_MONTH` days through it, as far as each is
/// out over the kinds of ground it grows on, by its shares of them: `Place::flower_on`), as a
/// flower that comes out as the rains come is out between two months' middles, when the ground
/// fills, and none at either (`Place::rains_come`).
fn months(out: &mut String, cat: &Catalogue, p: &Place) {
    let c = p.climate();
    let latitude = if p.latitude < 0.0 { format!("{:.1}° S", -p.latitude) } else { format!("{:.1}° N", p.latitude) };
    let realm = p.realm.map_or(String::new(), |r| format!(", of {}", r.name()));
    let inland = if p.waters().sea { "" } else { "an inland water at " };
    let kept = if p.height > 0.0 || p.base > 0.0 { format!("; its months kept at {:.0} m, the sea standing for {inland}{:.0} m", p.height, p.base) } else { String::new() };
    let _ = writeln!(out, "{}: {} at {latitude}{realm}, on {}{kept}", p.name, p.biome.name(), p.rock);
    let _ = writeln!(out, "its year: {:.1} to {:.1} °C, {:.1} the mean; {:.0} mm of rain, {:.2} times its evaporation; {:.0} degree-days over 5 °C; {} dry", c.coldest, c.warmest, c.mean, c.rain, c.wetness, c.growing, dry(&c));
    row(out, "", |m| MONTHS[m].to_string());
    row(out, "°C", |m| format!("{:.1}", p.temperature[m]));
    row(out, "rain, mm", |m| format!("{:.0}", p.rain[m]));
    // the ground's store of water, of full, and how far each month has the water to grow in
    let (held, to_grow) = (p.store_year(), p.water_year());
    row(out, "water held", |m| format!("{:.2}", held[m]));
    row(out, "water to grow", |m| format!("{:.2}", to_grow[m]));
    if let Some(rises) = p.rises {
        row(out, "waters, m", |m| format!("{:.1}", rises[m]));
    }
    if let Some([one, two]) = p.seasons() {
        row(out, "animals", |m| short(if p.lean_at(middle_of(m)) { two } else { one }).to_string());
    }
    match p.leafing() {
        Some(y) => row(out, "broadleaves", |m| leaves_at(&y, middle_of(m)).to_string()),
        None if p.ever_in_leaf() => row(out, "broadleaves", |_| "leaf".to_string()),
        None => {}
    }
    // and those of its trees of a year of their own (`Plant::own`), whose roots reach a store of
    // their own (`Plant::roots`) or that come into leaf ahead of its filling (`Plant::ahead`), a
    // row to each: Tadoba's teak and the rest
    let kept = cat.living_kept(&c);
    let mut deep: Vec<(OwnYear, Vec<&str>)> = Vec::new();
    for (_, q) in cat.plants.iter().enumerate().filter(|&(i, q)| q.own() != OwnYear::PLACE && kept.iter().any(|k| k[i] > 0.0)) {
        crate::living::entry(&mut deep, q.own(), Vec::new).push(&q.name);
    }
    deep.sort_by(|a, b| a.0.roots.total_cmp(&b.0.roots).then(a.0.ahead.total_cmp(&b.0.ahead)));
    for (own, names) in deep {
        let (roots, ahead) = (own.roots, own.ahead);
        let (said, label) = match ahead > 0.0 {
            true => (format!("a store of {roots:.0} mm, out {ahead:.0} days ahead of its filling"), format!("{roots:.0} mm, {ahead:.0} d ahead")),
            false => (format!("a store of {roots:.0} mm"), format!("{roots:.0} mm")),
        };
        let _ = writeln!(out, "its trees whose roots reach {said}: {}", names.join(", "));
        match p.leaves_of(own).most() {
            Some(y) => row(out, &label, |m| leaves_at(&y, middle_of(m)).to_string()),
            None => row(out, &label, |_| "leaf".to_string()),
        }
    }
    for (f, suits) in cat.flowers_of(p) {
        let _ = writeln!(out, "its flower: {}, the place suiting it {suits:.2}", f.name);
        let all: f32 = f.sites.iter().sum();
        row(out, "in flower", |m| {
            let out: f32 = (0..IN_A_MONTH)
                .map(|d| {
                    let ph = middle_of(m) + (d as f32 + 0.5 - IN_A_MONTH as f32 / 2.0) / (12.0 * IN_A_MONTH as f32);
                    Site::ALL.iter().map(|&s| f.sites[s.index()] * p.flower_on(f.blooms, f.deep, s, ph, 0.0)).sum::<f32>() / all
                })
                .sum();
            format!("{:.2}", out / IN_A_MONTH as f32)
        });
    }
}

/// A line of the months' table: its name, and a column to each month.
/// How many days of each month the report reads its flowers at (`months`), spread evenly through
/// it.
const IN_A_MONTH: usize = 10;

fn row(out: &mut String, name: &str, each: impl Fn(usize) -> String) {
    let _ = writeln!(out, "{name:<14}{}", (0..12).map(|m| format!("{:>7}", each(m))).collect::<String>());
}

/// What covers each kind of ground the place has as it grows (`Catalogue::covering`), and the
/// plants' shares of it: of every hundred of its slots, how many each grows, by the chances it
/// keeps (`Catalogue::living_kept_on`, each taking its chance of the slots the ones before it in
/// the catalogue left), and how many each grows under the trees, where any does
/// (`Catalogue::under_shares_on`).
fn grounds(out: &mut String, cat: &Catalogue, p: &Place, sites: &[usize; 6]) {
    let all: usize = sites.iter().sum();
    let covering = cat.covering(p);
    let c = p.climate();
    let flowers = cat.flowers_of(p).len();
    let _ = writeln!(out, "each kind of ground: what covers it as it grows, and of every hundred slots how many grow each plant");
    for s in Site::ALL {
        let n = sites[s.index()];
        if n == 0 {
            continue;
        }
        let k = &covering[s.index()];
        let mut covers: Vec<(Cover, f32)> = Cover::ALL.into_iter().map(|cv| (cv, k.green[cv.index()])).filter(|&(_, v)| v >= 0.005).collect();
        covers.sort_by(|a, b| b.1.total_cmp(&a.1));
        let covers = covers.iter().map(|(cv, v)| format!("{} {:.0}%", cv.name(), v * 100.0)).collect::<Vec<_>>().join(", ");
        let flower = match flowers {
            0 => String::new(),
            1 => format!(", the flower {:.2}", k.flowers[0]),
            n => format!(", the flowers {}", k.flowers[..n].iter().map(|v| format!("{v:.2}")).collect::<Vec<_>>().join(" ")),
        };
        let _ = writeln!(out, "  {} ({:.0}%): {covers}; greening with the broadleaves {:.2}{flower}", s.name(), (n * 100) as f32 / all.max(1) as f32, k.woods);
        let _ = writeln!(out, "    {}", shares(cat, &c, s));
        if p.waters().sea && by_sea(cat, &c, s) {
            let _ = writeln!(out, "    by the sea: {}", shares(cat, &c.by_the_sea(), s));
        }
    }
}

/// Whether a kind of ground of a climate grows otherwise by the sea (`Climate::by_sea`, within
/// `sites::SALT` of its shore): whether a plant of the salt would stand there
/// (`Catalogue::salt_suits`), on ground it grows on.
fn by_sea(cat: &Catalogue, c: &Climate, s: Site) -> bool {
    cat.salt_suits(c) && shares(cat, &c.by_the_sea(), s) != shares(cat, c, s)
}

/// Of every hundred slots of a kind of ground of a climate, how many grow each plant, the most
/// first (`Catalogue::living_kept_on`, each plant taking its chance of the slots the ones before it
/// in the catalogue left); "none" where none grows; and after them how many grow each plant of the
/// woods' floor under their trees, where any does (`Catalogue::under_shares_on`).
fn shares(cat: &Catalogue, c: &Climate, s: Site) -> String {
    let named = |shares: Vec<f32>| {
        let mut shares: Vec<(usize, f32)> = shares.into_iter().enumerate().filter(|&(_, v)| v >= 0.005).collect();
        shares.sort_by(|a, b| b.1.total_cmp(&a.1));
        shares.iter().map(|&(i, v)| format!("{} {:.0}", cat.plants[i].name, v * 100.0)).collect::<Vec<_>>().join(", ")
    };
    let (on, under) = (named(crate::living::shares_of(&cat.living_kept_on(c, s))), named(cat.under_shares_on(c, s)));
    match (on.is_empty(), under.is_empty()) {
        (true, _) => "none".to_string(),
        (false, true) => on,
        (false, false) => format!("{on}; under the trees: {under}"),
    }
}

/// The catalogue's stations, drawn nowhere: each one's months as a place's are written, and of
/// every hundred slots of its dry, fresh, moist and wet ground how many would grow each plant, and
/// of its moist and wet ground and its shore by the sea where they grow otherwise there (`by_sea`); its
/// year's flowers (`Catalogue::flowers_of`); and the animals its months and its region would take
/// (`Animal::suits_place`, more than half), before the land and how much of each kind of ground it
/// has say which are kept.
fn stations(out: &mut String, cat: &Catalogue) {
    let _ = writeln!(out, "== Elsewhere: the catalogue's stations, drawn nowhere");
    for p in &cat.stations {
        let c = p.climate();
        let latitude = if p.latitude < 0.0 { format!("{:.1}° S", -p.latitude) } else { format!("{:.1}° N", p.latitude) };
        let region = p.region.map_or("no region", |g| g.name());
        let _ = writeln!(out, "{}: {} at {latitude}, of {region}", p.name, p.biome.name());
        let _ = writeln!(out, "  its year: {:.1} to {:.1} °C; {:.0} mm of rain, {:.2} times its evaporation; {:.0} degree-days over 5 °C; {} dry", c.coldest, c.warmest, c.rain, c.wetness, c.growing, dry(&c));
        for s in [Site::Dry, Site::Fresh, Site::Moist, Site::Wet] {
            let _ = writeln!(out, "  {}: {}", s.name(), shares(cat, &c, s));
        }
        for s in [Site::Moist, Site::Wet, Site::Shore].into_iter().filter(|&s| by_sea(cat, &c, s)) {
            let _ = writeln!(out, "  {} by the sea: {}", s.name(), shares(cat, &c.by_the_sea(), s));
        }
        let flowers: Vec<&str> = cat.flowers_of(p).iter().map(|(f, _)| f.name.as_str()).collect();
        let _ = writeln!(out, "  flowers: {}", if flowers.is_empty() { "none".to_string() } else { flowers.join(", ") });
        let animals: Vec<&str> = cat.animals.iter().filter(|a| a.suits_place(p) > 0.5).map(|a| a.name.as_str()).collect();
        let _ = writeln!(out, "  animals: {}", if animals.is_empty() { "none".to_string() } else { animals.join(", ") });
    }
}

/// A part of the year's name in a word, as `Place::seasons` names it ("in the dry season": dry).
/// How many months are dry, to a tenth (`Climate::dry_months`, counted by how far each is under
/// Gaussen's line).
fn dry(c: &Climate) -> String {
    let n = (c.dry_months * 10.0).round() / 10.0;
    if n == 1.0 { "1 month".to_string() } else { format!("{n} months") }
}

fn short(name: &str) -> &str {
    name.split_whitespace().find(|w| !matches!(*w, "in" | "at" | "the")).unwrap_or(name)
}

/// Where the broadleaves are in their year at a phase of it (`Leafing`), as the island's are drawn
/// for it (`Leafing::island_phase`): in leaf, turning, gold or bare. (Through the summer they hold
/// at its end, the second of `Leafing::ISLAND`, until they turn.)
fn leaves_at(y: &Leafing, phase: f32) -> &'static str {
    leaves_in(y.island_phase(phase))
}

/// Where the broadleaves are at a phase of the island's own year of the leaves (`leaves_at`; and
/// a clicked plant's, what.rs).
pub fn leaves_in(q: f32) -> &'static str {
    let [out, turn, gold, bare] = Leafing::ISLAND;
    match q {
        q if q < out || q >= bare => "bare",
        q if q < turn + 1e-3 => "leaf",
        q if q < gold => "turn",
        _ => "gold",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_part_of_the_year_is_named_in_a_word() {
        assert_eq!(short("in summer"), "summer");
        assert_eq!(short("at high water"), "high");
        assert_eq!(short("in the dry season"), "dry");
    }

    /// Each month's column reads its own month: the middle of July is midsummer's month at
    /// Örnsköldsvik, its leaves out, and the middle of January its winter, bare.
    #[test]
    fn the_months_are_read_at_their_middles() {
        let cat = Catalogue::standard();
        let p = cat.place("Örnsköldsvik").expect("the High Coast is in the catalogue");
        for m in 0..12 {
            assert!((p.temperature_at(middle_of(m)) - p.temperature[m]).abs() < 0.01, "month {m}");
        }
        let y = p.leafing().expect("its broadleaves have a year");
        assert_eq!(leaves_at(&y, middle_of(6)), "leaf");
        assert_eq!(leaves_at(&y, middle_of(0)), "bare");
    }

    /// The report as `--places` writes it, of the standard map's ground laid as the showcase lays
    /// it (`showcase::lay_ground`), and the fair it is of: made the first time a test asks.
    fn standard() -> &'static (super::super::fair::Fair, String) {
        static MADE: std::sync::OnceLock<(super::super::fair::Fair, String)> = std::sync::OnceLock::new();
        MADE.get_or_init(|| {
            let look = crate::look::Look::standard();
            let m = super::super::parse(super::super::STANDARD_MAP).unwrap();
            let fair = super::super::fair::plan(&m, &look.palette);
            let r = super::super::replay(&m, &fair);
            let mut g = crate::world::build_ground(&r);
            super::super::lay_ground(&fair, &mut g, &r, &look);
            let report = places(&fair, Catalogue::standard(), &look, &g);
            (fair, report)
        })
    }

    /// The report has a part for each of the map's real places, one for the land of biomes, with a
    /// line for each of its districts, and one for the catalogue's stations; and a place's months
    /// are in twelve columns.
    #[test]
    fn every_place_has_its_part() {
        let (fair, report) = standard();
        let cat = Catalogue::standard();
        let parts: Vec<&str> = report.lines().filter(|l| l.starts_with("== ")).collect();
        let mut names: Vec<String> = fair.wilds.iter().map(|w| format!("== {}", w.name)).collect();
        names.push("== The land of biomes".to_string());
        names.push("== Elsewhere: the catalogue's stations, drawn nowhere".to_string());
        assert_eq!(parts, names);
        for d in &fair.biomes.districts {
            assert!(report.lines().any(|l| l.starts_with(&format!("{}: ", d.name(cat)))), "{}", d.name(cat));
        }
        let temperatures: Vec<&str> = report.lines().filter(|l| l.starts_with("°C ")).collect();
        assert_eq!(temperatures.len(), fair.wilds.len());
        for l in temperatures {
            assert_eq!(l.split_whitespace().count(), 13, "{l}");
        }
    }

    /// The report's stored copy, beside this file.
    const STORED: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/showcase/places.txt");

    /// The words that write the stored copy anew.
    const WRITE: &str = "ISOSTATE_PLACES_WRITE=1 cargo test -p isostate-viewer --profile work --bin isostate-viewer -- what_the_places_grow";

    /// What `--places` writes is held to a copy of it kept beside this file (`places.txt`; Lexi,
    /// 12 December 2026, Considering 8 of her lists): a change that moves what any place grows,
    /// keeps or goes by fails here, with the lines it moved, where it was not meant to; one that
    /// is meant writes the copy anew (`WRITE`), and the copy's diff in the commit is the report
    /// before and after. A number may move by one in its last figure, or by a fifth of a hundredth
    /// of itself, and be the same (`same_line`), as another machine's arithmetic may round it the
    /// other way.
    #[test]
    fn what_the_places_grow_is_as_it_was() {
        let (_, now) = standard();
        if std::env::var_os("ISOSTATE_PLACES_WRITE").is_some() {
            std::fs::write(STORED, now).expect("the stored copy is written");
            return;
        }
        let stored = std::fs::read_to_string(STORED).expect("the stored copy, src/showcase/places.txt").replace("\r\n", "\n");
        let moved = moved(&stored, now);
        assert!(
            moved.is_empty(),
            "what --places writes is not its stored copy (src/showcase/places.txt) in {}, the first of them (- the copy, + now):\n{}\nWhere the change is meant, write the copy anew:\n  {WRITE}\nand its diff is the report before and after.",
            if moved.len() == 1 { "a line".to_string() } else { format!("{} lines", moved.len()) },
            moved.iter().take(16).cloned().collect::<Vec<_>>().join("\n")
        );
    }

    /// The lines of the report `now` that are not in its stored copy `was`, and the copy's that are
    /// not in it (`same_line`), each with its part (a station's with its name as well): the longest
    /// run of lines the two share, kept in their order, taken away from both.
    fn moved(was: &str, now: &str) -> Vec<String> {
        let (a, b): (Vec<&str>, Vec<&str>) = (was.lines().collect(), now.lines().collect());
        // how many lines the two share from each pair of lines on (the longest common run)
        let w = b.len() + 1;
        let mut long = vec![0u32; (a.len() + 1) * w];
        for i in (0..a.len()).rev() {
            for j in (0..b.len()).rev() {
                long[i * w + j] = if same_line(a[i], b[j]) { long[(i + 1) * w + j + 1] + 1 } else { long[(i + 1) * w + j].max(long[i * w + j + 1]) };
            }
        }
        let part = |lines: &[&str], k: usize| {
            let seen = &lines[..k.min(lines.len())];
            let Some(at) = seen.iter().rposition(|l| l.starts_with("== ")) else { return "the head".to_string() };
            let name = seen[at][3..].split(':').next().unwrap_or_default();
            match seen[at + 1..].iter().rev().find(|l| !l.starts_with(' ') && l.contains(": ")) {
                Some(station) if name == "Elsewhere" => format!("{name}, {}", station.split(':').next().unwrap_or_default()),
                _ => name.to_string(),
            }
        };
        let (mut i, mut j, mut out) = (0, 0, Vec::new());
        while i < a.len() || j < b.len() {
            if i < a.len() && j < b.len() && same_line(a[i], b[j]) {
                (i, j) = (i + 1, j + 1);
            } else if i < a.len() && (j == b.len() || long[(i + 1) * w + j] >= long[i * w + j + 1]) {
                out.push(format!("- ({}) {}", part(&a, i + 1), a[i]));
                i += 1;
            } else {
                out.push(format!("+ ({}) {}", part(&b, j + 1), b[j]));
                j += 1;
            }
        }
        out
    }

    /// Two lines of the report are the same where their words are, but that a number may differ by
    /// one in its last figure, or by a fifth of a hundredth of itself, whichever is the more: what
    /// another machine's arithmetic may make of the same sums.
    fn same_line(a: &str, b: &str) -> bool {
        // a word's number, and what stands before and after it ("(63%):" is "(", 63 and "%):")
        fn split(word: &str) -> Option<(&str, &str, &str)> {
            let start = word.find(|c: char| c.is_ascii_digit())?;
            let start = if word[..start].ends_with('-') { start - 1 } else { start };
            let end = word[start + 1..].find(|c: char| !(c.is_ascii_digit() || c == '.')).map_or(word.len(), |e| start + 1 + e);
            let end = if word[..end].ends_with('.') { end - 1 } else { end };
            Some((&word[..start], &word[start..end], &word[end..]))
        }
        fn near(x: &str, y: &str) -> bool {
            let (Ok(p), Ok(q)) = (x.parse::<f64>(), y.parse::<f64>()) else { return x == y };
            let figures = x.split_once('.').map_or(0, |(_, f)| f.len()).max(y.split_once('.').map_or(0, |(_, f)| f.len()));
            (p - q).abs() <= (10f64.powi(-(figures as i32)) * 1.0001).max(0.002 * p.abs().max(q.abs()))
        }
        if a == b {
            return true;
        }
        let (x, y): (Vec<&str>, Vec<&str>) = (a.split_whitespace().collect(), b.split_whitespace().collect());
        x.len() == y.len()
            && x.iter().zip(&y).all(|(p, q)| match (split(p), split(q)) {
                (Some((pb, pn, pa)), Some((qb, qn, qa))) => pb == qb && pa == qa && near(pn, qn),
                _ => p == q,
            })
    }

    /// The stored copy's lines are the report's where only a number's last figure has moved, or a
    /// large number by a little of itself; a word, a number moved further, a line more or fewer,
    /// each with its part, are not.
    #[test]
    fn a_line_moved_is_told_from_a_number_rounded_another_way() {
        assert!(same_line("fox 29 in summer, 29 in winter", "fox 30 in summer, 29 in winter"));
        assert!(same_line("  dry (18%): meadow 44%, forest 27%", "  dry (19%): meadow 44%, forest 27%"));
        assert!(same_line("water held       0.19   0.00", "water held       0.20   0.00"));
        assert!(same_line("plants, 10381 of them:", "plants, 10399 of them:"));
        assert!(same_line("°C  -12.5  -0.2", "°C  -12.4  -0.1"));
        assert!(!same_line("fox 29 in summer, 29 in winter", "fox 31 in summer, 29 in winter"));
        assert!(!same_line("water held       0.19   0.00", "water held       0.21   0.00"));
        assert!(!same_line("plants, 10381 of them:", "plants, 10481 of them:"));
        assert!(!same_line("  oak and hickory 39%", "  oak and ash 39%"));
        assert!(!same_line("  dry (18%): meadow 44%", "  dry (18%): meadow 44%, forest 1%"));
        let was = "== One\na 1\nb 2\n== Two\nc 3\n";
        assert!(moved(was, "== One\na 1\nb 2\n== Two\nc 3\n").is_empty());
        assert_eq!(moved(was, "== One\na 1\nb 9\n== Two\nc 3\nd 4\n"), ["- (One) b 2", "+ (One) b 9", "+ (Two) d 4"]);
    }
}
