//! The planet's land sectioned into realms and regions: the parts of the
//! world whose plants and animals are their own (Wallace's realms, as the WWF
//! draws them, and Holt and others' regions within them, 2013).
//!
//! The catalogue of living things (the viewer's `living.rs`) places a plant
//! where its climate suits it. Read on the globe with no realm, every part of
//! the world's plants would grow wherever their months allow: Brazil's ipê
//! beside England's oak and Australia's gums on one hillside, a blend no land
//! has. Here every spot of land is given a realm and a region, as a real place
//! in the catalogue names its own, so that a spot grows only its own part of
//! the world's plants and the blend stops at a line, as it does on Earth.
//!
//! How the land is sectioned, each step its own reason:
//!
//! 1. **Landmasses.** Land joined by land, or across a strait narrower than
//!    `STRAIT_KM`, is one landmass: plants and animals cross a narrow sea, as
//!    they reached Britain and Sri Lanka, and seldom a wide one.
//! 2. **Stocks.** A landmass carried on two plates was two lands until the
//!    plates met, and keeps two stocks of living things across the suture, as
//!    India's are not Tibet's. So a landmass is parted by today's plate, a part
//!    smaller than `MIN_STOCK_KM2` going to the landmass's largest.
//! 3. **Belts.** The tropics' living things are not the temperate lands', and
//!    the line between them is where the frosts stop: a spot is tropical where
//!    its coldest month would be 18 °C or warmer at the sea's level (Köppen's
//!    line), else of the north or of the south by its hemisphere. The belts are
//!    smoothed (`SMOOTH_STEPS`) so that a warm valley is not a realm of its own.
//! 4. **Sections.** Each connected piece of one stock's belt is a section, a
//!    piece smaller than `MIN_SECTION_KM2` going to the neighbour it touches
//!    most. A section takes one realm, by the families Earth's realms come in:
//!    the Old World's (palearctic to the north, afrotropic and indomalaya in
//!    the tropics and to the south), the New World's (nearctic, neotropic), and
//!    the southern lands' (australasia, or a southern Africa's or America's).
//!    The largest stocks with a north take the Old World and the New World in
//!    turn, and the stocks with none the southern families in turn. A small
//!    landmass of volcanic rock far out is oceania's; land mostly under ice
//!    in the south, the antarctic's.
//! 5. **Regions.** Within its realm a spot takes the region its climate is of
//!    (the Mediterranean for dry summers, the Sahara and Arabia for hot
//!    deserts, Siberia for the long winters...; `region_by_climate`), and a
//!    landmass under half its realm's largest takes its realm's island region
//!    (Madagascar, New Zealand; `ISLAND_SHARE`). The regions are smoothed too, and a patch
//!    smaller than `MIN_REGION_KM2` goes to the region round it, so that a
//!    region is a stretch of country, not a speckle.
//!
//! The regions and realms are named as the catalogue names them, so that a
//! spot of the globe says its region as a place of the catalogue does.

use crate::climate::{Climate, Koppen};
use crate::grid::{Grid, V3};
use crate::plates::{Kind, Planet};

/// Land this near across the sea, km, is one landmass.
pub const STRAIT_KM: f64 = 25.0;
/// A landmass's part on one plate smaller than this, km², is of the landmass's largest part.
pub const MIN_STOCK_KM2: f64 = 12_000.0;
/// A section smaller than this, km², goes to the neighbour it touches most.
pub const MIN_SECTION_KM2: f64 = 2_500.0;
/// A region's patch smaller than this, km², goes to the region round it.
pub const MIN_REGION_KM2: f64 = 1_500.0;
/// A landmass smaller than this, km², mostly of volcanic rock, is an ocean's island.
pub const OCEANIC_KM2: f64 = 4_000.0;
/// A landmass not its realm's largest, and smaller than this share of it, is of its realm's
/// island region (Madagascar, New Zealand).
pub const ISLAND_SHARE: f64 = 0.5;
/// Steps of smoothing the belts and the regions: each step a spot takes what most of its
/// neighbours and itself are.
pub const SMOOTH_STEPS: usize = 6;
/// The coldest month at the sea's level from which a spot is tropical, °C (Köppen's A).
pub const TROPICAL_C: f32 = 18.0;

