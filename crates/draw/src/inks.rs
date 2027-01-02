//! What every ink looks like: one small set of warm, light colours for the whole game
//! (design page 16, "A toy diorama"), and how it goes with the year, a drought and snow.
//!
//! The colours are written here as they look on level ground in full sun. The light is set
//! ([`crate::sun`]) so that this is what comes out, and a map view that colours the ground
//! shows the colour that stands in its key.
//!
//! Only what lives changes with the year, and only a little: `scene` has already chosen
//! between green and ripe, or between leaf and autumn. A desert and a northern shore keep
//! the same inks, which is how a picture of either is seen to belong to the same game.

use bytemuck::{Pod, Zeroable};
use kit::{Dye, Ink};
use scene::GroundInk;

pub(crate) const GROUND_INKS: usize = 64;
pub(crate) const PIECE_INKS: usize = 56;

/// Winter, spring, summer, autumn; in a drought; how well snow lies on it; and for pieces
/// how it takes the light: below nought it glows, above it gleams. Of ground it is how deep the
/// rows of a field are seen in it.
struct Shades { year: [u32; 4], dry: u32, snow: f32, light: f32 }

const fn plain(ink: u32) -> Shades { Shades { year: [ink; 4], dry: ink, snow: 1.0, light: 0.0 } }
const fn bare(ink: u32, snow: f32) -> Shades { Shades { year: [ink; 4], dry: ink, snow, light: 0.0 } }
const fn alive(winter: u32, spring: u32, summer: u32, autumn: u32, dry: u32) -> Shades {
    Shades { year: [winter, spring, summer, autumn], dry, snow: 1.0, light: 0.0 }
}
const fn rows(of: Shades, deep: f32) -> Shades { Shades { light: deep, ..of } }
const fn gleams(ink: u32, light: f32) -> Shades { Shades { year: [ink; 4], dry: ink, snow: 0.4, light } }
const fn glows(ink: u32, light: f32) -> Shades { Shades { year: [ink; 4], dry: ink, snow: 0.0, light: -light } }

