//! WHAT IT IS (Lexi's Considering 8 of 17 December 2026, "What a thing is, said in the game"; and
//! Stella's note of the same day, which has "one card that says what any clicked thing is" among
//! where Lexi could help 1.0 most).
//!
//! A click on one of a real place's plants, or on one of its animals (which follows it as well:
//! follow.rs), puts on the showcase's card its name, standing out, and under it a few words more
//! (Lexi, 17 December 2026: "Just write the name, no specifics needed (So just "Zebra", no need to
//! mention it grazing, or "Scots Pine" without mentioning the season)", and once she had seen it
//! on the card: "now that I see that the intent is to be hidden on the side I agree with you about
//! mentioning details (but maybe make the e.g. "Zebra" stand out comparatively?)"). The name is
//! the catalogue's row's, each word with a capital (`title`). Of a plant the words say where its
//! leaves are in their year at the season shown, or that it is green the year round; when it is in
//! flower or in fruit, if it is drawn with them; the tree it stands under, where it is of the
//! woods' floor; and its place (`plant_words`). Of an animal: a male, a female or a young one,
//! where the drawing tells them apart; what it is doing; whether it is at its place the year
//! round or only in a part of it; and its place (`animal_words`).
//!
//! A plant is found along the pointer's ray (`Stands::under`): each is taken as a stack of upright
//! cylinders, one to each band of its height, each as wide as the plant reaches in it (wilds.rs
//! `Stood`: a spruce wide at its foot and narrow at its top), and the nearest along the ray of
//! those it passes through is named; where it passes through none, the one it passes nearest on
//! the screen within `REACH` pixels, a small plant far off being hard to click on; none beyond
//! the ground the ray meets, which hides them.

use bevy::prelude::*;

use super::roam::Seen;
use super::wilds::{Goes, Stood, BANDS};
use crate::living::{Catalogue, Leafing};

/// How near the pointer a plant must pass on the screen, in logical pixels from its edge, for a
/// click that falls on no plant to name it.
pub const REACH: f32 = 8.0;

/// Every real place's plants as they are drawn (`Kept`).
#[derive(Resource, Default)]
pub struct Stands(Vec<Kept>);

/// A real place's plants as they are drawn (wilds.rs `Grown::stood`): the catalogue's place, the
/// years of the leaves of its own that some of them go by (wilds.rs `Grown::years`, in its order),
/// and the box they stand in, for a ray to pass over the places it misses.
pub struct Kept {
    pub place: usize,
    pub years: Vec<Leafing>,
    lo: Vec3,
    hi: Vec3,
    pub stood: Vec<Stood>,
}

/// What was clicked at the real places (`stage::Showcase::named`): one of a place's plants, by its
/// place among `Stands`' and among that place's; or one of the animals, as it is drawn (roam.rs).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clicked {
    Plant(usize, usize),
    Animal(Entity),
}

/// What the card says of what was clicked: its name, which stands out (stage.rs), and the rest.
#[derive(Clone, Debug, PartialEq)]
pub struct Words {
    pub name: String,
    pub about: String,
}

impl Stands {
    /// A real place's plants, as they are drawn.
    pub fn add(&mut self, place: usize, years: Vec<Leafing>, stood: Vec<Stood>) {
        if stood.is_empty() {
            return;
        }
        let lo = stood.iter().fold(Vec3::MAX, |m, s| m.min(s.at - Vec3::new(s.wide(), 0.0, s.wide())));
        let hi = stood.iter().fold(Vec3::MIN, |m, s| m.max(s.at + Vec3::new(s.wide(), s.high, s.wide())));
        self.0.push(Kept { place, years, lo, hi, stood });
    }

    /// The plant clicked, by its place here (`Clicked::Plant`).
    pub fn get(&self, k: usize, i: usize) -> Option<(&Kept, &Stood)> {
        let kept = self.0.get(k)?;
        Some((kept, kept.stood.get(i)?))
    }

