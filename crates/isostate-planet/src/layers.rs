//! What the globe is coloured by: its layers, each a colour for every point of
//! the globe's grid, with a short legend. The colours are the globe crate's
//! own pictures' (`isostate_globe::picture`) and the start page's map's
//! (`globeland::biome_colour`), so that a planet looks the same everywhere.

use isostate_globe::picture::{age_colour, boundary_colour, height_colour, plate_colour, riches_colour};
use isostate_globe::plates::Boundary;
use isostate_globe::rock::{Rich, Rock};
use isostate_globe::{Grid, Koppen};
use rayon::prelude::*;

use crate::globe::{self, DRY_IN_ICE_AGE, Globe, ICE_EVER, ICE_GLACIAL, ICE_NOW, LAKE, LAND, SALT_LAKE, SEA};

/// A layer of the globe.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Layer {
    /// The land as it looks from far off: what grows there by its climate,
    /// ice, lakes, the sea by its depth.
    Ground,
    /// Height against the sea, in an atlas's colours.
    Height,
    /// Köppen's classes of today's climate.
    Climate,
    /// The rock at the surface, on a geological map's colours.
    Rock,
    /// Coal or iron within a working's reach of the ground, as the game's
    /// mines find it (`Globe::grounds`): the globe crate's own riches are not
    /// what the game digs.
    Riches(Rich),
    /// Today's plates and the boundaries between them.
    Plates,
    /// The crust's age.
    Age,
    /// The ice today, and as far as it came in the ice ages.
    Ice,
}

impl Layer {
    /// The layers in the order their keys and buttons give them.
    pub const ALL: [Layer; 9] = [Layer::Ground, Layer::Height, Layer::Climate, Layer::Rock, Layer::Riches(Rich::Coal), Layer::Riches(Rich::Iron), Layer::Plates, Layer::Age, Layer::Ice];

    pub fn name(self) -> String {
        match self {
            Layer::Ground => "Ground".into(),
            Layer::Height => "Height".into(),
            Layer::Climate => "Climate".into(),
            Layer::Rock => "Rock".into(),
            Layer::Riches(Rich::Coal) => "Coal".into(),
            Layer::Riches(Rich::Iron) => "Iron".into(),
            Layer::Riches(r) => capital(r.name()),
            Layer::Plates => "Plates".into(),
            Layer::Age => "Crust age".into(),
            Layer::Ice => "Ice".into(),
        }
    }

    /// Whether it can be shown in the planet's past: only the height and the
    /// plates are kept era by era (the film).
    pub fn in_the_past(self) -> bool {
        matches!(self, Layer::Height | Layer::Plates)
    }

    /// The film falls back to height without changing the choice for today.
    pub(crate) fn shown(self, today: bool) -> Self {
        if today || self.in_the_past() { self } else { Layer::Height }
    }
}

/// The key ground a riches layer draws (`globe::GROUNDS`): coal and iron, the two the layers show.
fn ground_of(r: Rich) -> Option<usize> {
    match r {
        Rich::Coal => Some(globe::COAL),
        Rich::Iron => Some(globe::IRON),
        _ => None,
    }
}

pub fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
}

/// The sea by its depth, m (negative), in the atlas's blues.
pub fn sea(depth_m: f32) -> [u8; 3] {
    to_u8(height_colour(depth_m.min(-1.0) as f64))
}

const LAKE_BLUE: [u8; 3] = [96, 150, 196];
const SALT_WHITE: [u8; 3] = [226, 220, 196];
const ICE_WHITE: [u8; 3] = [236, 242, 248];

fn to_u8(c: [f64; 3]) -> [u8; 3] {
    [c[0].clamp(0.0, 255.0) as u8, c[1].clamp(0.0, 255.0) as u8, c[2].clamp(0.0, 255.0) as u8]
}

fn mix(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    let t = t.clamp(0.0, 1.0);
    [0, 1, 2].map(|k| (a[k] as f32 * (1.0 - t) + b[k] as f32 * t).round() as u8)
}

