//! A piece of a globe in place of the island (docs/rules/land.md, "Stage 5b:
//! a piece of a globe"; `globeland.rs`).
//!
//! The land as it comes since stage 5c2. Off (`--island globe=0`), the switch
//! is nothing: the parameters do not name it, and the island is the island
//! maker's. On, a small planet's area (the plates on 48 cells a
//! side, the wear on 48, 72 and 96, as the globe's own tests make it, kept on
//! disk in place of the full planet) becomes the land: its water lines up as the
//! core holds it, its frontier holds no town, road, rail, farm or works, and a
//! game runs a few years on it with the books balanced. Played under the game's
//! rules with six families.
#![allow(non_snake_case)]

use isostate_core::globeland::{self, GlobeParams};
use isostate_core::island::Island;
use isostate_core::landwater::RiverEnd;
use isostate_core::*;
use isostate_globe::Settings;

/// The game's rules on island `seed`, its planet the small one, kept where
/// the game looks for it.
fn on_small_globe(seed: u64, landfall: bool) -> Params {
    let dir = std::env::temp_dir().join(format!("isostate-globeland-test-{}", std::process::id()));
    globeland::set_cache_dir(dir);
    let mut P = default_params();
    P.seed = seed;
    P.n_families = 6;
    if landfall {
        landfall::set_start(&mut P, "landfall").unwrap();
    }
    assert!(P.land.globe.enabled && (P.W, P.H) == (globeland::GLOBE_W, globeland::GLOBE_H));
    if !globeland::cached(seed, &P.land.globe) {
        let a = globeland::make(seed, &globeland::small_planet()).expect("a played area on the small planet");
        globeland::keep(seed, &P.land.globe, &a).unwrap();
    }
    P
}

#[test]
fn off_the_switch_is_nothing() {
    // the island maker's land (`globe=0`, `params::island_params`): the switch off, not written
    // out, on the island's map
    let P = params::island_params();
    assert!(!P.land.globe.enabled && P.land.globe.off() && (P.W, P.H) == (120, 84));
    assert!(!serde_json::to_string(&P).unwrap().contains("globe"), "the switch is written out while it is off");
    assert!(P.check().is_ok());
    let mut O = default_params();
    assert_eq!(Island::parse("globe=0").unwrap().set(&mut O).unwrap().words(), "globe=0");
    assert!(O == P, "globe=0 on the game's rules is the island maker's land");
    // on, as the game's rules come: the globe's map, and nothing to say
    let G = default_params();
    assert!(G.land.globe.enabled && (G.W, G.H) == (84, 120) && G.check().is_ok());
    assert!(Island::read(&G).plain() && Island::read(&G).words().is_empty());
    // it asks for the globe's map; the island's settings set both
    let mut Q = params::island_params();
    Q.land.globe.enabled = true;
    assert!(Q.check().unwrap_err().contains("W=84 and H=120"));
    for words in ["rain=1.5,radius=500,people=60000", "globe=1,rain=1.5,radius=500,people=60000"] {
        let (mut R, mut S) = (default_params(), params::island_params());
        let said = Island::parse(words).unwrap();
        let read = said.set(&mut R).unwrap();
        assert!(R.land.globe.enabled && (R.W, R.H) == (84, 120) && R.check().is_ok());
        assert_eq!(R.land.globe.knobs.get("rain"), Some(&1.5));
        // (said on the game's rules it reads back without `globe=1`, which is how the land comes)
        assert_eq!(read.words(), "radius=500,rain=1.5,people=60000");
        assert_eq!(Island::parse(&read.words()).unwrap(), read);
        // and `globe=1` said over the island maker's land turns the globe on
        if words.starts_with("globe=1") {
            said.set(&mut S).unwrap();
            assert!(S == R);
        }
    }
    // a knob out of its range, the island's hills on the globe: refused in words
    assert!(Island::parse("radius=5000").unwrap().set(&mut default_params()).unwrap_err().contains("outside its range"));
    assert!(Island::parse("hills=1200").unwrap().set(&mut default_params()).unwrap_err().contains("does nothing on a piece of a globe"));
    // and a globe's knob on the island maker's island
    assert!(Island::parse("globe=0,radius=500").is_err() || Island::parse("globe=0,radius=500").unwrap().set(&mut default_params()).is_err());
    // every knob reachable by name, at its default the planet's settings as they come
    for k in isostate_globe::KNOBS.iter() {
        let g = GlobeParams { enabled: true, knobs: [(k.key.to_string(), k.default)].into_iter().collect() };
        assert_eq!(g.settings().unwrap(), Settings::default(), "the knob {} at its default", k.key);
    }
}