    /// The plant a ray from `o` along `d` (of length 1) names, if any: the nearest along it of
    /// those it passes through, or the one it passes nearest on the screen within `REACH`
    /// pixels; none of those further along it than `ground`, where it meets the ground. `px` is
    /// how wide a pixel is a cell from the eye (tree_fade.rs `pixel_per_cell`). By its place here
    /// (`Clicked::Plant`).
    pub fn under(&self, o: Vec3, d: Vec3, ground: f32, px: f32) -> Option<(usize, usize)> {
        let mut through: Option<(f32, (usize, usize))> = None;
        let mut near: Option<(f32, (usize, usize))> = None;
        for (k, kept) in self.0.iter().enumerate() {
            // (a place's box grown by as much as `REACH` pixels come to at its far side)
            let pad = Vec3::splat(REACH * px * (o.distance(kept.lo).max(o.distance(kept.hi))));
            if !meets(o, d, kept.lo - pad, kept.hi + pad) {
                continue;
            }
            for (i, s) in kept.stood.iter().enumerate() {
                let wide = s.wide();
                if let Some(t) = through_at(o, d, s).filter(|&t| t <= ground + wide) {
                    if through.is_none_or(|(b, _)| t < b) {
                        through = Some((t, (k, i)));
                    }
                    continue;
                }
                let (t, miss) = pass(o, d, s);
                if t <= 0.0 || t > ground + wide {
                    continue;
                }
                let off = (miss - wide).max(0.0) / (px * t);
                if off <= REACH && near.is_none_or(|(b, _)| off < b) {
                    near = Some((off, (k, i)));
                }
            }
        }
        through.or(near).map(|(_, at)| at)
    }
}

/// Whether a ray from `o` along `d` meets a box.
fn meets(o: Vec3, d: Vec3, lo: Vec3, hi: Vec3) -> bool {
    let inv = d.recip();
    let (a, b) = ((lo - o) * inv, (hi - o) * inv);
    let (enter, leave) = (a.min(b).max_element(), a.max(b).min_element());
    leave >= enter.max(0.0)
}

/// How far along a ray from `o` along `d` (of length 1) it first comes into a plant, if it does: into
/// the band of its height (`BANDS`) nearest the eye that it passes through, where it comes nearest
/// the plant's middle within it.
fn through_at(o: Vec3, d: Vec3, s: &Stood) -> Option<f32> {
    let flat = Vec2::new(d.x, d.z);
    let rel = Vec2::new(s.at.x - o.x, s.at.z - o.z);
    let nearest = rel.dot(flat) / flat.length_squared().max(1e-9);
    let mut first: Option<f32> = None;
    for (k, &r) in s.round.iter().enumerate() {
        let (y0, y1) = (s.at.y + s.high * k as f32 / BANDS as f32, s.at.y + s.high * (k + 1) as f32 / BANDS as f32);
        // how far along the ray it is within the band's heights
        let (from, to) = if d.y.abs() > 1e-6 {
            let (a, b) = ((y0 - o.y) / d.y, (y1 - o.y) / d.y);
            (a.min(b), a.max(b))
        } else if (y0..=y1).contains(&o.y) {
            (f32::NEG_INFINITY, f32::INFINITY)
        } else {
            continue;
        };
        if to <= 0.0 {
            continue;
        }
        let t = nearest.clamp(from.max(0.0), to);
        if (rel - flat * t).length() <= r && first.is_none_or(|f| t < f) {
            first = Some(t);
        }
    }
    first
}

/// How far along a ray from `o` along `d` (of length 1) it comes nearest a plant's upright line,
/// from its foot to its top, and how near.
fn pass(o: Vec3, d: Vec3, s: &Stood) -> (f32, f32) {
    let flat = Vec2::new(d.x, d.z);
    let rel = Vec2::new(s.at.x - o.x, s.at.z - o.z);
    let t = rel.dot(flat) / flat.length_squared().max(1e-9);
    let y = o.y + d.y * t;
    if y < s.at.y || y > s.at.y + s.high {
        // past its foot or its top: how near it comes to that
        let q = Vec3::new(s.at.x, y.clamp(s.at.y, s.at.y + s.high), s.at.z);
        let t = (q - o).dot(d);
        return (t, (o + d * t).distance(q));
    }
    (t, (rel - flat * t).length())
}

/// A name as the card writes it: each word with a capital but the small ones that join them, as
/// Lexi writes them ("Scots Pine"): the catalogue's "silver maple and box-elder", Silver Maple and
/// Box-elder.
pub fn title(name: &str) -> String {
    let word = |(i, w): (usize, &str)| {
        if i > 0 && matches!(w, "and" | "or" | "of" | "the" | "de" | "in") {
            return w.to_string();
        }
        let mut c = w.chars();
        c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
    };
    name.split(' ').enumerate().map(word).collect::<Vec<_>>().join(" ")
}

