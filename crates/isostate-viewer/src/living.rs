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
//! and `Catalogue::living` says, plant by plant, what share of the ground's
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

use isostate_gen::flora::Form;
use serde::Deserialize;

/// The catalogue the game has built in.
pub const STANDARD: &str = include_str!("../assets/living.toml");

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
/// is all `Fresh`, the ordinary ground a climate's plants are told by.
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

/// How a real place's land is painted where the showcase shows it as itself (terrain.wesl
/// `place_ground`): each kind of ground in the colours of its own sort of land (the look file's
/// `[biome_ground]`, by this one's name).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GroundLook {
    /// the High Coast's: granite, lichen heaths, moss under the spruce, mires
    Boreal,
    /// an English wood's: limestone and its grass, the woods' floor with its bluebells, meadows
    Broadleaf,
    /// Brazil's highlands: quartzite ridges, campo grass straw in the dry winter, red earth
    TropicalHighland,
}

impl GroundLook {
    pub const ALL: [GroundLook; 3] = [GroundLook::Boreal, GroundLook::Broadleaf, GroundLook::TropicalHighland];

    pub fn name(self) -> &'static str {
        match self {
            GroundLook::Boreal => "boreal",
            GroundLook::Broadleaf => "broadleaf",
            GroundLook::TropicalHighland => "tropical highland",
        }
    }

    pub fn named(name: &str) -> Option<GroundLook> {
        GroundLook::ALL.into_iter().find(|g| g.name() == name)
    }

    /// Its number for the ground's shader (terrain.wesl `place_ground`).
    pub fn index(self) -> usize {
        self as usize
    }
}

/// The parts of the world whose animals are their own (the WWF's realms): an animal that names
/// its realms lives only in a place of one of them, whatever its climate.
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
    /// what it asks of the climate, each the least and the most (`Climate`'s fields)
    pub coldest: Option<[f32; 2]>,
    pub warmest: Option<[f32; 2]>,
    pub growing: Option<[f32; 2]>,
    pub wetness: Option<[f32; 2]>,
    pub dry_months: Option<[f32; 2]>,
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
    /// winter (the place's winter: `Place::winter_at`)
    pub summer: [f32; 6],
    pub winter: [f32; 6],
    /// in winter, the share of them left for each degree a spot is colder than the place's months
    /// (sites.rs `cold_at`): the snow lies deeper on the heights and drives the deer and the moose
    /// down to the valleys; 1 for those it does not
    pub winter_cold: f32,
    /// how many keep together, the least and the most, in summer and in winter
    pub group: [u32; 2],
    pub winter_group: [u32; 2],
    /// in summer, a mother's young with her, at this size (1 grown), or none where they are not
    /// drawn apart
    pub young: Option<f32>,
    /// the realms it lives in; none, wherever its climate suits it
    pub realms: Vec<Realm>,
    /// what it asks of the climate, as a plant does (`Plant`)
    pub coldest: Option<[f32; 2]>,
    pub warmest: Option<[f32; 2]>,
    pub growing: Option<[f32; 2]>,
    pub wetness: Option<[f32; 2]>,
    pub dry_months: Option<[f32; 2]>,
}

/// One drawn animal stands for this many that live there: drawn larger than the game's horses
/// (showcase/wilds.rs `SHOWN`), as many as live would crowd the land.
pub const DRAWN: f32 = 10.0;

impl Animal {
    /// How well a climate suits it, 0 to 1, as a plant's (`Plant::suits`).
    pub fn suits(&self, c: &Climate) -> f32 {
        within([self.coldest, self.warmest, self.growing, self.wetness, self.dry_months], c)
    }

    /// Whether it lives in a place's part of the world: any, where either says none.
    pub fn lives_in(&self, place: &Place) -> bool {
        self.realms.is_empty() || place.realm.is_none_or(|r| self.realms.contains(&r))
    }

    /// How well a place suits it, 0 to 1: its climate, where it is of the place's realm.
    pub fn suits_place(&self, place: &Place) -> f32 {
        if self.lives_in(place) { self.suits(&place.climate()) } else { 0.0 }
    }

    /// How far a kind of ground is its home in summer or in winter.
    pub fn home(&self, site: Site, winter: bool) -> f32 {
        if winter { self.winter[site.index()] } else { self.summer[site.index()] }
    }

    /// How many there are to a group, on the mean.
    pub fn mean_group(&self, winter: bool) -> f32 {
        let [a, b] = if winter { self.winter_group } else { self.group };
        (a + b) as f32 * 0.5
    }
}

