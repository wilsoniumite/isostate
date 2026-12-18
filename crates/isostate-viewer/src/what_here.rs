//! WHAT IT IS, IN A GAME (Lexi's Considering 8 of 17 December 2026, "What a thing is, said in the
//! game", its second part). A click on one of a game's plants of the catalogue's, a tree, a bush or
//! a plant of the woods' floor, or on one of its flowers' drifts on the ground, puts its name at the
//! head of the game's card, standing out, and under it the same few words the showcase's card says
//! of it (showcase/what.rs), then what the card says of the spot as before (main.rs
//! `inspect_panel`); and so does a click on one of its animals, which follows it (follow.rs), for
//! as long as it is followed. Its place is not said: a game's places have no names.
//!
//! The plants are found along the pointer's ray as the showcase's are (`what::Stands::under`),
//! as a whole year of them was drawn (scatter.rs `Clickable`), kept by their place and the square
//! they stand in (`SQUARE`). A flower is found where the click meets the ground as the showcase's
//! are (`what::bed_on`), where the game's ground is drawn from its conditions with its flowers
//! (terrain.wesl, where it calls `conditions_ground`): on a wood, a heath or a pasture, as far as it
//! is its place's by half or more, of the place the ground shows there (`conditions::Field::drawn_at`,
//! ragged into its neighbours'), on the year's woods' floor (scatter.rs `YearMeshes::floors`), and
//! not while the old ground is shown (old_ground.rs). A game's trees are drawn without their
//! flowers, so its card does not say when they flower (`plant_words`).

use std::collections::BTreeMap;

use bevy::prelude::*;

use crate::living::{Catalogue, Place};
use crate::showcase::roam::Roaming;
use crate::showcase::what::{self, Bed, Clicked, Stands, Words};
use crate::showcase::wilds::Stood;
use crate::world::{self, Ground, YearLand};

/// How many cells along each side a game's plants are kept together in, by their place (`Year::of`),
/// so that a click's ray passes over the squares it misses (`what::Stands::under`).
const SQUARE: f32 = 8.0;

/// A whole year's living things on a game's land as they are drawn, for a click to say what each is
/// (year.rs `build_scenery`): its plants of the catalogue's, by their place and the square they
/// stand in (`SQUARE`); how far each spot is the woods' floor and how far the open ground, on the
/// kinds of ground's grid (scatter.rs `YearMeshes::floors`); and the year's land, for the kind of
/// land a spot is (`world::class_at`).
pub struct Year {
    stands: Stands,
    floors: Vec<[f32; 2]>,
    land: YearLand,
}

impl Year {
    /// The year's, from its plants as they were drawn, each by its place among the field's
    /// (scatter.rs `YearMeshes::stood`), their leaves by the land's years (`conditions::LeafYears::years`).
    pub fn of(g: &Ground, stood: Vec<(u32, Stood)>, floors: Vec<[f32; 2]>, land: YearLand) -> Year {
        let mut kept: BTreeMap<(u32, i32, i32), Vec<Stood>> = BTreeMap::new();
        for (place, s) in stood {
            kept.entry((place, (s.at.x / SQUARE).floor() as i32, (s.at.z / SQUARE).floor() as i32)).or_default().push(s);
        }
        let mut stands = Stands::default();
        for ((place, ..), stood) in kept {
            stands.add(place as usize, g.conditions.leaf.years.clone(), stood);
        }
        Year { stands, floors, land }
    }

    /// What a click at a spot of the ground (in cells) names, as at the showcase (`what::names`):
    /// the plant the ray from the eye at `o` to it passes through, or else the flower whose drift it
    /// falls in (`bed_at`), or else the plant it passes near; `px` how wide a pixel is a cell from
    /// the eye; nothing while the old ground is shown (`old`) but a plant.
    #[allow(clippy::too_many_arguments)]
    pub fn clicked(&self, g: &Ground, cat: &Catalogue, o: Vec3, x: f32, z: f32, px: f32, phase: f32, old: bool) -> Option<Clicked> {
        let to = Vec3::new(x, world::height_at(g, x, z).max(0.0), z) - o;
        let plant = self.stands.under(o, to.normalize_or_zero(), to.length(), px);
        let flower = if plant.is_none_or(|p| !p.2) && !old { self.bed_at(g, cat, x, z, phase) } else { None };
        match (plant, flower) {
            (Some((k, i, true)), _) => Some(Clicked::Plant(k, i)),
            (_, Some(bed)) => Some(Clicked::Flower(bed)),
            (Some((k, i, false)), None) => Some(Clicked::Plant(k, i)),
            (None, None) => None,
        }
    }

