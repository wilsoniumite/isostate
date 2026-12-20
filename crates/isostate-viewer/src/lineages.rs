//! A planet's living things from its own history (Pink 4; Lexi, 10 December 2026: "we make species
//! pop up randomly on the earth based on where suits them, and spread them organically following
//! roughly what we've seen on earth, where each species has its own area and where it competes
//! with another species there's a fuzzy line?").
//!
//! The core keeps the planet's history with its land (isostate-globe's `lineage::History`): its
//! land today on a coarse grid, which land lay together in each era, each node's climate, and the
//! ways between the nodes over the land and the sea. The catalogue's lineages (`Lineage`) are
//! spread over it (`lineage::spread`): each begins where its climates suit it on the land of the
//! era its age falls in, spreads over the land it is on as the land joins and parts, then today as
//! far as its climates and its crossings let it, and of two of one role the one that came first
//! holds the land, the other fading into it over a band. So the lands of a planet long apart have
//! their own living things, as the Earth's have, and none of it is written on the planet by hand.
//!
//! A game's land reads it (`Land`, conditions.rs `of_land`): each of its cells' share of each
//! lineage, by the cell's own months, of what lives at its node and next to it (`lineage::Beyond`),
//! smoothed over the land so that a band between two is a band and not the coarse grid's squares;
//! and a place of it grows and keeps what lives there (`Place::spread`).
//!
//! The Earth's own history, written by hand from its plates' (`earth` in the tests), is the ruler:
//! spread over it from where each began, the lineages are to live where the catalogue's rows say
//! they live on the Earth.

use isostate_core::globeland::Months;
use isostate_core::globeland::lineage::{self, History, Sample};

use crate::living::{Catalogue, Climate};

/// A climate of the planet's, as the catalogue reads one.
pub fn climate_of(s: &Sample) -> Climate {
    Climate::of(s.lat_deg, &s.temp_c, &s.rain_mm)
}

/// How well each of the catalogue's lineages suits each node of a history, `out[l * nodes + node]`
/// (`Catalogue::fits`, on the node's climate).
pub fn fits(cat: &Catalogue, h: &History) -> Vec<f32> {
    let nodes = h.nodes();
    let mut out = vec![0.0f32; cat.lineages.len() * nodes];
    for (a, s) in h.climate.iter().enumerate() {
        for (l, f) in cat.fits(&climate_of(s)).into_iter().enumerate() {
            out[l * nodes + a] = f;
        }
    }
    out
}

/// How far each of the catalogue's lineages lives at each node of a planet's history, 0 to 1,
/// `out[node * lineages + l]`: spread from where each begins by the history's own number
/// (`History::seed`), as `Land::of` spreads them.
#[cfg(test)]
pub fn of_history(cat: &Catalogue, h: &History) -> Vec<f32> {
    lineage::spread(h, &cat.spreading(), &fits(cat, h), h.seed(), None)
}

/// A game's land's lineages: those that live anywhere on it (`lineages`, in the catalogue's
/// order), and each cell's share of each by thirds, `thirds[cell * lineages.len() + i]`: what its
/// own months suit of what lives at its node (`Area::node`) and next to it (`lineage::Beyond`),
/// smoothed over the land's cells within half a node of it, so that the band where two meet runs
/// smooth across the land rather than in the history's squares. A node's months are its coarse
/// cell's, and a cell of it some hundreds of kilometres off, or on a coast where the node's cell
/// is mostly sea, can have months of its own that suit little of what lives at the node: the
/// rain the year round where the node has four dry months. Nought under the sea.
#[derive(Clone, Debug, PartialEq)]
pub struct Land {
    pub lineages: Vec<usize>,
    pub thirds: Vec<u8>,
}

