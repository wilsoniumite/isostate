//! The tests' land (`params::test_land`): a piece cut out of planet 7's region
//! as the game comes, written once to `tests/data/test_land.bin` and never
//! made again by a test, so that a mend of the globe moves no test of a
//! mechanism (docs/rules/README.md, "Where a test is played").
//!
//!     cargo run --profile work -p isostate-core --example test_land -- map
//!     cargo run --profile work -p isostate-core --example test_land -- X Y W H [--write]
//!
//! The tests' land is `24 0 48 56`: coal, ore, a coast, a navigable river,
//! hills and woods, and room for the six first towns, deflated to 1.1 MB.
//!
//! `map` prints planet 7's region, a letter a cell (`~` sea, `.` lowland, `h`
//! hills, `M` mountains, `w` woods, `r` a navigable river, `c` coal, `o` ore),
//! to choose the piece by. `X Y W H` cuts the piece of `W` by `H` cells whose
//! corner is the cell `X`, `Y`, builds the world on it and says what it holds;
//! with `--write` it is written to the file (the planet's own format,
//! `globeland::to_bytes`, deflated). The planet is read from where it is kept
//! (`globeland::cache_dir`), or made and kept (a minute).
//!
//! The cut keeps the planet's water as it was: a node whose water went out of
//! the piece runs out across its edge, the water that came into the piece
//! across its edge comes in there (`Area::inflow`), and a lake whose outlet is
//! cut off spills across the edge.
#![allow(non_snake_case)]
use isostate_core::globeland::{self, Area, AreaLake, Months};
use isostate_core::landform::LandParams;
use isostate_core::world::{HILLS, MOUNTAINS, SEA, World};

const NONE: u32 = u32::MAX;
/// `isostate_globe::flat::END_EDGE`: the node's water leaves across the edge.
const END_EDGE: u8 = 2;

fn crop(a: &Area, x0: usize, y0: usize, w: usize, h: usize) -> Area {
    assert!(x0 + w <= a.w && y0 + h <= a.h, "the piece lies inside the region's {} by {} cells", a.w, a.h);
    let k = a.fine;
    let (fw, nfw) = (a.fw(), w * k);
    let inside = |n: usize| {
        let (x, y) = (n % fw, n / fw);
        x >= x0 * k && x < (x0 + w) * k && y >= y0 * k && y < (y0 + h) * k
    };
    let to = |n: usize| ((n / fw - y0 * k) * nfw + (n % fw - x0 * k)) as u32;
    let nodes: Vec<usize> = (0..a.sea.len()).filter(|&n| inside(n)).collect();
    let pick_f32 = |v: &[f32]| nodes.iter().map(|&n| v[n]).collect::<Vec<f32>>();
    // the lakes with a node in the piece, renumbered in their order
    let mut lake_to = vec![NONE; a.lakes.len()];
    let mut lakes = Vec::new();
    for &n in &nodes {
        let l = a.lake[n];
        if l != NONE && lake_to[l as usize] == NONE {
            lake_to[l as usize] = 0;
        }
    }
    for (l, lk) in a.lakes.iter().enumerate() {
        if lake_to[l] == NONE {
            continue;
        }
        lake_to[l] = lakes.len() as u32;
        let outlet = if lk.outlet != NONE && inside(lk.outlet as usize) { to(lk.outlet as usize) } else { NONE };
        lakes.push(AreaLake { x: lk.x - x0 as f32, y: lk.y - y0 as f32, outlet, ..lk.clone() });
    }
    let (mut rcv, mut end) = (Vec::with_capacity(nodes.len()), Vec::with_capacity(nodes.len()));
    for &n in &nodes {
        let r = a.rcv[n];
        if r != NONE && !inside(r as usize) {
            rcv.push(NONE);
            end.push(END_EDGE);
        } else {
            rcv.push(if r == NONE { NONE } else { to(r as usize) });
            end.push(a.end[n]);
        }
    }
    // the water that comes in across the piece's edge: the region's own inflow inside it,
    // and every node outside whose water goes to a node inside
    let mut inflow: std::collections::BTreeMap<u32, f32> = a.inflow.iter().filter(|i| inside(i.0 as usize)).map(|&(n, q)| (to(n as usize), q)).collect();
    for n in 0..a.sea.len() {
        let r = a.rcv[n];
        if !inside(n) && !a.sea[n] && r != NONE && inside(r as usize) && a.q[n] > 0.0 {
            *inflow.entry(to(r as usize)).or_insert(0.0) += a.q[n];
        }
    }
    let cells: Vec<usize> = (y0..y0 + h).flat_map(|y| (x0..x0 + w).map(move |x| y * a.w + x)).collect();
    let m = &a.months;
    // the deposits of the piece's nodes, in their order
    let (mut dep_first, mut deposits) = (vec![0u32], Vec::new());
    for &n in &nodes {
        deposits.extend_from_slice(a.deposits_at(n));
        dep_first.push(deposits.len() as u32);
    }
    Area {
        w,
        h,
        fine: k,
        sea: nodes.iter().map(|&n| a.sea[n]).collect(),
        ground_m: pick_f32(&a.ground_m),
        laid_m: pick_f32(&a.laid_m),
        ice_m: pick_f32(&a.ice_m),
        rock: nodes.iter().map(|&n| a.rock[n]).collect(),
        lith: nodes.iter().map(|&n| a.lith[n]).collect(),
        dep_first,
        deposits,
        rcv,
        end,
        order: a.order.iter().filter(|&&n| inside(n as usize)).map(|&n| to(n as usize)).collect(),
        surface_m: nodes.iter().map(|&n| a.surface_m[n]).collect(),
        q: pick_f32(&a.q),
        area_km2: pick_f32(&a.area_km2),
        lake: nodes.iter().map(|&n| if a.lake[n] == NONE { NONE } else { lake_to[a.lake[n] as usize] }).collect(),
        lakes,
        // (each river's months as it comes in, on `contrib/lexperimental`: its mean flow the
        // year round, as a region in `main`'s layout reads)
        inflow_year: inflow.values().map(|&q| [q; 12]).collect(),
        inflow: inflow.into_iter().collect(),
        months: Months {
            w,
            h,
            temp_c: cells.iter().map(|&c| m.temp_c[c]).collect(),
            rain_mm: cells.iter().map(|&c| m.rain_mm[c]).collect(),
            runoff_mm: cells.iter().map(|&c| m.runoff_mm[c]).collect(),
            koppen: cells.iter().map(|&c| m.koppen[c]).collect(),
            lat_deg: cells.iter().map(|&c| m.lat_deg[c]).collect(),
            station_m: cells.iter().map(|&c| m.station_m[c]).collect(),
        },
        // each cell's node of the living things' history, which is the planet's and kept whole
        node: cells.iter().map(|&c| a.node[c]).collect(),
        // the planet's small map is the viewer's, and no test's
        map_w: 0,
        map_h: 0,
        map_rgb: Vec::new(),
        outline: Vec::new(),
        faults: Vec::new(),
        ..a.clone()
    }
}