/// A part of a sentence with a capital.
fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}

/// When in the year a phase of it falls, in words: "early April", "mid-July", "late October"
/// (`living::middle_of`: nought is the 21st of December).
pub fn date(phase: f32) -> String {
    let months = (phase + 0.976).rem_euclid(1.0) * 12.0;
    let m = (months as usize).min(11);
    let part = match months.fract() {
        f if f < 1.0 / 3.0 => "early ",
        f if f < 2.0 / 3.0 => "mid-",
        _ => "late ",
    };
    format!("{part}{}", crate::clock::MONTHS[m])
}

/// The weeks a thing is out (`out`, at a phase of the year), the next to come from `phase` and to
/// its end, as the phases they start and end at, to a fifth of a week; none where it never is,
/// and the whole year where it never is not.
fn weeks(out: impl Fn(f32) -> bool, phase: f32) -> Option<Option<(f32, f32)>> {
    const STEPS: usize = 260;
    let at = |i: usize| phase + i as f32 / STEPS as f32;
    let on: Vec<bool> = (0..=STEPS).map(|i| out(at(i))).collect();
    if on.iter().all(|&o| o) {
        return Some(None);
    }
    // where it is out now, from now; else from when it next comes out
    let start = if on[0] { 0 } else { (1..=STEPS).find(|&i| on[i])? };
    let end = (start..=STEPS).find(|&i| !on[i]).unwrap_or(STEPS);
    let from = if on[0] { (1..=STEPS).rev().find(|&i| !on[i]).map_or(0, |i| i + 1) } else { start };
    Some(Some((at(from), at(end - 1))))
}

/// What the card says of one of a real place's plants (`Stood`) at a phase of the year: its name;
/// where its leaves are in their year (the place's, or one of its own: `Goes`), or that it is
/// green the year round; its flowers or its fruit, out now or when they will be (by its spot's
/// cold, as `stage::wild_blossom` shows them); the tree it stands under, where it is of the
/// woods' floor; and its place.
pub fn plant_words(cat: &Catalogue, kept: &Kept, s: &Stood, phase: f32) -> Words {
    let (p, place) = (&cat.plants[s.which as usize], &cat.places[kept.place]);
    let mut about = Vec::new();
    // its leaves, by the year they go by: the island's own where the place has none
    let year = match s.year {
        Goes::Place if place.ever_in_leaf() => None,
        Goes::Kept => None,
        Goes::Place => Some(place.leafing()),
        Goes::Own(k) => Some(kept.years.get(k as usize).copied()),
    };
    about.push(match year {
        None => "Green the year round".to_string(),
        Some(y) => {
            let now = match super::report::leaves_in(y.map_or(phase, |y| y.island_phase(phase))) {
                "leaf" => "in leaf",
                "turn" => "turning",
                "gold" => "gold",
                _ => "bare",
            };
            format!("Sheds its leaves, and is {now}")
        }
    });
    if let (Some(blooms), true) = (p.blooms, p.form.blossoms()) {
        let word = if p.form.fruits() { "fruit" } else { "flower" };
        let cold = (s.cold / super::wilds::BLOSSOM_COLD).round() * super::wilds::BLOSSOM_COLD;
        let out = |ph: f32| place.shows(blooms, ph, cold) >= 0.5;
        match weeks(out, phase) {
            Some(None) => about.push(format!("In {word} the year round")),
            Some(Some((_, to))) if out(phase) => about.push(format!("In {word} until {}", date(to))),
            Some(Some((from, to))) => about.push(format!("In {word} from {} to {}", date(from), date(to))),
            None => {}
        }
    }
    if let Some(t) = s.under {
        about.push(format!("Of the woods' floor, under the {}", cat.plants[t as usize].name));
    }
    about.push(format!("At {}", place.name));
    Words { name: title(&p.name), about: about.join("\n") }
}