/// A place: a climate, and the biome it stands for.
#[derive(Clone, Debug)]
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
    /// how its land is painted where it is shown as itself, if the catalogue says
    pub ground: Option<GroundLook>,
    /// its part of the world, for its animals, if the catalogue says
    pub realm: Option<Realm>,
}

/// Below this mean temperature (°C) a place is in its winter, as its animals are: in their
/// winter coats and on their winter ground. At Örnsköldsvik from about the end of October to the
/// start of April, as its snow lies on the low ground (terrain.wesl `biome_state`) give or take
/// a fortnight: the deer and the fox change their coats ahead of the snow.
pub const WINTER_BELOW: f32 = 2.0;

impl Place {
    pub fn climate(&self) -> Climate {
        Climate::of(self.latitude, &self.temperature, &self.rain)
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

    /// The mean temperature at a phase of the year (0 midwinter, 0.5 midsummer), read between the
    /// months' middles as the ground's shader reads it (terrain.wesl `biome_look`).
    pub fn temperature_at(&self, phase: f32) -> f32 {
        month_at(&self.temperature, phase)
    }

    /// When the broadleaf trees come into leaf here, turn, are gold and are bare, from its
    /// months (`Leafing`), or none where they do not go through the year so. Where the winter
    /// is cold (the coldest month under `Leafing::MILD`) they go by its warmth, and a mild
    /// winter's trees shed all the same: each mark is set no lower than the coldest month lets
    /// the year pass it (Coalbrookdale's coldest month is 4.3 °C; its oaks are bare by early
    /// December). Where it is not they go by the dry season (`Place::dry_year`). None where the
    /// year is never warm enough to leaf in, or never cold or dry enough to shed in.
    pub fn leafing(&self) -> Option<Leafing> {
        let coldest = self.temperature.iter().cloned().fold(f32::MAX, f32::min);
        if coldest >= Leafing::MILD {
            return self.dry_year();
        }
        let bare = Leafing::BARE.max(coldest + 1.0);
        let gold = Leafing::GOLD.max(bare + 1.5);
        let turn = Leafing::TURN.max(gold + 1.0);
        let out = Leafing::OUT.max(bare + 1.0);
        year_of(|phase| self.temperature_at(phase), [out, turn, gold, bare])
    }

    /// The broadleaves' year by the dry season, where the winter is too mild to shed in (Ouro
    /// Preto's, whose ipê is bare and in flower in August): by how full the ground's store of water
    /// is (`Leafing::STORE`), each month's rain going in and its evaporation (Thornthwaite's, as
    /// `Climate::of` works it out) coming out. The leaves turn as the store empties, are at their
    /// dullest and are down as it runs dry, and come out as the rains fill it again
    /// (`Leafing::WET`). None where it never runs that low.
    pub fn dry_year(&self) -> Option<Leafing> {
        let evaporation = thornthwaite(&self.temperature, self.latitude);
        let mut store = Leafing::STORE;
        let mut ends = [0.0f32; 12];
        // round the year three times, so that January starts from the December before it
        for _ in 0..3 {
            for m in 0..12 {
                store = (store + self.rain[m] - evaporation[m]).clamp(0.0, Leafing::STORE);
                ends[m] = store / Leafing::STORE;
            }
        }
        // how full it is in the middle of each month: halfway from the month before's end to its own
        let middles: [f32; 12] = std::array::from_fn(|m| 0.5 * (ends[(m + 11) % 12] + ends[m]));
        year_of(|phase| month_at(&middles, phase), Leafing::WET)
    }

    /// The year the ground goes green and rests by, where that is the dry season's (the trees'
    /// year by the water in the ground, `dry_year`, where the winter is too mild to shed in): its
    /// grass is green from a little after the trees come out, as the rains fill the ground, until
    /// they turn, and resting by the time they are down (terrain.wesl `by_its_water`). A month's
    /// rain as it comes would green Ouro Preto's campo with September's first showers, a month
    /// before the ground has the water for it. None where the ground goes by each month's warmth
    /// and rain, as it does where the winter is cold.
    pub fn ground_year(&self) -> Option<Leafing> {
        let coldest = self.temperature.iter().cloned().fold(f32::MAX, f32::min);
        (coldest >= Leafing::MILD).then(|| self.dry_year()).flatten()
    }
}

/// Twelve months' values at a phase of the year (0 midwinter, the 21st of December), read between
/// the months' middles.
fn month_at(months: &[f32; 12], phase: f32) -> f32 {
    let mp = (phase + 0.976).rem_euclid(1.0) * 12.0 - 0.5;
    let f = mp.floor();
    let a = (f as i32).rem_euclid(12) as usize;
    let t = mp - f;
    months[a] + (months[(a + 1) % 12] - months[a]) * t
}

/// A year of the leaves from something read through it (`at`, by the phase of the year): out where
/// it rises past the first mark, then turning, gold and bare where it falls past the others in turn.
fn year_of(at: impl Fn(f32) -> f32, [out_at, turn_at, gold_at, bare_at]: [f32; 4]) -> Option<Leafing> {
    const STEPS: usize = 1460;
    let at = |k: usize| at(k as f32 / STEPS as f32);
    // the first step after `from` (round the year) where the reading passes `t`, going up or down
    let passes = |from: usize, t: f32, up: bool| {
        (1..=STEPS).map(|d| (from + d) % STEPS).find(|&k| {
            let (a, b) = (at((k + STEPS - 1) % STEPS), at(k));
            if up { a < t && b >= t } else { a > t && b <= t }
        })
    };
    let out = passes(0, out_at, true)?;
    let turn = passes(out, turn_at, false)?;
    let gold = passes(turn, gold_at, false)?;
    let bare = passes(gold, bare_at, false)?;
    let ph = |k: usize| k as f32 / STEPS as f32;
    // in order round the year from the leaves coming out
    let unwrap = |k: usize| if k < out { ph(k) + 1.0 } else { ph(k) };
    let year = Leafing { out: ph(out), turn: unwrap(turn), gold: unwrap(gold), bare: unwrap(bare) };
    // (and all within the year: bare before they are out again)
    (year.turn < year.gold && year.gold < year.bare && year.bare < year.out + 1.0).then_some(year)
}

/// A place's year of the broadleaf trees, as phases of the year (0 midwinter, 0.5 midsummer; past
/// 1 for the next year's): the leaves come out when the mean temperature rises past `OUT` in
/// spring, hold their summer green until it falls past `TURN`, are at their gold at `GOLD` and down
/// at `BARE`. At Örnsköldsvik that is about 20 May, 14 and 28 September and 14 October, as its
/// birches do; at Coalbrookdale about 20 April, 19 October, 14 November and the start of December.
/// Where the winter is mild they go by the dry season instead (`Place::dry_year`): at Ouro Preto
/// they turn at the end of May, are down in early August and out again in early October.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Leafing {
    pub out: f32,
    pub turn: f32,
    pub gold: f32,
    pub bare: f32,
}