impl Land {
    /// The land of `w` by `h` cells, each of `node` of history `hist` (`lineage::NONE` under the
    /// sea), of `months`.
    pub fn of(cat: &Catalogue, hist: &History, node: &[u32], months: &Months, w: usize, h: usize) -> Land {
        let nl = cat.lineages.len();
        let (spreading, fit) = (cat.spreading(), fits(cat, hist));
        let shares = lineage::spread(hist, &spreading, &fit, hist.seed(), None);
        let beyond = lineage::Beyond::of(hist, &spreading, &fit, &shares);
        let dry: Vec<bool> = node.iter().map(|&a| a != lineage::NONE && (a as usize) < hist.nodes()).collect();
        // each cell's own, by its months
        let mut own = vec![0.0f32; w * h * nl];
        for c in (0..w * h).filter(|&c| dry[c]) {
            let a = node[c] as usize;
            let here = &mut own[c * nl..(c + 1) * nl];
            if c < months.temp_c.len() {
                here.copy_from_slice(&beyond.at(a, &cat.fits(&Climate::of(months.lat_deg[c], &months.temp_c[c], &months.rain_mm[c]))));
            } else {
                here.copy_from_slice(&shares[a * nl..(a + 1) * nl]);
            }
        }
        let lineages: Vec<usize> = (0..nl).filter(|&l| (0..w * h).any(|c| own[c * nl + l] > 0.0)).collect();
        // half a node, in cells: a node's land over its cells'
        let mut seen: Vec<u32> = node.iter().zip(&dry).filter(|&(_, &d)| d).map(|(&a, _)| a).collect();
        let land = seen.len();
        seen.sort_unstable();
        seen.dedup();
        let reach = if seen.is_empty() { 0 } else { ((land as f64 / seen.len() as f64).sqrt() * 0.5).round() as usize };
        let n = lineages.len();
        let mut thirds = vec![0u8; w * h * n];
        // the sums of the cells above and to the left, for each lineage's share and for the land
        let sums = |v: &dyn Fn(usize) -> f64| -> Vec<f64> {
            let mut s = vec![0.0f64; (w + 1) * (h + 1)];
            for y in 0..h {
                for x in 0..w {
                    s[(y + 1) * (w + 1) + x + 1] = v(y * w + x) + s[y * (w + 1) + x + 1] + s[(y + 1) * (w + 1) + x] - s[y * (w + 1) + x];
                }
            }
            s
        };
        let within = |s: &[f64], x: usize, y: usize| {
            let (x0, y0, x1, y1) = (x.saturating_sub(reach), y.saturating_sub(reach), (x + reach + 1).min(w), (y + reach + 1).min(h));
            s[y1 * (w + 1) + x1] - s[y0 * (w + 1) + x1] - s[y1 * (w + 1) + x0] + s[y0 * (w + 1) + x0]
        };
        let count = sums(&|c| dry[c] as u8 as f64);
        for (i, &l) in lineages.iter().enumerate() {
            let of = sums(&|c| own[c * nl + l] as f64);
            for c in (0..w * h).filter(|&c| dry[c]) {
                let (x, y) = (c % w, c / w);
                thirds[c * n + i] = (within(&of, x, y) / within(&count, x, y).max(1.0) * 3.0).round() as u8;
            }
        }
        Land { lineages, thirds }
    }

    /// Cell `c`'s shares by thirds, of the land's lineages (`lineages`).
    pub fn at(&self, c: usize) -> &[u8] {
        let n = self.lineages.len();
        &self.thirds[c * n..(c + 1) * n]
    }

    /// Cell `c`'s share of each of the catalogue's `nl` lineages, 0 to 1.
    #[cfg(test)]
    pub fn shares(&self, c: usize, nl: usize) -> Vec<f32> {
        self.shares_by(c, nl, 3)
    }

    /// Cell `c`'s share of each of the catalogue's `nl` lineages, told in `steps` steps (`told`):
    /// by thirds at 3, by halves at 2, and at 1 whether it lives there or not.
    pub fn shares_by(&self, c: usize, nl: usize, steps: u8) -> Vec<f32> {
        let mut out = vec![0.0f32; nl];
        for (&l, &t) in self.lineages.iter().zip(self.at(c)) {
            out[l] = told(t, steps) as f32 / steps as f32;
        }
        out
    }
}