fn ground(ink: GroundInk) -> Shades {
    use GroundInk::*;
    match ink {
        // Wild and grazed land: a few soft tints that lie next to one another quietly.
        Grass => alive(0xA8B878, 0xA3CB72, 0x9CC56C, 0xAFBF70, 0xD9C983),
        DryGrass => alive(0xCDBB83, 0xCFC981, 0xDCCB87, 0xD6C07C, 0xE0CB8E),
        Heath => alive(0xA39A72, 0xA5A874, 0xA9A674, 0xAC9079, 0xB8A77C),
        ForestFloor => alive(0x86835C, 0x7F8F58, 0x7B8A55, 0x968558, 0x9C8C60),
        Tundra => alive(0xB3AF95, 0xAFB48C, 0xA9B283, 0xB9A37C, 0xBDB18D),
        Sand => bare(0xE9D7A9, 1.0),
        RedEarth => bare(0xCF9468, 1.0),
        Mud => bare(0x9A7F60, 0.9),
        Scree => bare(0xBDB4A2, 0.85),
        Salt => bare(0xF0EBDF, 1.0),
        // Fields. They keep their shapes in every climate and take their colours from it.
        Ploughed => rows(bare(0xB98C6B, 0.95), 0.085),
        Sown => rows(bare(0xC4A27C, 0.95), 0.05),
        Green => rows(alive(0x92B468, 0x86BE60, 0x84BA5E, 0x97B264, 0xB8BC74), 0.045),
        Ripe => rows(bare(0xE2C062, 1.0), 0.05),
        Stubble => rows(bare(0xE3D3A0, 1.0), 0.075),
        // More weeks of a field. Weeds and thin grass on ground at rest; corn that lets the soil through
        // and corn that begins to turn; dark leaves in rows; and hay.
        Furrow => rows(bare(0x93694D, 0.85), 0.13),
        Fallow => alive(0xB9AC83, 0xB4B27E, 0xBCB781, 0xC0B181, 0xD0BF8A),
        Blades => rows(alive(0x9DB565, 0x9AC567, 0x97C565, 0xA3B768, 0xBDBB74), 0.11),
        Turning => rows(bare(0xC6CA6C, 1.0), 0.045),
        Roots => rows(alive(0x8CA765, 0x7FAE5B, 0x78A856, 0x8FA35C, 0xA5A867), 0.14),
        Bloom => rows(bare(0x9FB4D6, 1.0), 0.03),
        Clover => alive(0x9DB26F, 0x8FC069, 0x94BC72, 0xA2B26F, 0xBDB87A),
        Paddy => bare(0x8FBFA6, 0.8),
        Cotton => rows(bare(0xD9D8BE, 1.0), 0.1),
        HayGrass => alive(0x9DB676, 0xA2C76C, 0xAEC26A, 0xAABB6E, 0xC7BE77),
        Swath => rows(bare(0xCFCB82, 1.0), 0.17),
        Mown => rows(alive(0xB0BA7A, 0xB5CB7B, 0xBBCB7C, 0xB4BD78, 0xCFC582), 0.04),
        Meadow => alive(0x9DB676, 0x97CB6C, 0x92C567, 0xA0BA6E, 0xC4BF7A),
        Garden => alive(0x95AC6A, 0x86C05E, 0x7FB858, 0x98AE61, 0xB2B26E),
        Yard => bare(0xD5C6A7, 0.95),
        // Where people walk and drive the snow is trodden down in tracks, the more of them the more go there.
        Paving => bare(0xDDCFB5, 0.62),
        Dirt => bare(0xE4D0A3, 0.72),
        Gravel => bare(0xC9BDA6, 0.60),
        // A road that is used does not stay white.
        Tar => bare(0x96959A, 0.2),
        Ballast => bare(0x756A60, 0.4),
        Rock1 => bare(0xCBBDB0, 0.7),
        Rock2 => bare(0x6F6A6B, 0.7),
        Rock3 => bare(0x9A958B, 0.7),
        Rock4 => bare(0x7E8896, 0.7),
        Rock5 => bare(0xE6DFCD, 0.8),
        Rock6 => bare(0xD8B87D, 0.75),
        Rock7 => bare(0xBC7A5C, 0.7),
        Beach => bare(0xF0E2BC, 0.7),
        SeaBed => bare(0xCFC9A2, 0.0),
        Shallow => bare(0x8FD0D8, 0.0),
        Deep => bare(0x4A7FA6, 0.0),
        River => bare(0x79B7D2, 0.0),
        Lake => bare(0x58A6C4, 0.0),
        Ice => bare(0xE4EEF2, 1.0),
        HedgeFoot => alive(0x8A8F5C, 0x74994F, 0x6E934B, 0x8C9356, 0x9E9A63),
        Masonry => bare(0xCBC1AC, 0.7),
        Concrete => bare(0xC3BEB3, 0.7),
        Spoil => alive(0x9C9478, 0x979C74, 0x92996F, 0xA2946F, 0xAC9F7A),
        // On the face of a cut, where no season comes: each unlike the rocks round it.
        Coal => bare(0x3E3A39, 0.0),
        OreRust => bare(0xA8573B, 0.0),
        OreGold => bare(0xD9A63C, 0.0),
        OreGreen => bare(0x5E9A74, 0.0),
        OreGrey => bare(0x5C7089, 0.0),
        // Ground too wet to farm: rushes and lush grass, with the water between them.
        Roofs => bare(0xC67A60, 0.8),
        Town => bare(0xBDB2A2, 0.55),
        TownGreen => alive(0xADB48C, 0xA8BE84, 0xA4BB80, 0xAFB688, 0xC1B98E),
        Woods => alive(0x5C6B4C, 0x5F7C4E, 0x5C774B, 0x77754C, 0x75754F),
        Marsh => alive(0x9AA473, 0x93B26F, 0x8DAE6A, 0xA3A56A, 0xB1A871),
        // Old ice, pressed until it is blue. The snow of the year lies on it as on any other ground.
        Glacier => bare(0xC3DCE6, 1.0),
    }
}