#[test]
fn a_game_on_a_piece_of_a_globe_is_saved_and_played_again_on_it() {
    let P = on_small_globe(3, false);
    let island = Island::read(&P);
    assert!(island.on_globe() && island.plain());
    let mut g = save::Game::begin_with(Rules::Game, 3, 6, 0, 2050, true, false, save::Switches::default(), &island).unwrap();
    assert!(g.on_land() && g.island() == island && g.sim.params.land.globe.enabled);
    g.year().unwrap();
    let text = g.save(0).to_text();
    assert!(!text.contains("\"island\"") && text.contains("\"format\": 4"), "a piece of a globe is the land as it comes: the save says nothing of it");
    let back = save::load(&save::Save::from_text(&text).unwrap(), |_| {}).unwrap();
    assert!(!back.drifted && back.refused.is_empty());
    assert_eq!(back.game.sim.st.world.terrain, g.sim.st.world.terrain);
    assert_eq!(save::check(&back.game.sim), save::check(&g.sim));
}

#[test]
fn a_small_globe_lines_up_keeps_its_frontier_wild_and_runs() {
    for (seed, landfall) in [(1, false), (3, true)] {
        let P = on_small_globe(seed, landfall);
        let g = &P.land.globe;
        // the area kept on disk reads back to the bit
        let a = globeland::area(seed, g).unwrap();
        assert_eq!(globeland::from_bytes(&globeland::to_bytes(&a)).as_ref(), Some(&a));
        assert!(a.faults.is_empty(), "seed {seed}: the hand-over's water: {}", a.faults.join("; "));
        let world = landcells::generate_land(seed, P.W, P.H, P.n_towns, &P.land);
        let lf = world.landform.as_deref().unwrap();
        let (W, H, N) = (world.W, world.H, world.W * world.H);
        assert_eq!((W, H), (84, 120));
        // the water lines up: every river falls to its end, and ends in the sea, a
        // lake, a bigger river, or on the land where the planet's water goes no further
        let node = |x: f32, y: f32| ((y * lf.fine as f32) as usize).min(lf.fh - 1) * lf.fw + ((x * lf.fine as f32) as usize).min(lf.fw - 1);
        let mut on_land = 0;
        for (k, r) in lf.rivers.iter().enumerate() {
            for i in 1..r.level.len() {
                assert!(r.level[i] <= r.level[i - 1] + 1e-3, "seed {seed}: river {k} rises at point {i}");
            }
            let (x, y) = (*r.x.last().unwrap(), *r.y.last().unwrap());
            match r.end {
                RiverEnd::Sea => assert!(lf.height[node(x, y)] <= 0.0 || lf.lake_id[node(x, y)] == 0, "seed {seed}: river {k} ends off the sea"),
                RiverEnd::Lake(l) => assert!(l < lf.lakes.len()),
                RiverEnd::River(m) => assert!(m < lf.rivers.len() && m != k),
                RiverEnd::Land => on_land += 1,
            }
            let (mut cur, mut hops) = (k, 0);
            while let RiverEnd::River(m) = lf.rivers[cur].end {
                cur = m;
                hops += 1;
                assert!(hops <= lf.rivers.len(), "seed {seed}: the rivers below river {k} join in a ring");
            }
        }
        // the globe's water in the game (docs/designs/globe.md): no water is kept as sea that does
        // not reach the open sea, across the map's edge; every river that runs out across the
        // frontier, or comes in over it, reaches the map's edge; and no river stands above the
        // sea at its mouth (no point of it within 250 m of the sea more than 3 m up)
        let (fw, fh) = (lf.fw, lf.fh);
        let wet = |k: usize| lf.height[k] < 0.0 && lf.lake_id[k] == 0;
        let rim = |k: usize| k % fw == 0 || k / fw == 0 || k % fw == fw - 1 || k / fw == fh - 1;
        let mut open = vec![false; fw * fh];
        let mut stack: Vec<usize> = (0..fw * fh).filter(|&k| rim(k) && wet(k)).collect();
        for &k in &stack {
            open[k] = true;
        }
        while let Some(k) = stack.pop() {
            let (i, j) = ((k % fw) as isize, (k / fw) as isize);
            for (dj, di) in world::NEIGH8 {
                let (x, y) = (i + di, j + dj);
                if x >= 0 && y >= 0 && x < fw as isize && y < fh as isize {
                    let m = y as usize * fw + x as usize;
                    if wet(m) && !open[m] {
                        open[m] = true;
                        stack.push(m);
                    }
                }
            }
        }
        let shut = (0..fw * fh).filter(|&k| wet(k) && !open[k]).count();
        assert_eq!(shut, 0, "seed {seed}: {shut} nodes of sea do not reach the open sea");
        let to_edge = |x: f32, y: f32| x.min(y).min(W as f32 - x).min(H as f32 - y);
        let (mut out, mut came) = (0, 0);
        for (k, r) in lf.rivers.iter().enumerate() {
            let m = r.x.len();
            if m < 2 {
                continue;
            }
            let (x1, y1) = (r.x[m - 1], r.y[m - 1]);
            if r.end == RiverEnd::Land && to_edge(x1, y1) < 1.0 {
                assert!(to_edge(x1, y1) < 1e-3, "seed {seed}: river {k} runs out {:.0} m short of the map's edge", to_edge(x1, y1) * 2000.0);
                out += 1;
            }
            if r.flow[0] > 1.0 && to_edge(r.x[0], r.y[0]) < 1.0 {
                assert!(to_edge(r.x[0], r.y[0]) < 1e-3, "seed {seed}: river {k} comes in {:.0} m inside the map's edge", to_edge(r.x[0], r.y[0]) * 2000.0);
                came += 1;
            }
            if r.end == RiverEnd::Sea {
                let mut s = 0.0;
                for i in (0..m - 1).rev() {
                    s += (r.x[i + 1] - r.x[i]).hypot(r.y[i + 1] - r.y[i]) * 2000.0;
                    if s > 250.0 {
                        break;
                    }
                    assert!(r.level[i] <= 3.0, "seed {seed}: river {k} stands {:.1} m above the sea {s:.0} m from its mouth", r.level[i]);
                }
            }
        }
        eprintln!("seed {seed}: {out} rivers run out at the map's edge, {came} come in at it");
        // the globe's water, a second pass: a river carried to the map's edge turns in its last
        // kilometre (or first, coming in) no more in any 500 m than the core's own line does
        // anywhere (`globeland::carry`), or 10 degrees where that is straighter; the core's own
        // line is up to its last point (from its first) at a node's middle, where its lines end
        // and begin, and one shorter than 500 m has no way of its own to judge by
        let mid = |v: f32| ((v * lf.fine as f32 - 0.5) - (v * lf.fine as f32 - 0.5).round()).abs() < 1e-3;
        let mut judged = 0;
        for (k, r) in lf.rivers.iter().enumerate() {
            let m = r.x.len();
            if m < 2 {
                continue;
            }
            let ends = [(false, r.end == RiverEnd::Land && to_edge(r.x[m - 1], r.y[m - 1]) < 1e-3), (true, r.flow[0] > 1.0 && to_edge(r.x[0], r.y[0]) < 1e-3)];
            for (head, at) in ends {
                if !at {
                    continue;
                }
                let (j0, j1) = ((0..m).find(|&i| mid(r.x[i]) && mid(r.y[i])).unwrap_or(0), (0..m).rev().find(|&i| mid(r.x[i]) && mid(r.y[i])).unwrap_or(m - 1));
                let own_m: f32 = (j0 + 1..=j1.max(j0)).map(|i| (r.x[i] - r.x[i - 1]).hypot(r.y[i] - r.y[i - 1]) * 2000.0).sum();
                if own_m < 500.0 {
                    continue;
                }
                let kb = globeland::back_from(&r.x, &r.y, 1000.0, head);
                let (last, own) = if head { (globeland::most_turn(&r.x, &r.y, 0, kb, 500.0), globeland::most_turn(&r.x, &r.y, j0, m - 1, 500.0)) } else { (globeland::most_turn(&r.x, &r.y, kb, m - 1, 500.0), globeland::most_turn(&r.x, &r.y, 0, j1, 500.0)) };
                assert!(last <= own.max(globeland::BEND_LEAST_DEG) + 0.5, "seed {seed}: river {k} turns {last:.0} degrees in its kilometre at the map's edge, its own bends {own:.0}");
                judged += 1;
            }
        }
        // and every lake made of a pocket of the planet's sea spills or loses its water to the air
        let (pockets, spilling) = pockets_hold(seed, &a);
        eprintln!("seed {seed}: {judged} ends at the map's edge judged by their bends; {pockets} lakes of the planet's sea, {spilling} of them spilling");
        // the cells' water runs downhill to the sea, a lake or an end, with no ring
        for c in 0..N {
            let (mut cur, mut hops) = (c, 0);
            while world.land[cur] && world.down[cur] >= 0 {
                cur = world.down[cur] as usize;
                hops += 1;
                assert!(hops <= N, "seed {seed}: the cells below {c} run in a ring");
            }
        }
        // the frontier: the map's outermost ring, and nobody's
        assert_eq!(lf.wild.len(), N);
        for c in 0..N {
            let edge = c % W == 0 || c / W == 0 || c % W == W - 1 || c / W == H - 1;
            assert_eq!(lf.is_wild(c), edge);
            if edge && world.land[c] {
                assert!(world.fertility[c] == 0.0 && world.coal[c] == 0.0 && world.ore[c] == 0.0);
            }
        }
        assert!(world.town_sites.iter().all(|&c| !lf.is_wild(c)));
        assert!(lf.climate.as_ref().is_some_and(|m| m.temp_c.len() == N && (0..N).all(|c| m.coldest_c(c) <= m.warmest_c(c))));
        eprintln!("seed {seed}: {} land cells, {} towns, {} river lines ({on_land} end on the land), {} lakes", world.land.iter().filter(|&&l| l).count(), world.town_sites.len(), lf.rivers.len(), lf.lakes.len());

        // a few years of the game on it, the money checked every month
        let mut P = P.clone();
        P.end_year = Some(1754);
        let mut sim = sim::start(&P, default_content());
        assert!(sim.st.town_active.iter().any(|&a| a), "seed {seed}: no town at the start");
        while sim.year <= sim.end_year {
            sim::run_year(&mut sim).expect("the money check holds");
        }
        let st = &sim.st;
        let lf = st.world.landform.as_deref().unwrap();
        for c in (0..N).filter(|&c| lf.is_wild(c) && st.world.land[c]) {
            assert!(st.road[c] == 0 && st.rail[c] == 0, "seed {seed}: a road or rail on the frontier at {c}");
            assert_eq!(st.catch[c], -1, "seed {seed}: the frontier's cell {c} is in a town's market");
            assert_eq!(st.land_use[c], land::USE_WILD, "seed {seed}: the frontier's cell {c} is used");
        }
        for t in (0..st.T_max).filter(|&t| st.town_active[t]) {
            assert!(!lf.is_wild(st.town_node[t]), "seed {seed}: town {t} on the frontier");
        }
        for f in (0..st.F_count).filter(|&f| st.f_alive[f]) {
            assert!(!lf.is_wild(st.f_cell[f]), "seed {seed}: works {f} on the frontier");
        }
    }
}

