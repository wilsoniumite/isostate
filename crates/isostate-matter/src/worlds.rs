//! Other worlds for the run (stage 3): each a data file in `data/worlds/others/`, naming the world
//! settings it changes (`[set]`: gravity, the air, an element's abundance), the files of elements and
//! materials it adds (`extras`, relative to `data/worlds/`: mithril), the deposit types it lacks
//! (`remove`, by name, or `remove_element`, every type worked for an element), and the capacities of
//! sites it scales (`[cap]`: a tenth of the forest). Nothing else differs: the same tables, rules,
//! templates and inventions write the menu.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::menu::Menu;
use crate::{Data, World};

#[derive(Clone, Debug, Deserialize, Default)]
pub struct WorldFile {
    pub name: String,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub set: BTreeMap<String, f64>,
    #[serde(default)]
    pub extras: Vec<String>,
    #[serde(default)]
    pub remove: Vec<String>,
    #[serde(default)]
    pub remove_element: Vec<String>,
    #[serde(default)]
    pub cap: BTreeMap<String, f64>,
}

/// The folder of the crate's worlds.
pub fn dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("data").join("worlds")
}

/// The run's worlds, in the order the report shows them (the files of `data/worlds/others/`, Earth first).
pub fn list() -> Vec<PathBuf> {
    let order = ["earth", "half-gravity", "double-gravity", "fifth-gravity", "scarce-mithril", "plentiful-mithril", "no-coal", "no-copper", "thick-air",
        "no-oil", "scant-forest"];
    order.iter().map(|n| dir().join("others").join(format!("{n}.toml"))).filter(|p| p.exists()).collect()
}

pub fn load(path: &Path) -> WorldFile {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    toml::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The world's settings laid on a base world (its extras' paths made whole).
pub fn world(wf: &WorldFile, base: &World) -> World {
    let mut w = base.clone();
    for (k, v) in &wf.set {
        w.set(k, &v.to_string()).unwrap_or_else(|e| panic!("{}: {e}", wf.name));
    }
    for x in &wf.extras {
        w.extras.push(dir().join(x).to_string_lossy().into_owned());
    }
    w
}

/// Take away the deposits a world lacks: every ore of a type it names, or of a type worked for an
/// element it names. Returns how many ores went.
pub fn remove_deposits(d: &mut Data, wf: &WorldFile) -> usize {
    let gone: Vec<bool> = d.deposits.iter().map(|t| wf.remove.iter().any(|n| *n == t.name) || wf.remove_element.iter().any(|e| *e == t.element)).collect();
    let before = d.ores.len();
    d.ores.retain(|o| !gone[o.deposit]);
    before - d.ores.len()
}

/// The land the run's region has when no played area is given: about the settled island's
/// (the game's frame of 84 by 120 cells of 2 km is 40,320 km2; a stand-in).
pub const LAND_KM2: f64 = 40_000.0;

/// A world set up for the run: its data (the region's endowment laid on it), its menu of all three
/// layers, and the region's land in km2.
pub struct Setup {
    pub file: WorldFile,
    pub d: Data,
    pub m: Menu,
    pub pr: crate::principles::Principles,
    pub top: crate::inventions::Top,
    pub land_km2: f64,
    pub ores_removed: usize,
}

/// Set a world up: its settings, the region (one played area of stage 2s if given, else the generic
/// endowment over `LAND_KM2`), the deposits it lacks taken away, the menu written, its capacities scaled.
pub fn setup(wf: &WorldFile, land: Option<&crate::sites_land::Land>) -> Setup {
    setup_with(wf, land, &crate::principles::Settings::default())
}

/// As `setup`, with the templates' settings given (the era's switches among them: docs/designs/matter-era.md at v0.6.0).
pub fn setup_with(wf: &WorldFile, land: Option<&crate::sites_land::Land>, s: &crate::principles::Settings) -> Setup {
    let w = world(wf, &World::default());
    let mut d = Data::load(w);
    let land_km2 = match land {
        Some(l) => crate::history::region_from_land(&mut d, l),
        None => {
            crate::history::region_generic(&mut d, LAND_KM2);
            LAND_KM2
        }
    };
    let ores_removed = remove_deposits(&mut d, wf);
    let (mut m, pr, top) = crate::inventions::build(&d, s);
    scale_caps(&mut m, wf);
    Setup { file: wf.clone(), d, m, pr, top, land_km2, ores_removed }
}

/// Scale the capacities of the sites a world names.
pub fn scale_caps(m: &mut Menu, wf: &WorldFile) {
    for (name, f) in &wf.cap {
        if let Some(&i) = m.site_index.get(name) {
            if let Some(c) = m.sites[i].cap.as_mut() {
                *c *= f;
            }
        }
    }
}