/// The realms, as the WWF draws them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(u8)]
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
    pub const ALL: [Realm; 8] = [
        Realm::Palearctic,
        Realm::Nearctic,
        Realm::Neotropic,
        Realm::Afrotropic,
        Realm::Indomalaya,
        Realm::Australasia,
        Realm::Oceania,
        Realm::Antarctic,
    ];

    /// Its name, as the catalogue has it.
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

    /// Its colour on a map: a hue of its own, its regions shades of it (`Region::colour`).
    pub fn colour(self) -> [u8; 3] {
        match self {
            Realm::Palearctic => [196, 120, 86],
            Realm::Nearctic => [112, 136, 190],
            Realm::Neotropic => [92, 160, 96],
            Realm::Afrotropic => [214, 172, 70],
            Realm::Indomalaya => [176, 102, 160],
            Realm::Australasia => [210, 110, 120],
            Realm::Oceania => [80, 170, 176],
            Realm::Antarctic => [190, 196, 204],
        }
    }
}

/// The regions within the realms (after Holt and others, 2013), in the catalogue's order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(u8)]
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

    /// Its name, as the catalogue has it.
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

    /// Its name for a reader: "the Sahara and Arabia".
    pub fn title(self) -> &'static str {
        match self {
            Region::Europe => "Europe",
            Region::Mediterranean => "the Mediterranean",
            Region::Siberia => "Siberia",
            Region::CentralAsia => "Central Asia",
            Region::SaharaArabia => "the Sahara and Arabia",
            Region::ChinaJapan => "China and Japan",
            Region::EasternNorthAmerica => "eastern North America",
            Region::WesternNorthAmerica => "western North America",
            Region::NorthAmericanArctic => "the North American Arctic",
            Region::CentralAmerica => "Central America",
            Region::Amazonia => "Amazonia",
            Region::EasternBrazil => "eastern Brazil",
            Region::Patagonia => "Patagonia",
            Region::WestAfrica => "West Africa",
            Region::Congo => "the Congo",
            Region::EastAfrica => "East Africa",
            Region::SouthernAfrica => "southern Africa",
            Region::Madagascar => "Madagascar",
            Region::India => "India",
            Region::Indochina => "Indochina",
            Region::Sundaland => "Sundaland",
            Region::NewGuinea => "New Guinea",
            Region::Australia => "Australia",
            Region::NewZealand => "New Zealand",
            Region::Pacific => "the Pacific",
            Region::Antarctica => "Antarctica",
        }
    }

    pub fn named(name: &str) -> Option<Region> {
        Region::ALL.into_iter().find(|r| r.name() == name)
    }

    /// The region of its number (`Region as u8`), if any.
    pub fn of_u8(k: u8) -> Option<Region> {
        Region::ALL.get(k as usize).copied()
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

    /// Its colour on a map: its realm's hue (`Realm::colour`), lighter or darker by its place
    /// among the realm's regions, so that a realm reads as one and its regions apart.
    pub fn colour(self) -> [u8; 3] {
        let realm = self.realm();
        let mine: Vec<Region> = Region::ALL.into_iter().filter(|g| g.realm() == realm).collect();
        let k = mine.iter().position(|&g| g == self).unwrap_or(0);
        // from a fifth darker to a fifth lighter, the first region darkest
        let t = if mine.len() > 1 { k as f32 / (mine.len() - 1) as f32 } else { 0.5 };
        let f = 0.8 + 0.4 * t;
        realm.colour().map(|c| (c as f32 * f).round().clamp(0.0, 255.0) as u8)
    }
}