impl Leafing {
    pub const OUT: f32 = 9.0;
    pub const TURN: f32 = 10.0;
    pub const GOLD: f32 = 7.0;
    pub const BARE: f32 = 4.0;
    /// A place whose coldest month is this warm (°C) has no winter its broadleaves shed in: they
    /// go by its dry season, if it has one.
    pub const MILD: f32 = 10.0;
    /// The water the ground holds where the roots are, mm: Thornthwaite and Mather's store, as
    /// a metre of loam holds.
    pub const STORE: f32 = 100.0;
    /// How full the store is, of `STORE`, when the dry season's leaves come out as it fills again,
    /// turn, are at their dullest and are down as it empties.
    pub const WET: [f32; 4] = [0.3, 0.8, 0.45, 0.2];
    /// The same moments in the island's own year of the leaves (isostate-gen's `trees::in_leaf`
    /// and the foliage's `tint`): out, summer's end, gold, bare.
    pub const ISLAND: [f32; 4] = [0.19, 0.66, 0.78, 0.84];

    /// The phase of the island's own year at which its broadleaves look as this place's do at a
    /// phase of the year: so that the trees of a real place's land, drawn by the island's leaves,
    /// come out, turn and fall when the place's do.
    pub fn island_phase(&self, phase: f32) -> f32 {
        let mine = [self.out, self.turn, self.gold, self.bare, self.out + 1.0];
        let theirs = [Self::ISLAND[0], Self::ISLAND[1], Self::ISLAND[2], Self::ISLAND[3], Self::ISLAND[0] + 1.0];
        let mut p = phase.rem_euclid(1.0);
        if p < self.out {
            p += 1.0;
        }
        let i = (0..4).find(|&i| p < mine[i + 1]).unwrap_or(3);
        let t = (p - mine[i]) / (mine[i + 1] - mine[i]).max(1e-6);
        (theirs[i] + (theirs[i + 1] - theirs[i]) * t).rem_euclid(1.0)
    }
}

