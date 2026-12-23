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
//! round or only in a part of it; and its place (`animal_words`). Of a flower of the ground, where
//! a click on the ground falls in one of its drifts (`bed_at`): until when it is in flower, where
//! it grows of the woods and the open ground, and its place (`flower_words`). The words are
//! given their place and what it is called, so that a game's land, whose places have no names,
//! says them too.
//!
//! A plant is found along the pointer's ray (`Stands::under`): each is taken as a stack of upright
//! cylinders, one to each band of its height, each as wide as the plant reaches in it (wilds.rs
//! `Stood`: a spruce wide at its foot and narrow at its top), and the nearest along the ray of
//! those it passes through is named; where it passes through none, the one it passes nearest on
//! the screen within `REACH` pixels, a small plant far off being hard to click on; none beyond
//! the ground the ray meets, which hides them. A flower is found where the click meets the
//! ground: of the place there, on the kind of ground there, each of its flowers out as far as it
//! carpets that ground in its weeks, and in its beds where the ground's shader draws them, by the
//! same noises (`drift`).

use bevy::prelude::*;

use super::roam::Seen;
use super::wilds::{Goes, Stood, BANDS};
use crate::fields::smoothstep;
use crate::living::{Blooms, Catalogue, Flower, Grows, Leafing, Place, Site};
use crate::world::{over_on, vnoise, Ground};

/// How near the pointer a plant must pass on the screen, in logical pixels from its edge, for a
/// click that falls on no plant to name it.
pub const REACH: f32 = 8.0;

/// The ground's shader's flowers' beds (terrain.wesl `flower_drifts`, held to it by
/// shader_twin.rs): the most of the ground a flower carpets, in the heart of its weeks
/// (`FLOWER_DRIFTS`); how many of its beds there are to a cell across (`FLOWER_BEDS`); how much
/// of a bed its heads cover where it is thick (`FLOWER_HEAD_FILL`), and how thick its leaves are
/// in its heart (`FLOWER_BED_THICK`).
pub const FLOWER_DRIFTS: f32 = 0.2;
pub const FLOWER_BEDS: f32 = 4.0;
pub const FLOWER_HEAD_FILL: f32 = 0.471;
pub const FLOWER_BED_THICK: f32 = 0.735;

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
/// place among `Stands`' and among that place's; one of the animals, as it is drawn (roam.rs); or
/// one of a place's flowers, in its drift (`Bed`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clicked {
    Plant(usize, usize),
    Animal(Entity),
    Flower(Bed),
}

/// One of a place's flowers where a click fell in its drift (`bed_at`): the place, by its place
/// among the field's (`conditions::Field::places`); the flower, by its place in the catalogue; the
/// kind of ground the click fell on; and how much colder that spot is than the place's months, in
/// tenths of a degree (sites.rs `cold_at`), for its weeks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bed {
    pub place: u32,
    pub flower: u16,
    pub site: Site,
    pub cold: i16,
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
    /// (`Clicked::Plant`), and whether the ray passes through it (a flower the ray meets on the
    /// ground is named before one it only passes by: `first`).
    pub fn under(&self, o: Vec3, d: Vec3, ground: f32, px: f32) -> Option<(usize, usize, bool)> {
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
        through.map(|(_, (k, i))| (k, i, true)).or(near.map(|(_, (k, i))| (k, i, false)))
    }
}

/// The ray from an eye at `o` to a spot picked on the ground, the pointer's (or a script's
/// `pick:`, which has no pointer), for `Stands::under`: the way to the spot (of length 1), and how
/// far off it is.
pub fn ray_to(o: Vec3, g: &Ground, x: f32, z: f32) -> (Vec3, f32) {
    let to = Vec3::new(x, crate::world::height_at(g, x, z).max(0.0), z) - o;
    (to.normalize_or_zero(), to.length())
}

