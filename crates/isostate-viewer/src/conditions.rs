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
//! real places' lands (showcase/wilds.rs) in the field; a game played on a planet lays each cell of
//! its land as a place of what the core made it of (`of_land`: Pink 4, Lexi, 9 December 2026: "bake
//! as much of this biome work into the core generation as possible"), and the shader paints the
//! ground of it that grows by itself, its woods, its heath and its pasture's grass, from them
//! (terrain.wesl). A recorded run, whose record keeps none of it, and the old island have none,
//! and are painted by their own classes of ground as they were.

use bevy::asset::RenderAssetUsages;
use bevy::image::{Image, ImageSampler};
use bevy::math::{Vec2, Vec4};
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use crate::living::{by_share, entry, Blooms, Catalogue, Cover, Grows, Leafing, Leaves, OwnYear, Place, Site, COVERS, FLOWERS};
use crate::look::GroundCover;

/// The layers of a place's numbers in the field's texture, each of four numbers (terrain.wesl
/// `GroundField` says what each is). Its months' temperatures are brought down to the sea, at the
/// air's lapse rate from the height they were kept at (`Place::station`), and the kinds of ground
/// say how much colder each spot of the land is than the sea by its own height (sites.rs
/// `SiteGrid`): the same warmth at each spot as its place's months and its height over them, but
/// with nothing to step where two places' months were kept at heights apart.
pub const LAYERS: usize = ROCK + 1;
// (the field's covers' row, each cover's two colours, fits in a row as wide as the layers)
const _: () = assert!(LAYERS >= 2 * COVERS);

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
/// months cool: `Place::bloom`; `ACROSS` more where it is out across the warmest weeks:
/// `Place::across`; the same, nought, where it flowers as the rains come: `weeks`),
/// and how far it carpets the rock, the dry ground and the fresh;
/// and how far it carpets the moist, the wet and the shore (`Site`'s order, `Covering::flowers`),
/// and whether it grows on the woods' floor alone (1), on the open ground alone (-1) or all over
/// (0: `living::Grows`), which the shader draws under the trees or in the gaps between them
/// (`sites::SiteGrid::floors`), `DEEP` more where its roots are deep (`Flower::deep`). How many
/// it has is the first layer's third number.
pub const FLOWER: usize = RISES + 3;
/// What a flower's last number has added to it where its roots keep it in flower however dry its
/// ground (`Flower::deep`), for the shader to leave its ground's water out (terrain.wesl
/// `FLOWER_DEEP`): more than the woods' floor's, the open ground's and all over's numbers are
/// apart, so that the shader tells the two apart again.
pub const DEEP: f32 = 3.0;
/// What a flower's second temperature has added to it where it is out across the warmest weeks
/// (`Blooms::Across`, `weeks`), for the shader to tell it from one out as the months warm or cool
/// (terrain.wesl `FLOWER_ACROSS`): more than twice as warm as any month is, so that the shader
/// tells the two apart by its half.
pub const ACROSS: f32 = 100.0;
/// The first of the layers of the covers each kind of ground is painted in, near, a blob to a cover
/// (terrain.wesl `blob_colour`), two to each kind in `Site`'s order: the `SLOTS` covers most of it
/// is, by their place in `Cover`'s order, and the first one's share of the three as it grows; the
/// second one's, and the first two's at rest (the third's the rest of each). The covers' colours are
/// the look's, kept once in the field (`image`), but for the bare rock's, the place's own (`ROCK`).
pub const PICKS: usize = FLOWER + 3 * FLOWERS;
/// The layer of the place's bare rock's colour (`GroundCover::rock`).
pub const ROCK: usize = PICKS + 2 * Site::ALL.len();
/// How many covers of each kind of ground its blobs are painted in: the three most of it is,
/// which at the real places are 85 parts in a hundred of it and more (Lexi, 12 December 2026:
/// "it looked more toy-like instead of being faux-realistic"; the next day, "Both shapes and colours
/// are off"): each blob one of them, and not their mix.
pub const SLOTS: usize = 3;

/// How far land that grows by itself has the ground its conditions give it, over the ground of its
/// class: nearly all, keeping a little of the woods' floor's glades and rides (the showcase's real
/// places, a game's land).
pub const TONED: f32 = 0.85;

/// What a cell's row of places' numbers is split by in the field's texture (`image`): the most a
/// half float holds every whole number to (terrain.wesl `field_row`).
pub const ROW_SPLIT: usize = 2048;

/// A flower of the ground's weeks as the shader reads them (`FLOWER`'s first layer's last number and
/// its second's first): the two temperatures it is in flower between (`ACROSS` added to the
/// second where it is out across the warmest weeks, from the first to the second), or, where it
/// comes out as the rains come (`Place::rains_come`), nought twice, which no flower that goes by
/// the warmth says (`Catalogue::read` refuses one temperature twice as the months warm or cool),
/// for the shader to read the place's water to grow in (terrain.wesl `rains_come`).
pub fn weeks(blooms: Blooms) -> [f32; 2] {
    match blooms {
        Blooms::Warmth(w) => w,
        Blooms::Across([warm, cool]) => [warm, cool + ACROSS],
        Blooms::RainsCome => [0.0, 0.0],
        Blooms::Rains => unreachable!("a flower of the ground is not out all through the rains (Catalogue::read refuses it)"),
    }
}

/// The conditions over the map's cells, where the ground is worked out from them: for each cell,
/// the place whose conditions it has (by its place in `places`) and how far its ground is its own
/// over the island's ground of its class (`toned`, 0 to 1: `TONED`, the showcase's land of biomes
/// none); how far, in cells, each cell's conditions reach ragged into its neighbours' (none
/// where the land's places are laid in districts of their own, as the showcase's are; a game's
/// land is a place to each cell, and its cells' straight sides are not the land's); and whether
/// the land is farmed, its plough's fields and what is dug and built its people's and kept in the
/// colours of their own classes, its woods, heath and pasture alone painted from its conditions (a
/// game's land), or wild through and through, every class of the island's ground on it painted
/// from them (the showcase's lands, whose fields are the island's map's and no one's).
#[derive(Clone, Debug, Default)]
pub struct Field {
    /// the map's cells across and down
    pub w: usize,
    pub h: usize,
    pub places: Vec<Place>,
    pub cells: Vec<Option<(usize, f32)>>,
    pub ragged: f32,
    pub farmed: bool,
    /// a game's land's few years of the broadleaves, and each place's (`LeafYears`); none on the
    /// showcase's lands, whose real places' trees go by their own years (showcase/stage.rs)
    pub leaf: LeafYears,
    /// a game's land's rivers' stages in each month, January first, by their lines
    /// (`isostate_core::waters::Waters::stage`): how far each stands over or under its level, as
    /// a share of its depth at its mean flow (`rivers::River::depth`); none elsewhere
    pub stages: Vec<[f32; 12]>,
    /// each cell's river whose floods reach it (`newland::one_ground::Water::cell_rivers`), by
    /// its line and one, nought where none does; none where the land keeps no stages
    pub floods: Vec<u32>,
    /// how many times longer than `STEP_C` and the rest a game's land's steps are, one where its
    /// places fit the field's texture at those (`of_land`)
    pub coarse: f32,
    /// in how many steps a game's land's cells' shares of the lineages are told apart (lineages.rs
    /// `told`): by thirds, 3, where its places fit the field's texture so
    pub lineage_steps: u8,
}

/// A broadleaf's year on a game's land, by its place (`Field::leaf`): one of the land's few years
/// of the leaves (`LeafYears::years`, as many as the year's meshes have groups of broadleaves:
/// `isostate_gen::LEAF_GROUPS`), or in leaf the year round, as where neither the cold nor a dry
/// season ever takes them (`Place::ever_in_leaf`), or never, where the summer is too short and
/// cool for them to come out at all.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LeafYear {
    Group(usize),
    Always,
    Never,
}