fn piece(ink: Ink) -> Shades {
    use Ink::*;
    match ink {
        Plaster => plain(0xEBDCB8),
        Limewash => plain(0xF4ECD9),
        RedBrick => plain(0xB9543F),
        YellowBrick => plain(0xDCBB7C),
        DarkBrick => plain(0x8C4A3C),
        GreyStone => plain(0xACA99F),
        PaleStone => plain(0xDFD2B6),
        Timber => plain(0xAC8153),
        DarkTimber => plain(0x634938),
        Thatch => plain(0xD0AE68),
        RedTile => plain(0xE26E4E),
        Slate => plain(0x626F90),
        Tin => gleams(0xAFBBBF, 0.25),
        Rust => bare(0xB0683F, 0.8),
        Iron => gleams(0x5B5D64, 0.15),
        Steel => gleams(0x99A5AF, 0.35),
        Glass => gleams(0x5E7E93, 0.6),
        LitGlass => glows(0xFFD98C, 1.0),
        Concrete => plain(0xC3BEB3),
        Tar => bare(0x65646A, 0.8),
        Paint1 => plain(0x3F8791),
        Paint2 => plain(0xCB5440),
        Paint3 => plain(0xE6B94F),
        Leaf => alive(0x7E9A52, 0x74BA52, 0x64AC4A, 0x86A64A, 0x9FA856),
        DarkLeaf => alive(0x466B45, 0x4A8447, 0x427943, 0x567A43, 0x6B7F49),
        PaleLeaf => alive(0xA0AD79, 0xAEC683, 0xA5BA7B, 0xB0B376, 0xBDB981),
        Needle => alive(0x33604F, 0x3A6F58, 0x366953, 0x37654F, 0x4B6B52),
        Blossom => plain(0xF3CDD2),
        Bark => bare(0x74503E, 0.3),
        Straw => plain(0xE6C872),
        Grain => plain(0xDFB95A),
        Grass => alive(0x9DB56C, 0x95CA62, 0x8CC25B, 0x9FB964, 0xC9C178),
        DryGrass => plain(0xD9C680),
        Mud => plain(0x8E6F50),
        Sand => plain(0xE8D3A0),
        Gravel => plain(0xC2B7A4),
        Coal => bare(0x3B3837, 0.7),
        Ore => bare(0x944F42, 0.7),
        Snow => plain(0xF4F7FA),
        Water => gleams(0x72B7D0, 0.5),
        Smoke => bare(0x97928F, 0.0),
        Steam => bare(0xF3F2EF, 0.0),
        Hide => bare(0xA97449, 0.0),
        WhiteHide => bare(0xF1E9DA, 0.0),
        DarkHide => bare(0x53402F, 0.0),
        Cloth1 => bare(0x44639B, 0.0),
        Cloth2 => bare(0xBC4F42, 0.0),
        Cloth3 => bare(0xDCB870, 0.0),
        Glow => glows(0xFFC46B, 1.0),
        Panel => gleams(0x34466B, 0.6),
        Russet => plain(0xB9683F),
        Amber => plain(0xD59A4C),
        Dust => bare(0xEBDDBE, 0.0),
    }
}

const GROUND: [GroundInk; 64] = {
    use GroundInk::*;
    [
        Grass, DryGrass, Heath, ForestFloor, Tundra, Sand, RedEarth, Mud, Scree, Salt, Ploughed, Sown, Green, Ripe, Stubble, Meadow, Garden,
        Yard, Paving, Dirt, Gravel, Tar, Ballast, Rock1, Rock2, Rock3, Rock4, Rock5, Rock6, Rock7, Beach, SeaBed, Shallow, Deep, River, Lake,
        Ice, HedgeFoot, Masonry, Concrete, Spoil, Coal, OreRust, OreGold, OreGreen, OreGrey, Marsh, Roofs,
        Town, Woods, TownGreen,
        Furrow, Fallow, Blades, Turning, Roots, Bloom, Clover, Paddy, Cotton, HayGrass, Swath, Mown, Glacier,
    ]
};
const PIECES: [Ink; 53] = {
    use Ink::*;
    [
        Plaster, Limewash, RedBrick, YellowBrick, DarkBrick, GreyStone, PaleStone, Timber, DarkTimber, Thatch, RedTile, Slate, Tin, Rust, Iron,
        Steel, Glass, LitGlass, Concrete, Tar, Paint1, Paint2, Paint3, Leaf, DarkLeaf, PaleLeaf, Needle, Blossom, Bark, Straw, Grain, Grass,
        DryGrass, Mud, Sand, Gravel, Coal, Ore, Snow, Water, Smoke, Steam, Hide, WhiteHide, DarkHide, Cloth1, Cloth2, Cloth3, Glow, Panel, Russet,
        Amber, Dust,
    ]
};