/// A section of the land: one stock's piece of one belt, with its realm.
#[derive(Clone, Debug, PartialEq)]
pub struct Section {
    pub realm: Realm,
    /// Its belt: 0 the north's, 1 the tropics', 2 the south's.
    pub belt: u8,
    /// Its landmass (`Realms::landmass`).
    pub landmass: u32,
    pub area_km2: f64,
}

/// The land sectioned, on the climate's grid.
#[derive(Clone, Debug)]
pub struct Realms {
    pub grid: Grid,
    /// Each cell's region, `None` at sea.
    pub region: Vec<Option<Region>>,
    /// Each cell's section (its place in `sections`), `NONE` at sea.
    pub section: Vec<u32>,
    pub sections: Vec<Section>,
    /// Each cell's landmass, `NONE` at sea, and each landmass's area, km².
    pub landmass: Vec<u32>,
    pub landmass_km2: Vec<f64>,
}

pub const NONE: u32 = u32::MAX;

impl Realms {
    /// The region at a point of the sphere, `None` at sea.
    pub fn at(&self, p: V3) -> Option<Region> {
        self.region[self.grid.cell_of(p)]
    }

    /// The region at a point as one byte: 0 at sea, else 1 + `Region as u8`.
    pub fn byte_at(&self, p: V3) -> u8 {
        self.at(p).map_or(0, |g| g as u8 + 1)
    }

    /// The land's area in each region, km², in `Region::ALL`'s order.
    pub fn region_km2(&self) -> [f64; 26] {
        let mut a = [0.0; 26];
        for (c, g) in self.region.iter().enumerate() {
            if let Some(g) = g {
                a[*g as usize] += self.grid.area_km2(c);
            }
        }
        a
    }
}

/// The planet's land sectioned, on its climate's grid (`clim`, today's, as the wear leaves it or
/// the plates do): each spot's stock is the plate under it today, and a spot of new crust
/// (`Kind::Ocean` or `Kind::Arc`) is volcanic.
pub fn of(p: &Planet, clim: &Climate) -> Realms {
    let stock = |q: V3| p.plate[p.grid.cell_of(q)] as u32;
    let volcanic = |q: V3| p.kind[p.grid.cell_of(q)] != Kind::Continent;
    section(clim, &stock, &volcanic, p.settings.climate.lapse_c_km)
}