/// A rock's colour on a geological map, as the globe crate's geological map
/// has it (`picture::geology_colour`): sediment by the age it was laid, in
/// Earth's colours for that age, igneous and metamorphic rock by kind.
pub fn rock_colour(rock: u8, era: u8, eras: usize, era_myr: f64) -> [u8; 3] {
    use Rock::*;
    let Some(&r) = Rock::ALL.get(rock as usize) else { return [200, 200, 200] };
    let age = if era == 0 { 1.0e9 } else { (eras as f64 - era as f64 + 0.5) * era_myr };
    let base = age_colour(age);
    let blend = |b: [u8; 3], t: f32| mix(base, b, t);
    match r {
        Gneiss => [214, 128, 150],
        Granite => [232, 64, 78],
        Basalt => [150, 84, 70],
        Andesite => [160, 100, 40],
        Slate => [140, 140, 172],
        Schist => [168, 112, 182],
        Marble => [208, 196, 228],
        Quartzite => [196, 176, 150],
        Alluvium => [252, 250, 190],
        Till => [200, 204, 168],
        Moraine => [168, 150, 118],
        Outwash => [250, 210, 140],
        Loess => [232, 196, 96],
        CoalMeasures => blend([30, 30, 30], 0.35),
        Evaporite => blend([255, 255, 255], 0.55),
        Tillite => blend([128, 128, 128], 0.5),
        Limestone | Chalk => blend([150, 200, 240], 0.3),
        Sandstone | Shale | RedBeds => base,
    }
}

/// The colour of the ground where something grows by its climate: the
/// start page's map's colours (`globeland::biome_colour`).
pub fn ground_colour(koppen: u8) -> [u8; 3] {
    isostate_core::globeland::biome_colour(koppen)
}

/// The water drawn over a layer that does not colour it: the sea by its
/// depth, lakes blue, salt lakes pale.
fn water_colour(g: &Globe, v: usize) -> Option<[u8; 3]> {
    match g.water[v] {
        SEA => Some(sea(g.top_m[v] as f32)),
        LAKE => Some(LAKE_BLUE),
        SALT_LAKE => Some(SALT_WHITE),
        _ => None,
    }
}

/// The plates' and the crust's layers read their own grid.
struct PlateReader {
    grid: Grid,
}

impl PlateReader {
    fn cell(&self, g: &Globe, v: usize) -> usize {
        let n = g.n;
        let s = globe::side(n);
        let (f, rem) = (v / (s * s), v % (s * s));
        self.grid.cell_of(globe::vertex(n, f, rem % s, rem / s))
    }
}

/// The ground's colour at a point, blended between the four cells of the
/// climate's grid round it.
fn blended_ground(g: &Globe, climate: &Grid, v: usize) -> [u8; 3] {
    let n = g.n;
    let s = globe::side(n);
    let (f, rem) = (v / (s * s), v % (s * s));
    let (cells, w) = climate.stencil(globe::vertex(n, f, rem % s, rem / s));
    let mut c = [0f32; 3];
    for k in 0..4 {
        let col = ground_colour(g.climate[cells[k] as usize]);
        for (x, y) in c.iter_mut().zip(col) {
            *x += w[k] * y as f32;
        }
    }
    c.map(|x| x.round().clamp(0.0, 255.0) as u8)
}

/// Every point's colour in a layer, RGB.
pub fn colours(g: &Globe, layer: Layer) -> Vec<[u8; 3]> {
    let reader = matches!(layer, Layer::Plates | Layer::Age).then(|| PlateReader { grid: g.plates_grid() });
    let climate = g.climate_grid();
    (0..g.water.len())
        .into_par_iter()
        .map(|v| match layer {
            Layer::Ground => water_colour(g, v).unwrap_or_else(|| if g.ice[v] & ICE_NOW != 0 { ICE_WHITE } else { blended_ground(g, &climate, v) }),
            Layer::Height => match g.water[v] {
                LAND => {
                    if g.ice[v] & ICE_NOW != 0 {
                        ICE_WHITE
                    } else {
                        to_u8(height_colour(g.top_m[v].max(0) as f64))
                    }
                }
                _ => water_colour(g, v).unwrap_or([0, 0, 0]),
            },
            Layer::Climate => {
                let k = Koppen::ALL.get(g.koppen[v] as usize).map_or([128, 128, 128], |k| k.colour());
                // (the climate is the air's: over the sea it is drawn paler)
                if g.water[v] == SEA { mix(k, sea(g.top_m[v] as f32), 0.75) } else { k }
            }
            Layer::Rock => water_colour(g, v).unwrap_or_else(|| rock_colour(g.rock[v], g.rock_era[v], g.eras, g.era_myr)),
            Layer::Riches(r) => {
                let grade = ground_of(r).map_or(0, |k| g.grounds[v][k]);
                match water_colour(g, v) {
                    Some(c) => mix(c, [200, 200, 200], 0.5),
                    None if grade == 0 => [214, 210, 196],
                    None => mix([214, 210, 196], riches_colour(r), 0.35 + 0.65 * grade as f32 / 255.0),
                }
            }
            Layer::Plates => {
                let pr = reader.as_ref().expect("a plates' reader");
                let c = pr.cell(g, v);
                if let Some(b) = boundary_of(g.plates.boundary[c]).and_then(boundary_colour) {
                    return b;
                }
                plate_ground(g.plates.plate[c], g.water[v] == SEA, g.plates.kind[c] != 0)
            }
            Layer::Age => {
                let pr = reader.as_ref().expect("a plates' reader");
                let c = pr.cell(g, v);
                let a = age_colour(g.plates.age_myr[c] as f64);
                if g.water[v] == SEA { mix(a, [30, 50, 90], 0.25) } else { a }
            }
            Layer::Ice => {
                let i = g.ice[v];
                if i & ICE_NOW != 0 {
                    ICE_WHITE
                } else if g.water[v] == SEA {
                    if i & DRY_IN_ICE_AGE != 0 { [150, 140, 110] } else { sea(g.top_m[v] as f32) }
                } else if g.water[v] != LAND {
                    LAKE_BLUE
                } else if i & ICE_GLACIAL != 0 {
                    [150, 196, 232]
                } else if i & ICE_EVER != 0 {
                    [190, 214, 230]
                } else {
                    mix(ground_colour(g.koppen[v]), [200, 200, 200], 0.6)
                }
            }
        })
        .collect()
}