/// The years a game's broadleaves go by (Pink 4: a game's trees drawn from its places). Each place
/// of the land has its own (`Place::leafing`), and a few hundred places have nearly as many years;
/// the trees go to the card in a mesh for each group of them (`isostate_gen::LEAF_GROUPS`) shown or
/// hidden whole, so the land's years are brought to as many as that: those that stand for the
/// rest best (`medoids`), each place's being the one nearest its own (`apart`). A wood high on a
/// hill comes into leaf after the one in the valley under it, and a land that runs from a
/// temperate north to a tropical south has its oaks bare in its winter and its teak in its dry
/// season, each by its own months; a land of one climate has its years nearly alike, and its
/// woods turn over a few weeks, group after group, as the island's do (`isostate_gen::in_leaf`).
/// And each tree goes by its own (Pink 3, as the showcase's do: `Place::leaves_by`): where its
/// place's year has two lows about as low, the one or the other, so that the land between a place
/// whose leaves fall at the one and a place whose leaves fall at the other goes over a few trees
/// at a time; and where its roots reach deeper than the place's store (`Plant::roots`, Tadoba's
/// teak), the year of that store.
#[derive(Clone, Debug, Default)]
pub struct LeafYears {
    pub years: Vec<Leafing>,
    /// each place's, in `Field::places`' order: the year most of its broadleaves go by
    pub of: Vec<LeafYear>,
    /// each place's broadleaves (in the same order) by how much water the ground holds where their
    /// roots reach: for its own store (`Leafing::STORE`) and each deeper one of a tree that lives
    /// there, and each that comes into leaf ahead of its store's filling (`OwnYear`), the years
    /// they go by, each with the share of them that does (`tree`)
    pub trees: Vec<Vec<(OwnYear, Vec<(LeafYear, f32)>)>>,
}

/// How many times through the year two places' years of the leaves are compared (`apart`).
const YEAR_LOOKS: usize = 48;

/// A year of the leaves as the island's phases it shows at `YEAR_LOOKS` times through the year
/// (`Leafing::island_phase`): what the eye tells two apart by.
fn year_looks(year: &Leafing) -> [f32; YEAR_LOOKS] {
    std::array::from_fn(|i| year.island_phase((i as f32 + 0.5) / YEAR_LOOKS as f32))
}

/// How far apart two years of the leaves look, 0 to a half: how far round the island's year of the
/// leaves the one is from the other, on the mean of the times they are compared at.
fn apart(a: &[f32; YEAR_LOOKS], b: &[f32; YEAR_LOOKS]) -> f32 {
    a.iter()
        .zip(b)
        .map(|(x, y)| {
            let d = (x - y).rem_euclid(1.0);
            d.min(1.0 - d)
        })
        .sum::<f32>()
        / YEAR_LOOKS as f32
}

/// Of these years (each with how many cells go by it), the `k` that stand for all of them best: the
/// commonest first, then each time the one furthest from those already chosen, by how many cells
/// go by it; then each chosen one moved to the middle of those nearest it (the one of its group's
/// commonest the rest are least far from, by their cells) until none moves. The same years give the
/// same choice.
fn medoids(looks: &[([f32; YEAR_LOOKS], f32)], k: usize) -> Vec<usize> {
    if looks.len() <= k {
        return (0..looks.len()).collect();
    }
    let near = |chosen: &[usize], i: usize| chosen.iter().enumerate().map(|(c, &j)| (apart(&looks[i].0, &looks[j].0), c)).fold((f32::MAX, 0), |a, b| if b.0 < a.0 { b } else { a });
    let heaviest = (0..looks.len()).fold(0, |a, i| if looks[i].1 > looks[a].1 { i } else { a });
    let mut chosen = vec![heaviest];
    while chosen.len() < k {
        let (far, next) = (0..looks.len()).map(|i| (near(&chosen, i).0 * looks[i].1, i)).fold((0.0, 0), |a, b| if b.0 > a.0 { b } else { a });
        if far <= 0.0 {
            break;
        }
        chosen.push(next);
    }
    for _ in 0..8 {
        let group: Vec<usize> = (0..looks.len()).map(|i| near(&chosen, i).1).collect();
        let mut moved = false;
        for c in 0..chosen.len() {
            let members: Vec<usize> = (0..looks.len()).filter(|&i| group[i] == c).collect();
            let mut most = members.clone();
            most.sort_by(|&a, &b| looks[b].1.total_cmp(&looks[a].1).then(a.cmp(&b)));
            most.truncate(32);
            let cost = |j: usize| members.iter().map(|&i| apart(&looks[i].0, &looks[j].0) * looks[i].1).sum::<f32>();
            let (mut best, mut least) = (chosen[c], cost(chosen[c]));
            for j in most {
                let n = cost(j);
                if n < least {
                    (best, least) = (j, n);
                }
            }
            moved |= best != chosen[c];
            chosen[c] = best;
        }
        if !moved {
            break;
        }
    }
    chosen
}

impl LeafYears {
    /// For the terminal: each year's months in leaf, as the island's trees of its group show them
    /// at the middle of each month (`isostate_gen::trees::in_leaf`, a month's initial where they
    /// are out and a dot where they are not), and how many places go by it; and how many places'
    /// broadleaves keep their leaves the year round and how many never put them out.
    pub fn summary(&self) -> String {
        let count = |y: LeafYear| self.of.iter().filter(|&&o| o == y).count();
        let mut parts: Vec<String> = self
            .years
            .iter()
            .enumerate()
            .map(|(k, y)| {
                let months: String = "JFMAMJJASOND".chars().enumerate().map(|(m, c)| if isostate_gen::trees::in_leaf(y.island_phase(crate::living::middle_of(m)), k) { c } else { '·' }).collect();
                format!("{months} for {} places", count(LeafYear::Group(k)))
            })
            .collect();
        parts.push(format!("{} in leaf the year round, {} never", count(LeafYear::Always), count(LeafYear::Never)));
        parts.join("; ")
    }

    /// The years of a field's places' leaves, brought to `k` (`medoids`), places of one year being
    /// told apart from those of another as finely as the eye would (`YEAR_LOOKS`, to a 192nd of the
    /// year). Each place's trees go by the years their roots give them there (`Place::leaves_by`):
    /// the place's own store's, and the deeper store's of each of the catalogue's broadleaves whose
    /// row says one (`Plant::roots`) and that grows there (`Plant::suits`: its part of the world,
    /// how far its lineage has spread there and its climate); each year counted by how many cells
    /// the place has and the share of the trees on its store that go by it, the place's own store
    /// as the whole place (its gardens', farmsteads' and the island's trees go by it, as well as its
    /// broadleaves whose roots reach no deeper) and each deeper store, on top, as the share of its
    /// broadleaves whose roots reach it (by how well the place suits each): so that the places' own
    /// years are told apart as finely as they were, and the deeper stores' as far as their trees
    /// are many.
    pub fn of(field: &Field, cat: &Catalogue, k: usize) -> LeafYears {
        let mut cells = vec![0usize; field.places.len()];
        for &(p, _) in field.cells.iter().flatten() {
            cells[p] += 1;
        }
        // (each place's stores, its own and each deeper one its trees' roots reach, its own as the
        // whole place and each deeper one as the share of its broadleaves that reach it, by how
        // well the place suits each; and the years of each, the places side by side)
        use rayon::prelude::*;
        let shedding: Vec<&crate::living::Plant> = cat.plants.iter().filter(|p| p.form.sheds()).collect();
        let stores: Vec<Vec<(OwnYear, f32, Leaves)>> = field
            .places
            .par_iter()
            .map(|place| {
                let c = place.climate();
                let mut s: Vec<(OwnYear, f32)> = vec![(OwnYear::PLACE, 0.0)];
                for p in &shedding {
                    let here = p.suits(&c);
                    if here > 0.0 {
                        *entry(&mut s, p.own(), || 0.0) += here;
                    }
                }
                let all: f32 = s.iter().map(|r| r.1).sum();
                s.into_iter().map(|(own, w)| (own, if own == OwnYear::PLACE { 1.0 } else { w / all }, place.leaves_of(own))).collect()
            })
            .collect();
        // the years alike to the eye gathered, each with how much of the land goes by it
        let key = |l: &[f32; YEAR_LOOKS]| l.map(|x| (x.rem_euclid(1.0) * 192.0).round() as u16 % 192);
        let mut alike: std::collections::HashMap<[u16; YEAR_LOOKS], usize> = std::collections::HashMap::new();
        let mut kinds: Vec<([f32; YEAR_LOOKS], f32)> = Vec::new();
        let mut years: Vec<Leafing> = Vec::new();
        for (p, s) in stores.iter().enumerate() {
            for (_, w, leaves) in s {
                let Leaves::Year(ys) = leaves else { continue };
                for &(y, share) in ys {
                    let Some(y) = y else { continue };
                    let look = year_looks(&y);
                    let i = *alike.entry(key(&look)).or_insert_with(|| {
                        kinds.push((look, 0.0));
                        years.push(y);
                        kinds.len() - 1
                    });
                    kinds[i].1 += cells[p] as f32 * share * w;
                }
            }
        }
        let chosen = medoids(&kinds, k);
        let group = |y: &Leafing| {
            let l = year_looks(y);
            LeafYear::Group((0..chosen.len()).fold(0, |a, c| if apart(&l, &kinds[chosen[c]].0) < apart(&l, &kinds[chosen[a]].0) { c } else { a }))
        };
        // (its own store's: `Place::leafing`, `ever_in_leaf`)
        let of: Vec<LeafYear> = stores
            .iter()
            .map(|s| match (s[0].2.most(), &s[0].2) {
                (Some(y), _) => group(&y),
                (None, Leaves::Evergreen) => LeafYear::Always,
                _ => LeafYear::Never,
            })
            .collect();
        let trees = stores
            .iter()
            .zip(&of)
            .map(|(s, &own)| {
                s.iter()
                    .map(|(year, _, leaves)| {
                        let ys = match leaves {
                            Leaves::Year(ys) => ys.iter().map(|&(y, share)| (y.map_or(LeafYear::Always, |y| group(&y)), share)).collect(),
                            // (the place's own, as `of` has it, for its own store)
                            _ if *year == OwnYear::PLACE => vec![(own, 1.0)],
                            Leaves::Evergreen => vec![(LeafYear::Always, 1.0)],
                            Leaves::Bare => vec![(LeafYear::Never, 1.0)],
                        };
                        (*year, ys)
                    })
                    .collect()
            })
            .collect();
        LeafYears { years: chosen.iter().map(|&c| years[c]).collect(), of, trees }
    }

