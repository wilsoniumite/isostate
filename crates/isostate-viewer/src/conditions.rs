//! The ground worked out from the land's conditions (Lexi, 7 December 2026: "Surely it should be
//! conditions -> ground rather than conditions -> biome -> ground? Otherwise you'd need to keep
//! upping how the shader handles more and more biomes").
//!
//! Where the map has them, each cell has the conditions of a place: its months, its rock, its
//! part of the world (`Field`). From those alone the catalogue of living things says how each
//! kind of ground there is covered (living.rs `Catalogue::covering`: so much woods' floor, so much
//! grass, bare rock, mire, earth, ice), and the look file says each cover's colour as it grows and
//! as it rests (`[ground_cover]`). Mixed here, they are laid for the ground's shader in a texture of
//! numbers (`image`): the months, how far each has the water to grow in, each kind of ground's
//! colours, and where the waters rise over the land in a season how high they stand in each month,
//! once for each place, and each cell the place it is of. The shader reads them as numbers and
//! nothing else (terrain.wesl
//! `conditions_ground`): it has no biome, no place and no palette of its own, and the field holds
//! as many places as the map has cells, so a new place, or a climate that changes across the
//! land, is new numbers and not new code.
//!
//! The showcase lays its land of biomes (showcase/biomes.rs, each district its place's) and its
//! real places' lands (showcase/wilds.rs) in the field; a game's island has none yet, and is
//! painted by its own classes of ground as it was.

use bevy::asset::RenderAssetUsages;
use bevy::image::{Image, ImageSampler};
use bevy::math::{Vec2, Vec4};
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use crate::living::{Blooms, Catalogue, Cover, Grows, Place, Site, FLOWERS};
use crate::look::GroundCover;

/// The layers of a place's numbers in the field's texture, each of four numbers (terrain.wesl
/// `GroundField` says what each is).
pub const LAYERS: usize = FLOWER + 3 * FLOWERS;

/// The first of the layers of each kind of ground's colour as it grows (with how much of it
/// greens as the broadleaves leaf), in `Site`'s order, and the first of its colour at rest.
pub const GREEN: usize = 10;
pub const REST: usize = GREEN + Site::ALL.len();
/// The first of the three layers of how high the place's waters stand in each month, as drawn
/// (`newland::units`), where they rise over its land in a season, four to a layer, January first
/// (`Place::rises`; all nought where they do not). How high they stand at their highest is the
/// first layer's second number.
pub const RISES: usize = REST + Site::ALL.len();
/// The first of the layers of the place's flowers (`Catalogue::flowers_of`), three to each, as
/// many as `living::FLOWERS`, nought for each it has not: its colour, and the temperature it
/// comes into flower at; the temperature it is over by (the higher first where it flowers as the
/// months cool: `Place::bloom`; the same, nought, where it flowers as the rains come: `weeks`),
/// and how far it carpets the rock, the dry ground and the fresh;
/// and how far it carpets the moist, the wet and the shore (`Site`'s order, `Covering::flowers`),
/// and whether it grows on the woods' floor alone (1), on the open ground alone (-1) or all over
/// (0: `living::Grows`), which the shader draws under the trees or in the gaps between them
/// (`sites::SiteGrid::floors`). How many it has is the first layer's third number.
pub const FLOWER: usize = RISES + 3;

/// A flower of the ground's weeks as the shader reads them (`FLOWER`'s first layer's last number and
/// its second's first): the two temperatures it is in flower between, or, where it comes out as
/// the rains come (`Place::rains_come`), nought twice, which no flower that goes by the warmth
/// says (`Catalogue::read` refuses one temperature twice), for the shader to read the place's
/// water to grow in (terrain.wesl `rains_come`).
pub fn weeks(blooms: Blooms) -> [f32; 2] {
    match blooms {
        Blooms::Warmth(w) => w,
        Blooms::RainsCome => [0.0, 0.0],
        Blooms::Rains => unreachable!("a flower of the ground is not out all through the rains (Catalogue::read refuses it)"),
    }
}