/// Every lake made of a pocket of the planet's sea (`globeland::Mended`) spills at
/// its sill, its outlet's way leading away from it and never back, or is closed
/// and salt and loses to the air what runs into it (to a node's worth), or more
/// where it stands at the sea's level. How many lakes, and how many spill.
fn pockets_hold(seed: u64, a: &globeland::Area) -> (usize, usize) {
    let none = isostate_globe::wear::NONE;
    let mended = globeland::Mended::of(a, globeland::EARTH_TILT_DEG);
    let first = mended.lakes.len() - mended.from_sea;
    for (i, pk) in mended.pockets.iter().enumerate() {
        let id = (first + i) as u32;
        let l = &mended.lakes[first + i];
        assert_eq!(mended.lake.iter().filter(|&&v| v == id).count(), pk.lake_nodes);
        if pk.spills {
            assert!(l.outlet != none && mended.lake[l.outlet as usize] != id, "seed {seed}: pocket lake {i} spills by a node of its own");
            assert!((pk.level_m - pk.sill_m).abs() < 1e-9 && pk.inflow + 1e-9 >= pk.to_air, "seed {seed}: pocket lake {i} spills below its sill or loses more than it gets");
            let (mut cur, mut hops) = (l.outlet as usize, 0);
            while mended.rcv[cur] != none && !mended.sea[cur] && hops < mended.rcv.len() {
                cur = mended.rcv[cur] as usize;
                assert!(mended.lake[cur] != id, "seed {seed}: pocket lake {i}'s outflow comes back into it");
                hops += 1;
            }
            // (and every node of it drains, by way of its neighbours, to the outlet)
            for k in (0..mended.lake.len()).filter(|&k| mended.lake[k] == id) {
                let (mut cur, mut hops) = (k, 0);
                while cur != l.outlet as usize {
                    assert!(mended.rcv[cur] != none && hops < pk.lake_nodes + 1, "seed {seed}: a node of pocket lake {i} does not drain to its outlet");
                    cur = mended.rcv[cur] as usize;
                    hops += 1;
                }
            }
        } else {
            assert!(l.outlet == none && l.salt, "seed {seed}: closed pocket lake {i} has an outlet or is fresh");
            let node_loss = (pk.evaporation_mm - pk.rain_mm) / 1000.0 * (l.area_km2 / pk.lake_nodes as f64) * 1e6 / (365.25 * 86400.0);
            let loss = node_loss * pk.lake_nodes as f64;
            assert!(loss + node_loss + 1e-9 >= pk.inflow || pk.level_m >= pk.sill_m - 1e-9, "seed {seed}: closed pocket lake {i} takes in {:.3} m³/s and loses {loss:.3}", pk.inflow);
            assert!(pk.balance_m >= pk.level_m - 1e-9 || pk.level_m <= 1e-9, "seed {seed}: closed pocket lake {i} stands above what its water holds");
        }
    }
    (mended.pockets.len(), mended.pockets.iter().filter(|p| p.spills).count())
}