/// One ink as the card gets it: as it is now, and how snow lies on it; as it is in a
/// drought, and how it takes the light.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
pub(crate) struct InkRow { now: [f32; 4], dry: [f32; 4] }

/// First the inks of the ground, then those of the pieces, as `common.wgsl` reads them.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Palette { rows: Vec<InkRow> }

impl Palette {
    /// `season` is the share of the year gone as this place has it, already turned round in
    /// the south. `strong` is how far apart summer and winter are here, 0 to 1.
    pub fn of(season: f32, strong: f32) -> Palette {
        let mut rows = vec![InkRow::default(); GROUND_INKS + PIECE_INKS];
        for ink in GROUND { rows[ink as usize] = row(&ground(ink), season, strong); }
        for ink in PIECES { rows[GROUND_INKS + ink as usize] = row(&piece(ink), season, strong); }
        rows[GROUND_INKS + TURN_OF_LEAVES] = turn_of_leaves(season, strong);
        Palette { rows }
    }
    pub fn bytes(&self) -> &[u8] { bytemuck::cast_slice(&self.rows) }
    pub const BYTES: u64 = ((GROUND_INKS + PIECE_INKS) * 32) as u64;
}

/// Behind the inks of the pieces: toward which green a leaf leans that has a colour of its own, now
/// and in a drought, and how far. It goes with the leaves of the small set, but by its hue only. A
/// pale leaf that was made as many times redder as a dark one would be pink.
const TURN_OF_LEAVES: usize = 53;
fn turn_of_leaves(season: f32, strong: f32) -> InkRow {
    let leaf = piece(Ink::Leaf);
    let (now, summer) = (row(&leaf, season, strong), linear(leaf.year[2]));
    let off: f32 = (0..3).map(|i| (now.now[i] - summer[i]).abs()).sum::<f32>() / summer.iter().sum::<f32>();
    let [r, g, b, _] = now.now;
    let [x, y, z, _] = now.dry;
    InkRow { now: [r, g, b, (off * 1.4).min(0.55)], dry: [x, y, z, 0.6] }
}

fn row(s: &Shades, season: f32, strong: f32) -> InkRow {
    // The middles of winter, spring, summer and autumn lie a quarter apart, and winter's in
    // the middle of January. Between them one ink runs over into the next.
    let at = (season - 0.04).rem_euclid(1.0) * 4.0;
    let (k, t) = ((at as usize) % 4, at.fract());
    let t = t * t * (3.0 - 2.0 * t);
    let (a, b, summer, dry) = (linear(s.year[k]), linear(s.year[(k + 1) % 4]), linear(s.year[2]), linear(s.dry));
    let now: [f32; 3] = std::array::from_fn(|i| {
        let year = a[i] + (b[i] - a[i]) * t;
        summer[i] + (year - summer[i]) * strong
    });
    InkRow { now: [now[0], now[1], now[2], s.snow], dry: [dry[0], dry[1], dry[2], s.light] }
}

/// From a colour as it is written on a page to amounts of light, which can be added up.
pub(crate) fn linear(hex: u32) -> [f32; 3] {
    [16, 8, 0].map(|by| light(((hex >> by) & 0xFF) as f32 / 255.0))
}
pub(crate) fn light(c: f32) -> f32 {
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}
pub(crate) fn linear_colour(c: [f32; 4]) -> [f32; 4] {
    [light(c[0].clamp(0.0, 1.0)), light(c[1].clamp(0.0, 1.0)), light(c[2].clamp(0.0, 1.0)), c[3].clamp(0.0, 1.0)]
}

/// The ink of an ink of the kit on its own, for smoke and for lamps.
pub(crate) fn of_piece(ink: Ink) -> [f32; 3] { linear(piece(ink).year[2]) }

/// The same as it is written on a page.
pub(crate) fn on_a_page(dye: Dye) -> [f32; 3] {
    match dye {
        Dye::Ink(ink) => [16, 8, 0].map(|by| ((piece(ink).year[2] >> by) & 0xFF) as f32 / 255.0),
        Dye::Own(colour, _) => colour.map(|c| c as f32 / 255.0),
    }
}