/// The land of a climate sectioned, each spot's stock (the plate it is on) and whether its crust is
/// volcanic read at its middle; `lapse_c_km` brings a spot's coldest month to the sea's level.
pub fn section(clim: &Climate, stock: &dyn Fn(V3) -> u32, volcanic: &dyn Fn(V3) -> bool, lapse_c_km: f64) -> Realms {
    let g = &clim.grid;
    let n = g.cells();
    let land = &clim.land;
    let nbrs: Vec<crate::grid::Neighbours> = (0..n).map(|c| g.neighbours(c)).collect();

    // 1. landmasses: land joined by land or across a narrow strait (the sea within half the
    //    strait of land, reached by steps from cell to cell)
    let reach = ((STRAIT_KM * 0.5) / g.cell_km()).round().max(0.0) as usize;
    let mut near = land.clone();
    let mut front: Vec<usize> = (0..n).filter(|&c| land[c]).collect();
    for _ in 0..reach {
        let mut next = Vec::new();
        for &c in &front {
            for &d in nbrs[c].all() {
                let d = d as usize;
                if !near[d] {
                    near[d] = true;
                    next.push(d);
                }
            }
        }
        front = next;
    }
    let joined = components(n, &nbrs, |c| near[c], |a, b| near[a] && near[b]);
    let mut landmass = vec![NONE; n];
    let mut ids: Vec<u32> = Vec::new();
    for c in 0..n {
        if land[c] {
            let j = joined[c];
            let k = match ids.iter().position(|&x| x == j) {
                Some(k) => k,
                None => {
                    ids.push(j);
                    ids.len() - 1
                }
            };
            landmass[c] = k as u32;
        }
    }
    let nl = ids.len();
    let mut landmass_km2 = vec![0.0; nl];
    let mut volcanic_km2 = vec![0.0; nl];
    for c in 0..n {
        if land[c] {
            let a = g.area_km2(c);
            landmass_km2[landmass[c] as usize] += a;
            if volcanic(g.centre(c)) {
                volcanic_km2[landmass[c] as usize] += a;
            }
        }
    }

    // 2. stocks: a landmass parted by the plate under it, small parts the landmass's largest's
    let plate: Vec<u32> = (0..n).map(|c| if land[c] { stock(g.centre(c)) } else { NONE }).collect();
    let mut part_km2: std::collections::BTreeMap<(u32, u32), f64> = std::collections::BTreeMap::new();
    for c in 0..n {
        if land[c] {
            *part_km2.entry((landmass[c], plate[c])).or_default() += g.area_km2(c);
        }
    }
    let mut largest = vec![(0.0f64, NONE); nl];
    for (&(m, pl), &a) in &part_km2 {
        if a > largest[m as usize].0 {
            largest[m as usize] = (a, pl);
        }
    }
    // a stock: (landmass, plate) numbered in the map's order
    let stock_of = |c: usize| -> (u32, u32) {
        let (m, pl) = (landmass[c], plate[c]);
        if part_km2[&(m, pl)] < MIN_STOCK_KM2 { (m, largest[m as usize].1) } else { (m, pl) }
    };
    let stocks: Vec<(u32, u32)> = {
        let mut s: Vec<(u32, u32)> = (0..n).filter(|&c| land[c]).map(stock_of).collect();
        s.sort();
        s.dedup();
        s
    };
    let stock: Vec<u32> = (0..n).map(|c| if land[c] { stocks.binary_search(&stock_of(c)).unwrap() as u32 } else { NONE }).collect();

    // 3. belts: tropical where the coldest month at the sea's level is warm enough, else by the
    //    hemisphere; smoothed within each stock
    let mut belt: Vec<u8> = (0..n)
        .map(|c| {
            if !land[c] {
                return u8::MAX;
            }
            let coldest = (0..12).map(|m| clim.temp_c[m][c]).fold(f32::INFINITY, f32::min);
            let at_sea = coldest + (lapse_c_km as f32) * clim.height_m[c].max(0.0) / 1000.0;
            if at_sea >= TROPICAL_C {
                1
            } else if g.centre(c)[2] >= 0.0 {
                0
            } else {
                2
            }
        })
        .collect();
    smooth(&mut belt, &nbrs, |a, b| stock[a] == stock[b], SMOOTH_STEPS);

    // 4. sections: connected pieces of one stock's belt, the small ones to the neighbour they
    //    touch most
    let mut section = components(n, &nbrs, |c| land[c], |a, b| land[a] && land[b] && stock[a] == stock[b] && belt[a] == belt[b]);
    absorb(&mut section, &nbrs, g, |c| land[c], |_, _| true, MIN_SECTION_KM2);
    // and a small one left, an island off its landmass's coast, to the section nearest it across
    // the strait
    across(&mut section, &nbrs, g, land, &near, &landmass, MIN_SECTION_KM2);
    // numbered in the map's order, each with its stock's belt as most of it is
    let mut keys: Vec<u32> = (0..n).filter(|&c| land[c]).map(|c| section[c]).collect();
    keys.sort();
    keys.dedup();
    for c in 0..n {
        section[c] = if land[c] { keys.binary_search(&section[c]).unwrap() as u32 } else { NONE };
    }
    let ns = keys.len();
    let mut sec_km2 = vec![0.0; ns];
    let mut sec_belt_km2 = vec![[0.0f64; 3]; ns];
    let mut sec_ice_km2 = vec![0.0; ns];
    let mut sec_lat = vec![0.0f64; ns];
    let mut sec_stock = vec![NONE; ns];
    let mut sec_mass = vec![NONE; ns];
    for c in 0..n {
        if land[c] {
            let (s, a) = (section[c] as usize, g.area_km2(c));
            sec_km2[s] += a;
            sec_belt_km2[s][belt[c] as usize] += a;
            if clim.ice[c] || clim.koppen[c] == Koppen::EF {
                sec_ice_km2[s] += a;
            }
            sec_lat[s] += a * g.centre(c)[2].clamp(-1.0, 1.0).asin();
            sec_stock[s] = stock[c];
            sec_mass[s] = landmass[c];
        }
    }
    let sec_belt: Vec<u8> = sec_belt_km2.iter().map(|b| (0..3).max_by(|&i, &j| b[i].total_cmp(&b[j]).then(j.cmp(&i))).unwrap() as u8).collect();

    // the families, stock by stock, the largest first: those with a north the Old World's and
    // the New World's in turn, those with none the southern lands' in turn
    #[derive(Clone, Copy, PartialEq)]
    enum Family {
        Old,
        New,
        South(Realm),
    }
    let nstock = stocks.len();
    let mut stock_km2 = vec![0.0; nstock];
    let mut stock_north_km2 = vec![0.0; nstock];
    for s in 0..ns {
        stock_km2[sec_stock[s] as usize] += sec_km2[s];
        if sec_belt[s] == 0 {
            stock_north_km2[sec_stock[s] as usize] += sec_km2[s];
        }
    }
    let mut order: Vec<usize> = (0..nstock).collect();
    order.sort_by(|&a, &b| stock_km2[b].total_cmp(&stock_km2[a]).then(a.cmp(&b)));
    let mut family = vec![Family::Old; nstock];
    let (mut northern, mut southern) = (0usize, 0usize);
    const SOUTHERN: [Realm; 4] = [Realm::Australasia, Realm::Afrotropic, Realm::Neotropic, Realm::Indomalaya];
    for &s in &order {
        family[s] = if stock_north_km2[s] >= 0.15 * stock_km2[s] {
            northern += 1;
            if northern % 2 == 1 { Family::Old } else { Family::New }
        } else {
            southern += 1;
            Family::South(SOUTHERN[(southern - 1) % SOUTHERN.len()])
        };
    }
    // the Old World's tropical sections, the largest of each stock first: afrotropic and
    // indomalaya in turn
    let mut tropics: Vec<usize> = (0..ns).filter(|&s| sec_belt[s] == 1).collect();
    tropics.sort_by(|&a, &b| sec_km2[b].total_cmp(&sec_km2[a]).then(a.cmp(&b)));
    let mut tropic_realm = vec![Realm::Afrotropic; ns];
    let mut seen = vec![0usize; nstock];
    for &s in &tropics {
        let k = &mut seen[sec_stock[s] as usize];
        tropic_realm[s] = if *k % 2 == 0 { Realm::Afrotropic } else { Realm::Indomalaya };
        *k += 1;
    }
    let sections: Vec<Section> = (0..ns)
        .map(|s| {
            let m = sec_mass[s] as usize;
            let realm = if sec_ice_km2[s] > 0.5 * sec_km2[s] && sec_lat[s] / sec_km2[s] < -0.6 {
                Realm::Antarctic
            } else if landmass_km2[m] < OCEANIC_KM2 && volcanic_km2[m] > 0.5 * landmass_km2[m] {
                Realm::Oceania
            } else {
                match (family[sec_stock[s] as usize], sec_belt[s]) {
                    (Family::Old, 0) => Realm::Palearctic,
                    (Family::Old, 1) => tropic_realm[s],
                    (Family::Old, _) => Realm::Afrotropic,
                    (Family::New, 0) => Realm::Nearctic,
                    (Family::New, _) => Realm::Neotropic,
                    (Family::South(r), _) => r,
                }
            };
            Section { realm, belt: sec_belt[s], landmass: sec_mass[s], area_km2: sec_km2[s] }
        })
        .collect();

    // 5. regions: by climate within the realm, a small landmass apart an island
    //    region; smoothed, and small patches to the region round them, within each section
    let mut realm_largest = [(0.0f64, NONE); 8];
    for s in &sections {
        let k = s.realm as usize;
        let a = landmass_km2[s.landmass as usize];
        if a > realm_largest[k].0 || a == realm_largest[k].0 && s.landmass < realm_largest[k].1 {
            realm_largest[k] = (a, s.landmass);
        }
    }
    let mut reg: Vec<u8> = (0..n)
        .map(|c| {
            if !land[c] {
                return u8::MAX;
            }
            let s = &sections[section[c] as usize];
            let (largest_km2, largest) = realm_largest[s.realm as usize];
            let island = s.landmass != largest && landmass_km2[s.landmass as usize] < ISLAND_SHARE * largest_km2;
            region_by_climate(s.realm, clim.koppen[c], belt[c], g.centre(c)[2] >= 0.0, island) as u8
        })
        .collect();
    smooth(&mut reg, &nbrs, |a, b| section[a] == section[b], SMOOTH_STEPS);
    let mut patch = components(n, &nbrs, |c| land[c], |a, b| land[a] && land[b] && section[a] == section[b] && reg[a] == reg[b]);
    let label: Vec<u8> = reg.clone();
    absorb(&mut patch, &nbrs, g, |c| land[c], |a, b| section[a] == section[b], MIN_REGION_KM2);
    across(&mut patch, &nbrs, g, land, &near, &section, MIN_REGION_KM2);
    // a patch absorbed takes the region of the patch it went to: read at any of its cells
    let mut patch_region: std::collections::BTreeMap<u32, u8> = std::collections::BTreeMap::new();
    for c in 0..n {
        if land[c] && patch[c] == c as u32 {
            patch_region.insert(patch[c], label[c]);
        }
    }
    for c in 0..n {
        if land[c] {
            reg[c] = *patch_region.get(&patch[c]).unwrap_or(&label[c]);
        }
    }
    let region = (0..n).map(|c| if land[c] { Region::of_u8(reg[c]) } else { None }).collect();
    Realms { grid: g.clone(), region, section, sections, landmass, landmass_km2 }
}