    /// The flower whose drift a click at a spot (in cells) falls in at a phase of the year
    /// (`what::bed_on`), where the ground is drawn from its conditions with its flowers: on a wood,
    /// a heath or a pasture of a farmed land (`world::class_at`, the shader's class), as far as it
    /// is its place's own by half or more (`Field::drawn_at`'s second), of the place the ground
    /// shows there, on the year's woods' floor.
    pub fn bed_at(&self, g: &Ground, cat: &Catalogue, x: f32, z: f32, phase: f32) -> Option<Bed> {
        let (k, toned) = g.conditions.drawn_at(x, z)?;
        if toned < 0.5 || (g.conditions.farmed && !matches!(world::class_at(g, &self.land, x, z), world::WOOD | world::HEATH | world::PASTURE)) {
            return None;
        }
        what::bed_on(g, cat, x, z, phase, k, |x, z| crate::sites::floor_on(&self.floors, g.sites.w, g.sites.h, x, z))
    }
}

/// The year on screen's living things (year.rs `rebuild_year`): none on any land but a planet's.
#[derive(Resource, Default)]
pub struct Living(pub Option<Year>);

/// What the game's card names (main.rs `inspect_panel`), and a count raised each time its words
/// change, for the card to tell.
#[derive(Resource, Default)]
pub struct Named {
    pub what: Option<(Clicked, Words)>,
    pub said: u32,
}

impl Named {
    /// Its words, once they are said.
    pub fn words(&self) -> Option<&Words> {
        self.what.as_ref().map(|(_, w)| w).filter(|w| !w.name.is_empty())
    }
}

/// What a game's card says of one of its plants (`what::plant_words`, its place unnamed), but not
/// when it flowers or fruits: a game's trees are drawn without their flowers (year.rs `MESHES`).
pub fn plant_words(cat: &Catalogue, place: &Place, years: &[crate::living::Leafing], s: &Stood, phase: f32) -> Words {
    let w = what::plant_words(cat, place, years, s, phase, None);
    let about: Vec<&str> = w.about.lines().filter(|l| !l.starts_with("In flower") && !l.starts_with("In fruit")).collect();
    Words { name: w.name, about: about.join("\n") }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Living>()
        .init_resource::<Named>()
        .add_systems(Update, name.after(crate::label_clicks).before(crate::inspect_panel).run_if(not(resource_exists::<crate::showcase::stage::Showcase>)));
}