/// The conditions over the map's cells, where the ground is worked out from them: for each cell,
/// the place whose conditions it has (by its place in `places`) and how far its ground is its own
/// over the island's ground of its class (`toned`, 0 to 1: the showcase's real places keep a
/// little of the woods' floor's glades and rides, its land of biomes none). Empty in a game.
#[derive(Clone, Debug, Default)]
pub struct Field {
    /// the map's cells across and down
    pub w: usize,
    pub h: usize,
    pub places: Vec<Place>,
    pub cells: Vec<Option<(usize, f32)>>,
}

impl Field {
    /// A field over a map of `w` by `h` cells with no conditions on it yet.
    pub fn new(w: usize, h: usize) -> Field {
        Field { w, h, places: Vec::new(), cells: vec![None; w * h] }
    }

    /// Whether no cell has conditions.
    pub fn is_empty(&self) -> bool {
        self.cells.iter().all(Option::is_none)
    }

    /// Give a cell a place's conditions, its ground its own so far. A place laid before is kept
    /// once, however many cells have it.
    pub fn lay(&mut self, x: usize, z: usize, place: &Place, toned: f32) {
        if x >= self.w || z >= self.h {
            return;
        }
        let k = match self.places.iter().position(|p| p == place) {
            Some(k) => k,
            None => {
                self.places.push(place.clone());
                self.places.len() - 1
            }
        };
        self.cells[z * self.w + x] = Some((k, toned.clamp(0.0, 1.0)));
    }

    /// Give every cell a box of the map reaches into (in cells, from `lo` to `hi`) a place's
    /// conditions.
    pub fn lay_box(&mut self, lo: Vec2, hi: Vec2, place: &Place, toned: f32) {
        let (x0, z0) = (lo.x.floor().max(0.0) as usize, lo.y.floor().max(0.0) as usize);
        let (x1, z1) = ((hi.x.ceil().max(0.0) as usize).min(self.w), (hi.y.ceil().max(0.0) as usize).min(self.h));
        for z in z0..z1 {
            for x in x0..x1 {
                self.lay(x, z, place, toned);
            }
        }
    }

    /// The conditions at a spot of the map (in cells), and how far the ground there is its own.
    #[allow(dead_code)]
    pub fn at(&self, x: f32, z: f32) -> Option<(&Place, f32)> {
        let (k, toned) = self.cell(x, z)?;
        Some((&self.places[k], toned))
    }

    /// The place at a spot of the map (in cells), by its place in `places`.
    pub fn place_at(&self, x: f32, z: f32) -> Option<usize> {
        self.cell(x, z).map(|(k, _)| k)
    }

    /// The cell a spot of the map (in cells) falls in: its place, by its place in `places`, and how
    /// far its ground is the place's own; none off the map or where no place is.
    fn cell(&self, x: f32, z: f32) -> Option<(usize, f32)> {
        if x < 0.0 || z < 0.0 || x >= self.w as f32 || z >= self.h as f32 {
            return None;
        }
        self.cells.get(z as usize * self.w + x as usize).copied().flatten()
    }
}