/// A boundary by its number (`Boundary as u8`).
pub fn boundary_of(b: u8) -> Option<Boundary> {
    Some(match b {
        1 => Boundary::Ridge,
        2 => Boundary::Rift,
        3 => Boundary::Subduction,
        4 => Boundary::Collision,
        5 => Boundary::Transform,
        _ => return None,
    })
}

/// A layer's legend: a colour and what it means, a few lines.
pub fn legend(g: &Globe, layer: Layer) -> Vec<([u8; 3], String)> {
    match layer {
        Layer::Ground => vec![
            (ground_colour(isostate_globe::Koppen::Af as u8), "rain forest".into()),
            (ground_colour(isostate_globe::Koppen::Aw as u8), "savanna".into()),
            (ground_colour(isostate_globe::Koppen::BWh as u8), "desert".into()),
            (ground_colour(isostate_globe::Koppen::BSk as u8), "steppe".into()),
            (ground_colour(isostate_globe::Koppen::Cfb as u8), "temperate woods".into()),
            (ground_colour(isostate_globe::Koppen::Dfc as u8), "northern forest".into()),
            (ground_colour(isostate_globe::Koppen::ET as u8), "tundra".into()),
            (ICE_WHITE, "ice".into()),
            (LAKE_BLUE, "lake".into()),
        ],
        Layer::Height => {
            // today's height draws ice and lakes over the land's colours
            let mut rows = height_legend();
            let any = |f: &dyn Fn(usize) -> bool| (0..g.water.len()).any(f);
            if any(&|v| g.water[v] == LAND && g.ice[v] & ICE_NOW != 0) {
                rows.push((ICE_WHITE, "Ice".into()));
            }
            if any(&|v| g.water[v] == LAKE) {
                rows.push((LAKE_BLUE, "Lake".into()));
            }
            if any(&|v| g.water[v] == SALT_LAKE) {
                rows.push((SALT_WHITE, "Salt lake".into()));
            }
            rows
        }
        Layer::Climate => {
            // the classes this planet has, most of its land first
            let mut count = [0usize; 30];
            for (v, &k) in g.koppen.iter().enumerate() {
                if g.water[v] != SEA && (k as usize) < 30 {
                    count[k as usize] += 1;
                }
            }
            let mut ks: Vec<usize> = (0..30).filter(|&k| count[k] > 0).collect();
            ks.sort_by(|a, b| count[*b].cmp(&count[*a]).then(a.cmp(b)));
            ks.into_iter().take(10).map(|k| (Koppen::ALL[k].colour(), format!("{} {}", Koppen::ALL[k].name(), koppen_words(Koppen::ALL[k])))).collect()
        }
        Layer::Rock => {
            let mut count = [0usize; 21];
            for (v, &r) in g.rock.iter().enumerate() {
                if g.water[v] == LAND && (r as usize) < 21 {
                    count[r as usize] += 1;
                }
            }
            let mut rs: Vec<usize> = (0..21).filter(|&r| count[r] > 0).collect();
            rs.sort_by(|a, b| count[*b].cmp(&count[*a]).then(a.cmp(b)));
            // (sediment's colour is its age's: each is shown at the era most of it was laid in here)
            rs.into_iter()
                .take(10)
                .map(|r| {
                    let mut eras = [0usize; 256];
                    for (v, &x) in g.rock.iter().enumerate() {
                        if x as usize == r && g.water[v] == LAND {
                            eras[g.rock_era[v] as usize] += 1;
                        }
                    }
                    let era = (0..256).max_by_key(|&e| (eras[e], usize::MAX - e)).unwrap_or(0) as u8;
                    (rock_colour(r as u8, era, g.eras, g.era_myr), Rock::ALL[r].name().to_string())
                })
                .collect()
        }
        Layer::Riches(r) => vec![
            (riches_colour(r), format!("{} near the surface", r.name())),
            (mix([214, 210, 196], riches_colour(r), 0.5), "some".into()),
            ([214, 210, 196], "none a mine reaches".into()),
        ],
        Layer::Plates => vec![
            (boundary_colour(Boundary::Ridge).unwrap_or_default(), "ridge: sea floor parting".into()),
            (boundary_colour(Boundary::Rift).unwrap_or_default(), "rift: a continent parting".into()),
            (boundary_colour(Boundary::Subduction).unwrap_or_default(), "subduction: one plate under another".into()),
            (boundary_colour(Boundary::Collision).unwrap_or_default(), "collision: continents meeting".into()),
            (boundary_colour(Boundary::Transform).unwrap_or_default(), "transform: sliding past".into()),
            (plate_ground(0, false, true), "a plate's land".into()),
            (plate_ground(0, true, true), "its continental shelf".into()),
            (plate_ground(0, true, false), "its ocean floor".into()),
        ],
        Layer::Age => {
            // a row for each of the colours' bands this planet's crust has, youngest first
            let mut seen = [false; AGE_BANDS.len() + 1];
            for &a in &g.plates.age_myr {
                seen[age_band(a as f64)] = true;
            }
            (0..seen.len()).filter(|&k| seen[k]).map(|k| (age_colour(age_band_from(k)), age_band_words(k))).collect()
        }
        Layer::Ice => vec![
            (ICE_WHITE, "ice today".into()),
            ([150, 196, 232], "ice at the last ice age's height".into()),
            ([190, 214, 230], "ice in an earlier ice age".into()),
            ([150, 140, 110], "dry land then, sea now".into()),
        ],
    }
}