    /// The year one of a place's trees goes by (`Field::places`' `place`), of a year of its own
    /// (`OwnYear`: its roots reaching a store of so many mm, a bare number for one with none
    /// ahead), by a number of its own (`coin`, 0 to 1): each of the place's years for that store
    /// for as many of its trees as its share (`Leaves::tree`); the place's own where it has none
    /// for that store.
    pub fn tree(&self, place: usize, year: impl Into<OwnYear>, coin: f32) -> LeafYear {
        let year = year.into();
        let own = self.of.get(place).copied().unwrap_or(LeafYear::Never);
        let Some((_, ys)) = self.trees.get(place).and_then(|t| t.iter().find(|s| s.0 == year)) else { return own };
        by_share(ys, coin).copied().unwrap_or(own)
    }
}

/// How far a game's land's cells' conditions reach ragged into their neighbours', in cells
/// (`Field::ragged`).
pub const RAGGED: f32 = 0.45;

/// How far off a spot (in cells) its place is read where the field's cells' sides are not the
/// land's (`Field::drawn_at`), `r` the most, by two noises of its own (terrain.wesl `ragged_off`,
/// held to it by shader_twin.rs).
pub fn ragged_off(p: Vec2, r: f32) -> Vec2 {
    let n = crate::world::vnoise;
    r * Vec2::new(
        0.67 * n(p.x * 1.9, p.y * 1.9, 211) + 0.33 * n(p.x * 6.1, p.y * 6.1, 213),
        0.67 * n(p.x * 1.9 + 9.2, p.y * 1.9 + 4.1, 217) + 0.33 * n(p.x * 6.1 + 3.3, p.y * 6.1 + 7.7, 219),
    )
}

/// The steps a game's land's cells' conditions are told apart by (`of_land`): its months'
/// temperatures brought down to the sea, °C; their rain, as a share of itself and the width of a
/// dry month (`wet`); the height they are kept at, m; and its latitude, degrees. A cell within a
/// step in each of them of the first cell of a place beside it shares that place, or else that of
/// any first cell in the same steps: their ground's colours differ by less than the eye tells, the
/// rows that grow on them by less than the soft edges of their limits (`living::EDGES`), and the
/// field keeps some thousands of places and not one to each of the map's cells. (Each cell in steps
/// of its own made a place of most cells of the bigger region of 20 December 2026, twice the land:
/// the steps' edges cut each of its 24 months' smooth fields across it, and planet 7's months were
/// taken in steps eleven times as long to fit, no longer the planet's.) Where the land's conditions
/// differ so widely that there would be more places than the field's texture has rows for
/// (`MAX_PLACES`), the lineages' shares are told apart by halves (`Field::lineage_steps`), then the
/// steps are taken longer (`Field::coarse`), by half again and to twice; then the lineages are told
/// only by whether each lives there, and the steps taken longer again, by the square root of two
/// each time, until there are not. (A lineage's third of its strength is a half by halves and none
/// by whether it lives there: the fringe of its range is lost, which a degree more or less of the
/// months is not.) Planets 1 and 2 take theirs at twice the steps; planet 7's, and its north at
/// 57° N, at the steps themselves.
pub const STEP_C: f32 = 0.5;
pub const STEP_RAIN: f32 = 0.1;

/// A month's rain as its steps tell it apart (`STEP_RAIN`): a tenth of itself and of the width of
/// a dry month (`living::DRY_WIDTH`), so that a dry month's 2 mm and 3 mm, which no row tells
/// apart, are not two places (a tenth of themselves, they cut planet 1's dry land into a place a
/// cell or two).
pub fn wet(rain_mm: f32) -> f32 {
    (rain_mm.max(0.0) + crate::living::DRY_WIDTH).ln()
}

pub const STEP_M: f32 = 50.0;
pub const STEP_LAT: f32 = 0.5;

/// The most places a field's texture has rows for, under the map's own rows: the graphics
/// cards' least largest texture (`TEXTURE_SIDE`), less a map's rows and its rivers'.
pub const MAX_PLACES: usize = TEXTURE_SIDE - 1024;

/// The graphics cards' least largest texture, texels a side.
pub const TEXTURE_SIDE: usize = 8192;

impl Field {
    /// A field over a map of `w` by `h` cells with no conditions on it yet.
    pub fn new(w: usize, h: usize) -> Field {
        Field { w, h, places: Vec::new(), cells: vec![None; w * h], ragged: 0.0, farmed: false, leaf: LeafYears::default(), stages: Vec::new(), floods: Vec::new(), coarse: 1.0, lineage_steps: 3 }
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

    /// The place at a spot (in cells), its cell's or, as far ragged into its neighbours' as the
    /// ground's colours are (`ragged`), a neighbour's, by two numbers of the spot's own from 0 to
    /// 1: a game's trees' (woods.rs) and its animals' (wildlife.rs).
    pub fn ragged_place_at(&self, x: f32, z: f32, (a, b): (f32, f32)) -> Option<usize> {
        self.place_at(x + (a - 0.5) * self.ragged, z + (b - 0.5) * self.ragged).or_else(|| self.place_at(x, z))
    }

    /// The place a spot (in cells) shows on the ground, by its place in `places`, and how far its
    /// ground is the place's own there (`lay`'s `toned`), as the ground's shader reads them
    /// (terrain.wesl `field_cell`): its cell's, or where the cells' sides are not the land's
    /// (`ragged`), the cell's a little way off by two noises of the spot's own (`ragged_off`),
    /// but its own where that one has none; none where its own has none.
    pub fn drawn_at(&self, x: f32, z: f32) -> Option<(usize, f32)> {
        let own = self.cell(x, z)?;
        if self.ragged <= 0.0 {
            return Some(own);
        }
        let q = (Vec2::new(x, z) + ragged_off(Vec2::new(x, z), self.ragged)).clamp(Vec2::ZERO, Vec2::new(self.w as f32, self.h as f32) - 0.001);
        Some(self.cell(q.x, q.y).unwrap_or(own))
    }

    /// The stages through the year of the river whose floods reach a spot (in cells): its cell's
    /// (`floods`, `stages`); none where none does.
    pub fn stages_at(&self, x: f32, z: f32) -> Option<&[f32; 12]> {
        if x < 0.0 || z < 0.0 || x >= self.w as f32 || z >= self.h as f32 {
            return None;
        }
        let line = *self.floods.get(z as usize * self.w + x as usize)?;
        self.stages.get((line as usize).checked_sub(1)?)
    }

    /// A broadleaf's year at a spot of a game's land (`LeafYears`), of no row of the catalogue's
    /// and by a number of its own (`coin`, `LeafYears::tree`: where its place's year has two lows
    /// about as low, the one or the other); none where the field has no years of its own (the
    /// showcase's) or the spot no place.
    pub fn leaf_at(&self, x: f32, z: f32, coin: f32) -> Option<LeafYear> {
        self.place_at(x, z).filter(|&k| k < self.leaf.of.len()).map(|k| self.leaf.tree(k, Leafing::STORE, coin))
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
    // (its months brought down to the sea: sites.rs `SiteGrid`)
    let water = place.water_year();
    let to_sea = crate::sites::LAPSE * place.station();
    for m in 0..12 {
        l[1 + m / 4][m % 4] = place.temperature[m] + to_sea;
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
        let ([i1, i2, i3], g, r) = picks(c);
        l[PICKS + 2 * s] = [i1 as f32, i2 as f32, i3 as f32, g[0]];
        l[PICKS + 2 * s + 1] = [g[1], r[0], r[1], 0.0];
    }
    let [r, g, b] = colours[Cover::Rock.index()][0];
    l[ROCK] = [r, g, b, 0.0];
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
            // (no flower is of the shade's: `Catalogue::read` refuses it)
            Grows::InWoods | Grows::InShade => 1.0,
            Grows::InOpen => -1.0,
            Grows::Anywhere => 0.0,
        };
        l[at + 2] = [on[3], on[4], on[5], grows + if f.deep { DEEP } else { 0.0 }];
        l[0][2] = (i + 1) as f32;
    }
    l
}