/// A place's layers, as every cell of its conditions has them (but the first number, how far the
/// ground is its own, which is the cell's): the months, their water, each kind of ground's colours
/// mixed from the covers' (sRGB, as the look's colours go to the shaders) by the shares its
/// conditions give each, how high its waters stand where they rise over its land in a season, and
/// its flowers'.
pub fn layers(place: &Place, cat: &Catalogue, cover: &GroundCover) -> [[f32; 4]; LAYERS] {
    let mut l = [[0.0f32; 4]; LAYERS];
    // where its waters rise over its land in a season (`Place::rises`), how high they stand in each
    // month and at their highest, over the island's sea (which stands for their low water), as the
    // ground is drawn (`newland::units`) and its rules read it (`newland::ruled`): the shader
    // paints the ground lower than they stand in the month as under them
    if let Some(r) = place.rises {
        for m in 0..12 {
            l[RISES + m / 4][m % 4] = crate::newland::ruled(crate::newland::units(r[m]));
        }
        l[0][1] = crate::newland::ruled(crate::newland::units(place.high_water()));
    }
    // whether the tides come (`Place::tides`): the shader paints the band they cover and leave,
    // and the channels' shallow beds, as the shore's own ground (a delta's mud) and not as sand;
    // or how far it is a desert, whose rivers water their floodplains the year round
    // (`living::DESERT`), under nought: the shader grows its watered ground (living.rs `watered`),
    // as far as it is watered, as far as the month is warm enough,
    // whatever the rain, so that it never rests for drought and rests for the cold as the rest of
    // the land does (the Tarim's floodplain dull through its frozen winter, as green as Cairo's
    // fields through its summer)
    l[0][3] = if place.tides {
        1.0
    } else {
        -place.climate().desert
    };
    let water = place.water_year();
    for m in 0..12 {
        l[1 + m / 4][m % 4] = place.temperature[m];
        l[4 + m / 4][m % 4] = place.rain[m];
        l[7 + m / 4][m % 4] = water[m];
    }
    let colours = Cover::ALL.map(|c| cover.of(c, &place.rock).map(|c| c.srgb()));
    let covering = cat.covering(place);
    for (s, c) in covering.iter().enumerate() {
        let (mut green, mut rest) = ([0.0f32; 3], [0.0f32; 3]);
        for (i, [g, r]) in colours.iter().enumerate() {
            for j in 0..3 {
                green[j] += c.green[i] * g[j];
                rest[j] += c.rest[i] * r[j];
            }
        }
        l[GREEN + s] = [green[0], green[1], green[2], c.woods];
        l[REST + s] = [rest[0], rest[1], rest[2], 0.0];
    }
    // its flowers, each where the look has its colour: its colour and its weeks, and how far it
    // carpets each kind of ground; and how many it has, in the first layer, so that the shader
    // reads no more of them than that
    for (i, (f, _)) in cat.flowers_of(place).into_iter().enumerate() {
        let Some(colour) = cover.flowers.get(&f.name) else { continue };
        let [r, g, b] = colour.srgb();
        let on: [f32; 6] = std::array::from_fn(|s| covering[s].flowers[i]);
        let at = FLOWER + 3 * i;
        let [opens, ends] = weeks(f.blooms);
        l[at] = [r, g, b, opens];
        l[at + 1] = [ends, on[0], on[1], on[2]];
        let grows = match f.grows_in {
            Grows::InWoods => 1.0,
            Grows::InOpen => -1.0,
            Grows::Anywhere => 0.0,
        };
        l[at + 2] = [on[3], on[4], on[5], grows];
        l[0][2] = (i + 1) as f32;
    }
    l
}

/// The colour of a kind of ground at a place as it grows and as it rests (sRGB): what `layers`
/// gives the shader for it.
#[allow(dead_code)]
pub fn colours(place: &Place, cat: &Catalogue, cover: &GroundCover, site: Site) -> [[f32; 3]; 2] {
    let l = layers(place, cat, cover);
    let (g, r) = (l[GREEN + site.index()], l[REST + site.index()]);
    [[g[0], g[1], g[2]], [r[0], r[1], r[2]]]
}

/// The field as the ground's shader reads it (terrain.wesl `GroundField`), as half floats read
/// texel by texel: a texel to each of the map's cells, its first number which row of places' numbers
/// it has, counted from one (nought where the cell has no conditions), and under the map's cells a
/// row to each place laid with each share of its own (`Field::lay`'s `toned`, the first layer's
/// first number), its `LAYERS` layers side by side. Each place's numbers are kept once and not with
/// each of its cells: laid with every cell, as until the Amazon's waters asked for three layers
/// more (Lexi, 8 December 2026), the showcase's field took some 1.6 MB and would have taken 2.0 MB,
/// where it takes 0.07 MB. One texel of none where the map has no conditions.
pub fn image(field: &Field, cat: &Catalogue, cover: &GroundCover) -> Image {
    let half = |texels: &[[f32; 4]]| crate::sites::half_bytes(texels.iter().flatten().copied());
    let (tw, th, data) = if field.is_empty() {
        (1, 1, half(&[[0.0; 4]]))
    } else {
        // (`ISOSTATE_FRAMES_TRY=noflowers` leaves the flowers out, the shader reading none, to price
        // them: frames.rs)
        let no_flowers = crate::frames::trying("noflowers");
        let per: Vec<[[f32; 4]; LAYERS]> = field
            .places
            .iter()
            .map(|p| {
                let mut l = layers(p, cat, cover);
                if no_flowers {
                    l[0][2] = 0.0;
                }
                l
            })
            .collect();
        let (w, h) = (field.w, field.h);
        // a row to each place laid with each share of its own, and each cell's row
        let mut rows: Vec<(usize, f32)> = Vec::new();
        let mut row_of = vec![0.0f32; w * h];
        for (c, cell) in field.cells.iter().enumerate() {
            let Some((k, toned)) = *cell else { continue };
            let r = match rows.iter().position(|&(j, t)| j == k && t == toned) {
                Some(r) => r,
                None => {
                    rows.push((k, toned));
                    rows.len() - 1
                }
            };
            row_of[c] = (r + 1) as f32;
        }
        let (tw, th) = (w.max(LAYERS), h + rows.len());
        let mut texels = vec![[0.0f32; 4]; tw * th];
        for z in 0..h {
            for x in 0..w {
                texels[z * tw + x][0] = row_of[z * w + x];
            }
        }
        for (r, &(k, toned)) in rows.iter().enumerate() {
            for (n, layer) in per[k].iter().enumerate() {
                let mut v = *layer;
                if n == 0 {
                    v[0] = toned;
                }
                texels[(h + r) * tw + n] = v;
            }
        }
        (tw, th, half(&texels))
    };
    let size = Extent3d { width: tw as u32, height: th as u32, depth_or_array_layers: 1 };
    let mut img = Image::new(size, TextureDimension::D2, data, TextureFormat::Rgba16Float, RenderAssetUsages::RENDER_WORLD);
    img.sampler = ImageSampler::nearest();
    img
}