/// What a click names, of the plant along its ray (`Stands::under`, with whether the ray passes
/// through it) and of a flower whose drift it falls in on the ground (`bed`, looked for only
/// where the ray passes through no plant): the plant it passes through, else the flower, else
/// the plant it passes by.
pub fn first(plant: Option<(Clicked, bool)>, bed: impl FnOnce() -> Option<Clicked>) -> Option<Clicked> {
    match plant {
        Some((p, true)) => Some(p),
        _ => bed().or(plant.map(|(p, _)| p)),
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

/// How thick a place's `f`th flower's bed (`Catalogue::flowers_of`) is at a spot (in cells), 0 to
/// 1, where it is out on `out` of the ground there (its share of the kinds of ground in its weeks),
/// as the ground's shader draws its beds where they are seen whole and its heads lie flat
/// (terrain.wesl `flower_drifts`): thick in its heart, thinning to its edge, where the noise is
/// over the line of all its share, and none out of them.
pub fn drift(p: Vec2, f: usize, out: f32) -> f32 {
    let a = (FLOWER_DRIFTS * out / (FLOWER_BED_THICK * FLOWER_HEAD_FILL)).min(1.0);
    let (fine, speck) = (vnoise(p.x * 9.0, p.y * 9.0, 183), vnoise(p.x * 23.0, p.y * 23.0, 187));
    let q = (p + 0.06 * Vec2::new(fine, speck)) * FLOWER_BEDS;
    smoothstep(over_on(a), over_on(0.5 * a), vnoise(q.x, q.y, 191 + 20 * f as i32))
}

/// How far a flower has the water to grow in on a kind of ground at a phase of the year, as the
/// ground's shader lets it carpet the ground (terrain.wesl `conditions_ground`): one that goes by
/// the warmth as far as the ground has it (`Place::water_on`), but where its roots are deep
/// (`Flower::deep`); one that goes by the rains wholly.
fn water(place: &Place, f: &Flower, site: Site, phase: f32) -> f32 {
    match f.blooms {
        Blooms::Warmth(_) | Blooms::Across(_) if !f.deep => place.water_on(site, phase),
        _ => 1.0,
    }
}

/// The flower whose drift a click on the ground at a spot (in cells) falls in at a phase of the
/// year, if any: of the place there (`conditions::Field::drawn_at`), on the kind of ground there
/// (sites.rs `site_at`), each of its flowers (`Catalogue::flowers_of`) out as far as it carpets
/// the kinds of ground there by their shares (`Catalogue::covering`, `sites::shares_at`) with the
/// water to grow in, in its weeks on land as cold as the spot, on the woods' floor alone or the
/// open ground alone as far as the spot is that (`sites::SiteGrid::floor_at`, read a little way
/// off by two noises of the spot's own, about a tree's spacing across), as the ground's shader
/// lays them (terrain.wesl `conditions_ground`); and of two whose drifts meet there, the one drawn
/// over the other, the later.
pub fn bed_at(g: &Ground, cat: &Catalogue, x: f32, z: f32, phase: f32) -> Option<Bed> {
    bed_on(g, cat, x, z, phase, |x, z| g.sites.floor_at(x, z))
}

/// The flower whose drift a click at a spot falls in, as `bed_at` finds it, of the place the
/// ground shows there (`conditions::Field::drawn_at`: on a game's land, ragged into its
/// neighbours'; at the showcase, whose cells' sides are its land's, the cell's own), with how far
/// the spot is the woods' floor and how far the open ground at a spot (`floor`): a game's year's
/// (what_here.rs).
pub fn bed_on(g: &Ground, cat: &Catalogue, x: f32, z: f32, phase: f32, floor: impl Fn(f32, f32) -> [f32; 2]) -> Option<Bed> {
    let (k, _) = g.conditions.drawn_at(x, z)?;
    let place = g.conditions.places.get(k)?;
    let site = crate::sites::site_at(g, x, z, place.waters())?;
    let cold = crate::sites::cold_at(g, x, z, Some(site), place.station());
    let covering = cat.covering(place);
    let flowers = cat.flowers_of(place);
    let shares = crate::sites::shares_at(g, x, z);
    let fray = 0.07 * Vec2::new(vnoise(x * 5.0 + 2.3, z * 5.0 + 8.9, 241), vnoise(x * 5.0 + 6.7, z * 5.0 + 1.3, 243));
    let floor = floor(x + fray.x, z + fray.y);
    let (_, &(f, _)) = flowers.iter().enumerate().rev().find(|(i, (f, _))| {
        let lies = match f.grows_in {
            Grows::InWoods | Grows::InShade => floor[0],
            Grows::InOpen => floor[1],
            Grows::Anywhere => 1.0,
        };
        // (on the rock, the dry and the fresh ground with the water the months give, and on the
        // moist, the wet and the shore with what a floodplain's has: `water`)
        let (months, plain) = (water(place, f, Site::Fresh, phase), water(place, f, Site::Moist, phase));
        let on = (0..6).map(|s| shares[s] * covering[s].flowers[*i] * if s < 3 { months } else { plain }).sum::<f32>();
        let share = (lies * on).min(1.0);
        let out = share * place.shows(f.blooms, phase, cold);
        out > 0.0 && drift(Vec2::new(x, z), *i, out) > 0.0
    })?;
    let flower = cat.flowers.iter().position(|c| std::ptr::eq(c, f))?;
    Some(Bed { place: k as u32, flower: flower as u16, site, cold: (cold * 10.0).round() as i16 })
}

/// A name as the card writes it: each word with a capital but the small ones that join them, as
/// Lexi writes them ("Scots Pine"): the catalogue's "silver maple and box-elder", Silver Maple and
/// Box-elder.
pub fn title(name: &str) -> String {
    let word = |(i, w): (usize, &str)| if i > 0 && matches!(w, "and" | "or" | "of" | "the" | "de" | "in") { w.to_string() } else { capital(w) };
    name.split(' ').enumerate().map(word).collect::<Vec<_>>().join(" ")
}

/// A part of a sentence with a capital.
pub fn capital(s: &str) -> String {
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

/// What the card says of one of a place's plants (`Stood`) at a phase of the year: its name;
/// where its leaves are in their year (the place's, or one of its own, `years`: `Goes`), or that it
/// is green the year round; its flowers or its fruit, out now or when they will be (by its spot's
/// cold, as `stage::wild_blossom` shows them, where it is drawn with them); the tree it stands
/// under, where it is of the woods' floor; and its place, `at`, where it has a name.
pub fn plant_words(cat: &Catalogue, place: &Place, years: &[Leafing], s: &Stood, phase: f32, at: Option<&str>) -> Words {
    let p = &cat.plants[s.which as usize];
    let mut about = Vec::new();
    // its leaves, by the year they go by: the island's own where the place has none
    let sheds = |y: Option<Leafing>| {
        let now = match super::report::leaves_in(y.map_or(phase, |y| y.island_phase(phase))) {
            "leaf" => "in leaf",
            "turn" => "turning",
            "gold" => "gold",
            _ => "bare",
        };
        format!("Sheds its leaves, and is {now}")
    };
    about.push(match s.year {
        Goes::Bare => "Bare the year round".to_string(),
        Goes::Kept => "Green the year round".to_string(),
        Goes::Place if place.ever_in_leaf() => "Green the year round".to_string(),
        Goes::Place => sheds(place.leafing()),
        Goes::Own(k) => sheds(years.get(k as usize).copied()),
    });
    if let (Some(blooms), true, Some(cold)) = (p.blooms, p.form.blossoms(), s.cold) {
        let word = if p.form.fruits() { "fruit" } else { "flower" };
        let cold = (cold / super::wilds::BLOSSOM_COLD).round() * super::wilds::BLOSSOM_COLD;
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
    about.extend(at.map(|at| format!("At {at}")));
    Words { name: title(&p.name), about: about.join("\n") }
}

/// What the card says of one of a place's flowers where a click fell in its drift (`Bed`) at a
/// phase of the year: its name; until when it is in flower on the ground it was clicked on, or,
/// gone over since, when it will be again; where it grows, of the woods' floor and the open
/// ground; and its place, `at`, where it has a name.
pub fn flower_words(cat: &Catalogue, place: &Place, bed: Bed, phase: f32, at: Option<&str>) -> Words {
    let f = &cat.flowers[bed.flower as usize];
    let cold = bed.cold as f32 / 10.0;
    let out = |ph: f32| place.shows(f.blooms, ph, cold) * water(place, f, bed.site, ph) >= 0.5;
    let mut about = Vec::new();
    match weeks(out, phase) {
        Some(None) => about.push("In flower the year round".to_string()),
        Some(Some((_, to))) if out(phase) => about.push(format!("In flower until {}", date(to))),
        Some(Some((from, to))) => about.push(format!("In flower from {} to {}", date(from), date(to))),
        None => {}
    }
    match f.grows_in {
        Grows::InWoods | Grows::InShade => about.push("On the woods' floor".to_string()),
        Grows::InOpen => about.push("On the open ground".to_string()),
        Grows::Anywhere => {}
    }
    about.extend(at.map(|at| format!("At {at}")));
    Words { name: title(&f.name), about: about.join("\n") }
}

/// What the card says of one of a real place's animals (`roam::Seen`): its name; a male, a female
/// or a young one, where the drawing tells them apart (a buck's antlers, a boar's tusks; not a
/// stag in winter, his antlers shed), and what it is doing; whether it is at its place the year
/// round, or only in its summer, its winter or the like (`Place::seasons`, of its `place`); and its
/// place, `at`, where it has a name.
pub fn animal_words(cat: &Catalogue, place: &Place, seen: &Seen, at: Option<&str>) -> Words {
    let (a, b) = (&cat.animals[seen.b.kind], &seen.b);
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
    let about: Vec<String> = [doing, here].into_iter().chain(at.map(|at| format!("At {at}"))).collect();
    Words { name: title(&a.name), about: about.join("\n") }
}

/// What a click says at the real places (`stage::Showcase::named`): of the plant under the pointer
/// (`Stands::under`), or else of the flower whose drift it falls in on the ground (`bed_at`),
/// putting the game's own note on the spot away as a click at the fair does; or of the animal it
/// follows (follow.rs, whose click comes first and leaves nothing on the ground picked), for as
/// long as it is followed; nothing where it falls on none of them, or at the fair (`stage::picks`,
/// just before this, says what is there). Its words are said again as the season shown moves and
/// the animal goes about: a plant's and a flower's only when the season shown has moved (`Noted`).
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
    mut last: Local<Noted>,
) {
    let cat = Catalogue::standard();
    let phase = crate::living::phase_of(crate::season_phase(&clock, sm.and_then(|sm| sm.forced)));
    // the animal followed, if it is one of a real place's
    let seen = following.on.and_then(|e| Some((e, roaming.seen(e)?)));
    let animal = seen.as_ref().map(|&(e, _)| Clicked::Animal(e));
    let now = show.named.as_ref().map(|n| n.0);
    let mut clicked = now;
    if following.on != last.on {
        last.on = following.on;
        if animal.is_some() {
            show.selected = None;
            clicked = animal;
        } else if matches!(clicked, Some(Clicked::Animal(_))) {
            clicked = None;
        }
    }
    if picked.stamp != last.stamp {
        last.stamp = picked.stamp;
        if let Some((x, z)) = picked.at {
            clicked = if show.selected.is_some() {
                None
            } else {
                let plant = cams.single().ok().and_then(|(cam, cam_t, proj)| {
                    let o = cam_t.translation();
                    let (d, ground) = ray_to(o, &data.g, x, z);
                    stands.under(o, d, ground, crate::tree_fade::pixel_of(cam, proj))
                });
                let plant = plant.map(|(k, i, through)| (Clicked::Plant(k, i), through));
                first(plant, || bed_at(&data.g, cat, x, z, phase).map(Clicked::Flower)).or(animal)
            };
            if matches!(clicked, Some(Clicked::Plant(..) | Clicked::Flower(_))) {
                picked.what = None;
            }
        }
    }
    // its words, at the season shown now
    let Some(c) = clicked else {
        if now.is_some() {
            show.named = None;
        }
        return;
    };
    let key = (c, phase.to_bits());
    if clicked == now && !matches!(c, Clicked::Animal(_)) && last.words == Some(key) && !stands.is_changed() {
        return;
    }
    last.words = Some(key);
    let words = match c {
        Clicked::Plant(k, i) => stands.get(k, i).map(|(kept, s)| {
            let place = &cat.places[kept.place];
            plant_words(cat, place, &kept.years, s, phase, Some(&place.name))
        }),
        Clicked::Animal(e) => seen.filter(|&(f, _)| f == e).map(|(_, seen)| {
            let place = &cat.places[seen.place];
            animal_words(cat, place, &seen, Some(&place.name))
        }),
        Clicked::Flower(bed) => data.g.conditions.places.get(bed.place as usize).map(|place| flower_words(cat, place, bed, phase, Some(&place.name))),
    };
    match words {
        Some(w) if show.named.as_ref().is_none_or(|(n, said)| *n != c || *said != w) => show.named = Some((c, w)),
        Some(_) => {}
        None => show.named = None,
    }
}

/// What `names` last went by (and a game's card's, what_here.rs): the click (`Picked::stamp`), the
/// thing followed, and what it last said words of, at which season shown (a phase's bits).
#[derive(Default)]
pub struct Noted {
    pub stamp: u32,
    pub on: Option<Entity>,
    pub words: Option<(Clicked, u32)>,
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
        let s = Stood { at: Vec3::ZERO, high: 0.1, round: [0.03; BANDS], which: k(plant), under: under.map(k), cold: Some(0.0), year };
        let place = &cat.places[place];
        plant_words(cat, place, &[], &s, phase, Some(&place.name))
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
        let seen = |b: super::super::wilds::Beast, lean: Option<bool>, year_round: bool, now: super::super::roam::Now| animal_words(cat, &cat.places[place], &Seen { b, place, lean, year_round, now }, Some("Örnsköldsvik"));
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
        // on a land whose places have no names (a game's), no place is said
        let unnamed = animal_words(cat, &cat.places[place], &Seen { b, place, lean: Some(false), year_round: true, now: Now::Feeding }, None);
        assert_eq!(unnamed.about, "A male, feeding\nHere the year round");
    }

    /// The showcase's standard map's ground, laid as the showcase lays it (`showcase::lay_ground`):
    /// made the first time a test asks (some three seconds).
    fn laid() -> &'static Ground {
        static MADE: std::sync::OnceLock<Ground> = std::sync::OnceLock::new();
        MADE.get_or_init(|| {
            let look = crate::look::Look::standard();
            let m = super::super::parse(super::super::STANDARD_MAP).unwrap();
            let fair = super::super::fair::plan(&m, &look.palette);
            let r = super::super::replay(&m, &fair);
            let mut g = crate::world::build_ground(&r);
            super::super::lay_ground(&fair, &mut g, &r, &look);
            g
        })
    }

    /// A real place's flowers named where a click falls in their drifts: at Coalbrookdale in the
    /// middle of May, of the spots of its land, those in a drift of one of its flowers out then,
    /// as many as its drifts cover there, each said with its weeks, its ground and its place; and
    /// none at Örnsköldsvik in the middle of January.
    #[test]
    fn a_click_on_a_flower_s_drift_names_it() {
        use crate::living::middle_of;
        let (g, cat) = (laid(), Catalogue::standard());
        let spots = |name: &str| -> Vec<Vec2> {
            let k = g.conditions.places.iter().position(|p| p.name == name).unwrap();
            (0..g.w * g.h)
                .filter(|&c| g.conditions.place_at((c % g.w) as f32 + 0.5, (c / g.w) as f32 + 0.5) == Some(k))
                .flat_map(|c| (0..16).map(move |t| Vec2::new((c % g.w) as f32 + (t % 4) as f32 / 4.0 + 0.125, (c / g.w) as f32 + (t / 4) as f32 / 4.0 + 0.125)))
                .collect()
        };
        let may = middle_of(4);
        let coal = spots("Coalbrookdale");
        let beds: Vec<(Vec2, Bed)> = coal.iter().filter_map(|&p| bed_at(g, cat, p.x, p.y, may).map(|b| (p, b))).collect();
        let place = &g.conditions.places[beds.first().expect("some of Coalbrookdale's flowers are named in May").1.place as usize];
        let its: Vec<&str> = cat.flowers_of(place).iter().map(|(f, _)| f.name.as_str()).collect();
        // (a flower's heads cover at the most FLOWER_DRIFTS of the ground it carpets, and its beds'
        // leaves as much again of it as their heads leave bare)
        let share = beds.len() as f32 / coal.len() as f32;
        assert!(share > 0.01 && share <= its.len() as f32 * (FLOWER_DRIFTS / (FLOWER_BED_THICK * FLOWER_HEAD_FILL)).min(1.0), "{share} of Coalbrookdale's land named");
        for &(p, b) in &beds {
            let f = &cat.flowers[b.flower as usize];
            assert!(its.contains(&f.name.as_str()), "{} is not one of Coalbrookdale's flowers", f.name);
            let words = flower_words(cat, place, b, may, Some(&place.name));
            assert_eq!(words.name, title(&f.name));
            assert!(words.about.starts_with("In flower") && words.about.ends_with("\nAt Coalbrookdale"), "{} at {p}: {}", f.name, words.about);
        }
        let names: std::collections::BTreeSet<&str> = beds.iter().map(|(_, b)| cat.flowers[b.flower as usize].name.as_str()).collect();
        // (and where, for a picture: the spots named, by the middle of the most named about them)
        let thick = |p: Vec2| beds.iter().filter(|(q, _)| q.distance(p) < 0.2).count();
        let most = beds.iter().map(|(p, _)| *p).max_by_key(|&p| thick(p)).unwrap();
        eprintln!("Coalbrookdale's flowers named in May: {names:?}, on {share:.3} of its land, the most of them about {most}");
        let orn = spots("Örnsköldsvik");
        assert!(orn.iter().all(|p| bed_at(g, cat, p.x, p.y, middle_of(0)).is_none()), "a flower is named at Örnsköldsvik in January");
    }

    /// A tree, a herb in front of it to one side and a herb behind it, seen from the side and
    /// from above.
    #[test]
    fn a_click_names_the_nearest_plant_it_falls_on_or_the_one_it_falls_by() {
        let one = |x: f32, z: f32, high: f32, wide: f32, which: u16| Stood { at: Vec3::new(x, 0.0, z), high, round: [wide; BANDS], which, under: None, cold: Some(0.0), year: Goes::Kept };
        let mut stands = Stands::default();
        stands.add(0, Vec::new(), vec![one(0.0, 0.0, 0.1, 0.03, 0), one(-0.2, 0.1, 0.006, 0.004, 1), one(0.2, 0.0, 0.006, 0.004, 2)]);
        // a pixel a thousandth of a cell from the eye: 0.05 a cell off at fifty cells
        let px = 0.001;
        let from = |eye: Vec3, at: Vec3| {
            let d = (at - eye).normalize();
            // (the ground, level at nought)
            let ground = if d.y < 0.0 { -eye.y / d.y } else { f32::INFINITY };
            stands.under(eye, d, ground, px).map(|(_, i, _)| i)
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
        // (passed by and not through, so that a flower on the ground there comes first)
        let through = |eye: Vec3, at: Vec3| stands.under(eye, (at - eye).normalize(), f32::INFINITY, px).map(|(_, _, t)| t);
        assert_eq!((through(above, Vec3::new(0.2, 0.0, 0.0)), through(above, Vec3::new(0.2, 0.0, off))), (Some(true), Some(false)));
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