/// What the card says of one of a real place's animals (`roam::Seen`): its name; a male, a female
/// or a young one, where the drawing tells them apart (a buck's antlers, a boar's tusks; not a
/// stag in winter, his antlers shed), and what it is doing; whether it is at its place the year
/// round, or only in its summer, its winter or the like (`Place::seasons`); and its place.
pub fn animal_words(cat: &Catalogue, seen: &Seen) -> Words {
    let (a, place, b) = (&cat.animals[seen.b.kind], &cat.places[seen.place], &seen.b);
    // (the grown are drawn at 0.9 of their size or more, the young at less: wilds.rs `animals`)
    let who = if a.young.is_some() && b.size < 0.9 {
        Some("a young one")
    } else if b.male {
        Some("a male")
    } else if b.form.males_apart() && !(b.winter && b.form.antlered()) {
        Some("a female")
    } else {
        None
    };
    let doing = match who {
        Some(w) => format!("{}, {}", capital(w), seen.now.word()),
        None => capital(seen.now.word()),
    };
    let here = match (seen.year_round, place.seasons(), seen.lean) {
        (false, Some([one, two]), Some(lean)) => {
            let (here, gone) = if lean { (two, one) } else { (one, two) };
            format!("Here {here}, gone {gone}")
        }
        _ => "Here the year round".to_string(),
    };
    Words { name: title(&a.name), about: [doing, here, format!("At {}", place.name)].join("\n") }
}