/// The field's size as the ground's shader reads it (terrain.rs `GroundField`): the map's cells
/// across and down, or nought where it has no conditions.
pub fn size(field: &Field) -> Vec4 {
    if field.is_empty() {
        Vec4::ZERO
    } else {
        Vec4::new(field.w as f32, field.h as f32, 0.0, 0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::look::Look;

    fn hex(c: [f32; 3]) -> String {
        format!("#{:02x}{:02x}{:02x}", (c[0] * 255.0).round() as u8, (c[1] * 255.0).round() as u8, (c[2] * 255.0).round() as u8)
    }

    /// The look has a colour for every rock and flower of the catalogue, and a place laid on many
    /// cells is kept once.
    #[test]
    fn the_look_colours_every_rock_and_flower_and_a_place_is_kept_once() {
        let (cat, look) = (Catalogue::standard(), Look::standard());
        for r in &cat.rocks {
            assert!(look.ground_cover.rocks.contains_key(&r.name), "the look has no colour for the rock {}", r.name);
        }
        for f in &cat.flowers {
            assert!(look.ground_cover.flowers.contains_key(&f.name), "the look has no colour for the flower {}", f.name);
        }
        let mut field = Field::new(10, 8);
        assert!(field.is_empty() && size(&field) == Vec4::ZERO);
        let coal = cat.place("Coalbrookdale").unwrap();
        field.lay_box(Vec2::new(1.5, 2.0), Vec2::new(4.2, 3.0), coal, 0.85);
        field.lay(9, 7, coal, 2.0);
        assert_eq!(field.places.len(), 1);
        // (the box reaches into cells 1 to 4 across, of row 2)
        assert_eq!(field.cells.iter().filter(|c| c.is_some()).count(), 4 + 1);
        assert_eq!(field.at(1.2, 2.5).map(|(p, t)| (p.name.as_str(), t)), Some(("Coalbrookdale", 0.85)));
        assert_eq!(field.at(9.5, 7.5).unwrap().1, 1.0);
        assert!(field.at(0.5, 0.5).is_none() && field.at(-1.0, 3.0).is_none());
        assert_eq!(size(&field), Vec4::new(10.0, 8.0, 0.0, 0.0));
        // the texture: a texel to each cell, its row counted from one (nought where it has none),
        // and under them a row to each place laid with each share of its own (here two), its layers
        // side by side, its share of its own first
        let img = image(&field, cat, &look.ground_cover);
        assert_eq!((img.width(), img.height()), (LAYERS as u32, 8 + 2));
        // (each number as the half float's bits it is kept as)
        let data = img.data.as_ref().unwrap();
        let first = |x: u32, y: u32| {
            let at = ((y * img.width() + x) * 8) as usize;
            u16::from_le_bytes([data[at], data[at + 1]])
        };
        let h = crate::sites::half_bits;
        assert_eq!((first(2, 2), first(9, 7), first(0, 0)), (h(1.0), h(2.0), h(0.0)));
        assert_eq!((first(0, 8), first(0, 9)), (h(0.85), h(1.0)));
        // the months, as the catalogue has them
        assert_eq!(first(1, 8), h(coal.temperature[0]));
    }

    /// A place's flowers of the seasons are laid three layers to each (`FLOWER`), as many as it
    /// has: each one's colour and weeks, how far it carpets each kind of ground, as the catalogue
    /// covers it (`Covering::flowers`), and whether it grows on the woods' floor alone, on the open
    /// ground alone or all over; nought for each it has not.
    #[test]
    fn a_place_s_flowers_are_laid_each_in_its_layers() {
        let cat = Catalogue::read(&format!("{}{}", crate::living::STANDARD, crate::living::SEASONS)).unwrap();
        let mut cover = Look::standard().ground_cover.clone();
        for (name, hex) in [("trial woods", "#ffffff"), ("trial late", "#ff0000")] {
            cover.flowers.insert(name.to_string(), crate::look::Colour::from_hex(hex).unwrap());
        }
        let coal = cat.place("Coalbrookdale").unwrap();
        let (l, covering, flowers) = (layers(coal, &cat, &cover), cat.covering(coal), cat.flowers_of(coal));
        assert_eq!(flowers.len(), FLOWERS);
        for (i, (f, _)) in flowers.iter().enumerate() {
            let at = FLOWER + 3 * i;
            assert_eq!(hex([l[at][0], l[at][1], l[at][2]]), hex(cover.flowers[&f.name].srgb()), "{}'s colour", f.name);
            assert_eq!([l[at][3], l[at + 1][0]], weeks(f.blooms), "{}'s weeks", f.name);
            let on = [l[at + 1][1], l[at + 1][2], l[at + 1][3], l[at + 2][0], l[at + 2][1], l[at + 2][2]];
            assert_eq!(on, std::array::from_fn(|s| covering[s].flowers[i]), "where {} carpets", f.name);
        }
        // the trial woods' flower on as much of the fresh ground as its trees stand on, the late one
        // on as much as is open; and the bluebells all over, the trial woods' on the woods' floor
        // and the late one on the open ground, for the shader to draw under the trees or between
        // them
        let fresh = |i: usize| l[FLOWER + 3 * i + 1][3];
        assert!(fresh(1) > fresh(2) && fresh(2) > 0.0, "{} {}", fresh(1), fresh(2));
        assert_eq!([0, 1, 2].map(|i| l[FLOWER + 3 * i + 2][3]), [0.0, 1.0, -1.0]);
        // Ouro Preto has none: its layers nought
        let op = layers(cat.place("Ouro Preto").unwrap(), &cat, &cover);
        assert!(op[FLOWER..FLOWER + 3 * FLOWERS].iter().all(|v| *v == [0.0; 4]));
    }

    /// The colours each kind of ground comes to at the three places, which the round before this
    /// one painted from palettes of their own by hand: close to those, from their conditions alone.
    #[test]
    fn the_three_places_come_near_the_colours_once_painted_by_hand() {
        let (cat, look) = (Catalogue::standard(), Look::standard());
        let colour = |name: &str, site: Site| colours(cat.place(name).unwrap(), cat, &look.ground_cover, site);
        // (each place's, to look at: green and at rest, by kind of ground)
        for place in &cat.places {
            let line: Vec<String> = Site::ALL.iter().map(|&s| colours(place, cat, &look.ground_cover, s)).zip(Site::ALL).map(|([g, r], s)| format!("{} {} {}", s.name(), hex(g), hex(r))).collect();
            eprintln!("{}: {}", place.name, line.join(", "));
        }
        let near = |c: [f32; 3], h: &str, by: f32| {
            let v = u32::from_str_radix(&h[1..], 16).unwrap();
            let want = [(v >> 16) as f32 / 255.0, ((v >> 8) & 255) as f32 / 255.0, (v & 255) as f32 / 255.0];
            let d = (0..3).map(|i| (c[i] - want[i]).abs()).fold(0.0, f32::max);
            assert!(d < by, "{} is {d:.3} off {h}", hex(c));
        };
        // the High Coast: the moss under the spruce, the mire, the granite
        let [g, r] = colour("Örnsköldsvik", Site::Fresh);
        near(g, "#4e6a38", 0.06);
        near(r, "#6a5b40", 0.06);
        near(colour("Örnsköldsvik", Site::Wet)[1], "#a06f45", 0.08);
        near(colour("Örnsköldsvik", Site::Rock)[0], "#7e7b73", 0.08);
        // the Severn: its woods' floor
        let [g, r] = colour("Coalbrookdale", Site::Fresh);
        near(g, "#5e7a3a", 0.06);
        near(r, "#7a5f3e", 0.06);
        // Ouro Preto: the campo straw at rest, the quartzite
        near(colour("Ouro Preto", Site::Dry)[1], "#c2a865", 0.12);
        near(colour("Ouro Preto", Site::Rock)[0], "#867c6c", 0.1);
    }

    /// Cairo's ground a step from the desert to the river's fields (living.rs `watered`): its
    /// floodplain's moist ground, wet ground and shores green as they grow, which the shader grows
    /// whatever the rain as far as the month is warm enough (the place's first layer's fourth
    /// number under nought), and every one of Cairo's months is; its fresh and dry ground the
    /// desert's pale bare earth; and only the deserts have their watered ground wholly. And the Tarim's floodplain,
    /// watered as Cairo's is, rests for the cold all the same: its frozen winter's months too cold
    /// to grow in, its grass dull at rest.
    #[test]
    fn cairo_s_watered_ground_is_green_the_year_round_and_its_desert_pale() {
        let (cat, look) = (Catalogue::standard(), Look::standard());
        let cairo = cat.place("Cairo").unwrap();
        let colour = |p: &Place, site: Site| colours(p, cat, &look.ground_cover, site);
        // green: more green than red and blue, by a good deal
        let greenish = |c: [f32; 3]| c[1] > c[0] + 0.05 && c[1] > c[2] + 0.05;
        for site in [Site::Moist, Site::Wet, Site::Shore] {
            let [g, r] = colour(cairo, site);
            assert!(greenish(g), "{site:?}: {} at rest {}", hex(g), hex(r));
        }
        // (the shader's `g_watered`, from -2 to 8 °C, its edge ragged by a degree and a half)
        assert!(layers(cairo, cat, &look.ground_cover)[0][3] < 0.0 && cairo.temperature.iter().all(|&t| t >= 10.0));
        let tarim = cat.place("Tarim").unwrap();
        assert!(layers(tarim, cat, &look.ground_cover)[0][3] < 0.0 && tarim.temperature.iter().filter(|&&t| t < -2.0).count() >= 2);
        let [g, r] = colour(tarim, Site::Moist);
        assert!(greenish(g) && !greenish(r), "the Tarim's moist ground: {} at rest {}", hex(g), hex(r));
        // the desert: pale, its red over its green and its green over its blue, as sand is
        let sandy = |c: [f32; 3]| c[0] > 0.6 && c[0] >= c[1] && c[1] >= c[2];
        for site in [Site::Fresh, Site::Dry] {
            let [g, r] = colour(cairo, site);
            assert!(sandy(g) && sandy(r), "{site:?}: {} at rest {}", hex(g), hex(r));
        }
        // the deserts' watered wholly, the land of biomes' cold desert's (Kashgar's months) with
        // them; by degrees the places near the line, a fifth of the steppe's (Astrakhan's, on the
        // Volga's delta) and a touch of the tundra's, and no other
        let watered: Vec<(&str, f32)> = cat.places.iter().map(|p| (p.name.as_str(), -layers(p, cat, &look.ground_cover)[0][3])).filter(|&(_, w)| w > 0.0).collect();
        let names: Vec<&str> = watered.iter().map(|w| w.0).collect();
        assert_eq!(names, ["Cairo", "Kashgar", "Astrakhan", "Utqiagvik", "Tarim"], "{watered:?}");
        assert!(watered.iter().all(|&(name, w)| (w == 1.0) == ["Cairo", "Kashgar", "Tarim"].contains(&name) && (w == 1.0 || w < 0.25)), "{watered:?}");
    }
}