/// What a click names in a game: on open country (`Pick::Place`), the plant under the pointer or
/// the flower whose drift it falls in (`Year::clicked`), with the spot picked as before; or the
/// animal followed (follow.rs, whose click picks nothing on the ground; the spot picked before is
/// put away), for as long as it is followed; nothing on anything else. A plant is put away when
/// another year goes on screen, its plants drawn anew. Its words are said again as the season
/// shown moves and the animal goes about.
#[allow(clippy::too_many_arguments)]
fn name(
    mut picked: ResMut<crate::Picked>,
    living: Res<Living>,
    mut named: ResMut<Named>,
    following: Res<crate::follow::Following>,
    roaming: Res<Roaming>,
    data: Res<crate::Data>,
    old: Res<crate::old_ground::Old>,
    (clock, sm): (Res<crate::SeasonClock>, Option<Res<crate::SeasonMats>>),
    cams: Query<(&Camera, &GlobalTransform, &Projection), With<crate::MainCam>>,
    mut last: Local<(u32, Option<Entity>)>,
) {
    let cat = Catalogue::standard();
    let g = &data.g;
    let phase = crate::season_phase(&clock, sm.and_then(|sm| sm.forced));
    let blank = |c: Clicked| (c, Words { name: String::new(), about: String::new() });
    let animal = following.on.filter(|&e| roaming.seen(e).is_some()).map(Clicked::Animal);
    if following.on != last.1 {
        last.1 = following.on;
        if animal.is_some() {
            named.what = animal.map(blank);
            picked.what = None;
        } else if matches!(named.what, Some((Clicked::Animal(_), _))) {
            named.what = None;
        }
    }
    if picked.stamp != last.0 {
        last.0 = picked.stamp;
        let clicked = match (picked.what, picked.at, &living.0) {
            (Some(crate::Pick::Place { .. }), Some((x, z)), Some(year)) => (|| {
                let (cam, cam_t, proj) = cams.single().ok()?;
                let fov = match proj {
                    Projection::Perspective(p) => p.fov,
                    _ => 30f32.to_radians(),
                };
                let px = crate::tree_fade::pixel_per_cell(fov, cam.logical_viewport_size().map_or(1000.0, |s| s.y));
                year.clicked(g, cat, cam_t.translation(), x, z, px, phase, old.0)
            })(),
            _ => None,
        };
        named.what = clicked.map(blank);
    }
    // a plant or a flower named goes with the spot picked, and a plant with its year's plants
    if matches!(named.what, Some((Clicked::Plant(..) | Clicked::Flower(_), _))) && (!matches!(picked.what, Some(crate::Pick::Place { .. })) || (living.is_changed() && matches!(named.what, Some((Clicked::Plant(..), _))))) {
        named.what = None;
    }
    // its words, at the season shown now
    let Some((clicked, said)) = &named.what else { return };
    let places = &g.conditions.places;
    let words = match *clicked {
        Clicked::Plant(k, i) => living.0.as_ref().and_then(|y| y.stands.get(k, i)).and_then(|(kept, s)| Some(plant_words(cat, places.get(kept.place)?, &kept.years, s, phase))),
        Clicked::Animal(e) => roaming.seen(e).and_then(|seen| Some(what::animal_words(cat, places.get(seen.place)?, &seen, None))),
        Clicked::Flower(bed) => places.get(bed.place as usize).map(|place| what::flower_words(cat, place, bed, phase, None)),
    };
    match words {
        Some(w) if w != *said => {
            named.what.as_mut().unwrap().1 = w;
            named.said += 1;
        }
        Some(_) => {}
        None => {
            named.what = None;
            named.said += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::showcase::wilds::{Goes, BANDS};

    /// The showcase's standard map's ground, laid as the showcase lays it, and its year's land: made
    /// the first time a test asks (some three seconds).
    fn laid() -> &'static (Ground, YearLand) {
        static MADE: std::sync::OnceLock<(Ground, YearLand)> = std::sync::OnceLock::new();
        MADE.get_or_init(|| {
            let look = crate::look::Look::standard();
            let m = crate::showcase::parse(crate::showcase::STANDARD_MAP).unwrap();
            let fair = crate::showcase::fair::plan(&m, &look.palette);
            let r = crate::showcase::replay(&m, &fair);
            let mut g = world::build_ground(&r);
            crate::showcase::lay_ground(&fair, &mut g, &r, &look);
            let land = world::year_land(&r, &g, 0);
            (g, land)
        })
    }

    /// The year's land again, what a click reads of it (its town ground not).
    fn copy(land: &YearLand) -> YearLand {
        YearLand { class: land.class.clone(), town: Default::default(), field: land.field.clone(), tw: land.tw, depth: Vec::new(), under: land.under.clone() }
    }

    /// A tree standing at a spot, as tall as `high` and as wide as `wide` all the way up.
    fn tree(at: Vec3, high: f32, wide: f32, which: usize) -> Stood {
        Stood { at, high, round: [wide; BANDS], which: which as u16, under: None, cold: 0.0, year: Goes::Own(0) }
    }

    /// Where a game's land is as the showcase's (a land not farmed, whose cells' sides are the
    /// land's, its year's woods' floor the showcase's), a click on it finds the flowers the
    /// showcase's card finds (`what::bed_at`): at Coalbrookdale in the middle of May, at each spot
    /// of its land, the same flower or none, and some.
    #[test]
    fn a_game_s_click_finds_a_flower_where_the_showcase_s_does_on_the_same_land() {
        let ((g, land), cat) = (laid(), Catalogue::standard());
        let may = crate::living::middle_of(4);
        let year = Year::of(g, Vec::new(), g.sites.floors.clone(), copy(land));
        let k = g.conditions.places.iter().position(|p| p.name == "Coalbrookdale").unwrap();
        let mut named = 0;
        for c in (0..g.w * g.h).filter(|&c| g.conditions.place_at((c % g.w) as f32 + 0.5, (c / g.w) as f32 + 0.5) == Some(k)) {
            for t in 0..16 {
                let (x, z) = ((c % g.w) as f32 + (t % 4) as f32 / 4.0 + 0.125, (c / g.w) as f32 + (t / 4) as f32 / 4.0 + 0.125);
                let bed = year.bed_at(g, cat, x, z, may);
                assert_eq!(bed, what::bed_at(g, cat, x, z, may), "at ({x}, {z})");
                named += bed.is_some() as usize;
            }
        }
        assert!(named > 100, "{named} spots named");
    }

    /// A click on a game's ground names the tree the ray to it passes through, before the flower
    /// whose drift it falls in, and the flower where it passes by the tree; and the card's words of
    /// a tree are the showcase's but for its flowers and its place, which a game does not draw or
    /// name. A broadleaf bare the year round says so.
    #[test]
    fn a_game_s_click_names_its_tree_before_the_flower_under_it() {
        let ((g, land), cat) = (laid(), Catalogue::standard());
        let may = crate::living::middle_of(4);
        let mut flower = None;
        let k = g.conditions.places.iter().position(|p| p.name == "Coalbrookdale").unwrap();
        'find: for c in (0..g.w * g.h).filter(|&c| g.conditions.place_at((c % g.w) as f32 + 0.5, (c / g.w) as f32 + 0.5) == Some(k)) {
            for t in 0..16 {
                let (x, z) = ((c % g.w) as f32 + (t % 4) as f32 / 4.0 + 0.125, (c / g.w) as f32 + (t / 4) as f32 / 4.0 + 0.125);
                if let Some(bed) = what::bed_at(g, cat, x, z, may) {
                    flower = Some((x, z, bed));
                    break 'find;
                }
            }
        }
        let (x, z, bed) = flower.expect("a flower at Coalbrookdale in May");
        // (a blossoming broadleaf of the catalogue's that Coalbrookdale's card says flowers)
        let place = &g.conditions.places[k];
        let oak = (0..cat.plants.len())
            .find(|&i| {
                let p = &cat.plants[i];
                p.form.sheds() && p.form.blossoms() && p.blooms.is_some() && what::plant_words(cat, place, &[place.leafing().unwrap()], &tree(Vec3::ZERO, 0.1, 0.02, i), may, None).about.contains("\nIn f")
            })
            .expect("a tree in flower or fruit at Coalbrookdale");
        let foot = Vec3::new(x, world::height_at(g, x, z).max(0.0), z);
        let year = Year::of(g, vec![(k as u32, tree(foot, 0.12, 0.03, oak))], g.sites.floors.clone(), copy(land));
        let px = 0.001;
        // from above, the ray down onto the spot passes through the tree
        assert_eq!(year.clicked(g, cat, foot + Vec3::new(0.0, 2.0, 0.3), x, z, px, may, false), Some(Clicked::Plant(0, 0)));
        // with the tree beside it, through no tree, the flower; and none while the old ground is shown
        let aside = Year::of(g, vec![(k as u32, tree(foot + Vec3::new(0.5, 0.0, 0.5), 0.12, 0.03, oak))], g.sites.floors.clone(), copy(land));
        assert_eq!(aside.clicked(g, cat, foot + Vec3::new(0.0, 2.0, 0.3), x, z, px, may, false), Some(Clicked::Flower(bed)));
        assert_eq!(aside.clicked(g, cat, foot + Vec3::new(0.0, 2.0, 0.3), x, z, px, may, true), None);
        // its words: the showcase's, without its flowers' or its fruit's weeks or its place
        let (kept, s) = year.stands.get(0, 0).unwrap();
        let game = plant_words(cat, place, &kept.years, s, may);
        let showcase = what::plant_words(cat, place, &kept.years, s, may, Some(&place.name));
        assert_eq!(game.name, showcase.name);
        let without: Vec<&str> = showcase.about.lines().filter(|l| !l.starts_with("In f") && !l.starts_with("At ")).collect();
        assert_eq!(game.about, without.join("\n"));
        assert!(game.about.starts_with("Sheds its leaves") && !game.about.contains("In f") && !game.about.contains("Coalbrookdale"), "{}", game.about);
        let bare = Stood { year: Goes::Bare, ..*s };
        assert_eq!(plant_words(cat, place, &kept.years, &bare, may).about, "Bare the year round");
    }
}