/// The upper ends of `age_colour`'s bands, in Myr: Earth's periods, as the
/// globe's geological colours have them (a test holds the two together).
const AGE_BANDS: [f64; 13] = [2.6, 23.0, 66.0, 100.5, 145.0, 201.0, 252.0, 299.0, 359.0, 419.0, 444.0, 485.0, 539.0];

/// The band of `AGE_BANDS` an age falls in: 0 the youngest, 13 older than the last end.
fn age_band(myr: f64) -> usize {
    AGE_BANDS.iter().position(|&e| myr < e).unwrap_or(AGE_BANDS.len())
}

/// The youngest age in band `k`.
fn age_band_from(k: usize) -> f64 {
    if k == 0 { 0.0 } else { AGE_BANDS[k - 1] }
}

/// A band's row in the legend: "<2.6 Myr", "145–201 Myr", "539+ Myr".
fn age_band_words(k: usize) -> String {
    let edge = |e: f64| if e < 10.0 { format!("{e}") } else { format!("{}", e as i64) };
    match k {
        0 => format!("<{} Myr", edge(AGE_BANDS[0])),
        k if k >= AGE_BANDS.len() => format!("{}+ Myr", edge(AGE_BANDS[AGE_BANDS.len() - 1])),
        k => format!("{}\u{2013}{} Myr", edge(AGE_BANDS[k - 1]), edge(AGE_BANDS[k])),
    }
}

/// A whole number with its thousands marked: "1,500".
pub fn thousands(x: f64) -> String {
    let n = x.round() as i64;
    let digits = n.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, d) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(d);
    }
    if n < 0 { format!("-{out}") } else { out }
}

/// A Köppen class in a few words.
pub fn koppen_words(k: Koppen) -> &'static str {
    use Koppen::*;
    match k {
        Af => "rain forest",
        Am => "monsoon",
        Aw => "savanna",
        BWh => "hot desert",
        BWk => "cold desert",
        BSh => "hot steppe",
        BSk => "cold steppe",
        Csa | Csb | Csc => "dry summer",
        Cwa | Cwb | Cwc => "dry winter",
        Cfa => "humid, hot summer",
        Cfb => "oceanic",
        Cfc => "cool oceanic",
        Dsa | Dsb | Dsc | Dsd => "cold, dry summer",
        Dwa | Dwb | Dwc | Dwd => "cold, dry winter",
        Dfa | Dfb => "cold winters",
        Dfc | Dfd => "northern forest",
        ET => "tundra",
        EF => "ice",
    }
}