/// A share kept by thirds (`Land::thirds`, 0 to 3) told in `steps` steps, the nearest: a third is a
/// half by halves and none at 1, two thirds a half and all of it.
pub fn told(thirds: u8, steps: u8) -> u8 {
    ((thirds as u32 * steps as u32 + 1) / 3) as u8
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::living::{Kind, Region, ROLES};
    use isostate_core::globeland::lineage::PASS;

    /// The Earth's history by its regions, 150 million years ago to today in steps of 25: which
    /// regions lay together on one land in each era, after the plates' history as it is known
    /// (Laurasia and Gondwana; India and Madagascar off first, Africa, then New Zealand; North
    /// America parted by its inland sea, Asia's half with Asia; India against Asia by 50 million
    /// years ago, Australia off Antarctica and South America by 25), Congo, New Guinea, the
    /// Pacific and Antarctica left out, having no months of the catalogue's.
    const ERAS: [&[&[&str]]; 6] = [
        // 150
        &[
            &["europe", "mediterranean", "siberia", "central asia", "china and japan", "indochina", "sundaland", "eastern north america", "western north america", "north american arctic", "central america"],
            &["sahara and arabia", "west africa", "east africa", "southern africa", "amazonia", "eastern brazil", "patagonia", "madagascar", "india", "australia", "new zealand"],
        ],
        // 125
        &[
            &["europe", "mediterranean", "siberia", "central asia", "china and japan", "indochina", "sundaland", "eastern north america", "western north america", "north american arctic", "central america"],
            &["sahara and arabia", "west africa", "east africa", "southern africa", "amazonia", "eastern brazil", "patagonia", "australia", "new zealand"],
            &["madagascar", "india"],
        ],
        // 100
        &[
            &["siberia", "central asia", "china and japan", "indochina", "sundaland", "western north america", "north american arctic", "central america"],
            &["europe", "mediterranean", "eastern north america"],
            &["sahara and arabia", "west africa", "east africa", "southern africa"],
            &["amazonia", "eastern brazil", "patagonia", "australia", "new zealand"],
            &["madagascar", "india"],
        ],
        // 75
        &[
            &["siberia", "central asia", "china and japan", "indochina", "sundaland", "western north america", "north american arctic", "central america"],
            &["europe", "mediterranean", "eastern north america"],
            &["sahara and arabia", "west africa", "east africa", "southern africa"],
            &["amazonia", "eastern brazil", "patagonia", "australia"],
            &["new zealand"],
            &["india"],
            &["madagascar"],
        ],
        // 50
        &[
            &["europe", "mediterranean", "siberia", "central asia", "china and japan", "indochina", "sundaland", "india", "eastern north america", "western north america", "north american arctic", "central america"],
            &["sahara and arabia", "west africa", "east africa", "southern africa"],
            &["amazonia", "eastern brazil", "patagonia", "australia"],
            &["new zealand"],
            &["madagascar"],
        ],
        // 25
        &[
            &["europe", "mediterranean", "siberia", "central asia", "china and japan", "indochina", "sundaland", "india", "eastern north america", "western north america", "north american arctic", "central america"],
            &["sahara and arabia", "west africa", "east africa", "southern africa"],
            &["amazonia", "eastern brazil", "patagonia"],
            &["australia"],
            &["new zealand"],
            &["madagascar"],
        ],
    ];

    /// Today's ways between the regions, radians of the Earth's arc, and how much of each is over
    /// the sea (nought where the sea is low enough to walk: Beringia, the Sunda shelf): about the
    /// distance between the regions' middles over the land, and the narrowest crossing's.
    const WAYS: [(&str, &str, f32, f32); 36] = [
        ("europe", "mediterranean", 0.15, 0.0),
        ("europe", "siberia", 0.35, 0.0),
        ("europe", "central asia", 0.35, 0.0),
        ("siberia", "central asia", 0.2, 0.0),
        ("siberia", "china and japan", 0.25, 0.0),
        ("central asia", "china and japan", 0.3, 0.0),
        ("central asia", "mediterranean", 0.35, 0.0),
        ("mediterranean", "sahara and arabia", 0.15, 0.0),
        ("central asia", "sahara and arabia", 0.35, 0.0),
        ("sahara and arabia", "west africa", 0.2, 0.0),
        ("sahara and arabia", "east africa", 0.25, 0.0),
        ("west africa", "east africa", 0.4, 0.0),
        ("east africa", "southern africa", 0.3, 0.0),
        ("west africa", "southern africa", 0.5, 0.0),
        ("sahara and arabia", "india", 0.35, 0.0),
        ("central asia", "india", 0.3, 0.0),
        ("india", "indochina", 0.3, 0.0),
        ("china and japan", "indochina", 0.2, 0.0),
        ("indochina", "sundaland", 0.2, 0.0),
        ("siberia", "north american arctic", 0.3, 0.0),
        ("north american arctic", "western north america", 0.3, 0.0),
        ("north american arctic", "eastern north america", 0.3, 0.0),
        ("western north america", "eastern north america", 0.3, 0.0),
        ("western north america", "central america", 0.3, 0.0),
        ("eastern north america", "central america", 0.35, 0.0),
        ("central america", "amazonia", 0.35, 0.0),
        ("amazonia", "eastern brazil", 0.25, 0.0),
        ("amazonia", "patagonia", 0.5, 0.0),
        ("eastern brazil", "patagonia", 0.3, 0.0),
        // over the sea: Wallacea, the Mozambique Channel, the Tasman, the North Atlantic by
        // Iceland, the South Atlantic
        ("sundaland", "australia", 0.4, 0.03),
        ("madagascar", "east africa", 0.15, 0.066),
        ("madagascar", "southern africa", 0.2, 0.066),
        ("australia", "new zealand", 0.33, 0.33),
        ("europe", "north american arctic", 0.6, 0.25),
        ("west africa", "amazonia", 0.45, 0.45),
        ("southern africa", "patagonia", 0.9, 0.9),
    ];

    /// How far apart two places of one region are, radians.
    const WITHIN: f32 = 0.03;

    /// The Earth's history: a node of each of the catalogue's places and stations, by its region
    /// (`ERAS`, `WAYS`), its climate its months; and each node's region.
    fn earth(cat: &Catalogue) -> (History, Vec<Region>) {
        let at: Vec<(&crate::living::Place, Region)> = cat.places.iter().chain(&cat.stations).filter_map(|p| p.region.map(|g| (p, g))).collect();
        let nodes = at.len();
        let named = |s: &str| Region::named(s).unwrap();
        let eras = ERAS.len() + 1;
        let mut piece = vec![lineage::NONE; nodes * eras];
        for (a, &(_, g)) in at.iter().enumerate() {
            for (k, lands) in ERAS.iter().enumerate() {
                piece[a * eras + k] = lands.iter().position(|l| l.iter().any(|&s| named(s) == g)).map_or(lineage::NONE, |m| m as u32);
            }
            piece[a * eras + eras - 1] = 0;
        }
        let (mut way_at, mut way_to, mut way_rad, mut way_sea) = (vec![0u32], vec![], vec![], vec![]);
        for (a, &(_, g)) in at.iter().enumerate() {
            for (b, &(_, q)) in at.iter().enumerate() {
                let way = if a == b {
                    None
                } else if g == q {
                    Some((WITHIN, 0.0))
                } else {
                    WAYS.iter().find(|w| (named(w.0), named(w.1)) == (g, q) || (named(w.1), named(w.0)) == (g, q)).map(|w| (w.2, w.3))
                };
                if let Some((rad, sea)) = way {
                    way_to.push(b as u32);
                    way_rad.push(rad);
                    way_sea.push(sea);
                }
            }
            way_at.push(way_to.len() as u32);
        }
        let climate = at.iter().map(|(p, _)| Sample { lat_deg: p.latitude, temp_c: p.temperature, rain_mm: p.rain }).collect();
        let h = History { n: 0, radius_km: 6371.0, eras, era_myr: 25.0, cell: (0..nodes as u32).collect(), area_km2: vec![1.0; nodes], climate, piece, way_at, way_to, way_rad, way_sea };
        (h, at.iter().map(|&(_, g)| g).collect())
    }

    /// The regions a lineage's rows live in on the Earth (`Plant::realms` and the like), of those
    /// given.
    fn named_in(cat: &Catalogue, l: usize, of: &[Region]) -> Vec<Region> {
        let ranges = cat
            .plants
            .iter()
            .filter(|p| p.lineage == l)
            .map(|p| (&p.realms, &p.regions))
            .chain(cat.flowers.iter().filter(|f| f.lineage == l).map(|f| (&f.realms, &f.regions)))
            .chain(cat.animals.iter().filter(|a| a.lineage == l).map(|a| (&a.realms, &a.regions)));
        let mut out: Vec<Region> = Vec::new();
        for (realms, regions) in ranges {
            for &g in of {
                if (realms.is_empty() && regions.is_empty()) || realms.contains(&g.realm()) || regions.contains(&g) {
                    out.push(g);
                }
            }
        }
        out.sort_by_key(|&g| g as usize);
        out.dedup();
        out
    }

    /// A planet's lands of one climate keep lineages of their own: of two nodes whose months
    /// suit the same lineages (`PASS`, all but a tenth), fewer of what lives at either live at both
    /// when they lie on two lands of today than on one. And little of the land a tree suits has
    /// none, its seeds carried by chance (`CHANCE_RAD`). Its numbers are written out; and with
    /// `ISOSTATE_MAPS` a folder, each planet's map is drawn in it, `lineages-SEED.png`, a colour
    /// to each node's tree lineage, the one of the broadleaves, conifers and palms that lives at it
    /// best: `ISOSTATE_MAPS=DIR cargo test -p isostate-viewer --profile work planet_s_lands --
    /// --nocapture`.
    #[test]
    fn a_planet_s_lands_of_one_climate_keep_lineages_of_their_own() {
        use isostate_core::globeland::{grid::from_lat_lon, make, picture::Image, small_planet};
        let cat = Catalogue::standard();
        let nl = cat.lineages.len();
        let trees: Vec<usize> = (0..nl).filter(|&l| ROLES[cat.lineages[l].role].kind == Kind::Tree).collect();
        for seed in [1, 2, 3] {
            let area = make(seed, &small_planet()).unwrap();
            let h = &area.history;
            let (nodes, e) = (h.nodes(), h.eras);
            let (lives, fit) = (of_history(cat, h), fits(cat, h));
            let suits = |a: usize| (0..nl).filter(|&l| fit[l * nodes + a] >= PASS).collect::<Vec<_>>();
            let live = |a: usize| (0..nl).filter(|&l| lives[a * nl + l] > 0.0).collect::<Vec<_>>();
            let share = |x: &[usize], y: &[usize]| x.iter().filter(|l| y.contains(l)).count() as f64 / x.len().max(y.len()).max(1) as f64;
            // the nodes by the lineages their months suit, and of each two alike, how many of
            // what lives at either lives at both
            let mut by: std::collections::BTreeMap<Vec<usize>, Vec<usize>> = std::collections::BTreeMap::new();
            for a in 0..nodes {
                by.entry(suits(a)).or_default().push(a);
            }
            let keys: Vec<&Vec<usize>> = by.keys().collect();
            let (mut one, mut two) = ((0.0, 0usize), (0.0, 0usize));
            for (i, x) in keys.iter().enumerate() {
                for y in keys[i..].iter().filter(|y| share(x, y) >= 0.9) {
                    for &a in by[*x].iter().step_by(7) {
                        for &b in by[*y].iter().step_by(7).filter(|&&b| b != a) {
                            let s = share(&live(a), &live(b));
                            let land = if h.piece[a * e + e - 1] == h.piece[b * e + e - 1] { &mut one } else { &mut two };
                            *land = (land.0 + s, land.1 + 1);
                        }
                    }
                }
            }
            let (one, two) = (one.0 / one.1.max(1) as f64, two.0 / two.1.max(1) as f64);
            let living = (0..nl).filter(|&l| (0..nodes).any(|a| lives[a * nl + l] > 0.0)).count();
            let lands = (0..nodes).map(|a| h.piece[a * e + e - 1]).collect::<std::collections::BTreeSet<_>>().len();
            let per = (0..nodes).map(|a| live(a).len()).sum::<usize>() as f64 / nodes.max(1) as f64;
            eprintln!("planet {seed}: {nodes} nodes on {lands} lands, {living} of {nl} lineages living, {per:.1} at a node; of two alike in climate, {:.2} of what lives at either lives at both on one land, {:.2} on two", one, two);
            // the land a tree suits that none has come to, and the trees most widely the best
            let bare = (0..nodes).filter(|&a| trees.iter().any(|&l| fit[l * nodes + a] >= PASS) && !trees.iter().any(|&l| lives[a * nl + l] > 0.0)).count();
            let wooded = (0..nodes).filter(|&a| trees.iter().any(|&l| fit[l * nodes + a] >= PASS)).count();
            assert!(two < one && living > nl / 2 && bare * 8 < wooded, "planet {seed}");
            let mut best = vec![0usize; nl];
            for a in 0..nodes {
                if let Some(l) = trees.iter().copied().filter(|&l| lives[a * nl + l] > 0.0).max_by(|&l, &k| (lives[a * nl + l] * fit[l * nodes + a]).total_cmp(&(lives[a * nl + k] * fit[k * nodes + a]))) {
                    best[l] += 1;
                }
            }
            let mut top: Vec<usize> = (0..nl).filter(|&l| best[l] > 0).collect();
            top.sort_by_key(|&l| std::cmp::Reverse(best[l]));
            eprintln!("  of {wooded} nodes a tree suits, {bare} with none; the most the best: {}", top.iter().take(6).map(|&l| format!("{} {}", cat.lineages[l].name, best[l])).collect::<Vec<_>>().join(", "));
            if let Some(dir) = std::env::var_os("ISOSTATE_MAPS") {
                let (w, hh) = (720, 360);
                let mut m = Image::new(w, hh, [22, 34, 58]);
                let (hg, node_of) = (h.grid(), h.node_of_cell());
                for y in 0..hh {
                    for x in 0..w {
                        let (lat, lon) = ((0.5 - (y as f64 + 0.5) / hh as f64) * std::f64::consts::PI, ((x as f64 + 0.5) / w as f64 - 0.5) * std::f64::consts::TAU);
                        let a = node_of[hg.cell_of(from_lat_lon(lat, lon))];
                        if a == lineage::NONE {
                            continue;
                        }
                        let a = a as usize;
                        let best = trees.iter().copied().filter(|&l| lives[a * nl + l] > 0.0).max_by(|&l, &k| (lives[a * nl + l] * fit[l * nodes + a]).total_cmp(&(lives[a * nl + k] * fit[k * nodes + a])));
                        let none = if trees.iter().any(|&l| fit[l * nodes + a] >= PASS) { [250, 250, 250] } else { [150, 140, 115] };
                        m.set(x, y, best.map_or(none, |l| {
                            // a hue to each lineage, by the golden angle
                            let hue = (l as f64 * 0.618_034).fract() * 6.0;
                            let f = |n: f64| {
                                let k = (n + hue) % 6.0;
                                (225.0 - 150.0 * (k.min(4.0 - k).clamp(0.0, 1.0))) as u8
                            };
                            [f(5.0), f(3.0), f(1.0)]
                        }));
                    }
                }
                m.text(8, 8, &format!("PLANET {seed} TREE LINEAGES"), 2, [240, 240, 240]);
                m.save(&std::path::Path::new(&dir).join(format!("lineages-{seed}.png"))).unwrap();
            }
        }
    }

    /// A game's land has what its own months suit (`Land`, `lineage::Beyond`): of its cells whose
    /// months suit a tree that lives within its seeds' reach of them (`CHANCE_RAD`), few have none
    /// that suits them, though their nodes' months may suit others. Its numbers are written out,
    /// beside those of the cells' nodes' lineages alone, as the land had them before (round 76, on
    /// planet 7: a third of its trees), and of the cells whose trees live too far off to come, as
    /// the planet's own wanting.
    #[test]
    fn a_game_s_land_has_trees_where_its_own_months_suit_one() {
        use isostate_core::globeland::{make, small_planet};
        let cat = Catalogue::standard();
        let nl = cat.lineages.len();
        let trees: Vec<usize> = (0..nl).filter(|&l| ROLES[cat.lineages[l].role].kind == Kind::Tree).collect();
        let spreading = cat.spreading();
        for seed in [1, 2, 3] {
            let a = make(seed, &small_planet()).unwrap();
            let land = Land::of(cat, &a.history, &a.node, &a.months, a.w, a.h);
            let (fit, at_node) = (fits(cat, &a.history), of_history(cat, &a.history));
            let beyond = lineage::Beyond::of(&a.history, &spreading, &fit, &at_node);
            let (mut wooded, mut bare, mut was, mut wanting) = (0, 0, 0, 0);
            for c in (0..a.w * a.h).filter(|&c| a.node[c] != lineage::NONE && c < a.months.temp_c.len()) {
                let fit = cat.fits(&Climate::of(a.months.lat_deg[c], &a.months.temp_c[c], &a.months.rain_mm[c]));
                let n = a.node[c] as usize;
                let suited: Vec<usize> = trees.iter().copied().filter(|&l| fit[l] >= PASS).collect();
                if suited.is_empty() {
                    continue;
                }
                if !suited.iter().any(|&l| beyond.far(n, l) <= spreading[l].chance_rad) {
                    wanting += 1;
                    continue;
                }
                let shares = land.shares(c, nl);
                wooded += 1;
                bare += !suited.iter().any(|&l| shares[l] > 0.0) as usize;
                was += !suited.iter().any(|&l| at_node[n * nl + l] > 0.0) as usize;
            }
            eprintln!("planet {seed}: of {wooded} cells of land a tree within reach suits, {bare} have none that suits them; by their nodes' lineages alone, {was}; and {wanting} whose trees live too far off");
            assert!(wooded > 0 && bare * 20 < wooded, "planet {seed}: {bare} of {wooded}");
        }
    }

    /// The Earth's lands kept apart: the regions a lineage may live in and no other, as the
    /// Earth's own are, by its seas and its deserts and its cold.
    const APART: [(&str, &[&str]); 6] = [
        ("eucalypts", &["australia"]),
        ("kangaroos", &["australia"]),
        ("koalas", &["australia"]),
        ("cacti", AMERICAS),
        ("new world monkeys", AMERICAS),
        ("sloths", AMERICAS),
    ];
    /// And the regions a lineage lives in none of.
    const NOT_IN: [(&str, &[&str]); 7] = [
        ("macaques", AMERICAS),
        ("langurs", AMERICAS),
        ("oaks", &["australia", "new zealand"]),
        ("roe deer", &["australia", "new zealand"]),
        ("red deer", &["australia", "new zealand"]),
        ("hyenas", AMERICAS),
        ("giraffes", AMERICAS),
    ];
    const AMERICAS: &[&str] = &["eastern north america", "western north america", "north american arctic", "central america", "amazonia", "eastern brazil", "patagonia"];

    /// The ruler (Pink 4): the catalogue's lineages spread over the Earth's own history, each from
    /// the node of the region it began in (`Lineage::earth`) that suits it best, live where its
    /// rows say they live on the Earth. Of the regions whose months suit a lineage (some node of
    /// it, `PASS`) and where its rows live, it reaches most (its recall); and of the regions it
    /// reaches, its rows live in more than half (its precision): a lower bound, as a row names
    /// only the regions it is drawn in, and many a lineage lives wider (the planes, the elms, the
    /// hares, the wolves). Its lands are kept apart as the Earth's are (`APART`, `NOT_IN`). What it
    /// gets wrong is written out, worst first:
    /// `cargo test -p isostate-viewer --profile work lineages -- --nocapture`. It misses most
    /// what crossed the north when it was warmer than today, the oaks from America to the Old
    /// World: the history's lands are walked by today's months, there being no others. And the
    /// wild cattle miss Africa, whose buffaloes their row lumps with the Old World's oxen.
    #[test]
    fn the_earth_s_lineages_spread_over_its_history_live_where_they_live() {
        let cat = Catalogue::standard();
        let (h, region) = earth(cat);
        let (nodes, nl) = (h.nodes(), cat.lineages.len());
        let fit = fits(cat, &h);
        let begin: Vec<Option<usize>> = cat
            .lineages
            .iter()
            .enumerate()
            .map(|(l, lin)| (0..nodes).filter(|&a| region[a] == lin.earth).max_by(|&a, &b| fit[l * nodes + a].total_cmp(&fit[l * nodes + b]).then(b.cmp(&a))))
            .collect();
        let lives = lineage::spread(&h, &cat.spreading(), &fit, 0, Some(&begin));
        let mut regions: Vec<Region> = region.clone();
        regions.sort_by_key(|&g| g as usize);
        regions.dedup();
        let (mut right, mut should, mut reached) = (0, 0, 0);
        let mut lines: Vec<(usize, String)> = Vec::new();
        for (l, lin) in cat.lineages.iter().enumerate() {
            let suited: Vec<Region> = regions.iter().copied().filter(|&g| (0..nodes).any(|a| region[a] == g && fit[l * nodes + a] >= PASS)).collect();
            let named = named_in(cat, l, &suited);
            let here: Vec<Region> = regions.iter().copied().filter(|&g| (0..nodes).any(|a| region[a] == g && lives[a * nl + l] > 0.0)).collect();
            let hit = here.iter().filter(|g| named.contains(g)).count();
            let (missed, over): (Vec<&str>, Vec<&str>) = (named.iter().filter(|g| !here.contains(g)).map(|g| g.name()).collect(), here.iter().filter(|g| !named.contains(g)).map(|g| g.name()).collect());
            right += hit;
            should += named.len();
            reached += here.len();
            let start = begin[l].map_or(0.0, |a| fit[l * nodes + a]);
            assert!(start >= PASS, "{} begins in {}, which it does not suit", lin.name, lin.earth.name());
            if !missed.is_empty() || !over.is_empty() {
                lines.push((missed.len() + over.len(), format!("{} ({}, {} Myr, from {}): missed {missed:?}, over {over:?}", lin.name, ROLES[lin.role].name, lin.age, lin.earth.name())));
            }
            let names = |gs: &[Region]| gs.iter().map(|g| g.name()).collect::<Vec<_>>();
            if let Some((_, only)) = APART.iter().find(|a| a.0 == lin.name) {
                assert!(here.iter().all(|g| only.contains(&g.name())), "{} lives in {:?}, past {only:?}", lin.name, names(&here));
            }
            if let Some((_, not)) = NOT_IN.iter().find(|a| a.0 == lin.name) {
                assert!(here.iter().all(|g| !not.contains(&g.name())), "{} lives in {:?}, in {not:?}", lin.name, names(&here));
            }
        }
        lines.sort_by_key(|l| std::cmp::Reverse(l.0));
        for (_, l) in &lines {
            eprintln!("{l}");
        }
        let (recall, precision) = (right as f32 / should.max(1) as f32, right as f32 / reached.max(1) as f32);
        eprintln!("{} lineages over {nodes} places in {} regions: recall {recall:.2} ({right} of {should}), precision {precision:.2} ({right} of {reached})", nl, regions.len());
        assert!(recall >= 0.85 && precision >= 0.55, "recall {recall}, precision {precision}");
        for (name, _) in APART.iter().chain(&NOT_IN) {
            assert!(cat.lineages.iter().any(|l| l.name == *name), "{name}");
        }
    }

    /// Why a region has the trees it has (run by hand: `--ignored`, a minute or two to make the
    /// planet): of each lineage of the broadleaves and the conifers, how many of the region's nodes
    /// its rows suit, where it began and in which eras that land lay with the region's, and how far
    /// it lives there with the rest and alone. Planet 7's region at 57° N, 120° E (it reaches from
    /// 29° N to 85° N: the planet's radius is 350 km), or the region `ISOSTATE_AUDIT_AT=lat,lon` of
    /// planet `ISOSTATE_AUDIT_SEED`, each the game's own planet. There (20 December 2026) the
    /// pines, the spruces, the firs and the larches suit a quarter of its nodes, but each began on
    /// the southern lands, at 50° to 60° S, which lay with the north only before they began; the
    /// hemlocks, the cypresses and the oaks began at 35° to 38° N after its land had parted from
    /// theirs, over a sea wider than they cross; and the yews began at 44° N while the lands were
    /// one, and did not reach it over the land that suited them before they parted. Its conifers
    /// are the junipers, which began on its own land, and its woods its alders, willows and
    /// poplars. The planet's history, as the spreading means it.
    #[test]
    #[ignore]
    fn why_a_region_has_the_trees_it_has() {
        let cat = Catalogue::standard();
        let at = std::env::var("ISOSTATE_AUDIT_AT").ok().and_then(|s| s.split_once(',').map(|(a, b)| (a.parse::<f64>().unwrap(), b.parse::<f64>().unwrap()))).unwrap_or((57.0, 120.0));
        let seed: u64 = std::env::var("ISOSTATE_AUDIT_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(7);
        // the game's planet (`GlobeParams::game`: its lowland), not the plain one
        let a = isostate_core::globeland::make_at(seed, &isostate_core::globeland::GlobeParams::game().settings().unwrap(), Some(at)).unwrap();
        let h = &a.history;
        let nodes = h.nodes();
        let mut here: Vec<usize> = a.node.iter().filter(|&&n| n != lineage::NONE && (n as usize) < nodes).map(|&n| n as usize).collect();
        here.sort();
        here.dedup();
        let lats: Vec<f32> = here.iter().map(|&n| h.climate[n].lat_deg).collect();
        eprintln!("planet {seed} at {at:?}: {} nodes of {nodes}, latitudes {:.1} to {:.1}; {} eras of {} Myr", here.len(), lats.iter().cloned().fold(f32::MAX, f32::min), lats.iter().cloned().fold(f32::MIN, f32::max), h.eras, h.era_myr);
        let spreading = cat.spreading();
        let fit = fits(cat, h);
        let begins = lineage::origins(h, &spreading, &fit, h.seed());
        let all = lineage::spread(h, &spreading, &fit, h.seed(), None);
        let nl = cat.lineages.len();
        let role = |name: &str| crate::living::ROLES.iter().position(|r| r.name == name).unwrap();
        let roles = [role("conifer"), role("broadleaf")];
        for (l, lin) in cat.lineages.iter().enumerate().filter(|(_, lin)| roles.contains(&lin.role)) {
            let f = &fit[l * nodes..(l + 1) * nodes];
            let suits = here.iter().filter(|&&n| f[n] >= lineage::PASS).count();
            let best = here.iter().map(|&n| f[n]).fold(0.0f32, f32::max);
            let with = here.iter().map(|&n| all[n * nl + l]).sum::<f32>() / here.len() as f32;
            // alone: its own lineage, nothing to keep it off
            let alone = lineage::spread(h, &spreading[l..l + 1], f, h.seed(), Some(&begins[l..l + 1]));
            let by_itself = here.iter().map(|&n| alone[n]).sum::<f32>() / here.len() as f32;
            let k0 = h.era_of(lin.age as f64);
            let origin = begins[l].map(|o| {
                let pieces: Vec<u32> = (0..h.eras).map(|k| h.piece[o * h.eras + k]).collect();
                let ours: Vec<u32> = (0..h.eras).map(|k| h.piece[here[0] * h.eras + k]).collect();
                let together = (0..h.eras).filter(|&k| pieces[k] != lineage::NONE && pieces[k] == ours[k]).map(|k| k.to_string()).collect::<Vec<_>>().join(",");
                format!("began at {:.0}° in era {k0} (pieces {pieces:?}; ours {ours:?}; one land in eras [{together}])", h.climate[o].lat_deg)
            }).unwrap_or_else(|| "began nowhere".into());
            eprintln!("{:<14} {:<9} age {:>5.0}: suits {suits:>3} of {} here (best {best:.2}); lives here {with:.2} with the rest, {by_itself:.2} alone; {origin}", lin.name, crate::living::ROLES[lin.role].name, lin.age, here.len());
        }
    }
}