/// The region of a realm a spot's climate is of: `belt` 0 the north's, 1 the tropics', 2 the
/// south's; `north` its hemisphere; `island` whether its landmass is an island of its realm's
/// (`ISLAND_SHARE`).
pub fn region_by_climate(realm: Realm, k: Koppen, belt: u8, north: bool, island: bool) -> Region {
    use Koppen::*;
    let cold = matches!(k, Dfc | Dfd | Dwc | Dwd | Dsc | Dsd | ET | EF);
    let dry = matches!(k, BWh | BWk | BSh | BSk);
    let wet_tropic = matches!(k, Af | Am);
    match realm {
        Realm::Palearctic => match k {
            BWh | BSh | Af | Am | Aw => Region::SaharaArabia,
            BWk | BSk => Region::CentralAsia,
            Csa | Csb | Csc | Dsa | Dsb => Region::Mediterranean,
            Cfa | Cwa | Dwa | Dfa | Dwb => Region::ChinaJapan,
            _ if cold => Region::Siberia,
            _ => Region::Europe,
        },
        Realm::Nearctic => match k {
            _ if cold => Region::NorthAmericanArctic,
            _ if dry => Region::WesternNorthAmerica,
            Csa | Csb | Csc | Dsa | Dsb => Region::WesternNorthAmerica,
            _ => Region::EasternNorthAmerica,
        },
        Realm::Neotropic => match k {
            _ if belt == 2 || cold => Region::Patagonia,
            _ if wet_tropic => Region::Amazonia,
            _ if north => Region::CentralAmerica,
            _ => Region::EasternBrazil,
        },
        Realm::Afrotropic => match k {
            _ if island => Region::Madagascar,
            _ if belt == 2 => Region::SouthernAfrica,
            _ if wet_tropic => Region::Congo,
            Aw | BWh | BSh | BWk | BSk if north => Region::WestAfrica,
            _ => Region::EastAfrica,
        },
        Realm::Indomalaya => match k {
            Af => Region::Sundaland,
            Am | Aw | BWh | BSh | BWk | BSk => Region::India,
            _ => Region::Indochina,
        },
        Realm::Australasia => match k {
            _ if wet_tropic => Region::NewGuinea,
            _ if island => Region::NewZealand,
            _ => Region::Australia,
        },
        Realm::Oceania => Region::Pacific,
        Realm::Antarctic => Region::Antarctica,
    }
}