fn letter(w: &World, c: usize) -> char {
    if !w.land[c] {
        '~'
    } else if w.ore_at("coal", c) > 0.0 {
        'c'
    } else if w.ore_at("iron", c) > 0.0 {
        'o'
    } else if w.navigable[c] {
        'r'
    } else if w.terrain[c] == MOUNTAINS {
        'M'
    } else if w.terrain[c] == HILLS {
        'h'
    } else if w.forest0[c] > 0.5 {
        'w'
    } else {
        '.'
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let land = LandParams::game();
    let a = globeland::area(7, &land.globe).expect("planet 7's region");
    if args.first().map(String::as_str) == Some("map") {
        let w = globeland::build(&a, 7, a.w, a.h, 6, &land);
        println!("planet 7's region, {} by {} cells (x across in tens, y down)", a.w, a.h);
        for y in 0..a.h {
            println!("{y:3} {}", (0..a.w).map(|x| letter(&w, y * a.w + x)).collect::<String>());
        }
        return;
    }
    let n: Vec<usize> = args.iter().take(4).map(|s| s.parse().expect("X Y W H")).collect();
    let (x0, y0, cw, ch) = (n[0], n[1], n[2], n[3]);
    let piece = crop(&a, x0, y0, cw, ch);
    let w = globeland::build(&piece, 7, cw, ch, 6, &land);
    for y in 0..ch {
        println!("{y:3} {}", (0..cw).map(|x| letter(&w, y * cw + x)).collect::<String>());
    }
    let count = |f: &dyn Fn(usize) -> bool| (0..cw * ch).filter(|&c| f(c)).count();
    println!(
        "land {} of {} cells, coast {}, river {}, navigable {}, hills {}, mountains {}, woods {}, coal {}, ore {}, sea {}, first towns {} of 6",
        count(&|c| w.land[c]),
        cw * ch,
        count(&|c| w.coast[c]),
        count(&|c| w.river[c]),
        count(&|c| w.navigable[c]),
        count(&|c| w.terrain[c] == HILLS),
        count(&|c| w.terrain[c] == MOUNTAINS),
        count(&|c| w.land[c] && w.forest0[c] > 0.5),
        count(&|c| w.ore_at("coal", c) > 0.0),
        count(&|c| w.ore_at("iron", c) > 0.0),
        count(&|c| w.terrain[c] == SEA),
        w.town_sites.len()
    );
    let land: Vec<usize> = (0..cw * ch).filter(|&c| w.land[c]).collect();
    let mean = |v: &[f64]| land.iter().map(|&c| v[c]).sum::<f64>() / land.len().max(1) as f64;
    println!("woods of 1750 on the land, mean {:.2}, cells over 0.3 {}; woods that would grow, mean {:.2}", mean(&w.forest0), count(&|c| w.land[c] && w.forest0[c] > 0.3), mean(&w.forest_pot));
    let bytes = globeland::to_bytes(&piece);
    let packed = miniz_oxide::deflate::compress_to_vec(&bytes, 10);
    println!("the file: {} bytes, {} deflated", bytes.len(), packed.len());
    if args.iter().any(|s| s == "--write") {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join("data").join(globeland::TEST_LAND);
        std::fs::write(&path, &packed).expect("the tests' land written");
        println!("written to tests/data/{}", globeland::TEST_LAND);
    }
}