/// The covers a kind of ground is painted in, a blob to each (`PICKS`): the `SLOTS` most of it is,
/// as it grows and as it rests together, in the order of how much (the same cover where fewer cover
/// it, so that no blob is painted in one with no share), and their shares of the three as it grows
/// and as it rests, each summing to one.
pub fn picks(c: &crate::living::Covering) -> ([usize; SLOTS], [f32; SLOTS], [f32; SLOTS]) {
    let mut order: Vec<usize> = (0..c.green.len()).collect();
    order.sort_by(|&a, &b| (c.green[b] + c.rest[b]).total_cmp(&(c.green[a] + c.rest[a])).then(a.cmp(&b)));
    let mut at = [order[0]; SLOTS];
    for k in 1..SLOTS {
        at[k] = if c.green[order[k]] + c.rest[order[k]] > 0.0 { order[k] } else { at[k - 1] };
    }
    // (a pick that is the one before again has no share of its own: its cover has none)
    let share = |of: &[f32]| -> [f32; SLOTS] {
        let v: [f32; SLOTS] = std::array::from_fn(|k| of[order[k]]);
        let sum: f32 = v.iter().sum();
        if sum > 0.0 {
            v.map(|x| x / sum)
        } else {
            [1.0, 0.0, 0.0]
        }
    };
    (at, share(&c.green), share(&c.rest))
}