/// The connected pieces of the cells `on`, two neighbours joined where `join` says: each cell's
/// piece is the least cell of it (`NONE` off), so that the pieces are the same whatever the order
/// they are found in.
fn components(n: usize, nbrs: &[crate::grid::Neighbours], on: impl Fn(usize) -> bool, join: impl Fn(usize, usize) -> bool) -> Vec<u32> {
    let mut piece = vec![NONE; n];
    let mut stack = Vec::new();
    for c in 0..n {
        if !on(c) || piece[c] != NONE {
            continue;
        }
        piece[c] = c as u32;
        stack.push(c);
        while let Some(a) = stack.pop() {
            for &b in nbrs[a].all() {
                let b = b as usize;
                if piece[b] == NONE && on(b) && join(a, b) {
                    piece[b] = c as u32;
                    stack.push(b);
                }
            }
        }
    }
    piece
}

/// Smooth a labelling of the cells (`u8::MAX` off): each step a cell takes the label most of
/// itself and its neighbours of its kind (`same`) have, its own where two are as many.
fn smooth(label: &mut [u8], nbrs: &[crate::grid::Neighbours], same: impl Fn(usize, usize) -> bool, steps: usize) {
    for _ in 0..steps {
        let was = label.to_vec();
        let mut changed = false;
        for c in 0..label.len() {
            if was[c] == u8::MAX {
                continue;
            }
            let mut count: [u8; 32] = [0; 32];
            count[was[c] as usize % 32] += 1;
            for &d in nbrs[c].all() {
                let d = d as usize;
                if was[d] != u8::MAX && same(c, d) {
                    count[was[d] as usize % 32] += 1;
                }
            }
            let mut best = was[c];
            for (k, &v) in count.iter().enumerate() {
                if v > count[best as usize % 32] {
                    best = k as u8;
                }
            }
            if best != was[c] {
                label[c] = best;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
}

/// Pieces of land (each cell's the least cell of it) still smaller than `min_km2` once `absorb`
/// has joined what touches, islands, go to the piece of their group (`group`: a landmass, a
/// section) nearest them over the land and the sea within the strait's reach (`near`), where
/// their group has one larger than `min_km2` or larger than they are. A cell of the sea is had
/// by the first group to reach it.
fn across(piece: &mut [u32], nbrs: &[crate::grid::Neighbours], g: &Grid, land: &[bool], near: &[bool], group: &[u32], min_km2: f64) {
    use std::collections::{BTreeMap, VecDeque};
    let n = piece.len();
    let mut km2: BTreeMap<u32, f64> = BTreeMap::new();
    let mut largest: BTreeMap<u32, (f64, u32)> = BTreeMap::new();
    for c in 0..n {
        if land[c] {
            *km2.entry(piece[c]).or_default() += g.area_km2(c);
        }
    }
    for c in 0..n {
        if land[c] {
            let (a, p) = (km2[&piece[c]], piece[c]);
            let e = largest.entry(group[c]).or_insert((a, p));
            if a > e.0 || a == e.0 && p < e.1 {
                *e = (a, p);
            }
        }
    }
    let big = |c: usize| km2[&piece[c]] >= min_km2 || largest[&group[c]].1 == piece[c];
    if (0..n).all(|c| !land[c] || big(c)) {
        return;
    }
    // from every cell of the big pieces at once, step by step
    let mut from = vec![NONE; n];
    let mut by = vec![NONE; n];
    let mut dist = vec![u32::MAX; n];
    let mut queue = VecDeque::new();
    for c in 0..n {
        if land[c] && big(c) {
            (from[c], by[c], dist[c]) = (piece[c], group[c], 0);
            queue.push_back(c);
        }
    }
    while let Some(a) = queue.pop_front() {
        for &b in nbrs[a].all() {
            let b = b as usize;
            if dist[b] != u32::MAX || !near[b] || land[b] && group[b] != by[a] {
                continue;
            }
            (from[b], by[b], dist[b]) = (from[a], by[a], dist[a] + 1);
            queue.push_back(b);
        }
    }
    // each small piece to the big one that reached it soonest
    let mut to: BTreeMap<u32, (u32, u32)> = BTreeMap::new();
    for c in 0..n {
        if land[c] && !big(c) && from[c] != NONE {
            let e = to.entry(piece[c]).or_insert((dist[c], from[c]));
            if (dist[c], from[c]) < *e {
                *e = (dist[c], from[c]);
            }
        }
    }
    for c in 0..n {
        if land[c]
            && let Some(&(_, q)) = to.get(&piece[c])
        {
            piece[c] = q;
        }
    }
}

/// Pieces (each cell's the least cell of it, as `components` gives) smaller than `min_km2` go to
/// the neighbouring piece they touch the most (corners counted), where `may` lets two cells' pieces
/// join, the smallest first (a piece grown by one it took is weighed again at its new size); a
/// piece with no such neighbour stays.
fn absorb(piece: &mut [u32], nbrs: &[crate::grid::Neighbours], g: &Grid, on: impl Fn(usize) -> bool, may: impl Fn(usize, usize) -> bool, min_km2: f64) {
    use std::collections::{BTreeMap, BTreeSet};
    let n = piece.len();
    let mut km2: BTreeMap<u32, f64> = BTreeMap::new();
    // sides shared between two pieces, each way
    let mut sides: BTreeMap<u32, BTreeMap<u32, usize>> = BTreeMap::new();
    for c in 0..n {
        if !on(c) {
            continue;
        }
        *km2.entry(piece[c]).or_default() += g.area_km2(c);
        for &d in nbrs[c].all() {
            let d = d as usize;
            if on(d) && piece[d] != piece[c] && may(c, d) {
                *sides.entry(piece[c]).or_default().entry(piece[d]).or_default() += 1;
            }
        }
    }
    // where each piece went
    let mut to: BTreeMap<u32, u32> = BTreeMap::new();
    let mut queue: BTreeSet<(u64, u32)> = km2.iter().filter(|&(_, &a)| a < min_km2).map(|(&p, &a)| (a.to_bits(), p)).collect();
    while let Some((_, p)) = queue.pop_first() {
        let Some(next) = sides.get(&p).and_then(|m| m.iter().max_by(|a, b| a.1.cmp(b.1).then(b.0.cmp(a.0))).map(|(&q, _)| q)) else { continue };
        let a = km2.remove(&p).unwrap_or(0.0);
        let old = km2[&next];
        queue.remove(&(old.to_bits(), next));
        let grown = old + a;
        km2.insert(next, grown);
        if grown < min_km2 {
            queue.insert((grown.to_bits(), next));
        }
        to.insert(p, next);
        // p's sides become next's
        for (q, k) in sides.remove(&p).unwrap_or_default() {
            if let Some(m) = sides.get_mut(&q) {
                m.remove(&p);
            }
            if q != next {
                *sides.entry(next).or_default().entry(q).or_default() += k;
                *sides.entry(q).or_default().entry(next).or_default() += k;
            }
        }
        if let Some(m) = sides.get_mut(&next) {
            m.remove(&p);
        }
    }
    let root = |mut p: u32| {
        while let Some(&q) = to.get(&p) {
            p = q;
        }
        p
    };
    for x in piece.iter_mut() {
        if *x != NONE {
            *x = root(*x);
        }
    }
}