/// The catalogue: its plants in the order they are tried, and its places.
#[derive(Clone, Debug)]
pub struct Catalogue {
    pub plants: Vec<Plant>,
    pub places: Vec<Place>,
    pub animals: Vec<Animal>,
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
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AnimalRow {
    name: String,
    form: String,
    density: f32,
    summer: std::collections::BTreeMap<String, f32>,
    winter: std::collections::BTreeMap<String, f32>,
    #[serde(default = "one")]
    winter_cold: f32,
    group: [u32; 2],
    winter_group: [u32; 2],
    young: Option<f32>,
    #[serde(default)]
    realms: Vec<String>,
    coldest: Option<[f32; 2]>,
    warmest: Option<[f32; 2]>,
    growing: Option<[f32; 2]>,
    wetness: Option<[f32; 2]>,
    dry_months: Option<[f32; 2]>,
}

fn one() -> f32 {
    1.0
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PlantRow {
    name: String,
    form: String,
    cover: f32,
    #[serde(default)]
    sites: std::collections::BTreeMap<String, f32>,
    size: [f32; 2],
    coldest: Option<[f32; 2]>,
    warmest: Option<[f32; 2]>,
    growing: Option<[f32; 2]>,
    wetness: Option<[f32; 2]>,
    dry_months: Option<[f32; 2]>,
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
    ground: Option<String>,
    realm: Option<String>,
}

/// A realm of the catalogue's by its name, or what is wrong with it (`who` is what names it).
fn realm_named(name: &str, who: &str) -> Result<Realm, String> {
    Realm::named(name).ok_or_else(|| format!("{who} lives in \"{name}\", which is none of {}", Realm::ALL.map(|r| r.name()).join(", ")))
}

impl Catalogue {
    /// Read a catalogue from its text, saying what is wrong with it if anything is.
    pub fn read(text: &str) -> Result<Catalogue, String> {
        let file: File = toml::from_str(text).map_err(|e| e.to_string())?;
        let mut plants = Vec::new();
        for p in file.plant {
            let form = Form::named(&p.form).ok_or_else(|| format!("the plant \"{}\" is drawn as \"{}\", which is no form of flora.rs", p.name, p.form))?;
            let mut cover = [p.cover; 6];
            for (site, &c) in &p.sites {
                let s = Site::named(site).ok_or_else(|| format!("the plant \"{}\" names the ground \"{site}\", which is none of rock, dry, fresh, moist, wet and shore", p.name))?;
                cover[s.index()] = c;
            }
            if let Some(c) = cover.iter().find(|c| !(0.0..=1.0).contains(*c)) {
                return Err(format!("the plant \"{}\" has a cover of {c}: it is a share, 0 to 1", p.name));
            }
            plants.push(Plant { name: p.name, form, cover, size: p.size, coldest: p.coldest, warmest: p.warmest, growing: p.growing, wetness: p.wetness, dry_months: p.dry_months });
        }
        let mut places = Vec::new();
        for p in file.place {
            let biome = Biome::named(&p.biome).ok_or_else(|| format!("the place \"{}\" stands for \"{}\", which is none of the globe's biomes", p.name, p.biome))?;
            let ground = match &p.ground {
                Some(g) => Some(GroundLook::named(g).ok_or_else(|| format!("the place \"{}\" is painted as \"{g}\", which is none of {}", p.name, GroundLook::ALL.map(|g| g.name()).join(", ")))?),
                None => None,
            };
            let realm = match &p.realm {
                Some(r) => Some(realm_named(r, &format!("the place \"{}\"", p.name))?),
                None => None,
            };
            places.push(Place { name: p.name, biome, latitude: p.latitude, temperature: p.temperature, rain: p.rain, height: p.height, base: p.base, ground, realm });
        }
        let mut animals = Vec::new();
        for a in file.animal {
            let form = isostate_gen::fauna::Form::named(&a.form).ok_or_else(|| format!("the animal \"{}\" is drawn as \"{}\", which is no form of fauna.rs", a.name, a.form))?;
            let homes = |map: &std::collections::BTreeMap<String, f32>| -> Result<[f32; 6], String> {
                let mut h = [0.0; 6];
                for (site, &v) in map {
                    let s = Site::named(site).ok_or_else(|| format!("the animal \"{}\" names the ground \"{site}\", which is none of rock, dry, fresh, moist, wet and shore", a.name))?;
                    if !(0.0..=1.0).contains(&v) {
                        return Err(format!("the animal \"{}\" is at home on {site} by {v}: it is a share, 0 to 1", a.name));
                    }
                    h[s.index()] = v;
                }
                Ok(h)
            };
            let (summer, winter) = (homes(&a.summer)?, homes(&a.winter)?);
            let realms = a.realms.iter().map(|r| realm_named(r, &format!("the animal \"{}\"", a.name))).collect::<Result<Vec<_>, _>>()?;
            for (what, [lo, hi]) in [("group", a.group), ("winter_group", a.winter_group)] {
                if lo == 0 || hi < lo {
                    return Err(format!("the animal \"{}\" keeps in a {what} of {lo} to {hi}: at least one, and the least first", a.name));
                }
            }
            animals.push(Animal {
                name: a.name,
                form,
                density: a.density,
                summer,
                winter,
                winter_cold: a.winter_cold,
                group: a.group,
                winter_group: a.winter_group,
                young: a.young,
                realms,
                coldest: a.coldest,
                warmest: a.warmest,
                growing: a.growing,
                wetness: a.wetness,
                dry_months: a.dry_months,
            });
        }
        Ok(Catalogue { plants, places, animals })
    }

    /// The catalogue the game has built in.
    pub fn standard() -> &'static Catalogue {
        static C: std::sync::OnceLock<Catalogue> = std::sync::OnceLock::new();
        C.get_or_init(|| Catalogue::read(STANDARD).unwrap_or_else(|e| panic!("the built-in catalogue of living things: {e}")))
    }

    /// The place of the catalogue that stands for a biome.
    #[allow(dead_code)]
    pub fn place_for(&self, b: Biome) -> Option<&Place> {
        self.places.iter().find(|p| p.biome == b)
    }

    /// For each plant, in order, the chance that it takes a slot of ordinary ground the plants
    /// before it have left, in a climate: how well the climate suits it, times its cover.
    pub fn living(&self, c: &Climate) -> Vec<f32> {
        self.living_on(c, Site::Fresh)
    }

    /// The same on a kind of ground: how well the climate suits each plant, times its cover there.
    pub fn living_on(&self, c: &Climate, site: Site) -> Vec<f32> {
        self.plants.iter().map(|p| p.suits(c) * p.cover[site.index()]).collect()
    }

    /// The chances on each kind of ground in turn, in `Site`'s order.
    pub fn living_on_each(&self, c: &Climate) -> [Vec<f32>; 6] {
        Site::ALL.map(|s| self.living_on(c, s))
    }

    /// The place of the catalogue of this name, if there is one.
    #[cfg(test)]
    pub fn place(&self, name: &str) -> Option<&Place> {
        self.places.iter().find(|p| p.name == name)
    }

    /// What stands on a slot: each plant in turn takes it with its chance (`living`), by a
    /// number of the slot's own for each (`coin(i)`, 0 to 1); the first that does stands.
    pub fn pick(&self, chances: &[f32], coin: impl Fn(usize) -> f32) -> Option<usize> {
        chances.iter().enumerate().find(|&(i, &ch)| ch > 0.0 && coin(i) < ch).map(|(i, _)| i)
    }

    /// The share of the ground's slots each plant comes to stand on, in order, once the
    /// ones before it have taken theirs.
    #[allow(dead_code)]
    pub fn shares(&self, c: &Climate) -> Vec<f32> {
        self.shares_on(c, Site::Fresh)
    }

    /// The same on a kind of ground.
    #[allow(dead_code)]
    pub fn shares_on(&self, c: &Climate, site: Site) -> Vec<f32> {
        let mut left = 1.0;
        self.living_on(c, site)
            .into_iter()
            .map(|ch| {
                let s = left * ch;
                left -= s;
                s
            })
            .collect()
    }
}

/// How soft each limit's edge is: a plant is at home inside its limits and thins out over
/// this much beyond each.
pub const EDGES: Climate = Climate { coldest: 3.0, warmest: 2.0, mean: 0.0, rain: 0.0, growing: 200.0, wetness: 0.12, dry_months: 1.0 };

impl Plant {
    /// How well a climate suits it, 0 to 1: each limit it has, eased over its edge.
    pub fn suits(&self, c: &Climate) -> f32 {
        within([self.coldest, self.warmest, self.growing, self.wetness, self.dry_months], c)
    }
}

/// How well a climate suits limits (coldest, warmest, growing, wetness and dry months, each the
/// least and the most or none), 0 to 1: each limit eased over its edge (`EDGES`).
fn within(limits: [Option<[f32; 2]>; 5], c: &Climate) -> f32 {
    let limit = |range: Option<[f32; 2]>, v: f32, edge: f32| -> f32 {
        let Some([lo, hi]) = range else { return 1.0 };
        let ease = |d: f32| (d / edge + 1.0).clamp(0.0, 1.0);
        ease(v - lo).min(ease(hi - v))
    };
    let [coldest, warmest, growing, wetness, dry_months] = limits;
    limit(coldest, c.coldest, EDGES.coldest) * limit(warmest, c.warmest, EDGES.warmest) * limit(growing, c.growing, EDGES.growing) * limit(wetness, c.wetness, EDGES.wetness) * limit(dry_months, c.dry_months, EDGES.dry_months)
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
    /// months whose rain (mm) is under twice their mean (°C)
    pub dry_months: f32,
}

const DAYS: [f32; 12] = [31.0, 28.25, 31.0, 30.0, 31.0, 30.0, 31.0, 31.0, 30.0, 31.0, 30.0, 31.0];
/// The tilt of the axis, degrees: the globe's (`Settings`), Earth's.
const TILT: f32 = 23.44;

impl Climate {
    pub fn of(latitude: f32, t: &[f32; 12], p: &[f32; 12]) -> Climate {
        let coldest = t.iter().cloned().fold(f32::MAX, f32::min);
        let warmest = t.iter().cloned().fold(f32::MIN, f32::max);
        let mean = t.iter().sum::<f32>() / 12.0;
        let rain: f32 = p.iter().sum();
        let growing = (0..12).map(|m| (t[m] - 5.0).max(0.0) * DAYS[m]).sum();
        let evaporation: f32 = thornthwaite(t, latitude).iter().sum();
        let wetness = if evaporation > 1.0 { rain / evaporation } else { 10.0 };
        let dry_months = (0..12).filter(|&m| p[m] < 2.0 * t[m]).count() as f32;
        Climate { coldest, warmest, mean, rain, growing, wetness: wetness.min(10.0), dry_months }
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
/// April to September in the north. (Nothing calls it yet: the showcase's districts are given their
/// biome, and the test holds each to this rule; a spot of the globe will be given its biome by it.)
#[allow(dead_code)]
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
        assert!((gold - Leafing::ISLAND[2]).abs() < 1e-4, "{gold}");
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
        assert!(Catalogue::read("[[plant]]\nname = \"x\"\nform = \"baobab\"\ncover = 0.5\nsize = [1, 1]\n").unwrap_err().contains("baobab"));
        assert!(Catalogue::read("[[place]]\nname = \"x\"\nbiome = \"swamp\"\nlatitude = 0\ntemperature = [0,0,0,0,0,0,0,0,0,0,0,0]\nrain = [0,0,0,0,0,0,0,0,0,0,0,0]\n").unwrap_err().contains("swamp"));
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
        assert!(share(&s, "acacia") == 0.0 && share(&s, "oak and beech") == 0.0, "{s:?}");
        let s = shares_at("Bamako");
        assert!(share(&s, "acacia") > 0.15 && share(&s, "rainforest giant") == 0.0, "{s:?}");
        let s = shares_at("Cairo");
        assert!(share(&s, "cactus") > 0.02 && share(&s, "saltbush and creosote") > 0.1, "{s:?}");
        let trees: f32 = ["rainforest giant", "oak and beech", "spruce", "larch", "pine", "birch", "olive and holm oak", "acacia", "palm"].iter().map(|p| share(&s, p)).sum();
        assert_eq!(trees, 0.0, "no trees in the desert away from water: {s:?}");
        // no cactus in Asia's cold deserts: the winter kills it
        let s = shares_at("Kashgar");
        assert!(share(&s, "saltbush and creosote") > 0.1 && share(&s, "cactus") == 0.0, "{s:?}");
        let s = shares_at("Astrakhan");
        assert!(share(&s, "oak and beech") == 0.0 && s.iter().map(|x| x.1).sum::<f32>() < 0.2, "the steppe is grass: {s:?}");
        // the Mediterranean's dry summer keeps the deciduous oak out and lets the olive in
        let s = shares_at("Rome");
        assert!(share(&s, "olive and holm oak") > 0.2 && share(&s, "oak and beech") == 0.0 && share(&s, "cypress") > 0.0, "{s:?}");
        // the oak the most of an English wood, the ash with it, the hazel under them
        let s = shares_at("London");
        assert!(share(&s, "oak and beech") > 0.5 && share(&s, "ash") > 0.08 && share(&s, "hazel") > 0.03, "{s:?}");
        assert!(share(&s, "olive and holm oak") == 0.0 && share(&s, "pine") == 0.0 && share(&s, "mediterranean pine") == 0.0, "{s:?}");
        // Yakutsk's winter is too cold for spruce: larch and birch
        let s = shares_at("Yakutsk");
        assert!(share(&s, "larch") > 0.5 && share(&s, "birch") > 0.0 && share(&s, "spruce") == 0.0, "{s:?}");
        assert_eq!(share(&s, "saltbush and creosote"), 0.0, "no desert shrubs in the taiga: {s:?}");
        let s = shares_at("Utqiagvik");
        assert!(share(&s, "dwarf willow and birch") > 0.3, "{s:?}");
        assert!(s.iter().filter(|(n, _)| n != "dwarf willow and birch").all(|x| x.1 == 0.0), "no trees on the tundra: {s:?}");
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
            for gone in ["oak and beech", "ash", "alder", "willow", "yew", "holly", "hawthorn", "hazel", "larch", "rainforest giant", "atlantic forest", "ipê", "embaúba", "candeia", "cerrado tree", "tree fern", "olive and holm oak", "mediterranean pine", "cypress", "acacia", "palm", "canela-de-ema", "cactus", "saltbush and creosote", "dwarf willow and birch"] {
                assert_eq!(share(s, gone), 0.0, "{gone}: {s:?}");
            }
        }
        assert!(share(&fresh, "spruce") > 0.45 && share(&fresh, "pine") < share(&fresh, "spruce") / 3.0, "{fresh:?}");
        assert!(share(&moist, "spruce") > 0.6 && share(&moist, "grey alder") > 0.0, "{moist:?}");
        assert!(share(&dry, "pine") > 0.5 && share(&dry, "spruce") < 0.2, "{dry:?}");
        assert!(share(&rock, "pine") > 0.15 && share(&rock, "spruce") == 0.0 && share(&rock, "juniper") > 0.0, "{rock:?}");
        assert!(rock.iter().map(|x| x.1).sum::<f32>() < 0.4, "the rock mostly bare: {rock:?}");
        assert!(share(&wet, "bog shrubs") > 0.1 && share(&fresh, "bog shrubs") == 0.0, "{wet:?}");
        assert!(share(&shore, "grey alder") > 0.1 && share(&dry, "grey alder") == 0.0, "{shore:?}");
        for s in [&dry, &fresh, &moist] {
            assert!(share(s, "birch") > 0.02 && share(s, "aspen") > 0.0 && share(s, "rowan") > 0.0, "{s:?}");
        }
    }