/// The globe's water, a second pass (docs/designs/globe.md, "The globe's water
/// in the game"): the small planet's areas have no pocket of sea, so two are
/// dug in seed 1's: a pit of nine nodes 30 m under the sea where its biggest
/// river runs, far from the sea and the edge, the land above it draining into
/// it, and one where the least water runs, its ring a trickle and its year a
/// desert's (no rain, the map's hottest months). The first spills, the second
/// is closed and loses its water to the air (`pockets_hold`). No run of the game.
#[test]
fn a_pocket_of_sea_spills_or_dries() {
    let P = on_small_globe(1, false);
    let mut a = globeland::area(1, &P.land.globe).unwrap();
    let (fw, fh) = (a.fw(), a.fh());
    let n = fw * fh;
    let none = isostate_globe::wear::NONE;
    // (a node with no sea, lake or edge within four nodes)
    let inland = |k: usize| {
        let (i, j) = ((k % fw) as isize, (k / fw) as isize);
        i >= 5 && j >= 5 && i + 5 < fw as isize && j + 5 < fh as isize && (-4..=4isize).all(|dj| (-4..=4isize).all(|di| {
            let q = (j + dj) as usize * fw + (i + di) as usize;
            !a.sea[q] && a.lake[q] == none
        }))
    };
    let wet = (0..n).filter(|&k| inland(k)).max_by(|&x, &y| a.q[x].total_cmp(&a.q[y])).unwrap();
    let dry = (0..n).filter(|&k| inland(k) && ((k % fw) as isize - (wet % fw) as isize).abs() > 12).min_by(|&x, &y| a.q[x].total_cmp(&a.q[y])).unwrap();
    for c in [wet, dry] {
        let (i, j) = (c % fw, c / fw);
        let pit: Vec<usize> = (j - 1..=j + 1).flat_map(|y| (i - 1..=i + 1).map(move |x| y * fw + x)).collect();
        for &k in &pit {
            a.sea[k] = true;
            a.ground_m[k] = -30.0;
            a.rcv[k] = none;
        }
        // the ring round it drains into it, and what drained through the pit drains into it
        for k in 0..n {
            if !a.sea[k] && a.rcv[k] != none && pit.contains(&(a.rcv[k] as usize)) {
                a.rcv[k] = c as u32;
            }
        }
        for dj in -2..=2isize {
            for di in -2..=2isize {
                let k = (j as isize + dj) as usize * fw + (i as isize + di) as usize;
                if !a.sea[k] {
                    a.rcv[k] = c as u32;
                    // (the dry one's ring a trickle)
                    if c == dry {
                        a.q[k] = 0.001;
                    }
                }
            }
        }
    }
    // the dry one under a desert's year: no rain, and the warmth of the hottest place on the map
    let cell = (dry / fw / a.fine) * a.w + (dry % fw) / a.fine;
    let hot = (0..a.w * a.h).max_by(|&x, &y| a.months.warmest_c(x).total_cmp(&a.months.warmest_c(y))).unwrap();
    a.months.rain_mm[cell] = [0.0; 12];
    a.months.temp_c[cell] = a.months.temp_c[hot];
    // (the land's order again, each node after the node its water goes to)
    a.order = globeland::drain_order(&a.sea, &a.rcv);
    assert_eq!(globeland::pockets(&a).len(), 2);
    let (pockets, spilling) = pockets_hold(1, &a);
    eprintln!("two pits dug: {pockets} lakes, {spilling} spilling");
    assert_eq!((pockets, spilling), (2, 1), "the wet pit spills and the dry one is closed");
    // their floors a shelf from their own shores (`globeland::lake_shelf`): the pits were 30 m
    // under the sea from side to side; no node of a lake is now deeper under its level than
    // the sand's profile at its distance from the lake's shore, the middle (750 m in) the
    // deepest; and no node outside those lakes has moved
    let m = globeland::Mended::of(&a, globeland::EARTH_TILT_DEG);
    let first = (m.lakes.len() - m.from_sea) as u32;
    let mut z: Vec<f64> = a.ground_m.iter().map(|&v| v as f64).collect();
    let before = z.clone();
    let deep = globeland::lake_shelf(&mut z, &m, fw, fh, a.fine);
    let most = globeland::shelf_depth(750.0, globeland::SHELF_SAND_A);
    for (i, pk) in m.pockets.iter().enumerate() {
        let id = first + i as u32;
        let under: Vec<f64> = (0..n).filter(|&k| m.lake[k] == id).map(|k| pk.level_m - z[k]).collect();
        let was = (0..n).filter(|&k| m.lake[k] == id).map(|k| pk.level_m - before[k]).fold(0.0, f64::max);
        let now = under.iter().copied().fold(0.0, f64::max);
        eprintln!("pocket lake {i}: {} nodes at {:.1} m, {was:.1} m deep as the planet left it, {now:.1} m with its shelf", under.len(), pk.level_m);
        assert!(was >= 30.0 && now <= most + 1e-9 && now >= globeland::shelf_depth(250.0, globeland::SHELF_SAND_A) - 1e-9, "pocket lake {i} is {now:.1} m deep; the shelf's most is {most:.1} m");
        assert!((deep[first as usize + i] - now).abs() < 1e-9, "pocket lake {i}'s depth is given as {:.1} m", deep[first as usize + i]);
    }
    assert!((0..n).all(|k| z[k] == before[k] || (m.lake[k] != isostate_globe::wear::NONE && m.lake[k] >= first)), "a node outside the pockets' lakes moved");
    assert!(deep[..first as usize].iter().zip(&m.lakes).all(|(d, l)| *d == l.depth_m), "a lake that was no pocket has another depth");
}