/// A plate's colour over its land, its continental shelf and its ocean floor:
/// the plate's own colour on land, sunk into the sea's blue offshore, the
/// deep floor the darker.
pub fn plate_ground(plate: u16, sea: bool, continent: bool) -> [u8; 3] {
    let base = to_u8(plate_colour(plate));
    match (sea, continent) {
        (false, _) => mix(base, [70, 55, 40], 0.12),
        (true, true) => mix(base, [70, 120, 170], 0.45),
        (true, false) => mix(base, [30, 55, 110], 0.62),
    }
}

/// The film's colour of a cell: its height against that era's sea, or its plate.
pub fn film_colour(height_m: f32, plate: u16, plates: bool) -> [u8; 3] {
    if plates {
        plate_ground(plate, height_m < 0.0, height_m > -1500.0)
    } else {
        to_u8(height_colour(height_m as f64))
    }
}

/// The film's legend, each row with its swatches. The film has no boundaries or crust types:
/// each plate has a colour of its own, three shown side by side, and a shade for its depth.
pub(crate) fn film_legend(layer: Layer) -> Vec<(Vec<[u8; 3]>, String)> {
    if layer == Layer::Plates {
        let plates = |h: f32| (0..3).map(|p| film_colour(h, p, true)).collect::<Vec<_>>();
        return vec![
            (plates(0.0), "Land, by plate".into()),
            (plates(-1.0), "Sea under 1,500 m".into()),
            (plates(-1500.0), "Sea 1,500 m or deeper".into()),
        ];
    }
    height_legend().into_iter().map(|(c, w)| (vec![c], w)).collect()
}

fn height_legend() -> Vec<([u8; 3], String)> {
    [-4000.0, -1000.0, 0.0, 300.0, 800.0, 1600.0, 2800.0, 4000.0]
        .iter()
        .map(|&h| (to_u8(height_colour(h)), if h < 0.0 { format!("{} m deep", thousands(-h)) } else { format!("{} m", thousands(h)) }))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn film_layers_and_plate_depths_match_the_map() {
        for layer in Layer::ALL {
            assert_eq!(layer.shown(true), layer);
            assert_eq!(layer.shown(false), if layer == Layer::Plates { Layer::Plates } else { Layer::Height });
        }
        let rows = film_legend(Layer::Plates);
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[1].0[0], film_colour(-1499.0, 0, true));
        assert_ne!(rows[1].0, rows[2].0);
        // a colour for each plate in a row, a shade for each depth down a column
        assert!(rows.iter().all(|r| r.0.len() == 3 && r.0[0] != r.0[1] && r.0[1] != r.0[2]), "{rows:?}");
        assert_eq!(height_legend()[0].1, "4,000 m deep");
    }

    /// The crust's legend has a row for each colour `age_colour` draws: its bands' ends are the
    /// colours' own, each row's colour is its whole band's, and each says its band as a range.
    #[test]
    fn the_crust_ages_legend_has_a_row_for_every_colour() {
        for (k, &end) in AGE_BANDS.iter().enumerate() {
            let from = age_band_from(k);
            assert_ne!(age_colour(end - 0.01), age_colour(end), "a colour changes at {end} Myr");
            for t in [0.0, 0.3, 0.7, 0.99] {
                assert_eq!(age_colour(from + t * (end - from)), age_colour(from), "band {k} is one colour");
            }
            assert_eq!(age_band(from), k);
        }
        assert_eq!(age_colour(age_band_from(AGE_BANDS.len())), age_colour(5_000.0));
        let words: Vec<String> = (0..=AGE_BANDS.len()).map(age_band_words).collect();
        assert_eq!((words[0].as_str(), words[3].as_str(), words[5].as_str(), words[13].as_str()), ("<2.6 Myr", "66\u{2013}100 Myr", "145\u{2013}201 Myr", "539+ Myr"));
        assert_eq!(age_band(150.0), 5, "a floor of 150 Myr is in the row 145\u{2013}201");
        assert_eq!((thousands(1500.0), thousands(350.0), thousands(-4000.0), thousands(1_234_567.0)), ("1,500".to_string(), "350".to_string(), "-4,000".to_string(), "1,234,567".to_string()));
    }
}