/// What a click says at the real places (`stage::Showcase::named`): of the plant under the pointer
/// (`Stands::under`), putting the game's own note on the spot away as a click at the fair does; or
/// of the animal it follows (follow.rs, whose click comes first and leaves nothing on the ground
/// picked), for as long as it is followed; nothing where it falls on neither, or at the fair
/// (`stage::picks`, just before this, says what is there). Its words are said again as the season
/// shown moves and the animal goes about.
#[allow(clippy::too_many_arguments)]
pub fn names(
    mut picked: ResMut<crate::Picked>,
    mut show: ResMut<super::stage::Showcase>,
    stands: Res<Stands>,
    following: Res<crate::follow::Following>,
    roaming: Res<super::roam::Roaming>,
    data: Res<crate::Data>,
    (clock, sm): (Res<crate::SeasonClock>, Option<Res<crate::SeasonMats>>),
    cams: Query<(&Camera, &GlobalTransform, &Projection), With<crate::MainCam>>,
    mut last: Local<(u32, Option<Entity>)>,
) {
    let cat = Catalogue::standard();
    // the animal followed, if it is one of a real place's
    let animal = following.on.filter(|&e| roaming.seen(e).is_some()).map(Clicked::Animal);
    if following.on != last.1 {
        last.1 = following.on;
        if animal.is_some() {
            show.selected = None;
            show.named = animal.map(|c| (c, Words { name: String::new(), about: String::new() }));
        } else if matches!(show.named, Some((Clicked::Animal(_), _))) {
            show.named = None;
        }
    }
    if picked.stamp != last.0 {
        last.0 = picked.stamp;
        if let Some((x, z)) = picked.at {
            let plant = (|| {
                if show.selected.is_some() {
                    return None;
                }
                // the ray from the eye to the spot picked on the ground, the pointer's (or a
                // script's `pick:`, which has no pointer)
                let (cam, cam_t, proj) = cams.single().ok()?;
                let fov = match proj {
                    Projection::Perspective(p) => p.fov,
                    _ => 30f32.to_radians(),
                };
                let px = crate::tree_fade::pixel_per_cell(fov, cam.logical_viewport_size().map_or(1000.0, |s| s.y));
                let o = cam_t.translation();
                let to = Vec3::new(x, crate::world::height_at(&data.g, x, z).max(0.0), z) - o;
                stands.under(o, to.normalize_or_zero(), to.length(), px).map(|(k, i)| Clicked::Plant(k, i))
            })();
            if plant.is_some() {
                picked.what = None;
            }
            let clicked = if show.selected.is_some() { None } else { plant.or(animal) };
            show.named = clicked.map(|c| (c, Words { name: String::new(), about: String::new() }));
        }
    }
    // its words, at the season shown now
    let Some((clicked, said)) = &show.named else { return };
    let phase = crate::season_phase(&clock, sm.and_then(|sm| sm.forced));
    let words = match *clicked {
        Clicked::Plant(k, i) => stands.get(k, i).map(|(kept, s)| plant_words(cat, kept, s, phase)),
        Clicked::Animal(e) => roaming.seen(e).map(|seen| animal_words(cat, &seen)),
    };
    match words {
        Some(w) if w != *said => show.named.as_mut().unwrap().1 = w,
        Some(_) => {}
        None => show.named = None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_written_with_its_capitals() {
        assert_eq!(title("plains zebra"), "Plains Zebra");
        assert_eq!(title("scots pine"), "Scots Pine");
        assert_eq!(title("thomson's gazelle"), "Thomson's Gazelle");
        assert_eq!(title("silver maple and box-elder"), "Silver Maple and Box-elder");
        assert_eq!(title("patauá and bacaba"), "Patauá and Bacaba");
        assert_eq!(title("canela-de-ema"), "Canela-de-ema");
        assert_eq!(title("ölands"), "Ölands");
    }

    #[test]
    fn a_time_of_year_is_said_in_words() {
        use crate::living::middle_of;
        assert_eq!(date(middle_of(3)), "mid-April");
        assert_eq!(date(middle_of(0)), "mid-January");
        assert_eq!(date(0.0), "late December");
        assert_eq!(date(middle_of(9) - 0.03), "early October");
        // the weeks to come, from now or from when they come again
        let out = |ph: f32| (0.2..0.3).contains(&ph.rem_euclid(1.0));
        // (round the year: out since 0.2, a year on from 0.25 back round to it)
        let (from, to) = weeks(out, 0.25).unwrap().unwrap();
        assert!((from.rem_euclid(1.0) - 0.2).abs() < 0.01 && (to - 0.3).abs() < 0.01, "{from} {to}");
        let (from, to) = weeks(out, 0.6).unwrap().unwrap();
        assert!((from - 1.2).abs() < 0.01 && (to - 1.3).abs() < 0.01, "{from} {to}");
        assert_eq!(weeks(|_| true, 0.4), Some(None));
        assert_eq!(weeks(|_| false, 0.4), None);
    }

    /// A plant of a real place said at a time of year, kept by itself as the showcase keeps it.
    fn plant_at(place: &str, plant: &str, under: Option<&str>, year: Goes, phase: f32) -> Words {
        let cat = Catalogue::standard();
        let k = |name: &str| cat.plants.iter().position(|p| p.name == name).unwrap() as u16;
        let place = cat.places.iter().position(|p| p.name == place).unwrap();
        let s = Stood { at: Vec3::ZERO, high: 0.1, round: [0.03; BANDS], which: k(plant), under: under.map(k), cold: 0.0, year };
        let kept = Kept { place, years: Vec::new(), lo: Vec3::ZERO, hi: Vec3::ONE, stood: vec![s] };
        plant_words(cat, &kept, &kept.stood[0], phase)
    }

    #[test]
    fn a_plant_is_said_with_its_leaves_its_flowers_its_tree_and_its_place() {
        use crate::living::middle_of;
        let birch = plant_at("Örnsköldsvik", "birch", None, Goes::Place, middle_of(6));
        assert_eq!(birch.name, "Birch");
        assert_eq!(birch.about, "Sheds its leaves, and is in leaf\nAt Örnsköldsvik");
        assert!(plant_at("Örnsköldsvik", "birch", None, Goes::Place, middle_of(0)).about.starts_with("Sheds its leaves, and is bare"));
        let spruce = plant_at("Örnsköldsvik", "spruce", None, Goes::Kept, middle_of(0));
        assert_eq!((spruce.name.as_str(), spruce.about.as_str()), ("Spruce", "Green the year round\nAt Örnsköldsvik"));
        // of the woods' floor, under its tree
        assert!(plant_at("Örnsköldsvik", "juniper", Some("spruce"), Goes::Kept, 0.5).about.contains("\nOf the woods' floor, under the spruce\n"));
        // Cairo's dates, hanging from the middle of August to the middle of October
        let dates = plant_at("Cairo", "date palm", None, Goes::Kept, middle_of(8));
        assert!(dates.about.contains("In fruit until") && dates.about.contains("October"), "{}", dates.about);
        let dates = plant_at("Cairo", "date palm", None, Goes::Kept, middle_of(3));
        assert!(dates.about.contains("In fruit from") && dates.about.contains("August to") && dates.about.ends_with("At Cairo"), "{}", dates.about);
    }

    #[test]
    fn an_animal_is_said_as_a_male_a_female_or_a_young_one_and_when_it_is_here() {
        let cat = Catalogue::standard();
        let kind = cat.animals.iter().position(|a| a.name == "roe deer").unwrap();
        let place = cat.places.iter().position(|p| p.name == "Örnsköldsvik").unwrap();
        let b = super::super::wilds::Beast { kind, place, form: cat.animals[kind].form, at: Vec2::ZERO, heading: 0.0, size: 1.0, male: true, winter: false, tint: 0.5, grazing: false, leader: None, offset: Vec2::ZERO, perched: None };
        let seen = |b: super::super::wilds::Beast, lean: Option<bool>, year_round: bool, now: super::super::roam::Now| animal_words(cat, &Seen { b, place, lean, year_round, now });
        use super::super::roam::Now;
        let buck = seen(b, Some(false), true, Now::Feeding);
        assert_eq!((buck.name.as_str(), buck.about.as_str()), ("Roe Deer", "A male, feeding\nHere the year round\nAt Örnsköldsvik"));
        // a doe, and a young one; a deer in winter, a buck's antlers shed, told from none
        assert!(seen(super::super::wilds::Beast { male: false, ..b }, Some(false), true, Now::Walking).about.starts_with("A female, walking\n"));
        assert!(seen(super::super::wilds::Beast { male: false, size: 0.62, ..b }, Some(false), true, Now::Walking).about.starts_with("A young one, walking\n"));
        assert!(seen(super::super::wilds::Beast { male: false, winter: true, ..b }, Some(true), true, Now::Looking).about.starts_with("Looking about\n"));
        // only in a part of the year
        assert!(seen(b, Some(true), false, Now::Feeding).about.contains("\nHere in winter, gone in summer\n"));
        assert!(seen(b, Some(false), false, Now::Feeding).about.contains("\nHere in summer, gone in winter\n"));
    }

    /// A tree, a herb in front of it to one side and a herb behind it, seen from the side and
    /// from above.
    #[test]
    fn a_click_names_the_nearest_plant_it_falls_on_or_the_one_it_falls_by() {
        let one = |x: f32, z: f32, high: f32, wide: f32, which: u16| Stood { at: Vec3::new(x, 0.0, z), high, round: [wide; BANDS], which, under: None, cold: 0.0, year: Goes::Kept };
        let mut stands = Stands::default();
        stands.add(0, Vec::new(), vec![one(0.0, 0.0, 0.1, 0.03, 0), one(-0.2, 0.1, 0.006, 0.004, 1), one(0.2, 0.0, 0.006, 0.004, 2)]);
        // a pixel a thousandth of a cell from the eye: 0.05 a cell off at fifty cells
        let px = 0.001;
        let from = |eye: Vec3, at: Vec3| {
            let d = (at - eye).normalize();
            // (the ground, level at nought)
            let ground = if d.y < 0.0 { -eye.y / d.y } else { f32::INFINITY };
            stands.under(eye, d, ground, px).map(|(_, i)| i)
        };
        let side = Vec3::new(-3.0, 0.05, 0.0);
        // the tree's crown
        assert_eq!(from(side, Vec3::new(0.0, 0.05, 0.0)), Some(0));
        // the herb in front, at its height
        assert_eq!(from(side, Vec3::new(-0.2, 0.003, 0.1)), Some(1));
        // the one behind the tree is hidden by it
        assert_eq!(from(side, Vec3::new(0.2, 0.003, 0.0)), Some(0));
        // from above, the herb behind it, and beside it, three pixels off its edge
        let above = Vec3::new(0.2, 3.0, 0.0);
        assert_eq!(from(above, Vec3::new(0.2, 0.0, 0.0)), Some(2));
        let off = 0.004 + 3.0 * px * 3.0;
        assert_eq!(from(above, Vec3::new(0.2, 0.0, off)), Some(2));
        // and twenty pixels off it: none, the ground is clicked
        let off = 0.004 + 20.0 * px * 3.0;
        assert_eq!(from(above, Vec3::new(0.2, 0.0, off)), None);
        // a ray that meets the ground before it comes to a plant names none: a hill between
        let d = (Vec3::new(0.0, 0.05, 0.0) - side).normalize();
        assert_eq!(stands.under(side, d, 1.0, px), None);
        // nor one behind the eye
        assert_eq!(stands.under(Vec3::new(1.0, 0.05, 0.0), Vec3::X, f32::INFINITY, px), None);
    }
}
