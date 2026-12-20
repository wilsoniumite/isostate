//! What lives where: the catalogue of living things (`assets/living.toml`)
//! and the rule that reads a place's climate and says which of them live
//! there (Lexi, 4 December 2026: a head start on the flora and fauna of
//! Stella's globe, "modular enough to easily be slotted into what she's
//! designing").
//!
//! It knows nothing of the globe, the core or the island. A climate is twelve
//! months of mean temperature (°C) and rain (mm) at a latitude, which is what
//! the globe keeps for every spot of the planet (`isostate-globe`'s
//! climate.rs); from them `Climate::of` works out what a plant asks about,
//! and `Catalogue::living_on` says, plant by plant, what share of the ground's
//! slots it takes there. The showcase's land of biomes is its first reader
//! (showcase/biomes.rs); reading the globe is handing it a spot's months.
//!
//! The wild animals are kept the same way (Lexi, 4 December 2026: "Add foxes, moose, and deer"):
//! each says what climate it lives in, as a plant does, how many live to a square kilometre
//! where they are most at home, which kinds of ground are their home in summer and in winter,
//! and how many keep together. The showcase's Örnsköldsvik is their first reader
//! (showcase/wilds.rs `animals`).
//!
//! The biome of a place is worked out by the globe's own rule
//! (`biome_of`, the same as `isostate_globe::climate::classify` and
//! `Biome::of`), kept here so that the viewer needs nothing of that crate
//! until the globe is played; its test holds each place of the catalogue to
//! the biome it stands for.
//!
//! A plant or an animal may name the parts of the world it lives in (`Realm`), and a place its own:
//! the same months grow the oak and the ash at Coalbrookdale and the tulip tree and the hickory at
//! Pittsburgh.
//!
//! A plant that would be fewer than one in twenty of what grows on a kind of ground is left out of
//! that ground (`RARE`), and an animal of which fewer than one would live to every ten square
//! kilometres of a place's land is left out of the place (`SCARCE`), for now (Lexi, 7 December
//! 2026): the catalogue keeps it, and says which a kind of ground or a place keeps
//! (`Catalogue::common_plants`, `Catalogue::common_animals`).

use isostate_gen::flora::Form;
use serde::Deserialize;

/// The catalogue the game has built in.
pub const STANDARD: &str = include_str!("../assets/living.toml");

/// A catalogue's text with these plants' rows saying `in = "woods"` and no other plant's row
/// saying it or `in = "shade"`, each named row found once: the tests' woods' floor, whatever the
/// catalogue's own rows say (`&[]`: none on it). Its line ends are made `\n` first, as `with_line`'s are.
#[cfg(test)]
pub fn on_the_woods_floor(text: &str, names: &[&str]) -> String {
    let text = text.replace("\r\n", "\n");
    let mut parts = text.split("[[plant]]\n");
    let mut out = parts.next().unwrap_or_default().to_string();
    let mut found = vec![0; names.len()];
    for part in parts {
        // (a row's own lines run to the first blank line, note or table after it)
        let end: usize = part.split_inclusive('\n').take_while(|l| !(l.trim().is_empty() || l.starts_with('#') || l.starts_with('['))).map(str::len).sum();
        let (row, rest) = part.split_at(end);
        let mut row = row.replace("in = \"woods\"\n", "").replace("in = \"shade\"\n", "");
        if let Some(i) = names.iter().position(|n| row.starts_with(&format!("name = \"{n}\"\n"))) {
            found[i] += 1;
            row.push_str("in = \"woods\"\n");
        }
        out.push_str("[[plant]]\n");
        out.push_str(&row);
        out.push_str(rest);
    }
    assert!(found.iter().all(|&n| n == 1), "{names:?}: {found:?}");
    out
}

/// A catalogue's text with this line added to these plants' rows, each row found once. Its line
/// ends are made `\n` first: a Windows checkout gives the built-in catalogue `\r\n`.
#[cfg(test)]
pub fn with_line<'a>(text: &str, names: impl IntoIterator<Item = &'a str>, line: &str) -> String {
    names.into_iter().fold(text.replace("\r\n", "\n"), |t, name| {
        let row = format!("[[plant]]\nname = \"{name}\"\n");
        assert_eq!(t.matches(&row).count(), 1, "the plant \"{name}\"");
        t.replace(&row, &format!("{row}{line}\n"))
    })
}

/// A place between two others, the tests' (the land between them): their months and their
/// latitude `t` of the way from `a`'s to `b`'s, none of their tides, their rivers' rises, their
/// hardpan or their shaded slopes, and the rest `a`'s.
#[cfg(test)]
pub fn between(a: &Place, b: &Place, t: f32) -> Place {
    let mix = |x: &[f32; 12], y: &[f32; 12]| std::array::from_fn::<f32, 12, _>(|m| x[m] + (y[m] - x[m]) * t);
    Place { temperature: mix(&a.temperature, &b.temperature), rain: mix(&a.rain, &b.rain), latitude: a.latitude + (b.latitude - a.latitude) * t, tides: false, rises: None, hardpan: None, shaded: None, ..a.clone() }
}

/// The one of `shares` a number of its own (`coin`, 0 to 1) falls to, each for as many of the
/// numbers as its share, in turn, and the last for any left over (`Leaves::tree`): none of none.
pub fn by_share<T>(shares: &[(T, f32)], coin: f32) -> Option<&T> {
    let mut left = coin;
    shares
        .iter()
        .find(|&(_, share)| {
            left -= share;
            left < 0.0
        })
        .or(shares.last())
        .map(|(it, _)| it)
}

/// What a list of pairs holds for `key`, first adding it with `new()` if it holds nothing for it:
/// a list kept in the order its keys came, as the trees' years are and the stores their roots
/// reach.
pub fn entry<K: PartialEq, V>(list: &mut Vec<(K, V)>, key: K, new: impl FnOnce() -> V) -> &mut V {
    let k = list.iter().position(|(k, _)| *k == key).unwrap_or_else(|| {
        list.push((key, new()));
        list.len() - 1
    });
    &mut list[k].1
}

/// The globe's ten biomes for drawing (`isostate_globe::climate::Biome`), in its order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Biome {
    Rainforest,
    Savanna,
    HotDesert,
    ColdDesert,
    Steppe,
    MediterraneanScrub,
    TemperateForest,
    BorealForest,
    Tundra,
    Ice,
}

impl Biome {
    pub const ALL: [Biome; 10] = [
        Biome::Rainforest,
        Biome::Savanna,
        Biome::HotDesert,
        Biome::ColdDesert,
        Biome::Steppe,
        Biome::MediterraneanScrub,
        Biome::TemperateForest,
        Biome::BorealForest,
        Biome::Tundra,
        Biome::Ice,
    ];

    /// Its name, as the globe has it.
    pub fn name(self) -> &'static str {
        match self {
            Biome::Rainforest => "rainforest",
            Biome::Savanna => "savanna",
            Biome::HotDesert => "hot desert",
            Biome::ColdDesert => "cold desert",
            Biome::Steppe => "steppe",
            Biome::MediterraneanScrub => "mediterranean scrub",
            Biome::TemperateForest => "temperate forest",
            Biome::BorealForest => "boreal forest",
            Biome::Tundra => "tundra",
            Biome::Ice => "ice",
        }
    }

    pub fn named(name: &str) -> Option<Biome> {
        Biome::ALL.into_iter().find(|b| b.name() == name)
    }

    pub fn index(self) -> usize {
        self as usize
    }

    /// Its name as a heading: "Mediterranean scrub".
    pub fn title(self) -> String {
        let n = self.name();
        let mut c = n.chars();
        c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
    }
}

/// The kind of ground a spot is, by the lie of the land: what a plant of the same climate grows
/// on or not (the Scots pine on the dry rock where the spruce cannot; the grey alder on the
/// shore). The ground is read from the land's shape (sites.rs); a district of the land of biomes
/// grows its plants as on `Fresh`, the ordinary ground a climate's plants are told by.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Site {
    /// bare rock and thin soil: summits, crags, the rock the waves washed clean
    Rock,
    /// dry ground: steep slopes, crests, gravel and sand
    Dry,
    /// ordinary ground, neither dry nor wet: most of a slope's moraine
    Fresh,
    /// moist ground: hollows, the foot of a slope, beside streams
    Moist,
    /// wet ground: mire and fen, peat
    Wet,
    /// the shore of the sea, a lake or a river
    Shore,
}

/// What covers the ground, each with a colour as it grows and one as it rests (the look file's
/// `[ground_cover]`, by this one's name): the ground of a spot is worked out from its conditions
/// (its months, its height, its kind of ground, its rock and the plants that stand there) as a
/// share of each (`Catalogue::covering`), and never from what biome or what sort of place it is
/// (Lexi, 7 December 2026: "Surely it should be conditions -> ground rather than conditions ->
/// biome -> ground?"). A new place is its months and its rock; nothing of it is painted by hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Cover {
    /// the grass of a land that is wet the year round: green, and dull through the cold
    Meadow,
    /// the grass of a land with a dry season: green in the rains, and straw
    DryGrass,
    /// the cold's sedge and grass, the tundra's and the fell's
    Tundra,
    /// a broadleaf wood's floor: its herbs in leaf, its fallen leaves out of it
    Woodland,
    /// an evergreen broadleaf forest's floor, dulled where it has a dry season to shed in
    Forest,
    /// a conifer wood's floor: moss and bilberry, and its needles
    Moss,
    /// the lichen, heather and crowberry of poor dry ground in the cold, and the tundra's
    /// dwarf shrubs
    Heath,
    /// a cold land's mire: sedge and sphagnum, orange out of the summer
    Mire,
    /// a warmer land's fen: reeds, sedge and wet grass
    Fen,
    /// damp ground's darker growth: the hollows' ferns and dark moss
    Damp,
    /// bare earth: of a cold dry land, a hot dry one, a temperate one, and a hot wet one, which
    /// the weather has worked red
    EarthGrey,
    EarthPale,
    EarthBrown,
    EarthRed,
    /// the ice of a land that never thaws
    Ice,
    /// the bare rock, in its own colour (the place's `rock`), and the wind's sand on the dry ground
    /// that stands on it (Doñana's dunes)
    Rock,
    /// the grey mud the tides cover and leave twice a day: the open ground of a tidal place's
    /// shore and wet ground (`Place::tides`), and the mangroves' floor (`Habit::Mangrove`)
    Mud,
    /// a reed bed's own, where the reeds and the cattails stand (`bed`): their culms green
    /// through the summer, and their dead stems standing pale as straw through the winter
    Reeds,
    /// a salt marsh's glassworts, where they stand (`bed`): their shoots a fresh yellow-green
    /// through the summer, and crimson out of it
    Glasswort,
}

impl Cover {
    pub const ALL: [Cover; COVERS] = [
        Cover::Meadow,
        Cover::DryGrass,
        Cover::Tundra,
        Cover::Woodland,
        Cover::Forest,
        Cover::Moss,
        Cover::Heath,
        Cover::Mire,
        Cover::Fen,
        Cover::Damp,
        Cover::EarthGrey,
        Cover::EarthPale,
        Cover::EarthBrown,
        Cover::EarthRed,
        Cover::Ice,
        Cover::Rock,
        Cover::Mud,
        Cover::Reeds,
        Cover::Glasswort,
    ];

    pub fn index(self) -> usize {
        self as usize
    }

    /// Its name, as the look file's `[ground_cover]` has it (`look::GroundCover::of`).
    pub fn name(self) -> &'static str {
        match self {
            Cover::Meadow => "meadow",
            Cover::DryGrass => "dry grass",
            Cover::Tundra => "tundra",
            Cover::Woodland => "woodland",
            Cover::Forest => "forest",
            Cover::Moss => "moss",
            Cover::Heath => "heath",
            Cover::Mire => "mire",
            Cover::Fen => "fen",
            Cover::Damp => "damp",
            Cover::EarthGrey => "grey earth",
            Cover::EarthPale => "pale earth",
            Cover::EarthBrown => "brown earth",
            Cover::EarthRed => "red earth",
            Cover::Ice => "ice",
            Cover::Rock => "rock",
            Cover::Mud => "mud",
            Cover::Reeds => "reed bed",
            Cover::Glasswort => "glasswort",
        }
    }
}

/// How many covers there are (`Cover`).
pub const COVERS: usize = 19;

/// The most flowers of the ground a place's year has (`Catalogue::flowers_of`), as the ground's
/// field has room for (conditions.rs `FLOWER`): a spring's, a summer's and a late summer's, or the
/// first of the rest in their stead (`FLOWERS_ANY`), and a fourth where one suits the place fully (Lexi 166 and 167, 15 December 2026: the asters after Pittsburgh's goldenrods, the
/// meadow buttercups after Coalbrookdale's bluebells).
pub const FLOWERS: usize = 4;

/// How many of a place's flowers it shows however little it suits them (`Catalogue::flowers_of`):
/// past these, to `FLOWERS`, only those it suits fully.
pub const FLOWERS_ANY: usize = 3;

/// The flowers' roles, of `ROLES`: the spring's, the summer's and the late summer's, so that a
/// lineage of one season's flowers keeps another of its season off a planet's land and not one of
/// another season's (Next 1 of Lexi's lists, 13 December 2026), and a place's year has the best
/// of each it has (`Catalogue::flowers_of`). They are those of `ROLES` that are the flowers', in
/// its order.
pub const FLOWER_ROLES: [usize; 3] = {
    let (mut roles, mut r, mut n) = ([0; 3], 0, 0);
    while r < ROLES.len() {
        if matches!(ROLES[r].kind, Kind::Flower) {
            roles[n] = r;
            n += 1;
        }
        r += 1;
    }
    assert!(n == roles.len());
    roles
};
const _: () = assert!(FLOWER_ROLES.len() <= FLOWERS_ANY && FLOWERS_ANY <= FLOWERS);

/// How a kind of ground at a place is covered (`Catalogue::covering`): each cover's share of it
/// as it grows and as it rests, in `Cover`'s order, each summing to 1 (the two differ: the grass
/// that is green in the rains is straw out of them); how much of it greens as the broadleaves
/// leaf, as a woods' floor of herbs does (the rest greens with the warmth alone); and how far
/// each of the place's flowers carpets it in its season (`Catalogue::flowers_of`, in its order,
/// and nought for each it has not).
#[derive(Clone, Debug, PartialEq)]
pub struct Covering {
    pub green: [f32; COVERS],
    pub rest: [f32; COVERS],
    pub woods: f32,
    pub flowers: [f32; FLOWERS],
}

/// What a plant's stand does to the ground under it (`Catalogue::covering`), by its form
/// (`habit`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Habit {
    /// a broadleaf that sheds: the herbs of its floor green as it leafs and lie under its fallen
    /// leaves out of leaf (and the Amazon's two that stand bare at the low water, the samaúma and
    /// the capitari, over the floodplain's floor of silt and the herbs that come up on it as the
    /// water goes down; and the Tarim's desert poplar, its fallen leaves and the silt under it, the
    /// reeds and the licorice coming up through them as it leafs; and the shrub willows' thickets,
    /// the fen's and the bank's herbs under them; and the bracken's stands and the wood ferns, green
    /// in the summer over the brown of their own dead fronds)
    Deciduous,
    /// a conifer: moss under it and its needles, or on poor dry ground in the cold the heath
    Conifer,
    /// an evergreen broadleaf: a dark forest floor (Ballarat's messmate and peppermint forests,
    /// their floor of litter, bracken and shrubs, and the blackwood's dark gullies; the Amazon's
    /// forest on its plateaus and in its valleys and over its floodplain, its palms among it; the
    /// deep shade of the Serengeti's rivers' sausage trees, sycamore figs and wild date palms,
    /// drawn in leaf the year round, the sausage tree's few weeks bare at the dry season's end
    /// not drawn; and the rhododendrons' thickets, so dense that nothing grows under them; and the
    /// rainforest's understory, its treelets and its giant herbs, and the grove bamboo's groves,
    /// their floor their fallen leaves and sheaths)
    Evergreen,
    /// the dwarf shrubs: the ground's cover themselves, the heath's (and Doñana's scrub on its
    /// sands, the besom heath's and the halimium's, the monte negro and the monte blanco; and the
    /// gorse and the broom of Atlantic Europe's heaths and commons; and the dwarf bamboo's
    /// thickets, Japan's sasa; and the heather of the moors)
    Heath,
    /// a plant that makes no floor of its own, standing over the open ground's grass or earth:
    /// the savanna's acacia, the cerrado's twisted trees and the candeia in their grass, the
    /// olive's open crown, the desert's shrubs and cacti, the canela-de-ema on its rock; and of
    /// Ballarat's, the manna gum, the swamp gum and the wattle of the grassy woodland, their thin
    /// crowns over the kangaroo grass, and the sheoak on its stony rises; and the Nile's, the date
    /// palm, the sunt and the tamarisk over its watered fields and banks; and the Serengeti's, the
    /// whistling thorn over the black clay's grass, the fever tree over the swampy hollows' and
    /// the rivers', the candelabra tree and the corkwood on the kopjes' rock; and Doñana's, the
    /// cork oak over the vera's grazed lawns and the lentisk's thickets on the sand; and Hustai's,
    /// the Siberian elm, alone or a few together, and the caragana over the steppe's grass; and the
    /// Tarim's, the saltcedar over the floodplain's grass and the desert's earth, and the saxaul on
    /// its earth and sand; and the wormwoods and the sagebrush over the steppe's grass and the cold
    /// desert's earth; and the wet ground's reeds, papyrus and sedges, as Svalbard's cottongrass,
    /// over the marsh's own floor, and the glasswort over the salt marsh's; and the cold desert's
    /// reaumuria and joint-fir over its gravel and clay; and the cattail over the marsh's floor, as
    /// the reed, and West Africa's bushwillow over the savanna's grass
    Open,
    /// a mangrove: it stands in the mud the salt tides cover and leave, its roots up out of it to
    /// breathe, and the mud is its floor on any kind of ground; it grows only where the tides come
    /// (`Place::tides`), and there nothing else does, the salt being in all the ground (the
    /// mangroves themselves, and the palms and the shrubs that grow with them above the daily
    /// tides: the hental, the goran)
    Mangrove,
}

impl Habit {
    /// Whether a plant of this habit makes a woods' floor under it: a broadleaf's, shedding or
    /// evergreen, or a conifer's (`Catalogue::covering`), under which the woods' second layer stands
    /// (`Catalogue::under`) and the woods' flowers grow (showcase/wilds.rs `floors`).
    pub fn floors(self) -> bool {
        matches!(self, Habit::Deciduous | Habit::Conifer | Habit::Evergreen)
    }

    /// How far a slot that a plant of this habit stands on, on a kind of ground, is the woods'
    /// floor and how far the open ground's grass: a tree that makes a floor its floor as far as
    /// that shows (`FLOOR`) and the grass the rest; a heath or a mangrove neither; the open ground,
    /// and a gap, the grass all (showcase/wilds.rs `floors`).
    pub fn floor_and_open(self, site: Site) -> [f32; 2] {
        match self {
            h if h.floors() => [FLOOR[site.index()], 1.0 - FLOOR[site.index()]],
            Habit::Open => [0.0, 1.0],
            _ => [0.0, 0.0],
        }
    }
}

/// The habit of a plant drawn as a form (every form of flora.rs says, so a new one must).
pub fn habit(form: Form) -> Habit {
    match form {
        Form::Oak | Form::Birch | Form::Aspen | Form::GreyAlder | Form::Rowan | Form::Ash | Form::Willow | Form::Hawthorn | Form::Hazel | Form::Ipe | Form::Maple | Form::TulipTree | Form::Sycamore | Form::Samauma | Form::Capitari | Form::DesertPoplar => Habit::Deciduous,
        Form::Pine | Form::ScotsPine | Form::Spruce | Form::Larch | Form::Cypress | Form::Juniper | Form::Yew | Form::Hemlock | Form::StonePine => Habit::Conifer,
        Form::RainforestGiant | Form::Palm | Form::Holly | Form::Cecropia | Form::TreeFern | Form::Stringybark | Form::Peppermint | Form::Blackwood => Habit::Evergreen,
        Form::Angelim | Form::Matamata | Form::Buriti | Form::Acai | Form::Arapari | Form::Jauari => Habit::Evergreen,
        Form::SausageTree | Form::SycamoreFig | Form::WildDatePalm => Habit::Evergreen,
        Form::DwarfShrub | Form::BesomHeath | Form::Halimium => Habit::Heath,
        Form::Acacia | Form::Cactus | Form::DryShrub | Form::Olive | Form::Candeia | Form::CerradoTree | Form::Vellozia | Form::SmoothGum | Form::SwampGum | Form::Wattle | Form::Sheoak | Form::DatePalm | Form::Sunt | Form::Tamarisk => Habit::Open,
        Form::WhistlingThorn | Form::FeverTree | Form::CandelabraTree | Form::Corkwood => Habit::Open,
        Form::CorkOak | Form::Lentisk => Habit::Open,
        Form::Elm | Form::Caragana => Habit::Open,
        Form::Saltcedar | Form::Saxaul => Habit::Open,
        // (Svalbard's: the dwarf shrubs the heath; the cottongrass's floor the marsh's own)
        Form::BellHeather | Form::Avens | Form::PolarWillow => Habit::Heath,
        Form::Cottongrass => Habit::Open,
        // Tadoba's: the trees of its forest, and on its open ridges and meadows the ghost tree
        // and the palash, which stand alone on the rock and in the grass
        Form::Teak | Form::Ain | Form::Semal | Form::Mahua | Form::Bamboo => Habit::Deciduous,
        Form::GhostTree | Form::Palash => Habit::Open,
        // the wormwoods and the sagebrush, over the steppe's grass and the cold desert's earth
        Form::Wormwood | Form::Sagebrush => Habit::Open,
        // the temperate and boreal shrubs: the gorse and the broom a heath of their own, the shrub
        // willows' thickets in leaf and bare, the rhododendrons' dark the year round
        Form::Gorse => Habit::Heath,
        Form::ShrubWillow => Habit::Deciduous,
        Form::Rhododendron => Habit::Evergreen,
        // the ferns outside the tropics: the bracken's stands green from June and lying dead and
        // russet through the winter, the wood ferns' likewise on the woods' floor
        Form::Bracken | Form::WoodFern => Habit::Deciduous,
        // the rainforest's understory: the treelets and the giant herbs in the forest's shade, its
        // floor under them; China's and Japan's bamboos, the grove bamboo's floor of its fallen
        // leaves and sheaths, and the dwarf bamboo's thickets the ground's cover themselves
        Form::Treelet | Form::Heliconia | Form::GroveBamboo => Habit::Evergreen,
        Form::DwarfBamboo => Habit::Heath,
        // the wet ground's reeds, papyrus and sedges, their floor the marsh's own, as the
        // cottongrass's; and the glasswort, the salt marsh's, over its own
        Form::Reed | Form::Papyrus | Form::Sedge | Form::Glasswort => Habit::Open,
        // the cold desert's dwarf shrubs over its gravel and clay, as the wormwoods over the
        // steppe's; and the heather, the moor's cover itself
        Form::Reaumuria | Form::JointFir => Habit::Open,
        Form::Heather => Habit::Heath,
        // the cattail and the flatsedge, their floor the marsh's own, as the reed's; and the
        // savanna's bushwillow, over its grass, as the corkwood
        Form::Cattail | Form::Flatsedge | Form::Bushwillow => Habit::Open,
        // the Mediterranean's treelets, dark the year round in the woods' shade; and the oak
        // fern, green on the woods' floor from June and gone through the winter, as the wood fern
        Form::StrawberryTree | Form::Bay => Habit::Evergreen,
        Form::OakFern => Habit::Deciduous,
        Form::Sundari | Form::Keora | Form::Baen | Form::Gewa | Form::Golpata | Form::Hental | Form::Goran => Habit::Mangrove,
    }
}

/// The cover a plant's own beds give the ground where it stands, in place of the ground's own
/// there (`Catalogue::covering`; Considering 8 of Lexi's lists of 14 December 2026, "the reeds'
/// straw through the winter and the glassworts' crimson, where today they stand on the ground's
/// own marsh colours"): the reeds' and the cattails' a reed bed's (`Cover::Reeds`), the
/// glassworts' their own (`Cover::Glasswort`); none for the rest, the sedges' and the papyrus'
/// among them, whose ground is the fen's own.
pub fn bed(form: Form) -> Option<Cover> {
    match form {
        Form::Reed | Form::Cattail => Some(Cover::Reeds),
        Form::Glasswort => Some(Cover::Glasswort),
        _ => None,
    }
}

/// A rock the places stand on: what a crest or a crag shows where the weather has taken its soil
/// (sites.rs), and how much of it a thin turf takes where the climate grows grass (limestone
/// weathers to a soil the grass holds; granite and quartzite stay bare). Its colour is the look
/// file's (`[ground_cover.rocks]`, by its name). A game's land is of the planet's own rocks
/// (`isostate_globe::rock::Rock`, the core's `Landform::lith`): each of the catalogue's stands for
/// those it names (`planet`), and stone for any other (`Catalogue::rock_of`).
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rock {
    pub name: String,
    pub turf: f32,
    #[serde(default)]
    pub planet: Vec<String>,
}

/// A flower that carpets the ground in its season (the bluebells of an English wood): where its
/// climate suits it, as a plant's does, and its realm is the place's, it covers its share of each
/// kind of ground (`sites`), all over it or on its woods' floor or its open ground alone (`in`),
/// in bloom as the months warm through `blooms` (°C), the lower first, or as they cool through
/// them, the higher first, as the late summer's do (`Place::bloom`), or across the warmest weeks,
/// from as they warm through one to as they cool through the other, as the fireweed is
/// (`blooms = { warm = 12, cool = 11 }`, `Place::across`), or as its place's rains come
/// (`blooms = "as the rains come"`, `Place::rains_come`), as the savanna's lilies and morning
/// glories do (`Blooms`). Its colour is the look file's (`[ground_cover.flowers]`, by its name).
#[derive(Clone, Debug)]
pub struct Flower {
    pub name: String,
    pub sites: [f32; 6],
    pub grows_in: Grows,
    pub blooms: Blooms,
    /// whether its roots reach deep enough to keep it in flower through its weeks however dry its
    /// ground is then (`deep = true`; `Place::flower_on`): the dry lands' perennials, harmal on
    /// the steppe in the summer's drought, the rabbitbrush and the globemallows of the American
    /// West, the mulla-mullas of Australia's red sand, where the meadow's and the Cape's flowers,
    /// which come up with the water, are out only while the ground has it
    pub deep: bool,
    pub realms: Vec<Realm>,
    /// the regions it grows in, of realms it does not name whole (`Region`)
    pub regions: Vec<Region>,
    pub coldest: Option<[f32; 2]>,
    pub warmest: Option<[f32; 2]>,
    pub growing: Option<[f32; 2]>,
    pub wetness: Option<[f32; 2]>,
    pub dry_months: Option<[f32; 2]>,
    /// its lineage, of the catalogue's (`Lineage`), and its row of all the catalogue's (`Spread`)
    pub lineage: usize,
    pub row: usize,
}

/// Where on a kind of ground a flower of the ground grows (`Flower::grows_in`, the catalogue's
/// `in`), or a plant stands (`Plant::grows_in`: anywhere, on a slot of its own, or on the woods'
/// floor, under a tree, the open ground being every slot's where no tree stands; on the woods'
/// floor as one that takes the slots' share it would have had to the trees (`in = "woods"`), or as
/// one of the shade's own, which takes none and gives none, `in = "shade"`, a plant's alone:
/// `Catalogue::living_on`). A flower: all
/// over it; on the floor of its woods alone, as the spring's flowers of the broadleaf
/// woods, which flower before the leaves close over them, and the boreal forest's under its
/// spruce (`in = "woods"`); or on its open ground alone, its living grass, as the meadows' and
/// the steppe's (`in = "open"`). The woods' floor is every tree's (the broadleaves', shedding
/// or evergreen, and the conifers') as far as it shows under them (`FLOOR`), and the open
/// ground the meadow's, the dry grass's and the tundra's, each as far as the damp hollows and
/// the ice leave it (`Catalogue::covering`): so a wood's flower is as many as the trees, and the
/// steppe's none under them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
pub enum Grows {
    #[default]
    #[serde(skip)]
    Anywhere,
    #[serde(rename = "woods")]
    InWoods,
    #[serde(rename = "open")]
    InOpen,
    #[serde(rename = "shade")]
    InShade,
}

impl Grows {
    /// Whether it stands under the trees alone, on their woods' floor: of the woods' floor's
    /// (`InWoods`), or of the shade's own (`InShade`).
    pub fn under(self) -> bool {
        matches!(self, Grows::InWoods | Grows::InShade)
    }
}

impl Flower {
    /// How well a place suits it, 0 to 1: its climate, where it is of the place's realm (as an
    /// animal's, `Animal::suits_place`), and as far as its lineage has spread there on a planet
    /// (`Place::spread`).
    pub fn suits_place(&self, place: &Place) -> f32 {
        if lives_at(&self.realms, &self.regions, place.realm, place.region) { spread_of(place.spread, self.row) * within([self.coldest, self.warmest, self.growing, self.wetness, self.dry_months], &place.climate()) } else { 0.0 }
    }
}

/// The parts of the world whose animals and plants are their own (the WWF's realms): an animal or a
/// plant that names its realms lives only in a place of one of them, whatever its climate (Ouro
/// Preto's climate would suit the red fox, and Pittsburgh's the English oak; Lexi, 7 December 2026:
/// "Add Pittsburgh next").
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Realm {
    Palearctic,
    Nearctic,
    Neotropic,
    Afrotropic,
    Indomalaya,
    Australasia,
    Oceania,
    Antarctic,
}

impl Realm {
    pub const ALL: [Realm; 8] = [Realm::Palearctic, Realm::Nearctic, Realm::Neotropic, Realm::Afrotropic, Realm::Indomalaya, Realm::Australasia, Realm::Oceania, Realm::Antarctic];

    pub fn name(self) -> &'static str {
        match self {
            Realm::Palearctic => "palearctic",
            Realm::Nearctic => "nearctic",
            Realm::Neotropic => "neotropic",
            Realm::Afrotropic => "afrotropic",
            Realm::Indomalaya => "indomalaya",
            Realm::Australasia => "australasia",
            Realm::Oceania => "oceania",
            Realm::Antarctic => "antarctic",
        }
    }

    pub fn named(name: &str) -> Option<Realm> {
        Realm::ALL.into_iter().find(|r| r.name() == name)
    }
}

/// The sections of a realm whose animals and plants are their own (as Holt and others' regions,
/// 2013, are of Wallace's realms): a realm is wide, and the same months in it hold other kinds at
/// either end (Rome's would take the Egyptian mongoose and the golden wolf, which are the Sahara's
/// and Arabia's, and Wales's oak is not Japan's). A place names its region, and with it its realm
/// (`Place::region`); an animal or a plant may name regions among its realms (`Plant::regions`),
/// and then lives only in those of that realm. The globe's land is sectioned into the same
/// regions (`isostate_globe::realm`), by their names.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Region {
    Europe,
    Mediterranean,
    Siberia,
    CentralAsia,
    SaharaArabia,
    ChinaJapan,
    EasternNorthAmerica,
    WesternNorthAmerica,
    NorthAmericanArctic,
    CentralAmerica,
    Amazonia,
    EasternBrazil,
    Patagonia,
    WestAfrica,
    Congo,
    EastAfrica,
    SouthernAfrica,
    Madagascar,
    India,
    Indochina,
    Sundaland,
    NewGuinea,
    Australia,
    NewZealand,
    Pacific,
    Antarctica,
}

impl Region {
    pub const ALL: [Region; 26] = [
        Region::Europe,
        Region::Mediterranean,
        Region::Siberia,
        Region::CentralAsia,
        Region::SaharaArabia,
        Region::ChinaJapan,
        Region::EasternNorthAmerica,
        Region::WesternNorthAmerica,
        Region::NorthAmericanArctic,
        Region::CentralAmerica,
        Region::Amazonia,
        Region::EasternBrazil,
        Region::Patagonia,
        Region::WestAfrica,
        Region::Congo,
        Region::EastAfrica,
        Region::SouthernAfrica,
        Region::Madagascar,
        Region::India,
        Region::Indochina,
        Region::Sundaland,
        Region::NewGuinea,
        Region::Australia,
        Region::NewZealand,
        Region::Pacific,
        Region::Antarctica,
    ];

    /// Its name, as the catalogue and the globe have it.
    pub fn name(self) -> &'static str {
        match self {
            Region::Europe => "europe",
            Region::Mediterranean => "mediterranean",
            Region::Siberia => "siberia",
            Region::CentralAsia => "central asia",
            Region::SaharaArabia => "sahara and arabia",
            Region::ChinaJapan => "china and japan",
            Region::EasternNorthAmerica => "eastern north america",
            Region::WesternNorthAmerica => "western north america",
            Region::NorthAmericanArctic => "north american arctic",
            Region::CentralAmerica => "central america",
            Region::Amazonia => "amazonia",
            Region::EasternBrazil => "eastern brazil",
            Region::Patagonia => "patagonia",
            Region::WestAfrica => "west africa",
            Region::Congo => "congo",
            Region::EastAfrica => "east africa",
            Region::SouthernAfrica => "southern africa",
            Region::Madagascar => "madagascar",
            Region::India => "india",
            Region::Indochina => "indochina",
            Region::Sundaland => "sundaland",
            Region::NewGuinea => "new guinea",
            Region::Australia => "australia",
            Region::NewZealand => "new zealand",
            Region::Pacific => "pacific",
            Region::Antarctica => "antarctica",
        }
    }

    pub fn named(name: &str) -> Option<Region> {
        Region::ALL.into_iter().find(|r| r.name() == name)
    }

    /// The realm it is a section of.
    pub fn realm(self) -> Realm {
        use Region::*;
        match self {
            Europe | Mediterranean | Siberia | CentralAsia | SaharaArabia | ChinaJapan => Realm::Palearctic,
            EasternNorthAmerica | WesternNorthAmerica | NorthAmericanArctic => Realm::Nearctic,
            CentralAmerica | Amazonia | EasternBrazil | Patagonia => Realm::Neotropic,
            WestAfrica | Congo | EastAfrica | SouthernAfrica | Madagascar => Realm::Afrotropic,
            India | Indochina | Sundaland => Realm::Indomalaya,
            NewGuinea | Australia | NewZealand => Realm::Australasia,
            Pacific => Realm::Oceania,
            Antarctica => Realm::Antarctic,
        }
    }
}

/// Whether what names `realms` and `regions` lives at a place of `realm` and `region`: anywhere,
/// where it names neither or the place has no realm; else in a realm it names whole, or in a region
/// it names (where the place says no region, any of the realm's).
pub fn lives_at(realms: &[Realm], regions: &[Region], realm: Option<Realm>, region: Option<Region>) -> bool {
    let Some(realm) = realm else { return true };
    if realms.is_empty() && regions.is_empty() || realms.contains(&realm) {
        return true;
    }
    match region {
        Some(g) => regions.contains(&g),
        None => regions.iter().any(|g| g.realm() == realm),
    }
}

/// A lineage of the catalogue's (Pink 4): a genus or a family, or a few kin genera, whose rows are
/// its kinds in their parts of the Earth (`Plant::lineage`, `Animal::lineage`,
/// `Flower::lineage`): the oak of England, the oak and hickory of Pittsburgh and the Mongolian oak
/// of Japan are the oaks'. On a planet it begins in the planet's past where its climates suit it
/// and spreads over the planet's history (isostate-globe's lineage.rs; lineages.rs), and a place of
/// a game's land grows and keeps what came to it (`Place::spread`).
#[derive(Clone, Debug, PartialEq)]
pub struct Lineage {
    pub name: String,
    /// what it does, its place in `ROLES`: only lineages of one role keep each other off
    pub role: usize,
    /// how many million years ago it began, the Earth's: the era of a planet's past it begins in
    pub age: f32,
    /// how wide a sea it crosses, radians of arc (`SEAS`)
    pub sea: f32,
    /// the region of the Earth it began in: where the ruler on the Earth's own history starts it
    /// (lineages.rs's tests)
    pub earth: Region,
}

/// What a role's lineages are (`Role::kind`): the trees a planet's woods are made of, the
/// broadleaves, the conifers and the palms; the other plants that close the ground over as the
/// trees do, the mangroves, the understory's treelets, the succulents, the tree ferns, the bamboos
/// and the giant herbs; the low plants, which leave a crest or a marsh as open as they find it, the
/// shrubs, the dwarf shrubs, the ground ferns, the sedges, the reeds, the salt marsh's, the
/// cattails and the savanna's shrubs; the flowers of a season, of the ground's field
/// (`FLOWER_ROLES`); and the animals.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Tree,
    Closing,
    Low,
    Flower,
    Animal,
}

/// A role a lineage may hold: its name in the catalogue (a lineage's `role`), and what its
/// lineages are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Role {
    pub name: &'static str,
    pub kind: Kind,
}

const fn role(name: &'static str, kind: Kind) -> Role {
    Role { name, kind }
}

impl Role {
    /// Whether its lineages are the plants' (the flowers' among them) or the animals'.
    pub const fn of_plants(&self) -> bool {
        !matches!(self.kind, Kind::Animal)
    }
}

/// The roles a lineage may hold (`Lineage::role`), each with what its lineages are: the plants',
/// then the animals'. The big birds' are a role to each family (round 129), so that none keeps another
/// off: the stork and the crane feed on the same wet meadows, the ostrich, the kori bustard and
/// the crowned crane on the same plains; the ratites, each of its own land, are one. The salt
/// marsh's glassworts and the beavers have a role each (round 131), as no other plant keeps to the
/// salt and no other animal fells the trees by the water; and the cattails and the savanna's
/// bushwillows (round 151), as the cattails stand with the reeds and the sedges in every fen, and
/// the bushwillows with the acacias on the same savanna.
pub const ROLES: [Role; 36] = [
    role("broadleaf", Kind::Tree),
    role("conifer", Kind::Tree),
    role("palm", Kind::Tree),
    role("mangrove", Kind::Closing),
    role("understory", Kind::Closing),
    role("shrub", Kind::Low),
    role("dwarf shrub", Kind::Low),
    role("succulent", Kind::Closing),
    role("fern", Kind::Closing),
    role("ground fern", Kind::Low),
    role("bamboo", Kind::Closing),
    role("sedge", Kind::Low),
    role("reed", Kind::Low),
    role("giant herb", Kind::Closing),
    role("salt marsh", Kind::Low),
    role("cattail", Kind::Low),
    role("savanna shrub", Kind::Low),
    role("spring flower", Kind::Flower),
    role("summer flower", Kind::Flower),
    role("late flower", Kind::Flower),
    role("grazer", Kind::Animal),
    role("browser", Kind::Animal),
    role("rooter", Kind::Animal),
    role("large herbivore", Kind::Animal),
    role("small grazer", Kind::Animal),
    role("big predator", Kind::Animal),
    role("small predator", Kind::Animal),
    role("climber", Kind::Animal),
    role("water", Kind::Animal),
    role("bird", Kind::Animal),
    role("crane", Kind::Animal),
    role("stork", Kind::Animal),
    role("bustard", Kind::Animal),
    role("ratite", Kind::Animal),
    role("fowl", Kind::Animal),
    role("beaver", Kind::Animal),
];

/// The seas a lineage may cross (`Lineage::sea`), by name: none (the land, and the low sea's
/// bridges), a narrow one and a wide one (isostate-globe's lineage.rs, `NARROW_SEA_RAD`,
/// `WIDE_SEA_RAD`).
pub const SEAS: [(&str, f64); 3] = [("none", 0.0), ("narrow", isostate_core::globeland::lineage::NARROW_SEA_RAD), ("wide", isostate_core::globeland::lineage::WIDE_SEA_RAD)];

/// The most rows the catalogue's plants, flowers and animals may have together: as many as a
/// place's `Spread` holds.
pub const SPREAD_ROWS: usize = 512;

/// How far each of the catalogue's rows lives at a place of a planet (`Place::spread`): its
/// lineage's share there, by thirds, from the planet's history (lineages.rs), and none where
/// another row of its lineage and form suits the place better (`Catalogue::spread_at`). The rows
/// are counted the plants first, then the flowers, then the animals (`Plant::row`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Spread([u64; SPREAD_ROWS / 32]);

impl Spread {
    /// None of any row.
    pub const NONE: Spread = Spread([0; SPREAD_ROWS / 32]);

    /// Row `row`'s share, 0 to 1.
    pub fn get(&self, row: usize) -> f32 {
        ((self.0[row / 32] >> (row % 32 * 2)) & 3) as f32 / 3.0
    }

    /// Sets row `row`'s share, to the nearest third.
    pub fn set(&mut self, row: usize, share: f32) {
        let q = (share.clamp(0.0, 1.0) * 3.0).round() as u64;
        let (i, s) = (row / 32, row % 32 * 2);
        self.0[i] = self.0[i] & !(3 << s) | q << s;
    }
}

/// How far row `row` lives at a place, by its `Spread`: whole where it has none (the Earth's
/// places, whose realms and regions say what lives there).
fn spread_of(spread: Option<Spread>, row: usize) -> f32 {
    spread.map_or(1.0, |s| s.get(row))
}

impl Site {
    pub const ALL: [Site; 6] = [Site::Rock, Site::Dry, Site::Fresh, Site::Moist, Site::Wet, Site::Shore];

    pub fn name(self) -> &'static str {
        match self {
            Site::Rock => "rock",
            Site::Dry => "dry",
            Site::Fresh => "fresh",
            Site::Moist => "moist",
            Site::Wet => "wet",
            Site::Shore => "shore",
        }
    }

    pub fn named(name: &str) -> Option<Site> {
        Site::ALL.into_iter().find(|s| s.name() == name)
    }

    pub fn index(self) -> usize {
        self as usize
    }
}

/// A plant of the catalogue.
#[derive(Clone, Debug)]
pub struct Plant {
    pub name: String,
    /// the model it is drawn as
    pub form: Form,
    /// the share of the ground's slots it takes where it is at home, on each kind of ground
    /// (`Site`, in its order): its `cover`, but where its `sites` say otherwise
    pub cover: [f32; 6],
    /// its least and most size, 1 the woods' trees
    pub size: [f32; 2],
    /// the realms it grows in, as an animal's (`Animal::realms`); none, wherever its climate suits
    /// it
    pub realms: Vec<Realm>,
    /// the regions it grows in, of realms it does not name whole (`Region`)
    pub regions: Vec<Region>,
    /// what it asks of the climate, each the least and the most (`Climate`'s fields)
    pub coldest: Option<[f32; 2]>,
    pub warmest: Option<[f32; 2]>,
    pub growing: Option<[f32; 2]>,
    pub wetness: Option<[f32; 2]>,
    pub dry_months: Option<[f32; 2]>,
    /// the share of its cover it takes where the place stands on the wind's sand (`Climate::sand`):
    /// less for a plant of the loams and the rock, as the holm oak and the olive are thin on
    /// Doñana's cotos, which hold little water and less food; more for the sand's own, as its
    /// stone pine; 1 for most
    pub sand: f32,
    /// whether it is a plant of the salt (`salt = true`), of the sea's marshes and shores: it
    /// stands only on ground by the sea (`Climate::by_sea`; sites.rs `by_the_sea`) and on no
    /// lake's or river's, as the humid lands' marsh samphire, which their months alone would stand
    /// on the Severn's banks. The dry lands' glassworts say none: their lakes and their flats are
    /// salt, and their rows keep them to the dry lands (`wetness`)
    pub salt: bool,
    /// where its form is drawn with its flowers (flora.rs `Form::blossoms`), the months it is in
    /// flower, or in fruit (`Blooms`, `Place::shows`)
    pub blooms: Option<Blooms>,
    /// its lineage, of the catalogue's (`Lineage`), and its row of all the catalogue's (`Spread`)
    pub lineage: usize,
    pub row: usize,
    /// where it stands (`Grows`, the catalogue's `in`): on a slot of its own, as most do; or on the
    /// woods' floor alone (`in = "woods"`), under a tree that makes one, the woods' second layer
    /// (`Catalogue::under_kept_on`), as the wood ferns and the hazel and the holly stand under the
    /// oaks, and the bilberry under the spruce; or there as one of the shade's own (`in =
    /// "shade"`), the woods as they would be without it, as the rainforest's treelets and giant
    /// herbs and Japan's sasa
    pub grows_in: Grows,
    /// the share of its stands that keep their leaves the year round, 0 to 1, where its form sheds
    /// them (flora.rs `Form::sheds`) and the catalogue says so (`evergreen`): a year of its own,
    /// the row's and not its form's, as the Christmas fern, the sword fern and the hard fern keep
    /// theirs green through the winter where the wood ferns drawn as they are lie dead and flat,
    /// and a row of evergreen and shedding ferns together keeps as many as are evergreen
    /// (`keeps`). 0 for the rest, which keep the year their form has. Only the drawing reads it:
    /// the ground under it is its form's habit's (`habit`), as a fern of the woods' floor stands on
    /// its tree's floor
    pub evergreen: f32,
    /// how much water the ground holds where its roots reach, mm, where its form sheds its leaves
    /// and the catalogue says so (`roots`; `Leafing::STORE`, as a metre of loam holds, for the
    /// rest): where it sheds them in its place's dry season it turns as that store empties
    /// (`Place::leaves_by`), so that a tree whose roots reach deep holds its leaves longer into
    /// the dry season than the trees round it, and comes into leaf again later, once the rains
    /// have filled the deeper ground (Pink 3: Tadoba's teak, brown from November and bare from
    /// February to the rains, where the ipê of Ouro Preto's dry season is bare in August); where
    /// the rains never fill the deeper ground, only as deep as they wet it (`store_year_of`). A
    /// year of its own, as `evergreen` is, and only the drawing reads it
    pub roots: f32,
    /// how many days ahead of its store's filling it comes into leaf, where its form sheds its
    /// leaves and the catalogue says so (`ahead`; none for the rest): where it sheds them in its
    /// place's dry season, it goes by its store as it will be so many days on while the store
    /// fills, and as it is while it empties (`Place::leaves_of`), so that it comes out before the
    /// rains and turns and is bare when the trees round it are. Bamako's bushwillows, out in May
    /// where the rains come in June (round 151's loose ends, at Lexi's word 167). A year of its
    /// own, as `roots` is
    pub ahead: f32,
}

/// The year a tree's leaves go by at a place where its row gives it one of its own (`Plant::own`,
/// `Place::leaves_of`): how much water the ground holds where its roots reach, mm
/// (`Plant::roots`), and how many days ahead of that store's filling it comes into leaf
/// (`Plant::ahead`). Trees of one go by one year; the place's own (`PLACE`) is the rest's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OwnYear {
    pub roots: f32,
    pub ahead: f32,
}

impl OwnYear {
    /// The place's own year: its own store (`Leafing::STORE`), and none ahead.
    pub const PLACE: OwnYear = OwnYear { roots: Leafing::STORE, ahead: 0.0 };
}

impl From<f32> for OwnYear {
    /// The year of a store of `roots` mm, none ahead.
    fn from(roots: f32) -> OwnYear {
        OwnYear { roots, ahead: 0.0 }
    }
}

/// When a plant drawn with its flowers or its fruit (flora.rs `Form::blossoms`), or a flower of the
/// ground, shows them (`Place::shows`): as its place's months warm through two temperatures (°C),
/// the lower first, or as they cool through them, the higher first, as the date palm's fruit, the
/// wormwood's flowers and a late summer's flower of the ground do (`Place::bloom`), whichever it
/// is that it shows (flora.rs `Form::fruits`); across the warmest weeks, from as the months warm
/// through one temperature to as they cool through another, either the higher, as the fireweed
/// is, where a flower out as they warm is out only before the top of the year and one out as they
/// cool only after it (`Place::across`, `blooms = { warm = 12, cool = 11 }`); through its place's
/// rains, outside its dry season
/// (`Place::dry_at`), as the catalogue says `blooms = "in the rains"` (a plant's alone: a flower
/// of the ground is not out half the year); or for the first weeks of them, as the ground fills
/// with the water to grow in (`Place::rains_come`), `blooms = "as the rains come"`. A place on the
/// equator is as warm in one month as the next, give or take a degree or two, and its rain makes
/// its seasons: the Serengeti's sausage trees carry their fruit from the short rains to the
/// middle of the year, and its months differ by two degrees in the year; and its fireball lilies
/// and its morning glories come up out of the dry ground with the short rains, in November.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Blooms {
    Warmth([f32; 2]),
    /// from as the months warm through the first (°C) to as they cool through the second
    Across([f32; 2]),
    Rains,
    RainsCome,
}

/// A wild animal of the catalogue.
#[derive(Clone, Debug)]
pub struct Animal {
    pub name: String,
    /// the model it is drawn as
    pub form: isostate_gen::fauna::Form,
    /// how many live to a square kilometre where they are most at home, the year's young with them
    pub density: f32,
    /// how far each kind of ground (`Site`, in its order) is its home, 0 to 1, in summer and in
    /// winter (the place's winter: `Place::winter_at`); the catalogue's summer row in winter
    /// where it gives none
    pub summer: [f32; 6],
    pub winter: [f32; 6],
    /// how far each kind of ground is its home in the dry season, where a place has one
    /// (`Place::has_dry_season`), if it keeps otherwise then: the wildebeest, gone off the
    /// Serengeti's plains to the north and the west in it (all noughts), the Thomson's gazelle
    /// from the short grass to the long. None where it keeps the same ground the year round:
    /// in the rains' homes then, and set down once for the whole year (showcase/wilds.rs
    /// `animals`)
    pub dry: Option<[f32; 6]>,
    /// in winter, the share of them left for each degree a spot is colder than the place's months
    /// (sites.rs `cold_at`): the snow lies deeper on the heights and drives the deer and the moose
    /// down to the valleys; 1 for those it does not
    pub winter_cold: f32,
    /// how many keep together, the least and the most, in summer and in winter (the summer's in
    /// winter where the catalogue gives none, and in a dry season)
    pub group: [u32; 2],
    pub winter_group: [u32; 2],
    /// in summer, a mother's young with her, at this size (1 grown), or none where they are not
    /// drawn apart
    pub young: Option<f32>,
    /// of a group in summer, the share after its first that are young: 1, a mother and her young
    /// (a doe and her fawns), or less, a herd with its young among it (the capybara's)
    pub young_share: f32,
    /// of a group's grown ones after its first, the share that are males, where the males keep
    /// with the herd (the chital's stags among its hinds); nought where they keep apart, a lone one
    /// being a male half the time (`fauna::Form::males_apart`: a buck, a boar)
    pub males: f32,
    /// how many that live one drawn stands for: `DRAWN`, but where so few live that one in ten
    /// would leave most of a place without any (the otter's, one to some kilometres of water;
    /// though so few are left out of a place where fewer than one would live to every ten square
    /// kilometres of its land, `SCARCE`), or so many that one in ten would crowd its land still
    /// (the Serengeti's wildebeest, zebras, gazelles and impala, one for a hundred)
    pub drawn: f32,
    /// the realms it lives in; none, wherever its climate suits it
    pub realms: Vec<Realm>,
    /// the regions it lives in, of realms it does not name whole (`Region`)
    pub regions: Vec<Region>,
    /// what it asks of the climate, as a plant does (`Plant`)
    pub coldest: Option<[f32; 2]>,
    pub warmest: Option<[f32; 2]>,
    pub growing: Option<[f32; 2]>,
    pub wetness: Option<[f32; 2]>,
    pub dry_months: Option<[f32; 2]>,
    /// whether it grazes the open ground, the grass between the trees (the capybara): its home
    /// on a kind of ground is then only as much of it as the trees leave open at the place
    /// (`Catalogue::open_on`, `Catalogue::homes`), so that it is many where its banks are
    /// meadow and few where the forest comes down to the water
    pub grazes: bool,
    /// whether it lives where the sea's tides come up a delta (`Place::tides`), in the mangroves
    /// over the salt mud, as the Sundarbans' do; the land's others keep off it, as its plants
    /// but the mangroves do (`Habit::Mangrove`): the gaur, the sambar, the sloth bear and the
    /// grey langur of India's forests are none of the Sundarbans'
    pub tides: bool,
    /// whether it only winters where it is kept (`visits = true`): there in the place's coldest
    /// months alone (`Place::coldest_at`), whatever its lean part, on its winter's ground
    /// (`winter`) in its groups (`group`), and gone the rest of the year. The common crane's
    /// winter in Iberia, which has no winter by `WINTER_BELOW`; its summer is another row's
    pub visits: bool,
    /// its lineage, of the catalogue's (`Lineage`), and its row of all the catalogue's (`Spread`)
    pub lineage: usize,
    pub row: usize,
}

/// One drawn animal stands for this many that live there: drawn larger than the game's horses
/// (showcase/wilds.rs `SHOWN`), as many as live would crowd the land. An animal may say otherwise
/// (`Animal::drawn`).
pub const DRAWN: f32 = 10.0;

impl Animal {
    /// How well a climate suits it, 0 to 1, as a plant's (`Plant::suits`), as far as its lineage
    /// has spread there on a planet (`Climate::spread`).
    pub fn suits(&self, c: &Climate) -> f32 {
        spread_of(c.spread, self.row) * within([self.coldest, self.warmest, self.growing, self.wetness, self.dry_months], c)
    }

    /// Whether it lives in a place's part of the world (any, where either says none), and, where
    /// the tides come, whether it lives with them (`tides`).
    pub fn lives_in(&self, place: &Place) -> bool {
        lives_at(&self.realms, &self.regions, place.realm, place.region) && (self.tides || !place.tides)
    }

    /// How well a place suits it, 0 to 1: its climate, where it is of the place's realm.
    pub fn suits_place(&self, place: &Place) -> f32 {
        if self.lives_in(place) { self.suits(&place.climate()) } else { 0.0 }
    }

    /// How far a kind of ground is its home in summer or in winter (the tests'; the showcase reads
    /// a place's homes whole, `Catalogue::homes`).
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn home(&self, site: Site, winter: bool) -> f32 {
        if winter { self.winter[site.index()] } else { self.summer[site.index()] }
    }

    /// How many there are to a group, on the mean.
    pub fn mean_group(&self, winter: bool) -> f32 {
        let [a, b] = if winter { self.winter_group } else { self.group };
        (a + b) as f32 * 0.5
    }
}

/// A place: a climate, the rock it stands on, its part of the world, and the biome it stands for
/// on the land of biomes (which is all its biome is for: its ground is its conditions').
#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    pub name: String,
    pub biome: Biome,
    pub latitude: f32,
    /// each month's mean temperature, °C, January first
    pub temperature: [f32; 12],
    /// each month's rain, mm
    pub rain: [f32; 12],
    /// how high its months were kept, metres above the sea (nought where the catalogue does not
    /// say): the land round it above that is colder (sites.rs `cold_at`)
    pub height: f32,
    /// what height the showcase's sea stands for where the place is shown as itself, metres
    /// (nought but where the catalogue says): Ouro Preto's island is its highland, the shore at
    /// the valleys' floor, so that the island's land is as much warmer or colder than the town's
    /// months as Ouro Preto's own is (`Place::station`)
    pub base: f32,
    /// the rock it stands on, of the catalogue's (`Rock`): "stone" where the catalogue does not say
    pub rock: String,
    /// its part of the world, for its animals and flowers, if the catalogue says
    pub realm: Option<Realm>,
    /// the section of its realm, if the catalogue says (`Region`): Rome's the Mediterranean, Cairo's
    /// the Sahara and Arabia
    pub region: Option<Region>,
    /// whether the sea's tides come up its waters (false where the catalogue does not say): a
    /// delta's, low land all of it, whose shores and wet ground the salt tide covers and leaves
    /// twice a day, and the rest at the spring tides and in the floods of the rains, so that the
    /// salt is in all its ground; only the mangroves stand on it (`Habit::Mangrove`), and the open
    /// ground the daily tides leave is mud (`Cover::Mud`)
    pub tides: bool,
    /// whether the showcase's sea stands for a river's or a lake's water, fresh, where the place
    /// is shown as itself (`inland = true`, and wherever it stands for a height: `base`), as
    /// Coalbrookdale's island's stands for the Severn's, a hundred kilometres from its estuary;
    /// else it is the sea, and salt by its shore (`Waters::sea`), as a game's land's is
    pub inland: bool,
    /// how high its waters stand over its lowest land in the middle of each month, metres, January
    /// first, where they rise over it in a season (none where the catalogue does not say): a river
    /// that comes up over its floodplain for half the year, as the Rio Negro does at Manaus, some
    /// ten metres from its low water in November to its high in June (Lexi, 8 December 2026: "Add
    /// Amazon"). The showcase's sea stands for the low water (`base`), and the land lower than
    /// the waters at their highest is the flooded forest's, wet ground (sites.rs `site_at`), under
    /// them in their months: the ground's shader paints them standing over it as deep as they
    /// stand (terrain.wesl), and its animals keep off it while they are high (`Place::lean_at`)
    pub rises: Option<[f32; 12]>,
    /// the heights over which its level ground lies on a hardpan, metres above the sea, from
    /// where its trees thin out to where they are gone (none where the catalogue does not say):
    /// the Serengeti's south-eastern plains, whose volcanic ash, blown west from the Crater
    /// Highlands and laid deepest on the level ground nearest them, has set a few decimetres down
    /// into a crust of lime that no root goes through and that keeps them treeless, the grass
    /// alone on the thin soil over it (de Wit 1978; Belsky 1990). The slopes, the hills and
    /// the hollows have no ash to speak of, the rain having taken it off them, and keep their
    /// trees (sites.rs `pan_at`); the level ground from halfway between the two heights is dry
    /// ground, the short grass's (sites.rs `site_at`)
    pub hardpan: Option<[f32; 2]>,
    /// the heights over which its slopes that face from the afternoon's sun hold a forest, metres
    /// above the sea, from where the forest begins on the steepest of them to where it stands on
    /// all of them (none where the catalogue does not say): the forest-steppe's, as Hustai's, whose
    /// months are too dry for a forest on its open ground, and whose birch woods stand on its
    /// upper north- and east-facing slopes, where the sun is lowest on them and their ground
    /// freezes deepest and thaws through the summer, watering the trees in the dry spells (Lexi, 8
    /// December 2026: "Add Amazon, Serengeti, Andalusia, and Mongolia"). Those slopes are its fresh
    /// ground, and its other ground that would be fresh is dry, the steppe's (sites.rs `site_at`)
    pub shaded: Option<[f32; 2]>,
    /// on a planet, how far its level ground lies on a hardpan, 0 to 1, from its cells' year and
    /// rock (`isostate_core::waters::hardpan`); nought at the catalogue's places, whose hardpan is
    /// by its heights (`hardpan`)
    pub pan: f32,
    /// on a planet, how far its open ground is too dry for the wood its slopes from the
    /// afternoon's sun hold, the forest-steppe's, 0 to 1 (`isostate_core::waters::shade`); nought
    /// at the catalogue's places, whose shaded slopes are by their heights (`shaded`)
    pub steppe: f32,
    /// on a planet, how far each of the catalogue's rows lives there, from the planet's history
    /// (`Spread`; lineages.rs): none of the Earth's places, whose realm and region say it
    pub spread: Option<Spread>,
}

/// What a place's waters do to its land, for its kinds of ground (sites.rs `site_at`): whether its
/// months are more a desert's than not, whose rivers water their floodplains the year round and
/// are all the water its ground has (`Climate::desert`, half or more), and how high its waters rise over
/// its lowest land in their season (`Place::high_water`; nought where they do not). And what lies
/// under it, which no water goes through: its hardpan (`Place::hardpan`, `Place::pan`), if it has
/// one. And which of its slopes the sun leaves the coolest and where they hold a forest
/// (`Place::shaded`, `Place::steppe`), if it says.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Waters {
    pub desert: bool,
    /// whether the water its land meets is the sea's, salt by its shore (sites.rs `by_the_sea`):
    /// a game's land's, and a real place's but where its island's sea stands for a river or a lake
    /// (`Place::inland`)
    pub sea: bool,
    pub rises: f32,
    pub hardpan: Option<Band>,
    pub shaded: Option<Shade>,
}

/// Where on a place's land a thing of its ground lies, its hardpan or its shaded slopes' wood: over
/// the heights between two, metres over the showcase's sea where the place is shown as itself,
/// none at the lower and all from the upper, as the catalogue gives them at a real place; or on a
/// planet, as far as its cells' conditions have it, everywhere alike (`isostate_core::waters`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Band {
    pub heights: Option<[f32; 2]>,
    pub share: f32,
}

impl Band {
    /// How far it lies at a spot `metres` over the sea, 0 to 1.
    pub fn at(&self, metres: f32) -> f32 {
        self.share * self.heights.map_or(1.0, |[lo, hi]| smoothstep(lo, hi, metres))
    }
}

/// A place's slopes that the sun leaves the coolest (`Place::shaded`, sites.rs `shade_of`): where
/// they hold a forest, and which way they fall, from the afternoon's sun (a length of one along
/// the map's x, east, and its z, south).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shade {
    pub band: Band,
    pub toward: [f32; 2],
}

impl Shade {
    /// Where the band has them, at a place at that latitude: toward the north-east, or south of
    /// the equator the south-east.
    pub fn new(band: Band, latitude: f32) -> Shade {
        let toward = [1.0, if latitude < 0.0 { 1.0 } else { -1.0 }].map(|v| v * std::f32::consts::FRAC_1_SQRT_2);
        Shade { band, toward }
    }
}

/// A place's waters are high, for its animals (`Place::high_water_at`), while they stand over this
/// share of their rise.
pub const HIGH: f32 = 0.5;

/// How far a kind of ground in a climate is watered by its river the year round, whatever the
/// rain, 0 to 1: the moist ground, the wet ground and the shores of a desert, as far as it is one
/// (`Climate::desert`), which are its rivers' floodplains' alone (sites.rs `site_at`).
pub fn watered(c: &Climate, site: Site) -> f32 {
    if matches!(site, Site::Moist | Site::Wet | Site::Shore) { c.desert } else { 0.0 }
}

/// A climate whose year's rain is under this share of its evaporation (Thornthwaite's,
/// `Climate::wetness`) is a desert's (`Climate::desert`), and one wetter by the edge of a plant's
/// limit of it (`EDGES`, 0.12) none, by degrees between, so that the land between a desert and the
/// steppe round it changes as gradually as its months do: UNEP's arid land and its hyper-arid,
/// too dry for the ground to hold water of its own, so that its rivers are all the water it has.
/// They water their floodplains the year round, whatever the rain, the Nile's at Cairo (0.02,
/// where 25 mm fall in a year and the river brings the water of Ethiopia's and East Africa's
/// rains) and the Tarim's (0.08), and the land off them is no moister for the water below it, its
/// hollows and its banks the desert's as the rest of it is (sites.rs `site_at`). As the Nile has
/// watered its floodplain since the canals and the High Dam held its water up the year round
/// (1970): the old flood, which rose from June and covered the basins from August to October, is
/// not drawn. The driest of the catalogue's other places, Hustai's steppe and Svalbard's tundra,
/// are at 0.45, UNEP's semi-arid, and none.
pub const DESERT: f32 = 0.2;

/// How long the dry part of a place's year is to be a dry season, for its animals (`Place::lean`),
/// months: none where it is as short as the first, all of it where it is as long as the second, and
/// its driest part between, so that a place whose year is dry a little longer than the next's has
/// a little longer a dry season, and not three months of one where the next has none (Pink 3,
/// Lexi, 9 December 2026: "work on fixing areas between biomes to be smooth (use a continuous year
/// rather than numbered months)"; counted in whole months, the third made a seam). A season long
/// enough for the grazers to go where the water and the grass are, as the Serengeti's wildebeest
/// go north and west from June.
pub const DRY_SEASON: [f32; 2] = [2.0, 3.0];
/// How long the rest of a place's year is to be its rains, months, to keep a dry season apart
/// from, by the same degrees: a desert dry the year round has none, its animals the same the year
/// round, as Cairo's are.
pub const RAINS: [f32; 2] = [1.0, 2.0];
/// How fast a place's ground is to be filling with the water to grow in (`Place::water_year`, a
/// share of it a month, as the year's curve rises) for a plant or a flower that comes out as the
/// rains come to be wholly out (`Place::rains_come`): the savanna's flowers of the rains, its
/// lilies and its morning glories, come up out of the dry ground with the first good rains, and
/// the grass is up over them as the ground has its fill; and the semi-desert's come up as its
/// little rain wets its ground, though it never fills it.
pub const RAINS_COME: f32 = 0.2;
/// How far either side of Gaussen's line a moment's rain is (mm in a month) for it to count as
/// dry or as wet by degrees, in how long a place's year is dry (`Place::dry_mark`): so that a
/// year whose rain runs along the line for a month or two, as the land between Los Angeles and
/// Phoenix's in its winter, is not dry for those months or wet for them all at once as it goes
/// a millimetre either way of it.
pub const ON_THE_LINE: f32 = 10.0;
/// How far under `WINTER_BELOW` a place's coldest month is (°C) for its winter to be its animals'
/// only lean part: a winter of a day or two does not take a long dry season from them at once, and
/// between the two the dry season goes as the winter deepens.
pub const DEEP_WINTER: f32 = 4.0;

/// A place's lean part of the year, when its animals keep otherwise (`Place::lean`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lean {
    /// its winter: its animals in their winter coats on their winter's ground (`Place::winter_at`)
    Winter,
    /// its high water: its animals off the land under it (`Place::high_water_at`)
    HighWater,
    /// its dry season: its animals on their ground for it (`Place::dry_at`)
    DrySeason,
}

impl Lean {
    /// What a place's two parts of the year are called, the rest of it and this, as the labels
    /// say when its animals are there.
    pub fn seasons(self) -> [&'static str; 2] {
        match self {
            Lean::Winter => ["in summer", "in winter"],
            Lean::HighWater => ["at low water", "at high water"],
            Lean::DrySeason => ["in the rains", "in the dry season"],
        }
    }
}

/// Of the way from a place's coldest month to its warmest, how far its coldest months reach
/// (`Place::coldest_at`): so that Madrid's run from the start of November to the end of March,
/// Bordeaux's from about the 7th of November to the end of March and Sacramento's from about the
/// 11th of November to the middle of March, when their cranes are there (`Animal::visits`:
/// GBIF's records, December 2026, nearly all from October to March, most from November to
/// February). A quarter would leave Sacramento's November out, a third would keep Madrid's into
/// April.
pub const COLDEST: f32 = 0.3;

/// Below this mean temperature (°C) a place is in its winter, as its animals are: in their
/// winter coats and on their winter ground. At Örnsköldsvik from about the end of October to the
/// start of April, as its snow lies on the low ground (terrain.wesl `conditions_ground`) give or take
/// a fortnight: the deer and the fox change their coats ahead of the snow.
pub const WINTER_BELOW: f32 = 2.0;

impl Place {
    /// A place of its months alone, kept `height` metres up on the catalogue's `rock`, its biome
    /// theirs by the globe's rule (`biome_of`), with no waters of its own: a station of the
    /// catalogue's (`Catalogue::stations`), or a cell of a game's land (conditions.rs `of_land`).
    #[allow(clippy::too_many_arguments)]
    pub fn of_months(name: String, latitude: f32, temperature: [f32; 12], rain: [f32; 12], height: f32, rock: String, realm: Option<Realm>, region: Option<Region>) -> Place {
        let biome = biome_of(&temperature, &rain, latitude >= 0.0);
        Place { name, biome, latitude, temperature, rain, height, base: 0.0, rock, realm, region, tides: false, inland: false, rises: None, hardpan: None, shaded: None, pan: 0.0, steppe: 0.0, spread: None }
    }

    /// Its climate, worked out from its months, and its realm, tides and spread with it, and
    /// whether it stands on the sand.
    pub fn climate(&self) -> Climate {
        Climate { realm: self.realm, region: self.region, tides: self.tides, sand: self.rock == SAND, spread: self.spread, ..Climate::of(self.latitude, &self.temperature, &self.rain) }
    }

    /// How high its months were kept above the showcase's sea where the place is shown as itself
    /// (`base`): the land above it is colder than the months, the land below warmer (sites.rs
    /// `cold_at`).
    pub fn station(&self) -> f32 {
        self.height - self.base
    }

    /// Whether the place is in its winter at a phase of the year (`WINTER_BELOW`).
    pub fn winter_at(&self, phase: f32) -> bool {
        self.temperature_at(phase) < WINTER_BELOW
    }

    /// Whether the place is in its coldest months at a phase of the year: the year's curve under
    /// 0.3 of the way from its coldest month to its warmest (`COLDEST`), when the birds that
    /// only winter there are there (`Animal::visits`).
    pub fn coldest_at(&self, phase: f32) -> bool {
        let (lo, hi) = self.temperature.iter().fold((f32::MAX, f32::MIN), |(lo, hi), &t| (lo.min(t), hi.max(t)));
        self.temperature_at(phase) < lo + COLDEST * (hi - lo)
    }

    /// Whether it is in its coldest months (`coldest_at`) at each of `n` steps of the year, at the
    /// middle of each: a game's places' visitors go by these (wildlife.rs), as their other
    /// animals by `lean_steps`.
    pub fn coldest_steps(&self, n: usize) -> Vec<bool> {
        (0..n).map(|k| self.coldest_at((k as f32 + 0.5) / n as f32)).collect()
    }

    /// Whether it has a winter at all: a month under `WINTER_BELOW` (read off the year's curve,
    /// the year is never colder than its coldest month: `year_curve`). Coalbrookdale's
    /// coldest is 4.3 °C and Ouro Preto's 15.4: neither has.
    pub fn has_winter(&self) -> bool {
        self.temperature.iter().any(|&t| t < WINTER_BELOW)
    }

    /// What its waters do to its land, for its kinds of ground (`Waters`): where its hardpan lies
    /// and its shaded slopes' forest stands, by their heights over the showcase's sea, or a
    /// planet's shares of them.
    pub fn waters(&self) -> Waters {
        let band = |heights: Option<[f32; 2]>, share: f32| match heights {
            Some(h) => Some(Band { heights: Some(h.map(|m| m - self.base)), share: 1.0 }),
            None => (share > 0.0).then_some(Band { heights: None, share }),
        };
        let shaded = band(self.shaded, self.steppe).map(|b| Shade::new(b, self.latitude));
        Waters { desert: self.climate().desert >= 0.5, sea: !self.inland && self.base == 0.0, rises: self.high_water(), hardpan: band(self.hardpan, self.pan), shaded }
    }

    /// How high its waters stand over its lowest land at a phase of the year, metres (`rises`,
    /// read off the year's curve), or nought where they do not rise.
    pub fn water_at(&self, phase: f32) -> f32 {
        self.rises.map_or(0.0, |r| year_at(&r, phase))
    }

    /// The most its waters rise over its lowest land in the year, metres, or nought where they do
    /// not: the land lower than this goes under them in their months.
    pub fn high_water(&self) -> f32 {
        self.rises.map_or(0.0, |r| r.iter().cloned().fold(0.0, f32::max))
    }

    /// Whether its waters are high at a phase of the year: over `HIGH` of their rise.
    pub fn high_water_at(&self, phase: f32) -> bool {
        self.rises.is_some() && self.water_at(phase) > HIGH * self.high_water()
    }

    /// Its lean part of the year, when its animals keep otherwise (`lean_at`), if it has one: its
    /// winter, where it has one; or else its high water, where its waters rise over its land; or
    /// else its dry season, where its year is dry by Gaussen's line long enough to have one and has
    /// rains besides (`dry_mark`). The Serengeti's June to September, when the wildebeest have gone off its plains
    /// to the north and the west; Ouro Preto's June to August and the Sundarbans' November to
    /// April too, whose animals keep the same ground the year round. Not Ballarat's, whose March
    /// alone is dry, nor Cairo's, every month of it dry.
    pub fn lean(&self) -> Option<Lean> {
        if self.has_winter() {
            Some(Lean::Winter)
        } else if self.rises.is_some() {
            Some(Lean::HighWater)
        } else if self.dry_mark().is_some() {
            Some(Lean::DrySeason)
        } else {
            None
        }
    }

    /// How dry its year is at a phase of it, by Gaussen's line: how far its rain (mm in a month) is
    /// under twice its mean temperature (°C), both read off the year's curve; dry over nought.
    pub fn dryness_at(&self, phase: f32) -> f32 {
        2.0 * self.temperature_at(phase) - self.rain_at(phase)
    }

    /// How dry its year is to be for it to be in its dry season (`dryness_at`), or none where it
    /// has none: nought where its year is dry as long as a dry season is (`DRY_SEASON`), its rains
    /// are as long as rains are (`RAINS`) and its winter is mild enough to leave it one
    /// (`DEEP_WINTER`), so that all its dry part is its dry season; and, as its dry part, its rains
    /// or its mildness are short of that, so much higher that its dry season is so much shorter,
    /// the driest of its dry part, and none at all where any of them is short enough. Its dry part
    /// is all the time its year is dry, together: where two dry spells come together as the rain
    /// between them fails, the dry season of the two goes over to that of the one a little at a
    /// time (Pink 3), where it had gone by each spell's own length; and where its dryness is much
    /// the same through its dry part, as a desert's edge, its dry season shortens as its rains
    /// do, a little at a time, and not all at once as it passes the year's dryness.
    pub fn dry_mark(&self) -> Option<f32> {
        let coldest = self.temperature.iter().cloned().fold(f32::MAX, f32::min);
        let mild = 1.0 - smoothstep(0.0, DEEP_WINTER, WINTER_BELOW - coldest);
        if mild <= 0.0 {
            return None;
        }
        const STEPS: usize = 96;
        let o: [f32; STEPS] = std::array::from_fn(|k| self.dryness_at(k as f32 / STEPS as f32));
        // how many months it is dry
        let dry = o.iter().map(|&d| smoothstep(-ON_THE_LINE, ON_THE_LINE, d)).sum::<f32>() * 12.0 / STEPS as f32;
        let kept = smoothstep(DRY_SEASON[0], DRY_SEASON[1], dry) * smoothstep(RAINS[0], RAINS[1], 12.0 - dry) * mild;
        if kept <= 0.0 {
            return None;
        }
        // so dry that as many steps are drier as its dry season is long
        let mut by = o;
        by.sort_by(|a, b| b.total_cmp(a));
        let n = (kept * dry * STEPS as f32 / 12.0).min((STEPS - 1) as f32);
        let i = n as usize;
        Some((by[i] + (by[(i + 1).min(STEPS - 1)] - by[i]) * (n - i as f32)).max(0.0))
    }

    /// Whether its lean part is a dry season (`lean`), for its animals (`dry_at`).
    pub fn has_dry_season(&self) -> bool {
        self.lean() == Some(Lean::DrySeason)
    }

    /// Whether it is in a dry season at a phase of the year: drier than its mark (`dry_mark`). The
    /// Serengeti's from about the 1st of June to the 12th of October.
    pub fn dry_at(&self, phase: f32) -> bool {
        self.dry_mark().is_some_and(|mark| self.dryness_at(phase) > mark)
    }

    /// Whether it has a lean part of its year (`lean`).
    pub fn has_lean(&self) -> bool {
        self.lean().is_some()
    }

    /// Whether it is in its lean part at a phase of the year (`lean`): its winter, as its animals'
    /// winter coats and their winter's ground go by (`winter_at`), or a dry season where its winter
    /// is short enough to leave it one (`DEEP_WINTER`); its high water (`high_water_at`), when its
    /// animals keep off the land under it; or its dry season (`dry_at`), when they keep to their
    /// ground for it.
    pub fn lean_at(&self, phase: f32) -> bool {
        self.lean_by(phase, self.dry_mark())
    }

    /// Whether it is in its lean part (`lean_at`) at each of `n` steps of the year, at the middle
    /// of each, its dry season's mark (`dry_mark`) read once for all of them: a game's places'
    /// animals go by these (wildlife.rs).
    pub fn lean_steps(&self, n: usize) -> Vec<bool> {
        let mark = self.dry_mark();
        (0..n).map(|k| self.lean_by((k as f32 + 0.5) / n as f32, mark)).collect()
    }

    /// `lean_at`, with its dry season's mark (`dry_mark`) read already.
    fn lean_by(&self, phase: f32, mark: Option<f32>) -> bool {
        // (as `lean` goes)
        let dry = || mark.is_some_and(|m| self.dryness_at(phase) > m);
        if self.has_winter() {
            self.winter_at(phase) || dry()
        } else if self.rises.is_some() {
            self.high_water_at(phase)
        } else {
            dry()
        }
    }

    /// What its two parts of the year are called, the rest of it and its lean part (`Lean::seasons`);
    /// none where it has no lean part, and its animals are the same the year round.
    pub fn seasons(&self) -> Option<[&'static str; 2]> {
        self.lean().map(Lean::seasons)
    }

    /// The mean temperature at a phase of the year (0 midwinter, 0.5 midsummer), read off the
    /// year's curve through its months (`year_at`) as the ground's shader reads it (terrain.wesl
    /// `conditions_ground`).
    pub fn temperature_at(&self, phase: f32) -> f32 {
        year_at(&self.temperature, phase)
    }

    /// Its rain at a phase of the year, as mm in a month, read off the year's curve.
    pub fn rain_at(&self, phase: f32) -> f32 {
        year_at(&self.rain, phase)
    }

    /// How far a plant drawn with its flowers or its fruit shows them at a phase of the year, 0 to
    /// 1, on land `cold` degrees colder than the place's months (`Blooms`): by the months' warmth
    /// (`bloom`), or across the warmest weeks (`across`), or through the rains, wholly outside the
    /// place's dry seasons and not at all in them, wherever its land (`dry_at`). A place with no dry
    /// season has the rains the year round; or as its rains come (`rains_come`).
    pub fn shows(&self, blooms: Blooms, phase: f32, cold: f32) -> f32 {
        match blooms {
            Blooms::Warmth(w) => self.bloom(w, phase, cold),
            Blooms::Across(w) => self.across(w, phase, cold),
            Blooms::Rains => (!self.dry_at(phase)) as u8 as f32,
            Blooms::RainsCome => self.rains_come(phase, cold),
        }
    }

    /// How far a plant or a flower that comes out as the rains come is out at a phase of the year,
    /// 0 to 1, on land `cold` degrees colder than the place's months: as fast as its ground is
    /// filling with the water to grow in (`water_year`, as fast as the year's curve through it
    /// rises: from none to `RAINS_COME` a month), and as the month is warm enough to grow in
    /// (`warm_enough`), as the ground's shader has its drifts come out (terrain.wesl
    /// `rains_come`). A place whose ground has the water the year round, or never any, has none
    /// out, and one whose ground fills slowly has them out the longer and the fewer. The
    /// Serengeti's from the middle of November, with the short rains, and again as the long rains
    /// come at the turn of February and March;
    /// Tadoba's in late June, with the monsoon; Kimberley's in the late summer, as its rains wet
    /// the semi-desert's ground; and the Mediterranean's in its autumn, as its first rains fill
    /// the ground.
    pub fn rains_come(&self, phase: f32, cold: f32) -> f32 {
        let [_, filling] = year_curve(&self.water_year(), phase);
        smoothstep(0.0, RAINS_COME, filling) * warm_enough(self.temperature_at(phase) - cold)
    }

    /// How far a kind of its ground has the water to grow in at a phase of the year, 0 to 1: as its
    /// months have it (`water_year`, read off the year's curve), or wholly as far as it is a
    /// desert's floodplain's watered ground (`watered`), as the ground's shader greens it
    /// (terrain.wesl `water_on`).
    pub fn water_on(&self, site: Site, phase: f32) -> f32 {
        let w = year_at(&self.water_year(), phase);
        w + (1.0 - w) * watered(&self.climate(), site)
    }

    /// How far a flower of the ground is out on a kind of ground at a phase of the year, 0 to 1, on
    /// land `cold` degrees colder than the place's months: as its `blooms` say (`shows`), and, one
    /// that goes by the months' warmth, only as far as that ground has the water to grow in
    /// (`water_on`), as the grass greens with it, as the ground's shader draws it (terrain.wesl
    /// `conditions_ground`). So the Cape's spring flowers, out at the end of its wet winter, are
    /// not out in the Highveld's dry winter at the same warmth, nor a meadow's in a summer's
    /// drought; and the Tarim's luobuma is out on the floodplain its river waters, though its
    /// months are a desert's. One that comes out as the rains come comes with the water; and one
    /// whose roots are deep (`deep`, `Flower::deep`) is out in its weeks however dry its ground,
    /// as Astrakhan's harmal is in its June.
    pub fn flower_on(&self, blooms: Blooms, deep: bool, site: Site, phase: f32, cold: f32) -> f32 {
        let out = self.shows(blooms, phase, cold);
        match blooms {
            Blooms::Warmth(_) | Blooms::Across(_) if !deep => out * self.water_on(site, phase),
            _ => out,
        }
    }

    /// How far a plant or a flower that shows its flowers or its fruit through `blooms` (°C) shows
    /// them at a phase of the year, 0 to 1, on land `cold` degrees colder than the place's months
    /// (sites.rs `cold_at`). Where `blooms` runs from the lower to the higher, while the year rises
    /// (`rising`), from the first mark to the second, coming out over its first two degrees and
    /// over by the second. As the ground's shader has its flower's drifts bloom (terrain.wesl
    /// `conditions_ground`): Ballarat's wattles are gold from late July to the middle of October,
    /// a month later on its hills.
    ///
    /// Where `blooms` runs from the higher to the lower, a flower of the ground of the late summer
    /// is in flower, and a plant drawn with its fruit (isostate-gen flora.rs `Form::fruits`) in
    /// fruit, while the year falls, from the first mark to the second, coming over its first two
    /// degrees and gone by the second; and later on colder land, which the summer's warmth takes
    /// the longer to bring on, or to ripen. Cairo's dates hang red and yellow from the middle of
    /// August, as the year turns from its warmest, to the middle of October; Hustai's fringed
    /// sagewort is yellow with its flowers from early August into September.
    pub fn bloom(&self, [from, to]: [f32; 2], phase: f32, cold: f32) -> f32 {
        if from > to {
            let t = self.temperature_at(phase) + cold;
            return rising(&self.temperature, phase, false) * smoothstep(from, from - 2.0, t) * (1.0 - smoothstep(to + 2.0, to, t));
        }
        let t = self.temperature_at(phase) - cold;
        rising(&self.temperature, phase, true) * smoothstep(from, from + 2.0, t) * (1.0 - smoothstep(to - 2.0, to, t))
    }

    /// How far a flower out across the warmest weeks (`Blooms::Across`) is out at a phase of the
    /// year, 0 to 1, on land `cold` degrees colder than the place's months: from as the months warm
    /// through `warm` (°C), coming out over its first two degrees, across the top of the year,
    /// until they cool through `cool`, going over in the two degrees before it. The mark it is out
    /// over goes from the one to the other as the year turns at its top, as fast as the year goes
    /// from rising to falling (`heading`), so that it is out all through the warmest weeks, either
    /// side of the top of the year, where one out as the months warm is out only before it and one
    /// out as they cool only after it (`bloom`); later on colder land at either end, as those are;
    /// and none where the
    /// year hardly swings (`SWING`). The fireweed of the boreal forest, out from late June, as the
    /// months warm through 12 °C, to the end of August, as they cool through 11 (Considering 5 of
    /// Lexi's lists of 14 December 2026). As the ground's shader has it (terrain.wesl
    /// `in_flower`).
    pub fn across(&self, [warm, cool]: [f32; 2], phase: f32, cold: f32) -> f32 {
        let [up, swung] = heading(&self.temperature, phase);
        let mark = cool + (warm - cool) * up;
        swung * smoothstep(mark, mark + 2.0, self.temperature_at(phase) - cold * (2.0 * up - 1.0))
    }

    /// How far the snow lies on its level ground at a phase of the year, 0 to 1, on land `cold`
    /// degrees colder than its months, as the ground's shader lays it (terrain.wesl
    /// `snow_lying`): as deep as has fallen since the year was last above freezing, each month
    /// back adding what fell in it as far as it was under freezing (from 2 °C over it to 2 under),
    /// read between the months' middles as far from the one to the next as the year has gone, and
    /// what is falling now; lying where the year is below freezing, and in a thaw (as fast as the
    /// year warms: `year_curve`) not until it is a few degrees above, the more the deeper it lies.
    #[cfg(test)]
    pub fn snow_at(&self, phase: f32, cold: f32) -> f32 {
        let (t, r) = (&self.temperature, &self.rain);
        let [now, rise] = year_curve(t, phase);
        let thaw = smoothstep(0.0, 1.0, rise);
        let u = (phase + 0.976).rem_euclid(1.0) * 12.0 - 0.5;
        let a = (u.floor() as i32).rem_euclid(12) as usize;
        let by = |m: usize| {
            let (mut fallen, mut keep) = (0.0, 1.0);
            for q in 0..12 {
                let i = (m + 12 - q) % 12;
                let lies = smoothstep(2.0, -2.0, t[i] - cold);
                fallen += r[i] * lies * keep;
                keep *= if q == 0 { lies + (1.0 - lies) * thaw } else { lies };
                if keep < 0.01 {
                    break;
                }
            }
            fallen
        };
        let fallen = self.rain_at(phase) + by(a) + (by((a + 1) % 12) - by(a)) * (u - u.floor());
        let melt = thaw * (0.25 * fallen.sqrt()).clamp(0.0, 4.0);
        smoothstep(1.0 + melt, -3.0 + melt, now - cold) * smoothstep(4.0, 24.0, fallen)
    }

    /// When the broadleaf trees come into leaf here, turn, are gold and are bare, from its
    /// months (`Leafing`), or none where they keep their leaves the year round (`ever_in_leaf`),
    /// or the year is never warm enough to leaf in. They go by its cold, or by its dry season, or
    /// so much by each as its winter is mild (`Leafing::MILD`), read as one: each of the two in
    /// steps from its mark of bare to its mark of turning, the cold's in degrees and the dry
    /// season's in how full the ground's store of water is (`Place::store_year`), so much of each,
    /// and its marks so much of each (`Place::leaf_year`). So that the land between a place whose
    /// trees shed in its winter and one whose trees shed in its dry season goes over from the one
    /// to the other a little at a time, as its winter grows milder (Pink 3, Lexi, 9 December
    /// 2026: "work on fixing areas between biomes to be smooth"), where at 10 °C it went over at
    /// once.
    ///
    /// By its cold, a mild winter's trees shed all the same: each mark is set no lower than the
    /// coldest month lets the year pass it (Coalbrookdale's coldest month is 4.3 °C; its oaks are
    /// bare by early December); and where the summer is short and cool, each mark is set no higher
    /// than its warmest month lets the year reach it (`SHORT`): Svalbard's warmest month is 7.0 °C,
    /// and its polar willow comes into leaf about the middle of June, a fortnight after the snow,
    /// and is yellow by the end of August. By its dry season, ground watered the year round has no
    /// dry season, however little the rain: where the tides come (`Place::tides`; by the rain alone
    /// the Sundarbans' gewa would be bare from the middle of December to June, where it is leafless
    /// for a few weeks about March, before it flowers), and as far as it is a desert's, whose
    /// river waters its floodplain (`Climate::desert`: Cairo's trees stand on it, in leaf).
    pub fn leafing(&self) -> Option<Leafing> {
        self.leaves().most()
    }

    /// Whether its broadleaves keep their leaves the year round (`leafing`): its cold and its dry
    /// season, read as one, never fall as far as their mark of turning, as at Singapore, at Cairo
    /// on its river's watered ground, and in the Sundarbans, whose tides water the ground through
    /// its dry season. A place too cold to leaf in has none, and is not so.
    pub fn ever_in_leaf(&self) -> bool {
        self.leaves() == Leaves::Evergreen
    }

    /// The broadleaves' year by the dry season alone, as where the winter is too mild to shed in
    /// and nothing waters the ground through it (Ouro Preto's, whose ipê is bare and in flower in
    /// August): by how full the ground's store of water is (`Leafing::STORE`, `store_year`), the
    /// leaves turning as the store empties, at their dullest and down as it runs dry, and out as
    /// the rains fill it again (`Leafing::WET`). None where it never runs low enough to turn them.
    #[cfg(test)]
    pub fn dry_year(&self) -> Option<Leafing> {
        self.leaf_year(1.0, 0.0, OwnYear::PLACE).most()
    }

    fn leaves(&self) -> Leaves {
        self.leaves_by(Leafing::STORE)
    }

    /// Its broadleaves through the year (`leafing`), those whose roots reach a store of water of
    /// `roots` mm (`Plant::roots`; `Leafing::STORE` the most of them): each tree by its year, or
    /// where the year has two lows about as low, by the year from the one or from the other
    /// (`Leaves::tree`).
    pub fn leaves_by(&self, roots: f32) -> Leaves {
        self.leaves_of(roots.into())
    }

    /// Its broadleaves through the year (`leaves_by`) of a year of their own (`OwnYear`): their
    /// roots reaching a store of `roots` mm, and, by their dry season, coming into leaf `ahead`
    /// days before that store's filling would put them out (`Plant::ahead`): read as it will be so
    /// many days on, where that is fuller than it is, as the rains come, and as it is while it
    /// empties, so that they turn and are bare as before.
    pub fn leaves_of(&self, own: OwnYear) -> Leaves {
        let coldest = self.temperature.iter().cloned().fold(f32::MAX, f32::min);
        let mild = smoothstep(Leafing::MILD[0], Leafing::MILD[1], coldest);
        let watered = if self.tides { 1.0 } else { self.climate().desert };
        self.leaf_year(mild, watered, own)
    }

    /// Its broadleaves' year, `mild` (0 to 1) by its dry season and the rest by its cold, its
    /// ground `watered` so far the year round, of a year of their own (`leaves_of`).
    fn leaf_year(&self, mild: f32, watered: f32, OwnYear { roots, ahead }: OwnYear) -> Leaves {
        let coldest = self.temperature.iter().cloned().fold(f32::MAX, f32::min);
        let warmest = self.temperature.iter().cloned().fold(f32::MIN, f32::max);
        let [out_below, turn_below, gold_below, bare_below] = Leafing::SHORT.map(|d| warmest - d);
        if out_below <= 0.0 {
            return Leaves::Bare;
        }
        // the cold's marks, °C, and the store's, of full; each read in steps from its mark of bare
        // (nought) to its mark of turning (one)
        let bare = Leafing::BARE.max(coldest + 1.0).min(bare_below);
        let gold = Leafing::GOLD.max(bare + 1.5).min(gold_below);
        let turn = Leafing::TURN.max(gold + 1.0).min(turn_below);
        let out = Leafing::OUT.max(bare + 1.0).min(out_below);
        let [w_out, w_turn, w_gold, w_bare] = Leafing::WET;
        let by_cold = |t: f32| ((t - bare) / (turn - bare)).min(Leafing::CAP);
        let by_store = |s: f32| ((s - w_bare) / (w_turn - w_bare)).min(Leafing::CAP);
        let store = self.store_year_of(roots);
        let drive = |phase: f32| {
            let cold = by_cold(self.temperature_at(phase));
            let dry = by_store(year_at(&store, phase).max(year_at(&store, phase + ahead / 365.0)));
            let dry = dry + (Leafing::CAP - dry) * watered;
            cold + (dry - cold) * mild
        };
        let mark = |cold: f32, dry: f32| by_cold(cold) + (by_store(dry) - by_cold(cold)) * mild;
        year_of(drive, [mark(out, w_out), 1.0, mark(gold, w_gold), 0.0], smoothstep(0.0, Leafing::REACH, out_below))
    }

    /// How full the ground's store of water is (`Leafing::STORE`) in the middle of each month,
    /// 0 to 1: each month's rain going in and its evaporation (Thornthwaite's, as `Climate::of`
    /// works it out) coming out.
    pub fn store_year(&self) -> [f32; 12] {
        self.store_year_of(Leafing::STORE)
    }

    /// How full a store of water of `full` mm is in the middle of each month, as `store_year`'s:
    /// the ground as deep as a tree's roots reach (`Plant::roots`). A store deeper than the
    /// place's own is only as deep as the rains wet the ground, the most it holds in the year,
    /// and no shallower than the place's own: where they never fill it, the roots below what they
    /// wet find nothing, and a tree whose roots reach deeper is no drier for it than the trees
    /// round it; where they never fill even the place's own store, it is as full as theirs is.
    fn store_year_of(&self, full: f32) -> [f32; 12] {
        let evaporation = thornthwaite(&self.temperature, self.latitude);
        let mut store = full;
        let mut ends = [0.0f32; 12];
        // round the year three times, so that January starts from the December before it
        for _ in 0..3 {
            for m in 0..12 {
                store = (store + self.rain[m] - evaporation[m]).clamp(0.0, full);
                ends[m] = store;
            }
        }
        let held = if full > Leafing::STORE { ends.iter().cloned().fold(0.0, f32::max).clamp(Leafing::STORE, full) } else { full };
        // how full it is in the middle of each month: halfway from the month before's end to its
        // own
        std::array::from_fn(|m| 0.5 * (ends[(m + 11) % 12] + ends[m]) / held)
    }

    /// How far the middle of each month has the water to grow in, 0 to 1 (the ground's shader
    /// reads between the months' middles, and greens the ground as far as each month is also
    /// warm enough: terrain.wesl `conditions_ground`). Where the winter is cold, by the month's own
    /// rain against its warmth (Gaussen's line, a month whose rain in mm is under twice its mean
    /// in °C being dry: from half to 1.2 times that); where it is mild, by how full the ground's
    /// store of water is (`store_year`, from a quarter to 0.6 of it), which the rains fill slowly
    /// and a dry season empties, so that Ouro Preto's campo is not greened by September's first
    /// showers a month before the ground has the water for it, nor Rome's by the first of the
    /// autumn's, or by a run of wet months, whichever is the more: the month and the one before
    /// it each with rain of half its evaporation or more, and wholly so with all of it
    /// (Thornthwaite's, as the store's), the grass greening with the rains though they never fill
    /// the store, as the Serengeti's, 73 to 124 mm a month from December to May against some 80 of
    /// evaporation, green its plains; between the two as the coldest month goes from 5 to 10 °C.
    /// (A cold winter's summer is not judged by the store, whose evaporation would brown
    /// Coalbrookdale's grass every August.)
    pub fn water_year(&self) -> [f32; 12] {
        let store = self.store_year();
        let evaporation = thornthwaite(&self.temperature, self.latitude);
        let wet: [f32; 12] = std::array::from_fn(|m| if evaporation[m] > 0.0 { smoothstep(0.5, 1.0, self.rain[m] / evaporation[m]) } else { 1.0 });
        let coldest = self.temperature.iter().cloned().fold(f32::MAX, f32::min);
        let mild = smoothstep(5.0, 10.0, coldest);
        std::array::from_fn(|m| {
            let by_rain = smoothstep(0.5, 1.2, self.rain[m] / (2.0 * self.temperature[m]).max(1.0));
            let by_store = smoothstep(0.25, 0.6, store[m]);
            let by_run = wet[m].min(wet[(m + 11) % 12]);
            by_rain + (by_store.max(by_run) - by_rain) * mild
        })
    }
}

/// 0 below `a`, 1 above `b`, and smoothly between, as a shader's `smoothstep`.
pub fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// How warm a month is for the open ground to grow in, 0 to 1 (from -2 to 8 °C: the ground's
/// shader's, terrain.wesl `conditions_ground`).
pub fn warm_enough(temperature: f32) -> f32 {
    smoothstep(-2.0, 8.0, temperature)
}

/// The phase of the year at the middle of a month (0 January), where `year_at` reads that
/// month's own value.
pub fn middle_of(month: usize) -> f32 {
    phase_of((month as f32 + 0.5) / 12.0)
}

/// Midwinter, the 21st of December, as a date of the calendar's year (0 its turn, the 1st of
/// January): a phase of the year here is from it (`middle_of`, `year_at`).
pub const MIDWINTER: f32 = 0.976;

/// The phase of the year (0 midwinter) on a date of the calendar's year (0 its turn), as a game's
/// clock goes (main.rs `SeasonClock`, region_year.rs): what the living land is read at, so that its
/// trees come out, its flowers open and its animals move on the day the top bar names, and not
/// nine days after it.
pub fn phase_of(date: f32) -> f32 {
    (date - MIDWINTER).rem_euclid(1.0)
}

/// Twelve months' values at a phase of the year (0 midwinter, the 21st of December), read off
/// the year's curve through them (`year_curve`).
pub fn year_at(months: &[f32; 12], phase: f32) -> f32 {
    year_curve(months, phase)[0]
}

/// The year's curve through twelve months' values at a phase of the year, and how fast it rises
/// there, in their unit a month (Pink 3, Lexi, 9 December 2026: "use a continuous year rather than
/// numbered months"): each month's own value at its middle (`middle_of`), and between two middles
/// a cubic that runs on into the next with no corner at either and never goes past either month's
/// value (Fritsch and Carlson's, 1980: where the months rise or fall through a middle, it rises or
/// falls there as the two either side of it do, and where a month is the highest or the lowest of
/// its neighbours, it is flat there). So the year has no corner at a month's middle, as it had
/// read in straight lines between them; its lowest is its coldest month's middle; and its rain is
/// never under nought. The twelve numbers are what the normals give and what the planet's climate
/// works out (isostate-globe `climate::months_at`), and the curve keeps to each: a curve of their
/// mean and two or three harmonics (Pink 3's first thought) was off them by as much as 0.75 °C in
/// Yakutsk's and Svalbard's months of thaw and frost. As the ground's shader reads it
/// (terrain.wesl `year_curve`).
pub fn year_curve(months: &[f32; 12], phase: f32) -> [f32; 2] {
    let u = (phase + 0.976).rem_euclid(1.0) * 12.0 - 0.5;
    let f = u.floor();
    let t = u - f;
    let a = (f as i32).rem_euclid(12) as usize;
    let v = |k: usize| months[(a + k) % 12];
    let (p0, p1) = (v(0), v(1));
    let (d0, d1, d2) = (p0 - v(11), p1 - p0, v(2) - p1);
    let tangent = |x: f32, y: f32| if x * y > 0.0 { 2.0 * x * y / (x + y) } else { 0.0 };
    let (m0, m1) = (tangent(d0, d1), tangent(d1, d2));
    let (t2, t3) = (t * t, t * t * t);
    let value = (2.0 * t3 - 3.0 * t2 + 1.0) * p0 + (t3 - 2.0 * t2 + t) * m0 + (3.0 * t2 - 2.0 * t3) * p1 + (t3 - t2) * m1;
    let slope = 6.0 * (t2 - t) * (p0 - p1) + (3.0 * t2 - 4.0 * t + 1.0) * m0 + (3.0 * t2 - 2.0 * t) * m1;
    [value, slope]
}

/// How far a year's first harmonic swings either way of its mean (°C) for its flowers that open
/// as it warms to open not at all, and wholly (`rising`): Manaus's swings 0.9 °C, the Serengeti's
/// 1.2, Darwin's 2.0, Tadoba's 4.8 and Svalbard's 9.3.
pub const SWING: [f32; 2] = [0.5, 1.5];

/// How fast the year warms (°C a month) for it to be rising wholly (`rising`), from not at all
/// where it is level: so that a run of months as warm as each other (the Serengeti's January to
/// March, 21.9 °C each) is neither rising nor falling, and the land beside it, a little warmer
/// in March, not rising through all of it at once. Doñana's year rises 0.16 °C a month a day
/// after its coldest month's middle.
pub const RISING: f32 = 0.1;

/// The year's main swing in twelve months: how far their first harmonic swings either way of their
/// mean, and the phase of the year at its crest.
pub fn swing(months: &[f32; 12]) -> (f32, f32) {
    let (mut a, mut b) = (0.0f32, 0.0f32);
    for (m, &v) in months.iter().enumerate() {
        let x = std::f32::consts::TAU * middle_of(m);
        a += v * x.cos();
        b += v * x.sin();
    }
    (a.hypot(b) / 6.0, (b.atan2(a) / std::f32::consts::TAU).rem_euclid(1.0))
}

/// Which way twelve months are going at a phase of the year, and how far they swing at all, each
/// 0 to 1: 1 where the year's curve rises as fast as `RISING` or faster, 0 where it falls as fast,
/// and between as it turns at its top and its bottom, a half where it is level; and as far as the
/// year swings either way of its mean (`SWING`), as `rising` has it. A flower out across the
/// warmest weeks goes by them (`Place::across`), as the ground's shader does (terrain.wesl
/// `year_turn`'s last two numbers).
pub fn heading(months: &[f32; 12], phase: f32) -> [f32; 2] {
    [smoothstep(-RISING, RISING, year_curve(months, phase)[1]), smoothstep(SWING[0], SWING[1], swing(months).0)]
}

/// How far twelve months are on the year's rise at a phase of the year (`up`), or on its fall, 0
/// to 1: as fast as the year's own curve rises there (or falls: `RISING`), on the half of the year
/// its main swing rises through, from its trough to its crest (or falls through), or within a
/// month of it; and as far as the year swings at all (`SWING`). Its main swing is its first
/// harmonic, how it goes once round the year, whose trough and crest may be a fortnight from the
/// coldest and warmest months' middles (Doñana's coldest month is January, its swing's trough the
/// 28th): Tadoba's monsoon cools its summer, and its September is half a degree over its August
/// in the middle of the rains, and its year rises once all the same, from about the end of
/// November to the end of May, its semal in flower on its bare branches in February and March
/// alone. And it moves as little as the months do, where the year's coldest or warmest month might be May at one place
/// and July at the next (Pink 3): a year on the equator, as warm in one month as the next, has no
/// spring for a flower to open in, nor the land between two places either side of it, and its
/// flowers that open as the year warms open the less, the less it swings. As the ground's shader
/// reads it (terrain.wesl `conditions_ground`).
pub fn rising(months: &[f32; 12], phase: f32, up: bool) -> f32 {
    const EITHER_SIDE: f32 = 1.0 / 12.0;
    let (swing, crest) = swing(months);
    let since = (phase - crest).rem_euclid(1.0);
    let slope = year_curve(months, phase)[1];
    let on = if up { since >= 0.5 - EITHER_SIDE || since < EITHER_SIDE } else { since < 0.5 + EITHER_SIDE || since >= 1.0 - EITHER_SIDE };
    if !on {
        return 0.0;
    }
    smoothstep(0.0, RISING, if up { slope } else { -slope }) * smoothstep(SWING[0], SWING[1], swing)
}

/// A place's broadleaves through the year (`Place::leaves_by`): in leaf the year round, bare the
/// year round, or the years of them its trees go by, each with the share of the trees that go by
/// it, the most first (`year_of`): one year, as a rule, and two or more where its year has two lows
/// about as low as each other, or rises only a little way past the mark of coming out before it
/// falls under it again (`None` for those kept in leaf the year round, where a second low is no
/// lower than their mark of gold).
#[derive(Clone, Debug, PartialEq)]
pub enum Leaves {
    Evergreen,
    Bare,
    Year(Vec<(Option<Leafing>, f32)>),
}

impl Leaves {
    /// The year one of the trees goes by, by a number of its own (`coin`, 0 to 1): each of the
    /// years for as many of them as its share.
    pub fn tree(&self, coin: f32) -> Leaves {
        match self {
            Leaves::Year(years) => by_share(years, coin).copied().flatten().map_or(Leaves::Evergreen, |y| Leaves::Year(vec![(Some(y), 1.0)])),
            other => other.clone(),
        }
    }

    /// The year most of its trees go by (`Place::leafing`).
    pub fn most(&self) -> Option<Leafing> {
        match self {
            Leaves::Year(years) => years.iter().find_map(|&(y, _)| y),
            _ => None,
        }
    }
}

/// A year of the leaves from something read through it (`at`, by the phase of the year, in steps
/// from its mark of bare, nought, to its mark of turning, one) and its marks of coming out and of
/// gold in those steps: from where it is lowest in the year, out where it rises past the mark of
/// coming out, and turning, gold and bare where it falls past those marks for the last time before
/// it is lowest again (a dip in its summer, as a store of water running low before the rains fill
/// it, does not turn them, however near it comes to the mark). Where it never
/// falls to the mark of gold they keep their leaves, and where it never rises to the mark of coming
/// out they never come out. Each mark goes over to what lies either side of it a little at a time,
/// so that a year a little drier or colder than the next has its leaves a little longer turned or
/// bare, and not a season of them where the next has none (Pink 3):
/// - where it falls only part of the way from gold to bare, the leaves turn only so far, and come
///   out new as it rises again (`Leafing::depth`);
/// - where it falls barely under the mark of bare, they come out as it rises again, and wait for
///   the mark of coming out only where it falls well under it (`Leafing::DEEP`);
/// - where it never rises to the mark of turning, they turn from its highest;
/// - where it rises only part of the way from its lowest (or from its mark of coming out) to the
///   mark of turning, or the summer is only so far warm enough for them (`reach`), their year is
///   only so far from staying as it lies at its lowest (`Leafing::rise`).
///
/// Its lowest is where it starts to rise from it, where it lies there a while (a store of water
/// run dry: `Place::store_year`).
///
/// Where the year has two lows about as low as each other (a cool winter and a dry summer, as
/// between Rome and Marrakech, or two dry seasons, as between Darwin and Tadoba), its trees go so
/// many by a year from the one and so many by a year from the other, each so many as it is low
/// (Pink 3): half by each where the two are as low, and none by the second where it is
/// `Leafing::NEAR` less low than the lowest; and fewer by it where the year rises from it, before
/// it falls as low again, less than it lies over the lowest (a dip on the way down to the lowest,
/// and not a season of its own), none where it barely rises from it (`Leafing::DIP`). Three lows
/// about as low share them three ways. And where the year, after a low, rises only a little way
/// past the mark of coming out before it falls under it again (a short wet season before the long
/// one, as between Darwin and Tadoba, or a false start to the rains), so many of the trees come out
/// then as it rises past it, all of them where it rises `Leafing::FLUSH` past it, and the rest wait
/// for the next time it does, as many as it falls back toward the mark of bare in between
/// (`year_from`). So that the land between a place whose leaves fall at the one low and a place
/// whose leaves fall at the other goes over from the one to the other a little at a time, where it
/// went over at once as the second grew the lower. (A share under a thousandth is none.)
fn year_of(at: impl Fn(f32) -> f32, marks: [f32; 4], reach: f32) -> Leaves {
    let g: Vec<f32> = (0..YEAR_STEPS).map(|k| at(k as f32 / YEAR_STEPS as f32)).collect();
    let lowest = g.iter().cloned().fold(f32::MAX, f32::min);
    let first = (0..YEAR_STEPS).find(|&k| g[k] == lowest).unwrap_or(0);
    let years = match year_from(&g, first, marks, reach) {
        Leaves::Year(years) => years,
        other => return other,
    };
    // its other lows, each counted by how low it is, and by how far the year rises from it before
    // it falls lower again, the less of the two ways round (a dip it barely rises from is none;
    // where two lie as low, the later is the higher, so that one of a dry season's steps that its
    // store lies empty through counts, and not each of them)
    let lows = lows(&g);
    let higher = |k: usize, s: usize| g[k] > g[s] || (g[k] == g[s] && k > s);
    let rises_from = |s: usize| {
        let round = |way: &dyn Fn(usize) -> usize| (1..YEAR_STEPS).map(way).take_while(|&k| higher(k, s)).map(|k| g[k]).fold(g[s], f32::max);
        round(&|d| (s + d) % YEAR_STEPS).min(round(&|d| (s + YEAR_STEPS - d) % YEAR_STEPS)) - g[s]
    };
    let others: Vec<(usize, f32)> = lows
        .iter()
        .filter(|&&(s, e)| (first + YEAR_STEPS - s) % YEAR_STEPS > (e + YEAR_STEPS - s) % YEAR_STEPS)
        .map(|&(s, _)| {
            let over = g[s] - lowest;
            (s, (1.0 - smoothstep(0.0, Leafing::NEAR, over)) * smoothstep(0.0, over.max(Leafing::DIP), rises_from(s)))
        })
        .filter(|&(_, w)| w > 0.0)
        .collect();
    let all = 1.0 + others.iter().map(|o| o.1).sum::<f32>();
    let mut years: Vec<(Option<Leafing>, f32)> = years.into_iter().map(|(y, u)| (y, u / all)).collect();
    for (s, w) in others {
        match year_from(&g, s, marks, reach) {
            Leaves::Year(more) => years.extend(more.into_iter().map(|(y, u)| (y, u * w / all))),
            Leaves::Evergreen => years.push((None, w / all)),
            Leaves::Bare => {}
        }
    }
    years.retain(|&(_, u)| u >= 0.001);
    years.sort_by(|a, b| b.1.total_cmp(&a.1));
    Leaves::Year(years)
}

/// How many steps of the year a year of the leaves is read at (`year_of`): four to a day.
const YEAR_STEPS: usize = 1460;

/// Where a year (read round it, `YEAR_STEPS`) lies lowest about it: the first and the last step of
/// each run of steps it falls to, lies level along and rises from.
fn lows(g: &[f32]) -> Vec<(usize, usize)> {
    let n = g.len();
    (0..n)
        .filter(|&k| g[(k + n - 1) % n] > g[k])
        .filter_map(|k| {
            let end = (k..k + n - 1).find(|&j| g[(j + 1) % n] != g[k]).map_or(k, |j| j % n);
            (g[(end + 1) % n] > g[k]).then_some((k, end))
        })
        .collect()
}

/// A year of the leaves (`year_of`) from one of its lows, the step `from` that lies in it.
fn year_from(g: &[f32], from: usize, [out_at, turn_at, gold_at, bare_at]: [f32; 4], reach: f32) -> Leaves {
    const STEPS: usize = YEAR_STEPS;
    let at = |k: usize| g[k % STEPS];
    let lowest = g[from];
    // (where it lies a while about its lowest, as flat as it lies, a hundredth of the way from
    // bare to turning either way: where it rises from there)
    const FLAT: f32 = 0.01;
    let low = (from..from + STEPS).find(|&k| g[(k + 1) % STEPS] > lowest + FLAT).map_or(from, |k| k % STEPS);
    if lowest >= gold_at {
        return Leaves::Evergreen;
    }
    // (the steps counted on from the lowest, to the next; where it passes a mark, in a line
    // between the two steps either side)
    let end = low + STEPS;
    // (and out as it rises from its lowest, where it falls no further than the mark of bare: at
    // its lowest, where it lies there the year round)
    let deep = ((bare_at - lowest) / Leafing::DEEP).clamp(0.0, 1.0);
    let out_at = (bare_at + (out_at - bare_at) * deep).max(lowest + FLAT);
    // (each time it rises past the mark of coming out, and how far past it it rises before it falls
    // under it again: so many of the trees come out then, and the rest wait for the next time,
    // the last time for all that are left; so many of them as it falls back toward the mark of
    // bare before then, and none where it falls barely under the mark of coming out)
    let rises: Vec<(usize, f32, f32)> = (low + 1..=end)
        .filter(|&k| at(k - 1) <= out_at && at(k) > out_at)
        .map(|k| {
            let past = (k..=end).take_while(|&j| at(j) > out_at).map(at).fold(out_at, f32::max) - out_at;
            (k, k as f32 - 1.0 + (at(k - 1) - out_at) / (at(k - 1) - at(k)), past)
        })
        .collect();
    let mut left = 1.0;
    let outs: Vec<(f32, f32)> = match rises.last() {
        Some(&(_, last, _)) => {
            let mut outs: Vec<(f32, f32)> = rises
                .windows(2)
                .map(|w| {
                    let [(k, out, past), (next, _, _)] = [w[0], w[1]];
                    let dip = out_at - (k..next).map(at).fold(f32::MAX, f32::min);
                    let now = left * (1.0 - (1.0 - smoothstep(0.0, Leafing::FLUSH, past)) * smoothstep(0.0, out_at - bare_at, dip));
                    left -= now;
                    (out, now)
                })
                .collect();
            outs.push((last, left));
            outs
        }
        None if lowest < bare_at => return Leaves::Bare,
        None => vec![(low as f32, 1.0)],
    };
    let depth = ((gold_at - lowest) / (gold_at - bare_at)).clamp(0.0, 1.0);
    // the year of those that come out at `out`
    let year_out = |out: f32| {
        let highest = (out.ceil() as usize..end).max_by(|&a, &b| at(a).total_cmp(&at(b))).unwrap_or(end);
        let rise = ((at(highest) - out_at) / (turn_at - out_at)).clamp(0.0, 1.0) * reach;
        // (where it falls past a mark for the last time before it is lowest again; from its
        // highest, where that is no higher than the mark; never, where it never falls past it)
        let falls = |t: f32| {
            (out.floor() as usize + 1..=end)
                .filter_map(|k| {
                    let (a, b) = (at(k - 1), at(k));
                    (a > t && b <= t).then(|| k as f32 - 1.0 + (a - t) / (a - b))
                })
                .last()
                .unwrap_or(if at(highest) <= t { highest as f32 } else { end as f32 })
        };
        let [turn, gold, bare] = [turn_at, gold_at, bare_at].map(falls);
        // the island's phase through the year from the leaves coming out (`Leafing::look`): by the
        // most the reading has risen to since they came out, from the island's coming out to its
        // summer's end; and by the most it rises to again before it is lowest, as far under that as
        // it lies, through the island's gold to its bare, over the steps from turning to gold and
        // from gold to bare; so far as the year falls (`depth`); and bare, the island's winter
        // going by, from when they are bare to when they come out again. So a dip it rises from
        // again does not turn them, and one it rises from only part of the way turns them only so
        // far.
        let [i_out, i_end, i_gold, i_bare] = Leafing::ISLAND;
        let summer = Leafing::SUMMER;
        let [gold_q, fell] = [i_gold, i_bare].map(|q| i_end + (q - i_end) * depth);
        let up = |g: f32| summer + (i_out + (i_end - i_out) * ((g - out_at) / (turn_at - out_at)).clamp(0.0, 1.0) - summer) * depth;
        let down = |g: f32, most: f32| {
            let (from, top) = (up(most), most.min(turn_at));
            let gone = from + (gold_q - from) * ((top - g.max(gold_at)) / (turn_at - gold_at)).clamp(0.0, 1.0);
            gone + (fell - gone) * ((top.min(gold_at) - g) / (gold_at - bare_at)).clamp(0.0, 1.0)
        };
        let read = |k: f32| at(k as usize) + (at(k as usize + 1) - at(k as usize)) * k.fract();
        // (the most from each step to the lowest)
        let base = out.floor() as usize;
        let mut ahead = vec![f32::MIN; end + 2 - base];
        for k in (base..=end).rev() {
            ahead[k - base] = at(k).max(ahead[k + 1 - base]);
        }
        let (mut most, mut was) = (read(out), out);
        let mut leaves = |k: f32| {
            most = (was as usize + 1..=k as usize).map(at).fold(most.max(read(k)), f32::max);
            was = k;
            down(read(k).max(ahead[k as usize + 1 - base]), most)
        };
        let mut look = [0.0; Leafing::LOOKS];
        let fallen = (bare - out) * Leafing::LOOKS as f32 / STEPS as f32;
        for (j, q) in look.iter_mut().enumerate().take_while(|&(j, _)| (j as f32) < fallen) {
            *q = leaves(out + j as f32 * STEPS as f32 / Leafing::LOOKS as f32);
        }
        // (from bare, through the island's winter to the coming out)
        let bared = leaves(bare);
        for j in fallen.ceil() as usize..Leafing::LOOKS {
            look[j] = bared + (look[0] + 1.0 - bared) * (j as f32 - fallen) / (Leafing::LOOKS as f32 - fallen);
        }
        // in order round the year from the leaves coming out
        let first = (out / STEPS as f32).rem_euclid(1.0);
        let ph = |k: f32| first + (k - out) / STEPS as f32;
        Leafing { out: first, turn: ph(turn), gold: ph(gold), bare: ph(bare), depth, rise, look }
    };
    Leaves::Year(outs.into_iter().filter(|&(_, share)| share >= 0.001).map(|(out, share)| (Some(year_out(out)), share)).collect())
}

/// A place's year of the broadleaf trees, as phases of the year (0 midwinter, 0.5 midsummer; past
/// 1 for the next year's): the leaves come out when the mean temperature rises past `OUT` in
/// spring, hold their summer green until it falls past `TURN`, are at their gold at `GOLD` and down
/// at `BARE`. At Örnsköldsvik that is about 20 May, 14 and 28 September and 14 October, as its
/// birches do; at Coalbrookdale about 20 April, 19 October, 14 November and the start of December.
/// Where the winter is mild they go by the dry season instead (`Place::dry_year`): at Ouro Preto
/// they turn at the end of May, are down in early August and out again in early October. Where
/// the year never falls as far as bare, they are at their dullest at its lowest (`bare`) and out
/// again at once (`out`), as far through the island's year of the leaves as it falls (`depth`).
#[derive(Clone, Copy, PartialEq)]
pub struct Leafing {
    pub out: f32,
    pub turn: f32,
    pub gold: f32,
    pub bare: f32,
    /// how far the year falls from its mark of gold to its mark of bare, 0 to 1 (`year_of`): the
    /// leaves go so far through the island's own year of them from summer's end (`ISLAND`), and
    /// come out again so far from summer's green to spring's; all the way where it falls as far as
    /// bare, and hardly at all where it barely falls under gold
    pub depth: f32,
    /// how far the year rises after its lowest, 0 to 1 (`year_of`): the leaves go through their
    /// year so far, and the rest of the way they stay as far turned as it falls, and down where
    /// it falls as far as bare, the year round; so that a year that barely rises, as a desert's
    /// whose store of water is empty the year round, has its leaves as it lies, and goes over to
    /// one with no leaves a little at a time (Pink 3)
    pub rise: f32,
    /// the island's phase of its year of the leaves through this one (`LOOKS` of them, from the
    /// leaves coming out: `island_phase`), at each mark the island's own (`ISLAND`) and between
    /// two marks as far from the one to the other as the year has gone from the one mark to the
    /// other: so that a year that lies a while about a mark, as where a summer's warmth and a dry
    /// season's store both go no further (`CAP`), has its leaves as they are at it, and not
    /// turning through those months, or not, as it lies a little over the mark or a little under
    look: [f32; Leafing::LOOKS],
}

impl std::fmt::Debug for Leafing {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("Leafing").field("out", &self.out).field("turn", &self.turn).field("gold", &self.gold).field("bare", &self.bare).field("depth", &self.depth).field("rise", &self.rise).finish_non_exhaustive()
    }
}

impl Leafing {
    pub const OUT: f32 = 9.0;
    pub const TURN: f32 = 10.0;
    pub const GOLD: f32 = 7.0;
    pub const BARE: f32 = 4.0;
    /// How far under its warmest month (°C) a place's leaves at the most come out, turn, are gold
    /// and are bare, where its summer is too short and cool to reach the marks above (`OUT` and
    /// the rest): there the dwarf willows and the sedges of the tundra go through their year all
    /// the same, in the few weeks it gives them, and the marks are pressed into those weeks. None
    /// where the warmest month is no warmer than the first of these: no leaves come out at all;
    /// and over `REACH` more, they go through their year the more, the warmer it is (`rise`).
    /// (They press on no place whose warmest month is 13 °C or more.)
    pub const SHORT: [f32; 4] = [4.0, 1.5, 3.0, 4.5];
    /// How much warmer than the first of `SHORT` a place's warmest month is (°C) for its leaves to
    /// go through their whole year: Svalbard's, 7.0 °C, is 3 over it.
    pub const REACH: f32 = 2.0;
    /// The coldest months (°C) over which a place's broadleaves go over from shedding in its
    /// winter to shedding in its dry season, if it has one (`Place::leafing`): wholly by the cold
    /// at the first, wholly by the dry season at the second, and between them so much by each.
    /// Coalbrookdale's coldest month is 4.3 °C, Doñana's 10.0, Ouro Preto's 15.4.
    pub const MILD: [f32; 2] = [8.0, 12.0];
    /// The water the ground holds where the roots are, mm: Thornthwaite and Mather's store, as
    /// a metre of loam holds.
    pub const STORE: f32 = 100.0;
    /// The most days ahead of its store's filling a row's trees may come into leaf
    /// (`Plant::ahead`): a third of the year, more than a dry season's trees flush before its
    /// rains.
    pub const AHEAD: f32 = 120.0;
    /// How full the store is, of `STORE`, when the dry season's leaves come out as it fills again,
    /// turn, are at their dullest and are down as it empties.
    pub const WET: [f32; 4] = [0.3, 0.8, 0.45, 0.2];
    /// The most a moment's warmth or water counts for, in steps from its mark of bare (nought) to
    /// its mark of turning (one): more of either goes for nothing, so that where the trees go so
    /// much by the cold and so much by the dry season, a hot summer's warmth does not hide its
    /// drought from them (`Place::leafing`).
    pub const CAP: f32 = 1.25;
    /// How far under the mark of bare a year falls (in the same steps) for its leaves to wait for
    /// the mark of coming out to come out again: a year that falls barely under it puts them out
    /// as it rises again, and the less far it falls, the sooner (`year_of`). A cold year falls at
    /// least a degree under its mark (`Place::leafing`), a sixth or more, and is not touched.
    pub const DEEP: f32 = 1.0 / 6.0;
    /// How much less low than its lowest (in the same steps) a year's second low is for none of
    /// its trees to go by it (`year_of`): half go by each where the two are as low, and the less
    /// low the second, the fewer by it.
    pub const NEAR: f32 = 0.25;
    /// How far a year rises from a low before it falls as low again (in the same steps) for the
    /// low to count at all, where it lies no further over its lowest (`year_of`): a ripple in a
    /// dry season, and not a season of its own.
    pub const DIP: f32 = 0.02;
    /// How far past its mark of coming out a year rises after a low (in the same steps), before it
    /// falls under the mark again, for all of the trees that go by that low to come out then
    /// (`year_from`): so many of them come out as it rises past it, and the rest wait for the next
    /// time it rises past it, as the rains come again; so many of those as it falls back toward
    /// the mark of bare in between, and none where it falls barely under the mark of coming out.
    pub const FLUSH: f32 = 0.25;
    /// The same moments in the island's own year of the leaves (isostate-gen's `trees::in_leaf`
    /// and the foliage's `tint`): out, summer's end, gold, bare.
    pub const ISLAND: [f32; 4] = [0.19, 0.66, 0.78, 0.84];
    /// A moment of summer's green in the island's year of the leaves: where they keep their leaves
    /// the year round, and as they come out again where the year has barely fallen under gold
    /// (`depth`).
    pub const SUMMER: f32 = 0.45;
    /// How many moments of the year a place's leaves are looked at (`look`): a day each.
    pub const LOOKS: usize = 365;

    /// The phase of the island's own year at which its broadleaves look as this place's do at a
    /// phase of the year: so that the trees of a real place's land, drawn by the island's leaves,
    /// come out, turn and fall when the place's do; as far as its year rises (`rise`), and the rest
    /// of the way as they stay where it barely rises: from summer's end, as far turned as it falls
    /// (`depth`), to the middle of the island's winter, bare.
    pub fn island_phase(&self, phase: f32) -> f32 {
        let x = (phase - self.out).rem_euclid(1.0) * Self::LOOKS as f32;
        let j = (x as usize).min(Self::LOOKS - 1);
        let next = if j + 1 < Self::LOOKS { self.look[j + 1] } else { self.look[0] + 1.0 };
        let q = self.look[j] + (next - self.look[j]) * (x - j as f32);
        let end = Self::ISLAND[1];
        // (round the year from the leaves coming out, as `look` goes)
        let still = end + (1.0 - end) * self.depth;
        (still + (q - still) * self.rise).rem_euclid(1.0)
    }
}

/// The catalogue: its plants in the order they are tried, its places, its animals, the rocks the
/// places stand on and the flowers that carpet their ground.
#[derive(Clone, Debug)]
pub struct Catalogue {
    pub plants: Vec<Plant>,
    pub places: Vec<Place>,
    pub animals: Vec<Animal>,
    pub rocks: Vec<Rock>,
    pub flowers: Vec<Flower>,
    /// The lineages its plants, flowers and animals are of (`Lineage`).
    pub lineages: Vec<Lineage>,
    /// Of each row (`Spread`'s order), the first of the rows of its kind, lineage and form: the
    /// rows of which only the one that suits a place of a planet best grows there
    /// (`Catalogue::spread_at`).
    pub variant: Vec<usize>,
    /// Real towns' months in the regions no place of the catalogue stands in, drawn nowhere: what
    /// the catalogue would grow and keep there is read off them (`--places`), so that a region with
    /// none of its own plants is seen before the globe grows it.
    pub stations: Vec<Place>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    #[serde(default)]
    plant: Vec<PlantRow>,
    #[serde(default)]
    place: Vec<PlaceRow>,
    #[serde(default)]
    animal: Vec<AnimalRow>,
    #[serde(default)]
    rock: Vec<Rock>,
    #[serde(default)]
    flower: Vec<FlowerRow>,
    #[serde(default)]
    station: Vec<StationRow>,
    #[serde(default)]
    lineage: Vec<LineageRow>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LineageRow {
    name: String,
    role: String,
    age: f32,
    sea: String,
    earth: String,
}

/// A station: a town's months and its region, and nothing else.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct StationRow {
    name: String,
    region: String,
    latitude: f32,
    temperature: [f32; 12],
    rain: [f32; 12],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FlowerRow {
    name: String,
    lineage: String,
    sites: std::collections::BTreeMap<String, f32>,
    #[serde(default, rename = "in")]
    grows_in: Grows,
    blooms: BloomsRow,
    #[serde(default)]
    deep: bool,
    #[serde(default)]
    realms: Vec<String>,
    coldest: Option<[f32; 2]>,
    warmest: Option<[f32; 2]>,
    growing: Option<[f32; 2]>,
    wetness: Option<[f32; 2]>,
    dry_months: Option<[f32; 2]>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AnimalRow {
    name: String,
    lineage: String,
    form: String,
    density: f32,
    summer: Option<std::collections::BTreeMap<String, f32>>,
    winter: Option<std::collections::BTreeMap<String, f32>>,
    dry: Option<std::collections::BTreeMap<String, f32>>,
    #[serde(default)]
    visits: bool,
    #[serde(default = "one")]
    winter_cold: f32,
    group: [u32; 2],
    winter_group: Option<[u32; 2]>,
    young: Option<f32>,
    #[serde(default = "one")]
    young_share: f32,
    #[serde(default)]
    males: f32,
    #[serde(default = "drawn")]
    drawn: f32,
    #[serde(default)]
    realms: Vec<String>,
    coldest: Option<[f32; 2]>,
    warmest: Option<[f32; 2]>,
    growing: Option<[f32; 2]>,
    wetness: Option<[f32; 2]>,
    dry_months: Option<[f32; 2]>,
    #[serde(default)]
    grazes: bool,
    #[serde(default)]
    tides: bool,
}

fn one() -> f32 {
    1.0
}

fn drawn() -> f32 {
    DRAWN
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PlantRow {
    name: String,
    lineage: String,
    form: String,
    cover: f32,
    #[serde(default)]
    sites: std::collections::BTreeMap<String, f32>,
    size: [f32; 2],
    #[serde(default)]
    realms: Vec<String>,
    coldest: Option<[f32; 2]>,
    warmest: Option<[f32; 2]>,
    growing: Option<[f32; 2]>,
    wetness: Option<[f32; 2]>,
    dry_months: Option<[f32; 2]>,
    #[serde(default = "one")]
    sand: f32,
    #[serde(default)]
    salt: bool,
    blooms: Option<BloomsRow>,
    #[serde(default, rename = "in")]
    grows_in: Grows,
    evergreen: Option<f32>,
    roots: Option<f32>,
    ahead: Option<f32>,
}

/// A plant's or a flower's row's `blooms`, as the catalogue writes it: two temperatures; the two it
/// is out across the warmest weeks between (`{ warm = 12, cool = 11 }`); or the name of a part of
/// the year ("in the rains", "as the rains come").
#[derive(Deserialize)]
#[serde(untagged)]
enum BloomsRow {
    Warmth([f32; 2]),
    Across(AcrossRow),
    Named(String),
}

/// A row's `blooms` across the warmest weeks: from as the months warm through `warm` (°C) to as they
/// cool through `cool` (`Blooms::Across`).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AcrossRow {
    warm: f32,
    cool: f32,
}

impl BloomsRow {
    /// What it says (`Blooms`), where `who` (the row, for a message) may say it: a part of the year
    /// of `parts`' names.
    fn read(self, who: &str, parts: &[(&str, Blooms)]) -> Result<Blooms, String> {
        match self {
            BloomsRow::Warmth(w) => Ok(Blooms::Warmth(w)),
            BloomsRow::Across(AcrossRow { warm, cool }) if warm.is_finite() && cool.is_finite() => Ok(Blooms::Across([warm, cool])),
            BloomsRow::Across(AcrossRow { warm, cool }) => Err(format!("{who} is out across the warmest weeks from {warm} to {cool} °C: two temperatures")),
            BloomsRow::Named(n) => parts.iter().find(|(name, _)| *name == n).map(|&(_, b)| b).ok_or_else(|| {
                let names: Vec<String> = parts.iter().map(|(name, _)| format!("\"{name}\"")).collect();
                format!("{who} is in flower \"{n}\": say two temperatures (blooms = [from, to]), the two it is out across the warmest weeks between (blooms = {{ warm = 12, cool = 11 }}), or {}", names.join(" or "))
            }),
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PlaceRow {
    name: String,
    biome: String,
    latitude: f32,
    temperature: [f32; 12],
    rain: [f32; 12],
    #[serde(default)]
    height: f32,
    #[serde(default)]
    base: f32,
    rock: Option<String>,
    realm: Option<String>,
    region: Option<String>,
    #[serde(default)]
    tides: bool,
    #[serde(default)]
    inland: bool,
    rises: Option<[f32; 12]>,
    hardpan: Option<[f32; 2]>,
    shaded: Option<[f32; 2]>,
}

/// The rock a place stands on where the catalogue does not say.
pub const STONE: &str = "stone";

/// The wind's sand, a rock of the catalogue's: a place on it has its plants take their share of
/// their cover there (`Plant::sand`).
pub const SAND: &str = "sand";

/// A realm of the catalogue's by its name, or what is wrong with it (`who` is what names it).
fn realm_named(name: &str, who: &str) -> Result<Realm, String> {
    Realm::named(name).ok_or_else(|| format!("{who} lives in \"{name}\", which is none of {}", Realm::ALL.map(|r| r.name()).join(", ")))
}

/// A region of the catalogue's by its name, or what is wrong with it (`who` is what names it).
fn region_named(name: &str, who: &str) -> Result<Region, String> {
    Region::named(name).ok_or_else(|| format!("{who} is in \"{name}\", which is none of {}", Region::ALL.map(|g| g.name()).join(", ")))
}

/// A row's share of each kind of ground (`Site`, in its order), as its table names them, and
/// `fill` on those it does not; or what is wrong with it (`who` is the row).
fn by_site(map: &std::collections::BTreeMap<String, f32>, fill: f32, who: &str) -> Result<[f32; 6], String> {
    let mut out = [fill; 6];
    for (site, &v) in map {
        let s = Site::named(site).ok_or_else(|| format!("{who} names the ground \"{site}\", which is none of {}", Site::ALL.map(Site::name).join(", ")))?;
        if !(0.0..=1.0).contains(&v) {
            return Err(format!("{who} has {v} of the {site} ground: it is a share, 0 to 1"));
        }
        out[s.index()] = v;
    }
    Ok(out)
}

/// What a plant, a flower or an animal names in its `realms`, each a realm whole or a region of one
/// (`Region`), parted: the realms and the regions. A region of a realm it names whole as well is
/// said to be wrong, as is a name that is neither.
fn ranges_named(names: &[String], who: &str) -> Result<(Vec<Realm>, Vec<Region>), String> {
    let (mut realms, mut regions) = (Vec::new(), Vec::new());
    for name in names {
        match (Realm::named(name), Region::named(name)) {
            (Some(r), _) => realms.push(r),
            (None, Some(g)) => regions.push(g),
            (None, None) => {
                let all: Vec<&str> = Realm::ALL.map(|r| r.name()).into_iter().chain(Region::ALL.map(|g| g.name())).collect();
                return Err(format!("{who} lives in \"{name}\", which is none of {}", all.join(", ")));
            }
        }
    }
    if let Some(g) = regions.iter().find(|g| realms.contains(&g.realm())) {
        return Err(format!("{who} lives in \"{}\" and in all of \"{}\", which holds it: one or the other", g.name(), g.realm().name()));
    }
    Ok((realms, regions))
}

impl Catalogue {
    /// Read a catalogue from its text, saying what is wrong with it if anything is.
    pub fn read(text: &str) -> Result<Catalogue, String> {
        let file: File = toml::from_str(text).map_err(|e| e.to_string())?;
        // the lineages, each named once, of a role, a sea and a region of the catalogue's
        let mut lineages: Vec<Lineage> = Vec::new();
        for l in file.lineage {
            let who = format!("the lineage \"{}\"", l.name);
            if lineages.iter().any(|m| m.name == l.name) {
                return Err(format!("{who} is listed twice"));
            }
            let role = ROLES.iter().position(|r| r.name == l.role).ok_or_else(|| format!("{who} has the role \"{}\", which is none of {}", l.role, ROLES.map(|r| r.name).join(", ")))?;
            let sea = SEAS.iter().find(|s| s.0 == l.sea).ok_or_else(|| format!("{who} crosses the sea \"{}\": say {}", l.sea, SEAS.map(|s| s.0).join(", ")))?.1 as f32;
            if !(l.age.is_finite() && l.age >= 0.0) {
                return Err(format!("{who} began {} million years ago: nought or more", l.age));
            }
            let earth = region_named(&l.earth, &who)?;
            lineages.push(Lineage { name: l.name, role, age: l.age, sea, earth });
        }
        // a row's lineage, of the catalogue's, of a plant's role or an animal's as the row is
        let lineage_of = |name: &str, who: &str, animal: bool| -> Result<usize, String> {
            let l = lineages.iter().position(|l| l.name == name).ok_or_else(|| format!("{who} is of the lineage \"{name}\", which is none of the catalogue's"))?;
            if ROLES[lineages[l].role].of_plants() == animal {
                return Err(format!("{who} is of the lineage \"{name}\", whose role is \"{}\", {}", ROLES[lineages[l].role].name, if animal { "a plant's" } else { "an animal's" }));
            }
            Ok(l)
        };
        let (np, nf) = (file.plant.len(), file.flower.len());
        let mut plants = Vec::new();
        for p in file.plant {
            let form = Form::named(&p.form).ok_or_else(|| format!("the plant \"{}\" is drawn as \"{}\", which is no form of flora.rs", p.name, p.form))?;
            let cover = by_site(&p.sites, p.cover, &format!("the plant \"{}\"", p.name))?;
            if let Some(c) = cover.iter().find(|c| !(0.0..=1.0).contains(*c)) {
                return Err(format!("the plant \"{}\" has a cover of {c}: it is a share, 0 to 1", p.name));
            }
            if let Some(c) = cover.iter().map(|c| c * p.sand).find(|c| !(0.0..=1.0).contains(c)) {
                return Err(format!("the plant \"{}\" has a cover of {c} on the sand ({} of its cover): it is a share, 0 to 1", p.name, p.sand));
            }
            let (realms, regions) = ranges_named(&p.realms, &format!("the plant \"{}\"", p.name))?;
            // a plant drawn with its flowers or its fruit says when it shows them, and only one
            // drawn so: as the months warm, the lower first, or as they cool, the higher first
            // (`Place::bloom`), whichever it is that it shows, or across the warmest weeks
            // (`Place::across`); or in its place's rains
            let blooms = match p.blooms {
                None => None,
                Some(b) => Some(b.read(&format!("the plant \"{}\"", p.name), &[("in the rains", Blooms::Rains), ("as the rains come", Blooms::RainsCome)])?),
            };
            match (form.blossoms(), blooms) {
                (true, None) => return Err(format!("the plant \"{}\" is drawn as \"{}\", with its flowers, and says not when it is in flower (blooms)", p.name, p.form)),
                (false, Some(_)) => return Err(format!("the plant \"{}\" says when it is in flower (blooms), but \"{}\" is drawn without flowers", p.name, p.form)),
                (_, Some(Blooms::Warmth([a, b]))) if !(a.is_finite() && b.is_finite() && a != b) => {
                    return Err(format!("the plant \"{}\" shows its flowers or its fruit from {a} to {b} °C: two temperatures, the lower first as the months warm, the higher as they cool", p.name));
                }
                _ => {}
            }
            // (a plant stands on the open ground on a slot of its own wherever no tree does: only
            // the woods' floor is a place of its own)
            if p.grows_in == Grows::InOpen {
                return Err(format!("the plant \"{}\" grows in the open: a plant stands on a slot of its own wherever no tree does, so say `in` only for one of the woods' floor (in = \"woods\") or of the shade (in = \"shade\")", p.name));
            }
            // (a plant of the salt stands by the sea: on its shore, its marsh or its low ground)
            if p.salt && [Site::Moist, Site::Wet, Site::Shore].iter().all(|s| cover[s.index()] == 0.0) {
                return Err(format!("the plant \"{}\" is of the salt (salt = true), but grows on none of the moist ground, the wet ground or the shore, which lie by the sea", p.name));
            }
            let lineage = lineage_of(&p.lineage, &format!("the plant \"{}\"", p.name), false)?;
            let row = plants.len();
            // (a year of its own only for a plant whose form sheds its leaves: the rest keep theirs)
            let evergreen = match p.evergreen {
                Some(_) if !form.sheds() => return Err(format!("the plant \"{}\" says how many of it keep their leaves (evergreen), but \"{}\" keeps its own the year round", p.name, p.form)),
                Some(e) if !(e > 0.0 && e <= 1.0) => return Err(format!("the plant \"{}\" has {e} of it evergreen: it is a share, more than 0 and at most 1", p.name)),
                e => e.unwrap_or(0.0),
            };
            let roots = match p.roots {
                Some(_) if !form.sheds() => return Err(format!("the plant \"{}\" says how deep its roots reach (roots), but \"{}\" keeps its leaves the year round", p.name, p.form)),
                Some(r) if !(r > 0.0 && r.is_finite()) => return Err(format!("the plant \"{}\" has its roots reach {r} mm of water: more than 0", p.name)),
                r => r.unwrap_or(Leafing::STORE),
            };
            let ahead = match p.ahead {
                Some(_) if !form.sheds() => return Err(format!("the plant \"{}\" says how far ahead of the rains it comes into leaf (ahead), but \"{}\" keeps its leaves the year round", p.name, p.form)),
                Some(a) if !(a > 0.0 && a <= Leafing::AHEAD) => return Err(format!("the plant \"{}\" comes into leaf {a} days ahead of its store's filling: more than 0 and at most {}", p.name, Leafing::AHEAD)),
                a => a.unwrap_or(0.0),
            };
            plants.push(Plant { name: p.name, form, cover, size: p.size, realms, regions, coldest: p.coldest, warmest: p.warmest, growing: p.growing, wetness: p.wetness, dry_months: p.dry_months, sand: p.sand, salt: p.salt, blooms, lineage, row, grows_in: p.grows_in, evergreen, roots, ahead });
        }
        let mut rocks = file.rock;
        if let Some(r) = rocks.iter().find(|r| !(0.0..=1.0).contains(&r.turf)) {
            return Err(format!("the rock \"{}\" has a turf of {}: it is a share, 0 to 1", r.name, r.turf));
        }
        if !rocks.iter().any(|r| r.name == STONE) {
            rocks.push(Rock { name: STONE.to_string(), turf: 0.3, planet: Vec::new() });
        }
        // each of the planet's rocks one of the catalogue's at most
        let planet: Vec<&str> = isostate_core::globeland::rock::Rock::ALL.iter().map(|r| r.name()).collect();
        let mut claimed: Vec<&str> = Vec::new();
        for r in &rocks {
            for p in &r.planet {
                if !planet.contains(&p.as_str()) {
                    return Err(format!("the rock \"{}\" stands for the planet's \"{p}\", which is none of {}", r.name, planet.join(", ")));
                }
                if claimed.contains(&p.as_str()) {
                    return Err(format!("the planet's \"{p}\" is stood for by two of the catalogue's rocks"));
                }
                claimed.push(p);
            }
        }
        let mut places = Vec::new();
        for p in file.place {
            let biome = Biome::named(&p.biome).ok_or_else(|| format!("the place \"{}\" stands for \"{}\", which is none of the globe's biomes", p.name, p.biome))?;
            let rock = p.rock.unwrap_or_else(|| STONE.to_string());
            if !rocks.iter().any(|r| r.name == rock) {
                return Err(format!("the place \"{}\" stands on \"{rock}\", which is none of the catalogue's rocks ({})", p.name, rocks.iter().map(|r| r.name.as_str()).collect::<Vec<_>>().join(", ")));
            }
            let who = format!("the place \"{}\"", p.name);
            let realm = p.realm.as_deref().map(|r| realm_named(r, &who)).transpose()?;
            // a place's region says its realm, and where it says both they agree
            let region = p.region.as_deref().map(|g| region_named(g, &who)).transpose()?;
            if let (Some(r), Some(g)) = (realm, region)
                && g.realm() != r
            {
                return Err(format!("the place \"{}\" is in \"{}\", which is of \"{}\", not \"{}\"", p.name, g.name(), g.realm().name(), r.name()));
            }
            let realm = realm.or(region.map(Region::realm));
            if let Some(r) = p.rises {
                if r.iter().any(|m| !(m.is_finite() && *m >= 0.0)) || r.iter().all(|&m| m == 0.0) {
                    return Err(format!("the place \"{}\" has its waters rise {r:?} m over its lowest land: each month's nought or more, and some month's more", p.name));
                }
                if p.tides {
                    return Err(format!("the place \"{}\" says both that its waters rise over its land in a season and that the sea's tides come up its waters: one or the other", p.name));
                }
            }
            // a hardpan's heights, and its shaded slopes' forest's, the lower first
            for (h, what) in [(p.hardpan, "its hardpan"), (p.shaded, "the forest on its shaded slopes")] {
                if let Some([lo, hi]) = h {
                    if !(lo.is_finite() && hi.is_finite() && lo < hi) {
                        return Err(format!("the place \"{}\" has {what} from {lo} to {hi} m: the lower first", p.name));
                    }
                }
            }
            places.push(Place { name: p.name, biome, latitude: p.latitude, temperature: p.temperature, rain: p.rain, height: p.height, base: p.base, rock, realm, region, tides: p.tides, inland: p.inland, rises: p.rises, hardpan: p.hardpan, shaded: p.shaded, pan: 0.0, steppe: 0.0, spread: None });
        }
        let mut flowers = Vec::new();
        for f in file.flower {
            let sites = by_site(&f.sites, 0.0, &format!("the flower \"{}\"", f.name))?;
            // (a flower of the ground is in flower as the months warm or cool, across the warmest
            // weeks, or as the rains come; the ground's shader reads two temperatures the same as
            // the rains' coming)
            let blooms = f.blooms.read(&format!("the flower \"{}\"", f.name), &[("as the rains come", Blooms::RainsCome)])?;
            if let Blooms::Warmth([a, b]) = blooms {
                if a == b {
                    return Err(format!("the flower \"{}\" blooms from {a} to {b} °C: two temperatures, the lower first if it is in flower as the months warm, the higher if as they cool", f.name));
                }
            }
            let (realms, regions) = ranges_named(&f.realms, &format!("the flower \"{}\"", f.name))?;
            // (the shade's own is a plant's: a flower of the woods' floor covers it all, its share
            // of no slot)
            if f.grows_in == Grows::InShade {
                return Err(format!("the flower \"{}\" grows in the shade: a flower of the woods' floor says in = \"woods\" (in = \"shade\" is a plant's)", f.name));
            }
            let lineage = lineage_of(&f.lineage, &format!("the flower \"{}\"", f.name), false)?;
            let row = np + flowers.len();
            flowers.push(Flower { name: f.name, sites, grows_in: f.grows_in, blooms, deep: f.deep, realms, regions, coldest: f.coldest, warmest: f.warmest, growing: f.growing, wetness: f.wetness, dry_months: f.dry_months, lineage, row });
        }
        let mut animals = Vec::new();
        for a in file.animal {
            let form = isostate_gen::fauna::Form::named(&a.form).ok_or_else(|| format!("the animal \"{}\" is drawn as \"{}\", which is no form of fauna.rs", a.name, a.form))?;
            let who = format!("the animal \"{}\"", a.name);
            let homes = |map| by_site(map, 0.0, &who);
            // in winter as in summer where the catalogue says nothing of its winter; in a dry
            // season by its `dry` row, where it gives one; and a visitor of the coldest months on
            // its winter's ground alone, in its groups then
            if a.visits && (a.summer.is_some() || a.dry.is_some() || a.winter.is_none() || a.winter_group.is_some()) {
                return Err(format!("the animal \"{}\" visits in the coldest months: it gives its ground then as its winter row and its groups then as its group, and no summer, dry or winter_group row", a.name));
            }
            let summer = match &a.summer {
                Some(map) => homes(map)?,
                None if a.visits => [0.0; 6],
                None => return Err(format!("the animal \"{}\" gives no summer row: its ground in the rest of its year", a.name)),
            };
            let winter = a.winter.as_ref().map(homes).transpose()?.unwrap_or(summer);
            let dry = a.dry.as_ref().map(homes).transpose()?;
            let winter_group = a.winter_group.unwrap_or(a.group);
            let (realms, regions) = ranges_named(&a.realms, &who)?;
            for (what, [lo, hi]) in [("group", a.group), ("winter_group", winter_group)] {
                if lo == 0 || hi < lo {
                    return Err(format!("the animal \"{}\" keeps in a {what} of {lo} to {hi}: at least one, and the least first", a.name));
                }
            }
            if !(0.0..=1.0).contains(&a.young_share) {
                return Err(format!("the animal \"{}\" has {} of its group young: it is a share, 0 to 1", a.name, a.young_share));
            }
            if !(0.0..=1.0).contains(&a.males) {
                return Err(format!("the animal \"{}\" has {} of its herd males: it is a share, 0 to 1", a.name, a.males));
            }
            if a.drawn.is_nan() || a.drawn < 1.0 {
                return Err(format!("the animal \"{}\" is drawn one for {}: one stands for one or more", a.name, a.drawn));
            }
            let lineage = lineage_of(&a.lineage, &who, true)?;
            let row = np + nf + animals.len();
            animals.push(Animal {
                name: a.name,
                form,
                density: a.density,
                summer,
                winter,
                dry,
                winter_cold: a.winter_cold,
                group: a.group,
                winter_group,
                young: a.young,
                young_share: a.young_share,
                males: a.males,
                drawn: a.drawn,
                realms,
                regions,
                coldest: a.coldest,
                warmest: a.warmest,
                growing: a.growing,
                wetness: a.wetness,
                dry_months: a.dry_months,
                grazes: a.grazes,
                tides: a.tides,
                visits: a.visits,
                lineage,
                row,
            });
        }
        // every lineage some row's, and no more rows than a place's spread holds
        let rows = np + nf + animals.len();
        if rows > SPREAD_ROWS {
            return Err(format!("the catalogue has {rows} plants, flowers and animals: a place's spread holds {SPREAD_ROWS}"));
        }
        let of: Vec<usize> = plants.iter().map(|p| p.lineage).chain(flowers.iter().map(|f| f.lineage)).chain(animals.iter().map(|a| a.lineage)).collect();
        if let Some(l) = lineages.iter().enumerate().find(|&(i, _)| !of.contains(&i)) {
            return Err(format!("the lineage \"{}\" has no plant, flower or animal of its own", l.1.name));
        }
        // each row's first of its kind, lineage and form (a flower is its own form)
        let forms: Vec<String> = plants.iter().map(|p| format!("plant {:?}", p.form)).chain(flowers.iter().map(|f| format!("flower {}", f.name))).chain(animals.iter().map(|a| format!("animal {:?}", a.form))).collect();
        let variant = (0..rows).map(|r| (0..=r).find(|&q| of[q] == of[r] && forms[q] == forms[r]).unwrap_or(r)).collect();
        // a station is a place of its months alone, on the catalogue's stone
        let mut stations = Vec::new();
        for st in file.station {
            let region = region_named(&st.region, &format!("the station \"{}\"", st.name))?;
            stations.push(Place::of_months(st.name, st.latitude, st.temperature, st.rain, 0.0, STONE.to_string(), Some(region.realm()), Some(region)));
        }
        Ok(Catalogue { plants, places, animals, rocks, flowers, lineages, variant, stations })
    }

    /// The catalogue the game has built in.
    pub fn standard() -> &'static Catalogue {
        static C: std::sync::OnceLock<Catalogue> = std::sync::OnceLock::new();
        C.get_or_init(|| Catalogue::read(STANDARD).unwrap_or_else(|e| panic!("the built-in catalogue of living things: {e}")))
    }

    /// The place of the catalogue that stands for a biome.
    #[cfg(test)]
    pub fn place_for(&self, b: Biome) -> Option<&Place> {
        self.places.iter().find(|p| p.biome == b)
    }

    /// For each plant, in order, the chance that it takes a slot of a kind of ground the plants
    /// before it have left, in a climate: how well the climate suits it (`Plant::suits`), times its
    /// cover there. (Every plant that lives there: the showcase leaves the rare ones out,
    /// `living_kept`.) Where a river waters the ground (`watered`), a plant of a dry land, which
    /// asks for a climate drier than a forest's (`Plant::wetness`, its most under 1), does not
    /// stand on it, as far as it is watered: the desert's shrubs keep to the desert, as they do at the edge of the Nile's
    /// fields, a step from them. On the wind's sand (`Climate::sand`) each takes its share of its
    /// cover there (`Plant::sand`): Doñana's cotos grow the stone pine, and the holm oak and the
    /// olive thinly. A plant of the woods' floor (`Grows::InWoods`) takes no slot of its own: it
    /// stands under the trees (`under_on`), and the share of the slots it would have taken goes to
    /// the plants that take them, in proportion to theirs, as a rare plant's does (`given_to`), so
    /// that the woods are as thick as with it in them: the hazel's gaps between the oaks the oaks'
    /// and the ash's, and the hazel under them. A plant of the shade's own (`Grows::InShade`)
    /// stands under them too, and takes no share of the slots and gives none: the woods are as
    /// thick as without it, to the bit, as the rainforest's treelets and giant herbs, which grow
    /// in its shade and nowhere else, leave its trees as many as they were (Considering 6). By the
    /// sea (`Climate::by_sea`) the plants of the salt take their shares first (`salt_first`).
    pub fn living_on(&self, c: &Climate, site: Site) -> Vec<f32> {
        let all: Vec<f32> = self.plants.iter().map(|p| if p.grows_in == Grows::InShade { 0.0 } else { p.chance(c, site) }).collect();
        let all = if c.by_sea { self.salt_first(all) } else { all };
        let slots: Vec<bool> = self.plants.iter().map(|p| p.grows_in != Grows::InWoods).collect();
        // (where none of the woods' floor's would stand, the chances as they are)
        if slots.iter().zip(&all).all(|(&slot, &ch)| slot || ch == 0.0) {
            return all;
        }
        given_to(&shares_of(&all), &slots)
    }

    /// The chances, in the catalogue's order, that give the plants of the salt (`Plant::salt`) their
    /// shares of a kind of ground before the rest, wherever they are listed, and the rest theirs of
    /// what they leave, in turn: the salt marsh's own hold its ground by the sea, though a new
    /// plant goes at the end of the catalogue (living.toml) and the marsh samphire after every tree
    /// of the shore. The chances as they are where none of the salt would stand.
    fn salt_first(&self, chances: Vec<f32>) -> Vec<f32> {
        let only = |salt: bool| shares_of(&chances.iter().zip(&self.plants).map(|(&ch, p)| if p.salt == salt { ch } else { 0.0 }).collect::<Vec<_>>());
        let salt = only(true);
        let held: f32 = salt.iter().sum();
        if held == 0.0 {
            return chances;
        }
        chances_for(&salt.iter().zip(only(false)).map(|(&s, rest)| s + rest * (1.0 - held)).collect::<Vec<_>>())
    }

    /// Whether a plant of the salt (`Plant::salt`) would stand by the sea in a climate: where none
    /// would, a spot by the sea grows what the rest of its place's land does, and need not be told
    /// from it (sites.rs `by_the_sea`).
    pub fn salt_suits(&self, c: &Climate) -> bool {
        let sea = c.by_the_sea();
        self.plants.iter().any(|p| p.salt && p.suits(&sea) > 0.0)
    }

    /// For each plant, in order, the chance that it stands under a tree that makes a woods' floor
    /// (`Habit::floors`) on a slot of a kind of ground, of those the plants before it have left: a
    /// plant of the woods' floor's or the shade's (`Grows::under`) as `living_on` has a plant's
    /// chance, as far as the floor shows on that ground (`FLOOR`: little on the rock, where the trees stand over
    /// its bare face), and every other plant none. The second layer of the woods: the ferns, the
    /// shrubs and the small trees under the crowns, judged against each other and not against the
    /// trees, which would leave them less than the line (`RARE`) wherever the woods are full.
    pub fn under_on(&self, c: &Climate, site: Site) -> Vec<f32> {
        self.plants.iter().map(|p| if p.grows_in.under() { p.chance(c, site) * FLOOR[site.index()] } else { 0.0 }).collect()
    }

    /// Which plants a kind of ground keeps in a climate (`common`): of all that would stand on it
    /// (`shares_on`), those that would be `RARE` of them or more. Each kind of ground is judged on
    /// its own, however much or little of it a place has (Lexi, 7 December 2026: "Yes, do judge
    /// each ground on its own"): of the High Coast's months the grey alder is a sixth of what grows
    /// on the shore and is kept there, though too rare to keep on any other ground.
    #[cfg(test)]
    pub fn common_plants(&self, c: &Climate, s: Site) -> Vec<bool> {
        common(&self.shares_on(c, s))
    }

    /// The chances on a kind of ground (`living_on`) with the plants rare on it left out
    /// (`common_plants`): as thickly grown as before, the share a plant left out would have had of
    /// it given to the plants kept there, in proportion to theirs, so that the woods are no thinner
    /// for it.
    pub fn living_kept_on(&self, c: &Climate, s: Site) -> Vec<f32> {
        kept_chances(&self.shares_on(c, s))
    }

    /// The same on each kind of ground in turn, in `Site`'s order.
    pub fn living_kept(&self, c: &Climate) -> [Vec<f32>; 6] {
        Site::ALL.map(|s| self.living_kept_on(c, s))
    }

    /// The chances of the woods' second layer on a kind of ground (`under_on`) with those rare
    /// among it left out, as `living_kept_on` leaves the rare plants out: judged against each other,
    /// so that a fern alone under the trees is kept, however few.
    pub fn under_kept_on(&self, c: &Climate, s: Site) -> Vec<f32> {
        kept_chances(&shares_of(&self.under_on(c, s)))
    }

    /// The same on each kind of ground in turn, in `Site`'s order.
    pub fn under_kept(&self, c: &Climate) -> [Vec<f32>; 6] {
        Site::ALL.map(|s| self.under_kept_on(c, s))
    }

    /// What stands under the plant on a slot (`which`, picked by `pick`): where it is a tree that
    /// makes a woods' floor (`Habit::floors`), a plant of the floor's by its chances there
    /// (`under_kept_on`) and the slot's own numbers, as `pick` picks; else nothing.
    pub fn under(&self, which: usize, chances: &[f32], coin: impl Fn(usize) -> f32) -> Option<usize> {
        if habit(self.plants[which].form).floors() { self.pick(chances, coin) } else { None }
    }

    /// The share of a kind of ground's slots on which each plant stands under a tree (`under`), in
    /// the catalogue's order: its share of the second layer under the trees that make a floor, of
    /// the slots they take (`living_kept_on`).
    pub fn under_shares_on(&self, c: &Climate, s: Site) -> Vec<f32> {
        let trees: f32 = shares_of(&self.living_kept_on(c, s)).iter().zip(&self.plants).filter(|(_, p)| habit(p.form).floors()).map(|(v, _)| v).sum();
        shares_of(&self.under_kept_on(c, s)).into_iter().map(|v| v * trees).collect()
    }

    /// Which animals a place keeps, its land being so many square kilometres of each kind of ground
    /// (in `Site`'s order): those of which `SCARCE` or more would live to a square kilometre of it
    /// in summer, each as many as its density, how far each kind of ground is its home and how well
    /// the place suits it say. So an animal is judged by how many of it live there, and not by its
    /// share of the place's animals: it is kept or left out whatever else lives with it, and an
    /// animal added to the catalogue leaves the others as they were. Kept or left out the year
    /// round, and over the whole land, not a kind of ground at a time as the plants are: an animal
    /// goes from one to another, and the otters along the High Coast's water's edge were Lexi's own
    /// example of what to leave out.
    pub fn common_animals(&self, place: &Place, km2: &[f32; 6]) -> Vec<bool> {
        let suits: Vec<f32> = self.animals.iter().map(|a| a.suits_place(place)).collect();
        self.common_of(km2, &self.homes(place, false), &suits)
    }

    /// `common_animals`, with the place's homes for the rest of its year (`homes`) and how well it
    /// suits each animal (`Animal::suits_place`) read already.
    pub fn common_of(&self, km2: &[f32; 6], homes: &[[f32; 6]], suits: &[f32]) -> Vec<bool> {
        let land: f32 = km2.iter().sum();
        self.animals
            .iter()
            .zip(homes)
            .zip(suits)
            .map(|((a, home), &suits)| {
                let would: f32 = Site::ALL.into_iter().map(|s| a.density * km2[s.index()] * home[s.index()] * suits).sum();
                would > 0.0 && would >= SCARCE * land
            })
            .collect()
    }

    /// How far each kind of ground at a place is each animal's home, in the rest of its year or
    /// in its lean part (`lean`: `Place::lean_at`), in the catalogue's order, then `Site`'s: as
    /// far as the catalogue says, in summer or in winter (`Animal::home`; at the high water as in
    /// a winter), or in a dry season by its `dry` row where it gives one (`Animal::dry`), a visitor
    /// of the coldest months by its winter's row in either (`Animal::visits`: it is set down for
    /// them alone, showcase/wilds.rs `set_down`), and for one that grazes (`Animal::grazes`) only
    /// as far as that ground is open there (`open_on`).
    /// The catalogue's capybaras, ten to a square kilometre of a highland river's grassy banks,
    /// are fewer by the Amazon, whose banks are under its forest but for the várzea's meadows.
    pub fn homes(&self, place: &Place, lean: bool) -> Vec<[f32; 6]> {
        let c = place.climate();
        let open = Site::ALL.map(|s| self.open_on(&c, s));
        let dry = lean && place.has_dry_season();
        self.animals
            .iter()
            .map(|a| {
                let row = if a.visits || lean && !dry { a.winter } else if dry { a.dry.unwrap_or(a.summer) } else { a.summer };
                Site::ALL.map(|s| row[s.index()] * if a.grazes { open[s.index()] } else { 1.0 })
            })
            .collect()
    }

    /// How much of a kind of ground is open at a climate: the share of it on which no tree stands
    /// that closes over it (`shares_on`: a broadleaf's, a conifer's, an evergreen's or a
    /// mangrove's), the grass, the sedge, the dwarf shrubs and the open woodland's grass under its
    /// thin crowns (`Habit::Heath`, `Habit::Open`) being open. What a grazer grazes
    /// (`Animal::grazes`).
    pub fn open_on(&self, c: &Climate, site: Site) -> f32 {
        let closed: f32 = self
            .plants
            .iter()
            .zip(self.shares_on(c, site))
            .filter(|(p, _)| matches!(habit(p.form), Habit::Deciduous | Habit::Conifer | Habit::Evergreen | Habit::Mangrove))
            .map(|(_, s)| s)
            .sum();
        (1.0 - closed).clamp(0.0, 1.0)
    }

    /// The catalogue's rock that stands for one of the planet's (`isostate_globe::rock::Rock as
    /// u8`, `Rock::planet`): stone where none names it, or where it is none.
    pub fn rock_of(&self, planet: u8) -> &str {
        let Some(name) = isostate_core::globeland::rock::Rock::ALL.get(planet as usize).map(|r| r.name()) else { return STONE };
        self.rocks.iter().find(|r| r.planet.iter().any(|p| p == name)).map_or(STONE, |r| r.name.as_str())
    }

    /// The place of the catalogue of this name, if there is one.
    #[cfg(test)]
    pub fn place(&self, name: &str) -> Option<&Place> {
        self.places.iter().find(|p| p.name == name)
    }

    /// What stands on a slot: each plant in turn takes it with its chance (`living_kept`), by a
    /// number of the slot's own for each (`coin(i)`, 0 to 1); the first that does stands.
    pub fn pick(&self, chances: &[f32], coin: impl Fn(usize) -> f32) -> Option<usize> {
        chances.iter().enumerate().find(|&(i, &ch)| ch > 0.0 && coin(i) < ch).map(|(i, _)| i)
    }

    /// The share of ordinary ground's slots each plant comes to stand on, in order, once the
    /// ones before it have taken theirs.
    #[cfg(test)]
    pub fn shares(&self, c: &Climate) -> Vec<f32> {
        self.shares_on(c, Site::Fresh)
    }

    /// The same on a kind of ground (`shares_of` its chances, `living_on`).
    pub fn shares_on(&self, c: &Climate, site: Site) -> Vec<f32> {
        shares_of(&self.living_on(c, site))
    }

    /// The flowers that carpet a place's ground in their seasons, and how well the place suits
    /// each: of the catalogue's that live there (`Flower::suits_place`), the best suited of each
    /// season's (`FLOWER_ROLES`; of two as well suited, the first), then the first of the rest, to
    /// `FLOWERS_ANY` of them however little the place suits them, and on to `FLOWERS` the first of
    /// those it suits fully, in the catalogue's order, as the plants take a kind of ground's slots:
    /// Coalbrookdale's year has the bluebells and the oxeye daisies, and of the rest the wood
    /// anemones and then the meadow buttercups, which it suits fully, and not the corn poppies after
    /// them, as well suited; Madrid's has its halimium, its corn poppies and its autumn bulbs, and
    /// not its harmal, which it does not suit fully. Each is drawn in its own
    /// drifts and its own weeks, and two in flower at once share the ground, as the wood anemones
    /// and the bluebells share a wood's floor in April.
    pub fn flowers_of(&self, place: &Place) -> Vec<(&Flower, f32)> {
        let living: Vec<(usize, f32)> = self.flowers.iter().map(|f| f.suits_place(place)).enumerate().filter(|&(_, s)| s > 0.0).collect();
        let mut keep = vec![false; living.len()];
        for role in FLOWER_ROLES {
            let of = |k: &usize| self.lineages[self.flowers[living[*k].0].lineage].role == role;
            if let Some(best) = (0..living.len()).filter(of).reduce(|a, b| if living[b].1 > living[a].1 { b } else { a }) {
                keep[best] = true;
            }
        }
        let mut shown = keep.iter().filter(|&&k| k).count();
        for k in 0..living.len() {
            if shown == FLOWERS {
                break;
            }
            if !keep[k] && (shown < FLOWERS_ANY || living[k].1 == 1.0) {
                keep[k] = true;
                shown += 1;
            }
        }
        living.into_iter().zip(keep).filter(|&(_, k)| k).map(|((i, s), _)| (&self.flowers[i], s)).collect()
    }

    /// Each row's lineage and what it asks of a climate, in `Spread`'s order: the plants, the
    /// flowers, the animals.
    fn rows(&self) -> impl Iterator<Item = (usize, [Option<[f32; 2]>; 5])> + '_ {
        let plants = self.plants.iter().map(|p| (p.lineage, [p.coldest, p.warmest, p.growing, p.wetness, p.dry_months]));
        let flowers = self.flowers.iter().map(|f| (f.lineage, [f.coldest, f.warmest, f.growing, f.wetness, f.dry_months]));
        plants.chain(flowers).chain(self.animals.iter().map(|a| (a.lineage, [a.coldest, a.warmest, a.growing, a.wetness, a.dry_months])))
    }

    /// How well a climate suits each lineage, 0 to 1, in the catalogue's order: as well as it
    /// suits the best suited of its rows, by what they ask of a climate alone (the spread over a
    /// planet's history reads it: lineages.rs).
    pub fn fits(&self, c: &Climate) -> Vec<f32> {
        let mut out = vec![0.0f32; self.lineages.len()];
        for (l, limits) in self.rows() {
            out[l] = out[l].max(within(limits, c));
        }
        out
    }

    /// A place of a planet's `Spread`, its lineages living there as far as `shares` says (each
    /// lineage's, in the catalogue's order, 0 to 1): each row as its lineage, but of the rows of
    /// one lineage and form (`variant`: the oaks' oak of England, of Pittsburgh's woods and of
    /// Japan's), only the one whose climate the place's is most like, the first of two as like. A
    /// lineage's kinds in their parts of the Earth stand for it as it is wherever it lives.
    pub fn spread_at(&self, shares: &[f32], c: &Climate) -> Spread {
        let fit: Vec<f32> = self.rows().map(|(_, limits)| within(limits, c)).collect();
        let mut best = vec![usize::MAX; fit.len()];
        for (r, &g) in self.variant.iter().enumerate() {
            if best[g] == usize::MAX || fit[r] > fit[best[g]] {
                best[g] = r;
            }
        }
        let mut out = Spread::NONE;
        for (r, (l, _)) in self.rows().enumerate() {
            if best[self.variant[r]] == r {
                out.set(r, shares[l]);
            }
        }
        out
    }

    /// Its lineages as the spread over a planet's history reads them (isostate-globe's
    /// `lineage::Lineage`): the plants' carried by chance as far as seeds are (`CHANCE_RAD`), the
    /// beasts' not at all; each its own number, a hash of its name, so that one added to the
    /// catalogue begins nowhere else for the others.
    pub fn spreading(&self) -> Vec<isostate_core::globeland::lineage::Lineage> {
        use isostate_core::globeland::lineage::{CHANCE_RAD, Lineage};
        let key = |name: &str| name.bytes().fold(0xcbf2_9ce4_8422_2325u64, |x, b| (x ^ b as u64).wrapping_mul(0x100_0000_01b3));
        let chance = |role: usize| if ROLES[role].of_plants() { CHANCE_RAD as f32 } else { 0.0 };
        self.lineages.iter().map(|l| Lineage { age_myr: l.age as f64, role: l.role as u32, sea_rad: l.sea, chance_rad: chance(l.role), key: key(&l.name) }).collect()
    }

    /// How each kind of ground at a place is covered (`Covering`, in `Site`'s order), from its
    /// conditions alone: its months, its rock, and the plants that stand on that kind of ground
    /// there (`shares_on`). It knows nothing of the place's name or its biome, so a place of the
    /// same months, rock and realm is covered the same, and a climate between two others is
    /// covered between them. In turn:
    ///
    /// - under the plants, as far as their floor shows (`FLOOR`): a broadleaf wood's floor under
    ///   the broadleaves that shed; an evergreen forest's under the evergreens, its litter brown
    ///   where it has a dry season (to 3 months of drought), dry in its rain as well as in its
    ///   ground's store of water (the fewer of its months of drought and of its months short of
    ///   rain, a month of 20 mm or less wholly so and one of 60 mm or more, the tropics' wet month,
    ///   not at all: the Amazon's heat empties the store from August to November, though no month
    ///   has under 56 mm, and its forest keeps its leaves and its dark floor through them, dulled
    ///   a little; Lexi, 8 December 2026, "Add Amazon"); moss and needles under the conifers, or
    ///   the heath where the ground is dry and the summer short (growing under 1,500 to 2,500
    ///   degree-days); the heath where the dwarf shrubs grow;
    /// - on the open ground between: grass, a wet land's meadow, a dry season's grass (as its months
    ///   of drought go to 5: each month short of the water to grow in, as far as it is warm
    ///   enough) or the cold's sedge (growing under 1,000 to 400 degree-days), resting straw as
    ///   far as it rests for drought and dull as far as for the cold; and bare earth as
    ///   far as the land is too dry for a cover (its rain under 0.35 to 0.08 of its evaporation),
    ///   grey in the cold and pale in the heat where it is dry, brown in the cold and red in the
    ///   heat where it is wet (the mean from 10 to 22 °C, its rain from 0.3 to 0.9 of its
    ///   evaporation);
    /// - on the rock, its bare face, but for the turf its rock holds where grass grows, and so on
    ///   the dry ground where the place stands on the wind's sand (`Climate::sand`: Doñana's
    ///   dunes and the monte blanco's open sand); on wet
    ///   ground the mire, or the fen as the summer lengthens (1,000 to 2,200 degree-days); on the
    ///   shore the open ground's grass, and its banks cut to bare earth where a month's rain
    ///   comes to 150 to 300 mm; where the tides come (`Place::tides`), the shore and the wet
    ///   ground mud, under the mangroves and between them, as the mangroves' floor is wherever
    ///   they stand; moist ground with `DAMP` of it the darker growth of the hollows; and on any
    ///   kind of ground, first, the reed beds and the glassworts' as far as the reeds, the cattails
    ///   and the glassworts stand there (`bed`, each its share of the ground's plants, as much of
    ///   the open ground as there is), so that a fen's reed beds are straw through the winter and a
    ///   salt marsh's glassworts crimson, where they stood on the fen's own colours;
    /// - on the ground a river waters the year round (`watered`), no drought: never too dry for a
    ///   cover, a dry season's grass or a brown litter, so that it rests only for the cold, as the
    ///   shader has it (terrain.wesl `g_watered`), and where no month is cold, as at Cairo, is
    ///   green the year round (its fields, sown again as each crop comes off, a step from the
    ///   desert's bare earth);
    /// - and ice over all where no month thaws (the warmest from 2 to -2 °C).
    pub fn covering(&self, place: &Place) -> [Covering; 6] {
        let c = place.climate();
        let water = place.water_year();
        let t = &place.temperature;
        // why the open ground rests: for drought, of all the months it rests and no snow lies on
        // it (those above freezing), or for the cold
        let (mut drought, mut cold) = (0.0, 0.0);
        for m in 0..12 {
            let warm = warm_enough(t[m]);
            drought += (1.0 - water[m]) * warm;
            if t[m] > -1.0 {
                cold += 1.0 - warm;
            }
        }
        let by_drought = if drought + cold > 0.0 { drought / (drought + cold) } else { 0.0 };
        // (how long its dry season is goes by those months of drought, which change as gradually
        // as the months do, and not by the count of dry months, which a climate changing across
        // the land would step through a month at a time)
        let dry = smoothstep(0.0, 5.0, drought);
        let chill = 1.0 - smoothstep(400.0, 1000.0, c.growing);
        let bare = 1.0 - smoothstep(0.08, 0.35, c.wetness);
        let ice = 1.0 - smoothstep(-2.0, 2.0, c.warmest);
        let poor = 1.0 - smoothstep(1500.0, 2500.0, c.growing);
        let fen = smoothstep(1000.0, 2200.0, c.growing);
        let banks = smoothstep(150.0, 300.0, place.rain.iter().cloned().fold(0.0, f32::max));
        // (an evergreen forest sheds as far as it is dry in its rain as well as in its store)
        let short: f32 = (0..12).map(|m| (1.0 - smoothstep(20.0, 60.0, place.rain[m])) * warm_enough(t[m])).sum();
        let shed = smoothstep(0.0, 3.0, drought.min(short));
        let (hot, wet) = (smoothstep(10.0, 22.0, c.mean), smoothstep(0.3, 0.9, c.wetness));
        let earth = [(Cover::EarthGrey, (1.0 - hot) * (1.0 - wet)), (Cover::EarthBrown, (1.0 - hot) * wet), (Cover::EarthPale, hot * (1.0 - wet)), (Cover::EarthRed, hot * wet)];
        let turf = self.rocks.iter().find(|r| r.name == place.rock).map_or(0.0, |r| r.turf) * (1.0 - bare);
        let flowers = self.flowers_of(place);
        Site::ALL.map(|site| {
            // (the river's watered ground has the water to grow in the year round, whatever the
            // rain, as far as it is watered)
            let wet_year = 1.0 - watered(&c, site);
            let (dry, by_drought, bare, shed) = (dry * wet_year, by_drought * wet_year, bare * wet_year, shed * wet_year);
            let (mut green, mut rest) = ([0.0f32; COVERS], [0.0f32; COVERS]);
            let mut add = |cover: Cover, g: f32, r: f32| {
                green[cover.index()] += g;
                rest[cover.index()] += r;
            };
            // the plants' floors, and their beds
            let (mut deciduous, mut conifer, mut evergreen, mut heath, mut mangrove) = (0.0, 0.0, 0.0, 0.0, 0.0);
            let mut beds = [0.0f32; COVERS];
            for (p, s) in self.plants.iter().zip(self.shares_on(&c, site)) {
                if let Some(b) = bed(p.form) {
                    beds[b.index()] += s;
                }
                match habit(p.form) {
                    Habit::Deciduous => deciduous += s,
                    Habit::Conifer => conifer += s,
                    Habit::Evergreen => evergreen += s,
                    Habit::Heath => heath += s,
                    Habit::Mangrove => mangrove += s,
                    Habit::Open => {}
                }
            }
            let floor = FLOOR[site.index()];
            let (deciduous, conifer, evergreen) = (deciduous * floor, conifer * floor, evergreen * floor);
            add(Cover::Woodland, deciduous, deciduous);
            let heathy = if matches!(site, Site::Dry | Site::Rock) { poor } else { 0.0 };
            add(Cover::Moss, conifer * (1.0 - heathy), conifer * (1.0 - heathy));
            add(Cover::Heath, conifer * heathy + heath, conifer * heathy + heath);
            add(Cover::Forest, evergreen, evergreen * (1.0 - shed));
            add(Cover::Woodland, 0.0, evergreen * shed);
            // (the mangroves stand in the tide's mud, all of their floor whatever the ground)
            add(Cover::Mud, mangrove, mangrove);
            // the open ground: the reeds' and the glassworts' beds as far as they stand on it, and
            // the rest
            let open = (1.0 - deciduous - conifer - evergreen - heath - mangrove).max(0.0);
            let bedded: f32 = beds.iter().sum();
            let of_open = if bedded > open { open / bedded } else { 1.0 };
            for (i, &b) in beds.iter().enumerate() {
                add(Cover::ALL[i], b * of_open, b * of_open);
            }
            let open = open - bedded.min(open);
            let mut grass = open;
            match site {
                // the tides' shore and wet ground, mud they cover and leave twice a day
                Site::Shore | Site::Wet if c.tides => {
                    add(Cover::Mud, open, open);
                    grass = 0.0;
                }
                // the rock, and the wind's sand, its own soil: on the dunes and the dry sand as bare
                // as on the rock, but for the thin turf it holds
                Site::Rock | Site::Dry if site == Site::Rock || c.sand => {
                    add(Cover::Rock, open * (1.0 - turf), open * (1.0 - turf));
                    grass = open * turf;
                }
                Site::Wet => {
                    add(Cover::Mire, open * (1.0 - fen), open * (1.0 - fen));
                    add(Cover::Fen, open * fen, open * fen);
                    grass = 0.0;
                }
                Site::Shore => {
                    for (e, w) in earth {
                        add(e, open * banks * w, open * banks * w);
                    }
                    grass = open * (1.0 - banks);
                }
                _ => {}
            }
            let (live, cool) = (grass * (1.0 - bare), 1.0 - chill);
            add(Cover::Meadow, live * cool * (1.0 - dry), live * cool * (1.0 - by_drought));
            add(Cover::DryGrass, live * cool * dry, live * cool * by_drought);
            add(Cover::Tundra, live * chill, live * chill);
            for (e, w) in earth {
                add(e, grass * bare * w, grass * bare * w);
            }
            // (and the floor of all the woods, and the open ground's living grass, for the flowers
            // that grow on one of them alone: `Grows`)
            let (mut woods, mut floor, mut sward) = (deciduous, deciduous + conifer + evergreen, live);
            // damp ground's darker growth, and the ice over all
            for (cover, share) in [(Cover::Damp, if site == Site::Moist { DAMP } else { 0.0 }), (Cover::Ice, ice)] {
                for v in green.iter_mut().chain(rest.iter_mut()).chain([&mut woods, &mut floor, &mut sward]) {
                    *v *= 1.0 - share;
                }
                green[cover.index()] += share;
                rest[cover.index()] += share;
            }
            let (gs, rs) = (green.iter().sum::<f32>(), rest.iter().sum::<f32>());
            let on = |g: Grows| match g {
                Grows::Anywhere => 1.0,
                // (no flower is of the shade's: `Catalogue::read` refuses it)
                Grows::InWoods | Grows::InShade => floor / gs.max(1e-6),
                Grows::InOpen => sward / gs.max(1e-6),
            };
            Covering {
                green: green.map(|v| v / gs.max(1e-6)),
                rest: rest.map(|v| v / rs.max(1e-6)),
                woods: woods / gs.max(1e-6),
                flowers: std::array::from_fn(|i| flowers.get(i).map_or(0.0, |&(f, suits)| suits * f.sites[site.index()] * on(f.grows_in))),
            }
        })
    }
}

/// A plant that would be fewer than this share of what grows on a kind of ground is left out of
/// that ground: one in twenty (Lexi, 7 December 2026: "If something is rare enough you needn't
/// represent them in the biome (like otters for örnsköldsvik and a few of the trees in some
/// biomes) it's easier on the player to limit it to only some diversity. At least for now"; and
/// "Yes, do judge each ground on its own"). A plant left out gives its share of the ground to the
/// plants kept there (`Catalogue::living_kept`). The catalogue keeps every kind, and the ground
/// under the plants is worked out from all of them as before (`Catalogue::covering`), so that 0
/// here brings every kind back as it was. Plants are judged by their share, as they share the
/// ground: what one takes of it another does not.
pub const RARE: f32 = 0.05;

/// An animal of which fewer than this many would live to a square kilometre of a place's land in
/// summer is left out of the place, and not set down: one to every ten square kilometres (Lexi, 7
/// December 2026, of judging the animals by their share of a place's animals or by how many live
/// to an area: "Go with whichever one you think makes more sense"). By how many live, as rare is
/// to a player: how seldom one would come across one, which does not hang on what else lives
/// there. By its share, an animal as common as ten to the square kilometre, added to the High
/// Coast's, would have taken its foxes from it, though as many foxes live there as before. The
/// otter, one to every sixty square kilometres of the High Coast's land and of the Severn's, is
/// left out of both; the fox, one to every three, is kept. So a place may keep as many kinds of
/// animal as are common enough, where their share would keep a few; 0 here keeps every kind.
pub const SCARCE: f32 = 0.1;

/// Which kinds are kept of those that would grow together on a kind of ground, from how many of
/// each would (in the catalogue's order, any measure): those that would be `RARE` of them all or
/// more. So it is how rare a kind is among what grows with it that counts, and where one kind alone
/// would grow it is kept, however few.
pub fn common(would: &[f32]) -> Vec<bool> {
    let all: f32 = would.iter().sum();
    would.iter().map(|&n| n > 0.0 && n >= RARE * all).collect()
}

/// The share of a kind of ground's slots each plant comes to stand on, in the catalogue's order,
/// from their chances (`Catalogue::pick`): each its chance of what the ones before it have left.
/// The other way round from `chances_for`.
pub fn shares_of(chances: &[f32]) -> Vec<f32> {
    let mut left = 1.0f32;
    chances
        .iter()
        .map(|&ch| {
            let s = left * ch;
            left -= s;
            s
        })
        .collect()
}

/// The chances, in the catalogue's order, that give the plants of these shares (`shares_of`)
/// the same in all, the plants rare among them left out (`common`) and their shares given to
/// the plants kept, in proportion to theirs (`Catalogue::living_kept_on`, `under_kept_on`).
fn kept_chances(shares: &[f32]) -> Vec<f32> {
    given_to(shares, &common(shares))
}

/// The chances, in the catalogue's order, that give the plants of these shares (`shares_of`)
/// the same in all, those not `kept` left out and their shares given to the plants kept, in
/// proportion to theirs: the rare (`kept_chances`), and the woods' floor's on the slots
/// (`Catalogue::living_on`).
fn given_to(shares: &[f32], kept: &[bool]) -> Vec<f32> {
    let all: f32 = shares.iter().sum();
    let of_kept: f32 = shares.iter().zip(kept).filter(|&(_, &k)| k).map(|(&v, _)| v).sum();
    let more = if of_kept > 0.0 { all / of_kept } else { 0.0 };
    chances_for(&shares.iter().zip(kept).map(|(&v, &k)| if k { v * more } else { 0.0 }).collect::<Vec<_>>())
}

/// The chances, in the catalogue's order, that give the plants these shares of a kind of ground's
/// slots (`Catalogue::pick`): each its share of what the ones before it have left.
fn chances_for(shares: &[f32]) -> Vec<f32> {
    let mut left = 1.0f32;
    shares
        .iter()
        .map(|&s| {
            let chance = if s > 0.0 && left > 1e-6 { (s / left).min(1.0) } else { 0.0 };
            left -= s;
            chance
        })
        .collect()
}

/// How much of each kind of ground's floor shows under the plants that stand on it, in `Site`'s
/// order: all of it on ordinary ground; on the rock little (the trees on a crag stand over its
/// stone), and on wet ground little (a mire's pines and birches are few and stunted over its
/// sedge); on the shore half (its trees lean over the water from a strip of meadow).
pub const FLOOR: [f32; 6] = [0.3, 1.0, 1.0, 1.0, 0.3, 0.5];

/// How much of moist ground is the hollows' darker growth (`Cover::Damp`).
pub const DAMP: f32 = 0.35;

/// How soft each limit's edge is, of the coldest month, the warmest, the degree-days, the wetness
/// and the dry months (`within`): a plant is at home inside its limits and thins out over this
/// much beyond each.
pub const EDGES: [f32; 5] = [3.0, 2.0, 200.0, 0.12, 1.0];

impl Plant {
    /// How well a climate suits it, 0 to 1: each limit it has, eased over its edge, where it grows
    /// in the climate's realm (any, where either says none, as an animal's: `Animal::lives_in`),
    /// and as far as its lineage has spread there on a planet (`Climate::spread`).
    /// Where the tides come (`Climate::tides`) all the ground is theirs, the shore and the wet
    /// ground covered by the salt water and left twice a day and the rest at the spring tides, and
    /// only the mangroves stand on any of it, which stand nowhere else: the Sundarbans' months
    /// would grow the palm and the acacia as well, on its ground above the daily tides, but its
    /// salt keeps them off. A plant of the salt (`Plant::salt`) suits only a spot by the sea
    /// (`Climate::by_sea`).
    pub fn suits(&self, c: &Climate) -> f32 {
        let grows = lives_at(&self.realms, &self.regions, c.realm, c.region);
        let salt = (habit(self.form) == Habit::Mangrove) == c.tides && (c.by_sea || !self.salt);
        if grows && salt { spread_of(c.spread, self.row) * within([self.coldest, self.warmest, self.growing, self.wetness, self.dry_months], c) } else { 0.0 }
    }

    /// Its chance of a slot of a kind of ground of a climate (`Catalogue::living_on`, `under_on`).
    fn chance(&self, c: &Climate, site: Site) -> f32 {
        let dry_land = self.wetness.is_some_and(|[_, most]| most < 1.0);
        let kept_off = if dry_land { watered(c, site) } else { 0.0 };
        let sand = if c.sand { self.sand } else { 1.0 };
        self.suits(c) * self.cover[site.index()] * sand * (1.0 - kept_off)
    }

    /// Of as many as grow on a place's ground, the share that grows on a spot `cold` degrees
    /// colder than the place's months (sites.rs `cold_at`): its summer, a place's warmest month
    /// `warmest`, as much cooler there, eased over the edge of its least warmest month as `suits`
    /// eases it, of how far the place's own summer suits it. 1 where it asks no least summer, or
    /// the spot is no colder; never more than 1, so that a warmer spot grows no plant the place's
    /// months leave out. Svalbard's plateaus, two and a half degrees colder than the valley its
    /// months were kept in, grow its bell heather and avens thinly and its polar willow and
    /// cottongrass as the valley does: the plateaus' warmest month is about 4.5 °C, CAVM's
    /// subzone B, where the polar willow is the one dwarf shrub left.
    pub fn thinned(&self, warmest: f32, cold: f32) -> f32 {
        let Some([least, _]) = self.warmest else { return 1.0 };
        let ease = |t: f32| ((t - least) / EDGES[1] + 1.0).clamp(0.0, 1.0);
        let here = ease(warmest);
        if cold <= 0.0 || here <= 0.0 { 1.0 } else { ease(warmest - cold) / here }
    }

    /// Whether a stand of it keeps its leaves the year round, by one of its slot's numbers (0 to
    /// 1): as many of its stands as its `evergreen` share, none of a plant whose form keeps the
    /// year it has (showcase/biomes.rs `draw_plant` draws such a stand's leaves with the
    /// evergreens and its bare limbs not at all).
    pub fn keeps(&self, coin: f32) -> bool {
        coin < self.evergreen
    }

    /// The year of its own its leaves go by (`OwnYear`: its `roots` and its `ahead`), the place's
    /// own where its row gives neither.
    pub fn own(&self) -> OwnYear {
        OwnYear { roots: self.roots, ahead: self.ahead }
    }
}

/// How well a climate suits limits (coldest, warmest, growing, wetness and dry months, each the
/// least and the most or none), 0 to 1: each limit eased over its edge (`EDGES`).
/// How far a value is within a limit it is `d` inside of (outside, where less than nought), 0 to
/// 1: wholly at the limit and within it, not at all `edge` outside it, by degrees between.
pub fn ease(d: f32, edge: f32) -> f32 {
    (d / edge + 1.0).clamp(0.0, 1.0)
}

fn within(limits: [Option<[f32; 2]>; 5], c: &Climate) -> f32 {
    let at = [c.coldest, c.warmest, c.growing, c.wetness, c.dry_months];
    (0..5)
        .map(|i| {
            let Some([lo, hi]) = limits[i] else { return 1.0 };
            ease(at[i] - lo, EDGES[i]).min(ease(hi - at[i], EDGES[i]))
        })
        .product()
}

/// What a plant asks of a climate, worked out from its twelve months.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Climate {
    /// the coldest and warmest months' means, and the year's, °C
    pub coldest: f32,
    pub warmest: f32,
    pub mean: f32,
    /// the year's rain, mm
    pub rain: f32,
    /// degree-days above 5 °C
    pub growing: f32,
    /// the year's rain over its evaporation (Thornthwaite's)
    pub wetness: f32,
    /// how many months are dry: under Gaussen's line, their rain (mm) under twice their mean
    /// (°C), each by how far (`DRY_WIDTH`)
    pub dry_months: f32,
    /// the part of the world it is of, where it is a place's that says (`Place::realm`): a plant
    /// that names its realms grows in no other (`Plant::suits`); none, as of bare months
    /// (`Climate::of`), and every plant grows where its climate suits it
    pub realm: Option<Realm>,
    /// the section of its realm, where it is a place's that says (`Place::region`): a plant that
    /// names regions of the realm grows only in those
    pub region: Option<Region>,
    /// whether the sea's tides come up its waters, where it is a place's that says
    /// (`Place::tides`): the mangroves grow only where they do, and alone on every kind of ground
    /// there (`Catalogue::living_on`)
    pub tides: bool,
    /// how far it is a desert's, 0 to 1 (`DESERT`): its rivers water their floodplains the year
    /// round, whatever the rain, and are all the water its ground has, its moist ground, wet ground
    /// and shores theirs and watered (`watered`; sites.rs `site_at`, where it is half or more)
    pub desert: f32,
    /// whether it stands on the wind's sand, where it is a place's that says (`Place::rock`,
    /// `SAND`): each plant takes its share of its cover there (`Plant::sand`)
    pub sand: bool,
    /// whether it is of a spot by the sea, its ground salt (sites.rs `by_the_sea`), where the spot
    /// says so (`Climate::by_the_sea`): a plant of the salt stands only there (`Plant::salt`). A
    /// place's own is of none, its lakes' and its rivers' shores fresh
    pub by_sea: bool,
    /// on a planet, how far each of the catalogue's rows lives there, where it is a place's
    /// (`Place::spread`): each plant and animal as far as its row does (`Plant::suits`)
    pub spread: Option<Spread>,
}

const DAYS: [f32; 12] = [31.0, 28.25, 31.0, 30.0, 31.0, 30.0, 31.0, 31.0, 30.0, 31.0, 30.0, 31.0];
/// The tilt of the axis, degrees: the globe's (`Settings`), Earth's.
const TILT: f32 = 23.44;

/// How far a month's rain goes from all wet to all dry about Gaussen's line, mm (`Climate::of`):
/// a month on the line is half a dry month, one 5 mm under it a whole one and one 5 mm over it
/// none. Counted whole, a month crossing the line by a millimetre took a plant whose limit it
/// was out at once, or let it in: Ulaanbaatar's spruce and larch forest stood on its May being
/// 0.8 mm wetter than the line, and Hustai's steppe on its May being 3 mm drier. Counted by how
/// far, a climate that changes a little changes what grows a little (the sixty-sixth round's
/// transects, Lexi, 9 December 2026: "how can we do a good job interpreting cities between our
/// existing ones?"). About as fine as the normals' rain is known, so that no place of the
/// catalogue's months counts more than a little otherwise.
pub const DRY_WIDTH: f32 = 10.0;

impl Climate {
    /// The same climate at a spot by the sea (`by_sea`), where a plant of the salt stands.
    pub fn by_the_sea(&self) -> Climate {
        Climate { by_sea: true, ..*self }
    }

    pub fn of(latitude: f32, t: &[f32; 12], p: &[f32; 12]) -> Climate {
        let coldest = t.iter().cloned().fold(f32::MAX, f32::min);
        let warmest = t.iter().cloned().fold(f32::MIN, f32::max);
        let mean = t.iter().sum::<f32>() / 12.0;
        let rain: f32 = p.iter().sum();
        let growing = (0..12).map(|m| (t[m] - 5.0).max(0.0) * DAYS[m]).sum();
        let evaporation: f32 = thornthwaite(t, latitude).iter().sum();
        let wetness = if evaporation > 1.0 { rain / evaporation } else { 10.0 };
        let dry_months = (0..12).map(|m| ((2.0 * t[m] - p[m]) / DRY_WIDTH + 0.5).clamp(0.0, 1.0)).sum();
        Climate { coldest, warmest, mean, rain, growing, wetness: wetness.min(10.0), dry_months, realm: None, region: None, tides: false, desert: ease(DESERT - wetness, EDGES[3]), sand: false, by_sea: false, spread: None }
    }
}

/// The hours of daylight in the middle of a month at a latitude (degrees).
fn day_hours(latitude: f32, m: usize) -> f32 {
    let day = [15, 46, 75, 105, 135, 162, 198, 228, 258, 288, 318, 344][m] as f32;
    let decl = (TILT.to_radians()) * (std::f32::consts::TAU * (day - 81.0) / 365.0).sin();
    let x = -(latitude.to_radians().tan()) * decl.tan();
    24.0 * x.clamp(-1.0, 1.0).acos() / std::f32::consts::PI
}

/// Thornthwaite's evaporation in each month, mm, as the globe works it out (`climate::thornthwaite`).
pub fn thornthwaite(t: &[f32; 12], latitude: f32) -> [f32; 12] {
    let i: f32 = t.iter().map(|&v| if v > 0.0 { (v / 5.0).powf(1.514) } else { 0.0 }).sum();
    let mut out = [0.0; 12];
    if i <= 0.0 {
        return out;
    }
    let a = 6.75e-7 * i.powi(3) - 7.71e-5 * i * i + 1.792e-2 * i + 0.49239;
    for m in 0..12 {
        let tm = t[m];
        let base = if tm <= 0.0 {
            0.0
        } else if tm < 26.5 {
            16.0 * (10.0 * tm / i).powf(a)
        } else {
            -415.85 + 32.24 * tm - 0.43 * tm * tm
        };
        out[m] = base * day_hours(latitude, m) / 12.0 * DAYS[m] / 30.0;
    }
    out
}

/// The biome of a climate by the globe's rule: Köppen's class (`climate::classify`, after Beck
/// and others, 2018) and the biome for drawing it is one of (`Biome::of`). The summer half is
/// April to September in the north. (The showcase's districts are given their biome, and the test
/// holds each to this rule; a station is given its biome by it, as a spot of the globe will be.)
pub fn biome_of(t: &[f32; 12], p: &[f32; 12], north: bool) -> Biome {
    let tmin = t.iter().cloned().fold(f32::MAX, f32::min);
    let tmax = t.iter().cloned().fold(f32::MIN, f32::max);
    let tann = t.iter().sum::<f32>() / 12.0;
    let pann: f32 = p.iter().sum();
    let summer = |m: usize| if north { (3..=8).contains(&m) } else { !(3..=8).contains(&m) };
    let (mut ps, mut pw) = (0.0f32, 0.0f32);
    let (mut s_dry, mut s_wet, mut w_dry, mut w_wet) = (f32::MAX, 0.0f32, f32::MAX, 0.0f32);
    for m in 0..12 {
        if summer(m) {
            ps += p[m];
            s_dry = s_dry.min(p[m]);
            s_wet = s_wet.max(p[m]);
        } else {
            pw += p[m];
            w_dry = w_dry.min(p[m]);
            w_wet = w_wet.max(p[m]);
        }
    }
    if tmax < 10.0 {
        return if tmax > 0.0 { Biome::Tundra } else { Biome::Ice };
    }
    let pth = 20.0 * tann + if ps >= 0.7 * pann { 280.0 } else if pw >= 0.7 * pann { 0.0 } else { 140.0 };
    if pann < pth {
        return if pann >= 0.5 * pth {
            Biome::Steppe
        } else if tann >= 18.0 {
            Biome::HotDesert
        } else {
            Biome::ColdDesert
        };
    }
    if tmin >= 18.0 {
        let pdry = s_dry.min(w_dry);
        return if pdry >= 60.0 || pdry >= 100.0 - pann / 25.0 { Biome::Rainforest } else { Biome::Savanna };
    }
    let s = s_dry < 40.0 && s_dry < w_wet / 3.0;
    // a summer cool and short (the third letter c or d): fewer than four months of 10 °C
    let short = tmax < 22.0 && t.iter().filter(|&&v| v >= 10.0).count() < 4;
    if tmin > 0.0 {
        return if s { Biome::MediterraneanScrub } else { Biome::TemperateForest };
    }
    if short {
        Biome::BorealForest
    } else if s {
        Biome::MediterraneanScrub
    } else {
        Biome::TemperateForest
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shares_at(name: &str) -> Vec<(String, f32)> {
        let cat = Catalogue::standard();
        let place = cat.places.iter().find(|p| p.name == name).unwrap_or_else(|| panic!("no place {name}"));
        cat.plants.iter().map(|p| p.name.clone()).zip(cat.shares(&place.climate())).collect()
    }

    fn share(s: &[(String, f32)], plant: &str) -> f32 {
        s.iter().find(|(n, _)| n == plant).unwrap_or_else(|| panic!("no plant {plant}")).1
    }

    /// Whether the plant has as large a share as any.
    fn most(s: &[(String, f32)], plant: &str) -> bool {
        s.iter().all(|x| x.1 <= share(s, plant))
    }

    /// The real places with islands of their own on the showcase's map but the one named.
    fn islands_but<'a>(cat: &'a Catalogue, but: &str) -> Vec<&'a Place> {
        let islands = ["Örnsköldsvik", "Coalbrookdale", "Ouro Preto", "Pittsburgh", "Sundarbans", "Ballarat", "Cairo", "Manaus", "Serengeti", "Doñana", "Hustai", "Tarim", "Svalbard", "Tadoba"];
        islands.into_iter().filter(|&n| n != but).map(|n| cat.place(n).unwrap()).collect()
    }

    /// The phase of the year of a day of it (0 the winter's solstice, 21 December).
    fn day(month: usize, d: f32) -> f32 {
        let before: f32 = [31.0, 28.0, 31.0, 30.0, 31.0, 30.0, 31.0, 31.0, 30.0, 31.0, 30.0, 31.0][..month - 1].iter().sum();
        ((10.0 + before + d) / 365.0).rem_euclid(1.0)
    }

    #[test]
    fn at_ornskoldsvik_the_birches_come_out_in_late_may_and_are_bare_by_late_october() {
        let cat = Catalogue::standard();
        let place = cat.places.iter().find(|p| p.name == "Örnsköldsvik").unwrap();
        // its months, read between their middles: January's at the middle of January
        assert!((place.temperature_at(day(1, 15.0)) - place.temperature[0]).abs() < 0.2);
        assert!((place.temperature_at(day(7, 16.0)) - place.temperature[6]).abs() < 0.2);
        let l = place.leafing().unwrap();
        assert!(l.out > day(5, 10.0) && l.out < day(5, 31.0), "{l:?}: out {:.0} days on", l.out * 365.0);
        assert!(l.turn > day(9, 1.0) && l.turn < day(9, 25.0), "{l:?}");
        assert!(l.bare > day(10, 5.0) && l.bare < day(10, 25.0), "{l:?}");
        // and the island's trees are drawn as its: in leaf from then till then, gold in between
        let leafy = |d: f32| isostate_gen::trees::in_leaf(l.island_phase(d), 0);
        assert!(!leafy(day(5, 1.0)) && !leafy(day(4, 15.0)) && !leafy(day(1, 1.0)) && !leafy(day(11, 1.0)));
        assert!(leafy(day(6, 1.0)) && leafy(day(8, 1.0)) && leafy(day(9, 25.0)));
        let gold = l.island_phase(l.gold);
        assert!((gold - Leafing::ISLAND[2]).abs() < 1e-3, "{gold}");
        // round the year without a jump backwards, but at the year's end
        let mut last = l.island_phase(l.out);
        for k in 1..365 {
            let now = l.island_phase(l.out + k as f32 / 365.0);
            assert!(now >= last - 1e-5 || last > 0.9 && now < 0.3, "{last} then {now} on day {k}");
            last = now;
        }
        // where the year never warms enough to leaf in, nor cools enough to shed in, there is none
        for name in ["Singapore", "Summit Camp"] {
            let p = cat.places.iter().find(|p| p.name == name).unwrap();
            assert!(p.leafing().is_none(), "{name}");
        }
    }

    #[test]
    fn the_catalogue_reads_and_each_place_is_the_biome_it_stands_for() {
        let cat = Catalogue::standard();
        assert!(cat.plants.len() >= 10, "{} plants", cat.plants.len());
        for b in Biome::ALL {
            let place = cat.place_for(b).unwrap_or_else(|| panic!("no place stands for {}", b.name()));
            assert_eq!(biome_of(&place.temperature, &place.rain, place.latitude >= 0.0), b, "{}", place.name);
        }
        // a catalogue that is wrong says so
        assert!(Catalogue::read(&plant_row("baobab")).unwrap_err().contains("baobab"));
        // and so does a row of a lineage that is none of its, a plant of an animal's lineage, a
        // lineage of a role that is none, and a lineage that is no row's
        let maple = plant_row("maple");
        assert!(Catalogue::read(&maple.replace("lineage = \"x\"", "lineage = \"z\"")).unwrap_err().contains("none of the catalogue's"));
        assert!(Catalogue::read(&maple.replace("role = \"broadleaf\"", "role = \"grazer\"")).unwrap_err().contains("an animal's"));
        assert!(Catalogue::read(&maple.replace("role = \"broadleaf\"", "role = \"tree\"")).unwrap_err().contains("none of broadleaf"));
        let unused = "[[lineage]]\nname = \"w\"\nrole = \"broadleaf\"\nage = 10\nsea = \"none\"\nearth = \"europe\"\n";
        assert!(Catalogue::read(&format!("{unused}{maple}")).unwrap_err().contains("no plant, flower or animal of its own"));
        assert!(Catalogue::read("[[place]]\nname = \"x\"\nbiome = \"swamp\"\nlatitude = 0\ntemperature = [0,0,0,0,0,0,0,0,0,0,0,0]\nrain = [0,0,0,0,0,0,0,0,0,0,0,0]\n").unwrap_err().contains("swamp"));
    }

    /// The planet's rocks (`isostate_globe::rock::Rock`) each stand as one of the catalogue's
    /// (`Catalogue::rock_of`): its granite and gneiss as granite, its chalk and marble as limestone,
    /// its river's alluvium and wind's loess as silt, its glaciers' outwash as sand; the rest, and
    /// the sea, as stone. A rock that names one the planet has not, or one another names, is wrong.
    #[test]
    fn the_planet_s_rocks_are_the_catalogue_s() {
        use isostate_core::globeland::rock::Rock as Planet;
        let cat = Catalogue::standard();
        let of = |r: Planet| cat.rock_of(r as u8);
        assert_eq!([of(Planet::Gneiss), of(Planet::Granite), of(Planet::Chalk), of(Planet::Marble), of(Planet::Quartzite)], ["granite", "granite", "limestone", "limestone", "quartzite"]);
        assert_eq!([of(Planet::RedBeds), of(Planet::Alluvium), of(Planet::Loess), of(Planet::Outwash)], ["sandstone", "silt", "silt", "sand"]);
        assert_eq!([of(Planet::Basalt), of(Planet::Till), of(Planet::Slate)], [STONE; 3]);
        assert_eq!(cat.rock_of(255), STONE);
        // every rock of the planet's one of the catalogue's, and some of each of the catalogue's but
        // stone the planet's
        for r in Planet::ALL {
            assert!(cat.rocks.iter().any(|c| c.name == of(r)), "{}", r.name());
        }
        for c in cat.rocks.iter().filter(|c| c.name != STONE) {
            assert!(!c.planet.is_empty(), "the catalogue's {} stands for none of the planet's rocks", c.name);
        }
        let rock = |planet: &str| format!("[[rock]]\nname = \"granite\"\nturf = 0.1\nplanet = [{planet}]\n");
        assert!(Catalogue::read(&rock("\"granit\"")).unwrap_err().contains("which is none of"));
        assert!(Catalogue::read(&format!("{}{}", rock("\"granite\""), rock("\"granite\"").replace("name = \"granite\"", "name = \"sand\""))).unwrap_err().contains("two"));
    }

    #[test]
    fn the_climate_of_a_place_is_worked_out_as_the_globe_does() {
        let cat = Catalogue::standard();
        let london = cat.places.iter().find(|p| p.name == "London").unwrap();
        let c = london.climate();
        // the globe's test: Thornthwaite's method gives London about 600 to 700 mm a year
        let pet: f32 = thornthwaite(&london.temperature, london.latitude).iter().sum();
        assert!((550.0..750.0).contains(&pet), "London's evaporation {pet:.0} mm");
        assert_eq!((c.coldest, c.warmest), (5.0, 18.0));
        assert!((2000.0..2600.0).contains(&c.growing), "London's degree-days {}", c.growing);
        assert_eq!(c.dry_months, 0.0);
        let rome = cat.places.iter().find(|p| p.name == "Rome").unwrap().climate();
        assert_eq!(rome.dry_months, 3.0, "Rome's dry summer: June to August");
        let summit = cat.places.iter().find(|p| p.name == "Summit Camp").unwrap().climate();
        assert_eq!(summit.growing, 0.0);
    }

    #[test]
    fn each_place_grows_what_it_is_known_for() {
        let s = shares_at("Singapore");
        assert!(share(&s, "rainforest giant") > 0.8, "{s:?}");
        assert!(share(&s, "acacia") == 0.0 && share(&s, "oak") == 0.0, "{s:?}");
        let s = shares_at("Bamako");
        assert!(share(&s, "acacia") > 0.15 && share(&s, "rainforest giant") == 0.0, "{s:?}");
        // the desert's shrubs; no cactus (the Americas' alone: Cairo is palearctic), and no tree
        // away from the river's water, not even its own date palm
        let s = shares_at("Cairo");
        assert!(share(&s, "saltbush and creosote") > 0.1 && share(&s, "cactus") == 0.0, "{s:?}");
        let trees: f32 = ["rainforest giant", "oak", "beech", "spruce", "larch", "pine", "birch", "olive and holm oak", "acacia", "palm", "date palm", "sunt", "tamarisk"].iter().map(|p| share(&s, p)).sum();
        assert_eq!(trees, 0.0, "no trees in the desert away from water: {s:?}");
        // no cactus in Asia's cold deserts, the winter kills it: their own shrubs, the Tarim's,
        // and not the Americas' and the Sahara's
        let s = shares_at("Kashgar");
        assert!(share(&s, "camelthorn") > 0.1 && share(&s, "saxaul") > 0.0 && share(&s, "cactus") == 0.0 && share(&s, "saltbush and creosote") == 0.0, "{s:?}");
        // and no tree away from the rivers' water, not even the desert poplar
        assert_eq!(share(&s, "desert poplar") + share(&s, "russian olive"), 0.0, "{s:?}");
        // the steppe's grass and its wormwoods, the camelthorn where they give out and a little
        // of the sands' saxaul and calligonum, but not the shrubs of the desert's water under the
        // land
        let s = shares_at("Astrakhan");
        let above: f32 = s.iter().filter(|x| x.0 != "desert wormwoods").map(|x| x.1).sum();
        assert!(share(&s, "oak") == 0.0 && above < 0.2, "the steppe is grass and wormwood: {s:?}");
        assert!(share(&s, "desert wormwoods") > 0.05, "{s:?}");
        assert!(share(&s, "camelthorn") > 0.05 && share(&s, "saxaul") < share(&s, "camelthorn") / 8.0, "{s:?}");
        assert!(share(&s, "saltcedar") == 0.0 && share(&s, "nitre bush and saltworts") == 0.0, "{s:?}");
        // the Mediterranean's dry summer keeps the deciduous oak out and lets the olive in
        let s = shares_at("Rome");
        assert!(share(&s, "olive and holm oak") > 0.2 && share(&s, "oak") + share(&s, "beech") == 0.0 && share(&s, "cypress") > 0.0, "{s:?}");
        // the oak the most of an English wood, the beech and the ash with it, the hazel under them
        let s = shares_at("London");
        assert!(s.iter().all(|x| x.1 <= share(&s, "oak")) && share(&s, "oak") + share(&s, "beech") > 0.5, "{s:?}");
        let under = &under_each("London")[Site::Fresh.index()];
        assert!(share(&s, "ash") > 0.08 && share(under, "hazel") > 0.03, "{s:?} {under:?}");
        assert!(share(&s, "olive and holm oak") == 0.0 && share(&s, "pine") == 0.0 && share(&s, "mediterranean pine") == 0.0, "{s:?}");
        // Yakutsk's winter is too cold for spruce: larch and birch
        let s = shares_at("Yakutsk");
        assert!(share(&s, "larch") > 0.5 && share(&s, "birch") > 0.0 && share(&s, "spruce") == 0.0, "{s:?}");
        assert_eq!(share(&s, "saltbush and creosote"), 0.0, "no desert shrubs in the taiga: {s:?}");
        // the high Arctic's prostrate shrubs (Utqiagvik's summer is the Arctic's subzone C, as
        // Svalbard's is), and not the low shrubs of its warmer edge, nor a tree
        let s = shares_at("Utqiagvik");
        let high = ["bell heather", "polar willow", "mountain avens", "cottongrass"];
        assert!(high.iter().map(|p| share(&s, p)).sum::<f32>() > 0.3 && share(&s, "dwarf willow and birch") == 0.0, "{s:?}");
        assert!(s.iter().filter(|(n, _)| !high.contains(&n.as_str())).all(|x| x.1 == 0.0), "no trees on the tundra: {s:?}");
        let s = shares_at("Summit Camp");
        assert!(s.iter().all(|x| x.1 == 0.0), "nothing on the ice: {s:?}");
    }

    #[test]
    fn at_ornskoldsvik_the_pine_holds_the_dry_ground_and_the_spruce_the_fresh() {
        let cat = Catalogue::standard();
        let place = cat.place("Örnsköldsvik").expect("Örnsköldsvik is in the catalogue");
        assert_eq!(biome_of(&place.temperature, &place.rain, true), Biome::BorealForest);
        let c = place.climate();
        assert!((1000.0..1300.0).contains(&c.growing), "degree-days {}", c.growing);
        assert!(c.wetness > 1.0 && c.dry_months == 0.0, "{c:?}");
        let on = |site: Site| -> Vec<(String, f32)> { cat.plants.iter().map(|p| p.name.clone()).zip(cat.shares_on(&c, site)).collect() };
        let (rock, dry, fresh, moist, wet, shore) = (on(Site::Rock), on(Site::Dry), on(Site::Fresh), on(Site::Moist), on(Site::Wet), on(Site::Shore));
        for s in [&rock, &dry, &fresh, &moist, &wet, &shore] {
            // no oak this far north (its line is at the Dalälven, three degrees south), nor the
            // English wood's other trees with it, no larch (Siberia's), nothing of other climates
            for gone in ["oak", "beech", "ash", "alder", "willow", "yew", "holly", "hawthorn", "hazel", "larch", "rainforest giant", "atlantic forest", "ipê", "embaúba", "candeia", "cerrado tree", "tree fern", "olive and holm oak", "mediterranean pine", "cypress", "acacia", "palm", "canela-de-ema", "cactus", "saltbush and creosote", "dwarf willow and birch"] {
                assert_eq!(share(s, gone), 0.0, "{gone}: {s:?}");
            }
        }
        assert!(share(&fresh, "spruce") > 0.45 && share(&fresh, "pine") < share(&fresh, "spruce") / 3.0, "{fresh:?}");
        assert!(share(&moist, "spruce") > 0.6 && share(&moist, "grey alder") > 0.0, "{moist:?}");
        assert!(share(&dry, "pine") > 0.5 && share(&dry, "spruce") < 0.2, "{dry:?}");
        assert!(share(&rock, "pine") > 0.15 && share(&rock, "spruce") == 0.0 && share(&rock, "juniper") > 0.0, "{rock:?}");
        assert!(trees(&rock) < 0.4, "the rock mostly bare of trees: {rock:?}");
        // the mire's dwarf shrubs, with its reed and its sedges, which take theirs first
        assert!(share(&wet, "bog shrubs") > 0.08 && share(&fresh, "bog shrubs") == 0.0, "{wet:?}");
        assert!(share(&shore, "grey alder") > 0.1 && share(&dry, "grey alder") == 0.0, "{shore:?}");
        for s in [&dry, &fresh, &moist] {
            assert!(share(s, "birch") > 0.02 && share(s, "aspen") > 0.0 && share(s, "rowan") > 0.0, "{s:?}");
        }
    }

    /// That nothing grows on these kinds of ground (`on_each`'s) but what one of `ours` names.
    fn only(sites: &[&Vec<(String, f32)>], ours: &[&[&str]]) {
        for s in sites {
            for (name, x) in s.iter() {
                assert!(*x == 0.0 || ours.iter().any(|o| o.contains(&name.as_str())), "{name}: {s:?}");
            }
        }
    }

    /// The animals at a place: those more than half suited to it.
    fn animals_of<'a>(cat: &'a Catalogue, place: &Place) -> Vec<&'a str> {
        cat.animals.iter().filter(|a| a.suits_place(place) > 0.5).map(|a| a.name.as_str()).collect()
    }

    /// The shares of the plants on each kind of ground at a place, in `Site`'s order.
    fn on_each(name: &str) -> [Vec<(String, f32)>; 6] {
        each_by(name, Catalogue::shares_on)
    }

    /// The shares of the plants under the trees on each kind of ground at a place (the woods'
    /// floor's, `Catalogue::under_shares_on`), in `Site`'s order.
    fn under_each(name: &str) -> [Vec<(String, f32)>; 6] {
        each_by(name, Catalogue::under_shares_on)
    }

    /// A place's plants named, with their shares on each kind of ground by `shares`.
    fn each_by(name: &str, shares: fn(&Catalogue, &Climate, Site) -> Vec<f32>) -> [Vec<(String, f32)>; 6] {
        let cat = Catalogue::standard();
        let c = cat.place(name).unwrap_or_else(|| panic!("{name} is in the catalogue")).climate();
        Site::ALL.map(|site| cat.plants.iter().map(|p| p.name.clone()).zip(shares(&cat, &c, site)).collect())
    }

    fn sum(s: &[(String, f32)]) -> f32 {
        s.iter().map(|x| x.1).sum()
    }

    /// The trees of a kind of ground: all its plants but the low (their lineages' roles,
    /// `Kind::Low`): the shrubs, the dwarf shrubs and the ground ferns, which leave a crest as open
    /// as they find it, the gorse on the Wrekin's and the mountain laurel on the Alleghenies' rocks,
    /// and the bracken on both; nor the sedges and the reeds, which leave the marsh as open.
    fn of_trees(s: &[(String, f32)]) -> Vec<(String, f32)> {
        let cat = Catalogue::standard();
        let low = |name: &str| cat.plants.iter().find(|p| p.name == name).is_some_and(|p| ROLES[cat.lineages[p.lineage].role].kind == Kind::Low);
        s.iter().filter(|x| !low(&x.0)).cloned().collect()
    }

    /// The share of a kind of ground its trees take (`of_trees`).
    fn trees(s: &[(String, f32)]) -> f32 {
        sum(&of_trees(s))
    }

    /// Coalbrookdale's land comes out as the Severn Gorge's woods: oak on the ordinary slopes with
    /// ash among it, the ash the most on the limestone's dry slopes and in the damp dingles, yew
    /// with the oak and the ash on the crests and edges, open woods there, alder and willow along
    /// the water, and under the trees (the woods' floor) the hazel and the holly; none of the
    /// north's spruce or pine nor of the tropics' trees.
    #[test]
    fn at_coalbrookdale_the_oak_and_the_ash_hold_the_gorge_and_the_alder_its_water() {
        let cat = Catalogue::standard();
        let place = cat.place("Coalbrookdale").expect("Coalbrookdale is in the catalogue");
        assert_eq!(biome_of(&place.temperature, &place.rain, true), Biome::TemperateForest);
        let c = place.climate();
        assert!((1600.0..2000.0).contains(&c.growing) && c.dry_months == 0.0 && c.wetness > 0.9, "{c:?}");
        let [rock, dry, fresh, moist, wet, shore] = on_each("Coalbrookdale");
        for s in [&rock, &dry, &fresh, &moist, &wet, &shore] {
            for gone in ["spruce", "larch", "pine", "grey alder", "rainforest giant", "atlantic forest", "ipê", "embaúba", "candeia", "cerrado tree", "tree fern", "olive and holm oak", "mediterranean pine", "cypress", "palm", "canela-de-ema", "cactus"] {
                assert_eq!(share(s, gone), 0.0, "{gone}: {s:?}");
            }
        }
        assert!(fresh.iter().all(|x| x.1 <= share(&fresh, "oak")) && share(&fresh, "beech") > 0.08 && share(&fresh, "ash") > 0.08, "{fresh:?}");
        let under = under_each("Coalbrookdale");
        assert!(share(&under[Site::Fresh.index()], "hazel") > 0.05, "{:?}", under[Site::Fresh.index()]);
        assert!(share(&dry, "ash") > 0.2 && share(&dry, "yew") > 0.02 && share(&dry, "hawthorn") > 0.02, "{dry:?}");
        assert!(moist.iter().all(|x| x.1 <= share(&moist, "ash")) && share(&moist, "alder") > 0.04, "{moist:?}");
        // the crests and the steep edges open woods, as Benthall Edge and the Wrekin's slopes
        // are: the oak, the ash and the yew the most on them, and the trees fewer than on the
        // ordinary slopes
        let crest = ["oak", "ash", "yew"];
        assert!(crest.iter().all(|n| share(&rock, n) > 0.1) && rock.iter().filter(|x| !crest.contains(&x.0.as_str())).all(|x| x.1 < 0.08), "the oak, the ash and the yew on the crests: {rock:?}");
        assert!(trees(&rock) < 0.6 && trees(&rock) < sum(&fresh) - 0.2, "the crests more open than the slopes: {rock:?} {fresh:?}");
        // (three in ten of the wet ground the alder's and the willow's since round 151, the
        // cattails' share of the fens taken before theirs)
        assert!(share(&wet, "alder") + share(&wet, "willow") > 0.3 && share(&shore, "alder") > 0.2 && share(&shore, "willow") > 0.1, "{wet:?} {shore:?}");
        for s in [&fresh, &moist] {
            assert!(share(s, "birch") > 0.02, "{s:?}");
        }
        // the holly under the trees of the ordinary slopes; in the damp dingles it would be, but is
        // too few there beside the hazel, and left out (`RARE`)
        let holly = cat.plants.iter().position(|p| p.name == "holly").unwrap();
        let (fresh_under, moist_under) = (&under[Site::Fresh.index()], &under[Site::Moist.index()]);
        assert!(share(fresh_under, "holly") > 0.0, "{fresh_under:?}");
        assert!(cat.under_on(&c, Site::Moist)[holly] > 0.0 && share(moist_under, "holly") == 0.0, "{moist_under:?}");
    }

    /// Ouro Preto's land comes out as the highlands' mosaic: the Atlantic forest in the valleys and
    /// on the ordinary slopes, the candeia and the cerrado's trees on the dry slopes, the
    /// canela-de-ema on the rock, the embaúba and the tree ferns along the water, the macaúba and
    /// the jerivá, its palms, by the water and in the wet campo, which is open; none of the
    /// temperate or the north's trees, nor the lowland's giants, nor the Amazon's trees and palms,
    /// which want its warmth (nor the Old World's palm: Lexi, 8 December 2026, "Add Amazon").
    #[test]
    fn at_ouro_preto_the_forest_holds_the_valleys_and_the_campo_the_ridges() {
        let cat = Catalogue::standard();
        let place = cat.place("Ouro Preto").expect("Ouro Preto is in the catalogue");
        // Cwb: no month cold, a dry winter (the south's, June to August)
        assert_eq!(biome_of(&place.temperature, &place.rain, false), Biome::TemperateForest);
        let c = place.climate();
        assert!(c.coldest > 15.0 && c.warmest < 22.0 && c.dry_months == 3.0 && c.wetness > 1.3, "{c:?}");
        // its island on the showcase is its highland, the shore standing for the valleys' floor:
        // its months were kept 128 m above that island's sea, where Coalbrookdale's were kept 72 m
        // above its own
        assert_eq!((place.base, place.station()), (1000.0, 128.0));
        assert_eq!(cat.place("Coalbrookdale").unwrap().station(), 72.0);
        let [rock, dry, fresh, moist, wet, shore] = on_each("Ouro Preto");
        for s in [&rock, &dry, &fresh, &moist, &wet, &shore] {
            for gone in ["rainforest giant", "oak", "beech", "ash", "alder", "willow", "birch", "yew", "holly", "hawthorn", "hazel", "spruce", "pine", "mediterranean pine", "olive and holm oak", "acacia", "cactus", "palm"] {
                assert_eq!(share(s, gone), 0.0, "{gone}: {s:?}");
            }
            for gone in ["samaúma", "angelim and piquiá", "buriti", "patauá and bacaba", "açaí", "matamatá and abiurana", "capitari", "arapari and macacarecuia", "jauari"] {
                assert_eq!(share(s, gone), 0.0, "{gone}: {s:?}");
            }
        }
        for s in [&fresh, &wet, &shore] {
            assert!(share(s, "macaúba and jerivá") > 0.03, "{s:?}");
        }
        assert!(fresh.iter().all(|x| x.1 <= share(&fresh, "atlantic forest")) && share(&fresh, "ipê") > 0.03, "{fresh:?}");
        assert!(share(&moist, "atlantic forest") > 0.6 && share(&moist, "tree fern") > 0.02, "{moist:?}");
        assert!(share(&dry, "candeia") + share(&dry, "cerrado tree") > 0.25 && share(&dry, "atlantic forest") < 0.15, "{dry:?}");
        assert!(rock.iter().all(|x| x.1 <= share(&rock, "canela-de-ema")) && sum(&rock) < 0.5, "{rock:?}");
        assert!(sum(&wet) < 0.3, "the wet campo open: {wet:?}");
        assert!(share(&shore, "embaúba") > 0.05 && share(&shore, "tree fern") > 0.02, "{shore:?}");
    }

    /// Pittsburgh's land comes out as the Allegheny plateau's woods are: oaks and hickories the
    /// most on the dry ridges and the ordinary slopes, with the red maple and the black cherry
    /// among them; the tulip tree, the sugar maple and the beech in the coves and on the moist
    /// slopes, the hemlock in the ravines; the sycamore, the silver maple and the black willow
    /// along the rivers. None of Europe's trees, whose climate it is as much as theirs, nor of the
    /// tropics' or the north's (Lexi, 7 December 2026: "Add Pittsburgh next").
    #[test]
    fn at_pittsburgh_the_oak_holds_the_ridges_the_tulip_tree_the_coves_and_the_sycamore_the_banks() {
        let cat = Catalogue::standard();
        let place = cat.place("Pittsburgh").expect("Pittsburgh is in the catalogue");
        assert_eq!(biome_of(&place.temperature, &place.rain, true), Biome::TemperateForest);
        let c = place.climate();
        // a cold winter (January's mean under nought, where Coalbrookdale's is over four), a long
        // hot summer, rain the year round
        assert!(c.coldest < 0.0 && c.warmest > 22.0 && (2500.0..3000.0).contains(&c.growing) && c.dry_months == 0.0 && c.wetness > 1.2, "{c:?}");
        assert_eq!((place.realm, place.rock.as_str(), place.station()), (Some(Realm::Nearctic), "sandstone", 151.0));
        let [rock, dry, fresh, moist, wet, shore] = on_each("Pittsburgh");
        // the palearctic's own, whole or by its regions
        let palearctic = |p: &&Plant| p.realms == [Realm::Palearctic] || p.realms.is_empty() && !p.regions.is_empty() && p.regions.iter().all(|g| g.realm() == Realm::Palearctic);
        let europe: Vec<&str> = cat.plants.iter().filter(palearctic).map(|p| p.name.as_str()).collect();
        assert!(europe.len() >= 15 && europe.contains(&"oak") && europe.contains(&"beech") && europe.contains(&"hazel"), "{europe:?}");
        for s in [&rock, &dry, &fresh, &moist, &wet, &shore] {
            for gone in europe.iter().chain(&["larch", "rainforest giant", "atlantic forest", "ipê", "embaúba", "candeia", "cerrado tree", "tree fern", "olive and holm oak", "mediterranean pine", "cypress", "acacia", "palm", "canela-de-ema", "cactus", "saltbush and creosote", "dwarf willow and birch"]) {
                assert_eq!(share(s, gone), 0.0, "{gone}: {s:?}");
            }
        }
        // the oak and the hickory the most of the dry ridges and the ordinary slopes
        assert!(dry.iter().all(|x| x.1 <= share(&dry, "oak and hickory")) && share(&dry, "oak and hickory") > 0.4, "{dry:?}");
        assert!(fresh.iter().all(|x| x.1 <= share(&fresh, "oak and hickory")), "{fresh:?}");
        assert!(share(&fresh, "tulip tree") > 0.1 && share(&fresh, "sugar maple and beech") > 0.1 && share(&fresh, "red maple and black cherry") > 0.15, "{fresh:?}");
        // the coves' mixed woods: the sugar maple, the beech and the tulip tree, the hemlock with
        // them
        assert!(moist.iter().all(|x| x.1 <= share(&moist, "sugar maple and beech")) && share(&moist, "tulip tree") > 0.2 && share(&moist, "hemlock") > 0.05, "{moist:?}");
        assert!(share(&dry, "hemlock") == 0.0 && share(&shore, "hemlock") == 0.0, "the hemlock keeps to the cool ravines");
        // the crests open oak woods, with the hemlock on their shaded rock: some three slots in
        // five trees, a quarter fewer than on the slopes (the mountain laurel under them since the
        // hundred-and-first round, its slots theirs)
        assert!(rock.iter().all(|x| x.1 <= share(&rock, "oak and hickory")) && share(&rock, "hemlock") > 0.0 && trees(&rock) < 0.65 && trees(&rock) < sum(&fresh) - 0.25, "{} {} {rock:?}", trees(&rock), sum(&fresh));
        // the rivers' banks the floodplain's trees alone, none of the slopes'
        assert!(share(&shore, "silver maple and box-elder") > 0.25 && share(&shore, "sycamore and cottonwood") > 0.2 && share(&shore, "black willow") > 0.05, "{shore:?}");
        for upland in ["tulip tree", "oak and hickory", "sugar maple and beech", "red maple and black cherry"] {
            assert_eq!(share(&shore, upland), 0.0, "{upland} on the banks: {shore:?}");
        }
        // (a fifth and more of the swamps the silver maple's and the black willow's since round
        // 151, the cattails' share of them taken before theirs)
        assert!(share(&wet, "silver maple and box-elder") + share(&wet, "black willow") > 0.2 && share(&wet, "red maple and black cherry") > 0.1, "the swamps' red maple: {wet:?}");
        for s in [&rock, &dry, &fresh, &moist] {
            assert_eq!(share(s, "silver maple and box-elder") + share(s, "black willow"), 0.0, "{s:?}");
        }
        // its trees come out in April, turn late in October, are at their colour early in
        // November and bare late in it: by the months' warmth alone (`Place::leafing`), a week or
        // two after the Allegheny's own woods, which are at their colour in the third week of
        // October and mostly bare by the middle of November
        let l = place.leafing().expect("Pittsburgh's trees shed");
        let said = format!("{l:?}: days {:.0} {:.0} {:.0} {:.0}", l.out * 365.0, l.turn * 365.0, l.gold * 365.0, l.bare * 365.0);
        assert!(l.out > day(4, 1.0) && l.out < day(4, 25.0), "{said}");
        assert!(l.turn > day(10, 10.0) && l.turn < day(11, 1.0), "{said}");
        assert!(l.gold > day(10, 25.0) && l.gold < day(11, 20.0), "{said}");
        assert!(l.bare > day(11, 10.0) && l.bare < day(12, 5.0), "{said}");
    }

    /// The Sundarbans' land comes out as the delta's forest is (Lexi, 7 December 2026: "go for 2
    /// and 7 from list one"): the mangroves alone on every kind of ground, the salt of its tides
    /// keeping off the palm and the acacia that its months would grow; the gewa and the sundari
    /// the most, the goran under them and the most of the basins, the keora, the baen and the
    /// golpata on the shore's new mud, the hental on the higher ground. A mangrove grows nowhere the
    /// tides do not come, whatever its months; and where they come, the dry season does not bare
    /// the trees, the tides watering the ground through it.
    #[test]
    fn at_the_sundarbans_the_mangroves_alone_the_gewa_and_the_sundari_the_most() {
        let cat = Catalogue::standard();
        let place = cat.place("Sundarbans").expect("the Sundarbans is in the catalogue");
        // Aw: no month cold, the monsoon's rain from June to October and its winter dry
        assert_eq!(biome_of(&place.temperature, &place.rain, true), Biome::Savanna);
        let c = place.climate();
        assert!(c.tides && c.coldest > 18.0 && c.warmest > 28.0 && c.dry_months >= 4.0 && c.rain > 1500.0, "{c:?}");
        assert_eq!((place.realm, place.rock.as_str(), place.has_winter()), (Some(Realm::Indomalaya), "silt", false));
        let [rock, dry, fresh, moist, wet, shore] = on_each("Sundarbans");
        let mangroves = ["sundari", "keora", "passur and kankra", "baen", "gewa", "golpata", "hental", "goran"];
        only(&[&rock, &dry, &fresh, &moist, &wet, &shore], &[&mangroves]);
        // its months without its tides would grow India's own dry forest's trees, the semal and
        // the arjun of its streams (Tadoba's), and no mangrove; and with them, each of its own
        let plant = |name: &str| cat.plants.iter().find(|p| p.name == name).unwrap_or_else(|| panic!("no plant {name}"));
        let no_tides = Climate { tides: false, ..c };
        assert!(plant("semal").suits(&no_tides) > 0.3 && plant("arjun and jamun").suits(&no_tides) > 0.3, "{} {}", plant("semal").suits(&no_tides), plant("arjun and jamun").suits(&no_tides));
        for name in mangroves {
            assert_eq!(plant(name).suits(&no_tides), 0.0, "{name}");
            assert!(plant(name).suits(&c) > 0.5, "{name}");
        }
        // nor at Singapore, the land of biomes' rainforest, whose months suit the mangroves too
        let [_, _, sg_fresh, _, sg_wet, sg_shore] = on_each("Singapore");
        for s in [&sg_fresh, &sg_wet, &sg_shore] {
            for name in mangroves {
                assert_eq!(share(s, name), 0.0, "{name}: {s:?}");
            }
        }
        // no rock on a delta's silt to speak of, and its dry ground the hental's and the goran's
        assert!(sum(&rock) < 0.05 && share(&dry, "hental") + share(&dry, "goran") > 0.5, "{rock:?} {dry:?}");
        // the gewa and the sundari the most of the higher and the moist ground
        for s in [&fresh, &moist] {
            let most = share(s, "gewa").max(share(s, "sundari"));
            assert!(s.iter().all(|x| x.1 <= most) && share(s, "gewa") > 0.15 && share(s, "sundari") > 0.1, "{s:?}");
        }
        // the basins the gewa's the most, and then the goran's thickets
        assert!(wet.iter().all(|x| x.1 <= share(&wet, "gewa")) && wet.iter().filter(|x| x.1 > share(&wet, "goran")).count() == 1 && share(&wet, "goran") > 0.15, "{wet:?}");
        // the shore's new mud the keora's, the baen's and the golpata's
        assert!(share(&shore, "keora") + share(&shore, "baen") + share(&shore, "golpata") > 0.5, "{shore:?}");
        // the hental on the higher ground: none on the shore or in the basins, and on the moist
        // ground too few to be kept there (`RARE`)
        assert!(share(&wet, "hental") == 0.0 && share(&shore, "hental") == 0.0 && share(&fresh, "hental") > 0.05 && share(&dry, "hental") > 0.3);
        let hental = cat.plants.iter().position(|p| p.name == "hental").unwrap();
        assert!(!cat.common_plants(&c, Site::Moist)[hental] && cat.common_plants(&c, Site::Fresh)[hental]);
        // by the dry season's rule, which goes by the rain alone, its gewa would turn early in
        // November and be bare from the middle of December to June; but the tides water its
        // ground through the dry season, and its broadleaves are in leaf the year round, as
        // Singapore's are, where a place too cold to leaf in has none
        let by_rain = place.dry_year().expect("its dry season would bare it");
        let said = format!("{by_rain:?}: days {:.0} {:.0}", by_rain.bare.fract() * 365.0, by_rain.out * 365.0);
        assert!(by_rain.bare.fract() > day(12, 1.0) && by_rain.out > day(5, 20.0) && by_rain.out < day(6, 30.0), "{said}");
        assert!(place.leafing().is_none() && place.ever_in_leaf());
        assert!(cat.place("Singapore").unwrap().ever_in_leaf());
        for name in ["Ouro Preto", "Pittsburgh", "Summit Camp"] {
            assert!(!cat.place(name).unwrap().ever_in_leaf(), "{name}");
        }
    }

    /// Ballarat's land comes out as the goldfields' woods are (Lexi, 7 December 2026: "go for 2
    /// and 7 from list one"): the messmate and the peppermints the most of the dry ridges'
    /// forest, the sheoak on the stony rises, the manna gum the most of the flats and the creeks'
    /// woodland, the swamp gum of the wet flats, the blackwood in the gullies and along the
    /// creeks, the wattles under them all. Its own trees alone: Europe's, whose climate it is as
    /// much as theirs (the English oak would grow there, and is planted in its streets), none;
    /// and Ballarat's at none of Europe's places, whose climates would suit them.
    #[test]
    fn at_ballarat_the_messmate_holds_the_ridges_the_manna_gum_the_flats_and_the_swamp_gum_the_wet() {
        let cat = Catalogue::standard();
        let place = cat.place("Ballarat").expect("Ballarat is in the catalogue");
        // Cfb: a cool summer, no month cold, the rain the year round with a little more in the
        // winter and March the driest
        assert_eq!(biome_of(&place.temperature, &place.rain, place.latitude >= 0.0), Biome::TemperateForest);
        let c = place.climate();
        assert!(c.coldest > 6.0 && c.coldest < 8.0 && c.warmest > 18.0 && c.warmest < 20.0 && (2400.0..3000.0).contains(&c.growing) && c.dry_months <= 1.0 && c.wetness > 0.8, "{c:?}");
        assert_eq!((place.realm, place.rock.as_str(), place.station(), place.has_winter()), (Some(Realm::Australasia), "sandstone", 35.0, false));
        let ours = ["messmate and scentbark", "manna gum and candlebark", "peppermints", "swamp gum and yarra gum", "blackwood", "silver and black wattle", "sheoaks"];
        // and the southern lands' ferns under them, New Zealand's too, and Australia's reed and
        // sedges in its marshes and by its water, and its bulrushes, the cumbungi (round 151)
        let ferns = ["southern bracken", "hard and shield ferns"];
        let marsh = ["common reed", "bulrushes", "tussock sedges", "flatsedges"];
        // and the epacrids, the southern heaths, on its ridges (the hundred-and-thirty-ninth round)
        let dwarf = ["epacrids"];
        let [rock, dry, fresh, moist, wet, shore] = on_each("Ballarat");
        only(&[&rock, &dry, &fresh, &moist, &wet, &shore], &[&ours, &ferns, &marsh, &dwarf]);
        let [rock, dry, fresh, moist, shore] = [&rock, &dry, &fresh, &moist, &shore].map(|s| of_trees(s));
        let plant = |name: &str| cat.plants.iter().find(|p| p.name == name).unwrap_or_else(|| panic!("no plant {name}"));
        for name in ours {
            // Australia's, and the sheoaks New Guinea's too
            let regions: &[Region] = if name == "sheoaks" { &[Region::Australia, Region::NewGuinea] } else { &[Region::Australia] };
            assert_eq!((plant(name).realms.as_slice(), plant(name).regions.as_slice()), (&[][..], regions), "{name}");
            assert!(plant(name).suits(&c) > 0.5, "{name}");
        }
        // the English oak and the ash would grow there by its months, and London's months would
        // grow the messmate and the manna gum; but each grows its own
        let london = cat.place("London").unwrap().climate();
        for (name, at, home) in [("oak", c, london), ("beech", c, london), ("ash", c, london), ("messmate and scentbark", london, c), ("manna gum and candlebark", london, c)] {
            assert!(plant(name).suits(&Climate { realm: None, ..at }) > 0.5, "{name}: its climate suits it");
            assert_eq!(plant(name).suits(&at), 0.0, "{name}");
            assert!(plant(name).suits(&home) > 0.5, "{name}");
        }
        // the dry ridges the messmate's the most, and the peppermints' next
        assert!(dry.iter().all(|x| x.1 <= share(&dry, "messmate and scentbark")) && share(&dry, "messmate and scentbark") > 0.12, "{dry:?}");
        assert!(share(&dry, "peppermints") > 0.08 && share(&dry, "silver and black wattle") > 0.04 && share(&dry, "sheoaks") > 0.02, "{dry:?}");
        // the stony rises open sheoak woods, thin over the rock
        assert!(rock.iter().all(|x| x.1 <= share(&rock, "sheoaks")) && share(&rock, "sheoaks") > 0.08 && sum(&rock) < 0.25, "{rock:?}");
        // the flats and the valleys the manna gum's the most, and the creeks' banks
        for s in [&fresh, &moist, &shore] {
            assert!(s.iter().all(|x| x.1 <= share(s, "manna gum and candlebark")) && share(s, "manna gum and candlebark") > 0.05, "{s:?}");
        }
        assert!(share(&moist, "blackwood") > 0.05 && share(&moist, "swamp gum and yarra gum") > 0.05 && share(&moist, "messmate and scentbark") > 0.05, "{moist:?}");
        assert!(share(&shore, "swamp gum and yarra gum") > 0.07 && share(&shore, "blackwood") > 0.05, "{shore:?}");
        // the wet flats the swamp gum's, thinly wooded over the sedges and the reed (and since
        // round 163 the flatsedges, which leave it a little under a twentieth)
        let wet_trees = of_trees(&wet);
        assert!(wet_trees.iter().all(|x| x.1 <= share(&wet, "swamp gum and yarra gum")) && share(&wet, "swamp gum and yarra gum") > 0.04 && sum(&wet_trees) < 0.2, "{wet:?}");
        assert!(share(&wet, "tussock sedges") > 0.05 && share(&wet, "common reed") > 0.05, "{wet:?}");
        // the sheoak keeps to the rises and the ridges, the swamp gum and the blackwood to the
        // low ground
        for s in [&fresh, &moist, &wet, &shore] {
            assert_eq!(share(s, "sheoaks"), 0.0, "{s:?}");
        }
        for s in [&rock, &dry] {
            assert_eq!(share(s, "swamp gum and yarra gum") + share(s, "blackwood"), 0.0, "{s:?}");
        }
        // the moist forest the thickest, the rises the thinnest
        assert!(sum(&moist) > sum(&dry) && sum(&dry) > sum(&fresh) && sum(&fresh) > sum(&rock), "{} {} {} {}", sum(&moist), sum(&dry), sum(&fresh), sum(&rock));
        // and none of them at any of Europe's places
        for name in ["London", "Rome", "Coalbrookdale"] {
            for s in on_each(name) {
                for ours in ours {
                    assert_eq!(share(&s, ours), 0.0, "{ours} at {name}");
                }
            }
        }
        // its year's warmth turns no tree of its: its eucalypts, its wattles, its blackwood and its
        // sheoaks are all evergreen
        for name in ours {
            assert!(matches!(habit(plant(name).form), Habit::Evergreen | Habit::Open), "{name}");
        }
    }

    /// The wattles are gold with their flowers as the months warm out of the winter (Lexi, 7
    /// December 2026: "go for 2 and 7 from list one"): from late July to the middle of October at
    /// the station, the silver wattle's season, and later on its hills, a degree colder; not in
    /// the summer, nor as the year cools through the same warmth in the autumn. The murnong's
    /// yellow daisies carpet its grassy ground after them, from late September into November, as
    /// the bluebells do the Severn's woods in April and May. (A plant drawn with its flowers says
    /// when it is in flower, and only one drawn so: the catalogue will not load otherwise.)
    #[test]
    fn at_ballarat_the_wattles_flower_in_late_winter_and_the_murnong_in_spring() {
        let cat = Catalogue::standard();
        let place = cat.place("Ballarat").unwrap();
        let wattle = cat.plants.iter().find(|p| p.name == "silver and black wattle").unwrap();
        let blooms = wattle.blooms.expect("the wattle says when it is in flower");
        assert!(wattle.form.blossoms());
        let gold = |d: f32, cold: f32| place.shows(blooms, d, cold);
        for d in [day(8, 1.0), day(8, 15.0), day(9, 1.0), day(9, 15.0), day(10, 1.0)] {
            assert!(gold(d, 0.0) >= 0.5, "in flower on day {:.0}: {}", d * 365.0, gold(d, 0.0));
        }
        for d in [day(1, 15.0), day(3, 1.0), day(5, 15.0), day(6, 15.0), day(7, 10.0), day(11, 1.0), day(12, 15.0)] {
            assert!(gold(d, 0.0) < 0.5, "not in flower on day {:.0}: {}", d * 365.0, gold(d, 0.0));
        }
        // May and June are as warm as August and September, but cooling: none in flower
        assert!(place.temperature_at(day(5, 20.0)) > place.temperature_at(day(8, 15.0)) && gold(day(5, 20.0), 0.0) == 0.0);
        // a degree colder, later: not yet in flower in early August, and still in late October
        assert!(gold(day(8, 1.0), 1.0) < 0.5 && gold(day(8, 1.0), 0.0) >= 0.5);
        assert!(gold(day(10, 20.0), 1.0) >= 0.5 && gold(day(10, 20.0), 0.0) < 0.5);
        // the murnong's carpet, Ballarat's flower of the ground, of the grassy ground, not the
        // wet; the bluebells Europe's alone
        let (murnong, suits) = cat.flowers_of(place).first().copied().expect("Ballarat's ground flowers");
        assert_eq!(murnong.name, "murnong");
        assert!(suits > 0.5);
        let cover = cat.covering(place);
        assert!(cover[Site::Fresh.index()].flowers[0] > 0.5 && cover[Site::Dry.index()].flowers[0] > 0.3 && cover[Site::Wet.index()].flowers[0] == 0.0 && cover[Site::Rock.index()].flowers[0] == 0.0, "{cover:?}");
        let bluebells = cat.flowers.iter().find(|f| f.name == "bluebells").unwrap();
        assert!(bluebells.suits_place(&Place { realm: None, ..place.clone() }) > 0.5 && bluebells.suits_place(place) == 0.0);
        assert_eq!(cat.flowers_of(cat.place("Coalbrookdale").unwrap())[0].0.name, "bluebells");
        let daisies = |d: f32| place.shows(murnong.blooms, d, 0.0);
        for d in [day(10, 1.0), day(10, 15.0), day(10, 31.0)] {
            assert!(daisies(d) >= 0.5, "in flower on day {:.0}: {}", d * 365.0, daisies(d));
        }
        for d in [day(1, 15.0), day(4, 15.0), day(8, 15.0), day(9, 10.0), day(11, 25.0)] {
            assert!(daisies(d) < 0.5, "not in flower on day {:.0}: {}", d * 365.0, daisies(d));
        }
        // a plant drawn with its flowers and saying not when, one drawn without them saying when,
        // and a season of no length, are each said
        let row = plant_row;
        assert!(Catalogue::read(&row("wattle")).unwrap_err().contains("blooms"));
        assert!(Catalogue::read(&format!("{}blooms = [6, 12]\n", row("spruce"))).unwrap_err().contains("without flowers"));
        assert!(Catalogue::read(&format!("{}blooms = [12, 12]\n", row("wattle"))).unwrap_err().contains("the lower first as the months warm"));
        assert_eq!(Catalogue::read(&format!("{}blooms = [6, 12]\n", row("wattle"))).unwrap().plants[0].blooms, Some(Blooms::Warmth([6.0, 12.0])));
        // and as the months cool, the higher first, whether it is its fruit it shows or its
        // flowers: the date palm's dates, and the wormwood's flowers of the late summer
        assert!(Catalogue::read(&row("date palm")).unwrap_err().contains("blooms"));
        assert!(Catalogue::read(&format!("{}blooms = [24, 24]\n", row("date palm"))).unwrap_err().contains("the higher as they cool"));
        assert_eq!(Catalogue::read(&format!("{}blooms = [31, 24]\n", row("date palm"))).unwrap().plants[0].blooms, Some(Blooms::Warmth([31.0, 24.0])));
        assert_eq!(Catalogue::read(&format!("{}blooms = [24, 31]\n", row("date palm"))).unwrap().plants[0].blooms, Some(Blooms::Warmth([24.0, 31.0])));
        assert_eq!(Catalogue::read(&format!("{}blooms = [18, 9]\n", row("wormwood"))).unwrap().plants[0].blooms, Some(Blooms::Warmth([18.0, 9.0])));
        // or in its place's rains, or as they come, which no other name says
        assert_eq!(Catalogue::read(&format!("{}blooms = \"in the rains\"\n", row("date palm"))).unwrap().plants[0].blooms, Some(Blooms::Rains));
        assert_eq!(Catalogue::read(&format!("{}blooms = \"as the rains come\"\n", row("wattle"))).unwrap().plants[0].blooms, Some(Blooms::RainsCome));
        let wrong = Catalogue::read(&format!("{}blooms = \"in the spring\"\n", row("wattle"))).unwrap_err();
        assert!(wrong.contains("\"in the rains\" or \"as the rains come\""), "{wrong}");
        assert!(Catalogue::read(&format!("{}blooms = \"in the rains\"\n", row("spruce"))).unwrap_err().contains("without flowers"));
    }

    /// A year of its own for a row (Lexi, 12 December 2026: "then 2, 3, 4, 5, 8, 10 from
    /// Considering"): a plant whose form sheds its leaves may say how many of its stands keep
    /// them the year round (`evergreen`), as the Christmas, sword and hard ferns do where the wood
    /// ferns drawn as they are lie dead through the winter; one whose form keeps its own may not,
    /// nor say a share of none or more than all. A stand keeps them by one of its slot's numbers
    /// (`Plant::keeps`), as many as the share; the ground under it is its form's still.
    #[test]
    fn a_row_keeps_its_leaves_the_year_round_as_far_as_it_says() {
        // (the catalogue's evergreen ferns, round 106: seven in ten of the Christmas fern's row,
        // eight in ten of the sword fern's, all of the hard and shield ferns', none of the Old
        // World's; and three in twenty of the Sahel's bushwillows, its guiera and piliostigma,
        // round 151; and no other row)
        let cat = Catalogue::standard();
        let share = |name: &str| cat.plants.iter().find(|p| p.name == name).unwrap_or_else(|| panic!("no {name}")).evergreen;
        assert_eq!([share("christmas, cinnamon and ostrich ferns"), share("sword and lady ferns"), share("hard and shield ferns"), share("male and lady ferns"), share("bushwillows")], [0.7, 0.8, 1.0, 0.0, 0.15]);
        assert!(cat.plants.iter().filter(|p| p.evergreen > 0.0 && p.name != "bushwillows").all(|p| p.form == Form::WoodFern && p.grows_in == Grows::InWoods));
        let row = |form: &str, more: &str| format!("{}{more}", plant_row(form));
        let fern = |share: f32| Catalogue::read(&row("wood fern", &format!("evergreen = {share}\n"))).map(|c| c.plants[0].clone());
        let ferns = fern(0.85).unwrap();
        assert_eq!(ferns.evergreen, 0.85);
        assert!(ferns.keeps(0.0) && ferns.keeps(0.84) && !ferns.keeps(0.86) && !ferns.keeps(0.999));
        let kept = (0..1000).filter(|&i| ferns.keeps(crate::world::hash2(i, 14, 470))).count();
        assert!((800..=900).contains(&kept), "{kept} of 1000 kept");
        assert!(fern(1.0).unwrap().keeps(0.999));
        assert_eq!(habit(ferns.form), Habit::Deciduous);
        // (none keeps them where the row says nothing)
        let shedding = Catalogue::read(&row("wood fern", "")).unwrap().plants[0].clone();
        assert!(shedding.evergreen == 0.0 && !shedding.keeps(0.0));
        assert!(Catalogue::standard().plants.iter().all(|p| p.evergreen == 0.0 || p.form.sheds()));
        // a share of none, of more than all, or for a form that keeps its own, is said
        for share in [0.0, -0.5, 1.5] {
            assert!(fern(share).unwrap_err().contains("a share"), "{share}");
        }
        for form in ["holly", "spruce", "tree fern"] {
            let wrong = Catalogue::read(&row(form, "evergreen = 0.5\n")).unwrap_err();
            assert!(wrong.contains("keeps its own the year round"), "{form}: {wrong}");
        }
    }

    /// A plant's own year by how deep its roots reach (Pink 3, Lexi, 9 December 2026: "Tadoba's
    /// teak is bare later than the ipê"; Lexi, 14 December 2026: "Do Next 8"): a row whose form
    /// sheds its leaves may say how much water the ground holds where its roots reach (`roots`),
    /// and its trees turn, are bare and come out again by that store (`Place::leaves_by`). Tadoba's
    /// teak, 400 mm, is green in the middle of October, in leaf at the end of November, bare from
    /// the start of March to the middle of June and out by the end of July, where the kulu on the
    /// ridges' thin soil, the place's own year, is bare from November; and Ouro Preto's ipê, its
    /// place's own year, is bare in August. A row that says nothing has the place's own store; one
    /// whose form keeps its leaves may not say it, nor a store of none.
    #[test]
    fn a_tree_whose_roots_reach_deep_holds_its_leaves_into_the_dry_season() {
        let cat = Catalogue::standard();
        let plant = |name: &str| cat.plants.iter().find(|p| p.name == name).unwrap_or_else(|| panic!("no plant {name}"));
        let phase = |place: &str, roots: f32, d: f32| cat.place(place).unwrap().leaves_by(roots).most().expect("its dry season bares its trees").island_phase(d);
        // (green to the summer's end, where they hold its green while the rains last)
        let green = |q: f32| (Leafing::ISLAND[0]..=Leafing::ISLAND[1]).contains(&q.rem_euclid(1.0));
        let leafy = |q: f32| isostate_gen::trees::in_leaf(q, 0);
        let (teak, kulu, ipe) = (plant("teak").roots, plant("kulu and salai").roots, plant("ipê").roots);
        assert_eq!((teak, kulu, ipe), (400.0, Leafing::STORE, Leafing::STORE));
        let at = |roots: f32, m: usize, d: f32| phase("Tadoba", roots, day(m, d));
        assert!(green(at(teak, 10, 15.0)) && leafy(at(teak, 11, 30.0)) && leafy(at(teak, 7, 31.0)) && green(at(teak, 8, 15.0)));
        for (m, d) in [(3, 1.0), (4, 15.0), (5, 15.0), (6, 15.0)] {
            assert!(!leafy(at(teak, m, d)), "the teak in leaf on {d} {m}");
        }
        assert!(!leafy(at(kulu, 11, 30.0)) && !leafy(at(kulu, 1, 15.0)) && green(at(kulu, 8, 15.0)));
        assert!(!leafy(phase("Ouro Preto", ipe, day(8, 20.0))) && green(phase("Ouro Preto", ipe, day(11, 15.0))));
        // (every shedding tree of Tadoba's but the kulu holds its leaves longer than the place's
        // year)
        for name in ["semal", "ain, dhaura and bija", "mahua", "palash", "bamboo"] {
            assert!(plant(name).roots > Leafing::STORE && leafy(at(plant(name).roots, 12, 15.0)), "{name}");
        }
        let row = |form: &str, more: &str| Catalogue::read(&format!("{}{more}", plant_row(form))).map(|c| c.plants[0].roots);
        assert_eq!((row("ain", "roots = 250\n"), row("ain", "")), (Ok(250.0), Ok(Leafing::STORE)));
        for form in ["holly", "spruce"] {
            let wrong = row(form, "roots = 300\n").unwrap_err();
            assert!(wrong.contains("keeps its leaves the year round"), "{form}: {wrong}");
        }
        for roots in ["0", "-50"] {
            assert!(row("ain", &format!("roots = {roots}\n")).unwrap_err().contains("more than 0"), "{roots}");
        }
        // and so many days ahead of its store's filling as its row says, none where it says none;
        // never one that keeps its leaves, and never none nor more than a third of the year
        // (`Leafing::AHEAD`)
        let own = |form: &str, more: &str| Catalogue::read(&format!("{}{more}", plant_row(form))).map(|c| c.plants[0].own());
        assert_eq!((own("ain", "roots = 250\nahead = 40\n"), own("ain", "")), (Ok(OwnYear { roots: 250.0, ahead: 40.0 }), Ok(OwnYear::PLACE)));
        assert!(own("holly", "ahead = 30\n").unwrap_err().contains("keeps its leaves the year round"));
        for ahead in ["0", "-10", "121"] {
            assert!(own("ain", &format!("ahead = {ahead}\n")).unwrap_err().contains("at most 120"), "{ahead}");
        }
    }

    /// A tree whose roots reach deeper than its place's store is no drier for it, its store only as
    /// deep as the rains wet the ground (`Place::store_year_of`): at every real place and station
    /// whose trees come into leaf, so do those whose roots reach 300, 400 or 450 mm or a metre, and
    /// where the rains never fill the place's own store, they go by the place's year. At a Tadoba
    /// of three-fifths of its rain, which wets the ground to some 110 mm, the teak (400 mm) comes
    /// into leaf with the place's own trees, where its store read as full only at 400 mm (never
    /// more than 0.28 of it, under the mark of coming out, `Leafing::WET`) left it bare the year
    /// round; and at seven-tenths, which wets it to some 180 mm, it comes out a little after them
    /// and holds its leaves weeks longer.
    #[test]
    fn a_tree_whose_roots_reach_deeper_than_the_rains_wet_the_ground_is_no_drier() {
        let cat = Catalogue::standard();
        for place in cat.places.iter().chain(&cat.stations) {
            let own = place.leaves_by(Leafing::STORE);
            for roots in [300.0, 400.0, 450.0, 1000.0] {
                let deep = place.leaves_by(roots);
                assert!(own == Leaves::Bare || deep != Leaves::Bare, "{} at {roots} mm: {own:?}", place.name);
                // (never so much as half full in the middle of a month: never full at a month's end)
                if place.store_year().iter().all(|&s| s < 0.5) {
                    assert_eq!(deep, own, "{} at {roots} mm", place.name);
                }
            }
        }
        let tadoba = cat.place("Tadoba").unwrap();
        let with = |rain: f32| Place { rain: tadoba.rain.map(|r| r * rain), ..tadoba.clone() };
        for (rain, longer) in [(0.6, 0.0), (0.7, 0.04)] {
            let own = with(rain).leaves_by(Leafing::STORE).most().unwrap();
            let teak = with(rain).leaves_by(400.0).most().unwrap_or_else(|| panic!("{rain}: the teak never in leaf"));
            assert!(teak.out >= own.out && teak.out < own.out + 0.05 && teak.bare >= own.bare + longer, "{rain}: the teak's {teak:?}, the place's {own:?}");
        }
    }

    /// The year between Darwin and Tadoba, where it has two dry seasons about as dry (Pink 3, the
    /// seventy-first round's seam): half its trees go by a year from the one and half by a year
    /// from the other, coming out with different rains, and a tree goes by the one or the other by
    /// a number of its own (`Leaves::tree`); where Tadoba, with one dry season, has one year.
    #[test]
    fn where_the_year_has_two_dry_seasons_its_trees_go_half_by_each() {
        let cat = Catalogue::standard();
        let (darwin, tadoba) = (cat.stations.iter().find(|s| s.name == "Darwin").unwrap(), cat.place("Tadoba").unwrap());
        let between = between(darwin, tadoba, 0.42);
        let Leaves::Year(years) = between.leaves() else { panic!("{:?}", between.leaves()) };
        let [(Some(one), a), (Some(two), b)] = years[..] else { panic!("{years:?}") };
        assert!((0.4..0.6).contains(&a) && (0.4..0.6).contains(&b), "{years:?}");
        let apart = (one.out - two.out).rem_euclid(1.0);
        assert!((0.2..0.8).contains(&apart), "out {} and {}", one.out, two.out);
        assert_eq!((between.leaves().tree(0.1).most(), between.leaves().tree(0.9).most()), (Some(one), Some(two)));
        assert!(matches!(tadoba.leaves(), Leaves::Year(ref y) if y.len() == 1 && y[0].1 == 1.0), "{:?}", tadoba.leaves());
    }

    /// Ballarat's animals (Lexi, 7 December 2026: "go for 2 and 7 from list one"): the eastern
    /// grey kangaroo, the swamp wallaby, the koala, the wombat and the echidna, Australia's own;
    /// and the fox and the rabbit, Europe's, let go in Victoria for the hunt in the 1850s and
    /// 1860s and everywhere since. The rabbit at Coalbrookdale too, Iberia's but England's since
    /// the Normans, and not on the High Coast, whose summer is too short for it; none of
    /// Ballarat's own at any other place, nor the white-tailed deer or the raccoon at Ballarat,
    /// whose climate would suit them.
    #[test]
    fn at_ballarat_the_kangaroo_the_wallaby_the_koala_the_wombat_and_the_echidna() {
        let cat = Catalogue::standard();
        let at = |place: &Place| animals_of(cat, place);
        let place = cat.place("Ballarat").unwrap();
        // its own five, the fox and the rabbit, and the brolga and the emu (round 129)
        assert_eq!(at(place), ["fox", "eastern grey kangaroo", "swamp wallaby", "koala", "common wombat", "echidna", "rabbit", "brolga", "emu"]);
        let animal = |name: &str| cat.animals.iter().find(|a| a.name == name).unwrap_or_else(|| panic!("no animal {name}"));
        for name in ["white-tailed deer", "raccoon"] {
            assert!(animal(name).suits(&place.climate()) > 0.5 && animal(name).suits_place(place) == 0.0, "{name}");
        }
        let natives = ["eastern grey kangaroo", "swamp wallaby", "koala", "common wombat", "echidna"];
        for other in cat.places.iter().filter(|p| p.name != "Ballarat") {
            for name in natives {
                assert_eq!(animal(name).suits_place(other), 0.0, "{name} at {}", other.name);
            }
        }
        let rabbit = animal("rabbit");
        assert!(rabbit.suits_place(cat.place("Coalbrookdale").unwrap()) > 0.5 && rabbit.suits_place(cat.place("London").unwrap()) > 0.5);
        assert_eq!(rabbit.suits_place(cat.place("Örnsköldsvik").unwrap()), 0.0, "the High Coast's summer too short for it");
        assert_eq!(rabbit.suits_place(cat.place("Pittsburgh").unwrap()), 0.0, "Pittsburgh's rabbit is the cottontail");
        // the koala lives in the eucalypts, and keeps off the stony rises and the dry ridges'
        // sheoak; the wombat the fewest, about one to every three square kilometres of its
        // forest, but kept; on Ballarat's land, the showcase's, every one kept, and the emu, but
        // the brolga, of the wet ground, too few on so little of it (the island, with more, keeps
        // a few)
        let koala = animal("koala");
        assert!(koala.home(Site::Moist, false) > koala.home(Site::Dry, false) && koala.home(Site::Rock, false) == 0.0);
        let land = [6.0, 30.0, 26.0, 20.0, 4.0, 4.0];
        let kept: Vec<&str> = cat.animals.iter().zip(cat.common_animals(place, &land)).filter(|&(_, k)| k).map(|(a, _)| a.name.as_str()).collect();
        assert_eq!(kept, ["fox", "eastern grey kangaroo", "swamp wallaby", "koala", "common wombat", "echidna", "rabbit", "emu"]);
        assert!(animal("common wombat").density < 0.5);
        // the kangaroos in mobs, the joeys with them; the wallaby, the koala and the echidna alone
        let roo = animal("eastern grey kangaroo");
        assert!(roo.group[1] >= 10 && roo.young.is_some_and(|y| y > 0.5) && roo.males > 0.0);
        for name in ["swamp wallaby", "koala", "echidna"] {
            assert_eq!(animal(name).group, [1, 1], "{name}");
        }
    }

    /// Cairo (Lexi, 7 December 2026: "and Cairo from the second one"): a hot desert by its months,
    /// but for the floodplain its river waters the year round, as a desert's do (`DESERT`). On the watered
    /// ground (`watered`) the date palm the most of the fields' and the canals' trees, with the
    /// sunt and the tamarisk, and the safsaf willow by the water and in the marsh; off it the
    /// desert, the saltbush alone and thin, for its rain would keep no tree. The cactus is the
    /// Americas' alone. The watered ground is green the year round, the desert bare pale earth and
    /// rock; its trees are never bare (no `Place::leafing`); its dates are out from the middle of
    /// August to the middle of October as the months cool, later on colder land. Its animals are
    /// the fox, the golden wolf, the Egyptian mongoose and the Cape hare, and the herds'
    /// dromedaries out over the desert: not the rabbit or the rhesus macaque, which want more rain, and not the otter or the tiger, whose months these
    /// are but who would be too few on its land (`SCARCE`); and none of its own, plant or animal,
    /// at another real place.
    #[test]
    fn at_cairo_the_date_palm_holds_the_watered_ground_and_the_saltbush_the_desert() {
        let cat = Catalogue::standard();
        let place = cat.place("Cairo").expect("Cairo is in the catalogue");
        // BWh: hot, no month cold, and never a month's rain to speak of
        assert_eq!(biome_of(&place.temperature, &place.rain, place.latitude >= 0.0), Biome::HotDesert);
        let c = place.climate();
        assert!(c.coldest > 14.0 && c.warmest > 29.0 && c.dry_months == 12.0 && c.wetness < 0.05, "{c:?}");
        assert_eq!((place.realm, place.rock.as_str(), place.station(), place.has_winter()), (Some(Realm::Palearctic), "limestone", 57.0, false));
        assert!(c.desert == 1.0 && !place.tides && !c.tides);
        for s in Site::ALL {
            assert_eq!(watered(&c, s) == 1.0, matches!(s, Site::Moist | Site::Wet | Site::Shore), "{s:?}");
            assert_eq!(watered(&cat.place("Coalbrookdale").unwrap().climate(), s), 0.0, "no other place's river waters its ground");
        }
        let trees = ["date palm", "sunt", "tamarisk", "safsaf willow"];
        let plant = |name: &str| cat.plants.iter().find(|p| p.name == name).unwrap_or_else(|| panic!("no plant {name}"));
        let [rock, dry, fresh, moist, wet, shore] = on_each("Cairo");
        // the desert the saltbush's alone, and thin
        only(&[&rock, &dry, &fresh], &[&["saltbush and creosote"]]);
        assert!(share(&fresh, "saltbush and creosote") > 0.05 && sum(&fresh) < 0.25 && sum(&rock) < sum(&fresh), "{rock:?} {fresh:?}");
        // the watered ground the valley's trees' alone, and the Nile's reed: the date palm the
        // most of the moist ground, the sunt and the tamarisk with it; the tamarisk and the willow
        // by the water and in the marsh; the saltbush none, kept off by the water (its most of
        // wetness under 1)
        only(&[&moist, &wet, &shore], &[&trees, &["common reed", "flatsedges"]]);
        assert!(plant("saltbush and creosote").wetness.is_some_and(|[_, most]| most < 1.0));
        assert!(moist.iter().all(|x| x.1 <= share(&moist, "date palm")) && share(&moist, "date palm") > 0.05, "{moist:?}");
        assert!(share(&moist, "sunt") > 0.02 && share(&moist, "tamarisk") > 0.0, "{moist:?}");
        assert!(share(&shore, "date palm") > 0.0 && share(&shore, "safsaf willow") > 0.0 && share(&shore, "tamarisk") > 0.0, "{shore:?}");
        assert!(share(&wet, "safsaf willow") > 0.0 && share(&wet, "tamarisk") > 0.0, "{wet:?}");
        // none so rare on its ground as to be left out of it, but the date palm on the wet
        // ground, which the reed and since round 163 the flatsedges take first
        for (s, on) in Site::ALL.into_iter().zip([&rock, &dry, &fresh, &moist, &wet, &shore]) {
            let kept = cat.common_plants(&c, s);
            for (i, (name, x)) in on.iter().enumerate() {
                let rare = name == "date palm" && s == Site::Wet;
                assert_eq!(kept[i], *x > 0.0 && !rare, "{name} on {s:?}: {on:?}");
            }
        }
        // its trees are all the Old World's and stand in no other real place's ground, nor the
        // cactus in Cairo's
        for name in trees {
            assert!(plant(name).suits(&c) > 0.5 && !plant(name).realms.contains(&Realm::Nearctic), "{name}");
            assert_eq!(plant(name).cover[Site::Fresh.index()], 0.0, "{name}: on the watered ground alone");
        }
        for name in ["Örnsköldsvik", "Coalbrookdale", "Ouro Preto", "Pittsburgh", "Sundarbans", "Ballarat"] {
            for s in on_each(name) {
                for tree in trees {
                    assert_eq!(share(&s, tree), 0.0, "{tree} at {name}");
                }
            }
        }
        assert!(plant("cactus").suits(&Climate { realm: None, ..c }) > 0.5 && plant("cactus").suits(&c) == 0.0, "the cactus the Americas'");
        // the watered ground green the year round, a meadow's, the marsh fen; the desert bare
        let cover = cat.covering(place);
        let green = |s: Site, k: Cover| cover[s.index()].green[k.index()];
        for s in [Site::Moist, Site::Wet, Site::Shore] {
            assert_eq!(cover[s.index()].green, cover[s.index()].rest, "{s:?}: never resting");
        }
        assert!(green(Site::Moist, Cover::Meadow) > 0.5 && green(Site::Shore, Cover::Meadow) > 0.5 && green(Site::Wet, Cover::Fen) > 0.5, "{cover:?}");
        assert!(green(Site::Fresh, Cover::EarthPale) > 0.9 && green(Site::Dry, Cover::EarthPale) > 0.9 && green(Site::Rock, Cover::Rock) > 0.9, "{cover:?}");
        // its trees never bare: the palm, the sunt and the tamarisk anywhere, and the willow, which
        // sheds where a winter cools it, not at Cairo, whose months never do and whose river
        // waters it through the dry year
        assert!(place.leafing().is_none() && place.ever_in_leaf());
        for name in &trees[..3] {
            assert_eq!(habit(plant(name).form), Habit::Open, "{name}");
        }
        assert_eq!(habit(plant("safsaf willow").form), Habit::Deciduous);
        // the dates out as the months cool from the middle of August, not as they warm through
        // June's same warmth, and gone by the middle of October; a degree colder, later
        let palm = plant("date palm");
        assert!(palm.form.fruits() && palm.form.blossoms());
        let blooms = palm.blooms.expect("the date palm says when it is in fruit");
        let ripe = |d: f32, cold: f32| place.shows(blooms, d, cold);
        for d in [day(8, 20.0), day(9, 1.0), day(9, 15.0), day(10, 1.0), day(10, 10.0)] {
            assert!(ripe(d, 0.0) >= 0.5, "in fruit on day {:.0}: {}", d * 365.0, ripe(d, 0.0));
        }
        for d in [day(1, 15.0), day(4, 15.0), day(6, 15.0), day(7, 15.0), day(8, 10.0), day(10, 20.0), day(11, 1.0), day(12, 15.0)] {
            assert!(ripe(d, 0.0) < 0.5, "not in fruit on day {:.0}: {}", d * 365.0, ripe(d, 0.0));
        }
        assert!(place.temperature_at(day(6, 20.0)) > place.temperature_at(day(9, 10.0)) && ripe(day(6, 20.0), 0.0) == 0.0);
        assert!(ripe(day(8, 22.0), 1.0) < 0.5 && ripe(day(8, 22.0), 0.0) >= 0.5);
        assert!(ripe(day(10, 17.0), 1.0) >= 0.5 && ripe(day(10, 17.0), 0.0) < 0.5);
        // the animals: its own three, the fox, the dromedary and the houbara (round 129)
        let at = |place: &Place| animals_of(cat, place);
        assert_eq!(at(place), ["fox", "golden wolf", "egyptian mongoose", "cape hare", "dromedary", "houbara"]);
        let animal = |name: &str| cat.animals.iter().find(|a| a.name == name).unwrap_or_else(|| panic!("no animal {name}"));
        // the otter and the tiger would take its months, but neither is of the Sahara and Arabia
        for name in ["otter", "tiger"] {
            assert!(animal(name).suits(&Climate { realm: None, ..c }) > 0.5 && animal(name).suits_place(place) == 0.0, "{name}: not of its region");
        }
        for name in ["rabbit", "rhesus macaque"] {
            assert!(animal(name).suits(&Climate { wetness: 1.0, ..c }) > 0.5 && animal(name).suits_place(place) == 0.0, "{name}: too dry for it");
        }
        // on the showcase's land, as much of each kind of ground as it has, the five kept
        let land = [7.0, 12.0, 38.0, 42.0, 0.15, 1.0];
        let kept: Vec<&str> = cat.animals.iter().zip(cat.common_animals(place, &land)).filter(|&(_, k)| k).map(|(a, _)| a.name.as_str()).collect();
        assert_eq!(kept, ["fox", "golden wolf", "egyptian mongoose", "cape hare", "dromedary"]);
        // the mongoose by the water, the hare on the desert and the fields' edge, the wolf
        // everywhere but the marsh; none of them at another real place
        let mongoose = animal("egyptian mongoose");
        assert!(Site::ALL.iter().all(|&s| (mongoose.home(s, false) > 0.5) == (watered(&c, s) > 0.5)), "the mongoose on the watered ground");
        let hare = animal("cape hare");
        assert!(hare.home(Site::Fresh, false) > hare.home(Site::Moist, false) && hare.home(Site::Wet, false) < 0.2);
        assert!(animal("golden wolf").group[1] > 1 && mongoose.young.is_some() && hare.group == [1, 1]);
        for name in ["Örnsköldsvik", "Coalbrookdale", "Ouro Preto", "Pittsburgh", "Sundarbans", "Ballarat"] {
            let other = cat.place(name).unwrap();
            for ours in ["golden wolf", "egyptian mongoose", "cape hare"] {
                assert_eq!(animal(ours).suits_place(other), 0.0, "{ours} at {name}");
            }
        }
        // whether its rivers water its floodplains is its months' to say, a desert's (`DESERT`),
        // and no place's row says it; nor the tides unless it says so
        let row = "[[place]]\nname = \"x\"\nbiome = \"hot desert\"\nlatitude = 30\ntemperature = [0,0,0,0,0,0,0,0,0,0,0,0]\nrain = [0,0,0,0,0,0,0,0,0,0,0,0]\n";
        assert!(Catalogue::read(&format!("{row}floods = true\n")).is_err());
        assert!(!Catalogue::read(row).unwrap().places[0].tides);
        let hot = |rain: f32| Climate::of(30.0, &[25.0; 12], &[rain; 12]);
        assert!(hot(2.0).desert == 1.0 && hot(60.0).desert == 0.0, "{:?} {:?}", hot(2.0), hot(60.0));
        // and by degrees between: wholly at a fifth, none a plant's edge wetter (`EDGES`)
        let desert = |wetness: f32| ease(DESERT - wetness, EDGES[3]);
        assert!(desert(0.2) == 1.0 && (desert(0.26) - 0.5).abs() < 1e-4 && desert(0.32) < 1e-4);
    }

    /// Manaus (Lexi, 8 December 2026: "Add Amazon, Serengeti, Andalusia, and Mongolia"): the
    /// rainforest where the Rio Negro meets the Solimões, hot the year round and wet but for a
    /// drier August, its river some ten metres higher over its floodplain in June than at its low
    /// water in November (`Place::rises`). On the terra firme the matamatá and the canopy trees
    /// drawn with it the most, the angelim over them, the patauá on the plateaus and in the
    /// valleys, the açaí in the valleys; on the floodplain the arapari the most, with the buriti,
    /// the açaí, the samaúma and the capitari; on the banks the embaúba the most, with the arapari
    /// and the jauari; the banks and the floodplain the most open, their beaches and meadows. None
    /// of another part of the world's trees (the Old World's rainforest giant and palm, whose
    /// climate it is), nor of Ouro Preto's highland but the embaúba. The samaúma and the capitari
    /// bare as the dry season empties the ground's store of water, from late July to late November;
    /// the rest evergreen. Its animals: the capybara, fewer than its density says where the forest
    /// closes over the banks' grass; the pied tamarin, the red howler, the squirrel monkey and the
    /// sloth, in the trees; the agouti, the collared peccary and the spectacled caiman; none of
    /// them at another real place but the capybara and the peccary at Ouro Preto. At the high
    /// water, from late February to late August, the agouti and the peccary keep off the
    /// floodplain (their `winter` rows).
    #[test]
    fn at_manaus_the_matamata_holds_the_terra_firme_the_arapari_the_floodplain_and_the_embauba_the_banks() {
        let cat = Catalogue::standard();
        let place = cat.place("Manaus").expect("Manaus is in the catalogue");
        // Af: hot the year round, one month's rain short of 60 mm (August's 56)
        assert_eq!(biome_of(&place.temperature, &place.rain, place.latitude >= 0.0), Biome::Rainforest);
        let c = place.climate();
        assert!(c.coldest > 27.0 && c.warmest < 30.0 && c.rain > 2000.0 && (0.5..1.0).contains(&c.dry_months) && c.wetness > 1.2, "{c:?}");
        assert_eq!((place.realm, place.rock.as_str(), place.station(), place.has_winter()), (Some(Realm::Neotropic), "sandstone", 50.0, false));
        assert!(!place.tides && c.desert == 0.0 && !c.tides && place.has_lean());
        // its river at its lowest in November and highest in June, ten metres between; high (over
        // half its rise) from late February to late August
        assert_eq!(place.high_water(), 10.2);
        assert_eq!(place.seasons(), Some(["at low water", "at high water"]));
        for (m, d, high) in [(1, 15.0, false), (2, 15.0, false), (3, 15.0, true), (6, 15.0, true), (8, 15.0, true), (9, 10.0, false), (11, 15.0, false)] {
            assert_eq!(place.high_water_at(day(m, d)), high, "on {d} {m}: {}", place.water_at(day(m, d)));
        }
        let plant = |name: &str| cat.plants.iter().find(|p| p.name == name).unwrap_or_else(|| panic!("no plant {name}"));
        let ours = ["samaúma", "angelim and piquiá", "buriti", "patauá and bacaba", "açaí", "matamatá and abiurana", "capitari", "arapari and macacarecuia", "jauari"];
        let [rock, dry, fresh, moist, wet, shore] = on_each("Manaus");
        // (and the guadua of its banks since round 151)
        only(&[&rock, &dry, &fresh, &moist, &wet, &shore], &[&ours, &["embaúba", "guadua", "flatsedges"]]);
        for name in ["rainforest giant", "palm"] {
            assert!(plant(name).suits(&Climate { realm: None, ..c }) > 0.5 && plant(name).suits(&c) == 0.0, "{name}: the Old World's");
        }
        // the terra firme the matamatá's, the angelim over it and the patauá among it
        let firme = "matamatá and abiurana";
        assert!(fresh.iter().all(|x| x.1 <= share(&fresh, firme)) && share(&fresh, firme) > 0.7 && share(&fresh, "angelim and piquiá") > 0.03, "{fresh:?}");
        assert!(dry.iter().all(|x| x.1 <= share(&dry, firme)) && share(&dry, "patauá and bacaba") > 0.03, "{dry:?}");
        assert!(moist.iter().all(|x| x.1 <= share(&moist, firme)) && share(&moist, "patauá and bacaba") > 0.05 && share(&moist, "açaí") > 0.05, "{moist:?}");
        assert!(sum(&rock) < 0.5 && sum(&rock) < sum(&dry) - 0.3, "the bluffs' faces more open than the plateau: {rock:?} {dry:?}");
        // the floodplain the arapari's, the palms and the broadleaves among it; the banks the
        // embaúba's, the arapari and the jauari after it
        assert!(wet.iter().all(|x| x.1 <= share(&wet, "arapari and macacarecuia")) && ["buriti", "açaí", "samaúma", "capitari"].iter().all(|n| share(&wet, n) > 0.03), "{wet:?}");
        assert!(shore.iter().all(|x| x.1 <= share(&shore, "embaúba")) && share(&shore, "arapari and macacarecuia") > 0.05 && share(&shore, "jauari") > 0.05, "{shore:?}");
        for name in ["samaúma", "capitari", "arapari and macacarecuia", "jauari", "buriti"] {
            for s in [Site::Rock, Site::Dry, Site::Fresh] {
                assert_eq!(plant(name).cover[s.index()], 0.0, "{name} on the terra firme's {s:?} ground");
            }
        }
        // the banks and the floodplain the most open, the terra firme's forest closed
        let open = |s: Site| cat.open_on(&c, s);
        assert!(open(Site::Shore) > 0.3 && open(Site::Wet) > open(Site::Moist) + 0.05 && open(Site::Fresh) < 0.05, "{:?}", Site::ALL.map(open));
        // the samaúma and the capitari bare through the dry season, from late July to late
        // November, by the ground's store of water; the rest evergreen (the arapari, which sheds
        // at the top of the flood and leafs under the water, drawn so)
        let l = place.leafing().expect("its dry season bares the samaúma");
        assert_eq!(Some(l), place.dry_year());
        assert!(l.bare.fract() > day(7, 15.0) && l.bare.fract() < day(8, 10.0) && l.out > day(11, 10.0) && l.out < day(12, 10.0), "{l:?}");
        let leafy = |d: f32| isostate_gen::trees::in_leaf(l.island_phase(d), 0);
        assert!(!leafy(day(9, 1.0)) && !leafy(day(10, 15.0)) && leafy(day(1, 15.0)) && leafy(day(5, 15.0)), "{l:?}");
        // the terra firme's floor the evergreen forest's at rest as it grows, though the heat
        // empties the ground's store from August to November: no month is short of rain (August's
        // 56 mm the least), and its forest keeps its leaves; where Ouro Preto's sheds its litter
        // through a winter all but without rain
        let floor = |p: &Place, cover: Cover| cat.covering(p)[Site::Fresh.index()].rest[cover.index()];
        assert!(place.water_year()[8] < 0.1 && floor(place, Cover::Forest) > 0.6 && floor(place, Cover::Woodland) < 0.02, "{:?}", cat.covering(place)[Site::Fresh.index()]);
        let ouro = cat.place("Ouro Preto").unwrap();
        assert!(floor(ouro, Cover::Woodland) > 0.3, "{:?}", cat.covering(ouro)[Site::Fresh.index()]);
        for name in ours.iter().chain(&["embaúba"]) {
            let deciduous = ["samaúma", "capitari"].contains(name);
            assert_eq!(habit(plant(name).form) == Habit::Deciduous, deciduous, "{name}");
            assert!(deciduous || habit(plant(name).form) == Habit::Evergreen, "{name}");
        }
        // none of its own trees at another real place, the embaúba Ouro Preto's too
        for other in cat.places.iter().filter(|p| p.name != "Manaus") {
            for name in ours {
                assert_eq!(plant(name).suits(&other.climate()), 0.0, "{name} at {}", other.name);
            }
        }
        assert!(plant("embaúba").suits(&cat.place("Ouro Preto").unwrap().climate()) > 0.5);
        // the animals: its eight, and the puma, whose months it has, too few on its land to be
        // kept; none of the Old World's whose climate it is
        let at = |place: &Place| animals_of(cat, place);
        let eight = ["capybara", "pied tamarin", "red howler", "squirrel monkey", "sloth", "agouti", "collared peccary", "spectacled caiman"];
        assert_eq!(at(place), [&eight[..], &["puma"]].concat());
        let animal = |name: &str| cat.animals.iter().find(|a| a.name == name).unwrap_or_else(|| panic!("no animal {name}"));
        for name in ["rhesus macaque", "fishing cat", "water monitor"] {
            assert!(animal(name).suits(&Climate { realm: None, ..c }) > 0.5 && animal(name).suits_place(place) == 0.0, "{name}");
        }
        // on the showcase's land, as much of each kind of ground as it has, every one kept
        let land = [69.0, 337.0, 435.0, 31.0, 272.0, 38.0];
        let kept: Vec<&str> = cat.animals.iter().zip(cat.common_animals(place, &land)).filter(|&(_, k)| k).map(|(a, _)| a.name.as_str()).collect();
        assert_eq!(kept, eight);
        // the monkeys and the sloth in the trees, the rest on the ground; the squirrel monkey on
        // the floodplain and its banks and not the plateaus, the tamarin the terra firme's
        for name in eight {
            assert_eq!(animal(name).form.perches(), ["pied tamarin", "red howler", "squirrel monkey", "sloth"].contains(&name), "{name}");
        }
        let (sm, tamarin) = (animal("squirrel monkey"), animal("pied tamarin"));
        assert!(sm.home(Site::Wet, false) == 1.0 && sm.home(Site::Dry, false) == 0.0 && sm.home(Site::Fresh, false) < 0.2);
        assert!(tamarin.home(Site::Fresh, false) > tamarin.home(Site::Wet, false) + 0.5);
        assert!(sm.group[0] >= 20 && animal("sloth").group == [1, 1] && animal("collared peccary").group[1] >= 10);
        // the capybara's banks under the forest but for their meadows: its home on each kind of
        // ground as far as it is open
        let k = |name: &str| cat.animals.iter().position(|a| a.name == name).unwrap();
        let (low, high) = (cat.homes(place, false), cat.homes(place, true));
        let capybara = animal("capybara");
        assert!(capybara.grazes);
        for s in Site::ALL {
            assert!((low[k("capybara")][s.index()] - capybara.home(s, false) * open(s)).abs() < 1e-6, "{s:?}");
        }
        assert!(low[k("capybara")][Site::Shore.index()] < 0.5 && low[k("capybara")][Site::Wet.index()] < 0.2, "{:?}", low[k("capybara")]);
        // at the high water the agouti and the peccary back on the terra firme, off the
        // floodplain they are out on at the low; the caiman into the flooded forest
        for name in ["agouti", "collared peccary"] {
            assert!(high[k(name)][Site::Wet.index()] < low[k(name)][Site::Wet.index()] && high[k(name)][Site::Fresh.index()] == low[k(name)][Site::Fresh.index()], "{name}");
        }
        assert!(high[k("spectacled caiman")][Site::Wet.index()] > low[k("spectacled caiman")][Site::Wet.index()]);
        // none of its own at another real place, but the capybara and the peccary at Ouro Preto
        for other in cat.places.iter().filter(|p| p.name != "Manaus") {
            for name in eight {
                let elsewhere = other.name == "Ouro Preto" && ["capybara", "collared peccary"].contains(&name);
                assert_eq!(animal(name).suits_place(other) > 0.0, elsewhere, "{name} at {}", other.name);
            }
        }
    }

    /// The Serengeti (Lexi, 8 December 2026: "Add Amazon, Serengeti, Andalusia, and Mongolia"):
    /// Seronera's savanna, 1,516 m up, a degree or two over 20 °C the year round, its rains from
    /// October to May and its dry season from June into October (`Place::has_dry_season`), the
    /// plains south-east of it on a hardpan their trees thin out over (`Place::hardpan`), its grass
    /// green through the rains and straw through the dry season (`Place::water_year`). On the
    /// kopjes the candelabra tree the most, with the rock figs and the corkwood; on the dry ground
    /// the gum arabic and the hook thorn the most, with the corkwood and the umbrella thorn; on the
    /// fresh ground the umbrella thorn the most, scattered, a seventh of the ground under trees,
    /// with the splendid thorn and the desert date; in the hollows and the drainage lines the
    /// splendid and red thorn the most, with the desert date, the fever tree, the sausage tree and
    /// the sycamore fig; on the black-cotton flats the whistling thorn all but alone; on the banks
    /// the fever tree the most, with the sausage tree, the sycamore fig and the wild date palm, the
    /// thickest of its trees. None of the hot savannas' acacia nor of the palm, whose months are
    /// hotter. None of its trees sheds its leaves. The sausage tree hung with its fruit in the
    /// rains and bare of it in the dry season. Its animals: the wildebeest, the plains zebra,
    /// Thomson's gazelle, the impala, the buffalo, the Masai giraffe, the elephant, the warthog,
    /// the hippo, the lion, the spotted hyena, the ostrich, its own golden wolf and the Cape hare,
    /// every one kept on the showcase's land; in the dry season the wildebeest gone (`dry = {}`),
    /// the zebra a tenth as many, the gazelles off the short grass and the buffalo and the
    /// elephants to the rivers, and the rest the same the year round; none of its own at another
    /// real place.
    #[test]
    fn at_the_serengeti_the_umbrella_thorn_holds_the_plains_and_the_fever_tree_the_banks() {
        let cat = Catalogue::standard();
        let place = cat.place("Serengeti").expect("the Serengeti is in the catalogue");
        // Aw: warm the year round, four months short of rain
        assert_eq!(biome_of(&place.temperature, &place.rain, place.latitude >= 0.0), Biome::Savanna);
        let c = place.climate();
        assert!(c.coldest > 19.0 && c.warmest < 22.5 && (700.0..820.0).contains(&c.rain) && (4.0..4.5).contains(&c.dry_months), "{c:?}");
        assert_eq!((place.realm, place.rock.as_str(), place.station(), place.has_winter()), (Some(Realm::Afrotropic), "granite", 16.0, false));
        assert!(place.has_dry_season() && place.seasons() == Some(["in the rains", "in the dry season"]));
        assert_eq!(place.waters().hardpan, Some(Band { heights: Some([10.0, 25.0]), share: 1.0 }));
        // its grass green through the rains, which never fill the ground's store of water, and
        // straw through the dry season (`Place::water_year`)
        let water = place.water_year();
        assert!([11, 0, 1, 2, 3, 4].iter().all(|&m| water[m] > 0.6) && [6, 7, 8, 9].iter().all(|&m| water[m] < 0.1), "{water:?}");
        let plant = |name: &str| cat.plants.iter().find(|p| p.name == name).unwrap_or_else(|| panic!("no plant {name}"));
        let ours = ["sycamore fig", "rock figs", "fever tree", "sausage tree", "umbrella thorn", "splendid and red thorn", "candelabra tree", "desert date", "wild date palm", "corkwood", "gum arabic and hook thorn", "whistling thorn"];
        let [rock, dry, fresh, moist, wet, shore] = on_each("Serengeti");
        only(&[&rock, &dry, &fresh, &moist, &wet, &shore], &[&ours, &["flatsedges"]]);
        // each ground's trees, as shares of what grows on it
        let of = |s: &[(String, f32)], name: &str| share(s, name) / sum(s);
        assert!(most(&rock, "candelabra tree") && of(&rock, "rock figs") > 0.25 && of(&rock, "corkwood") > 0.15, "{rock:?}");
        assert!(most(&dry, "gum arabic and hook thorn") && of(&dry, "corkwood") > 0.2 && of(&dry, "umbrella thorn") > 0.15, "{dry:?}");
        assert!(most(&fresh, "umbrella thorn") && of(&fresh, "umbrella thorn") > 0.5 && of(&fresh, "splendid and red thorn") > 0.15 && of(&fresh, "desert date") > 0.1, "{fresh:?}");
        assert!(most(&moist, "splendid and red thorn") && ["desert date", "fever tree", "sausage tree", "sycamore fig"].iter().all(|n| of(&moist, n) > 0.05), "{moist:?}");
        assert!(of(&of_trees(&wet), "whistling thorn") > 0.9, "{wet:?}");
        assert!(most(&shore, "fever tree") && ["sausage tree", "sycamore fig", "wild date palm"].iter().all(|n| of(&shore, n) > 0.1), "{shore:?}");
        // the plains' trees scattered, a seventh of the fresh ground under them; the kopjes'
        // clefts, the hollows and the banks thicker, the banks' gallery the thickest
        assert!((0.12..0.18).contains(&sum(&fresh)), "{fresh:?}");
        assert!(sum(&shore) > sum(&moist) && sum(&moist) > sum(&rock) && sum(&rock) > sum(&dry) && sum(&dry) > sum(&fresh), "{:?}", [&rock, &dry, &fresh, &moist, &wet, &shore].map(|s| sum(s)));
        // none of the hot savannas' acacia nor the palm, whose months are hotter: both would grow
        // at Bamako's, and neither here
        let bamako = cat.place("Bamako").unwrap().climate();
        for name in ["acacia", "palm"] {
            assert!(plant(name).suits(&bamako) > 0.5 && plant(name).suits(&c) == 0.0, "{name}");
        }
        // none of its trees bare in the dry season: the fig, the sausage tree and the palm
        // evergreen, the thorns and the corkwoods' thin crowns drawn as they stand
        for name in ours {
            assert!(matches!(habit(plant(name).form), Habit::Evergreen | Habit::Open), "{name}");
        }
        // the sausage trees hung with their fruit through the rains and bare of it from June to
        // October
        let sausage = plant("sausage tree");
        assert_eq!(sausage.blooms, Some(Blooms::Rains));
        assert!(sausage.form.blossoms() && sausage.form.fruits());
        for (m, d, hung) in [(1, 15.0, true), (4, 15.0, true), (5, 25.0, true), (6, 15.0, false), (8, 15.0, false), (10, 1.0, false), (10, 20.0, true), (12, 15.0, true)] {
            assert_eq!(place.shows(Blooms::Rains, day(m, d), 0.0) >= 0.5, hung, "on {d} {m}");
        }
        // none of its trees at another real place's island; of the land of biomes' places Bamako's
        // months alone take any, the Sahel's four and a few of the sausage tree and the wild date
        // palm (its dry months 7.6), all of which grow in West Africa too
        let sahel = ["sycamore fig", "sausage tree", "desert date", "wild date palm", "corkwood", "gum arabic and hook thorn"];
        for other in cat.places.iter().filter(|p| p.name != "Serengeti") {
            let there: Vec<&str> = ours.into_iter().filter(|n| plant(n).suits(&other.climate()) > 0.0).collect();
            let want: &[&str] = if other.name == "Bamako" { &sahel } else { &[] };
            assert_eq!(there, want, "at {}", other.name);
        }
        // the animals: its fourteen, the crowned crane, the white stork, the marabou and the kori
        // bustard with them (round 129), and the Egyptian mongoose not among them
        let at = |place: &Place| animals_of(cat, place);
        let fourteen = ["cape hare", "wildebeest", "plains zebra", "thomson's gazelle", "impala", "african buffalo", "masai giraffe", "african elephant", "warthog", "hippopotamus", "lion", "spotted hyena", "ostrich", "golden wolf"];
        let birds = ["grey crowned crane", "white stork", "marabou", "kori bustard"];
        assert_eq!(at(place), [&fourteen[..], &birds].concat());
        let k = |name: &str| cat.animals.iter().position(|a| a.name == name && a.suits_place(place) > 0.0).unwrap_or_else(|| panic!("no {name} here"));
        assert!(cat.animals.iter().find(|a| a.name == "egyptian mongoose").unwrap().suits_place(place) == 0.0);
        // in the dry season the wildebeest gone, the zebra a tenth as many, the gazelles off the
        // short grass and into the hollows, the buffalo and the elephants to the rivers; the rest
        // the same the year round
        let (rains, dry) = (cat.homes(place, false), cat.homes(place, true));
        let total = |h: &[f32; 6]| h.iter().sum::<f32>();
        assert!(total(&dry[k("wildebeest")]) == 0.0 && rains[k("wildebeest")][Site::Dry.index()] == 1.0);
        assert!(total(&dry[k("plains zebra")]) < 0.1 * total(&rains[k("plains zebra")]));
        let gazelle = k("thomson's gazelle");
        assert!(dry[gazelle][Site::Dry.index()] < 0.25 * rains[gazelle][Site::Dry.index()] && dry[gazelle][Site::Moist.index()] > rains[gazelle][Site::Moist.index()]);
        for name in ["african buffalo", "african elephant"] {
            assert!(dry[k(name)][Site::Shore.index()] == 1.0 && dry[k(name)][Site::Fresh.index()] < rains[k(name)][Site::Fresh.index()], "{name}");
        }
        for name in ["cape hare", "impala", "masai giraffe", "warthog", "hippopotamus", "ostrich"] {
            assert!(cat.animals[k(name)].dry.is_none() && dry[k(name)] == rains[k(name)], "{name}");
        }
        // on the showcase's land, as much of each kind of ground as it has, every one kept
        let land = [42.0, 295.0, 1082.0, 125.0, 75.0, 35.0];
        let kept: Vec<&str> = cat.animals.iter().zip(cat.common_animals(place, &land)).filter(|&(_, k)| k).map(|(a, _)| a.name.as_str()).collect();
        assert_eq!(kept, [&fourteen[..], &birds].concat());
        // none of its own at another real place's island, but the Cape hare, Cairo's too
        for other in islands_but(cat, "Serengeti") {
            for name in fourteen {
                assert_eq!(cat.animals[k(name)].suits_place(other) > 0.0, name == "cape hare" && other.name == "Cairo", "{name} at {}", other.name);
            }
        }
    }

    /// Doñana (Lexi, 8 December 2026: "Add Amazon, Serengeti, Andalusia, and Mongolia"): the
    /// mediterranean scrub by the globe's rule, on the wind's sand, its marsh's high water its
    /// lean part of the year. Its own plants, each on its own ground, and as much of each ground
    /// under trees and under scrub as the plots and the vegetation map have it: on the dry sand of
    /// the dunes and the monte blanco the halimium the most, a tenth under trees and two-fifths
    /// under scrub; on the fixed sand of the cotos the stone pine (the Mediterranean's pine) the
    /// most, two-fifths under trees and a third under scrub; in the hollows and on the vera the
    /// heath, the lentisk and the cork oak, a fifth under trees and half under scrub; on the marsh
    /// the tamarisk alone, a few; the olive and holm oak few on the sand, as the sand would have
    /// it (`Plant::sand`), and Rome's on its stone as before; no cypress, no common juniper, no
    /// palm and no sunt. Its dry sand's open ground bare. Its flower the halimium's yellow, from
    /// January to April. Its animals: the red deer, the fallow deer, the wild boar, the Iberian
    /// lynx and the badger with the fox, the rabbit, the Egyptian mongoose and the Cape hare,
    /// every one kept on the showcase's land, the deer and the boar out on the marsh at the low
    /// water and back on the sands at the high; not the roe deer, the rhesus macaque or the
    /// golden wolf, whose months these would be but for their limits; none of its own at another
    /// real place.
    #[test]
    fn at_donana_the_stone_pine_holds_the_cotos_the_halimium_the_dunes_and_the_heath_the_hollows() {
        let cat = Catalogue::standard();
        let place = cat.place("Doñana").expect("Doñana is in the catalogue");
        // Csa: the rain in the winter, five months dry
        assert_eq!(biome_of(&place.temperature, &place.rain, place.latitude >= 0.0), Biome::MediterraneanScrub);
        let c = place.climate();
        assert!(c.coldest == 10.0 && (24.0..25.5).contains(&c.warmest) && (500.0..550.0).contains(&c.rain) && c.dry_months == 5.0, "{c:?}");
        assert_eq!((place.realm, place.rock.as_str(), c.sand, place.has_winter(), place.has_dry_season()), (Some(Realm::Palearctic), "sand", true, false, false));
        assert!(place.rises.is_some() && place.seasons() == Some(["at low water", "at high water"]));
        let plant = |name: &str| cat.plants.iter().find(|p| p.name == name).unwrap_or_else(|| panic!("no plant {name}"));
        let ours = ["mediterranean pine", "olive and holm oak", "cork oak", "phoenician juniper", "african tamarisk", "lentisk", "heath and gorse", "halimium and rosemary"];
        // and the marshes' reed, sedges and glasswort, and the Mediterranean's joint-firs on its
        // sands (the hundred-and-thirty-ninth round), and the cattails with the reed (round 151)
        let marsh = ["common reed", "cattails", "tussock sedges", "glasswort", "flatsedges"];
        let dwarf = ["Mediterranean joint-firs"];
        let [rock, dry, fresh, moist, wet, shore] = on_each("Doñana");
        only(&[&rock, &dry, &fresh, &moist, &wet, &shore], &[&ours, &marsh, &dwarf]);
        // (the woody plants', the trees' and the scrub's, the reed and the sedges apart)
        let reeds = |s: &[(String, f32)]| marsh.iter().map(|n| share(s, n)).sum::<f32>();
        let of = |s: &[(String, f32)], name: &str| share(s, name) / (sum(s) - reeds(s));
        // as much of each ground under trees and under scrub as Doñana's (research §3.8)
        let trees = |s: &[(String, f32)]| ["mediterranean pine", "olive and holm oak", "cork oak", "phoenician juniper"].iter().map(|n| share(s, n)).sum::<f32>();
        let scrub = |s: &[(String, f32)]| sum(s) - trees(s) - reeds(s);
        assert!(most(&dry, "halimium and rosemary") && (0.05..0.12).contains(&trees(&dry)) && (0.35..0.45).contains(&scrub(&dry)), "{dry:?}");
        assert!(most(&fresh, "mediterranean pine") && (0.35..0.45).contains(&trees(&fresh)) && (0.3..0.4).contains(&scrub(&fresh)), "{fresh:?}");
        assert!(most(&moist, "heath and gorse") && (0.15..0.25).contains(&trees(&moist)) && (0.4..0.55).contains(&scrub(&moist)), "{moist:?}");
        assert!(of(&moist, "cork oak") > 0.15 && of(&moist, "lentisk") > 0.25, "{moist:?}");
        // the marsh open, its reed and its sedges, and the tamarisk the only woody plant on it
        assert!(trees(&wet) == 0.0 && (scrub(&wet) - share(&wet, "african tamarisk")).abs() < 1e-6 && scrub(&wet) < 0.05 && reeds(&wet) > 0.1, "{wet:?}");
        assert!(trees(&shore) < 0.06 && scrub(&shore) < 0.2, "{shore:?}");
        // the olive and holm oak few on the sand, and at Rome, on stone, as before; the pine more
        let rome = cat.place("Rome").unwrap().climate();
        assert!(!rome.sand && share(&shares_at("Rome"), "olive and holm oak") > 0.2 && share(&fresh, "olive and holm oak") < 0.06, "{fresh:?}");
        assert_eq!((plant("olive and holm oak").sand, plant("mediterranean pine").sand, plant("lentisk").sand), (0.15, 1.2, 1.0));
        let on_stone = Climate { sand: false, ..c };
        let without = cat.shares_on(&on_stone, Site::Fresh);
        let olive = cat.plants.iter().position(|p| p.name == "olive and holm oak").unwrap();
        assert!(without[olive] > 4.0 * share(&fresh, "olive and holm oak"), "{} off the sand", without[olive]);
        // none of the cypress, the common juniper, the palm or the sunt, whose months these
        // would nearly be
        for name in ["cypress", "juniper", "palm", "sunt", "tamarisk"] {
            assert_eq!(plant(name).suits(&c), 0.0, "{name}");
        }
        // its dry sand's open ground bare, the sand's own colour, and its fresh ground's not
        let covering = cat.covering(place);
        let (d, f) = (&covering[Site::Dry.index()], &covering[Site::Fresh.index()]);
        assert!(d.green[Cover::Rock.index()] > 0.3 && f.green[Cover::Rock.index()] == 0.0, "{d:?}");
        // the halimium's yellow over the sands from January to April
        let (flower, suits) = cat.flowers_of(place).first().copied().expect("a flower");
        assert_eq!((flower.name.as_str(), suits), ("halimium", 1.0));
        for (m, d, out) in [(1, 15.0, true), (2, 15.0, true), (3, 15.0, true), (5, 15.0, false), (7, 15.0, false), (10, 15.0, false), (12, 15.0, false)] {
            assert_eq!(place.shows(flower.blooms, day(m, d), 0.0) > 0.4, out, "on {d} {m}");
        }
        assert!(!cat.flowers_of(cat.place("Rome").unwrap()).iter().any(|(f, _)| f.name == "halimium"), "none at Rome: its three dry months");
        // the animals: its nine, and the otter, whose months it has, too few on its land to be
        // kept (below); none of the roe deer, the macaque or the golden wolf, nor, now that it
        // names its region, the tiger, whose months it has, nor the Cape hare, which is the
        // Sahara's and the savanna's: its hare is the Iberian hare's row, drawn as the Cape hare.
        // And the grey wolf and the brown bear, whose months it has too (the Sierra Morena's, a
        // day's walk north), too few on its land to be kept. And the white stork, the great bustard
        // and the pheasant (round 129), kept; and the common crane of its coldest months, from
        // November to March, since round 155 (`Animal::visits`)
        let at = |place: &Place| animals_of(cat, place);
        let nine = ["fox", "rabbit", "egyptian mongoose", "red deer", "fallow deer", "wild boar", "iberian lynx", "badger", "iberian hare"];
        let birds = ["common crane", "white stork", "great bustard", "pheasant"];
        assert_eq!(at(place), ["fox", "otter", "rabbit", "egyptian mongoose", "red deer", "fallow deer", "wild boar", "iberian lynx", "badger", "iberian hare", "grey wolf", "brown bear", "common crane", "white stork", "great bustard", "pheasant"]);
        for name in ["roe deer", "rhesus macaque", "golden wolf", "tiger", "cape hare"] {
            assert!(cat.animals.iter().filter(|a| a.name == name).all(|a| a.suits_place(place) == 0.0), "{name}");
        }
        let k = |name: &str| cat.animals.iter().position(|a| a.name == name && a.suits_place(place) > 0.0).unwrap_or_else(|| panic!("no {name} here"));
        // on the showcase's land, as much of each kind of ground as it has, every one kept
        let land = [0.0, 115.0, 510.0, 140.0, 485.0, 15.0];
        let kept: Vec<&str> = cat.animals.iter().zip(cat.common_animals(place, &land)).filter(|&(_, k)| k).map(|(a, _)| a.name.as_str()).collect();
        assert_eq!(kept, [&nine[..], &birds].concat());
        // the deer and the boar out on the dried marsh at the low water and on the sands at the
        // high; the lynx on the cotos and the vera the year round
        let (low, high) = (cat.homes(place, false), cat.homes(place, true));
        for name in ["red deer", "fallow deer", "wild boar"] {
            let (l, h) = (&low[k(name)], &high[k(name)]);
            assert!(l[Site::Wet.index()] > 2.0 * h[Site::Wet.index()] && h[Site::Fresh.index()] > l[Site::Fresh.index()], "{name}: {l:?} {h:?}");
        }
        assert_eq!(low[k("iberian lynx")], high[k("iberian lynx")]);
        // none of its own at another real place's island, nor at Rome
        for other in islands_but(cat, "Doñana") {
            for name in ["red deer", "fallow deer", "wild boar", "iberian lynx", "badger"] {
                assert_eq!(cat.animals[k(name)].suits_place(other), 0.0, "{name} at {}", other.name);
            }
            for name in ["cork oak", "phoenician juniper", "african tamarisk", "lentisk", "heath and gorse", "halimium and rosemary"] {
                assert_eq!(plant(name).suits(&other.climate()), 0.0, "{name} at {}", other.name);
            }
        }
    }

    /// Hustai (Lexi, 8 December 2026: "Add Amazon, Serengeti, Andalusia, and Mongolia"): the
    /// forest-steppe's southern edge, steppe by the globe's rule (BSk), its winter long, hard and
    /// nearly dry and its rain in the summer's storms, May dry. On its rock and its dry ground the
    /// caragana and the spiraea the most, the elm a few; on its fresh ground, its shaded slopes
    /// (`Place::shaded`), the birch the most, and on no other ground but a few on the rock; on its
    /// moist ground the elm, the willows and the caragana, the poplar a few; on its shores the
    /// Siberian willows the most and the poplar after them; nothing else: none of the larch, the
    /// spruce, the pine and the aspen of Bogd Khan's mountains, which its dry May and its rain keep
    /// off, nor the broadleaf woods' alder and willow, nor the desert's saltbush, whose limits'
    /// soft edges would have let them in. The caragana yellow with its flowers from May into
    /// June and not after; the stellera over the steppe in June. Its animals: the takhi, the
    /// maral, the marmot, the Mongolian gazelle, the corsac, the tolai hare and the fox, every one
    /// kept on the showcase's land, the otter too few on it; the marmot asleep in winter; none of
    /// its own at another real place.
    #[test]
    fn at_hustai_the_birch_holds_the_shaded_slopes_the_caragana_the_steppe_and_the_willows_the_tuul() {
        let cat = Catalogue::standard();
        let place = cat.place("Hustai").expect("Hustai is in the catalogue");
        assert_eq!(biome_of(&place.temperature, &place.rain, place.latitude >= 0.0), Biome::Steppe);
        let c = place.climate();
        assert!(c.coldest < -21.0 && (19.0..19.5).contains(&c.warmest) && (220.0..235.0).contains(&c.rain) && (1.0..2.0).contains(&c.dry_months), "{c:?}");
        assert_eq!((place.realm, place.region, place.rock.as_str(), place.has_winter(), place.has_dry_season()), (Some(Realm::Palearctic), Some(Region::CentralAsia), "granite", true, false));
        assert_eq!(place.shaded, Some([1390.0, 1490.0]));
        let plant = |name: &str| cat.plants.iter().find(|p| p.name == name).unwrap_or_else(|| panic!("no plant {name}"));
        let ours = ["laurel poplar", "asian white birch", "siberian elm", "siberian willows", "caragana and spiraea", "fringed sagewort"];
        // and the Tuul's reed, cattails (round 151) and sedges, and central Asia's joint-firs on
        // its stony steppe (the hundred-and-thirty-ninth round)
        let marsh = ["common reed", "cattails", "tussock sedges"];
        let dwarf = ["joint-firs"];
        let [rock, dry, fresh, moist, wet, shore] = on_each("Hustai");
        only(&[&rock, &dry, &fresh, &moist, &wet, &shore], &[&ours, &marsh, &dwarf]);
        assert!(most(&rock, "caragana and spiraea") && share(&rock, "siberian elm") > 0.0, "{rock:?}");
        // the fringed sagewort the most of the open steppe's, the grazed steppe's own (the
        // eighty-first round), the caragana with it
        assert!(most(&dry, "fringed sagewort") && share(&dry, "caragana and spiraea") > 0.0 && share(&dry, "siberian elm") > 0.0, "{dry:?}");
        assert!(most(&fresh, "asian white birch") && share(&fresh, "asian white birch") / sum(&fresh) > 0.8, "{fresh:?}");
        for s in [&dry, &moist, &wet, &shore] {
            assert_eq!(share(s, "asian white birch"), 0.0, "{s:?}");
        }
        assert!(share(&rock, "asian white birch") > 0.0, "{rock:?}");
        assert!(["siberian elm", "siberian willows", "caragana and spiraea", "laurel poplar"].iter().all(|n| share(&moist, n) > 0.0), "{moist:?}");
        assert!(most(&shore, "siberian willows") && share(&shore, "laurel poplar") > share(&shore, "siberian elm"), "{shore:?}");
        // none of the forest's trees of the mountains by Ulaanbaatar, nor the broadleaf woods' or
        // the desert's that the soft edges of their limits let in before they named their regions
        for name in ["larch", "spruce", "pine", "aspen", "juniper", "alder", "willow", "saltbush and creosote"] {
            assert_eq!(plant(name).suits(&c), 0.0, "{name}");
        }
        // the caragana yellow with its pea flowers as the months warm through 8 to 15 °C, from
        // May into June, and not as they cool through the same warmth in September
        let caragana = plant("caragana and spiraea");
        let blooms = caragana.blooms.expect("the caragana says when it is in flower");
        for (m, d, out) in [(4, 15.0, false), (5, 15.0, true), (6, 1.0, true), (7, 1.0, false), (8, 15.0, false), (9, 15.0, false)] {
            assert_eq!(place.shows(blooms, day(m, d), 0.0) >= 0.5, out, "on {d} {m}");
        }
        // the fringed sagewort yellow with its flowers as the months cool through 20 to 10 °C,
        // from the end of July into September, and not as they warm through the same in June
        let blooms = plant("fringed sagewort").blooms.expect("the sagewort says when it is in flower");
        for (m, d, out) in [(6, 15.0, false), (7, 1.0, false), (8, 15.0, true), (9, 1.0, true), (9, 25.0, false), (10, 15.0, false)] {
            assert_eq!(place.shows(blooms, day(m, d), 0.0) >= 0.5, out, "on {d} {m}");
        }
        // the stellera over the steppe in June
        let (flower, suits) = cat.flowers_of(place).first().copied().expect("a flower");
        assert_eq!((flower.name.as_str(), suits), ("stellera", 1.0));
        for (m, d, out) in [(5, 15.0, false), (6, 15.0, true), (7, 20.0, false), (8, 15.0, false)] {
            assert_eq!(place.shows(flower.blooms, day(m, d), 0.0) > 0.4, out, "on {d} {m}");
        }
        // the animals: its seven, and the otter, the grey wolf and the brown bear, whose months
        // and region it has, too few on its land to be kept (the park's wolves, twenty to fifty
        // over its 1,200 km²; the Khentii's bears, to the north-east, on the same months); and the
        // demoiselle crane in summer (round 129), kept, and the swan goose (round 143; the
        // greylag too, but at a fifth, its winter too cold for more); and the black-billed
        // capercaillie and the hazel grouse in the woods of its shaded slopes (round 163)
        let at = |place: &Place| animals_of(cat, place);
        let seven = ["fox", "takhi", "maral", "tarbagan marmot", "mongolian gazelle", "corsac", "tolai hare"];
        assert_eq!(at(place), ["fox", "otter", "takhi", "maral", "tarbagan marmot", "mongolian gazelle", "corsac", "tolai hare", "grey wolf", "brown bear", "demoiselle crane", "swan goose", "black-billed capercaillie", "hazel grouse"]);
        let k = |name: &str| cat.animals.iter().position(|a| a.name == name && a.suits_place(place) > 0.0).unwrap_or_else(|| panic!("no {name} here"));
        // on the showcase's land, as much of each kind of ground as it has, every one kept
        let land = [174.0, 1155.0, 21.0, 256.0, 0.0, 23.0];
        let kept: Vec<&str> = cat.animals.iter().zip(cat.common_animals(place, &land)).filter(|&(_, k)| k).map(|(a, _)| a.name.as_str()).collect();
        assert_eq!(kept, [&seven[..], &["demoiselle crane", "greylag goose", "swan goose", "black-billed capercaillie", "hazel grouse"]].concat());
        // the marmot asleep in its burrow in winter, the rest about
        let winter = cat.homes(place, true);
        assert!(winter[k("tarbagan marmot")].iter().all(|&h| h == 0.0));
        assert!(seven.iter().filter(|&&n| n != "tarbagan marmot").all(|n| winter[k(n)].iter().any(|&h| h > 0.0)));
        // none of its own at another real place's island
        for other in islands_but(cat, "Hustai") {
            for name in ["takhi", "maral", "tarbagan marmot", "mongolian gazelle", "corsac", "tolai hare"] {
                assert_eq!(cat.animals[k(name)].suits_place(other), 0.0, "{name} at {}", other.name);
            }
            for name in ours {
                assert_eq!(plant(name).suits(&other.climate()), 0.0, "{name} at {}", other.name);
            }
        }
    }

    /// The Tarim (the cold desert's, the first of the globe's biomes after Lexi's four without a
    /// real place of its own): the poplar forest along the Tarim's middle reach by Yuli, the cold
    /// desert by the globe's rule (BWk), its winter cold and nearly dry, some 60 mm of rain a year
    /// and nine months dry, and its river watering its floodplain the year round, as a desert's do (`DESERT`).
    /// On the floodplain's moist ground the desert poplar the most, the saltcedar and the licorice
    /// with it; on its shores the saltcedar the most, the poplar after it and the Russian olive a
    /// few; off it, on the desert's fresh ground, the camelthorn the most, with the nitre bush, the
    /// saltcedar and the saxaul; on its dry ground, the dunes' ridges, the saxaul and the
    /// calligonum; the poplar on none of the desert's ground; nothing else: none of Hustai's trees
    /// and shrubs, nor the saltbush and the creosote of the other deserts, which the soft edges of
    /// their climates' limits would have let in. The saltcedar pink from May to the summer's peak;
    /// the luobuma's pink over the floodplain in June. Its animals: the Yarkand deer, the goitered
    /// gazelle, the Yarkand hare, the wild boar, the fox and the herds' Bactrian camels on the
    /// desert's edge, every one kept on the showcase's land
    /// and about in winter, the otter too few on it (its shores a narrow strip along the river, as
    /// Hustai's are along the Tuul); none of its own at another real place.
    #[test]
    fn at_the_tarim_the_poplar_holds_the_floodplain_the_saltcedar_its_banks_and_the_saxaul_the_sand() {
        let cat = Catalogue::standard();
        let place = cat.place("Tarim").expect("the Tarim is in the catalogue");
        assert_eq!(biome_of(&place.temperature, &place.rain, place.latitude >= 0.0), Biome::ColdDesert);
        let c = place.climate();
        assert!(c.coldest < -6.0 && (26.0..27.0).contains(&c.warmest) && (55.0..65.0).contains(&c.rain) && (8.5..9.5).contains(&c.dry_months), "{c:?}");
        assert_eq!((place.realm, place.region, place.rock.as_str(), place.waters().desert, place.has_winter()), (Some(Realm::Palearctic), Some(Region::CentralAsia), "sand", true, true));
        let plant = |name: &str| cat.plants.iter().find(|p| p.name == name).unwrap_or_else(|| panic!("no plant {name}"));
        let ours = ["desert poplar", "russian olive", "saltcedar", "saxaul", "camelthorn", "licorice and salt tree", "nitre bush and saltworts", "calligonum"];
        // and the river's reed and cattails (round 151), the salt flats' glassworts, and the cold
        // desert's dwarf shrubs, the reaumuria and the joint-firs (the hundred-and-thirty-ninth
        // round)
        let [rock, dry, fresh, moist, wet, shore] = on_each("Tarim");
        only(&[&rock, &dry, &fresh, &moist, &wet, &shore], &[&ours, &["common reed", "cattails", "salt-flat glassworts", "reaumuria", "joint-firs"]]);
        assert!(most(&moist, "desert poplar") && share(&moist, "saltcedar") > 0.0 && share(&moist, "licorice and salt tree") > 0.0, "{moist:?}");
        assert!(most(&shore, "saltcedar") && share(&shore, "desert poplar") > share(&shore, "russian olive") && share(&shore, "russian olive") > 0.0, "{shore:?}");
        assert!(most(&fresh, "camelthorn") && ["nitre bush and saltworts", "saltcedar", "saxaul"].iter().all(|n| share(&fresh, n) > 0.0), "{fresh:?}");
        assert!(share(&dry, "saxaul") > 0.0 && share(&dry, "calligonum") > 0.0, "{dry:?}");
        for s in [&rock, &dry, &fresh] {
            assert_eq!(share(s, "desert poplar"), 0.0, "{s:?}");
        }
        // none of Hustai's, nor the other deserts' saltbush and creosote
        for name in ["saltbush and creosote", "laurel poplar", "siberian elm", "siberian willows", "caragana and spiraea", "asian white birch"] {
            assert_eq!(plant(name).suits(&c), 0.0, "{name}");
        }
        // the saltcedar pink as the months warm through 17 °C to the summer's peak, from May into
        // July, and not as they cool through the same warmth in September
        let blooms = plant("saltcedar").blooms.expect("the saltcedar says when it is in flower");
        for (m, d, out) in [(4, 15.0, false), (5, 15.0, true), (6, 15.0, true), (8, 15.0, false), (9, 15.0, false)] {
            assert_eq!(place.shows(blooms, day(m, d), 0.0) >= 0.5, out, "on {d} {m}");
        }
        // the luobuma's over the floodplain in June
        let (flower, suits) = cat.flowers_of(place).first().copied().expect("a flower");
        assert_eq!((flower.name.as_str(), suits), ("luobuma", 1.0));
        for (m, d, out) in [(5, 15.0, false), (6, 15.0, true), (8, 15.0, false)] {
            assert_eq!(place.shows(flower.blooms, day(m, d), 0.0) > 0.4, out, "on {d} {m}");
        }
        // the animals: its six, and the otter and the houbara, whose months and region it has,
        // too few on its land to be kept; the six on the showcase's land, as much of each kind of
        // ground as it has, every one kept and about in winter, and the pheasant (round 129)
        let at = |place: &Place| animals_of(cat, place);
        let six = ["fox", "yarkand deer", "goitered gazelle", "yarkand hare", "wild boar", "bactrian camel"];
        assert_eq!(at(place), ["fox", "otter", "yarkand deer", "goitered gazelle", "yarkand hare", "wild boar", "bactrian camel", "houbara", "pheasant"]);
        let k = |name: &str| cat.animals.iter().position(|a| a.name == name && a.suits_place(place) > 0.0).unwrap_or_else(|| panic!("no {name} here"));
        let land = [1.6, 270.0, 940.0, 351.0, 5.8, 11.3];
        let kept: Vec<&str> = cat.animals.iter().zip(cat.common_animals(place, &land)).filter(|&(_, k)| k).map(|(a, _)| a.name.as_str()).collect();
        assert_eq!(kept, [&six[..], &["pheasant"]].concat());
        let winter = cat.homes(place, true);
        assert!(six.iter().all(|n| winter[k(n)].iter().any(|&h| h > 0.0)));
        // none of its own at another real place's island
        for other in islands_but(cat, "Tarim") {
            for name in &six[1..] {
                assert_eq!(cat.animals[k(name)].suits_place(other), 0.0, "{name} at {}", other.name);
            }
            for name in ours {
                assert_eq!(plant(name).suits(&other.climate()), 0.0, "{name} at {}", other.name);
            }
        }
    }

    /// Svalbard's catalogue: Adventdalen's months, the tundra at 78° N, in Europe's region on
    /// sandstone, a long winter and a July of 7 °C. On its dry ground the mountain avens the most,
    /// on its fresh the bell heather, on its moist the polar willow and on its wet the cottongrass,
    /// the water sedges with it on the wet, the moist and the shore; nothing else: not the low shrubs of the Arctic's warmer edge, the dwarf willow and birch,
    /// nor the birch, which the soft edges of their limits would have let in. Its shrubs keep a year
    /// of their own, pressed into its short summer (`Leafing::SHORT`): out in June, turned in
    /// August and bare in September. Thinner on land colder than its months (`Plant::thinned`):
    /// the bell heather and the avens, which want a summer of 5 °C and more, on its plateaus two
    /// and a half degrees colder; the polar willow, the cottongrass and the sedges as many, and none
    /// more on warmer land. The avens in flower at the end of June, the cottongrass's wool from the middle
    /// of July, and the purple saxifrage over its gravel and ridges in June. Its animals: the
    /// reindeer, the arctic fox, the rock ptarmigan and in summer the barnacle goose, all kept on
    /// the showcase's land, the goose gone in winter; none of its own at another real place.
    #[test]
    fn at_svalbard_the_avens_holds_the_ridges_the_willow_the_snowbeds_and_the_cottongrass_the_marsh() {
        let cat = Catalogue::standard();
        let place = cat.place("Svalbard").expect("Svalbard is in the catalogue");
        assert_eq!(biome_of(&place.temperature, &place.rain, place.latitude >= 0.0), Biome::Tundra);
        let c = place.climate();
        assert!(c.coldest < -11.0 && (6.5..7.5).contains(&c.warmest) && (200.0..240.0).contains(&c.rain), "{c:?}");
        assert_eq!((place.realm, place.region, place.rock.as_str(), place.waters().desert, place.has_winter()), (Some(Realm::Palearctic), Some(Region::Europe), "sandstone", false, true));
        let plant = |name: &str| cat.plants.iter().find(|p| p.name == name).unwrap_or_else(|| panic!("no plant {name}"));
        let ours = ["cottongrass", "water sedges", "bell heather", "mountain avens", "polar willow"];
        let [rock, dry, fresh, moist, wet, shore] = on_each("Svalbard");
        only(&[&rock, &dry, &fresh, &moist, &wet, &shore], &[&ours]);
        assert!(most(&dry, "mountain avens") && most(&fresh, "bell heather"), "{dry:?} {fresh:?}");
        assert!(most(&moist, "polar willow") && most(&wet, "cottongrass"), "{moist:?} {wet:?}");
        for name in ["dwarf willow and birch", "birch"] {
            assert_eq!(plant(name).suits(&c), 0.0, "{name}");
        }
        // its shrubs' year, pressed into the weeks its summer gives them
        let l = place.leafing().expect("its shrubs keep a year of their own");
        let said = format!("{l:?}: days {:.0} {:.0} {:.0} {:.0}", l.out * 365.0, l.turn * 365.0, l.gold * 365.0, l.bare * 365.0);
        assert!(l.out > day(6, 1.0) && l.out < day(6, 25.0), "{said}");
        assert!(l.turn > day(8, 10.0) && l.gold < day(9, 5.0), "{said}");
        assert!(l.bare > day(9, 1.0) && l.bare < day(9, 25.0), "{said}");
        // thinner on the plateaus, two and a half degrees colder than the months: the bell heather
        // and the avens, and not the polar willow and the cottongrass; none more on warmer land
        let thinned = |name: &str, cold: f32| plant(name).thinned(c.warmest, cold);
        assert!(thinned("bell heather", 2.5) < 0.6 && thinned("mountain avens", 2.5) < 0.9, "{} {}", thinned("bell heather", 2.5), thinned("mountain avens", 2.5));
        for name in ours {
            assert_eq!([thinned(name, 0.0), thinned(name, -2.0)], [1.0, 1.0], "{name}");
        }
        assert_eq!([thinned("polar willow", 2.5), thinned("cottongrass", 2.5), thinned("water sedges", 2.5)], [1.0, 1.0, 1.0]);
        // the avens in flower at the end of June, the cottongrass's wool from the middle of July
        // into August, and the purple saxifrage in June
        let blooms = |name: &str| plant(name).blooms.unwrap_or_else(|| panic!("the {name} says when it is in flower"));
        for (name, m, d, out) in [
            ("mountain avens", 6, 10.0, false),
            ("mountain avens", 6, 28.0, true),
            ("mountain avens", 7, 3.0, true),
            ("mountain avens", 8, 1.0, false),
            ("cottongrass", 6, 25.0, false),
            ("cottongrass", 7, 25.0, true),
            ("cottongrass", 8, 25.0, false),
        ] {
            assert_eq!(place.shows(blooms(name), day(m, d), 0.0) >= 0.5, out, "the {name} on {d} {m}");
        }
        let (flower, suits) = cat.flowers_of(place).first().copied().expect("a flower");
        assert_eq!((flower.name.as_str(), suits), ("purple saxifrage", 1.0));
        for (m, d, out) in [(5, 20.0, false), (6, 10.0, true), (7, 10.0, false)] {
            assert_eq!(place.shows(flower.blooms, day(m, d), 0.0) > 0.4, out, "on {d} {m}");
        }
        // its four animals, each kept on the showcase's land, and about in winter but the goose
        let at = |place: &Place| animals_of(cat, place);
        let four = ["reindeer", "arctic fox", "rock ptarmigan", "barnacle goose"];
        assert_eq!(at(place), four);
        let k = |name: &str| cat.animals.iter().position(|a| a.name == name).unwrap_or_else(|| panic!("no {name}"));
        let land = [165.0, 667.0, 445.0, 99.0, 12.7, 26.1];
        let kept: Vec<&str> = cat.animals.iter().zip(cat.common_animals(place, &land)).filter(|&(_, k)| k).map(|(a, _)| a.name.as_str()).collect();
        assert_eq!(kept, four);
        let winter = cat.homes(place, true);
        assert!(four[..3].iter().all(|n| winter[k(n)].iter().any(|&h| h > 0.0)));
        assert!(winter[k("barnacle goose")].iter().all(|&h| h == 0.0));
        // none of its own at another real place's island
        for other in islands_but(cat, "Svalbard") {
            for name in four {
                assert_eq!(cat.animals[k(name)].suits_place(other), 0.0, "{name} at {}", other.name);
            }
            for name in ours {
                assert_eq!(plant(name).suits(&other.climate()), 0.0, "{name} at {}", other.name);
            }
        }
    }

    /// Tadoba (Lexi, 9 December 2026, Pink: "Add another biome"): the tropical dry forest, the
    /// savanna's months with rain enough for a forest, which stands bare through the hot months
    /// and is green through the rains; teak the most of its plain and of its streams' banks, the
    /// kulu and the salai of its rock, the arjun and the jamun of its wet ground and its shores;
    /// the semal and the palash in flower on their bare crowns late in the dry season, and the
    /// teak through the rains; and India's forest's animals, the tiger too few to set down.
    #[test]
    fn at_tadoba_the_teak_stands_bare_through_the_hot_months_and_the_palash_flowers_on_its_bare_branches() {
        let cat = Catalogue::standard();
        let place = cat.place("Tadoba").expect("Tadoba is in the catalogue");
        assert_eq!(biome_of(&place.temperature, &place.rain, place.latitude >= 0.0), Biome::Savanna);
        let c = place.climate();
        assert!(c.coldest > 18.0 && c.warmest > 35.0 && (1200.0..1300.0).contains(&c.rain), "{c:?}");
        assert_eq!((place.region, place.rock.as_str(), place.waters().desert, place.tides, place.has_winter(), place.has_dry_season()), (Some(Region::India), "sandstone", false, false, false, true));
        assert!(place.hardpan.is_some(), "the laterite of its plateaus' tops");
        let plant = |name: &str| cat.plants.iter().find(|p| p.name == name).unwrap_or_else(|| panic!("no plant {name}"));
        // its own plants on every ground, and on its shores the babul (the sunt) of India's
        // river banks; not the savanna's acacia nor the palm, of other regions
        let ours = ["semal", "teak", "ain, dhaura and bija", "arjun and jamun", "mahua", "kulu and salai", "tendu and bhirra", "palash", "bamboo"];
        let [rock, dry, fresh, moist, wet, shore] = on_each("Tadoba");
        only(&[&rock, &dry, &fresh, &moist, &wet, &shore], &[&ours, &["sunt", "flatsedges"]]);
        assert!(most(&rock, "kulu and salai") && most(&fresh, "teak") && most(&moist, "teak"), "{rock:?} {fresh:?} {moist:?}");
        assert!(most(&wet, "arjun and jamun") && most(&shore, "arjun and jamun"), "{wet:?} {shore:?}");
        assert!(ours.iter().all(|name| share(&fresh, name) + share(&dry, name) + share(&moist, name) + share(&wet, name) > 0.0));
        // its trees bare through the hot months, March to May, by the ground's store of water,
        // and in leaf through the rains
        let l = place.leafing().expect("its dry season bares its trees");
        assert_eq!(Some(l), place.dry_year());
        let leafy = |d: f32| isostate_gen::trees::in_leaf(l.island_phase(d), 0);
        assert!(!leafy(day(3, 15.0)) && !leafy(day(4, 15.0)) && !leafy(day(5, 15.0)) && leafy(day(8, 15.0)) && leafy(day(9, 15.0)), "{l:?}");
        for name in ["teak", "ain, dhaura and bija", "semal", "mahua", "bamboo"] {
            assert_eq!(habit(plant(name).form), Habit::Deciduous, "{name}");
        }
        // the semal red and the palash orange on their bare crowns from February into March, as
        // the months warm, and neither when they cool; the teak's flowers through the rains
        let blooms = |name: &str| plant(name).blooms.unwrap_or_else(|| panic!("the {name} says when it is in flower"));
        for (name, m, d, out) in [
            ("semal", 2, 20.0, true),
            ("semal", 3, 10.0, true),
            ("semal", 8, 15.0, false),
            ("semal", 11, 15.0, false),
            ("palash", 3, 10.0, true),
            ("palash", 8, 15.0, false),
            ("palash", 12, 15.0, false),
            ("teak", 4, 15.0, false),
            ("teak", 8, 15.0, true),
        ] {
            assert_eq!(place.shows(blooms(name), day(m, d), 0.0) >= 0.5, out, "the {name} on {d} {m}");
        }
        // its six animals kept on the showcase's land, and the peafowl and the red junglefowl
        // (round 129); the tiger of its climate and its region, but too few to the square
        // kilometre to set down (`SCARCE`), as the sarus crane and the lesser adjutant are, and
        // the rhesus macaque of a cooler hottest month
        let land = [103.7, 298.1, 1189.6, 231.8, 1.8, 25.3];
        let k = |name: &str| cat.animals.iter().position(|a| a.name == name && a.suits_place(place) > 0.0).unwrap_or_else(|| panic!("no {name}"));
        let kept: Vec<&str> = cat.animals.iter().zip(cat.common_animals(place, &land)).filter(|&(_, k)| k).map(|(a, _)| a.name.as_str()).collect();
        assert_eq!(kept, ["chital", "wild boar", "sambar", "gaur", "sloth bear", "grey langur", "peafowl", "red junglefowl"]);
        assert!(cat.animals[k("tiger")].suits_place(place) > 0.5);
        let rhesus = cat.animals.iter().find(|a| a.name == "rhesus macaque").unwrap();
        assert!(rhesus.suits_place(place) < 0.2, "{}", rhesus.suits_place(place));
        // none of its own at another real place's island: the Sundarbans' months would grow its
        // trees and keep its animals, but its tides keep them off
        let four = ["sambar", "gaur", "sloth bear", "grey langur"];
        for other in islands_but(cat, "Tadoba") {
            for name in four {
                let a = &cat.animals[k(name)];
                assert_eq!(a.suits_place(other), 0.0, "{name} at {}", other.name);
            }
            let theirs = on_each(&other.name);
            for name in ours {
                assert!(theirs.iter().all(|s| share(s, name) == 0.0), "{name} at {}", other.name);
            }
        }
    }

    /// A plant of named realms grows only in places of them: London's climate would suit the
    /// tulip tree and the hickory, and Pittsburgh's the English oak and the hazel, but each grows
    /// its own. So every place names its realm (one that did not would take the trees of every
    /// part of the world whose climate it is), and a plant that names none grows wherever its
    /// climate suits it.
    #[test]
    fn a_plant_grows_only_in_its_own_part_of_the_world() {
        let cat = Catalogue::standard();
        for place in &cat.places {
            assert!(place.realm.is_some(), "{} names no realm", place.name);
        }
        let plant = |name: &str| cat.plants.iter().find(|p| p.name == name).unwrap_or_else(|| panic!("no plant {name}"));
        let (london, pitt) = (cat.place("London").unwrap().climate(), cat.place("Pittsburgh").unwrap().climate());
        for (name, at, home) in [("tulip tree", london, pitt), ("oak and hickory", london, pitt), ("oak", pitt, london), ("hazel", pitt, london)] {
            assert!(plant(name).suits(&Climate { realm: None, ..at }) > 0.5, "{name}: its climate suits it");
            assert_eq!(plant(name).suits(&at), 0.0, "{name}");
            assert!(plant(name).suits(&home) > 0.5, "{name}");
        }
        let [rock, dry, fresh, moist, wet, shore] = on_each("London");
        for s in [&rock, &dry, &fresh, &moist, &wet, &shore] {
            for p in cat.plants.iter().filter(|p| p.realms == [Realm::Nearctic]) {
                assert_eq!(share(s, &p.name), 0.0, "{}: {s:?}", p.name);
            }
        }
        // the larch is Siberia's, and no longer stands for the tamarack of a nearctic place of the
        // same months: the tamarack is a row of its own, a stand-in of the North American boreal
        // forest's (drawn as the larch), on Fairbanks's wet ground
        let yakutsk = cat.place("Yakutsk").unwrap().climate();
        assert!(plant("larch").realms == [Realm::Palearctic] && plant("larch").suits(&yakutsk) > 0.5);
        assert_eq!(plant("larch").suits(&Climate { realm: Some(Realm::Nearctic), region: None, ..yakutsk }), 0.0);
        let fairbanks = cat.stations.iter().find(|s| s.name == "Fairbanks").expect("Fairbanks's station").climate();
        assert!(plant("tamarack").suits(&fairbanks) > 0.5 && plant("larch").suits(&fairbanks) == 0.0);
        // a wrong realm is said
        let row = plant_row("maple");
        assert!(Catalogue::read(&format!("{row}realms = [\"atlantis\"]\n")).unwrap_err().contains("atlantis"));
        assert_eq!(Catalogue::read(&format!("{row}realms = [\"nearctic\", \"palearctic\"]\n")).unwrap().plants[0].realms, [Realm::Nearctic, Realm::Palearctic]);
    }

    /// A realm is wide, and the same months at either end of it hold other kinds: Rome's would
    /// take the Cape hare, which is the Sahara's. So every place names a region of its realm, and
    /// what names regions lives only in those.
    #[test]
    fn a_realm_is_sectioned_into_regions() {
        let cat = Catalogue::standard();
        for place in &cat.places {
            let g = place.region.unwrap_or_else(|| panic!("{} names no region", place.name));
            assert_eq!(Some(g.realm()), place.realm, "{}", place.name);
        }
        let region = |name: &str| cat.place(name).unwrap().region;
        assert_eq!((region("Rome"), region("Cairo"), region("Kashgar"), region("London")), (Some(Region::Mediterranean), Some(Region::SaharaArabia), Some(Region::CentralAsia), Some(Region::Europe)));
        let animal = |name: &str| cat.animals.iter().find(|a| a.name == name).unwrap_or_else(|| panic!("no animal {name}"));
        let (rome, cairo) = (cat.place("Rome").unwrap(), cat.place("Cairo").unwrap());
        // Rome's months would take it, and its region does not
        let hare = animal("cape hare");
        assert!(hare.suits(&Climate { realm: None, ..rome.climate() }) > 0.0 && hare.suits_place(rome) == 0.0);
        assert!(hare.suits_place(cairo) > 0.0);
        // (the golden wolf's hottest month, 27 °C and more since Doñana's round, keeps it from
        // Rome's months by itself)
        let wolf = animal("golden wolf");
        assert!(wolf.suits(&Climate { realm: None, ..rome.climate() }) == 0.0 && wolf.suits_place(cairo) > 0.0);
        // the Egyptian mongoose is the Mediterranean's too, Iberia's, the Maghreb's and the
        // Levant's: a region is too coarse to tell Italy from Iberia, so Rome's months take it
        // with Doñana's. The land of biomes draws no animals, so it is not seen there. (And
        // Africa's south of the Sahara, all but the Congo's forest, since the stand-ins' round
        // kept the realm's rows to its regions)
        let mongoose = animal("egyptian mongoose");
        assert!(mongoose.realms.is_empty() && mongoose.regions.starts_with(&[Region::SaharaArabia, Region::Mediterranean]) && !mongoose.regions.contains(&Region::Congo));
        assert!(mongoose.suits_place(cat.place("Doñana").unwrap()) > 0.0 && mongoose.suits_place(cairo) > 0.0);
        // the Mediterranean's trees in the Mediterranean, the Sahara's not
        let plant = |name: &str| cat.plants.iter().find(|p| p.name == name).unwrap_or_else(|| panic!("no plant {name}"));
        for name in ["olive and holm oak", "cypress", "mediterranean pine"] {
            assert_eq!((plant(name).realms.as_slice(), plant(name).regions.as_slice()), (&[][..], &[Region::Mediterranean][..]), "{name}");
        }
        assert!(plant("date palm").regions == [Region::SaharaArabia] && plant("date palm").suits(&rome.climate()) == 0.0);
        // England's broadleaves are not Japan's: a place of China and Japan of London's months
        // takes none of them, nor Europe's bluebells
        let japan = Climate { region: Some(Region::ChinaJapan), ..cat.place("London").unwrap().climate() };
        for name in ["oak", "beech", "ash", "hazel", "holly"] {
            assert!(plant(name).suits(&cat.place("London").unwrap().climate()) > 0.5 && plant(name).suits(&japan) == 0.0, "{name}");
        }
        // a place of a realm but no region takes any of the realm's; of no realm, any
        assert!(lives_at(&[], &[Region::Mediterranean], Some(Realm::Palearctic), None));
        assert!(!lives_at(&[], &[Region::Mediterranean], Some(Realm::Nearctic), None));
        assert!(lives_at(&[], &[Region::Mediterranean], None, Some(Region::Europe)));
        assert!(lives_at(&[Realm::Palearctic], &[], Some(Realm::Palearctic), Some(Region::Europe)));
        assert!(lives_at(&[], &[], Some(Realm::Nearctic), Some(Region::EasternNorthAmerica)));
        // the catalogue says what is wrong
        let row = plant_row("maple");
        let read = |more: &str| Catalogue::read(&format!("{row}{more}"));
        assert!(read("realms = [\"atlantis\"]\n").unwrap_err().contains("sahara and arabia"));
        assert!(read("realms = [\"palearctic\", \"europe\"]\n").unwrap_err().contains("one or the other"));
        let p = read("realms = [\"nearctic\", \"europe\"]\n").unwrap();
        assert_eq!((p.plants[0].realms.as_slice(), p.plants[0].regions.as_slice()), (&[Realm::Nearctic][..], &[Region::Europe][..]));
        let place = "[[place]]\nname = \"P\"\nbiome = \"steppe\"\nlatitude = 40\ntemperature = [0,0,0,0,0,0,0,0,0,0,0,0]\nrain = [0,0,0,0,0,0,0,0,0,0,0,0]\n";
        let p = Catalogue::read(&format!("{place}region = \"central asia\"\n")).unwrap();
        assert_eq!((p.places[0].realm, p.places[0].region), (Some(Realm::Palearctic), Some(Region::CentralAsia)));
        assert!(Catalogue::read(&format!("{place}realm = \"nearctic\"\nregion = \"central asia\"\n")).unwrap_err().contains("not \"nearctic\""));
        assert!(Catalogue::read(&format!("{place}region = \"narnia\"\n")).unwrap_err().contains("narnia"));
    }

    /// The stations (Lexi, 9 December 2026: "then add the interim animals and plants that could be
    /// useful (like lacking American fir?)"): a real town's months and its region, drawn nowhere,
    /// that say what the catalogue grows and keeps in a region no place of it stands in. Each
    /// names a region of its realm and is of its months' biome. The most of its ground is a
    /// stand-in of its own region where the region has one (none yet of the pampa's or of
    /// Madagascar's highland); the Douglas fir of the Pacific's wet and not of Denver's plains,
    /// the fynbos of the Cape and not of the highveld. Its animals are its own region's: the
    /// moose not in Arizona's dry pines nor the koala at Perth, and the stand-ins at none of the
    /// showcase's islands but Doñana, whose hare is the Iberian hare's row.
    #[test]
    fn a_station_grows_its_own_region_s_stand_ins() {
        let cat = Catalogue::standard();
        assert!(cat.stations.len() >= 30, "{} stations", cat.stations.len());
        let station = |name: &str| cat.stations.iter().find(|s| s.name == name).unwrap_or_else(|| panic!("no station {name}"));
        for s in &cat.stations {
            let g = s.region.unwrap_or_else(|| panic!("{} names no region", s.name));
            assert_eq!(s.realm, Some(g.realm()), "{}", s.name);
            assert_eq!(s.biome, biome_of(&s.temperature, &s.rain, s.latitude >= 0.0), "{}", s.name);
            assert!(cat.place(&s.name).is_none(), "{} is a place of the catalogue's too", s.name);
        }
        // the plant that has the most of a kind of its ground, if any has any
        let most_on = |name: &str, site: Site| -> Option<&str> {
            let shares = cat.shares_on(&station(name).climate(), site);
            let i = (0..shares.len()).max_by(|&a, &b| shares[a].total_cmp(&shares[b]))?;
            (shares[i] > 0.0).then(|| cat.plants[i].name.as_str())
        };
        for (name, site, most) in [
            ("Fairbanks", Site::Fresh, "white and black spruce"),
            ("Goose Bay", Site::Fresh, "white and black spruce"),
            ("Seattle", Site::Fresh, "douglas fir"),
            ("Sacramento", Site::Dry, "chamise and manzanita"),
            ("Flagstaff", Site::Dry, "ponderosa and jeffrey pine"),
            ("Santa Fe", Site::Dry, "pinyon and juniper"),
            ("Phoenix", Site::Fresh, "mesquite and palo verde"),
            ("Tokyo", Site::Fresh, "evergreen oaks and camphor"),
            ("Beijing", Site::Dry, "mongolian and konara oak"),
            ("Guatemala City", Site::Dry, "ocote pine and highland oak"),
            ("Santiago", Site::Fresh, "quillay and peumo"),
            ("Valdivia", Site::Fresh, "coihue and southern beech"),
            ("Punta Arenas", Site::Fresh, "lenga and ñire"),
            ("Cape Town", Site::Fresh, "proteas and ericas"),
            ("Kimberley", Site::Dry, "sweet thorn"),
            ("Perth", Site::Fresh, "jarrah and marri"),
            ("Hokitika", Site::Fresh, "coihue and southern beech"),
        ] {
            assert_eq!(most_on(name, site), Some(most), "{name}, {}", site.name());
            let p = cat.plants.iter().find(|p| p.name == most).unwrap();
            assert!(p.regions.contains(&station(name).region.unwrap()), "{most} names {name}'s region");
        }
        for name in ["Buenos Aires", "Antananarivo"] {
            assert_eq!(most_on(name, Site::Fresh), None, "{name}");
        }
        let share = |name: &str, plant: &str| -> f32 {
            let i = cat.plants.iter().position(|p| p.name == plant).unwrap();
            Site::ALL.into_iter().map(|s| cat.shares_on(&station(name).climate(), s)[i]).fold(0.0, f32::max)
        };
        assert_eq!(share("Denver", "douglas fir"), 0.0, "the plains grow grass");
        assert!(Site::ALL.into_iter().all(|s| most_on("Johannesburg", s) != Some("proteas and ericas")), "the highveld is not the Cape");
        assert_eq!(share("Fairbanks", "larch"), 0.0, "the tamarack is the nearctic's larch");
        // the animals: each its own region's
        let at = |name: &str| animals_at(&cat, name);
        keeps(&at, &[
            ("Fairbanks", &["moose", "coyote"][..], &[][..]),
            ("Flagstaff", &["coyote"], &["moose"]),
            ("Santa Fe", &["coyote", "pronghorn"], &["moose"]),
            ("Denver", &["pronghorn"], &["moose"]),
            ("Phoenix", &["coyote"], &[]),
            ("Tokyo", &["sika"], &[]),
            ("Kimberley", &["springbok"], &[]),
            ("Antananarivo", &["bushpig"], &[]),
            ("Hokitika", &["red deer", "rabbit"], &[]),
            ("Punta Arenas", &["huemul"], &["red deer"]),
            ("Perth", &["eastern grey kangaroo"], &["koala", "swamp wallaby"]),
        ]);
        // the stand-ins at none of the showcase's islands, but the Iberian hare at Doñana
        let stand_in = |a: &Animal| ["coyote", "pronghorn", "springbok", "sika", "bushpig", "iberian hare"].contains(&a.name.as_str()) || a.name == "red deer" && a.regions.contains(&Region::NewZealand);
        assert_eq!(cat.animals.iter().filter(|a| stand_in(a)).count(), 7);
        for place in islands_but(cat, "") {
            for a in cat.animals.iter().filter(|a| stand_in(a)) {
                let ours = a.name == "iberian hare" && place.name == "Doñana";
                assert_eq!(a.suits_place(place) > 0.0, ours, "{} at {}", a.name, place.name);
            }
        }
        // a station of a region the catalogue does not know is said
        let row = "[[station]]\nname = \"S\"\nlatitude = 40\ntemperature = [0,0,0,0,0,0,0,0,0,0,0,0]\nrain = [0,0,0,0,0,0,0,0,0,0,0,0]\n";
        assert!(Catalogue::read(&format!("{row}region = \"narnia\"\n")).unwrap_err().contains("narnia"));
        let c = Catalogue::read(&format!("{row}region = \"siberia\"\n")).unwrap();
        assert_eq!((c.stations[0].realm, c.stations[0].region, c.places.len()), (Some(Realm::Palearctic), Some(Region::Siberia), 0));
    }

    /// A mild winter's trees shed all the same, and a frostless place's go by its dry season.
    #[test]
    fn coalbrookdale_s_trees_shed_in_its_mild_winter_and_ouro_preto_s_in_its_dry_one() {
        let cat = Catalogue::standard();
        let said = |l: &Leafing| format!("{l:?}: days {:.0} {:.0} {:.0} {:.0}", l.out * 365.0, l.turn * 365.0, l.gold * 365.0, l.bare * 365.0);
        // Coalbrookdale's coldest month is 4.3 °C, above the mark of bare (4): they are bare a
        // degree above it, in early December
        let l = cat.place("Coalbrookdale").unwrap().leafing().expect("Coalbrookdale's oaks shed");
        assert!(l.out > day(4, 10.0) && l.out < day(4, 30.0), "{}", said(&l));
        assert!(l.turn > day(10, 10.0) && l.turn < day(10, 31.0), "{}", said(&l));
        assert!(l.gold > day(11, 1.0) && l.gold < day(11, 25.0), "{}", said(&l));
        assert!(l.bare > day(11, 25.0) && l.bare < day(12, 15.0), "{}", said(&l));
        // Ouro Preto's never cools to shed in: its trees turn as the dry winter empties the
        // ground's store of water, are down in August (the ipê in flower) and out again with the
        // rains
        let op = cat.place("Ouro Preto").unwrap();
        let l = op.leafing().expect("Ouro Preto's trees shed in the dry season");
        assert_eq!(Some(l), op.dry_year());
        // and its open ground has the water to grow by the same store (its campo straw while its
        // ipê is in flower, and not greened by September's first showers), where a cold winter's
        // places go by each month's own rain against its warmth: never too dry at Coalbrookdale
        let water = op.water_year();
        assert!(water[7] < 0.05 && water[8] < 0.05 && water[10] > 0.9 && water[11] > 0.9, "{water:?}");
        assert!(water[0] > 0.9 && water[5] > 0.9 && water[6] < 0.6, "green in January and June, drying by July: {water:?}");
        let water = cat.place("Coalbrookdale").unwrap().water_year();
        assert!(water.iter().all(|&w| w > 0.95), "{water:?}");
        // (its year runs from the leaves coming out in October, so that they turn the next year)
        assert!(l.turn > 1.0 && l.bare < 2.0, "{}", said(&l));
        assert!(l.turn.fract() > day(5, 15.0) && l.turn.fract() < day(6, 20.0), "{}", said(&l));
        assert!(l.bare.fract() > day(7, 25.0) && l.bare.fract() < day(8, 25.0), "{}", said(&l));
        assert!(l.out > day(9, 20.0) && l.out < day(10, 25.0), "{}", said(&l));
        // the island's trees drawn so: bare in early September, in leaf in December and in April
        let leafy = |d: f32| isostate_gen::trees::in_leaf(l.island_phase(d), 0);
        assert!(!leafy(day(9, 5.0)) && leafy(day(12, 1.0)) && leafy(day(4, 1.0)), "{}", said(&l));
        // Örnsköldsvik's is as it was, and the rainforest's store never runs dry
        let l = cat.place("Örnsköldsvik").unwrap().leafing().unwrap();
        assert!(l.out > day(5, 10.0) && l.out < day(5, 31.0) && l.bare > day(10, 5.0) && l.bare < day(10, 25.0), "{}", said(&l));
        assert!(cat.place("Singapore").unwrap().dry_year().is_none());
    }

    /// An animal of named realms lives only in places of them: the red fox at Örnsköldsvik and
    /// Coalbrookdale, not at Ouro Preto, whose climate it would suit.
    #[test]
    fn an_animal_lives_only_in_its_own_part_of_the_world() {
        let cat = Catalogue::standard();
        let fox = cat.animals.iter().find(|a| a.name == "fox").unwrap();
        let (orn, coal, op) = (cat.place("Örnsköldsvik").unwrap(), cat.place("Coalbrookdale").unwrap(), cat.place("Ouro Preto").unwrap());
        assert!(fox.suits(&op.climate()) > 0.5, "its climate suits it");
        assert_eq!(fox.suits_place(op), 0.0);
        assert!(fox.suits_place(orn) > 0.5 && fox.suits_place(coal) > 0.5);
        // the roe deer at Coalbrookdale, the moose not (its winter too mild)
        let suits = |name: &str| cat.animals.iter().find(|a| a.name == name).unwrap().suits_place(coal);
        assert!(suits("roe deer") > 0.5 && suits("moose") == 0.0);
        // at Ouro Preto the capybara and the collared peccary, of the neotropics (the Amazon's
        // monkeys, sloth, agouti and caiman want its warmth); the otter at Örnsköldsvik and at
        // Coalbrookdale, by both their climates, and not at Ouro Preto (the otter of its rivers is
        // another, the neotropical otter); the capybara at neither, its climate not Örnsköldsvik's.
        // The big hunters' months are all three's, each too few on its land to be set down
        // (`SCARCE`): the puma Ouro Preto's, the grey wolf and the brown bear the High Coast's and
        // Coalbrookdale's (England's wolves were gone by 1750, and its bears long before, which
        // no region tells from Sweden's)
        let at = |place: &Place| animals_of(cat, place);
        assert_eq!(at(op), ["capybara", "collared peccary", "puma"]);
        // (and the High Coast's hare the mountain hare, and Coalbrookdale's the brown hare; the
        // common crane on the High Coast's mires in summer, and the beaver by its frozen waters;
        // the greylag and the Canada goose at both, round 143; and the High Coast's grouse, the
        // capercaillie, the black grouse and the hazel grouse, round 163)
        assert_eq!(at(orn), ["moose", "roe deer", "fox", "otter", "grey wolf", "brown bear", "mountain hare", "common crane", "eurasian beaver", "greylag goose", "canada goose", "capercaillie", "black grouse", "hazel grouse"]);
        // (and the rabbit at Coalbrookdale, England's since the Normans; not on the High Coast; and
        // the pheasant, England's since the eleventh century; and since round 155 the beaver, let
        // go or got away in England of late, seen the year round in its mild winter; and since
        // round 163 the black grouse of the Welsh moors, which the High Coast keeps too)
        assert_eq!(at(coal), ["roe deer", "fox", "otter", "rabbit", "grey wolf", "brown bear", "brown hare", "pheasant", "eurasian beaver", "greylag goose", "canada goose", "black grouse"]);
        // at Pittsburgh the red fox, the white-tailed deer and the raccoon, and of 1750 the grey
        // wolf, the black bear and the puma; not the roe deer or the otter (Europe's: its otter is
        // the North American river otter), nor the moose (its summer too hot), nor the brown bear
        // (of the West and the North); and the wild turkey (round 129), the American beaver
        // (round 131), the Canada goose (round 143) and the ruffed grouse (round 163); and neither
        // of Pittsburgh's own at the other three
        let pitt = cat.place("Pittsburgh").unwrap();
        assert_eq!(at(pitt), ["fox", "white-tailed deer", "raccoon", "grey wolf", "black bear", "puma", "wild turkey", "american beaver", "canada goose", "ruffed grouse"]);
        let roe = cat.animals.iter().find(|a| a.name == "roe deer").unwrap();
        assert!(roe.suits(&pitt.climate()) > 0.5 && roe.suits_place(pitt) == 0.0);
        let capybara = cat.animals.iter().find(|a| a.name == "capybara").unwrap();
        assert_eq!(capybara.suits(&orn.climate()), 0.0);
        // an animal drawn one for one or more, and its young a share of its group
        let animal = &animal_row("name = \"x\"\nform = \"otter\"\ndensity = 1\nsummer = {}\nwinter = {}\ngroup = [1, 1]\nwinter_group = [1, 1]\n");
        assert!(Catalogue::read(&format!("{animal}drawn = 0.5\n")).unwrap_err().contains("one for 0.5"));
        assert!(Catalogue::read(&format!("{animal}young_share = 1.5\n")).unwrap_err().contains("share"));
        assert!(Catalogue::read(&format!("{animal}males = 2\n")).unwrap_err().contains("of its herd males"));
        let one = Catalogue::read(animal).unwrap();
        assert_eq!((one.animals[0].drawn, one.animals[0].young_share, one.animals[0].males), (DRAWN, 1.0, 0.0));
        // a place of no realm takes any; a wrong realm or rock is said, and a place that names
        // no rock stands on "stone"
        let anywhere = Place { realm: None, ..op.clone() };
        assert!(fox.lives_in(&anywhere));
        let row = "[[place]]\nname = \"x\"\nbiome = \"ice\"\nlatitude = 0\ntemperature = [0,0,0,0,0,0,0,0,0,0,0,0]\nrain = [0,0,0,0,0,0,0,0,0,0,0,0]\n";
        assert!(Catalogue::read(&format!("{row}realm = \"atlantis\"\n")).unwrap_err().contains("atlantis"));
        assert!(Catalogue::read(&format!("{row}rock = \"moon\"\n")).unwrap_err().contains("moon"));
        let cat = Catalogue::read(&format!("{row}realm = \"nearctic\"\n")).unwrap();
        assert_eq!((cat.places[0].rock.as_str(), cat.places[0].realm), (STONE, Some(Realm::Nearctic)));
        assert!(cat.rocks.iter().any(|r| r.name == STONE), "the stone is there though the file has no rocks");
        let cat = Catalogue::read(&format!("[[rock]]\nname = \"chalk\"\nturf = 0.8\n\n{row}rock = \"chalk\"\n")).unwrap();
        assert_eq!(cat.places[0].rock, "chalk");
        assert!(Catalogue::read("[[rock]]\nname = \"chalk\"\nturf = 2\n").unwrap_err().contains("chalk"));
    }

    /// Every kind of ground at every place of the catalogue is wholly covered, growing and
    /// resting, by covers of its own conditions: its name and its biome play no part, so a place
    /// of the same months and rock is covered the same whatever it is called.
    #[test]
    fn a_place_s_ground_is_covered_by_its_conditions_alone() {
        let cat = Catalogue::standard();
        for place in &cat.places {
            for (site, c) in Site::ALL.iter().zip(cat.covering(place)) {
                let (g, r) = (c.green.iter().sum::<f32>(), c.rest.iter().sum::<f32>());
                assert!((g - 1.0).abs() < 1e-4 && (r - 1.0).abs() < 1e-4, "{} {site:?}: {c:?}", place.name);
                assert!(c.green.iter().chain(c.rest.iter()).all(|&v| v >= 0.0), "{} {site:?}: {c:?}", place.name);
                assert!((0.0..=1.0).contains(&c.woods) && c.flowers.iter().all(|f| (0.0..=1.0).contains(f)), "{} {site:?}: {c:?}", place.name);
            }
        }
        let op = cat.place("Ouro Preto").unwrap();
        let other = Place { name: "Elsewhere".into(), biome: Biome::Steppe, ..op.clone() };
        assert_eq!(cat.covering(op), cat.covering(&other));
        // its rock is a condition: Coalbrookdale's limestone turfs over where the same months on
        // granite would stay bare
        let coal = cat.place("Coalbrookdale").unwrap();
        let on_granite = Place { rock: "granite".into(), ..coal.clone() };
        let rock = |p: &Place| cat.covering(p)[Site::Rock.index()].green[Cover::Rock.index()];
        assert!(rock(coal) < rock(&on_granite) - 0.2, "{} {}", rock(coal), rock(&on_granite));
    }

    /// The three places shown as themselves, as their land looks: the High Coast's spruce wood
    /// over moss, its crests lichen heath and granite, its mires orange out of the summer; the
    /// Severn's oak wood over its floor of herbs, its edges turfed limestone, bluebells in the
    /// woods; Ouro Preto's moist ground under the Atlantic forest, its dry ground the campo's
    /// grass that is straw in the dry season, its ridges bare quartzite, its banks red earth.
    #[test]
    fn the_three_places_are_covered_as_their_land_is() {
        let cat = Catalogue::standard();
        let cover = |name: &str| cat.covering(cat.place(name).unwrap());
        let (orn, coal, op) = (cover("Örnsköldsvik"), cover("Coalbrookdale"), cover("Ouro Preto"));
        let g = |c: &[Covering; 6], site: Site, cover: Cover| c[site.index()].green[cover.index()];
        let r = |c: &[Covering; 6], site: Site, cover: Cover| c[site.index()].rest[cover.index()];
        // the High Coast
        assert!(g(&orn, Site::Fresh, Cover::Moss) > 0.5, "{:?}", orn[Site::Fresh.index()]);
        assert!(g(&orn, Site::Rock, Cover::Rock) > 0.5 && g(&orn, Site::Dry, Cover::Heath) > 0.3, "{:?} {:?}", orn[0], orn[1]);
        assert!(g(&orn, Site::Wet, Cover::Mire) > 0.5 && g(&orn, Site::Wet, Cover::Fen) < 0.2, "{:?}", orn[Site::Wet.index()]);
        assert!(r(&orn, Site::Fresh, Cover::DryGrass) < 0.02, "its grass rests for the cold, not for drought");
        // the Severn
        assert!(g(&coal, Site::Fresh, Cover::Woodland) > 0.5 && coal[Site::Fresh.index()].woods > 0.5, "{:?}", coal[Site::Fresh.index()]);
        assert!(g(&coal, Site::Rock, Cover::Rock) < 0.5 && g(&coal, Site::Rock, Cover::Meadow) > 0.1, "{:?}", coal[0]);
        assert!(g(&coal, Site::Wet, Cover::Fen) > 0.4, "{:?}", coal[Site::Wet.index()]);
        assert!(coal[Site::Fresh.index()].flowers[0] > 0.5 && coal[Site::Moist.index()].flowers[0] > 0.5 && coal[Site::Rock.index()].flowers[0] == 0.0);
        // Ouro Preto
        assert!(g(&op, Site::Moist, Cover::Forest) > 0.4, "{:?}", op[Site::Moist.index()]);
        assert!(g(&op, Site::Dry, Cover::DryGrass) > 0.3 && r(&op, Site::Dry, Cover::DryGrass) > g(&op, Site::Dry, Cover::DryGrass) - 0.05, "{:?}", op[1]);
        assert!(r(&op, Site::Dry, Cover::Meadow) < 0.1, "its grass rests for drought: straw");
        assert!(g(&op, Site::Rock, Cover::Rock) > 0.5, "{:?}", op[0]);
        assert!(g(&op, Site::Shore, Cover::EarthRed) > 0.1, "{:?}", op[Site::Shore.index()]);
        // its one flower, the sempre-vivas, on its open dry ground and not in its wet
        let flowers: Vec<_> = op.iter().map(|c| c.flowers).collect();
        assert!(op[Site::Dry.index()].flowers[0] > 0.0 && op[Site::Wet.index()].flowers[0] == 0.0, "{flowers:?}");
        assert!(op.iter().all(|c| c.flowers[1..].iter().all(|&f| f == 0.0)), "the sempre-vivas alone at Ouro Preto: {flowers:?}");
        let high_coast = cat.flowers_of(cat.place("Örnsköldsvik").unwrap());
        assert!(!high_coast.iter().any(|(f, _)| f.name == "bluebells"), "the bluebell is the Atlantic edge of Europe's");
        // and the land of biomes' own places: the ice sheet ice, the hot desert bare pale earth
        let ice = cover("Summit Camp");
        assert!(g(&ice, Site::Fresh, Cover::Ice) > 0.95);
        let desert = cover("Cairo");
        assert!(g(&desert, Site::Fresh, Cover::EarthPale) > 0.5, "{:?}", desert[Site::Fresh.index()]);
        let tundra = cover("Utqiagvik");
        assert!(g(&tundra, Site::Fresh, Cover::Tundra) + g(&tundra, Site::Fresh, Cover::Heath) > 0.5, "{:?}", tundra[Site::Fresh.index()]);
    }

    /// A reed bed's and a salt marsh's own colours (Considering 8 of Lexi's lists of 14 December
    /// 2026): on every kind of ground at every place, the reeds' and the cattails' share of its
    /// slots is its reed bed, and the glassworts' its glassworts', the same as it grows and as it
    /// rests (to a float's last bit, each set of covers summed to one on its own), as much of the open ground as there is (`bed`); and none where none of them stands.
    /// The Tarim's reed marsh is still mostly fen, a quarter reed bed and a little glasswort, where
    /// it was all fen; the High Coast's mires keep their mire.
    #[test]
    fn the_reeds_and_the_glassworts_lie_in_beds_of_their_own() {
        let cat = Catalogue::standard();
        for place in &cat.places {
            let c = place.climate();
            for (&site, cover) in Site::ALL.iter().zip(cat.covering(place)) {
                let mut beds = [0.0f32; COVERS];
                for (p, s) in cat.plants.iter().zip(cat.shares_on(&c, site)) {
                    if let Some(b) = bed(p.form) {
                        beds[b.index()] += s;
                    }
                }
                for b in [Cover::Reeds, Cover::Glasswort] {
                    let (g, r, of) = (cover.green[b.index()], cover.rest[b.index()], beds[b.index()]);
                    assert!((g - r).abs() < 1e-5 && g <= of + 1e-5 && (of > 0.0 || g == 0.0), "{} {site:?} {b:?}: {g} {r} of {of}", place.name);
                }
            }
        }
        let cover = |name: &str| cat.covering(cat.place(name).unwrap());
        let tarim = cover("Tarim")[Site::Wet.index()].clone();
        let g = |cover: Cover| tarim.green[cover.index()];
        assert!(g(Cover::Fen) > 0.5 && g(Cover::Reeds) > 0.15 && g(Cover::Glasswort) > 0.02, "{tarim:?}");
        let orn = cover("Örnsköldsvik")[Site::Wet.index()].clone();
        assert!(orn.green[Cover::Mire.index()] > 0.4 && orn.green[Cover::Reeds.index()] > 0.1, "{orn:?}");
    }

    /// A place's year has its flowers of the seasons (the missing biota's seventh, 12 December
    /// 2026): of the catalogue's that live there, the best suited of each season's role (Next 1 of
    /// Lexi's lists, 13 December) and then the first of the rest, three in all, each in its own
    /// weeks. A flower of the woods' floor carpets as much of a kind of ground as the trees stand
    /// on, and one of the open ground as much as is open grass, so that Coalbrookdale's oak wood
    /// has more of its wood anemones than of its oxeye daisies, and Hustai's open steppe all its
    /// pasqueflowers' share; and a flower whose weeks run from the higher temperature to the lower
    /// comes out as the months cool, in the late summer. A flower says two temperatures, and grows
    /// in the woods, in the open, or all over.
    #[test]
    fn a_place_s_year_has_its_flowers_of_the_seasons() {
        let cat = Catalogue::standard();
        assert_eq!(FLOWER_ROLES.map(|r| ROLES[r].name), ["spring flower", "summer flower", "late flower"]);
        let names = |p: &Place| cat.flowers_of(p).iter().map(|(f, _)| f.name.as_str()).collect::<Vec<_>>();
        let place = |name: &str| cat.place(name).unwrap();
        let (coal, hustai, pitt) = (place("Coalbrookdale"), place("Hustai"), place("Pittsburgh"));
        // the best of the spring's, the bluebells as well suited as the wood anemones and before
        // them, and of the summer's, the oxeye daisies before the buttercups; none of the late
        // summer's, so of the rest the first, the wood anemones, and a fourth that suits
        // Coalbrookdale fully, the buttercups (round 152), and not the corn poppies, as well
        // suited but after them; in the catalogue's order
        assert_eq!(names(coal), ["bluebells", "wood anemones", "oxeye daisies", "meadow buttercups"]);
        // the fireweed, the late summer's, though the pasqueflowers and the buttercups come first,
        // and of the two the pasqueflowers, the first
        assert_eq!(names(place("Örnsköldsvik")), ["wood anemones", "pasqueflowers", "oxeye daisies", "fireweed"]);
        assert_eq!(names(hustai), ["stellera", "pasqueflowers"]);
        // the black-eyed Susans the summer's since round 151, and the asters after the goldenrods
        // in the autumn, the fourth since round 152
        assert_eq!(names(pitt), ["trilliums", "goldenrods", "asters", "black-eyed Susans"]);
        let fresh = |p: &Place| cat.covering(p)[Site::Fresh.index()].flowers;
        let ([bluebells, anemones, daisies, _], dry) = (fresh(coal), cat.covering(hustai)[Site::Dry.index()].flowers);
        // (the bluebells all over the fresh ground, the anemones on as much of it as the trees
        // stand on and the daisies on as much as is open, each its row's share of it)
        assert!((bluebells - 0.85).abs() < 1e-4 && anemones > 0.4 && daisies < anemones && anemones / 0.8 + daisies / 0.65 <= 1.0 + 1e-4, "{:?}", fresh(coal));
        assert!(dry[1] > 0.5, "the steppe's dry ground, open: {dry:?}");
        // the late summer's, out as the months cool from 28 to 10 °C, from as warm as its warmest
        // month is anywhere and so from the top of its year (round 145): Pittsburgh's goldenrods
        // from late July into the autumn, and not before
        let goldenrods = &cat.flowers_of(pitt)[1].0;
        assert!(pitt.shows(goldenrods.blooms, day(7, 10.0), 0.0) < 0.05 && pitt.shows(goldenrods.blooms, day(8, 1.0), 0.0) > 0.5 && pitt.shows(goldenrods.blooms, day(9, 20.0), 0.0) > 0.5 && pitt.shows(goldenrods.blooms, day(5, 15.0), 0.0) == 0.0);
        // a flower that says one temperature twice, or where it grows wrongly, is refused
        let row = |extra: &str| format!("{STANDARD}\n[[flower]]\nname = \"x\"\nlineage = \"saxifrages\"\nsites = {{ fresh = 0.5 }}\nrealms = [\"europe\"]\n{extra}");
        assert!(Catalogue::read(&row("blooms = [12, 12]\n")).unwrap_err().contains("two temperatures"));
        assert!(Catalogue::read(&row("blooms = [12, 14]\nin = \"anywhere\"\n")).is_err());
        assert!(Catalogue::read(&row("blooms = [14, 8]\nin = \"open\"\n")).is_ok());
        // one may come out as the rains come, but is not out all through them, half the year
        assert_eq!(Catalogue::read(&row("blooms = \"as the rains come\"\n")).unwrap().flowers.last().unwrap().blooms, Blooms::RainsCome);
        let wrong = Catalogue::read(&row("blooms = \"in the rains\"\n")).unwrap_err();
        assert!(wrong.contains("say two temperatures (blooms = [from, to]), the two it is out across the warmest weeks between (blooms = { warm = 12, cool = 11 }), or \"as the rains come\""), "{wrong}");
    }

    /// A flower of the ground that goes by the months' warmth is out only as far as its ground has
    /// the water to grow in (`Place::flower_on`, `Place::water_on`): one out as the months warm
    /// through 12 to 17 °C is out at Cape Town on the 1st of September, at the end of its wet
    /// winter, and not at Johannesburg, as warm then and at the end of its dry one; the Tarim's
    /// luobuma is out in June on the moist ground its river waters, and would not be on the
    /// desert's fresh ground, though its months are the same; and Astrakhan's harmal, whose roots
    /// are deep, is out on its dry ground in its June's drought, and would not be with a meadow
    /// flower's shallow ones.
    #[test]
    fn a_flower_of_the_warmth_is_out_where_its_ground_has_the_water() {
        let cat = Catalogue::standard();
        let station = |name: &str| cat.stations.iter().find(|s| s.name == name).unwrap_or_else(|| panic!("no station {name}"));
        let (cape, joburg, spring) = (station("Cape Town"), station("Johannesburg"), Blooms::Warmth([12.0, 17.0]));
        let sep = day(9, 1.0);
        assert!(cape.shows(spring, sep, 0.0) > 0.5 && joburg.shows(spring, sep, 0.0) > 0.5, "both as warm: {} {}", cape.shows(spring, sep, 0.0), joburg.shows(spring, sep, 0.0));
        assert!(cape.flower_on(spring, false, Site::Fresh, sep, 0.0) > 0.5, "Cape Town's {}", cape.flower_on(spring, false, Site::Fresh, sep, 0.0));
        assert!(joburg.flower_on(spring, false, Site::Fresh, sep, 0.0) < 0.05, "Johannesburg's {}", joburg.flower_on(spring, false, Site::Fresh, sep, 0.0));
        let tarim = cat.place("Tarim").unwrap();
        let luobuma = cat.flowers.iter().find(|f| f.name == "luobuma").unwrap();
        let june = day(6, 20.0);
        assert!(tarim.flower_on(luobuma.blooms, luobuma.deep, Site::Moist, june, 0.0) > 0.5 && tarim.flower_on(luobuma.blooms, luobuma.deep, Site::Fresh, june, 0.0) < 0.05);
        let astrakhan = land(&cat, "Astrakhan");
        let harmal = flower_named(&cat, "harmal");
        let (deep, shallow) = (astrakhan.flower_on(harmal.blooms, true, Site::Dry, day(6, 1.0), 0.0), astrakhan.flower_on(harmal.blooms, false, Site::Dry, day(6, 1.0), 0.0));
        assert!(harmal.deep && deep > 0.5 && shallow < 0.1, "Astrakhan's harmal, deep {deep}, shallow {shallow}");
    }

    /// The south's and the tropics' flowers (Considering 4 of Lexi's lists) come out in their own
    /// weeks where they live, as GBIF's records of them have them, and nowhere their ground is
    /// dry then: the Cape's daisies and bulbs at Cape Town from August into October, at the end
    /// of its wet winter, and never at Johannesburg, whose months warm as the Cape's do in its
    /// dry one; the everlastings at Perth and Mildura in September and October, and not at
    /// Ballarat; the slipperworts at Punta Arenas from November; and the savanna's flowers of the
    /// rains at the Serengeti, Voi and Tadoba as the rains come.
    #[test]
    fn the_south_s_and_the_tropics_flowers_come_out_in_their_own_weeks() {
        let cat = Catalogue::standard();
        let at = |name: &str| land(&cat, name);
        let flower = |name: &str| flower_named(&cat, name);
        let when = half_months_out;
        for (f, p, out, most) in [
            ("Cape daisies", "Cape Town", &["16 8", "1 9", "16 9"][..], 6),
            ("Cape bulbs", "Cape Town", &["16 8", "1 9", "16 9"], 6),
            ("everlastings", "Perth", &["1 9", "16 9", "1 10"], 6),
            ("slipperworts", "Punta Arenas", &["16 11", "1 12", "16 12"], 6),
            ("morning glories", "Serengeti", &["16 11", "1 12", "1 3"], 6),
            ("morning glories", "Tadoba", &["16 6", "1 7"], 6),
        ] {
            let (fl, pl) = (flower(f), at(p));
            let w = when(fl, pl);
            assert!(cat.flowers_of(pl).iter().any(|(g, _)| g.name == f), "{f} lives at {p}");
            assert!(out.iter().all(|d| w.contains(&d.to_string())) && w.len() <= most, "{f} at {p} out on {w:?}");
        }
        // the Highveld's and the Karoo's months suit the Cape's, but their ground is dry as they warm
        for (f, p) in [("Cape daisies", "Johannesburg"), ("Cape bulbs", "Johannesburg"), ("Cape daisies", "Kimberley"), ("Cape bulbs", "Kimberley")] {
            assert_eq!(when(flower(f), at(p)), Vec::<String>::new(), "{f} at {p}");
        }
        for (f, p) in [("everlastings", "Ballarat"), ("everlastings", "Darwin"), ("morning glories", "Sundarbans"), ("morning glories", "Manaus"), ("slipperworts", "Valdivia"), ("Cape daisies", "Voi")] {
            assert!(!cat.flowers_of(at(p)).iter().any(|(g, _)| g.name == f), "{f} at {p}");
        }
    }

    /// The flowers of the savanna, the steppes and the deserts (the second of the missing biota
    /// surveyed again, 14 December 2026) live where GBIF's records of them are and come out in
    /// the weeks those records have: the fireball lilies and the crinums on Africa's savanna as
    /// its rains come, the crinums at Darwin in its wet season's start too; harmal from
    /// Marrakech's April to the Tarim's June, and the sea lavenders as the Tarim's and Kashgar's
    /// summer ends; the globemallows on the plains about Denver and Santa Fe in May and June, and
    /// the rabbitbrush there in September and October; the desert marigold at Phoenix in March
    /// and April; and the mulla-mullas in the spring of Australia's dry inland. Those of the dry
    /// lands are deep-rooted, and are out on the dry ground of their weeks as on any other. None
    /// where its months or its water are not its own: harmal not in Doñana's wetter months, nor
    /// the globemallows in Sacramento's mild winter, nor the crinums in Perth's cool one.
    #[test]
    fn the_savanna_s_the_steppes_and_the_deserts_flowers_come_out_in_their_own_weeks() {
        let cat = Catalogue::standard();
        let at = |name: &str| land(&cat, name);
        let flower = |name: &str| flower_named(&cat, name);
        for (f, p, out, most) in [
            ("fireball lilies", "Serengeti", &["16 11", "1 12", "16 2", "1 3"][..], 6),
            ("fireball lilies", "Bamako", &["16 6", "1 7", "16 7"], 6),
            ("crinum lilies", "Bamako", &["16 6", "1 7", "16 7"], 6),
            ("crinum lilies", "Darwin", &["16 11", "1 12", "16 12"], 6),
            ("harmal", "Marrakech", &["16 4", "1 5", "16 5"], 6),
            ("harmal", "Tarim", &["1 5", "16 5", "1 6"], 6),
            ("sea lavenders", "Kashgar", &["1 9", "16 9"], 6),
            ("globemallows", "Denver", &["16 5", "1 6", "16 6"], 6),
            ("globemallows", "Santa Fe", &["16 5", "1 6"], 6),
            ("rabbitbrush", "Denver", &["16 9", "1 10"], 6),
            ("rabbitbrush", "Santa Fe", &["1 9", "16 9", "1 10"], 6),
            ("desert marigold", "Phoenix", &["1 3", "16 3", "1 4", "16 4"], 6),
            ("mulla-mullas", "Mildura", &["1 10", "16 10"], 6),
            ("mulla-mullas", "Alice Springs", &["1 9"], 6),
        ] {
            let (fl, pl) = (flower(f), at(p));
            let w = half_months_out(fl, pl);
            assert!(cat.flowers_of(pl).iter().any(|(g, _)| g.name == f), "{f} lives at {p}");
            assert!(out.iter().all(|d| w.contains(&d.to_string())) && w.len() <= most, "{f} at {p} out on {w:?}");
        }
        // Madrid's harmal out in June, though since round 151 not of the three it shows, the
        // autumn bulbs its late summer's
        let (harmal, madrid) = (flower("harmal"), at("Madrid"));
        let w = half_months_out(harmal, madrid);
        assert!(harmal.suits_place(madrid) > 0.5 && !cat.flowers_of(madrid).iter().any(|(g, _)| g.name == "harmal") && ["1 6", "16 6"].iter().all(|d| w.contains(&d.to_string())), "harmal at Madrid out on {w:?}");
        // the dry lands' are deep-rooted: out on their dry ground in their weeks as on any other
        for (f, p, d) in [("harmal", "Tarim", day(5, 16.0)), ("globemallows", "Santa Fe", day(6, 1.0)), ("desert marigold", "Phoenix", day(4, 1.0)), ("mulla-mullas", "Mildura", day(10, 16.0))] {
            let (fl, pl) = (flower(f), at(p));
            assert!(fl.deep && pl.flower_on(fl.blooms, fl.deep, Site::Dry, d, 0.0) > 0.5, "{f} on {p}'s dry ground");
        }
        for (f, p) in [("harmal", "Doñana"), ("globemallows", "Sacramento"), ("crinum lilies", "Perth"), ("fireball lilies", "Nagpur"), ("mulla-mullas", "Ballarat"), ("mulla-mullas", "Darwin")] {
            assert!(!cat.flowers_of(at(p)).iter().any(|(g, _)| g.name == f), "{f} at {p}");
        }
    }

    /// The north's flowers of the seasons (Next 1 of Lexi's lists of 13 December 2026) live where
    /// iNaturalist's records of them in flower are, and come out in the weeks those records have
    /// (each a fortnight about them): the wood anemones in Europe's woods from Coalbrookdale's
    /// March to the High Coast's May; the trilliums in North America's and Japan's in April and
    /// May; the pasqueflowers on the steppe from Denver's April to Hustai's May; the steppe tulips
    /// at Astrakhan in April; the California poppies in California's spring; the oxeye daisies in
    /// Europe's early summer and the meadow buttercups in Siberia's; the corn poppies in the
    /// Mediterranean's spring; the fireweed across the boreal forest's warmest weeks, July and
    /// August (`Place::across`); and the goldenrods and the asters as the months cool, from
    /// Quebec's August to Atlanta's October. None where its part of the world or
    /// its months are not its own: the wood anemones not in North America's woods, nor on
    /// Hustai's steppe; the tulips not on Hustai's either, whose summer is cooler than theirs; the
    /// California poppies not at Seattle, whose summer is not dry enough; the fireweed not at
    /// Coalbrookdale, whose winter is mild, nor at Pittsburgh, whose summer is hot.
    #[test]
    fn the_north_s_flowers_of_the_seasons_come_out_in_their_own_weeks() {
        let cat = Catalogue::standard();
        for (f, p, out, most) in [
            ("wood anemones", "Coalbrookdale", &["16 3", "1 4", "16 4"][..], 5),
            ("wood anemones", "Örnsköldsvik", &["1 5", "16 5"], 4),
            ("trilliums", "Pittsburgh", &["16 4", "1 5"], 4),
            ("trilliums", "Atlanta", &["1 3", "16 3"], 5),
            ("trilliums", "Sapporo", &["16 5"], 4),
            ("pasqueflowers", "Hustai", &["1 5", "16 5"], 4),
            ("pasqueflowers", "Denver", &["16 4", "1 5"], 5),
            ("steppe tulips", "Astrakhan", &["1 4", "16 4"], 3),
            ("California poppies", "Sacramento", &["16 3", "1 4", "16 4"], 6),
            ("oxeye daisies", "Coalbrookdale", &["1 6", "16 6"], 5),
            ("oxeye daisies", "Uppsala", &["16 6"], 4),
            ("meadow buttercups", "Irkutsk", &["1 6"], 4),
            ("corn poppies", "Doñana", &["1 4", "16 4"], 6),
            ("corn poppies", "Madrid", &["1 5", "16 5"], 5),
            ("fireweed", "Örnsköldsvik", &["1 7", "16 7", "1 8", "16 8"], 6),
            ("fireweed", "Fairbanks", &["1 7", "16 7"], 6),
            ("goldenrods", "Pittsburgh", &["1 9", "16 9"], 6),
            ("goldenrods", "Atlanta", &["16 9", "1 10"], 8),
            // a fourth since round 152, as well suited as the black-eyed Susans, which since round
            // 151 take the third where the goldenrods or the fireweed are the late summer's
            ("goldenrods", "Quebec City", &["16 8", "1 9"], 6),
            ("asters", "Pittsburgh", &["16 9", "1 10"], 5),
            ("asters", "Atlanta", &["16 10", "1 11"], 5),
        ] {
            let pl = land(&cat, p);
            let w = half_months_out(flower_named(&cat, f), pl);
            assert!(cat.flowers_of(pl).iter().any(|(g, _)| g.name == f), "{f} lives at {p}");
            assert!(out.iter().all(|d| w.contains(&d.to_string())) && w.len() <= most, "{f} at {p} out on {w:?}");
        }
        let not = [("wood anemones", "Pittsburgh"), ("wood anemones", "Hustai"), ("steppe tulips", "Hustai"), ("California poppies", "Seattle"), ("fireweed", "Coalbrookdale"), ("fireweed", "Pittsburgh")];
        for (f, p) in not {
            assert_eq!(flower_named(&cat, f).suits_place(land(&cat, p)), 0.0, "{f} at {p}");
        }
    }

    /// The rows the rounds left out (Considering 1 of Lexi's lists of 14 December 2026, asked in
    /// her 165th note), each where GBIF's records of it are: North America's summer flowers, the
    /// black-eyed Susans of the East from June into September and the lupines of the West from
    /// Sacramento's March to Fairbanks's June, and Japan's and China's, the day lilies, from
    /// Shanghai's May to Sapporo's August; the Mediterranean's autumn bulbs in September and
    /// October and the Cape's March lilies from February into April, as the months cool before
    /// the rains, out of their bulbs' water on the dry ground as on any other. The cattails of the
    /// north's fens and the bulrushes of the south's, on the wet ground alone and a tenth of it;
    /// Hanoi's clump bamboos in its hollows and by its water, the Amazon's guadua on its banks,
    /// the Atlantic forest's melastomes under Ouro Preto's trees, and Bamako's bushwillows on its
    /// stony ground and its plain, bare through the late dry season but for a sixth of them. None
    /// where its part of the world or its months are not its own.
    #[test]
    fn the_rows_the_rounds_left_out_live_where_their_records_are() {
        let cat = Catalogue::standard();
        for (f, p, out, most) in [
            ("black-eyed Susans", "Pittsburgh", &["1 6", "16 6", "1 7", "16 7", "1 8", "16 8", "1 9"][..], 8),
            ("black-eyed Susans", "Quebec City", &["1 7", "16 7", "1 8"], 5),
            ("lupines", "Sacramento", &["16 3", "1 4", "16 4"], 5),
            ("lupines", "Seattle", &["16 5", "1 6"], 4),
            ("lupines", "Fairbanks", &["1 6", "16 6"], 4),
            ("day lilies", "Tokyo", &["1 6", "16 6", "1 7"], 5),
            ("day lilies", "Sapporo", &["16 7", "1 8"], 3),
            ("day lilies", "Shanghai", &["16 5", "1 6"], 4),
            ("autumn bulbs", "Madrid", &["1 9", "16 9"], 4),
            ("autumn bulbs", "Doñana", &["1 9", "16 9", "1 10"], 6),
            ("autumn bulbs", "Rome", &["1 9", "16 9", "1 10"], 5),
            ("March lilies", "Cape Town", &["16 2", "1 3", "16 3"], 5),
        ] {
            let pl = land(&cat, p);
            let w = half_months_out(flower_named(&cat, f), pl);
            assert!(cat.flowers_of(pl).iter().any(|(g, _)| g.name == f), "{f} lives at {p}");
            assert!(out.iter().all(|d| w.contains(&d.to_string())) && w.len() <= most, "{f} at {p} out on {w:?}");
        }
        // out of their bulbs' water, however dry the ground as the months cool
        for (f, p, d) in [("autumn bulbs", "Madrid", day(9, 16.0)), ("March lilies", "Cape Town", day(3, 1.0))] {
            let (fl, pl) = (flower_named(&cat, f), land(&cat, p));
            assert!(fl.deep && pl.flower_on(fl.blooms, fl.deep, Site::Dry, d, 0.0) > 0.5, "{f} on {p}'s dry ground");
        }
        // the Cape's own at Cape Town, the gardens' morning glories gone wild there left out
        let names = |p: &str| cat.flowers_of(land(&cat, p)).iter().map(|(f, _)| f.name.as_str()).collect::<Vec<_>>();
        assert_eq!(names("Cape Town"), ["Cape daisies", "Cape bulbs", "March lilies"]);
        for (f, p) in [("black-eyed Susans", "Coalbrookdale"), ("lupines", "Pittsburgh"), ("day lilies", "Hanoi"), ("autumn bulbs", "Coalbrookdale"), ("autumn bulbs", "Marrakech"), ("March lilies", "Kimberley"), ("March lilies", "Johannesburg"), ("morning glories", "Cape Town")] {
            assert_eq!(flower_named(&cat, f).suits_place(land(&cat, p)), 0.0, "{f} at {p}");
        }
        let role = |lineage: &str| ROLES[cat.lineages.iter().find(|l| l.name == lineage).unwrap_or_else(|| panic!("no lineage {lineage}")).role];
        for (lineage, r) in [("coneflowers", "summer flower"), ("lupines", "summer flower"), ("day lilies", "summer flower"), ("autumn crocuses", "late flower"), ("belladonna lilies", "late flower")] {
            assert_eq!(role(lineage).name, r, "{lineage}");
        }
        // the cattails and the bulrushes on the wet ground alone, a tenth of it, of the north's
        // fens and the south's; none where the summer is too cool for them, nor in the wet
        // tropics, nor in the desert without its river's marshes
        let row = |name: &str| cat.plants.iter().position(|p| p.name == name).unwrap_or_else(|| panic!("no plant {name}"));
        for (name, places) in [("cattails", &["Uppsala", "Coalbrookdale", "Pittsburgh", "Fairbanks", "Tokyo", "Doñana", "Tarim"][..]), ("bulrushes", &["Ballarat", "Christchurch", "Cape Town"])] {
            for p in places {
                let c = land(&cat, p).climate();
                let wet = cat.shares_on(&c, Site::Wet)[row(name)];
                assert!(kept_on(&cat, p, name) == [Site::Wet] && (0.07..0.11).contains(&wet), "{name} at {p}: {wet} of the wet ground, kept on {:?}", kept_on(&cat, p, name));
            }
        }
        for p in ["Svalbard", "Churchill", "Manaus", "Singapore", "Cairo"] {
            assert!(kept_on(&cat, p, "cattails").is_empty() && kept_on(&cat, p, "bulrushes").is_empty(), "{p}");
        }
        assert!(["cattails", "bulrushes"].iter().all(|&n| cat.lineages[cat.plants[row(n)].lineage].name == "cattails" && cat.plants[row(n)].form == Form::Cattail));
        assert!(role("cattails").name == "cattail" && role("cattails").kind == Kind::Low);
        // Hanoi's clump bamboos in its hollows, on its ordinary ground and by its water; the
        // guadua on the Amazon's banks alone, and not on the Atlantic forest's; its melastomes
        // under Ouro Preto's trees, of the shade's own, and not under the Amazon's
        for (name, p, sites) in [
            ("clump bamboos", "Hanoi", &[Site::Fresh, Site::Moist, Site::Shore][..]),
            ("guadua", "Manaus", &[Site::Shore]),
            ("melastomes of the Atlantic forest", "Ouro Preto", &[Site::Dry, Site::Fresh, Site::Moist]),
        ] {
            let kept = kept_on(&cat, p, name);
            assert!(sites.iter().all(|s| kept.contains(s)), "{name} at {p} kept on {kept:?}");
        }
        assert!(kept_on(&cat, "Manaus", "guadua") == [Site::Shore] && kept_on(&cat, "Ouro Preto", "guadua").is_empty() && kept_on(&cat, "Manaus", "clump bamboos").is_empty());
        assert!(kept_on(&cat, "Manaus", "melastomes of the Atlantic forest").is_empty() && cat.plants[row("melastomes of the Atlantic forest")].grows_in == Grows::InShade);
        assert_eq!(role("american bamboos").name, "bamboo");
        // Bamako's bushwillows on its rock, its dry ground, its plain and some in its hollows, not
        // on its wet ground nor its banks; bare from the end of November, a sixth of them in leaf
        // through the dry season, and out in the middle of May, before the rains (`Plant::ahead`,
        // round 156), where without it they came out with them at the end of July, and as bare as
        // before from the end of November; of the savanna's shrubs, beside its acacias
        let kept = kept_on(&cat, "Bamako", "bushwillows");
        assert_eq!(kept, [Site::Rock, Site::Dry, Site::Fresh, Site::Moist]);
        let bush = &cat.plants[row("bushwillows")];
        assert!(bush.evergreen == 0.15 && bush.own() == OwnYear { roots: 300.0, ahead: 75.0 });
        let year = |own: OwnYear| land(&cat, "Bamako").leaves_of(own).most().expect("its dry season bares its bush");
        let (ahead, with_the_rains) = (year(bush.own()), year(bush.roots.into()));
        let leafy = |y: &Leafing, d: f32| isostate_gen::trees::in_leaf(y.island_phase(d), 0);
        for (m, d, now, then) in [(10, 15.0, true, true), (12, 15.0, false, false), (4, 15.0, false, false), (5, 1.0, false, false), (5, 20.0, true, false), (7, 1.0, true, false), (8, 20.0, true, true)] {
            assert_eq!((leafy(&ahead, day(m, d)), leafy(&with_the_rains, day(m, d))), (now, then), "on {d} {m}");
        }
        let same = |a: f32, b: f32| (a - b).abs() < 1e-4;
        assert!(same(ahead.turn, with_the_rains.turn) && same(ahead.gold, with_the_rains.gold) && same(ahead.bare, with_the_rains.bare) && ahead.out < with_the_rains.out, "{ahead:?} {with_the_rains:?}");
        assert!(role("bushwillows").name == "savanna shrub" && role("bushwillows").kind == Kind::Low);
        assert!(kept_on(&cat, "Serengeti", "bushwillows").is_empty() && kept_on(&cat, "Voi", "bushwillows").is_empty());
    }

    /// A flower out across the warmest weeks (`Blooms::Across`, Considering 5 of Lexi's lists of 14
    /// December 2026) is out from as the months warm through its first temperature to as they cool
    /// through its second, all through the top of the year: the fireweed at the High Coast from the
    /// middle of June to the end of August, where as the months cooled from the warmest weeks
    /// (`[24, 11]`, as it was) it was out only from the middle of July. A fortnight either side of
    /// the top of the year it is out, where a flower out as the months warm through the same is out
    /// only before it, and one out as they cool only after it; it is out later at either end on
    /// land four degrees colder; none where each month is as warm as the next (Manaus's months
    /// made level), and only some where they swing less than a degree and a half either way
    /// (Manaus's own, 0.9: `SWING`); and a row says it as `{ warm, cool }`, with both and nothing
    /// else.
    #[test]
    fn a_flower_out_across_the_warmest_weeks_is_out_all_through_them() {
        let cat = Catalogue::standard();
        let fireweed = flower_named(&cat, "fireweed");
        assert_eq!(fireweed.blooms, Blooms::Across([12.0, 11.0]));
        let hc = cat.place("Örnsköldsvik").unwrap();
        let w = half_months_out(fireweed, hc);
        assert!(["16 6", "1 7", "16 7", "1 8", "16 8"].iter().all(|d| w.contains(&d.to_string())) && !w.contains(&"1 6".to_string()) && !w.contains(&"16 9".to_string()), "the fireweed out on {w:?}");
        let was = Flower { blooms: Blooms::Warmth([24.0, 11.0]), ..fireweed.clone() };
        let w = half_months_out(&was, hc);
        assert!(!w.contains(&"1 7".to_string()) && w.contains(&"1 8".to_string()), "as it was, out on {w:?}");
        // a fortnight before and after the top of the year, the day its curve is the warmest
        let top = (0..365).map(|d| d as f32 / 365.0).max_by(|a, b| hc.temperature_at(*a).total_cmp(&hc.temperature_at(*b))).unwrap();
        let (before, after) = (top - 14.0 / 365.0, top + 14.0 / 365.0);
        let out = |b: Blooms| [hc.shows(b, before, 0.0), hc.shows(b, after, 0.0)];
        let ([a0, a1], [w0, w1], [c0, c1]) = (out(Blooms::Across([12.0, 11.0])), out(Blooms::Warmth([12.0, 20.0])), out(Blooms::Warmth([20.0, 11.0])));
        assert!(a0 > 0.9 && a1 > 0.9, "out either side of the top of the year: {a0} {a1}");
        assert!(w0 > 0.9 && w1 < 0.1 && c0 < 0.1 && c1 > 0.9, "out as the months warm through the same only before it ({w0} {w1}), and as they cool only after it ({c0} {c1})");
        // its first and last days out, on its place's months and on land four degrees colder
        let days = |cold: f32| -> (usize, usize) {
            let out: Vec<usize> = (0..365).filter(|&d| hc.across([12.0, 11.0], day(1, 1.0 + d as f32), cold) > 0.5).collect();
            (out[0], out[out.len() - 1])
        };
        let ((a, b), (c, d)) = (days(0.0), days(4.0));
        assert!(c > a + 7 && d > b + 7, "later at either end on the colder land: from day {a} to {b}, and {c} to {d}");
        let manaus = cat.place("Manaus").unwrap();
        let level = Place { temperature: [28.0; 12], ..manaus.clone() };
        assert!((0..24).all(|h| level.across([20.0, 20.0], h as f32 / 24.0, 0.0) == 0.0), "none where each month is as warm as the next");
        assert!((0..24).all(|h| (0.3..0.4).contains(&manaus.across([20.0, 20.0], h as f32 / 24.0, 0.0))), "some where the year swings 0.9 °C either way");
        // the row's own words
        let row = |b: &str| Catalogue::read(&STANDARD.replace("blooms = { warm = 12, cool = 11 }", b));
        assert!(row("blooms = { warm = 12, cool = 11 }").is_ok());
        assert!(row("blooms = { warm = 12, cool = 11, peak = 14 }").is_err() && row("blooms = { warm = 12 }").is_err());
    }

    /// A flower or a plant that comes out as the rains come (`Blooms::RainsCome`) is out as its
    /// place's ground fills with the water to grow in (`Place::rains_come`): at the Serengeti with
    /// the short rains, from the middle of November, and the long rains, at the turn of February
    /// and March; at Tadoba with the monsoon, in late June; at Kimberley in the late summer, though
    /// the rain never fills its ground; at Rome as its autumn's rains fill it, slowly, from August
    /// into November; at Manaus as its drier months end, in November; out for no more than four
    /// months of the year; and never where the ground has the water the year round
    /// (Coalbrookdale, Pittsburgh, Örnsköldsvik) or never any (Cairo), nor in a desert's frozen
    /// winter, though its ground counts as wet then (the Tarim's). On land too cold to grow in,
    /// none.
    #[test]
    fn a_flower_of_the_rains_comes_out_as_they_come() {
        // (and as its own `water_on` would have it whatever its ground: with the water)
        let seren = Catalogue::standard().place("Serengeti").unwrap().clone();
        assert_eq!(seren.flower_on(Blooms::RainsCome, false, Site::Fresh, day(12, 1.0), 0.0), seren.shows(Blooms::RainsCome, day(12, 1.0), 0.0));
        let cat = Catalogue::standard();
        // each half-month it is out, by its first day ("1 12", "16 12")
        let when = |name: &str| -> Vec<String> {
            let p = cat.place(name).or_else(|| cat.stations.iter().find(|s| s.name == name)).unwrap_or_else(|| panic!("no place {name}"));
            (0..24).map(|h| (h / 2 + 1, if h % 2 == 0 { 1.0 } else { 16.0 })).filter(|&(m, d)| p.shows(Blooms::RainsCome, day(m, d), 0.0) > 0.4).map(|(m, d)| format!("{d} {m}")).collect()
        };
        for (name, out) in [("Serengeti", &["16 11", "1 12", "1 3"][..]), ("Tadoba", &["16 6", "1 7"]), ("Kimberley", &["1 3", "16 3"]), ("Rome", &["1 9", "1 10", "16 10"])] {
            let w = when(name);
            assert!(out.iter().all(|d| w.contains(&d.to_string())) && w.len() <= 8, "{name} out on {w:?}");
        }
        for name in ["Coalbrookdale", "Pittsburgh", "Örnsköldsvik", "Cairo", "Tarim"] {
            assert_eq!(when(name), Vec::<String>::new(), "{name}'s flowers of the rains");
        }
        let seren = cat.place("Serengeti").unwrap();
        assert!(seren.rains_come(day(12, 1.0), 0.0) > 0.9 && seren.rains_come(day(12, 1.0), 25.0) < 0.01, "out on land too cold to grow in");
    }

    /// A climate between two places' is covered between theirs: blending Coalbrookdale's months
    /// into Ouro Preto's a step at a time, no cover's share leaps, so that land whose conditions
    /// change across it changes its look gradually, with no border where one palette ends (the
    /// dry months counted by how far each is over or under Gaussen's line, `DRY_WIDTH`).
    #[test]
    fn a_climate_between_two_is_covered_between_them() {
        let cat = Catalogue::standard();
        let (a, b) = (cat.place("Coalbrookdale").unwrap(), cat.place("Ouro Preto").unwrap());
        let mix = |t: f32| Place {
            temperature: std::array::from_fn(|m| a.temperature[m] + (b.temperature[m] - a.temperature[m]) * t),
            rain: std::array::from_fn(|m| a.rain[m] + (b.rain[m] - a.rain[m]) * t),
            latitude: a.latitude + (b.latitude - a.latitude) * t,
            realm: None,
            ..a.clone()
        };
        // (fine steps, so that a share that changes steeply but smoothly is told from one that leaps)
        const STEPS: usize = 240;
        let mut last = cat.covering(&mix(0.0));
        let mut worst = (0.0f32, 0, String::new());
        for k in 1..=STEPS {
            let now = cat.covering(&mix(k as f32 / STEPS as f32));
            for (s, (x, y)) in last.iter().zip(now.iter()).enumerate() {
                for i in 0..COVERS {
                    let d = (x.green[i] - y.green[i]).abs().max((x.rest[i] - y.rest[i]).abs());
                    if d > worst.0 {
                        worst = (d, k, format!("{:?} {:?}", Site::ALL[s], Cover::ALL[i]));
                    }
                }
            }
            last = now;
        }
        assert!(worst.0 < 0.05, "a leap of {:.3} at step {} of {STEPS}: {}", worst.0, worst.1, worst.2);
    }

    /// The places and stations near each other in a region, their months blended a step at a time
    /// (Lexi, 9 December 2026: "how can we do a good job interpreting cities between our existing
    /// ones?"): the land between two that both grow something grows something all the way (no
    /// step's dry, fresh or moist ground under two fifths as thickly grown as the barer end's, where
    /// that end is grown a sixth or more), and no plant's share of it leaps from one fine step to
    /// the next. So that a climate the catalogue does not name, as the globe's are, is grown as the
    /// two it lies between are, and changes what grows on it gradually: Ballarat's woods go over
    /// to Mildura's mallee, the Cerrado's trees stand between Ouro Preto's forest and Brasília's,
    /// and Uppsala's oak is few where Coalbrookdale's is the most of the wood. (Santa Fe to Denver's
    /// plains and Flagstaff to Phoenix are bare between them as they are at an end.)
    #[test]
    fn the_land_between_two_places_grows_as_they_do() {
        let cat = Catalogue::standard();
        let named = |n: &str| cat.place(n).or_else(|| cat.stations.iter().find(|s| s.name == n)).unwrap_or_else(|| panic!("no {n}"));
        const SITES: [Site; 3] = [Site::Dry, Site::Fresh, Site::Moist];
        const STEPS: usize = 20;
        const FINE: usize = 500;
        let mut wrong = vec![];
        for (a, b) in [
            ("Örnsköldsvik", "Uppsala"), ("Uppsala", "Coalbrookdale"), ("Coalbrookdale", "Bordeaux"), ("London", "Bordeaux"),
            ("Madrid", "Doñana"), ("Madrid", "Rome"), ("Rome", "Doñana"), ("Doñana", "Marrakech"),
            ("Cairo", "Khartoum"), ("Yakutsk", "Irkutsk"),
            ("Hustai", "Ulaanbaatar"), ("Hustai", "Tarim"), ("Tarim", "Kashgar"), ("Kashgar", "Astrakhan"), ("Hustai", "Astrakhan"),
            ("Serengeti", "Voi"), ("Ouro Preto", "Brasília"),
            ("Ballarat", "Mildura"), ("Mildura", "Alice Springs"), ("Ballarat", "Perth"), ("Darwin", "Alice Springs"),
            ("Pittsburgh", "Quebec City"), ("Pittsburgh", "Atlanta"),
            ("Seattle", "Sacramento"), ("Sacramento", "Los Angeles"), ("Flagstaff", "Santa Fe"), ("Santa Fe", "Denver"),
            ("Flagstaff", "Phoenix"), ("Los Angeles", "Phoenix"),
            ("Fairbanks", "Yellowknife"), ("Yellowknife", "Churchill"), ("Churchill", "Goose Bay"), ("Fairbanks", "Utqiagvik"),
            ("Sapporo", "Tokyo"), ("Tokyo", "Shanghai"), ("Beijing", "Shanghai"),
            ("Santiago", "Valdivia"), ("Valdivia", "Punta Arenas"),
            ("Johannesburg", "Kimberley"), ("Christchurch", "Hokitika"),
        ] {
            let (pa, pb) = (named(a), named(b));
            let g = pa.region.unwrap_or_else(|| panic!("{a} names no region"));
            assert_eq!(pb.region, Some(g), "{a} and {b} are of one region");
            // their months blended, of their region and of none of their tides', rivers' or sands'
            let between = |t: f32| {
                let at = |x: &[f32; 12], y: &[f32; 12]| std::array::from_fn::<f32, 12, _>(|m| x[m] + (y[m] - x[m]) * t);
                let latitude = pa.latitude + (pb.latitude - pa.latitude) * t;
                Climate { realm: Some(g.realm()), region: Some(g), ..Climate::of(latitude, &at(&pa.temperature, &pb.temperature), &at(&pa.rain, &pb.rain)) }
            };
            for site in SITES {
                let grown = |t: f32| cat.shares_on(&between(t), site).iter().sum::<f32>();
                let ends = grown(0.0).min(grown(1.0));
                let (low, at) = (0..=STEPS).map(|k| (grown(k as f32 / STEPS as f32), k)).min_by(|x, y| x.0.total_cmp(&y.0)).unwrap();
                if ends >= 0.15 && low < 0.4 * ends {
                    wrong.push(format!("{a} to {b}, {}: {low:.2} grown at {at}/{STEPS}, the ends {ends:.2}", site.name()));
                }
                let mut last = cat.shares_on(&between(0.0), site);
                for k in 1..=FINE {
                    let now = cat.shares_on(&between(k as f32 / FINE as f32), site);
                    if let Some(i) = (0..now.len()).find(|&i| (now[i] - last[i]).abs() > 0.05) {
                        wrong.push(format!("{a} to {b}, {}: {} leaps {:.3} to {:.3} at {k}/{FINE}", site.name(), cat.plants[i].name, last[i], now[i]));
                        break;
                    }
                    last = now;
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// How a place looks through its year, at `YEAR_LOOKS` moments of it: its broadleaves (1 in
    /// summer's green, a half at their gold, nought bare, the last of their leaves going to
    /// nought: `Place::leafing`), each of the
    /// catalogue's plants drawn with its flowers or fruit (`Place::shows`) and each of its flowers of
    /// the ground (`Place::bloom`), its animals in their lean part or not (`Place::lean_at`), its
    /// open ground's green (`Place::water_year` as far as the month is warm enough) and its snow on
    /// level ground, as the ground's shader works them out (terrain.wesl `conditions_ground`).
    const YEAR_LOOKS: usize = 48;
    fn year_looks(cat: &Catalogue, place: &Place) -> Vec<(String, [f32; YEAR_LOOKS])> {
        let at = |p: usize| (p as f32 + 0.5) / YEAR_LOOKS as f32;
        let mut looks = vec![];
        let looked = |q: f32| {
            let q = q.rem_euclid(1.0);
            if !(0.19..0.84).contains(&q) { 0.0 } else if q < 0.66 { 1.0 } else if q < 0.78 { 1.0 - 0.5 * (q - 0.66) / 0.12 } else { 0.5 * (0.84 - q) / 0.06 }
        };
        // (a year too cold to leaf in is bare the year round; where its year has a second low,
        // so many of its trees by the year from that as it counts for: `Leaves::tree`)
        let in_leaf = 0.45;
        let leaves = place.leaves();
        looks.push(("the broadleaves".to_string(), std::array::from_fn(|p| match &leaves {
            Leaves::Year(years) => years.iter().map(|&(y, share)| looked(y.map_or(in_leaf, |y| y.island_phase(at(p)))) * share).sum(),
            Leaves::Evergreen => looked(in_leaf),
            Leaves::Bare => 0.0,
        })));
        for plant in cat.plants.iter() {
            if let Some(b) = plant.blooms {
                looks.push((format!("{} in flower", plant.name), std::array::from_fn(|p| place.shows(b, at(p), 0.0))));
            }
        }
        for f in cat.flowers.iter() {
            looks.push((format!("{} in flower", f.name), std::array::from_fn(|p| place.shows(f.blooms, at(p), 0.0))));
        }
        looks.push(("the animals' lean part".to_string(), std::array::from_fn(|p| place.lean_at(at(p)) as u8 as f32)));
        let water = place.water_year();
        looks.push(("the open ground's green".to_string(), std::array::from_fn(|p| year_at(&water, at(p)) * warm_enough(place.temperature_at(at(p))))));
        looks.push(("the snow".to_string(), std::array::from_fn(|p| place.snow_at(at(p), 0.0))));
        looks
    }

    /// The year between two places, their months blended a step at a time (Pink 3, Lexi, 9
    /// December 2026: "work on fixing areas between biomes to be smooth (use a continuous year
    /// rather than numbered months)"): how the land looks through its year changes as gradually
    /// as its months, between places of one region and between biomes alike. No step of the
    /// broadleaves, a flower, the animals' seasons, the open ground's green or the snow changes
    /// how it looks through the year by more than `LEAP`: the mean over the year of how far each
    /// moment changes, or the moment either side of it, whichever is the less (a day on which
    /// something starts, moved a little by a step, moves over one of the moments looked at, and
    /// changes it wholly). A step that changes it more is split (`SPLIT`), and leaps where one of
    /// its parts still does: where the months change fast, as at a desert's edge, what they do
    /// changes fast too, and as gradually. Each place's own flags (its tides, its waters' rise, its hardpan and its
    /// shaded slopes) are Pink 4's, and are left out. Where the land between has a year with two
    /// lows about as low as each other, as between Darwin's one dry season and Tadoba's, its
    /// broadleaves go so many by a year from each low as each is low (`year_of`), and change as
    /// gradually as the rest; where they had one year, from the one low or the other, and went
    /// over to the other at a step (the seventy-first round's `TWO_LOWS`).
    #[test]
    fn the_year_between_two_places_changes_as_they_do() {
        let cat = Catalogue::standard();
        let named = |n: &str| cat.place(n).or_else(|| cat.stations.iter().find(|s| s.name == n)).unwrap_or_else(|| panic!("no {n}"));
        const FINE: usize = 400;
        const SPLIT: usize = 16;
        // (one moment of the 48 changing wholly is 0.021: the first day of a dry season, as the
        // land starts to have one)
        const LEAP: f32 = 0.03;
        let mut wrong = vec![];
        for (a, b) in [
            // of one region, as the plants' test
            ("Örnsköldsvik", "Uppsala"), ("Uppsala", "Coalbrookdale"), ("Coalbrookdale", "Bordeaux"), ("London", "Bordeaux"),
            ("Madrid", "Doñana"), ("Madrid", "Rome"), ("Rome", "Doñana"), ("Doñana", "Marrakech"),
            ("Cairo", "Khartoum"), ("Yakutsk", "Irkutsk"),
            ("Hustai", "Ulaanbaatar"), ("Hustai", "Tarim"), ("Tarim", "Kashgar"), ("Kashgar", "Astrakhan"), ("Hustai", "Astrakhan"),
            ("Serengeti", "Voi"), ("Ouro Preto", "Brasília"),
            ("Ballarat", "Mildura"), ("Mildura", "Alice Springs"), ("Ballarat", "Perth"), ("Darwin", "Alice Springs"),
            ("Pittsburgh", "Quebec City"), ("Pittsburgh", "Atlanta"),
            ("Seattle", "Sacramento"), ("Sacramento", "Los Angeles"), ("Flagstaff", "Santa Fe"), ("Santa Fe", "Denver"),
            ("Flagstaff", "Phoenix"), ("Los Angeles", "Phoenix"),
            ("Fairbanks", "Yellowknife"), ("Yellowknife", "Churchill"), ("Churchill", "Goose Bay"), ("Fairbanks", "Utqiagvik"),
            ("Sapporo", "Tokyo"), ("Tokyo", "Shanghai"), ("Beijing", "Shanghai"),
            ("Santiago", "Valdivia"), ("Valdivia", "Punta Arenas"),
            ("Johannesburg", "Kimberley"), ("Christchurch", "Hokitika"),
            ("Tadoba", "Nagpur"),
            // between biomes
            ("Svalbard", "Örnsköldsvik"), ("Utqiagvik", "Yakutsk"), ("Örnsköldsvik", "Coalbrookdale"), ("Coalbrookdale", "Doñana"),
            ("Rome", "Marrakech"), ("Doñana", "Cairo"), ("Hustai", "Coalbrookdale"), ("Astrakhan", "Tarim"),
            ("Manaus", "Ouro Preto"), ("Manaus", "Brasília"), ("Singapore", "Bamako"), ("Manaus", "Serengeti"),
            ("Sundarbans", "Tadoba"), ("Tadoba", "Hanoi"), ("Tadoba", "Serengeti"), ("Shanghai", "Hanoi"), ("Beijing", "Hanoi"),
            ("Atlanta", "Guatemala City"), ("Pittsburgh", "Ballarat"), ("Ouro Preto", "Johannesburg"), ("Darwin", "Tadoba"),
            ("Cairo", "Bamako"), ("Alice Springs", "Ballarat"), ("Summit Camp", "Svalbard"), ("Yakutsk", "Ulaanbaatar"),
        ] {
            let (pa, pb) = (named(a), named(b));
            let between = |t: f32| between(pa, pb, t);
            let near = |x: &[f32; YEAR_LOOKS], y: &[f32; YEAR_LOOKS]| (0..YEAR_LOOKS).map(|p| [YEAR_LOOKS - 1, 0, 1].iter().map(|s| (x[p] - y[(p + s) % YEAR_LOOKS]).abs()).fold(f32::MAX, f32::min)).sum::<f32>();
            let change = |x: &[f32; YEAR_LOOKS], y: &[f32; YEAR_LOOKS]| near(x, y).max(near(y, x)) / YEAR_LOOKS as f32;
            let mut last = year_looks(cat, &between(0.0));
            let mut worst: Vec<(f32, usize)> = vec![(0.0, 0); last.len()];
            for k in 1..=FINE {
                let now = year_looks(cat, &between(k as f32 / FINE as f32));
                let steep: Vec<usize> = (0..now.len()).filter(|&i| change(&last[i].1, &now[i].1) > LEAP).collect();
                let mut most = vec![0.0f32; now.len()];
                if steep.is_empty() {
                    (0..now.len()).for_each(|i| most[i] = change(&last[i].1, &now[i].1));
                } else {
                    // (split the step, and take its parts' changes)
                    let mut before = last.clone();
                    for s in 1..=SPLIT {
                        let part = year_looks(cat, &between((k - 1) as f32 / FINE as f32 + s as f32 / (FINE * SPLIT) as f32));
                        (0..now.len()).for_each(|i| most[i] = most[i].max(change(&before[i].1, &part[i].1)));
                        before = part;
                    }
                }
                for (i, &d) in most.iter().enumerate() {
                    if d > worst[i].0 {
                        worst[i] = (d, k);
                    }
                }
                last = now;
            }
            for (i, &(d, k)) in worst.iter().enumerate() {
                if d > LEAP {
                    wrong.push(format!("{a} to {b}: {} leaps {d:.3} at {k}/{FINE}", last[i].0));
                }
            }
        }
        assert!(wrong.is_empty(), "{} leaps: {wrong:#?}", wrong.len());
    }

    /// The stations between the places (Lexi, 9 December 2026: "how can we do a good job
    /// interpreting cities between our existing ones?"), each of a land whose plants are known,
    /// grow the most of what grows there: Uppsala's spruce on its fresh ground and its pine on
    /// its dry, Bordeaux's oak, Madrid's holm oak, Marrakech's argan, Khartoum's thorn scrub (the
    /// saltbush and creosote's row of the deserts' edges), Voi's acacia, Irkutsk's pine, the
    /// Cerrado's trees at Brasília and Mildura's mallee.
    #[test]
    fn a_station_between_the_places_grows_what_grows_there() {
        let cat = Catalogue::standard();
        for (name, site, most) in [
            ("Uppsala", Site::Fresh, "spruce"),
            ("Uppsala", Site::Dry, "pine"),
            ("Bordeaux", Site::Fresh, "oak"),
            ("Madrid", Site::Fresh, "olive and holm oak"),
            ("Marrakech", Site::Dry, "argan and thuya"),
            ("Khartoum", Site::Dry, "saltbush and creosote"),
            ("Voi", Site::Fresh, "acacia"),
            ("Irkutsk", Site::Dry, "pine"),
            ("Brasília", Site::Dry, "pequi and pau-terra"),
            ("Brasília", Site::Fresh, "pequi and pau-terra"),
            ("Mildura", Site::Dry, "mallee"),
        ] {
            let station = cat.stations.iter().find(|s| s.name == name).unwrap_or_else(|| panic!("no station {name}"));
            let shares = cat.shares_on(&station.climate(), site);
            let i = (0..shares.len()).max_by(|&a, &b| shares[a].total_cmp(&shares[b])).unwrap();
            assert_eq!(cat.plants[i].name, most, "{name}, {}: {shares:?}", site.name());
        }
    }

    /// A place or a station of the catalogue, by its name.
    fn land<'a>(cat: &'a Catalogue, name: &str) -> &'a Place {
        cat.place(name).or_else(|| cat.stations.iter().find(|s| s.name == name)).unwrap_or_else(|| panic!("no place or station {name}"))
    }

    /// A flower of the catalogue, by its name.
    fn flower_named<'a>(cat: &'a Catalogue, name: &str) -> &'a Flower {
        cat.flowers.iter().find(|f| f.name == name).unwrap_or_else(|| panic!("no flower {name}"))
    }

    /// Each half-month a flower is out over a place's fresh ground, by its first day ("1 9",
    /// "16 9").
    fn half_months_out(f: &Flower, p: &Place) -> Vec<String> {
        (0..24).map(|h| (h / 2 + 1, if h % 2 == 0 { 1.0 } else { 16.0 })).filter(|&(m, d)| p.flower_on(f.blooms, f.deep, Site::Fresh, day(m, d), 0.0) > 0.4).map(|(m, d)| format!("{d} {m}")).collect()
    }

    /// The animals at a place or a station: those more than half suited to it.
    fn animals_at<'a>(cat: &'a Catalogue, name: &str) -> Vec<&'a str> {
        animals_of(cat, land(cat, name))
    }

    /// The plants at a place or a station: those more than half suited to its months.
    fn plants_at<'a>(cat: &'a Catalogue, name: &str) -> Vec<&'a str> {
        let c = land(cat, name).climate();
        cat.plants.iter().filter(|p| p.suits(&c) > 0.5).map(|p| p.name.as_str()).collect()
    }

    /// The kinds of ground a plant is kept on at a place, where it is drawn: on slots of its own
    /// (`Catalogue::common_plants`), or, of the woods' floor, under the trees (`under_kept_on`).
    fn kept_on(cat: &Catalogue, name: &str, plant: &str) -> Vec<Site> {
        let row = cat.plants.iter().position(|p| p.name == plant).unwrap_or_else(|| panic!("no plant {plant}"));
        let c = land(cat, name).climate();
        let under = cat.plants[row].grows_in.under();
        Site::ALL.into_iter().filter(|&s| if under { cat.under_kept_on(&c, s)[row] > 0.0 } else { cat.common_plants(&c, s)[row] }).collect()
    }

    /// Each land of `lands` has, of what `at` finds living there, every one of its first list and
    /// none of its second: where each living thing keeps to its own lands.
    fn keeps<'a>(at: impl Fn(&str) -> Vec<&'a str>, lands: &[(&str, &[&str], &[&str])]) {
        for &(name, has, not) in lands {
            let here = at(name);
            for a in has {
                assert!(here.iter().any(|h| h == a), "{a} at {name}: {here:?}");
            }
            for a in not {
                assert!(!here.iter().any(|h| h == a), "no {a} at {name}: {here:?}");
            }
        }
    }

    /// The large grazers of the cold and the dry (the second of the missing biota's list; Lexi, 11
    /// December 2026: "start adding"), each kept by its own land and not by its neighbour's: the
    /// bison on the plains and in the boreal north, not in Europe's wetter forest, which is the
    /// wisent's at Białowieża, and the wisent at none of Europe's other towns, whose winters are
    /// too mild or summers too short; the musk ox on the tundra and not on the forest's edge at
    /// Churchill; the guanaco on the steppe and in the matorral, not in Valdivia's rain forest;
    /// the camels on the deserts' edges, the Bactrian in the cold and the dromedary in the hot,
    /// neither at the other's.
    #[test]
    fn the_large_grazers_keep_to_their_own_lands() {
        let cat = Catalogue::standard();
        let at = |name: &str| animals_at(&cat, name);
        keeps(&at, &[
            ("Denver", &["bison"][..], &["wisent", "musk ox"][..]),
            ("Yellowknife", &["bison"], &["musk ox"]),
            ("Białowieża", &["wisent"], &["bison"]),
            ("London", &[], &["wisent"]),
            ("Coalbrookdale", &[], &["wisent"]),
            ("Uppsala", &[], &["wisent"]),
            ("Utqiagvik", &["musk ox"], &["bison"]),
            ("Churchill", &[], &["musk ox"]),
            ("Punta Arenas", &["guanaco"], &[]),
            ("Santiago", &["guanaco"], &[]),
            ("Valdivia", &[], &["guanaco"]),
            ("Kashgar", &["bactrian camel"], &["dromedary"]),
            ("Astrakhan", &["bactrian camel"], &["dromedary"]),
            ("Khartoum", &["dromedary"], &["bactrian camel"]),
            ("Alice Springs", &["dromedary"], &[]),
        ]);
    }

    /// The big hunters of the north (the third of the missing biota's list), each kept by its own
    /// land: the grey wolf over the whole north, the tundra wolf on the American Arctic's and
    /// Siberia's tundra, neither on Svalbard, never reached, nor in the Americas' south or India,
    /// whose wolves are others; the brown bear
    /// in the north's forests and mountains and in the West, California's grizzly at Los Angeles,
    /// not in the East, on Honshu or on the high Arctic's coasts; the American black bear in North
    /// America's forests, not in the desert or by Los Angeles, whose were brought in 1933; the
    /// puma from the Rockies and the East to Patagonia, not in the long winters of the North; the
    /// sloth bear, of their lineage now, India's alone. Hunters are few: the wolf, the brown bear
    /// and the puma would be fewer than `SCARCE` on the best of any land, so no place keeps them;
    /// the black bear is kept, at Pittsburgh.
    #[test]
    fn the_big_hunters_keep_to_their_own_lands() {
        let cat = Catalogue::standard();
        let at = |name: &str| animals_at(&cat, name);
        keeps(&at, &[
            ("Örnsköldsvik", &["grey wolf", "brown bear"][..], &["black bear", "puma"][..]),
            ("Yakutsk", &["grey wolf", "brown bear"], &["black bear"]),
            ("Fairbanks", &["grey wolf", "brown bear", "black bear"], &["puma"]),
            ("Churchill", &["grey wolf", "brown bear", "black bear"], &["puma"]),
            ("Utqiagvik", &["tundra wolf"], &["grey wolf", "brown bear", "black bear"]),
            ("Svalbard", &[], &["grey wolf", "tundra wolf", "brown bear"]),
            ("Pittsburgh", &["grey wolf", "black bear", "puma"], &["brown bear"]),
            ("Denver", &["grey wolf", "brown bear", "black bear", "puma"], &[]),
            ("Los Angeles", &["brown bear", "puma"], &["black bear", "grey wolf"]),
            ("Phoenix", &["puma"], &["grey wolf", "brown bear", "black bear"]),
            ("Sapporo", &["grey wolf", "brown bear"], &[]),
            ("Tokyo", &["grey wolf"], &["brown bear"]),
            ("Rome", &["grey wolf", "brown bear"], &[]),
            ("Tarim", &[], &["grey wolf", "brown bear"]),
            ("Nagpur", &["sloth bear"], &["grey wolf", "brown bear"]),
            ("Manaus", &["puma"], &["grey wolf"]),
            ("Punta Arenas", &["puma"], &["grey wolf", "brown bear"]),
        ]);
        let animal = |name: &str| cat.animals.iter().find(|a| a.name == name).unwrap_or_else(|| panic!("no animal {name}"));
        for name in ["grey wolf", "tundra wolf", "brown bear", "puma"] {
            assert!(animal(name).density < SCARCE, "{name}");
        }
        assert!(animal("black bear").density > 2.0 * SCARCE);
        let bears = cat.lineages.iter().position(|l| l.name == "bears").unwrap();
        assert!(["brown bear", "black bear", "sloth bear"].iter().all(|&n| animal(n).lineage == bears));
    }

    /// The hares and lemmings of the north (the fourth of the missing biota; Lexi, 11 December
    /// 2026: "start adding <3") keep to their own lands: the mountain hare to the boreal forest and
    /// the uplands from the High Coast to Yakutsk and Hokkaido, not to England's mild lowlands, the
    /// brown hare's; the brown hare to Europe's farmland and the Volga's steppe, not to Sweden,
    /// where it was let go only in the nineteenth century, nor to Iberia and Italy, the Iberian
    /// hare's; the snowshoe hare to North America's boreal and mountain forests, not to the
    /// plains' and the south's summers; the arctic hare and the lemmings to the American tundra
    /// and Hudson Bay's shore, not to the forest; and none of them to Svalbard, which has neither
    /// hare nor lemming. Each is many enough to be kept where it lives (`SCARCE`), and the
    /// lemmings are of one lineage and the four hares of the Cape hare's.
    #[test]
    fn the_hares_and_lemmings_keep_to_their_own_lands() {
        let cat = Catalogue::standard();
        let at = |name: &str| animals_at(&cat, name);
        let lemmings = ["brown lemming", "norway lemming", "collared lemming"];
        let hares = ["mountain hare", "arctic hare", "snowshoe hare", "brown hare"];
        keeps(&at, &[
            ("Örnsköldsvik", &["mountain hare"][..], &["brown hare", "brown lemming", "norway lemming"][..]),
            ("Uppsala", &["mountain hare"], &["brown hare"]),
            ("Białowieża", &["mountain hare", "brown hare"], &[]),
            ("Coalbrookdale", &["brown hare", "rabbit"], &["mountain hare"]),
            ("London", &["brown hare"], &["mountain hare"]),
            ("Yakutsk", &["mountain hare"], &["brown lemming", "collared lemming"]),
            ("Sapporo", &["mountain hare"], &[]),
            ("Beijing", &[], &["mountain hare"]),
            ("Astrakhan", &["brown hare"], &["tolai hare"]),
            ("Hustai", &["tolai hare"], &["mountain hare", "brown hare"]),
            ("Doñana", &["iberian hare"], &["brown hare"]),
            ("Rome", &["iberian hare"], &["brown hare"]),
            ("Utqiagvik", &["brown lemming", "collared lemming"], &["snowshoe hare", "mountain hare"]),
            ("Churchill", &["arctic hare", "snowshoe hare", "brown lemming", "collared lemming"], &[]),
            ("Fairbanks", &["snowshoe hare"], &["arctic hare", "brown lemming", "collared lemming"]),
            ("Quebec City", &["snowshoe hare"], &["arctic hare"]),
            ("Seattle", &["snowshoe hare"], &[]),
            ("Pittsburgh", &[], &["snowshoe hare"]),
            ("Denver", &[], &["snowshoe hare"]),
        ]);
        for name in ["Svalbard", "Summit Camp"] {
            let here = at(name);
            assert!(hares.iter().chain(&lemmings).all(|a| !here.contains(a)), "{name}: {here:?}");
        }
        let animal = |name: &str| cat.animals.iter().find(|a| a.name == name).unwrap_or_else(|| panic!("no animal {name}"));
        assert!(hares.iter().chain(&lemmings).all(|&n| animal(n).density > 2.0 * SCARCE));
        let lineage = |name: &str| cat.lineages.iter().position(|l| l.name == name).unwrap();
        assert!(lemmings.iter().all(|&n| animal(n).lineage == lineage("lemmings")));
        assert!(hares.iter().all(|&n| animal(n).lineage == animal("cape hare").lineage));
    }

    /// The big birds of the open ground (the tenth of the missing biota; Lexi, 13 December 2026:
    /// "1, 2, and 4") keep to their own lands: the common crane to the north's mires in summer,
    /// from the High Coast to Yakutsk, not to England, and since round 155 to France's and
    /// Iberia's fields and marshes in their coldest months alone, where it only winters
    /// (`Animal::visits`); the sandhill crane to the American north's, not to Pittsburgh's or
    /// Atlanta's summers, and to California's in its coldest months, where it winters; the
    /// sarus crane to India's plains, not to the Sundarbans' tides or Hanoi; the brolga to
    /// Ballarat's and Darwin's wetlands, not to Perth's drier year; the demoiselle crane to the
    /// Mongolian and Caspian steppe, not to Baikal's forest; the crowned crane, the marabou and
    /// the kori bustard to the Serengeti, the crane not to Voi's dry year nor the marabou to the
    /// highveld's winter nor to Cape Town's; the white stork to Europe's south and east and not to
    /// Uppsala, gone in the winter where it is cold and the year round where it is mild, as at
    /// Doñana, where it nests at the high water, and to the African plains in the rains, gone in
    /// their dry season; the lesser adjutant and the
    /// red junglefowl to the Sundarbans' tides, which the peafowl keeps off; the great bustard to
    /// Iberia's plains and the North China Plain, not to Europe's wetter west, to Kashgar's
    /// drier year, to Marrakech's mild winter nor to Hustai's cold one; the rheas to the pampas and the Patagonian steppe, not to Ouro Preto, Manaus or
    /// Santiago; the emu to all Australia; the wild turkey to the East's woods and the West's
    /// mountains, not to California or Seattle, where it was let go; the pheasant from England
    /// and Uppsala to the Tarim and Beijing, not to the High Coast's short summers nor to the New
    /// World. Each is many enough to be kept where it lives (`SCARCE`); each family is a lineage,
    /// and a role of its own (`ROLES`), but the ratites, the ostriches' with the rheas' and the
    /// emus'.
    #[test]
    fn the_big_birds_keep_to_their_own_lands() {
        let cat = Catalogue::standard();
        let at = |name: &str| animals_at(&cat, name);
        keeps(&at, &[
            ("Örnsköldsvik", &["common crane"][..], &["white stork", "pheasant"][..]),
            ("Uppsala", &["common crane", "pheasant"], &["white stork"]),
            ("Białowieża", &["common crane", "white stork", "pheasant"], &["great bustard"]),
            ("Coalbrookdale", &["pheasant"], &["common crane", "white stork"]),
            ("Bordeaux", &["white stork", "pheasant", "common crane"], &["great bustard"]),
            ("Madrid", &["white stork", "great bustard", "common crane"], &[]),
            ("Doñana", &["white stork", "great bustard", "common crane"], &[]),
            ("Marrakech", &["white stork"], &["great bustard", "pheasant", "common crane"]),
            ("Rome", &["white stork", "pheasant", "common crane"], &[]),
            ("London", &["pheasant"], &["great bustard", "common crane"]),
            ("Yakutsk", &["common crane"], &["pheasant"]),
            ("Irkutsk", &["common crane"], &["demoiselle crane"]),
            ("Hustai", &["demoiselle crane"], &["common crane", "great bustard", "pheasant"]),
            ("Astrakhan", &["demoiselle crane", "pheasant"], &["white stork"]),
            ("Tarim", &["pheasant"], &["white stork"]),
            ("Beijing", &["great bustard", "pheasant"], &["red junglefowl"]),
            ("Tokyo", &["pheasant"], &["red junglefowl", "great bustard"]),
            ("Fairbanks", &["sandhill crane"], &["wild turkey"]),
            ("Churchill", &["sandhill crane"], &[]),
            ("Utqiagvik", &["sandhill crane"], &[]),
            ("Quebec City", &["sandhill crane", "wild turkey"], &["pheasant"]),
            ("Pittsburgh", &["wild turkey"], &["sandhill crane", "pheasant"]),
            ("Atlanta", &["wild turkey"], &["sandhill crane"]),
            ("Sacramento", &["sandhill crane"], &["wild turkey", "pheasant"]),
            ("Seattle", &[], &["wild turkey", "pheasant"]),
            ("Denver", &["wild turkey"], &["sandhill crane", "pheasant"]),
            ("Nagpur", &["sarus crane", "peafowl", "red junglefowl", "lesser adjutant"], &[]),
            ("Tadoba", &["sarus crane", "peafowl"], &[]),
            ("Sundarbans", &["lesser adjutant", "red junglefowl"], &["sarus crane", "peafowl"]),
            ("Hanoi", &["red junglefowl"], &["sarus crane", "lesser adjutant", "peafowl"]),
            ("Singapore", &["lesser adjutant", "red junglefowl"], &[]),
            ("Serengeti", &["ostrich", "grey crowned crane", "white stork", "marabou", "kori bustard"], &[]),
            ("Voi", &["white stork", "marabou", "kori bustard"], &["grey crowned crane"]),
            ("Johannesburg", &["grey crowned crane", "white stork", "kori bustard"], &["marabou"]),
            ("Cape Town", &[], &["marabou"]),
            ("Kimberley", &["white stork", "kori bustard"], &["grey crowned crane", "marabou"]),
            ("Bamako", &["marabou"], &["white stork"]),
            ("Ballarat", &["brolga", "emu"], &["australian bustard"]),
            ("Darwin", &["brolga", "australian bustard", "emu"], &[]),
            ("Perth", &["australian bustard", "emu"], &["brolga"]),
            ("Alice Springs", &["australian bustard", "emu"], &["brolga"]),
            ("Buenos Aires", &["greater rhea"], &["lesser rhea"]),
            ("Brasília", &["greater rhea", "jabiru"], &[]),
            ("Ouro Preto", &[], &["greater rhea", "jabiru"]),
            ("Manaus", &[], &["greater rhea", "jabiru"]),
            ("Guatemala City", &[], &["jabiru"]),
            ("Punta Arenas", &["lesser rhea"], &["greater rhea"]),
            ("Santiago", &[], &["greater rhea", "lesser rhea"]),
            ("Cairo", &["houbara"], &[]),
            ("Kashgar", &["houbara", "pheasant"], &["demoiselle crane", "great bustard"]),
            ("Khartoum", &[], &["houbara"]),
            ("Los Angeles", &[], &["peafowl"]),
        ]);
        let rows = |name: &str| cat.animals.iter().filter(|a| a.name == name).collect::<Vec<_>>();
        // the breeders of the north and of the steppe are gone in its winter (the cranes' winters
        // are rows of their own, `a_visitor_is_there_in_the_coldest_months`); the white stork out
        // of Europe's cold lands in their winter, in its mild ones the year round, and out of
        // Africa in its dry season
        for name in ["common crane", "sandhill crane", "demoiselle crane"] {
            assert_eq!(rows(name)[0].winter, [0.0; 6], "{name}");
        }
        let storks = rows("white stork");
        assert!(storks.len() == 3, "{}", storks.len());
        assert!(storks.iter().any(|a| a.winter == [0.0; 6] && a.dry.is_none()));
        assert!(storks.iter().any(|a| a.winter == a.summer && a.winter != [0.0; 6] && a.dry.is_none()));
        assert!(storks.iter().any(|a| a.dry == Some([0.0; 6])));
        let lineage = |name: &str| cat.lineages.iter().position(|l| l.name == name).unwrap_or_else(|| panic!("no lineage {name}"));
        let families: [(&str, &str, &[&str]); 7] = [
            ("cranes", "crane", &["common crane", "sandhill crane", "sarus crane", "brolga", "demoiselle crane", "grey crowned crane"]),
            ("storks", "stork", &["white stork", "marabou", "lesser adjutant", "jabiru"]),
            ("bustards", "bustard", &["great bustard", "kori bustard", "australian bustard", "houbara"]),
            ("rheas", "ratite", &["greater rhea", "lesser rhea"]),
            ("emus", "ratite", &["emu"]),
            ("turkeys", "fowl", &["wild turkey"]),
            ("pheasants", "fowl", &["pheasant", "peafowl", "red junglefowl"]),
        ];
        for (family, role, names) in families {
            assert_eq!(ROLES[cat.lineages[lineage(family)].role].name, role, "{family}");
            for &name in names {
                assert!(!rows(name).is_empty() && rows(name).iter().all(|a| a.lineage == lineage(family) && a.density > 1.5 * SCARCE), "{name}");
            }
        }
        assert_eq!(ROLES[cat.lineages[lineage("ostriches")].role].name, "ratite");
        // drawn as their kin
        for (name, kin) in [("brolga", "sarus crane"), ("lesser adjutant", "marabou"), ("australian bustard", "kori bustard")] {
            assert_eq!(rows(name)[0].form, rows(kin)[0].form, "{name}");
        }
    }

    /// The geese of the lakes and the fields (the third of the missing biota; Lexi, 14 December
    /// 2026: "Start on Considering 7 then do 1, 2, and 3 of the missing biota") keep to their own
    /// lands: the greylag to Europe's north and middle and to the Volga's delta, thinly to
    /// Mongolia's, and not to the Mediterranean's or China's, where it only winters, nor to the
    /// cold deserts' dry years; the Canada goose to North America and to Britain, Sweden and New
    /// Zealand, where it was let go, the year round where the winter is mild and gone in it from
    /// the north's, not to Phoenix's summer or the tundra's; and the swan goose to Mongolia's, not
    /// to Beijing's or Shanghai's, where it only passes and winters.
    #[test]
    fn the_geese_keep_to_their_own_lands() {
        let cat = Catalogue::standard();
        let at = |name: &str| animals_at(&cat, name);
        keeps(&at, &[
            ("Uppsala", &["greylag goose", "canada goose"][..], &["swan goose"][..]),
            ("Örnsköldsvik", &["greylag goose", "canada goose"], &[]),
            ("Białowieża", &["greylag goose"], &[]),
            ("London", &["greylag goose", "canada goose"], &[]),
            ("Coalbrookdale", &["greylag goose", "canada goose"], &[]),
            ("Bordeaux", &["greylag goose", "canada goose"], &[]),
            ("Doñana", &[], &["greylag goose", "canada goose"]),
            ("Madrid", &[], &["greylag goose"]),
            ("Rome", &[], &["greylag goose"]),
            ("Astrakhan", &["greylag goose"], &["swan goose"]),
            ("Hustai", &["swan goose"], &["canada goose"]),
            ("Ulaanbaatar", &["swan goose"], &[]),
            ("Kashgar", &[], &["greylag goose", "swan goose"]),
            ("Tarim", &[], &["greylag goose", "swan goose"]),
            ("Irkutsk", &[], &["greylag goose", "swan goose"]),
            ("Yakutsk", &[], &["greylag goose"]),
            ("Beijing", &[], &["greylag goose", "swan goose"]),
            ("Shanghai", &[], &["swan goose"]),
            ("Tokyo", &[], &["swan goose", "canada goose"]),
            ("Pittsburgh", &["canada goose"], &["greylag goose", "swan goose"]),
            ("Quebec City", &["canada goose"], &[]),
            ("Atlanta", &["canada goose"], &[]),
            ("Denver", &["canada goose"], &[]),
            ("Santa Fe", &["canada goose"], &[]),
            ("Flagstaff", &["canada goose"], &[]),
            ("Sacramento", &["canada goose"], &["greylag goose", "swan goose"]),
            ("Seattle", &["canada goose"], &[]),
            ("Los Angeles", &["canada goose"], &["greylag goose", "swan goose"]),
            ("Phoenix", &[], &["canada goose"]),
            ("Fairbanks", &["canada goose"], &[]),
            ("Yellowknife", &["canada goose"], &[]),
            ("Churchill", &["canada goose"], &[]),
            ("Goose Bay", &["canada goose"], &[]),
            ("Utqiagvik", &[], &["canada goose"]),
            ("Christchurch", &["canada goose"], &["greylag goose"]),
            ("Hokitika", &["canada goose"], &[]),
            ("Buenos Aires", &[], &["greylag goose"]),
            ("Johannesburg", &[], &["greylag goose"]),
            ("Svalbard", &[], &["greylag goose", "canada goose"]),
        ]);
        let rows = |name: &str| cat.animals.iter().filter(|a| a.name == name).collect::<Vec<_>>();
        // the greylag and the swan goose gone in the winter; the Canada goose kept in it where it
        // is mild and gone from the north, the two rows meeting at Uppsala's and Białowieża's
        for name in ["greylag goose", "swan goose"] {
            assert!(rows(name).len() == 1 && rows(name)[0].winter == [0.0; 6], "{name}");
        }
        let canada = rows("canada goose");
        assert!(canada.len() == 2, "{}", canada.len());
        assert!(canada.iter().any(|a| a.winter == a.summer && a.winter_group[1] > a.group[1]));
        assert!(canada.iter().any(|a| a.winter == [0.0; 6]));
        let uppsala = land(&cat, "Uppsala");
        let both: f32 = canada.iter().map(|a| a.suits_place(uppsala)).sum();
        assert!((both - 1.0).abs() < 0.05 && canada.iter().all(|a| a.suits_place(uppsala) > 0.2), "{both}");
        let geese = cat.lineages.iter().position(|l| l.name == "geese").expect("no geese");
        for (name, form) in [("greylag goose", isostate_gen::fauna::Form::Greylag), ("canada goose", isostate_gen::fauna::Form::CanadaGoose), ("swan goose", isostate_gen::fauna::Form::SwanGoose)] {
            assert!(rows(name).iter().all(|a| a.lineage == geese && a.form == form && a.grazes && a.young == Some(0.75) && a.density > 1.5 * SCARCE), "{name}");
        }
    }

    /// The grouse of the northern woods and the two cranes (round 163; Lexi, 17 December 2026:
    /// "Do Next 4, 2 and every Considering other than 1", Next 4 the fourth to the sixth of the
    /// missing biota) keep to their own lands: the capercaillie to Scandinavia's and Russia's old
    /// woods to Baikal, the black-billed capercaillie east of it, not both at Irkutsk, and neither
    /// to Britain or France; the black grouse to the cool summers from Wales to Yakutsk, not to
    /// London's or Bordeaux's warmth; the hazel grouse from Poland to Hokkaido and Mongolia's
    /// woods, not to Beijing's summer or Britain; the ruffed grouse to North America's east and
    /// north and to Seattle's wet side of the mountains, not to the West's dry pines or Atlanta's
    /// summer, nor to Yellowknife's and Churchill's cold; the spruce grouse to the boreal forest,
    /// not to Pittsburgh; the red-crowned crane to Hokkaido's months, not to Beijing's, Tokyo's or
    /// Shanghai's, where it only passes and winters; the blue crane to South Africa's. All of
    /// them of lineages the catalogue had, the grouse the ptarmigans', its name kept.
    #[test]
    fn the_grouse_and_the_two_cranes_keep_to_their_own_lands() {
        let cat = Catalogue::standard();
        let at = |name: &str| animals_at(&cat, name);
        let old_world = ["capercaillie", "black-billed capercaillie", "black grouse", "hazel grouse"];
        let new_world = ["ruffed grouse", "spruce grouse"];
        keeps(&at, &[
            ("Uppsala", &["capercaillie", "black grouse", "hazel grouse"][..], &["black-billed capercaillie", "ruffed grouse", "spruce grouse"][..]),
            ("Örnsköldsvik", &["capercaillie", "black grouse", "hazel grouse"], &[]),
            ("Białowieża", &["capercaillie", "black grouse", "hazel grouse"], &[]),
            ("Coalbrookdale", &["black grouse"], &["capercaillie", "hazel grouse"]),
            ("London", &[], &old_world),
            ("Bordeaux", &[], &old_world),
            ("Madrid", &[], &old_world),
            ("Rome", &[], &old_world),
            ("Irkutsk", &["capercaillie", "black grouse", "hazel grouse"], &["black-billed capercaillie"]),
            ("Yakutsk", &["black-billed capercaillie", "black grouse", "hazel grouse"], &["capercaillie"]),
            ("Ulaanbaatar", &["black-billed capercaillie", "hazel grouse"], &["capercaillie"]),
            ("Hustai", &["black-billed capercaillie", "hazel grouse"], &["capercaillie"]),
            ("Sapporo", &["hazel grouse", "red-crowned crane"], &["capercaillie", "black grouse"]),
            ("Beijing", &[], &["hazel grouse", "red-crowned crane"]),
            ("Tokyo", &[], &["hazel grouse", "red-crowned crane"]),
            ("Shanghai", &[], &["red-crowned crane"]),
            ("Svalbard", &[], &old_world),
            ("Quebec City", &["ruffed grouse", "spruce grouse"], &old_world),
            ("Pittsburgh", &["ruffed grouse"], &["spruce grouse"]),
            ("Fairbanks", &["ruffed grouse", "spruce grouse"], &[]),
            ("Goose Bay", &["ruffed grouse", "spruce grouse"], &[]),
            ("Yellowknife", &["spruce grouse"], &["ruffed grouse"]),
            ("Churchill", &["spruce grouse"], &["ruffed grouse"]),
            ("Seattle", &["ruffed grouse"], &["spruce grouse"]),
            ("Flagstaff", &[], &["ruffed grouse"]),
            ("Denver", &[], &["ruffed grouse"]),
            ("Santa Fe", &[], &["ruffed grouse"]),
            ("Atlanta", &[], &["ruffed grouse"]),
            ("Utqiagvik", &[], &new_world),
            ("Cape Town", &["blue crane"], &[]),
            ("Johannesburg", &["blue crane"], &[]),
            ("Kimberley", &["blue crane"], &[]),
            ("Serengeti", &[], &["blue crane"]),
        ]);
        let ptarmigans = cat.lineages.iter().position(|l| l.name == "ptarmigans").expect("no ptarmigans");
        let cranes = cat.lineages.iter().position(|l| l.name == "cranes").expect("no cranes");
        use isostate_gen::fauna::Form;
        for (name, form, lineage) in [
            ("capercaillie", Form::Capercaillie, ptarmigans),
            ("black-billed capercaillie", Form::Capercaillie, ptarmigans),
            ("black grouse", Form::BlackGrouse, ptarmigans),
            ("hazel grouse", Form::HazelGrouse, ptarmigans),
            ("ruffed grouse", Form::RuffedGrouse, ptarmigans),
            ("spruce grouse", Form::SpruceGrouse, ptarmigans),
            ("red-crowned crane", Form::RedCrownedCrane, cranes),
            ("blue crane", Form::BlueCrane, cranes),
        ] {
            let rows = cat.animals.iter().filter(|a| a.name == name).collect::<Vec<_>>();
            assert!(!rows.is_empty() && rows.iter().all(|a| a.lineage == lineage && a.form == form && a.young.is_none() && a.density > 1.5 * SCARCE), "{name}");
            // each the year round, its winter's ground its summer's or near it
            assert!(rows.iter().all(|a| a.winter.iter().sum::<f32>() > 0.5 * a.summer.iter().sum::<f32>()), "{name}");
        }
    }

    /// The flatsedges and the tundra's summer flowers (round 163, Next 4 as above) keep to their
    /// own lands: the flatsedges to the warm lands' wet ground, from the tropics to Tokyo's,
    /// Bordeaux's and the Cape's mild winters, kept on the wet ground and the shore where they are
    /// drawn, and not to Coalbrookdale, Pittsburgh or the north; the arctic poppies to the high
    /// Arctic, Svalbard and Utqiagvik, not to Churchill's warmer summer; the louseworts to the
    /// tundra and Churchill, not to the boreal forest. At Svalbard both come after the purple
    /// saxifrage, its year's three flowers.
    #[test]
    fn the_flatsedges_and_the_tundras_summer_flowers_keep_to_their_own_lands() {
        let cat = Catalogue::standard();
        let at = |name: &str| plants_at(&cat, name);
        keeps(&at, &[
            ("Darwin", &["flatsedges"][..], &[][..]),
            ("Bamako", &["flatsedges"], &[]),
            ("Serengeti", &["flatsedges"], &[]),
            ("Manaus", &["flatsedges"], &[]),
            ("Singapore", &["flatsedges"], &[]),
            ("Brasília", &["flatsedges"], &[]),
            ("Tadoba", &["flatsedges"], &[]),
            ("Cape Town", &["flatsedges"], &[]),
            ("Johannesburg", &["flatsedges"], &[]),
            ("Doñana", &["flatsedges"], &[]),
            ("Bordeaux", &["flatsedges"], &[]),
            ("Tokyo", &["flatsedges"], &[]),
            ("Cairo", &["flatsedges"], &[]),
            ("Mildura", &["flatsedges"], &[]),
            ("Coalbrookdale", &[], &["flatsedges"]),
            ("Pittsburgh", &[], &["flatsedges"]),
            ("Uppsala", &[], &["flatsedges"]),
            ("Örnsköldsvik", &[], &["flatsedges"]),
            ("Hustai", &[], &["flatsedges"]),
            ("Svalbard", &[], &["flatsedges"]),
        ]);
        for name in ["Darwin", "Serengeti", "Doñana", "Tokyo"] {
            let on = kept_on(&cat, name, "flatsedges");
            assert!(on.contains(&Site::Wet) && !on.contains(&Site::Dry) && !on.contains(&Site::Rock), "{name}: {on:?}");
        }
        let flowers = |p: &str| cat.flowers_of(land(&cat, p)).iter().map(|(f, _)| f.name.as_str()).collect::<Vec<_>>();
        assert_eq!(flowers("Svalbard"), ["purple saxifrage", "arctic poppies", "louseworts"]);
        keeps(&flowers, &[
            ("Utqiagvik", &["arctic poppies", "louseworts"][..], &[][..]),
            ("Churchill", &["louseworts"], &["arctic poppies"]),
            ("Fairbanks", &[], &["arctic poppies", "louseworts"]),
            ("Örnsköldsvik", &[], &["arctic poppies", "louseworts"]),
            ("Denver", &[], &["arctic poppies", "louseworts"]),
        ]);
        let louseworts = cat.lineages.iter().position(|l| l.name == "louseworts").expect("no louseworts");
        assert_eq!(ROLES[cat.lineages[louseworts].role].name, "summer flower");
        assert_eq!(flower_named(&cat, "louseworts").lineage, louseworts);
        assert_eq!(cat.lineages[flower_named(&cat, "arctic poppies").lineage].name, "poppies");
    }

    /// The shrubs of the temperate and the boreal lands (the fifth of the missing biota; Lexi, 11
    /// December 2026: "start adding <3") keep to their own lands: the gorse and the broom to
    /// Atlantic Europe's mild winters, not to Sweden's or Poland's, nor to Iberia's and Italy's
    /// dry summers, nor to New Zealand's and Chile's, where they were brought; the grey and the
    /// goat willows from England to the High Coast, Baikal and Japan, not to the Mediterranean,
    /// Yakutsk or Beijing's dry winters; North America's willows from the boreal forest to
    /// Pittsburgh and the West's rivers, not to California's long droughts or Atlanta's summers;
    /// the rosebay and the mountain laurel to the Appalachians, not to Quebec City's winters; the
    /// Pacific rhododendron to Seattle, not to the West's drier lands; Japan's azaleas to Tokyo and
    /// Sapporo, not to Beijing; the Dahurian rhododendron to Irkutsk, not to Yakutsk; the common
    /// juniper and the red cedar from the boreal forest to Atlanta; and none of them to the tundra
    /// or the steppe. On the places' islands each is kept on a kind of ground where it is drawn
    /// (`RARE`), and the three new lineages are the shrub role's.
    #[test]
    fn the_temperate_and_boreal_shrubs_keep_to_their_own_lands() {
        let cat = Catalogue::standard();
        let at = |name: &str| plants_at(&cat, name);
        let (gorse, sallows, willows) = ("gorse and broom", "grey and goat willows", "pussy, bebb and sandbar willows");
        let (rosebay, pacific, azaleas, dahurian) = ("rosebay and mountain laurel", "pacific rhododendron and salal", "japanese azaleas and rhododendrons", "dahurian rhododendron");
        let juniper = "common juniper and red cedar";
        let rhododendrons = [rosebay, pacific, azaleas, dahurian];
        let all = [gorse, sallows, willows, rosebay, pacific, azaleas, dahurian, juniper];
        keeps(&at, &[
            ("London", &[gorse, sallows][..], &rhododendrons[..]),
            ("Coalbrookdale", &[gorse, sallows], &rhododendrons),
            ("Bordeaux", &[gorse, sallows], &[]),
            ("Örnsköldsvik", &[sallows], &[gorse]),
            ("Uppsala", &[sallows], &[gorse]),
            ("Białowieża", &[sallows], &[gorse]),
            ("Doñana", &[], &[gorse, sallows]),
            ("Madrid", &[], &[gorse, sallows]),
            ("Rome", &[], &[gorse, sallows]),
            ("Irkutsk", &[sallows, dahurian], &[]),
            ("Yakutsk", &[], &[sallows, dahurian]),
            ("Sapporo", &[sallows, azaleas], &[dahurian]),
            ("Tokyo", &[sallows, azaleas], &[]),
            ("Beijing", &[], &[sallows, azaleas]),
            ("Pittsburgh", &[willows, rosebay, juniper], &[]),
            ("Atlanta", &[rosebay, juniper], &[willows]),
            ("Quebec City", &[willows, juniper], &[rosebay]),
            ("Fairbanks", &[willows, juniper], &[]),
            ("Churchill", &[willows, juniper], &[]),
            ("Seattle", &[willows, pacific], &[juniper]),
            ("Denver", &[willows], &[pacific]),
            ("Flagstaff", &[], &[pacific]),
            ("Sacramento", &[], &[willows, pacific]),
            ("Los Angeles", &[], &[willows, pacific]),
        ]);
        for name in ["Svalbard", "Utqiagvik", "Hustai", "Christchurch", "Valdivia", "Phoenix"] {
            let here = at(name);
            assert!(all.iter().all(|p| !here.contains(p)), "{name}: {here:?}");
        }
        // drawn on the islands: each kept on a kind of ground of its place (Coalbrookdale's gorse
        // on its rock alone since the hundred-and-thirty-ninth round, its heather sharing the dry
        // commons and leaving it too few there)
        let row = |name: &str| cat.plants.iter().position(|p| p.name == name).unwrap_or_else(|| panic!("no plant {name}"));
        let kept_on = |name: &str, p: &str| kept_on(&cat, name, p);
        for (name, p, sites) in [
            ("Coalbrookdale", gorse, &[Site::Rock][..]),
            ("Coalbrookdale", sallows, &[Site::Wet, Site::Shore]),
            ("Örnsköldsvik", sallows, &[Site::Wet]),
            ("Pittsburgh", rosebay, &[Site::Rock, Site::Dry, Site::Moist, Site::Shore]),
            ("Pittsburgh", juniper, &[Site::Rock]),
            ("Pittsburgh", willows, &[Site::Wet, Site::Shore]),
        ] {
            let kept = kept_on(name, p);
            assert!(sites.iter().all(|s| kept.contains(s)), "{p} at {name} kept on {kept:?}");
            assert!(!kept.contains(&Site::Fresh), "{p} at {name} kept on the ordinary ground: {kept:?}");
        }
        let lineage = |name: &str| cat.lineages.iter().find(|l| l.name == name).unwrap_or_else(|| panic!("no lineage {name}"));
        assert!(["brooms", "sallows", "rhododendrons"].iter().all(|&l| ROLES[lineage(l).role].name == "shrub"));
        let of = |p: &str| cat.lineages[cat.plants[row(p)].lineage].name.as_str();
        assert!(of(gorse) == "brooms" && of(sallows) == "sallows" && of(willows) == "sallows" && of(juniper) == "junipers");
        assert!(rhododendrons.iter().all(|&p| of(p) == "rhododendrons"));
    }

    /// The ferns outside the tropics (the sixth of the missing biota; Lexi, 11 December 2026:
    /// "start adding <3") keep to their own lands: the bracken from England and the High Coast to
    /// Baikal and Japan and across North America, not to the Mediterranean's or Beijing's dry
    /// seasons, nor to the far north's short summers or the steppe; the highlands' bracken to
    /// Johannesburg's and Antananarivo's, not to the Serengeti's or the hot lowlands; the southern
    /// bracken to Victoria, New Zealand, Brazil's highlands and Guatemala, not to Chile or the
    /// pampas, which have none; the male and the lady ferns to Europe's, Siberia's and Japan's
    /// woods, not to Rome's or Yakutsk's; the Christmas, the cinnamon and the ostrich ferns from
    /// Atlanta to Labrador, not to Churchill; the sword fern to Seattle, not to Flagstaff's dry
    /// pines; the hard and the shield ferns to New Zealand's and southern Chile's wet woods, not to
    /// Patagonia's steppe. On the places' islands each is kept on a kind of ground where it is
    /// drawn (`RARE`), none on the ordinary ground; and the six are one lineage's, of the ground
    /// ferns' role, not the tree ferns'.
    #[test]
    fn the_ferns_outside_the_tropics_keep_to_their_own_lands() {
        let cat = Catalogue::standard();
        let at = |name: &str| plants_at(&cat, name);
        let (bracken, highland, southern) = ("bracken", "highland bracken", "southern bracken");
        let (male, east, sword, hard) = ("male and lady ferns", "christmas, cinnamon and ostrich ferns", "sword and lady ferns", "hard and shield ferns");
        let all = [bracken, highland, southern, male, east, sword, hard];
        keeps(&at, &[
            ("London", &[bracken, male][..], &[southern, highland][..]),
            ("Coalbrookdale", &[bracken, male], &[]),
            ("Bordeaux", &[bracken, male], &[]),
            ("Uppsala", &[bracken, male], &[]),
            ("Białowieża", &[bracken, male], &[]),
            ("Örnsköldsvik", &[bracken, male], &[]),
            ("Irkutsk", &[bracken, male], &[]),
            ("Tokyo", &[bracken, male], &[]),
            ("Sapporo", &[bracken, male], &[]),
            ("Pittsburgh", &[bracken, east], &[male]),
            ("Quebec City", &[bracken, east], &[]),
            ("Atlanta", &[bracken, east], &[]),
            ("Goose Bay", &[east], &[bracken]),
            ("Seattle", &[bracken, sword], &[east]),
            ("Flagstaff", &[bracken], &[sword]),
            ("Johannesburg", &[highland], &[bracken, southern]),
            ("Antananarivo", &[highland], &[]),
            ("Ballarat", &[southern], &[bracken]),
            ("Christchurch", &[southern, hard], &[]),
            ("Hokitika", &[southern, hard], &[]),
            ("Perth", &[southern], &[hard]),
            ("Ouro Preto", &[southern], &[]),
            ("Brasília", &[southern], &[]),
            ("Guatemala City", &[southern], &[]),
            ("Valdivia", &[hard], &[southern]),
        ]);
        for name in ["Rome", "Madrid", "Doñana", "Beijing", "Shanghai", "Yakutsk", "Hustai", "Svalbard", "Churchill", "Fairbanks", "Utqiagvik", "Denver", "Sacramento", "Serengeti", "Cape Town", "Hanoi", "Tadoba", "Manaus", "Darwin", "Santiago", "Buenos Aires", "Punta Arenas"] {
            let here = at(name);
            assert!(all.iter().all(|p| !here.contains(p)), "{name}: {here:?}");
        }
        // drawn on the islands: each kept on a kind of ground of its place, none on the ordinary
        // ground, which the woods hold
        let row = |name: &str| cat.plants.iter().position(|p| p.name == name).unwrap_or_else(|| panic!("no plant {name}"));
        let kept_on = |name: &str, p: &str| kept_on(&cat, name, p);
        for (name, p, sites) in [
            ("Coalbrookdale", bracken, &[Site::Rock, Site::Dry][..]),
            ("Coalbrookdale", male, &[Site::Moist]),
            ("Örnsköldsvik", bracken, &[Site::Rock, Site::Dry]),
            ("Örnsköldsvik", male, &[Site::Rock, Site::Moist]),
            ("Pittsburgh", bracken, &[Site::Rock, Site::Dry]),
            ("Pittsburgh", east, &[Site::Wet]),
            ("Ballarat", southern, &[Site::Rock, Site::Dry, Site::Shore]),
            ("Ballarat", hard, &[Site::Moist, Site::Wet, Site::Shore]),
            ("Ouro Preto", southern, &[Site::Rock, Site::Dry]),
        ] {
            let kept = kept_on(name, p);
            assert!(sites.iter().all(|s| kept.contains(s)), "{p} at {name} kept on {kept:?}");
            assert!(!kept.contains(&Site::Fresh) && !kept_on(name, p).is_empty(), "{p} at {name} kept on {kept:?}");
        }
        // the bracken keeps off the wet, the wood ferns off the dry
        for name in ["Coalbrookdale", "Örnsköldsvik", "Pittsburgh", "Ballarat"] {
            for p in [bracken, southern] {
                assert!(!kept_on(name, p).contains(&Site::Wet), "{p} at {name}");
            }
            for p in [male, east, hard] {
                assert!(!kept_on(name, p).contains(&Site::Dry), "{p} at {name}");
            }
        }
        let lineage = |name: &str| cat.lineages.iter().position(|l| l.name == name).unwrap_or_else(|| panic!("no lineage {name}"));
        assert_eq!(ROLES[cat.lineages[lineage("polypod ferns")].role].name, "ground fern");
        assert_eq!(ROLES[cat.lineages[lineage("tree ferns")].role].name, "fern");
        assert!(all.iter().all(|&p| cat.plants[row(p)].lineage == lineage("polypod ferns")));
        assert!([bracken, highland, southern].iter().all(|&p| cat.plants[row(p)].form == Form::Bracken));
        assert!([male, east, sword, hard].iter().all(|&p| cat.plants[row(p)].form == Form::WoodFern));
    }

    /// The rainforest's understory and the woody bamboos (the eighth of the missing biota; Lexi,
    /// 13 December 2026: "1, 2, and 4"): the treelets and the giant herbs under the trees of the
    /// wet tropics' forests, each of its own realms, and none where the dry season is long, the
    /// cold comes or the forest is the cerrado's or the mangroves'; the grove bamboo in China's
    /// and Japan's laurel forest, and the sasa under Japan's woods, which wants its sea winds'
    /// rain.
    #[test]
    fn the_understory_and_the_bamboos_keep_to_their_own_lands() {
        let cat = Catalogue::standard();
        let at = |name: &str| plants_at(&cat, name);
        let treelets = ["melastomes and wild coffees", "wild coffees and rinoreas", "melastomes and custard apples"];
        let herbs = ["heliconias and arrowroots", "arrowroots and gingers", "gingers and wild bananas"];
        let (grove, sasa, clump) = ("moso and madake", "sasa", "bamboo");
        let (americas, asia) = ([treelets[0], herbs[0]], [treelets[2], herbs[2]]);
        keeps(&at, &[
            ("Manaus", &americas[..], &[treelets[1], treelets[2], herbs[1], herbs[2]][..]),
            ("Singapore", &asia, &[treelets[0], treelets[1], herbs[0], herbs[1]]),
            ("Hanoi", &asia, &[]),
            ("Tokyo", &[grove, sasa], &[]),
            ("Sapporo", &[sasa], &[grove]),
            ("Shanghai", &[grove], &[sasa]),
            ("Beijing", &[], &[grove, sasa]),
            ("Nagpur", &[clump], &[grove, sasa]),
            ("Tadoba", &[clump], &[]),
        ]);
        // the cerrado's and the highlands' melastomes, the monsoon's thickets and the mangroves
        // are none of these
        for name in ["Sundarbans", "Tadoba", "Nagpur", "Darwin", "Brasília", "Guatemala City", "Ouro Preto", "Antananarivo", "Serengeti", "Voi", "Khartoum"] {
            let here = at(name);
            assert!(treelets.iter().chain(&herbs).all(|p| !here.contains(p)), "{name}: {here:?}");
        }
        // drawn on the islands: the treelets under the trees of the dry, the ordinary and the
        // moist ground, the herbs of the moist, the grove bamboo on its own slots, the sasa under
        // the trees of the dry and the ordinary ground
        let kept_on = |name: &str, p: &str| kept_on(&cat, name, p);
        let row = |name: &str| cat.plants.iter().position(|p| p.name == name).unwrap_or_else(|| panic!("no plant {name}"));
        for (name, p, sites) in [
            ("Manaus", treelets[0], &[Site::Dry, Site::Fresh, Site::Moist][..]),
            ("Manaus", herbs[0], &[Site::Fresh, Site::Moist]),
            ("Singapore", treelets[2], &[Site::Dry, Site::Fresh, Site::Moist]),
            ("Singapore", herbs[2], &[Site::Moist]),
            ("Hanoi", treelets[2], &[Site::Dry, Site::Fresh, Site::Moist]),
            ("Tokyo", grove, &[Site::Dry, Site::Fresh, Site::Moist]),
            ("Shanghai", grove, &[Site::Fresh, Site::Moist]),
            ("Tokyo", sasa, &[Site::Dry, Site::Fresh]),
            ("Sapporo", sasa, &[Site::Dry, Site::Fresh]),
        ] {
            let kept = kept_on(name, p);
            assert!(sites.iter().all(|s| kept.contains(s)), "{p} at {name} kept on {kept:?}");
        }
        // the treelets the most of the dry ground's under the trees, the herbs of the moist's
        // (a few of each on the other's)
        for (name, treelet, herb) in [("Manaus", treelets[0], herbs[0]), ("Singapore", treelets[2], herbs[2])] {
            let c = land(&cat, name).climate();
            let (on_dry, on_moist) = (cat.under_kept_on(&c, Site::Dry), cat.under_kept_on(&c, Site::Moist));
            let (t, h) = (row(treelet), row(herb));
            assert!(on_dry[t] > 4.0 * on_dry[h] && on_moist[h] > 2.0 * on_dry[h], "{name}: dry {} and {}, moist {}", on_dry[t], on_dry[h], on_moist[h]);
        }
        // under the trees, and of their own lineages and roles; the bamboos one lineage of three
        // forms, India's clump among them
        let lineage = |name: &str| cat.lineages.iter().position(|l| l.name == name).unwrap_or_else(|| panic!("no lineage {name}"));
        assert!(treelets.iter().chain(&herbs).chain([&sasa]).all(|&p| cat.plants[row(p)].grows_in == Grows::InShade));
        assert_eq!(cat.plants[row(grove)].grows_in, Grows::Anywhere);
        assert!(treelets.iter().all(|&p| cat.plants[row(p)].lineage == lineage("rainforest treelets") && cat.plants[row(p)].form == Form::Treelet));
        assert!(herbs.iter().all(|&p| cat.plants[row(p)].lineage == lineage("gingers and heliconias") && cat.plants[row(p)].form == Form::Heliconia));
        assert_eq!(ROLES[cat.lineages[lineage("rainforest treelets")].role].name, "understory");
        assert_eq!(ROLES[cat.lineages[lineage("gingers and heliconias")].role].name, "giant herb");
        let forms: Vec<Form> = [clump, grove, sasa].iter().map(|&p| { assert_eq!(cat.plants[row(p)].lineage, lineage("bamboos"), "{p}"); cat.plants[row(p)].form }).collect();
        assert_eq!(forms, [Form::Bamboo, Form::GroveBamboo, Form::DwarfBamboo]);
        // each of the three realms' treelets and herbs the same climate, in lands of their own
        for kind in [treelets, herbs] {
            let first = &cat.plants[row(kind[0])];
            for &p in &kind[1..] {
                let p = &cat.plants[row(p)];
                assert_eq!((p.coldest, p.wetness, p.dry_months, p.cover), (first.coldest, first.wetness, first.dry_months, first.cover), "{}", p.name);
            }
            for (i, &a) in kind.iter().enumerate() {
                for &b in &kind[i + 1..] {
                    assert!(cat.plants[row(a)].realms.iter().all(|r| !cat.plants[row(b)].realms.contains(r)), "{a} and {b}");
                }
            }
        }
    }

    /// The wet ground's reeds and sedges (the ninth of the missing biota; Lexi, 13 December 2026:
    /// "1, 2, and 4"): the common reed of Europe and Asia, the Nile, southern Africa and Australia,
    /// fewer in North America's marshes, and none where the summer is too cold for it, in the wet
    /// tropics or in New Zealand; the tussock sedges of every cool land with the rain for them, the
    /// tundra's sedges where the summer is colder, with the cottongrass; and the papyrus of Africa's
    /// wet tropics and Madagascar alone. Each on the wet ground and the shore of the islands it
    /// grows on, before the trees, which stand round them.
    #[test]
    fn the_reeds_and_the_sedges_keep_to_their_wet_ground_in_their_own_lands() {
        let cat = Catalogue::standard();
        let at = |name: &str| plants_at(&cat, name);
        let (reed, american, tussock, tundra, papyrus) = ("common reed", "american reed", "tussock sedges", "water sedges", "papyrus");
        let all = [reed, american, tussock, tundra, papyrus];
        keeps(&at, &[
            ("London", &[reed, tussock][..], &[american, tundra, papyrus][..]),
            ("Örnsköldsvik", &[reed, tussock], &[tundra]),
            ("Yakutsk", &[reed, tussock], &[]),
            ("Tokyo", &[reed, tussock], &[]),
            ("Ballarat", &[reed, tussock], &[]),
            ("Cape Town", &[reed], &[tussock, papyrus]),
            ("Cairo", &[reed], &[tussock, papyrus]),
            ("Quebec City", &[american, tussock], &[reed]),
            ("Seattle", &[american, tussock], &[reed]),
            ("Hokitika", &[tussock], &[reed, american]),
            ("Svalbard", &[tundra, "cottongrass"], &[reed, tussock]),
            ("Utqiagvik", &[tundra], &[reed, american, tussock]),
            ("Antananarivo", &[papyrus], &[reed, tussock]),
        ]);
        // none in the wet tropics, the savanna, the mangroves' tides or the monsoon's lands
        for name in ["Manaus", "Singapore", "Sundarbans", "Serengeti", "Bamako", "Nagpur", "Brasília", "Hanoi"] {
            let here = at(name);
            assert!(all.iter().all(|p| !here.contains(p)), "{name}: {here:?}");
        }
        // drawn on the islands' wet ground and shores, each kept there
        let kept_on = |name: &str, p: &str| kept_on(&cat, name, p);
        for (name, p, sites) in [
            ("Örnsköldsvik", reed, &[Site::Wet, Site::Shore][..]),
            ("Örnsköldsvik", tussock, &[Site::Wet]),
            ("Coalbrookdale", reed, &[Site::Wet, Site::Shore]),
            ("Coalbrookdale", tussock, &[Site::Wet]),
            ("Doñana", reed, &[Site::Wet]),
            ("Doñana", tussock, &[Site::Wet]),
            ("Ballarat", reed, &[Site::Wet, Site::Shore]),
            ("Cairo", reed, &[Site::Shore]),
            ("Pittsburgh", american, &[Site::Shore]),
            ("Svalbard", tundra, &[Site::Wet]),
        ] {
            let kept = kept_on(name, p);
            assert!(sites.iter().all(|s| kept.contains(s)), "{p} at {name} kept on {kept:?}");
        }
        // of their own lineages: the reeds a role of their own, so that they and the sedges, which
        // stand together in every fen, keep each other off nowhere; the sedges one lineage of three
        // forms, the cottongrass among them
        let row = |name: &str| cat.plants.iter().position(|p| p.name == name).unwrap_or_else(|| panic!("no plant {name}"));
        let lineage = |name: &str| cat.lineages.iter().position(|l| l.name == name).unwrap_or_else(|| panic!("no lineage {name}"));
        assert_eq!(ROLES[cat.lineages[lineage("reeds")].role].name, "reed");
        assert_eq!(ROLES[cat.lineages[lineage("sedges")].role].name, "sedge");
        for (p, l, form) in [
            (reed, "reeds", Form::Reed),
            (american, "reeds", Form::Reed),
            (tussock, "sedges", Form::Sedge),
            (tundra, "sedges", Form::Sedge),
            (papyrus, "sedges", Form::Papyrus),
            ("cottongrass", "sedges", Form::Cottongrass),
        ] {
            let plant = &cat.plants[row(p)];
            assert_eq!((plant.lineage, plant.form, plant.grows_in), (lineage(l), form, Grows::Anywhere), "{p}");
        }
        // before every tree, so that they take their share of the wet ground before the trees, the
        // cattails among them since round 151
        let fens = [&all[..], &["cattails", "bulrushes"]].concat();
        let first_tree = cat.plants.iter().position(|p| !fens.contains(&p.name.as_str())).unwrap();
        assert!(fens.iter().all(|&p| row(p) < first_tree), "the reeds, the cattails and the sedges first");
    }

    /// The last of the missing biota (the eleventh; Lexi, 13 December 2026: "1, 2, and 4"): the
    /// glassworts of the dry lands' salt shores, the Mediterranean's, California's and the Cape's,
    /// central Asia's salt flats and Australia's samphires, and none in the humid lands, whose
    /// shores are their rivers' as much as the sea's (sites.rs) and the glassworts the salt's; the
    /// beavers where the winter freezes their waters, and since round 155 in Britain's mild ones,
    /// where they were let go or got away of late, seen the year round, not in Biscay's; the
    /// brown lemurs at Madagascar's highland, and not the ring-tail of its drier south; and the
    /// southern Andes' huemul and pudú, the red deer that stood in for them left to New Zealand.
    #[test]
    fn the_glassworts_the_beavers_the_lemurs_and_the_andes_deer_keep_to_their_own_lands() {
        let cat = Catalogue::standard();
        let (glasswort, flats, samphires) = ("glasswort", "salt-flat glassworts", "samphires");
        keeps(&|name: &str| plants_at(&cat, name), &[
            ("Doñana", &[glasswort][..], &[flats, samphires][..]),
            ("Madrid", &[glasswort], &[]),
            ("Los Angeles", &[glasswort], &[]),
            ("Sacramento", &[glasswort], &[]),
            ("Cape Town", &[glasswort], &[]),
            ("Santiago", &[glasswort], &[]),
            ("Tarim", &[flats], &[glasswort]),
            ("Kashgar", &[flats], &[]),
            ("Mildura", &[samphires], &[glasswort]),
            ("Perth", &[samphires], &[]),
            ("Alice Springs", &[samphires], &[]),
            ("London", &[], &[glasswort]),
            ("Coalbrookdale", &[], &[glasswort]),
            ("Seattle", &[], &[glasswort]),
            ("Johannesburg", &[], &[glasswort]),
            ("Denver", &[], &[glasswort]),
            ("Punta Arenas", &[], &[glasswort]),
            ("Hustai", &[], &[flats]),
            ("Ballarat", &[], &[samphires]),
        ]);
        // on the islands' salt shores, and not on a desert's river, which is fresh
        for (name, p) in [("Doñana", glasswort), ("Tarim", flats)] {
            assert!(kept_on(&cat, name, p).contains(&Site::Shore), "{p} at {name}: {:?}", kept_on(&cat, name, p));
        }
        assert!(kept_on(&cat, "Phoenix", glasswort).is_empty());
        keeps(&|name: &str| animals_at(&cat, name), &[
            ("Örnsköldsvik", &["eurasian beaver"][..], &["american beaver"][..]),
            ("Uppsala", &["eurasian beaver"], &[]),
            ("Białowieża", &["eurasian beaver"], &[]),
            ("Coalbrookdale", &["eurasian beaver"], &[]),
            ("London", &["eurasian beaver"], &[]),
            ("Bordeaux", &[], &["eurasian beaver"]),
            ("Pittsburgh", &["american beaver"], &["eurasian beaver"]),
            ("Fairbanks", &["american beaver"], &[]),
            ("Quebec City", &["american beaver"], &[]),
            ("Atlanta", &["american beaver"], &[]),
            ("Seattle", &["american beaver"], &[]),
            ("Sacramento", &["american beaver"], &[]),
            ("Denver", &["american beaver"], &[]),
            ("Phoenix", &[], &["american beaver"]),
            ("Los Angeles", &[], &["american beaver"]),
            ("Antananarivo", &["brown lemur"], &["ring-tailed lemur"]),
            ("Punta Arenas", &["huemul"], &["pudú", "red deer", "american beaver"]),
            ("Valdivia", &["pudú"], &["huemul", "red deer"]),
            ("Santiago", &[], &["huemul", "pudú"]),
            ("Buenos Aires", &[], &["huemul", "pudú"]),
            ("Christchurch", &["red deer"], &["huemul", "pudú"]),
        ]);
        // the beavers under the ice in their lodges in the winter, where it freezes, and out by
        // their open water the year round where it does not; each of the few huemuls drawn
        let rows = |name: &str| cat.animals.iter().filter(|a| a.name == name).collect::<Vec<_>>();
        for name in ["eurasian beaver", "american beaver"] {
            assert_eq!(rows(name)[0].winter, [0.0; 6], "{name}");
            assert!(rows(name).len() == 2 && rows(name)[1].winter == rows(name)[1].summer, "{name}");
        }
        assert_eq!(rows("huemul")[0].drawn, 1.0);
        // their lineages: the glassworts and the beavers a role each, as nothing else keeps to the
        // salt or fells the trees by the water; the lemurs climbers as the monkeys are, and the
        // Andes' deer browsers as the north's
        let lineage = |name: &str| cat.lineages.iter().position(|l| l.name == name).unwrap_or_else(|| panic!("no lineage {name}"));
        for (l, role) in [("glassworts", "salt marsh"), ("beavers", "beaver"), ("lemurs", "climber"), ("andean deer", "browser")] {
            assert_eq!(ROLES[cat.lineages[lineage(l)].role].name, role, "{l}");
        }
        for p in [glasswort, flats, samphires] {
            let plant = cat.plants.iter().find(|r| r.name == p).unwrap();
            assert_eq!((plant.lineage, plant.form, plant.grows_in), (lineage("glassworts"), Form::Glasswort, Grows::Anywhere), "{p}");
        }
        for (a, l) in [("eurasian beaver", "beavers"), ("american beaver", "beavers"), ("ring-tailed lemur", "lemurs"), ("brown lemur", "lemurs"), ("huemul", "andean deer"), ("pudú", "andean deer")] {
            assert!(!rows(a).is_empty() && rows(a).iter().all(|r| r.lineage == lineage(l)), "{a}");
        }
    }

    /// The sea's shore told from a lake's and a river's (Lexi's Next 6, the hundred-and-forty-sixth
    /// round): a plant of the salt (`salt = true`) stands only by the sea (`Climate::by_sea`), so
    /// the humid lands' marsh samphire is on the shores of Bordeaux's, Seattle's, Christchurch's,
    /// London's, Perth's, Buenos Aires's, Punta Arenas's and Atlanta's (Georgia's coast's) seas and
    /// on no river's bank there, and none by the
    /// sea where it freezes, is freshened, or is too wet, too dry or too warm; the dry lands'
    /// glasswort, of the salt lakes as much as the sea, is as it was by any water. A place's
    /// island's sea is the sea where its `base` is nought and it does not say `inland`.
    #[test]
    fn the_sea_s_shore_is_told_from_a_lake_s_and_a_river_s() {
        let cat = Catalogue::standard();
        let row = |plant: &str| cat.plants.iter().position(|p| p.name == plant).unwrap_or_else(|| panic!("no plant {plant}"));
        let (samphire, glasswort) = (row("marsh samphire"), row("glasswort"));
        assert!(cat.plants[samphire].salt && !cat.plants[glasswort].salt);
        let kept = |name: &str, plant: usize, sea: bool| {
            let c = land(&cat, name).climate();
            let c = if sea { c.by_the_sea() } else { c };
            Site::ALL.into_iter().filter(|&s| cat.common_plants(&c, s)[plant]).collect::<Vec<_>>()
        };
        for name in ["Bordeaux", "Seattle", "Christchurch", "London", "Perth", "Buenos Aires", "Punta Arenas", "Atlanta", "Coalbrookdale"] {
            assert!(kept(name, samphire, true).contains(&Site::Shore), "by the sea at {name}: {:?}", kept(name, samphire, true));
            assert!(kept(name, samphire, false).is_empty(), "inland at {name}: {:?}", kept(name, samphire, false));
            assert!(cat.salt_suits(&land(&cat, name).climate()), "{name}");
        }
        for name in ["Uppsala", "Örnsköldsvik", "Quebec City", "Goose Bay", "Hokitika", "Valdivia", "Tokyo", "Shanghai", "Darwin", "Madrid", "Doñana"] {
            assert!(kept(name, samphire, true).is_empty(), "by the sea at {name}: {:?}", kept(name, samphire, true));
        }
        for name in ["Madrid", "Doñana", "Uppsala", "Darwin", "Sundarbans"] {
            assert!(!cat.salt_suits(&land(&cat, name).climate()), "{name}");
        }
        // the glasswort by any water, the sea's or a salt lake's, as it was
        for name in ["Madrid", "Doñana", "Los Angeles"] {
            assert!(!kept(name, glasswort, false).is_empty() && kept(name, glasswort, true) == kept(name, glasswort, false), "{name}");
        }
        // the islands' seas: the sea at nought but at Coalbrookdale, whose sea is the Severn's (its
        // months by the sea grow the marsh samphire, as the Severn's estuary does, but not its island)
        let sea = |name: &str| land(&cat, name).waters().sea;
        for name in ["Örnsköldsvik", "Doñana", "Sundarbans", "Svalbard", "Bordeaux"] {
            assert!(sea(name), "{name}");
        }
        for name in ["Coalbrookdale", "Cairo", "Manaus", "Pittsburgh", "Ballarat", "Tarim"] {
            assert!(!sea(name), "{name}");
        }
        // a plant of the salt grows on some of the ground by the sea
        let salt = |sites: &str| Catalogue::read(&plant_row("glasswort").replace("cover = 0.5\n", &format!("cover = 0\nsites = {sites}\nsalt = true\n")));
        assert!(salt("{ shore = 0.2 }").is_ok());
        assert!(salt("{ dry = 0.2, fresh = 0.1 }").unwrap_err().contains("is of the salt (salt = true), but grows on none of the moist ground"));
    }

    /// The cold desert's dwarf shrubs and the heaths, the first of the missing biota surveyed
    /// again on 14 December 2026 (Lexi 164): the reaumuria at the Tarim and Kashgar, and not on
    /// the steppes of Hustai, Ulaanbaatar or Astrakhan, which are the wormwoods'; central Asia's
    /// joint-firs from the Tarim to Hustai, Ulaanbaatar and Astrakhan, the Mediterranean's at
    /// Madrid, Marrakech and Doñana, the Mormon teas at Phoenix and Santa Fe and on Sacramento's
    /// rock alone, and the pingo-pingo at Santiago and not Punta Arenas; the heather on the Atlantic's lands
    /// from Bordeaux and Coalbrookdale to the High Coast, and not with Doñana's, Madrid's or
    /// Rome's dry summers; the epacrids at Ballarat and Perth and not Mildura; the southern heaths
    /// in New Zealand and southern Chile and not at Santiago. Each of the dwarf shrubs' role, the
    /// heaths of Europe and those of the south two lineages, and each drawn as its own form.
    #[test]
    fn the_cold_deserts_dwarf_shrubs_and_the_heaths_keep_to_their_own_lands() {
        let cat = Catalogue::standard();
        let (reaumuria, joint, med, mormon, pingo) = ("reaumuria", "joint-firs", "Mediterranean joint-firs", "Mormon teas", "pingo-pingo");
        let (heather, epacrids, southern) = ("heather", "epacrids", "southern heaths");
        keeps(&|name: &str| plants_at(&cat, name), &[
            ("Tarim", &[reaumuria, joint][..], &[][..]),
            ("Kashgar", &[reaumuria, joint], &[]),
            ("Hustai", &[joint], &[reaumuria]),
            ("Ulaanbaatar", &[joint], &[reaumuria]),
            ("Astrakhan", &[joint], &[reaumuria]),
            ("Madrid", &[med], &[joint, heather]),
            ("Marrakech", &[med], &[]),
            ("Doñana", &[med], &[heather]),
            ("Phoenix", &[mormon], &[]),
            ("Santa Fe", &[mormon], &[]),
            ("Santiago", &[pingo], &[southern]),
            ("Punta Arenas", &[southern], &[pingo]),
            ("Valdivia", &[southern], &[]),
            ("Hokitika", &[southern], &[]),
            ("Christchurch", &[southern], &[]),
            ("Coalbrookdale", &[heather], &[]),
            ("Bordeaux", &[heather], &[]),
            ("Örnsköldsvik", &[heather], &[]),
            ("Rome", &[], &[heather]),
            ("Ballarat", &[epacrids], &[]),
            ("Perth", &[epacrids], &[]),
            ("Mildura", &[], &[epacrids]),
        ]);
        assert_eq!(kept_on(&cat, "Sacramento", mormon), [Site::Rock]);
        let lineage = |name: &str| cat.lineages.iter().position(|l| l.name == name).unwrap_or_else(|| panic!("no lineage {name}"));
        for (p, l, form) in [
            (reaumuria, "reaumurias", Form::Reaumuria),
            (joint, "joint-firs", Form::JointFir),
            (med, "joint-firs", Form::JointFir),
            (mormon, "joint-firs", Form::JointFir),
            (pingo, "joint-firs", Form::JointFir),
            (heather, "heaths", Form::Heather),
            (epacrids, "southern heaths", Form::Heather),
            (southern, "southern heaths", Form::Heather),
        ] {
            let plant = cat.plants.iter().find(|r| r.name == p).unwrap_or_else(|| panic!("no plant {p}"));
            assert_eq!((plant.lineage, plant.form, plant.grows_in), (lineage(l), form, Grows::Anywhere), "{p}");
            assert_eq!(ROLES[cat.lineages[lineage(l)].role].name, "dwarf shrub", "{l}");
        }
    }

    #[test]
    fn a_plant_s_ground_is_read_and_a_wrong_one_said() {
        let row = plant_row("spruce");
        let cat = Catalogue::read(&format!("{row}sites = {{ rock = 0, wet = 0.2 }}\n")).unwrap();
        assert_eq!(cat.plants[0].cover, [0.0, 0.5, 0.5, 0.5, 0.2, 0.5]);
        assert!(Catalogue::read(&format!("{row}sites = {{ swamp = 0.2 }}\n")).unwrap_err().contains("swamp"));
        assert!(Catalogue::read(&format!("{row}sites = {{ wet = 2 }}\n")).unwrap_err().contains("share"));
    }

    /// A place's waters that rise over its land in a season (`Place::rises`; Lexi, 8 December
    /// 2026: "Add Amazon") are read month by month and said wrong where a month is under nought,
    /// where they never rise, or where the place says the tides come or a river waters its
    /// floodplain the year round as well. How high they stand is read off the year's curve through
    /// the months' middles (`year_curve`); they are high over half their rise (`HIGH`), and that is the lean part of the year of a
    /// place with no winter (`Place::lean_at`), its two parts at low water and at high water.
    #[test]
    fn a_place_s_rising_waters_are_read_and_a_wrong_one_said() {
        let row = "[[place]]\nname = \"x\"\nbiome = \"rainforest\"\nlatitude = -3\ntemperature = [27,27,27,27,27,27,27,28,28,28,28,27]\nrain = [260,290,320,310,260,110,85,60,70,110,170,220]\n";
        // the Rio Negro's months, from its low in November to its high in June
        let rises = "rises = [3.5, 4.8, 6.5, 8, 9.5, 10, 9, 7, 4.5, 2, 0, 1.5]\n";
        let cat = Catalogue::read(&format!("{row}{rises}")).unwrap();
        let place = &cat.places[0];
        assert_eq!(place.high_water(), 10.0);
        // (its island's sea the sea, as it says no `base`)
        assert_eq!(place.waters(), Waters { desert: false, sea: true, rises: 10.0, hardpan: None, shaded: None });
        // the middle of June and of November, and halfway between June's and July's middles, on
        // the year's curve, which leaves June's high flat: over the straight line's 9.5
        let mid = |m: f32| ((m + 0.5) / 12.0 - 0.976).rem_euclid(1.0);
        assert!((place.water_at(mid(5.0)) - 10.0).abs() < 1e-4 && place.water_at(mid(10.0)).abs() < 1e-4);
        assert!((place.water_at(mid(5.5)) - 9.667).abs() < 1e-3, "{}", place.water_at(mid(5.5)));
        // high from March to August, over five metres; a lean part of the year with no winter
        assert!(!place.has_winter() && place.has_lean());
        let high: Vec<bool> = (0..12).map(|m| place.high_water_at(mid(m as f32))).collect();
        assert_eq!(high, [false, false, true, true, true, true, true, true, false, false, false, false]);
        assert!((0..12).all(|m| place.lean_at(mid(m as f32)) == high[m]));
        assert_eq!(place.seasons(), Some(["at low water", "at high water"]));
        // a place whose waters do not rise has none of it
        let none = Catalogue::read(row).unwrap();
        assert_eq!((none.places[0].high_water(), none.places[0].water_at(0.3), none.places[0].has_lean()), (0.0, 0.0, false));
        assert_eq!((none.places[0].waters(), none.places[0].seasons()), (Waters { sea: true, ..Waters::default() }, None));
        // a month under nought, waters that never rise, and the tides as well
        assert!(Catalogue::read(&format!("{row}rises = [3.5, 5, 6.5, 8, 9.5, 10, 9, 7, 4.5, 2, -1, 1.5]\n")).unwrap_err().contains("nought or more"));
        assert!(Catalogue::read(&format!("{row}rises = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]\n")).unwrap_err().contains("some month's more"));
        assert!(Catalogue::read(&format!("{row}{rises}tides = true\n")).unwrap_err().contains("tides"));
        // a place with a winter keeps its summer and its winter
        assert_eq!(Catalogue::standard().place("Örnsköldsvik").unwrap().seasons(), Some(["in summer", "in winter"]));
    }

    /// Seronera's months (the catalogue's Serengeti), for the tests of a dry season.
    const SERONERA: &str = "[[place]]\nname = \"x\"\nbiome = \"savanna\"\nlatitude = -2.4\ntemperature = [21.9,21.9,21.9,20.7,19.7,19.7,19.7,19.9,20.9,21.9,21.7,21.7]\nrain = [73,90,110,124,62,21,8,17,31,46,90,88]\n";

    /// A catalogue of one plant, "x", drawn as `form`, of a lineage of its own, as every row is,
    /// for a test of what the catalogue reads; what the test adds goes to the plant's row.
    fn plant_row(form: &str) -> String {
        format!("[[lineage]]\nname = \"x\"\nrole = \"broadleaf\"\nage = 10\nsea = \"none\"\nearth = \"europe\"\n[[plant]]\nname = \"x\"\nlineage = \"x\"\nform = \"{form}\"\ncover = 0.5\nsize = [1, 1]\n")
    }

    /// The same of one animal, whose row is `rest`, and what the test adds.
    fn animal_row(rest: &str) -> String {
        format!("[[lineage]]\nname = \"y\"\nrole = \"grazer\"\nage = 10\nsea = \"none\"\nearth = \"europe\"\n[[animal]]\nlineage = \"y\"\n{rest}")
    }

    /// A row may visit a land's coldest months alone (`Animal::visits`; Considering 2 of Lexi's
    /// lists of 14 December): the common crane's winter at Bordeaux, Madrid and Doñana, and not at
    /// Marrakech or London; the sandhill crane's at Sacramento and Santa Fe, a little at Denver,
    /// and not at Phoenix, Los Angeles or Seattle. Madrid's coldest months are from November to
    /// March, Sacramento's from November to the middle of March (`Place::coldest_at`); a visitor
    /// keeps its winter's ground in either part of a year (`Catalogue::homes`), and its row is
    /// that alone. And the beavers of the mild winters seen the year round: London's and
    /// Coalbrookdale's of the Eurasian beaver's second row, whose winter is its summer, the High
    /// Coast's of the first, gone under the ice in winter; Pittsburgh's of both, the second's the
    /// most.
    #[test]
    fn a_visitor_is_there_in_the_coldest_months() {
        let cat = Catalogue::standard();
        let at = |name: &str| cat.places.iter().chain(&cat.stations).find(|p| p.name == name).unwrap_or_else(|| panic!("{name}"));
        let day = |d: f32| (d + 10.0) / 365.0;
        let (madrid, sacramento) = (at("Madrid"), at("Sacramento"));
        assert!([5.0, 40.0, 75.0, 320.0, 350.0].iter().all(|&d| madrid.coldest_at(day(d))) && [105.0, 170.0, 280.0].iter().all(|&d| !madrid.coldest_at(day(d))));
        assert!([15.0, 60.0, 330.0].iter().all(|&d| sacramento.coldest_at(day(d))) && [90.0, 200.0, 300.0].iter().all(|&d| !sacramento.coldest_at(day(d))));
        assert_eq!(madrid.coldest_steps(24), (0..24).map(|k| madrid.coldest_at((k as f32 + 0.5) / 24.0)).collect::<Vec<_>>());
        let row = |name: &str, visits: bool| cat.animals.iter().position(|a| a.name == name && a.visits == visits).unwrap_or_else(|| panic!("{name}"));
        let (crane, sandhill) = (row("common crane", true), row("sandhill crane", true));
        let suits = |k: usize, place: &str| cat.animals[k].suits_place(at(place));
        for (k, there, not) in [(crane, &["Bordeaux", "Madrid", "Doñana"][..], &["Marrakech", "London", "Uppsala"][..]), (sandhill, &["Sacramento", "Santa Fe"], &["Phoenix", "Los Angeles", "Seattle", "Quebec City"])] {
            assert!(there.iter().all(|p| suits(k, p) == 1.0) && not.iter().all(|p| suits(k, p) == 0.0), "{}", cat.animals[k].name);
        }
        assert!(suits(sandhill, "Denver") > 0.0 && suits(sandhill, "Denver") < 0.5);
        let a = &cat.animals[crane];
        assert_eq!(a.summer, [0.0; 6]);
        let homes = |lean: bool| cat.homes(madrid, lean)[crane];
        assert!(homes(false) == homes(true) && homes(false)[Site::Fresh.index()] > 0.0);
        // a visitor gives its winter's ground and its groups then, and nothing else
        let visitor = animal_row("name = \"x\"\nform = \"crane\"\ndensity = 1\nvisits = true\ngroup = [2, 4]\n");
        let ground = "winter = { fresh = 1 }\n";
        assert!(Catalogue::read(&visitor).unwrap_err().contains("visits in the coldest months"));
        assert!(Catalogue::read(&format!("{visitor}{ground}summer = {{ fresh = 1 }}\n")).unwrap_err().contains("no summer"));
        assert!(Catalogue::read(&format!("{visitor}{ground}winter_group = [1, 2]\n")).unwrap_err().contains("winter_group"));
        assert!(Catalogue::read(&animal_row("name = \"x\"\nform = \"crane\"\ndensity = 1\ngroup = [2, 4]\n")).unwrap_err().contains("no summer row"));
        let one = Catalogue::read(&format!("{visitor}{ground}")).unwrap();
        assert!(one.animals[0].visits && one.animals[0].summer == [0.0; 6] && one.animals[0].winter[Site::Fresh.index()] == 1.0);
        // the beavers of the mild winters
        let beavers = |name: &str, place: &str| -> Vec<(bool, f32)> { cat.animals.iter().filter(|a| a.name == name).map(|a| (a.winter == [0.0; 6], a.suits_place(at(place)))).filter(|r| r.1 > 0.0).collect() };
        for place in ["London", "Coalbrookdale"] {
            assert_eq!(beavers("eurasian beaver", place), [(false, 1.0)], "{place}");
        }
        assert_eq!(beavers("eurasian beaver", "Örnsköldsvik"), [(true, 1.0)]);
        let pitt = beavers("american beaver", "Pittsburgh");
        assert!(pitt.len() == 2 && pitt[0].0 && !pitt[1].0 && pitt[1].1 > pitt[0].1, "{pitt:?}");
        assert_eq!(beavers("american beaver", "Quebec City"), [(true, 1.0)]);
    }

    /// A place's lean part read at steps through its year (`Place::lean_steps`, for a game's
    /// animals) is its lean part at each step's middle (`Place::lean_at`), for every real place.
    #[test]
    fn a_place_s_lean_steps_are_its_lean_part() {
        for p in &Catalogue::standard().places {
            for (k, &lean) in p.lean_steps(64).iter().enumerate() {
                assert_eq!(lean, p.lean_at((k as f32 + 0.5) / 64.0), "{} at step {k}", p.name);
            }
        }
    }

    /// A place's dry season, for its animals (`Place::has_dry_season`; Lexi, 8 December 2026:
    /// "Add Amazon, Serengeti, Andalusia, and Mongolia"): its year under Gaussen's line for
    /// `DRY_SEASON` months or more, and wet besides, where it has neither a winter nor waters that
    /// rise over its land. Seronera's June to September, read off the year's curve from about the
    /// 1st of June to the 12th of October; Ouro Preto's and the Sundarbans' too. Not Ballarat's,
    /// whose March alone is dry, nor Cairo's, every month of it dry, nor the lean part of a place
    /// whose winter or high water is its lean part.
    #[test]
    fn a_place_s_dry_season_is_read_from_its_months() {
        let cat = Catalogue::read(SERONERA).unwrap();
        let place = &cat.places[0];
        assert!(place.has_dry_season() && place.has_lean() && !place.has_winter());
        assert_eq!(place.seasons(), Some(["in the rains", "in the dry season"]));
        // dry from the middle of June to the middle of September, wet from October to May
        let mid = |m: f32| ((m + 0.5) / 12.0 - 0.976).rem_euclid(1.0);
        let dry: Vec<bool> = (0..12).map(|m| place.dry_at(mid(m as f32))).collect();
        assert_eq!(dry, [false, false, false, false, false, true, true, true, true, false, false, false]);
        assert!((0..12).all(|m| place.lean_at(mid(m as f32)) == dry[m]));
        // from a little under halfway from May's middle to June's (the 1st of June) to nine
        // tenths of the way from September's to October's (the 12th of October)
        assert!(!place.dry_at(mid(4.4)) && place.dry_at(mid(4.5)));
        assert!(place.dry_at(mid(8.85)) && !place.dry_at(mid(8.95)));
        // two dry months between wet ones are no dry season, nor are twelve
        let two = SERONERA.replace("rain = [73,90,110,124,62,21,8,17,31,46,90,88]", "rain = [73,90,110,124,62,80,8,17,80,46,90,88]");
        let all = SERONERA.replace("rain = [73,90,110,124,62,21,8,17,31,46,90,88]", "rain = [3,3,3,3,3,3,3,3,3,3,3,3]");
        for months in [two, all] {
            let p = &Catalogue::read(&months).unwrap().places[0];
            assert!(!p.has_dry_season() && !p.has_lean() && p.seasons().is_none() && !p.dry_at(mid(6.0)));
        }
        // the catalogue's places: Ouro Preto's and the Sundarbans' dry seasons, the rest none
        let standard = Catalogue::standard();
        for (name, has) in [("Ouro Preto", true), ("Sundarbans", true), ("Ballarat", false), ("Cairo", false), ("Coalbrookdale", false), ("Örnsköldsvik", false), ("Pittsburgh", false), ("Manaus", false), ("Doñana", false)] {
            assert_eq!(standard.place(name).unwrap().has_dry_season(), has, "{name}");
        }
        // a winter's place keeps its winter for its lean part, however dry its months
        let cold = SERONERA.replace("temperature = [21.9,21.9,21.9,20.7,19.7,19.7,19.7,19.9,20.9,21.9,21.7,21.7]", "temperature = [-5,-4,0,5,10,15,18,17,12,6,0,-4]");
        let p = &Catalogue::read(&cold).unwrap().places[0];
        assert!(!p.has_dry_season() && p.has_winter() && p.seasons() == Some(["in summer", "in winter"]));
    }

    /// An animal's homes in a dry season (`Animal::dry`): its `dry` row where the catalogue gives
    /// one, and else its home in the rains, the year round. Its winter's homes and groups, where
    /// the catalogue gives none, are its summer's.
    #[test]
    fn an_animal_s_dry_season_home_is_read() {
        let animal = animal_row("name = \"a\"\nform = \"otter\"\ndensity = 1\nsummer = { dry = 1, fresh = 0.5 }\ngroup = [2, 4]\n");
        let cat = Catalogue::read(&format!("{SERONERA}{animal}dry = {{ fresh = 1, moist = 0.5 }}\n")).unwrap();
        let (a, place) = (&cat.animals[0], &cat.places[0]);
        assert_eq!((a.winter, a.winter_group), (a.summer, a.group));
        assert_eq!(a.dry, Some([0.0, 0.0, 1.0, 0.5, 0.0, 0.0]));
        assert_eq!(cat.homes(place, false)[0], [0.0, 1.0, 0.5, 0.0, 0.0, 0.0]);
        assert_eq!(cat.homes(place, true)[0], [0.0, 0.0, 1.0, 0.5, 0.0, 0.0]);
        // none: its home in the rains in the dry season too
        let none = Catalogue::read(&format!("{SERONERA}{animal}")).unwrap();
        assert_eq!((none.animals[0].dry, none.homes(&none.places[0], true)[0]), (None, none.animals[0].summer));
        // a winter's place keeps its winter rows for its winter, whatever its dry row says
        let cold = SERONERA.replace("temperature = [21.9,21.9,21.9,20.7,19.7,19.7,19.7,19.9,20.9,21.9,21.7,21.7]", "temperature = [-5,-4,0,5,10,15,18,17,12,6,0,-4]");
        let both = Catalogue::read(&format!("{cold}{animal}winter = {{ moist = 1 }}\ndry = {{ fresh = 1 }}\n")).unwrap();
        assert_eq!(both.homes(&both.places[0], true)[0], [0.0, 0.0, 0.0, 1.0, 0.0, 0.0]);
        // a wrong ground or share in its dry row said
        assert!(Catalogue::read(&format!("{SERONERA}{animal}dry = {{ swamp = 1 }}\n")).unwrap_err().contains("swamp"));
        assert!(Catalogue::read(&format!("{SERONERA}{animal}dry = {{ wet = 2 }}\n")).unwrap_err().contains("share"));
    }

    /// A place's hardpan (`Place::hardpan`) is read, its heights over the showcase's sea where the
    /// place is shown as itself in its waters (`Waters::hardpan`), and said wrong where the higher
    /// comes first.
    #[test]
    fn a_place_s_hardpan_is_read_and_a_wrong_one_said() {
        let row = format!("{SERONERA}base = 1500\n");
        let cat = Catalogue::read(&format!("{row}hardpan = [1530, 1600]\n")).unwrap();
        assert_eq!((cat.places[0].hardpan, cat.places[0].waters().hardpan), (Some([1530.0, 1600.0]), Some(Band { heights: Some([30.0, 100.0]), share: 1.0 })));
        assert_eq!(Catalogue::read(&row).unwrap().places[0].waters().hardpan, None);
        assert!(Catalogue::read(&format!("{row}hardpan = [1600, 1530]\n")).unwrap_err().contains("the lower first"));
    }

    /// A place's shaded slopes' forest (`Place::shaded`) is read, its heights over the showcase's
    /// sea in its waters (`Waters::shaded`), falling away from the afternoon's sun in the hemisphere
    /// it is in, and said wrong where the higher comes first.
    #[test]
    fn a_place_s_shaded_slopes_are_read_and_wrong_ones_said() {
        let row = "[[place]]\nname = \"x\"\nbiome = \"steppe\"\nlatitude = 47.7\ntemperature = [-21,-16,-6,3,10,16,19,17,10,1,-10,-19]\nrain = [2,2,3,8,18,37,66,54,23,8,5,3]\nbase = 1180\n";
        let cat = Catalogue::read(&format!("{row}shaded = [1500, 1650]\n")).unwrap();
        let waters = cat.places[0].waters();
        let r = std::f32::consts::FRAC_1_SQRT_2;
        assert_eq!((cat.places[0].shaded, waters.shaded), (Some([1500.0, 1650.0]), Some(Shade { band: Band { heights: Some([320.0, 470.0]), share: 1.0 }, toward: [r, -r] })));
        assert_eq!(Catalogue::read(row).unwrap().places[0].waters().shaded, None);
        assert!(Catalogue::read(&format!("{row}shaded = [1650, 1500]\n")).unwrap_err().contains("the lower first"));
        // south of the equator
        let south = Catalogue::read(&row.replace("latitude = 47.7", "latitude = -47.7")).unwrap();
        assert_eq!(south.places[0].waters().shaded, None);
        let south = Catalogue::read(&format!("{row}shaded = [1500, 1650]\n").replace("latitude = 47.7", "latitude = -47.7")).unwrap();
        assert_eq!(south.places[0].waters().shaded.map(|s| s.toward), Some([r, r]));
    }

    #[test]
    fn a_slot_takes_the_first_plant_whose_chance_it_falls_under() {
        let cat = Catalogue::standard();
        let chances = vec![0.0; cat.plants.len()];
        assert_eq!(cat.pick(&chances, |_| 0.0), None);
        let mut chances = chances;
        chances[2] = 0.5;
        chances[4] = 1.0;
        assert_eq!(cat.pick(&chances, |_| 0.3), Some(2));
        assert_eq!(cat.pick(&chances, |_| 0.7), Some(4));
    }

    /// A plant that would be fewer than one in twenty of what grows on a kind of ground is left out
    /// of that ground (`RARE`; Lexi, 7 December 2026: "If something is rare enough you needn't
    /// represent them in the biome", and "Yes, do judge each ground on its own"). London's
    /// ordinary ground keeps its oak, beech, ash and birch (and under them the hazel and the
    /// holly, of the woods' floor, judged among its plants alone) and leaves out the seven kinds that
    /// would each be about a hundredth of it, and is as thickly grown as before, the kept ones in
    /// the same proportions. Each kind of ground is judged on its own: of the High Coast's months
    /// the rock keeps its juniper, the shore its grey alder and the mire its dwarf shrubs, each too
    /// rare to keep on the ordinary ground, and no ground keeps the rowan or the aspen.
    #[test]
    fn a_plant_rarer_than_one_in_twenty_is_left_out() {
        let cat = Catalogue::standard();
        // how rare among what would live there: one in twenty and more kept, and a lone kind kept
        // however few
        assert_eq!(common(&[10.0, 1.0, 0.0, 0.5]), [true, true, false, false]);
        assert_eq!(common(&[0.001]), [true]);
        assert_eq!(common(&[0.0, 0.0]), [false, false]);
        let names = |kept: &[bool]| -> Vec<String> { cat.plants.iter().zip(kept).filter(|&(_, &k)| k).map(|(p, _)| p.name.clone()).collect() };
        let london = cat.place("London").unwrap().climate();
        assert_eq!(names(&cat.common_plants(&london, Site::Fresh)), ["oak", "beech", "ash", "birch"]);
        assert_eq!(names(&cat.under_kept_on(&london, Site::Fresh).iter().map(|&v| v > 0.0).collect::<Vec<_>>()), ["holly", "hazel"]);
        // the shares the chances come to (`shares_on`)
        let shares_of = |chances: &[f32]| -> Vec<f32> {
            let mut left = 1.0;
            chances
                .iter()
                .map(|&ch| {
                    let s = left * ch;
                    left -= s;
                    s
                })
                .collect()
        };
        let before = cat.shares_on(&london, Site::Fresh);
        let after = shares_of(&cat.living_kept_on(&london, Site::Fresh));
        let sum = |v: &[f32]| v.iter().sum::<f32>();
        assert!((sum(&after) - sum(&before)).abs() < 1e-4, "as thickly grown: {} then {}", sum(&before), sum(&after));
        let at = |name: &str| cat.plants.iter().position(|p| p.name == name).unwrap();
        let (oak, ash) = (at("oak"), at("ash"));
        assert!((after[ash] / after[oak] - before[ash] / before[oak]).abs() < 1e-4);
        for (p, (a, b)) in cat.plants.iter().zip(after.iter().zip(&before)) {
            if ["oak", "beech", "ash", "birch"].contains(&p.name.as_str()) {
                assert!(a > b, "{}: {b} then {a}", p.name);
            } else {
                assert_eq!(*a, 0.0, "{}", p.name);
            }
        }
        // with every kind kept, the chances are as they were
        for s in Site::ALL {
            let (chances, shares) = (cat.living_on(&london, s), cat.shares_on(&london, s));
            for ((&a, &b), &share) in chances_for(&shares).iter().zip(&chances).zip(&shares) {
                assert!(share == 0.0 || (a - b).abs() < 1e-5, "{s:?}: {a} for {b}");
            }
        }
        // each kind of ground on its own: the High Coast's ordinary ground keeps its spruce, pine
        // and birch; the rock its juniper, a quarter of what grows on it, its heather (round 139)
        // and its bracken (its male ferns under the pines and the birches, of the woods' floor),
        // the mire its dwarf shrubs and the shore its grey alder, about a sixth of each, and the
        // mire its sallows too; the mire and the shore their reed, taken first, and the mire its
        // sedges, which leave the shore's sallows too few beside it (round 127), and its cattails
        // (round 151); no ground keeps the rowan or the aspen; and each is as thickly grown as
        // before
        let orn = cat.place("Örnsköldsvik").unwrap();
        let oc = orn.climate();
        let kept = |s: Site| names(&cat.common_plants(&oc, s));
        assert_eq!(kept(Site::Fresh), ["spruce", "pine", "birch"]);
        assert_eq!(kept(Site::Rock), ["pine", "birch", "juniper", "heather", "bracken"]);
        assert_eq!(names(&cat.under_kept_on(&oc, Site::Rock).iter().map(|&v| v > 0.0).collect::<Vec<_>>()), ["male and lady ferns"]);
        assert_eq!(kept(Site::Wet), ["common reed", "cattails", "tussock sedges", "spruce", "pine", "birch", "bog shrubs", "grey and goat willows"]);
        assert_eq!(kept(Site::Shore), ["common reed", "spruce", "pine", "birch", "grey alder"]);
        for s in Site::ALL {
            assert!(kept(s).iter().all(|n| n != "rowan" && n != "aspen"), "{s:?}: {:?}", kept(s));
            let (before, after) = (cat.shares_on(&oc, s), shares_of(&cat.living_kept_on(&oc, s)));
            assert!((sum(&after) - sum(&before)).abs() < 1e-4, "{s:?} as thickly grown: {} then {}", sum(&before), sum(&after));
            assert_eq!(cat.living_kept(&oc)[s.index()], cat.living_kept_on(&oc, s));
        }
    }

    /// A plant of the woods' floor (`in = "woods"`) takes no slot of its own: it stands under a
    /// tree that makes a floor, as far as the floor shows there (`FLOOR`), with the chance a slot
    /// of its own would have given it, and is judged against the floor's other plants alone, not
    /// against the trees (`RARE`). With the hazel and the holly said to be of the woods' floor,
    /// London's ordinary ground keeps both under its oaks, the holly too few among its trees to be
    /// kept before, and grows nothing under a heath, a mangrove or the open ground's plants; the
    /// first layer is as thickly grown as with the two in slots of their own, the slots they would
    /// have taken the other plants', in proportion to theirs, and as thickly with the rare left
    /// out; and a plant said to grow in the open is refused, every plant of a slot of its own
    /// standing there already.
    #[test]
    fn a_plant_of_the_woods_floor_stands_under_the_trees() {
        let cat = &Catalogue::read(&on_the_woods_floor(STANDARD, &[])).unwrap();
        let under = Catalogue::read(&on_the_woods_floor(STANDARD, &["hazel", "holly"])).unwrap();
        let at = |name: &str| cat.plants.iter().position(|p| p.name == name).unwrap();
        let (hazel, holly, oak) = (at("hazel"), at("holly"), at("oak"));
        assert_eq!((under.plants[hazel].grows_in, under.plants[holly].grows_in, under.plants[oak].grows_in), (Grows::InWoods, Grows::InWoods, Grows::Anywhere));
        let london = cat.place("London").unwrap().climate();
        assert!(!cat.common_plants(&london, Site::Fresh)[holly], "the holly too few among London's trees");
        for s in Site::ALL {
            let (first, second, before) = (under.living_on(&london, s), under.under_on(&london, s), cat.living_on(&london, s));
            // (the slots the two would have taken given to the rest, in proportion to theirs)
            let (first_shares, before_shares) = (shares_of(&first), shares_of(&before));
            let sum = |v: &[f32]| v.iter().sum::<f32>();
            let slots: f32 = before_shares.iter().zip(&under.plants).filter(|(_, p)| p.grows_in != Grows::InWoods).map(|(v, _)| v).sum();
            let more = if slots > 0.0 { sum(&before_shares) / slots } else { 0.0 };
            for (i, p) in under.plants.iter().enumerate() {
                if p.grows_in == Grows::InWoods {
                    assert_eq!(first[i], 0.0, "{} on a slot of its own on {s:?}", p.name);
                    assert!((second[i] - before[i] * FLOOR[s.index()]).abs() < 1e-6, "{} under the trees on {s:?}: {} for {}", p.name, second[i], before[i]);
                } else {
                    assert_eq!(second[i], 0.0, "{} under the trees on {s:?}", p.name);
                    assert!((first_shares[i] - before_shares[i] * more).abs() < 1e-5, "{} on {s:?}: {} for {}", p.name, first_shares[i], before_shares[i]);
                }
            }
            // the first layer as thickly grown as with the two in slots of their own, and so with
            // the rare left out
            assert!((sum(&first_shares) - sum(&before_shares)).abs() < 1e-4, "{s:?}: {} for {}", sum(&first_shares), sum(&before_shares));
            assert!((sum(&shares_of(&under.living_kept_on(&london, s))) - sum(&under.shares_on(&london, s))).abs() < 1e-4, "{s:?}");
            assert_eq!(under.under_kept(&london)[s.index()], under.under_kept_on(&london, s));
        }
        // under the oaks of the ordinary ground: both kept, the holly first in the catalogue's order
        let kept = under.under_kept_on(&london, Site::Fresh);
        assert!(kept[holly] > 0.0 && kept[hazel] > 0.0 && kept.iter().enumerate().all(|(i, &v)| v == 0.0 || i == holly || i == hazel), "{kept:?}");
        assert_eq!(under.under(oak, &kept, |_| 0.0), Some(holly));
        assert_eq!(under.under(oak, &kept, |p| if p == holly { 0.99 } else { 0.0 }), Some(hazel));
        assert_eq!(under.under(oak, &kept, |_| 0.99), None);
        for name in ["bog shrubs", "acacia", "keora", "heath and gorse"] {
            assert_eq!(under.under(at(name), &kept, |_| 0.0), None, "nothing under the {name}");
        }
        // of the slots, as many under the trees as the trees and the chances under them say
        let trees: f32 = shares_of(&under.living_kept_on(&london, Site::Fresh)).iter().zip(&under.plants).filter(|(_, p)| habit(p.form).floors()).map(|(v, _)| v).sum();
        let shares = under.under_shares_on(&london, Site::Fresh);
        assert!((shares.iter().sum::<f32>() - trees * (1.0 - kept.iter().fold(1.0, |left, ch| left * (1.0 - ch)))).abs() < 1e-5, "{shares:?}");
        assert!(cat.under_shares_on(&london, Site::Fresh).iter().all(|&v| v == 0.0), "with no plant of the woods' floor, no second layer");
        // a plant said to grow in the open is refused
        // (the row set among the standard catalogue's, whose lineages it is of)
        let row = format!("{STANDARD}\n[[plant]]\nname = \"x\"\nlineage = \"hazels\"\nform = \"hazel\"\ncover = 0.5\nsize = [1, 1]\n");
        assert!(Catalogue::read(&format!("{row}in = \"open\"\n")).unwrap_err().contains("woods"));
        assert_eq!(Catalogue::read(&format!("{row}in = \"woods\"\n")).unwrap().plants.last().unwrap().grows_in, Grows::InWoods);
    }

    /// A plant of the shade's own (`in = "shade"`, Considering 6) stands under the trees as one of
    /// the woods' floor does (`in = "woods"`), and takes no share of the slots from them and gives
    /// none: the rainforest's treelets and giant herbs and Japan's sasa leave the slots of
    /// Manaus, Hanoi, Singapore, Tokyo and Sapporo, and so what is kept of them, as the catalogue
    /// without their rows has them, to the bit, where said to be of the woods' floor they made the
    /// woods thicker (the hundredth round's rule, written for rows that had had slots of their
    /// own); under the trees they stand as they did. A flower said to grow in the shade is
    /// refused: a flower of the woods' floor says so, and its share is of no slot.
    #[test]
    fn a_plant_of_the_shade_leaves_the_woods_as_they_were() {
        // a catalogue's text without the tables of a kind whose own lines have this line (each
        // table's lines running to the first blank line, note or table after it, as
        // `on_the_woods_floor` reads a row's)
        fn leave_out(text: &str, table: &str, line: &str) -> String {
            let head = format!("[[{table}]]\n");
            let mut parts = text.split(head.as_str());
            let mut out = parts.next().unwrap_or_default().to_string();
            for part in parts {
                let end: usize = part.split_inclusive('\n').take_while(|l| !(l.trim().is_empty() || l.starts_with('#') || l.starts_with('['))).map(str::len).sum();
                let (row, rest) = part.split_at(end);
                if !row.contains(line) {
                    out.push_str(&head);
                    out.push_str(row);
                }
                out.push_str(rest);
            }
            out
        }
        // the catalogue's text with its lines ended as `leave_out` and the rows below are written,
        // whatever a checkout's line endings (a Windows one's are \r\n)
        let standard = STANDARD.replace("\r\n", "\n");
        let cat = Catalogue::standard();
        let shade: Vec<usize> = (0..cat.plants.len()).filter(|&i| cat.plants[i].grows_in == Grows::InShade).collect();
        let rest: Vec<usize> = (0..cat.plants.len()).filter(|i| !shade.contains(i)).collect();
        // without their rows, and the two lineages they alone are of; and with them of the woods'
        // floor
        let text = ["name = \"rainforest treelets\"\n", "name = \"gingers and heliconias\"\n"].iter().fold(leave_out(&standard, "plant", "in = \"shade\"\n"), |t, l| leave_out(&t, "lineage", l));
        let without = Catalogue::read(&text).unwrap();
        let woods = Catalogue::read(&standard.replace("in = \"shade\"\n", "in = \"woods\"\n")).unwrap();
        assert_eq!((shade.len(), without.plants.len()), (8, rest.len()));
        assert!(rest.iter().zip(&without.plants).all(|(&i, p)| cat.plants[i].name == p.name));
        let first = |chances: &[f32]| shares_of(chances).iter().zip(&cat.plants).filter(|(_, p)| habit(p.form).floors()).map(|(v, _)| v).sum::<f32>();
        for name in ["Manaus", "Hanoi", "Singapore", "Tokyo", "Sapporo"] {
            let c = land(&cat, name).climate();
            let mut thicker = 0.0f32;
            for s in Site::ALL {
                let (on, off) = (cat.living_on(&c, s), without.living_on(&c, s));
                assert!(shade.iter().all(|&i| on[i] == 0.0), "{name} {s:?}: a plant of the shade on a slot of its own");
                assert!(rest.iter().zip(&off).all(|(&i, &v)| on[i] == v), "{name} {s:?}: the slots not as without the shade's plants");
                let (kept_on, kept_off) = (cat.living_kept_on(&c, s), without.living_kept_on(&c, s));
                assert!(rest.iter().zip(&kept_off).all(|(&i, &v)| kept_on[i] == v), "{name} {s:?}: what is kept not as without them");
                // under the trees as of the woods' floor
                assert_eq!(cat.under_on(&c, s), woods.under_on(&c, s), "{name} {s:?}");
                thicker = thicker.max(first(&woods.living_on(&c, s)) - first(&on));
            }
            let under: f32 = Site::ALL.iter().map(|&s| shade.iter().map(|&i| cat.under_shares_on(&c, s)[i]).sum::<f32>()).sum();
            assert!(under > 0.05, "{name}: the shade's plants under its trees, {under}");
            assert!(thicker > 0.01, "{name}: its woods as thick of the woods' floor's rule, {thicker}");
        }
        // a flower said to grow in the shade is refused
        let flower = standard.replacen("name = \"wood anemones\"\nlineage = \"wood anemones\"\nsites = { fresh = 0.8, moist = 0.7 }\nin = \"woods\"\n", "name = \"wood anemones\"\nlineage = \"wood anemones\"\nsites = { fresh = 0.8, moist = 0.7 }\nin = \"shade\"\n", 1);
        assert_ne!(flower, standard);
        assert!(Catalogue::read(&flower).unwrap_err().contains("wood anemones"));
    }

    /// The standard catalogue's woods' floor: the holly and the hazel, the rhododendrons of four
    /// lands and their wood ferns (`in = "woods"`), and of the shade's own (`in = "shade"`) the
    /// wet tropics' treelets and giant herbs of three realms, Japan's sasa and the Atlantic
    /// forest's melastomes (round 151), stand under the trees. Uppsala's,
    /// Białowieża's and Quebec City's hollows kept no fern among their trees, too few of all that
    /// grows there (`RARE`); under the trees they keep them, as London's ordinary ground keeps its
    /// holly.
    #[test]
    fn the_woods_floor_keeps_its_ferns_under_the_trees() {
        let (cat, none) = (Catalogue::standard(), Catalogue::read(&on_the_woods_floor(STANDARD, &[])).unwrap());
        let floor: Vec<&str> = cat.plants.iter().filter(|p| p.grows_in.under()).map(|p| p.name.as_str()).collect();
        let shade: Vec<&str> = cat.plants.iter().filter(|p| p.grows_in == Grows::InShade).map(|p| p.name.as_str()).collect();
        let rhododendrons = ["rosebay and mountain laurel", "pacific rhododendron and salal", "japanese azaleas and rhododendrons", "dahurian rhododendron"];
        let ferns = ["male and lady ferns", "christmas, cinnamon and ostrich ferns", "sword and lady ferns", "hard and shield ferns"];
        let tropics = ["melastomes and wild coffees", "wild coffees and rinoreas", "melastomes and custard apples", "heliconias and arrowroots", "arrowroots and gingers", "gingers and wild bananas"];
        let atlantic = "melastomes of the Atlantic forest";
        assert_eq!(floor, [&["holly", "hazel"][..], &rhododendrons, &ferns, &tropics, &["sasa", atlantic]].concat());
        assert_eq!(shade, [&tropics[..], &["sasa", atlantic]].concat(), "the shade's own");
        let row = |name: &str| cat.plants.iter().position(|p| p.name == name).unwrap();
        for (name, fern) in [("Uppsala", ferns[0]), ("Białowieża", ferns[0]), ("Quebec City", ferns[1])] {
            let (c, f) = (land(cat, name).climate(), row(fern));
            assert!(!none.common_plants(&c, Site::Moist)[f], "{fern} kept among {name}'s trees before");
            let under = cat.under_shares_on(&c, Site::Moist)[f];
            assert!(cat.under_kept_on(&c, Site::Moist)[f] > 0.0 && under > 0.1, "{fern} under {name}'s trees: {under}");
        }
        let (london, holly) = (land(cat, "London").climate(), row("holly"));
        assert!(!none.common_plants(&london, Site::Fresh)[holly] && cat.under_kept_on(&london, Site::Fresh)[holly] > 0.0);
    }

    /// An animal of which fewer than one would live to every ten square kilometres of a place's
    /// land is left out of the place (`SCARCE`; Lexi, 7 December 2026: "Go with whichever one you
    /// think makes more sense"), by how many live there and not by their share of its animals. The
    /// otter, about one to every sixty square kilometres of the High Coast's land and of the
    /// Severn's, is left out of both, and the capybara and the peccary of Ouro Preto are kept; a
    /// land all mire and shore keeps the otter; and an animal added, however many of it live
    /// there, leaves the others as they were, where by its share it would have taken the fox from
    /// the High Coast.
    #[test]
    fn an_animal_fewer_than_one_to_ten_square_kilometres_is_left_out() {
        let cat = Catalogue::standard();
        let names = |cat: &Catalogue, kept: &[bool]| -> Vec<String> { cat.animals.iter().zip(kept).filter(|&(_, &k)| k).map(|(a, _)| a.name.clone()).collect() };
        let animals = |cat: &Catalogue, place: &Place, km2: &[f32; 6]| names(cat, &cat.common_animals(place, km2));
        // by the square kilometres of each kind of ground, the High Coast's as the showcase has
        // it: fresh ground the most, a quarter dry, about a seventh rock, a fiftieth each mire and
        // shore; the otter lives along the water's edge, and on that land it would be one to every
        // sixty-odd square kilometres; on a land all mire and shore, one to every three (the
        // beaver, by the same water, eight times as many, is kept on both, and the greylag and
        // the Canada goose, which graze its meadows and its shores)
        let land = [15.0, 27.0, 43.0, 10.0, 2.0, 2.0];
        let orn = cat.place("Örnsköldsvik").unwrap();
        let kept = ["moose", "roe deer", "fox", "mountain hare", "eurasian beaver", "greylag goose", "canada goose", "capercaillie", "black grouse", "hazel grouse"];
        assert_eq!(animals(&cat, orn, &land), kept);
        assert_eq!(animals(&cat, orn, &[0.0, 0.0, 0.0, 0.0, 5.0, 5.0]), ["moose", "roe deer", "fox", "otter", "mountain hare", "common crane", "eurasian beaver", "greylag goose", "canada goose", "capercaillie", "black grouse", "hazel grouse"]);
        // as many of it to a square kilometre however large the land
        assert_eq!(animals(&cat, orn, &land.map(|v| v * 40.0)), kept);
        // (and the Severn's beaver since round 155, of the mild winters' row, as many as by the
        // High Coast's water: the otter by the same water too few still; and its black grouse
        // since round 163)
        let (coal, op) = (cat.place("Coalbrookdale").unwrap(), cat.place("Ouro Preto").unwrap());
        assert_eq!(animals(&cat, coal, &[17.0, 27.0, 40.0, 12.0, 1.0, 3.0]), ["roe deer", "fox", "rabbit", "brown hare", "pheasant", "eurasian beaver", "greylag goose", "canada goose", "black grouse"]);
        // an animal as common as ten to the square kilometre added to the High Coast's: by its
        // share of the animals the fox would be fewer than one in twenty of them, but as many
        // foxes live there as before, and they are kept
        let mut more = cat.clone();
        let mut many = more.animals.iter().find(|a| a.name == "roe deer").unwrap().clone();
        many.name = "many".into();
        many.density = 10.0;
        many.summer = [1.0; 6];
        more.animals.push(many);
        assert_eq!(animals(&more, orn, &land), [&kept[..], &["many"]].concat());
        let fox = more.animals.iter().find(|a| a.name == "fox").unwrap();
        let would = |a: &Animal| -> f32 { Site::ALL.into_iter().map(|s| a.density * land[s.index()] * a.home(s, false) * a.suits_place(orn)).sum() };
        let all: f32 = more.animals.iter().map(would).sum();
        assert!(would(fox) < RARE * all, "the fox {} of {all}", would(fox));
        assert_eq!(animals(&cat, op, &[20.0, 33.0, 29.0, 15.0, 1.0, 3.0]), ["capybara", "collared peccary"]);
    }


    /// Every plant, flower and animal says how cold, how hot and how dry a climate it lives in
    /// (Stella, 20 December 2026: "just make sure it's following like the real climate and all the
    /// real planets and stuff"). On a planet no realm keeps a row out, and its limits are all that
    /// keep it to its own climates: a row that said none of one kind went everywhere of that kind,
    /// as the emu, which said none, stood in the tundra of planet 7's north. Each is the real
    /// extreme of the row's range, the driest place it lives in being a desert's river for a reed
    /// or an otter, whose water is the river's and not the rain's.
    #[test]
    fn every_row_says_how_cold_how_hot_and_how_dry_it_lives() {
        let cat = Catalogue::standard();
        let says = |[c, w, g, wet, dm]: [Option<[f32; 2]>; 5]| {
            let cold = c.is_some_and(|c| c[0] > -90.0) || w.is_some_and(|w| w[0] > -90.0) || g.is_some_and(|g| g[0] > 0.0);
            let heat = w.is_some_and(|w| w[1] < 90.0) || c.is_some_and(|c| c[1] < 90.0);
            let dry = wet.is_some_and(|w| w[0] > 0.0) || dm.is_some_and(|d| d[1] < 12.0);
            [cold, heat, dry]
        };
        let mut lacking = Vec::new();
        for (name, limits) in cat.plants.iter().map(|p| (&p.name, [p.coldest, p.warmest, p.growing, p.wetness, p.dry_months]))
            .chain(cat.flowers.iter().map(|f| (&f.name, [f.coldest, f.warmest, f.growing, f.wetness, f.dry_months])))
            .chain(cat.animals.iter().map(|a| (&a.name, [a.coldest, a.warmest, a.growing, a.wetness, a.dry_months])))
        {
            let s = says(limits);
            if s.contains(&false) {
                lacking.push(format!("{name} ({})", ["cold", "heat", "dry"].iter().zip(s).filter(|(_, h)| !h).map(|(k, _)| *k).collect::<Vec<_>>().join(", ")));
            }
        }
        assert!(lacking.is_empty(), "rows with no limit of a kind: {lacking:?}");
    }

    /// Neither the emu nor the echidna lives where the winter freezes, on a planet as on the Earth:
    /// Örnsköldsvik's months, its realm left out as a planet's are, keep neither, and Ballarat's
    /// keep both.
    #[test]
    fn the_emu_and_the_echidna_keep_out_of_the_cold_north() {
        let cat = Catalogue::standard();
        let bare = |name: &str| Climate { realm: None, region: None, ..cat.place(name).unwrap().climate() };
        for animal in ["emu", "echidna"] {
            let a = cat.animals.iter().find(|a| a.name == animal).unwrap();
            assert_eq!(a.suits(&bare("Örnsköldsvik")), 0.0, "the {animal} at Örnsköldsvik");
            assert_eq!(a.suits(&bare("Ballarat")), 1.0, "the {animal} at Ballarat");
        }
    }
}