/// Which of a spot's two numbers of where the plants stand (sites.rs `SiteGrid::floors`: how far it
/// is the woods' floor and how far the open ground, over their means) a cover is laid by where a
/// blob is painted in it (terrain.wesl `laid_by`, `COVERS_FLOOR`, `COVERS_OPEN`): the plants'
/// floors by the first (a broadleaf wood's, an evergreen forest's and a conifer wood's), the open
/// ground's by the second (its grasses, the tundra's, the mire and the fen, the bare earths, the
/// bare rock, and the reed beds and the glassworts'), and none the rest, which no tree's floor nor gap makes (the heath, the hollows'
/// damp growth, the ice and the tides' mud).
#[cfg_attr(not(test), allow(dead_code))]
pub fn laid_by(cover: Cover) -> Option<usize> {
    match cover {
        Cover::Woodland | Cover::Forest | Cover::Moss => Some(0),
        Cover::Heath | Cover::Damp | Cover::Ice | Cover::Mud => None,
        Cover::Meadow | Cover::DryGrass | Cover::Tundra | Cover::Mire | Cover::Fen | Cover::EarthGrey | Cover::EarthPale | Cover::EarthBrown | Cover::EarthRed | Cover::Rock | Cover::Reeds | Cover::Glasswort => Some(1),
    }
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
/// where it takes 0.07 MB. On a game's land, each cell's second number is its river whose floods
/// reach it (`Field::floods`), by its line and one, and at the foot of the texture a row to each
/// of the land's rivers by its line, the last the first's, its stages through the year in its
/// first three texels (`Field::stages`). Between the map's cells and the places' rows, a row of the
/// look's colours of each cover (`[ground_cover]`), as it grows in `Cover`'s order and then as it
/// rests, which a place's covers of each kind of ground are painted in near (`PICKS`): the bare
/// rock's the stone's, each place's rock its own (`ROCK`). One texel of none where the map has no
/// conditions.
/// A cell's row is kept in two numbers, its first the row's remainder by `ROW_SPLIT` and its third
/// how many times it goes into the row: a half float holds every whole number only to 2,048, and
/// above it rounds them to the even (to steps of four past 4,096), so that a game's land, with some
/// 6,600 rows on planet 7, painted each cell from a place up to three rows from its own (rounds 73
/// to 78).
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
        let mut row_at: std::collections::HashMap<(usize, u32), usize> = std::collections::HashMap::new();
        let mut row_of = vec![0usize; w * h];
        for (c, cell) in field.cells.iter().enumerate() {
            let Some((k, toned)) = *cell else { continue };
            let r = *row_at.entry((k, toned.to_bits())).or_insert_with(|| {
                rows.push((k, toned));
                rows.len() - 1
            });
            row_of[c] = r + 1;
        }
        let (tw, th) = (w.max(LAYERS), h + 1 + rows.len() + field.stages.len());
        let mut texels = vec![[0.0f32; 4]; tw * th];
        for (i, c) in Cover::ALL.iter().enumerate() {
            for (k, colour) in cover.of(*c, crate::living::STONE).iter().enumerate() {
                let [r, g, b] = colour.srgb();
                texels[h * tw + k * COVERS + i] = [r, g, b, 1.0];
            }
        }
        for z in 0..h {
            for x in 0..w {
                let row = row_of[z * w + x];
                texels[z * tw + x][0] = (row % ROW_SPLIT) as f32;
                texels[z * tw + x][2] = (row / ROW_SPLIT) as f32;
                texels[z * tw + x][1] = field.floods.get(z * w + x).copied().unwrap_or(0) as f32;
            }
        }
        for (n, stage) in field.stages.iter().enumerate() {
            for q in 0..3 {
                texels[(th - 1 - n) * tw + q] = std::array::from_fn(|i| stage[q * 4 + i]);
            }
        }
        for (r, &(k, toned)) in rows.iter().enumerate() {
            for (n, layer) in per[k].iter().enumerate() {
                let mut v = *layer;
                if n == 0 {
                    v[0] = toned;
                }
                texels[(h + 1 + r) * tw + n] = v;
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
/// across and down, how far its cells' conditions reach ragged into their neighbours'
/// (`Field::ragged`), and one where the land is farmed (`Field::farmed`); or nought where it has
/// no conditions.
pub fn size(field: &Field) -> Vec4 {
    if field.is_empty() {
        Vec4::ZERO
    } else {
        Vec4::new(field.w as f32, field.h as f32, field.ragged, field.farmed as u8 as f32)
    }
}

/// The conditions of a game's land (Pink 4), from what the core made each of its cells' living
/// things grow from (`newland::Living`): each cell with dry ground a place of its months, kept at
/// the height they are reckoned at (`Months::station_m`), on the catalogue's rock that stands for
/// the planet's that most of it is (`Catalogue::rock_of`), its living things the lineages that
/// came to it over the planet's history, as far as each did (lineages.rs `Land`; `Place::spread`),
/// its ground `TONED` its own, its edges ragged (`RAGGED`), and farmed; and what the core worked
/// out its waters do (`isostate_core::waters`): whether the tides cover half or more of it
/// (`Place::tides`), and how far its level ground lies on a hardpan and its open ground is the
/// forest-steppe's off its shaded slopes (`Place::pan`, `Place::steppe`), each to a quarter. Cells
/// alike to within `STEP_C` and the rest, and their lineages to a third, share a place, each place
/// of its first cell's own months. The land's
/// rivers' stages through the year go with it (`Field::stages`), as many as the field's texture
/// has rows for under its places'.
pub fn of_land(living: &crate::newland::Living, w: usize, h: usize, cat: &Catalogue) -> Field {
    let m = &living.months;
    let lineages = crate::lineages::Land::of(cat, &living.history, &living.node, m, w, h);
    let cells: Vec<usize> = (0..w * h).filter(|&c| living.lith.get(c).is_some_and(|&r| r != 255) && c < m.temp_c.len()).collect();
    // as finely as fits: the lineages by thirds, then by halves; then the months' steps half as long
    // again and twice as long; then the lineages only by whether each lives there, and the steps
    // longer again
    let tries = [(3u8, 1.0f32), (2, 1.0), (2, std::f32::consts::SQRT_2), (2, 2.0), (1, 2.0)];
    for at in 0.. {
        // (past the tries, each step longer again: worked out only then, as `at + 1` is under their
        // count before)
        let (steps, coarse) = tries.get(at).copied().unwrap_or_else(|| (1, 2.0 * std::f32::consts::SQRT_2.powi((at + 1 - tries.len()) as i32)));
        let (step_c, step_m, step_lat, step_rain) = (STEP_C * coarse, STEP_M * coarse, STEP_LAT * coarse, (1.0 + STEP_RAIN).powf(coarse).ln());
        let mut field = Field { ragged: RAGGED, farmed: true, coarse, lineage_steps: steps, ..Field::new(w, h) };
        let mut known: std::collections::HashMap<Vec<i32>, usize> = std::collections::HashMap::new();
        // each place's first cell's own: its months brought down to the sea, their rain's log, the
        // height they are kept at and its latitude; and the rest of its key, which its cells share
        let mut firsts: Vec<([f32; 12], [f32; 12], f32, f32, Vec<i32>)> = Vec::new();
        for &c in &cells {
            // its months brought down to the sea, as the field keeps them, and the height they are
            // kept at
            let sea: [f32; 12] = std::array::from_fn(|i| m.temp_c[c][i] + crate::sites::LAPSE * m.station_m[c]);
            let wet: [f32; 12] = std::array::from_fn(|i| wet(m.rain_mm[c][i]));
            let (station, lat) = (m.station_m[c], m.lat_deg[c]);
            let rock = cat.rock_of(living.lith[c]);
            let waters = &living.waters;
            let quarter = |v: &[f32]| (v.get(c).copied().unwrap_or(0.0).clamp(0.0, 1.0) * 4.0).round() as i32;
            let (tides, pan, steppe) = ((waters.tidal.get(c).copied().unwrap_or(0.0) >= 0.5) as i32, quarter(&waters.hardpan), quarter(&waters.shade));
            let rest: Vec<i32> = [cat.rocks.iter().position(|r| r.name == rock).unwrap_or(0) as i32, tides, pan, steppe].into_iter().chain(lineages.at(c).iter().map(|&t| crate::lineages::told(t, steps) as i32)).collect();
            // the place of a cell beside it already laid, where this one is within a step of its
            // first cell in each month and the rest is the same: so that the steps' edges, which
            // cut every month's smooth field across the land, do not cut it into a place a cell
            let near = |k: usize| {
                let (fs, fw, fst, fl, fr) = &firsts[k];
                *fr == rest && (station - fst).abs() <= step_m && (lat - fl).abs() <= step_lat && (0..12).all(|i| (sea[i] - fs[i]).abs() <= step_c && (wet[i] - fw[i]).abs() <= step_rain)
            };
            let (x, z) = (c % w, c / w);
            let beside = [(x > 0).then(|| c - 1), (z > 0).then(|| c - w), (x > 0 && z > 0).then(|| c - w - 1), (x + 1 < w && z > 0).then(|| c + 1 - w)];
            let k = match beside.into_iter().flatten().filter_map(|b| field.cells[b].map(|(k, _)| k)).find(|&k| near(k)) {
                Some(k) => k,
                None => {
                    // or the place whose first cell is in the same steps, wherever it is
                    let key: Vec<i32> = [(station / step_m).round() as i32, (lat / step_lat).round() as i32]
                        .into_iter()
                        .chain(rest.iter().copied())
                        .chain(sea.map(|t| (t / step_c).round() as i32))
                        .chain(wet.map(|r| (r / step_rain).round() as i32))
                        .collect();
                    *known.entry(key).or_insert_with(|| {
                        let rain = m.rain_mm[c].map(|r| r.max(0.0));
                        let mut place = Place::of_months("the land".to_string(), lat, m.temp_c[c], rain, station, rock.to_string(), None, None);
                        (place.tides, place.pan, place.steppe) = (tides == 1, pan as f32 / 4.0, steppe as f32 / 4.0);
                        place.spread = Some(cat.spread_at(&lineages.shares_by(c, cat.lineages.len(), steps), &place.climate()));
                        field.places.push(place);
                        firsts.push((sea, wet, station, lat, rest.clone()));
                        field.places.len() - 1
                    })
                }
            };
            field.cells[c] = Some((k, TONED));
        }
        if field.places.len() <= MAX_PLACES || coarse >= 64.0 {
            field.leaf = LeafYears::of(&field, cat, isostate_gen::trees::LEAF_GROUPS);
            let room = TEXTURE_SIDE.saturating_sub(h + field.places.len());
            field.stages = living.waters.stage.iter().take(room).copied().collect();
            return field;
        }
    }
    unreachable!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::look::Look;

    fn hex(c: [f32; 3]) -> String {
        format!("#{:02x}{:02x}{:02x}", (c[0] * 255.0).round() as u8, (c[1] * 255.0).round() as u8, (c[2] * 255.0).round() as u8)
    }

    /// The place a spot shows on the ground (`Field::drawn_at`, for a click on a game's flowers):
    /// its cell's, and its share of its own, where the cells' sides are the land's; where they are
    /// not, its cell's or a neighbour's no further off than `ragged`, a neighbour's at some spots
    /// near their side and never further from it; its own where the one read off is the sea; and
    /// none in the sea.
    #[test]
    fn a_spot_shows_its_cell_s_place_or_a_neighbour_s_as_ragged_as_the_field_is() {
        let cat = Catalogue::standard();
        let (coal, orn) = (cat.place("Coalbrookdale").unwrap(), cat.place("Örnsköldsvik").unwrap());
        let lay = |ragged: f32| {
            let mut field = Field { ragged, farmed: true, ..Field::new(6, 6) };
            for c in 0..30 {
                let (x, z) = (c % 6, c / 6);
                if x < 3 { field.lay(x, z, coal, 0.75) } else { field.lay(x, z, orn, 1.0) }
            }
            field
        };
        let spots: Vec<Vec2> = (0..60 * 60).map(|i| Vec2::new((i % 60) as f32 / 10.0 + 0.05, (i / 60) as f32 / 10.0 + 0.05)).collect();
        let flat = lay(0.0);
        for p in &spots {
            assert_eq!(flat.drawn_at(p.x, p.y), flat.cells[p.y as usize * 6 + p.x as usize], "at {p}");
        }
        let ragged = lay(RAGGED);
        let mut crossed = 0;
        for p in &spots {
            let Some((k, toned)) = ragged.drawn_at(p.x, p.y) else {
                assert!(p.y >= 5.0, "none shown at {p}");
                continue;
            };
            assert!(p.y < 5.0, "a place shown in the sea at {p}");
            let own = ragged.place_at(p.x, p.y).unwrap();
            if k != own {
                crossed += 1;
                assert!((p.x - 3.0).abs() <= RAGGED, "{} shown {:.2} from the side at {p}", ragged.places[k].name, (p.x - 3.0).abs());
            }
            assert_eq!(toned, [0.75, 1.0][k], "at {p}");
        }
        assert!(crossed > 20, "{crossed} spots show their neighbour's place");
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
        // under them a row of the covers' colours, and then a row to each place laid with each
        // share of its own (here two), its layers side by side, its share of its own first
        let img = image(&field, cat, &look.ground_cover);
        assert_eq!((img.width(), img.height()), (LAYERS as u32, 8 + 1 + 2));
        // (each number as the half float's bits it is kept as)
        let data = img.data.as_ref().unwrap();
        let first = |x: u32, y: u32| {
            let at = ((y * img.width() + x) * 8) as usize;
            u16::from_le_bytes([data[at], data[at + 1]])
        };
        let h = crate::sites::half_bits;
        assert_eq!((first(2, 2), first(9, 7), first(0, 0)), (h(1.0), h(2.0), h(0.0)));
        assert_eq!((first(0, 9), first(0, 10)), (h(0.85), h(1.0)));
        // the months, as the catalogue has them brought down to the sea from where they were kept
        assert_eq!(first(1, 9), h(coal.temperature[0] + crate::sites::LAPSE * coal.station()));
        // (the covers' colours: the meadow's red as it grows, and as it rests)
        let n = Cover::ALL.len() as u32;
        let red = |c: crate::look::Colour| h(c.srgb()[0]);
        assert_eq!((first(0, 8), first(n, 8)), (red(look.ground_cover.meadow), red(look.ground_cover.meadow_rest)));
        // a cell's row past what a half float holds every whole number to (each cell here its own
        // row, the last the 2,116th), kept in two numbers that do, as the shader puts it together
        let mut many = Field::new(46, 46);
        for c in 0..46 * 46 {
            many.lay(c % 46, c / 46, coal, c as f32 / 2116.0);
        }
        let img = image(&many, cat, &look.ground_cover);
        let data = img.data.as_ref().unwrap();
        let row = |x: u32, y: u32| {
            let at = ((y * img.width() + x) * 8) as usize;
            [0, 2].map(|k| u16::from_le_bytes([data[at + 2 * k], data[at + 2 * k + 1]]))
        };
        let kept = |r: usize| [h((r % ROW_SPLIT) as f32), h((r / ROW_SPLIT) as f32)];
        assert_eq!((row(0, 0), row(1, 44), row(44, 44), row(45, 45)), (kept(1), kept(2026), kept(2069), kept(2116)));
        // (kept as one half float, the 2,069th would be read as the 2,068th)
        assert_eq!((kept(2069), h(2069.0)), ([h(21.0), h(1.0)], h(2068.0)));
    }

    /// A game's land (`of_land`, on one of the tests' small planets): a place to each cell of dry
    /// ground and none under the sea; each cell's months, brought down to the sea, its rain and the
    /// height they are reckoned at its place's to within a step; its rock the catalogue's for the
    /// planet's; its living things the lineages that came to its cells over the planet's history,
    /// as far as they did (lineages.rs `Land`, `Catalogue::spread_at`); and as many places as the
    /// field's texture has rows for.
    #[test]
    fn a_game_s_land_is_a_place_to_each_cell_of_what_the_core_made_it() {
        let cat = Catalogue::standard();
        let a = isostate_core::globeland::make(1, &isostate_core::globeland::small_planet()).unwrap();
        let living = crate::newland::Living { months: a.months.clone(), history: a.history.clone(), node: a.node.clone(), lith: a.cell_lith(), waters: Default::default() };
        let field = of_land(&living, a.w, a.h, cat);
        let lineages = crate::lineages::Land::of(cat, &living.history, &living.node, &living.months, a.w, a.h);
        let m = &living.months;
        let (mut land, mut lived) = (0, 0);
        for c in 0..a.w * a.h {
            let Some((k, toned)) = field.cells[c] else {
                assert_eq!(living.lith[c], 255, "cell {c} of dry ground has no place");
                continue;
            };
            assert_ne!(living.lith[c], 255, "cell {c} under the sea has a place");
            land += 1;
            let p = &field.places[k];
            assert_eq!((toned, p.rock.as_str()), (TONED, cat.rock_of(living.lith[c])));
            assert_eq!((p.realm, p.region), (None, None));
            let bare = Place { spread: None, ..p.clone() };
            assert_eq!(p.spread, Some(cat.spread_at(&lineages.shares_by(c, cat.lineages.len(), field.lineage_steps), &bare.climate())), "cell {c}");
            lived += lineages.at(c).iter().any(|&t| t > 0) as usize;
            // (each within a step of its place's, as long as the field took them: `Field::coarse`)
            let k = field.coarse;
            assert!((p.station() - m.station_m[c]).abs() <= STEP_M * k + 1e-3, "cell {c}: kept at {} for {}", p.station(), m.station_m[c]);
            assert!((p.latitude - m.lat_deg[c]).abs() <= STEP_LAT * k + 1e-4);
            for i in 0..12 {
                let sea = |t: f32, at: f32| t + crate::sites::LAPSE * at;
                let (t, want) = (sea(p.temperature[i], p.station()), sea(m.temp_c[c][i], m.station_m[c]));
                assert!((t - want).abs() <= STEP_C * k + 1e-3, "cell {c}, month {i}: {t} at the sea for {want}");
                let (r, want) = (wet(p.rain[i]), wet(m.rain_mm[c][i]));
                assert!((r - want).abs() <= k * (1.0 + STEP_RAIN).ln() + 1e-4, "cell {c}, month {i}: {} mm of rain for {}", p.rain[i], m.rain_mm[c][i]);
            }
        }
        assert!(land > 0 && lived * 10 >= land * 9, "{land} cells of land, {lived} with a lineage");
        assert!(field.places.len() <= land.min(MAX_PLACES) && field.ragged == RAGGED && field.farmed);
        assert_eq!(size(&field), Vec4::new(a.w as f32, a.h as f32, RAGGED, 1.0));
        eprintln!("{} places over {land} cells of land, at {:.2} times the steps, the lineages told in {}", field.places.len(), field.coarse, field.lineage_steps);
        // and its broadleaves' years, no more of them than the year's meshes have groups, each
        // place's the nearest of them to its own (`LeafYears`)
        let leaf = &field.leaf;
        assert!(!leaf.years.is_empty() && leaf.years.len() <= isostate_gen::trees::LEAF_GROUPS && leaf.of.len() == field.places.len());
        for (p, of) in field.places.iter().zip(&leaf.of) {
            nearest_year(p, of, &leaf.years);
        }
    }

    /// That a place's year of the leaves is the nearest of a land's few to its own, or in leaf the
    /// year round where its own are, or never where they never come out.
    fn nearest_year(p: &Place, of: &LeafYear, years: &[Leafing]) {
        match (p.leafing(), of) {
            (Some(own), LeafYear::Group(g)) => {
                let d = |o: &Leafing| apart(&year_looks(&own), &year_looks(o));
                assert!(years.iter().all(|o| d(o) >= d(&years[*g])), "{}: its year is not the nearest", p.name);
            }
            (None, LeafYear::Always) => assert!(p.ever_in_leaf(), "{}", p.name),
            (None, LeafYear::Never) => assert!(!p.ever_in_leaf(), "{}", p.name),
            (own, of) => panic!("{}: {of:?} for {own:?}", p.name),
        }
    }

    /// A land's years of the leaves (`LeafYears`): as many as it has where that is no more than the
    /// trees have groups, each place's its own; brought to fewer, the commonest kept as it is, and
    /// each place's the nearest of them to its own; and the Sundarbans', whose tides water its
    /// ground through its dry season, in leaf the year round. (Its years are its places' own and
    /// Tadoba's deeper rooted trees' three, `a_game_s_trees_go_by_their_own_years`.)
    #[test]
    fn a_land_s_years_of_the_leaves_are_as_few_as_the_trees_have_groups() {
        let cat = Catalogue::standard();
        let names = ["Coalbrookdale", "Örnsköldsvik", "Ouro Preto", "Tadoba", "Svalbard", "Pittsburgh", "Sundarbans", "Coalbrookdale", "Coalbrookdale"];
        let mut field = Field::new(names.len(), 1);
        for (x, n) in names.iter().enumerate() {
            field.lay(x, 0, cat.place(n).unwrap(), 1.0);
        }
        let own: Vec<Option<Leafing>> = field.places.iter().map(Place::leafing).collect();
        let years = own.iter().flatten().count() + 3;
        assert_eq!((field.places.len(), years), (7, 9));
        for k in [2, 4, 6, 9] {
            let leaf = LeafYears::of(&field, cat, k);
            assert_eq!(leaf.years.len(), k);
            assert_eq!(leaf.years[0], own[0].unwrap(), "Coalbrookdale's year is not kept");
            for (p, (of, own)) in field.places.iter().zip(leaf.of.iter().zip(&own)) {
                nearest_year(p, of, &leaf.years);
                if let (LeafYear::Group(g), Some(own), true) = (of, own, k == years) {
                    assert_eq!(leaf.years[*g], *own, "{}", p.name);
                }
            }
            assert_eq!(leaf.of[6], LeafYear::Always);
        }
    }

    /// A game's trees go by their own years (Pink 3, round 134): at Tadoba, those whose roots
    /// reach deeper than the place's store by the years of the stores they reach (`Plant::roots`,
    /// `Place::leaves_by`), each a group of the land's where there are groups enough, and its
    /// teak's not the place's own where there are as few as a game's trees have; at
    /// Coalbrookdale, where no tree's roots say more, by its own alone; and between Darwin and
    /// Tadoba, where the year has two dry seasons about as dry, about half by the one year and
    /// half by the other, by a number of each tree's own.
    #[test]
    fn a_game_s_trees_go_by_their_own_years() {
        let cat = Catalogue::standard();
        let tadoba = cat.place("Tadoba").unwrap();
        let darwin = cat.stations.iter().find(|s| s.name == "Darwin").unwrap();
        let between = crate::living::between(darwin, tadoba, 0.42);
        let mut field = Field::new(2, 1);
        field.lay(0, 0, tadoba, 1.0);
        field.lay(1, 0, cat.place("Coalbrookdale").unwrap(), 1.0);
        let leaf = LeafYears::of(&field, cat, 8);
        let stores: Vec<f32> = leaf.trees[0].iter().map(|s| s.0.roots).collect();
        assert_eq!(stores, [Leafing::STORE, 300.0, 400.0, 450.0]);
        for &roots in &stores {
            let own = tadoba.leaves_by(roots).most().unwrap();
            let LeafYear::Group(g) = leaf.tree(0, roots, 0.5) else { panic!("{roots}: {:?}", leaf.tree(0, roots, 0.5)) };
            assert!(apart(&year_looks(&leaf.years[g]), &year_looks(&own)) < 0.003, "{roots} mm: not its own year");
        }
        assert_eq!((leaf.years.len(), leaf.tree(0, Leafing::STORE, 0.5)), (5, leaf.of[0]));
        assert_eq!(leaf.trees[1].len(), 1);
        assert_eq!(leaf.tree(1, 400.0, 0.5), leaf.of[1]);
        let few = LeafYears::of(&field, cat, isostate_gen::trees::LEAF_GROUPS);
        assert_ne!(few.tree(0, 400.0, 0.5), few.of[0], "the teak goes by the place's own year");
        // (two years at one place, each a group, the one by a low number and the other by a high)
        let mut two = Field::new(1, 1);
        two.lay(0, 0, &between, 1.0);
        let leaf = LeafYears::of(&two, cat, isostate_gen::trees::LEAF_GROUPS);
        let [(LeafYear::Group(a), x), (LeafYear::Group(b), y)] = leaf.trees[0][0].1[..] else { panic!("{:?}", leaf.trees[0]) };
        assert!(a != b && (0.4..0.6).contains(&x) && (0.4..0.6).contains(&y), "{:?}", leaf.trees[0]);
        assert_eq!((leaf.tree(0, Leafing::STORE, 0.1), leaf.tree(0, Leafing::STORE, 0.9)), (LeafYear::Group(a), LeafYear::Group(b)));
        let by_a = (0..1000).filter(|&i| leaf.tree(0, Leafing::STORE, crate::fields::hash3(i, 8, 3)) == LeafYear::Group(a)).count();
        assert!((350..650).contains(&by_a), "{by_a} of 1000 by the first");
    }

    /// Cells alike to within the steps share a place, and a land of more unlike cells than the
    /// field's texture has rows for is told apart by its lineages more coarsely and then by longer
    /// steps, as few times as will do; a land with no history grows nothing.
    #[test]
    fn alike_cells_share_a_place_and_the_places_fit_the_texture() {
        let cat = Catalogue::standard();
        // ninety rows of a hundred cells, of a hundred warmths a half degree apart, and the rows
        // ninety latitudes a half degree apart and rains each a tenth wetter than the one before,
        // shuffled so that no cell is near the one beside it; the last cell under the sea
        let (w, h) = (100, 90);
        let mut months = isostate_core::globeland::Months { w, h, ..Default::default() };
        for c in 0..w * h {
            let (x, z) = ((c % w) * 37 % w, (c / w) * 37 % h);
            let (t, r) = (-20.0 + 0.5 * x as f32, 1.1f32.powi(z as i32) - 1.0 + 20.0);
            months.temp_c.push([t; 12]);
            months.rain_mm.push([r; 12]);
            months.lat_deg.push(20.0 + 0.5 * z as f32);
            months.station_m.push(200.0);
        }
        let none = isostate_core::globeland::lineage::NONE;
        let history = isostate_core::globeland::lineage::History { n: 0, radius_km: 1.0, eras: 1, era_myr: 50.0, cell: vec![], area_km2: vec![], climate: vec![], piece: vec![], way_at: vec![0], way_to: vec![], way_rad: vec![], way_sea: vec![] };
        let mut lith = vec![0u8; w * h];
        lith[w * h - 1] = 255;
        // the same cell twice: a field of two cells
        let two = isostate_core::globeland::Months { w: 2, h: 1, temp_c: vec![months.temp_c[5]; 2], rain_mm: vec![months.rain_mm[5]; 2], lat_deg: vec![45.0; 2], station_m: vec![200.0; 2], ..Default::default() };
        let pair = of_land(&crate::newland::Living { months: two, history: history.clone(), node: vec![none; 2], lith: vec![0; 2], waters: Default::default() }, 2, 1, cat);
        assert_eq!((pair.places.len(), pair.cells[0].map(|c| c.0), pair.cells[1].map(|c| c.0)), (1, Some(0), Some(0)));
        // every cell its own at the steps, which is more than the texture holds: the steps half as
        // long again, some seventy warmths and some sixty latitudes
        let field = of_land(&crate::newland::Living { months, history, node: vec![none; w * h], lith, waters: Default::default() }, w, h, cat);
        assert!(w * h - 1 > MAX_PLACES);
        assert_eq!((field.coarse, field.lineage_steps), (std::f32::consts::SQRT_2, 2));
        assert!(field.places.len() <= MAX_PLACES && field.places.len() > 2000, "{} places", field.places.len());
        assert!(field.cells[w * h - 1].is_none() && field.cells[..w * h - 1].iter().all(Option::is_some));
        assert!(field.places.iter().all(|p| p.realm.is_none() && p.spread == Some(crate::living::Spread::NONE) && p.rock == cat.rock_of(0)));
    }

    /// A land whose months change smoothly across it, as a planet's do, is told apart by its
    /// steps and not by their edges: fifty cells each a tenth of a degree warmer than the one before
    /// it in every month, whose months' steps' edges fall each at a cell of its own, so that every
    /// cell would be a place of its own were each told by the steps it is in, share some ten.
    #[test]
    fn a_smooth_land_shares_its_places_along_it() {
        let cat = Catalogue::standard();
        let (w, h) = (50, 1);
        let mut months = isostate_core::globeland::Months { w, h, ..Default::default() };
        for c in 0..w {
            months.temp_c.push(std::array::from_fn(|i| 10.0 + 0.1 * c as f32 + 0.043 * i as f32));
            months.rain_mm.push([40.0; 12]);
            months.lat_deg.push(45.0);
            months.station_m.push(200.0);
        }
        let none = isostate_core::globeland::lineage::NONE;
        let history = isostate_core::globeland::lineage::History { n: 0, radius_km: 1.0, eras: 1, era_myr: 50.0, cell: vec![], area_km2: vec![], climate: vec![], piece: vec![], way_at: vec![0], way_to: vec![], way_rad: vec![], way_sea: vec![] };
        let in_steps: std::collections::HashSet<Vec<i32>> = months.temp_c.iter().map(|t| t.iter().map(|&t| ((t + crate::sites::LAPSE * 200.0) / STEP_C).round() as i32).collect()).collect();
        let field = of_land(&crate::newland::Living { months: months.clone(), history, node: vec![none; w], lith: vec![0; w], waters: Default::default() }, w, h, cat);
        assert!(in_steps.len() >= 45, "{} cells in steps of their own", in_steps.len());
        assert!((8..=12).contains(&field.places.len()), "{} places", field.places.len());
        assert_eq!(field.coarse, 1.0);
        // each cell's place within a step of it in every month, the places' along it in order
        for c in 0..w {
            let p = &field.places[field.cells[c].unwrap().0];
            assert!((0..12).all(|i| (p.temperature[i] - months.temp_c[c][i]).abs() <= STEP_C + 1e-4), "cell {c}");
        }
        assert!(field.cells.windows(2).all(|p| p[0].unwrap().0 <= p[1].unwrap().0));
    }

    /// What the core worked out a game's land's waters do (`isostate_core::waters`), in its places
    /// and its field's texture: cells alike but for their tides, their hardpan or their
    /// forest-steppe, each to a quarter, are places of their own, which say so (`Place::tides`,
    /// `Place::pan`, `Place::steppe`); the land's rivers' stages go with the field, each cell's
    /// river whose floods reach it its texel's second number and their stages rows at the foot of
    /// the texture, the first river's last.
    #[test]
    fn a_game_s_places_keep_their_waters_and_the_texture_its_rivers_stages() {
        let (cat, look) = (Catalogue::standard(), Look::standard());
        let n = 5;
        let months = isostate_core::globeland::Months { w: n, h: 1, temp_c: vec![[18.0; 12]; n], rain_mm: vec![[40.0; 12]; n], lat_deg: vec![-20.0; n], station_m: vec![100.0; n], ..Default::default() };
        let none = isostate_core::globeland::lineage::NONE;
        let history = isostate_core::globeland::lineage::History { n: 0, radius_km: 1.0, eras: 1, era_myr: 50.0, cell: vec![], area_km2: vec![], climate: vec![], piece: vec![], way_at: vec![0], way_to: vec![], way_rad: vec![], way_sea: vec![] };
        let year: [f32; 12] = std::array::from_fn(|m| if m == 8 { 0.6 } else { -0.3 });
        let waters = isostate_core::waters::Waters {
            stage: vec![year, [0.0; 12]],
            tide_m: vec![1.3; n],
            // the first two alike; the third half under the tides, the fourth with a hardpan under
            // a third of it (to a quarter, a quarter) and the fifth forest-steppe all through
            tidal: vec![0.0, 0.1, 0.5, 0.0, 0.0],
            hardpan: vec![0.0, 0.1, 0.0, 0.3, 0.0],
            shade: vec![0.0, 0.0, 0.0, 0.0, 1.0],
        };
        let living = crate::newland::Living { months, history, node: vec![none; n], lith: vec![0; n], waters };
        let mut field = of_land(&living, n, 1, cat);
        let place = |c: usize| &field.places[field.cells[c].unwrap().0];
        assert_eq!(field.places.len(), 4);
        assert_eq!(field.cells[0].map(|c| c.0), field.cells[1].map(|c| c.0));
        let said = |c: usize| (place(c).tides, place(c).pan, place(c).steppe);
        assert_eq!([said(0), said(2), said(3), said(4)], [(false, 0.0, 0.0), (true, 0.0, 0.0), (false, 0.25, 0.0), (false, 0.0, 1.0)]);
        assert!(place(2).climate().tides && place(3).waters().hardpan.is_some_and(|b| b.heights.is_none() && b.share == 0.25));
        assert!(place(4).waters().shaded.is_some() && place(0).waters().hardpan.is_none() && place(0).waters().shaded.is_none());
        // the rivers' stages, and the second cell's floods the first river's
        assert_eq!(field.stages, living.waters.stage);
        field.floods = vec![0, 1, 0, 0, 0];
        assert_eq!((field.stages_at(1.5, 0.5), field.stages_at(0.5, 0.5), field.stages_at(5.5, 0.5)), (Some(&year), None, None));
        let img = image(&field, cat, &look.ground_cover);
        assert_eq!(img.height() as usize, 1 + 1 + field.places.len() + 2);
        let data = img.data.as_ref().unwrap();
        let number = |x: u32, y: u32, k: u32| {
            let at = ((y * img.width() + x) * 8 + 2 * k) as usize;
            u16::from_le_bytes([data[at], data[at + 1]])
        };
        let h = crate::sites::half_bits;
        assert_eq!((number(1, 0, 1), number(0, 0, 1)), (h(1.0), h(0.0)));
        let last = img.height() - 1;
        assert_eq!((number(0, last, 0), number(2, last, 0), number(2, last - 1, 0)), (h(-0.3), h(0.6), h(0.0)));
    }

    /// A place's flowers of the seasons are laid three layers to each (`FLOWER`), as many as it
    /// has: each one's colour and weeks, how far it carpets each kind of ground, as the catalogue
    /// covers it (`Covering::flowers`), and whether it grows on the woods' floor alone, on the open
    /// ground alone or all over; nought for each it has not.
    #[test]
    fn a_place_s_flowers_are_laid_each_in_its_layers() {
        let (cat, cover) = (Catalogue::standard(), Look::standard().ground_cover.clone());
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
        // its bluebells, its wood anemones and its oxeye daisies: the anemones on as much of the
        // fresh ground as its trees stand on, the daisies on as much as is open; and the bluebells
        // all over, the anemones on the woods' floor and the daisies on the open ground, for the
        // shader to draw under the trees or between them
        let fresh = |i: usize| l[FLOWER + 3 * i + 1][3];
        assert!(fresh(1) > fresh(2) && fresh(2) > 0.0, "{} {}", fresh(1), fresh(2));
        assert_eq!([0, 1, 2].map(|i| l[FLOWER + 3 * i + 2][3]), [0.0, 1.0, -1.0]);
        // the flowers whose roots are deep, `DEEP` more: the Tarim's harmal, of all its ground,
        // `DEEP`, and its luobuma, of all of it and shallow, nought; Denver's globemallows, of
        // the open ground alone, the open ground's and `DEEP`
        let last = |name: &str, place: &Place| {
            let (l, flowers) = (layers(place, &cat, &cover), cat.flowers_of(place));
            l[FLOWER + 3 * flowers.iter().position(|(f, _)| f.name == name).unwrap() + 2][3]
        };
        let (tarim, denver) = (cat.place("Tarim").unwrap(), cat.stations.iter().find(|s| s.name == "Denver").unwrap());
        assert_eq!([last("harmal", tarim), last("luobuma", tarim), last("globemallows", denver)], [DEEP, 0.0, DEEP - 1.0]);
        // Manaus, under the forest, has none: its layers nought
        let manaus = layers(cat.place("Manaus").unwrap(), &cat, &cover);
        assert!(manaus[FLOWER..FLOWER + 3 * FLOWERS].iter().all(|v| *v == [0.0; 4]));
    }

    /// The covers each kind of ground is painted in near, a blob to each (`picks`, `PICKS`): the
    /// three most of it is, by how much, their shares of the three as it grows and as it rests; the
    /// same cover again where fewer cover it, with no share; and the place's own bare rock.
    #[test]
    fn each_kind_of_ground_is_painted_in_blobs_of_the_covers_most_of_it_is() {
        let (cat, look) = (Catalogue::standard(), Look::standard());
        let high_coast = cat.place("Örnsköldsvik").unwrap();
        let covering = cat.covering(high_coast);
        // the High Coast's fresh ground: the moss under the spruce, the meadow, the woods' floor
        let fresh = &covering[Site::Fresh.index()];
        let (at, g, r) = picks(fresh);
        assert_eq!(at, [Cover::Moss, Cover::Meadow, Cover::Woodland].map(|c| c.index()), "{fresh:?}");
        let kept: f32 = at.iter().map(|&i| fresh.green[i]).sum();
        assert!(kept > 0.85, "{kept}");
        for k in 0..SLOTS {
            assert!((g[k] - fresh.green[at[k]] / kept).abs() < 1e-5, "{g:?}");
        }
        assert!((g.iter().sum::<f32>() - 1.0).abs() < 1e-5 && (r.iter().sum::<f32>() - 1.0).abs() < 1e-5);
        // laid in the place's layers as the shader reads them
        let l = layers(high_coast, cat, &look.ground_cover);
        let s = PICKS + 2 * Site::Fresh.index();
        assert_eq!([l[s][0], l[s][1], l[s][2]], at.map(|i| i as f32));
        assert_eq!([l[s][3], l[s + 1][0], l[s + 1][1], l[s + 1][2]], [g[0], g[1], r[0], r[1]]);
        assert_eq!(&l[ROCK][..3], &look.ground_cover.rock(&high_coast.rock).srgb()[..]);
        // Hustai's dry steppe, all but wholly the meadow: the dry grass its second, and its third
        // the second again, with no share
        let hustai = cat.place("Hustai").unwrap();
        let dry = &cat.covering(hustai)[Site::Dry.index()];
        let (at, g, _) = picks(dry);
        assert_eq!(at, [Cover::Meadow, Cover::DryGrass, Cover::DryGrass].map(|c| c.index()), "{dry:?}");
        assert!(g[0] > 0.9 && g[2] == 0.0, "{g:?}");
        // (and the shader reads them where they are laid: shader_twin.rs)
    }

    /// On ground painted from its conditions, heath, pasture and a wood's floor look alike, and the
    /// contour lines, drawn on heath alone, stopped short where one became another (Lexi 151): there
    /// they run on over all of it, and only the crowns drawn far off cover them (terrain.wesl).
    #[test]
    fn the_contours_run_on_over_ground_painted_from_its_conditions() {
        let wesl = include_str!("terrain.wesl").replace("\r\n", "\n");
        let open = wesl.find("let open_ground =").expect("the contours' open ground");
        let line = wesl[open..].lines().next().unwrap();
        assert!(line.contains("mix(class_open, 1.0, toned)") && line.contains("(1.0 - crowns_over.a)"), "{line}");
        // (how far the ground is painted from its conditions is known at the fragment's own level)
        assert!(wesl.find("\n    var toned = 0.0;").is_some_and(|t| t < open));
    }

    /// The colours each kind of ground comes to at the three places, which round 44 painted from
    /// palettes of their own by hand: close to the look's colours of what covers most of each, from
    /// their conditions alone (the look's brighter since round 113, Lexi 150: "it looked more
    /// toy-like instead of being faux-realistic").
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
        near(g, "#5a7e40", 0.07);
        near(r, "#7c6b4a", 0.07);
        // (its mire at rest a little paler for the straw of its reed beds, a quarter of it since
        // round 157)
        near(colour("Örnsköldsvik", Site::Wet)[1], "#b67d4c", 0.09);
        near(colour("Örnsköldsvik", Site::Rock)[0], "#7e7b73", 0.08);
        // the Severn: its woods' floor
        let [g, r] = colour("Coalbrookdale", Site::Fresh);
        near(g, "#6a9040", 0.06);
        near(r, "#8e6e45", 0.06);
        // Ouro Preto: the campo straw at rest, the quartzite
        near(colour("Ouro Preto", Site::Dry)[1], "#d6bd72", 0.12);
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