/// Stage 5c1 (docs/rules/land.md): on a piece of a globe the land is read by
/// its year and its slope, not its height. A high, flat, wet plateau (the
/// months of Addis Ababa's, 2,355 m up at 9° N) grows corn as well as the
/// island or better and is no mountain; the island's own year is the
/// island's corn land to the last digit; a cold top and a desert are not
/// corn land, and the top is a mountain however flat. No run of the game.
#[test]
fn a_high_flat_wet_cell_is_fertile_and_no_mountain() {
    use isostate_core::world::{HILLS, LOWLAND, MOUNTAINS};
    let island = globeland::island_season();
    assert!((globeland::corn_climate(&island, 0.0) - 1.0).abs() < 1e-12);
    assert!((island.growing_dd - 1732.0).abs() < 5.0 && island.wetness > 1.0 && island.wetness < 1.5, "{island:?}");
    let plateau = globeland::season(9.0, &[16.0, 17.0, 18.0, 18.4, 18.6, 17.6, 15.9, 15.9, 16.3, 15.9, 15.3, 15.1], &[13.0, 38.0, 67.0, 89.0, 86.0, 123.0, 250.0, 260.0, 170.0, 30.0, 8.0, 7.0], 23.4);
    assert!(plateau.wetness > 1.0 && plateau.warmest_c > 10.0, "{plateau:?}");
    assert!(globeland::corn_climate(&plateau, 0.0) >= 1.0, "{plateau:?}");
    assert_eq!(globeland::terrain(30.0, 0.01, &plateau), LOWLAND);
    assert_eq!(globeland::terrain(120.0, 0.06, &plateau), HILLS);
    assert_eq!(globeland::terrain(300.0, 0.1, &plateau), MOUNTAINS);
    assert_eq!(globeland::terrain(30.0, 0.25, &plateau), MOUNTAINS);
    // a flat top whose warmest month is 7 °C: above the tree line, no corn ripens
    let top = globeland::season(45.0, &[-12.0, -11.0, -8.0, -4.0, 0.0, 4.0, 7.0, 6.5, 3.0, -2.0, -7.0, -10.0], &[60.0; 12], 23.4);
    assert_eq!(globeland::terrain(30.0, 0.01, &top), MOUNTAINS);
    assert_eq!(globeland::corn_climate(&top, 0.0), 0.0);
    assert_eq!(globeland::trees_grow(&top), 0.0);
    // a hot desert grows little, unless its river waters it (the Nile's valley)
    let desert = globeland::season(25.0, &[15.0, 17.0, 20.0, 25.0, 29.0, 31.0, 31.0, 31.0, 29.0, 25.0, 20.0, 16.0], &[0.5; 12], 23.4);
    assert!(desert.wetness < 0.01 && globeland::corn_climate(&desert, 0.0) < 0.01, "{desert:?}");
    assert!(globeland::corn_climate(&desert, 1.0) > 1.5, "{desert:?}");
    assert_eq!(globeland::trees_grow(&desert), 0.0);
}

/// The viewer's folder of planets keeps the last few made or played
/// (`globeland::PLANETS_KEPT`): the oldest are deleted, nothing else is.
#[test]
fn the_planets_kept_are_the_newest_few() {
    let dir = std::env::temp_dir().join(format!("isostate-globeland-prune-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let t0 = std::time::SystemTime::now() - std::time::Duration::from_secs(3600);
    for k in 0..6u64 {
        let p = dir.join(format!("planet-{k}-0000.bin"));
        std::fs::write(&p, b"x").unwrap();
        std::fs::File::options().append(true).open(&p).unwrap().set_modified(t0 + std::time::Duration::from_secs(60 * k)).unwrap();
    }
    std::fs::write(dir.join("notes.txt"), b"kept").unwrap();
    assert_eq!(globeland::prune(&dir, globeland::PLANETS_KEPT), 6 - globeland::PLANETS_KEPT);
    let mut left: Vec<String> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    left.sort();
    assert_eq!(left, ["notes.txt", "planet-2-0000.bin", "planet-3-0000.bin", "planet-4-0000.bin", "planet-5-0000.bin"]);
    let _ = std::fs::remove_dir_all(&dir);
}