    /// The shares of the plants on each kind of ground at a place, in `Site`'s order.
    fn on_each(name: &str) -> [Vec<(String, f32)>; 6] {
        let cat = Catalogue::standard();
        let c = cat.place(name).unwrap_or_else(|| panic!("{name} is in the catalogue")).climate();
        Site::ALL.map(|site| cat.plants.iter().map(|p| p.name.clone()).zip(cat.shares_on(&c, site)).collect())
    }

    fn sum(s: &[(String, f32)]) -> f32 {
        s.iter().map(|x| x.1).sum()
    }

    /// Coalbrookdale's land comes out as the Severn Gorge's woods: oak on the ordinary slopes with
    /// ash among it, the ash the most on the limestone's dry slopes and in the damp dingles, yew
    /// with the oak and the ash on the crests and edges, open woods there, hazel in the gaps,
    /// alder and willow along the water; none of the north's spruce or pine nor of the tropics'
    /// trees.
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
        assert!(fresh.iter().all(|x| x.1 <= share(&fresh, "oak and beech")) && share(&fresh, "ash") > 0.08 && share(&fresh, "hazel") > 0.05, "{fresh:?}");
        assert!(share(&dry, "ash") > 0.2 && share(&dry, "yew") > 0.02 && share(&dry, "hawthorn") > 0.02, "{dry:?}");
        assert!(moist.iter().all(|x| x.1 <= share(&moist, "ash")) && share(&moist, "alder") > 0.04, "{moist:?}");
        // the crests and the steep edges open woods, as Benthall Edge and the Wrekin's slopes
        // are: the oak, the ash and the yew the most on them, and the trees fewer than on the
        // ordinary slopes
        let crest = ["oak and beech", "ash", "yew"];
        assert!(crest.iter().all(|n| share(&rock, n) > 0.1) && rock.iter().filter(|x| !crest.contains(&x.0.as_str())).all(|x| x.1 < 0.08), "the oak, the ash and the yew on the crests: {rock:?}");
        assert!(sum(&rock) < 0.6 && sum(&rock) < sum(&fresh) - 0.2, "the crests more open than the slopes: {rock:?} {fresh:?}");
        assert!(share(&wet, "alder") + share(&wet, "willow") > 0.35 && share(&shore, "alder") > 0.2 && share(&shore, "willow") > 0.1, "{wet:?} {shore:?}");
        for s in [&fresh, &moist] {
            assert!(share(s, "holly") > 0.0 && share(s, "birch") > 0.02, "{s:?}");
        }
    }

    /// Ouro Preto's land comes out as the highlands' mosaic: the Atlantic forest in the valleys and
    /// on the ordinary slopes, the candeia and the cerrado's trees on the dry slopes, the
    /// canela-de-ema on the rock, the embaúba and the tree ferns along the water, the wet campo
    /// open; none of the temperate or the north's trees, nor the lowland's giants.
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
            for gone in ["rainforest giant", "oak and beech", "ash", "alder", "willow", "birch", "yew", "holly", "hawthorn", "hazel", "spruce", "pine", "mediterranean pine", "olive and holm oak", "acacia", "cactus"] {
                assert_eq!(share(s, gone), 0.0, "{gone}: {s:?}");
            }
        }
        assert!(fresh.iter().all(|x| x.1 <= share(&fresh, "atlantic forest")) && share(&fresh, "ipê") > 0.03, "{fresh:?}");
        assert!(share(&moist, "atlantic forest") > 0.6 && share(&moist, "tree fern") > 0.02, "{moist:?}");
        assert!(share(&dry, "candeia") + share(&dry, "cerrado tree") > 0.25 && share(&dry, "atlantic forest") < 0.15, "{dry:?}");
        assert!(rock.iter().all(|x| x.1 <= share(&rock, "canela-de-ema")) && sum(&rock) < 0.5, "{rock:?}");
        assert!(sum(&wet) < 0.3, "the wet campo open: {wet:?}");
        assert!(share(&shore, "embaúba") > 0.05 && share(&shore, "tree fern") > 0.02, "{shore:?}");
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
        // and its ground goes green and rests by the same year (its campo straw while its ipê
        // is in flower), where a cold winter's places go by each month's warmth and rain
        assert_eq!(op.ground_year(), Some(l));
        assert!(cat.place("Coalbrookdale").unwrap().ground_year().is_none() && cat.place("Örnsköldsvik").unwrap().ground_year().is_none());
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
        assert!(cat.animals.iter().all(|a| a.suits_place(op) == 0.0), "none of the catalogue's animals at Ouro Preto yet");
        // a place of no realm takes any; a wrong realm or ground is said
        let anywhere = Place { realm: None, ..op.clone() };
        assert!(fox.lives_in(&anywhere));
        let row = "[[place]]\nname = \"x\"\nbiome = \"ice\"\nlatitude = 0\ntemperature = [0,0,0,0,0,0,0,0,0,0,0,0]\nrain = [0,0,0,0,0,0,0,0,0,0,0,0]\n";
        assert!(Catalogue::read(&format!("{row}realm = \"atlantis\"\n")).unwrap_err().contains("atlantis"));
        assert!(Catalogue::read(&format!("{row}ground = \"moon\"\n")).unwrap_err().contains("moon"));
        let place = &Catalogue::read(&format!("{row}ground = \"broadleaf\"\nrealm = \"nearctic\"\n")).unwrap().places[0];
        assert_eq!((place.ground, place.realm), (Some(GroundLook::Broadleaf), Some(Realm::Nearctic)));
    }

    #[test]
    fn a_plant_s_ground_is_read_and_a_wrong_one_said() {
        let row = "[[plant]]\nname = \"x\"\nform = \"spruce\"\ncover = 0.5\nsize = [1, 1]\n";
        let cat = Catalogue::read(&format!("{row}sites = {{ rock = 0, wet = 0.2 }}\n")).unwrap();
        assert_eq!(cat.plants[0].cover, [0.0, 0.5, 0.5, 0.5, 0.2, 0.5]);
        assert!(Catalogue::read(&format!("{row}sites = {{ swamp = 0.2 }}\n")).unwrap_err().contains("swamp"));
        assert!(Catalogue::read(&format!("{row}sites = {{ wet = 2 }}\n")).unwrap_err().contains("share"));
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
}
