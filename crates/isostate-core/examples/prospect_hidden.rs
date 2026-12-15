//! Prospecting's stage 0 (docs/designs/prospecting.md, "S0. How much lies
//! hidden"): how much of the island's coal and ore shows at the surface and
//! how much lies concealed, read from the planet's columns before any rule.
//! The game does not change: this reads the land as the game makes it.
//!
//!     cargo run --profile work -p isostate-core --example prospect_hidden -- [PLANETS] [--island SEEDS] [--pictures DIR]
//!
//! PLANETS is a list of planets as `sweep --seeds` takes it (`1-8`, `3,7`, or
//! `gate`, the landing gate's eight with their own settings); `1-8` when not
//! given; `none` for none. `--island SEEDS` adds the tests' frozen island for those seeds
//! (`1-8` when not given; `--island none` for none). `--pictures DIR` writes a
//! map of each land's coal and ore, shown against concealed. `--skip SEEDS`
//! passes over those planets where they come with no settings of their own
//! (`gate --skip 1-8` reads the gate's planets that 1-8 does not). Each planet is
//! made and worn here (about a minute on all threads), since the kept areas
//! hold only the riches within 300 m and not the columns under them.
//!
//! What is read, for coal and for iron (the game's ore), at each of the sixteen
//! points of each 500 m node, as the hand-over reads the riches
//! (`flat::hand_over`, `cell_riches`): the planet's column under the point's
//! cell, from the worn rock surface down, under the loose cover (`laid_m`).
//! - **Within 300 m** (today's measure, `NEAR_M` from the ground): the most
//!   any layer reaching within it holds, the depth below the ground to the top
//!   of the first layer holding the kind, and whether that layer is the one at
//!   the worn rock surface.
//! - **It shows** where that first layer is the surface's and the loose cover
//!   over it is at most a limit: 2, 5 and 10 m are read.
//! - **At 300 to 1,200 m**: the most in a layer whose top lies there, and each
//!   layer's amount times its metres in each depth range (a measure of the
//!   tons, where the amount alone is a grade).
//!
//! Then, by land:
//! 1. **Today's coal**, the game's own (`World::coal` over 0, so the frontier's
//!    wild ring holds none): the share that shows against the share concealed,
//!    by the depth to its top, 0-50, 50-150 and 150-300 m, at each limit. Each
//!    point weighs its share of its square's coal, so the shares are of the
//!    game's coal and add to 1.
//! 2. **How much lies at 300-1,200 m**: amount times metres there against
//!    within 300 m, the ground holding it only there, and the squares the
//!    game's measure would give coal with a reach of 1,200 m.
//! 3. **How much of each square's nodes the deposits cover**: over today's
//!    squares with coal, the share of their dry nodes that are workable (the
//!    node's own riches over the square's floor, 0.18 for coal and 0.15 for
//!    ore) and that hold any.
//! 4. **Bodies**: workable nodes joined at their sides or corners; their count
//!    and sizes, and the share of the concealed amount within 300 m lying in
//!    bodies with no show at all.
//! 5. **Against Britain in 1905** (28 per cent of coal within 1,220 m concealed
//!    and unproved): bodies of nodes workable within 1,200 m, and the share of
//!    their amount times metres in bodies with no show, beside the share at
//!    points that do not show. Coal joined to a show was "proved" by working
//!    along it (as at the Ruhr's edge), so the body's share is the lower bound
//!    and the point's the upper.
//!
//! The tests' frozen island has no columns: its coal is a seam laid deeper
//! toward a field's middle, worn down to along the valleys
//! (`landcells::make_world_in`). Its depth to the top is the seam's depth less
//! what was worn, under the river's silt; it shows where the land is worn to
//! the seam and the silt is thin. Its ore has no depth in its rule (bodies in
//! the old rocks, and ironstone as a share of the coal), so only its coal is read.
#![allow(non_snake_case)]
use isostate_core::globeland::{self, Area, COAL_SCALE, IRON_SCALE, WILD};
use isostate_core::island::Island;
use isostate_core::params::{default_params, test_island};
use isostate_globe::flat::{self, Frame};
use isostate_globe::picture::Image;
use isostate_globe::wear::{NONE, Stack};
use isostate_globe::{Rich, Worn};

/// The depths read, m below the ground: today's reach, and Britain's 4,000 ft.
const NEAR: f32 = 300.0;
const DEEP: f32 = 1200.0;
/// The loose cover's limits through which a show is seen, m.
const LIMITS: [f32; 3] = [2.0, 5.0, 10.0];
/// The depth bands to a deposit's top, m.
const BANDS: [f32; 3] = [50.0, 150.0, 300.0];
/// The limit the pictures and the verdict read (the middle one).
const MAIN: usize = 1;

/// What one point's column holds of one kind.
#[derive(Clone, Copy, Default)]
struct Col {
    /// The most within 300 m of the ground (the hand-over's `cell_riches`).
    near: u8,
    /// Depth below the ground of the top of the first layer holding the kind within 300 m, m.
    top_m: f32,
    /// That first layer is the one at the worn rock surface.
    surface: bool,
    /// The loose cover, m.
    laid: f32,
    /// The most in a layer whose top lies 300 to 1,200 m below the ground.
    deep: u8,
    /// The most within 1,200 m.
    far: u8,
    /// Amount times metres within 300 m, and at 300 to 1,200 m.
    thick_near: f32,
    thick_deep: f32,
}

impl Col {
    fn shows(&self, limit: f32) -> bool {
        self.near > 0 && self.surface && self.laid <= limit
    }
}

/// One point's column read for the kind `r`: the stack under it, the worn
/// rock surface's depth in it, and the loose cover over that.
fn column(st: &Stack, d: f32, laid: f32, r: Rich) -> Col {
    let mut c = Col { laid, ..Col::default() };
    let Some(k0) = st.at(d) else { return c };
    let near_on = NEAR - laid > 0.0;
    let near_end = d + (NEAR - laid);
    let deep_end = d + (DEEP - laid);
    let mut first = true;
    for k in k0..st.len {
        if st.top[k] >= deep_end {
            break;
        }
        let a = st.layer[k].holds(r);
        if a == 0 {
            continue;
        }
        let top = st.top[k].max(d);
        let bottom = if k + 1 < st.len { st.top[k + 1] } else { st.top[k] + st.layer[k].thick_m as f32 };
        c.far = c.far.max(a);
        // within 300 m exactly as `Stack::within` reads it (a layer whose top lies above its end)
        if near_on && st.top[k] < near_end {
            c.near = c.near.max(a);
            if first {
                c.top_m = laid + (top - d);
                c.surface = k == k0;
                first = false;
            }
            c.thick_near += a as f32 * (bottom.min(near_end) - top).max(0.0);
        } else {
            c.deep = c.deep.max(a);
        }
        let from = top.max(if near_on { near_end } else { d });
        c.thick_deep += a as f32 * (bottom.min(deep_end) - from).max(0.0);
    }
    c
}

/// The land read at its points, for one kind.
struct Land {
    name: String,
    /// Nodes across and down, nodes to a square's side, squares across.
    fw: usize,
    fh: usize,
    fine: usize,
    W: usize,
    /// Node: dry land (not sea, not a lake), and in the frontier's wild ring.
    dry: Vec<bool>,
    sea: Vec<bool>,
    wild: Vec<bool>,
    /// Node: its points' columns (`pts` to a node).
    pts: usize,
    cols: Vec<Col>,
    /// Node: workable within 300 m and within 1,200 m by the square's measure.
    workable: Vec<bool>,
    workable_far: Vec<bool>,
    /// Square: the game's coal or ore today, and with a reach of 1,200 m.
    today: Vec<f64>,
    today_far: Vec<f64>,
    /// A node's area, km².
    node_km2: f64,
    /// Node: the ground, m, for the pictures' shading.
    ground: Vec<f32>,
}

impl Land {
    fn square(&self, k: usize) -> usize {
        (k / self.fw / self.fine) * self.W + (k % self.fw) / self.fine
    }
    fn node_cols(&self, k: usize) -> &[Col] {
        &self.cols[k * self.pts..(k + 1) * self.pts]
    }
}

/// What a land's reading gives, for one kind.
#[derive(Default)]
struct Out {
    /// Today's amount in all, by band, and shown at each limit.
    total: f64,
    band: [f64; 3],
    shown: [f64; 3],
    /// Amount times metres within 300 m and at 300 to 1,200 m (outside the wild ring).
    thick_near: f64,
    thick_deep: f64,
    /// Ground holding the kind within 300 m, and only at 300 to 1,200 m, km².
    km2_near: f64,
    km2_deep_only: f64,
    /// Squares holding it, and their sum, today and with a reach of 1,200 m.
    squares: usize,
    sum: f64,
    squares_far: usize,
    sum_far: f64,
    /// Over today's squares: the share of dry nodes workable, and holding any (mean, median).
    cover_workable: (f64, f64),
    cover_any: (f64, f64),
    /// Bodies within 300 m: sizes in km², largest first; the share of the concealed amount in bodies with no show, at each limit.
    bodies: Vec<f64>,
    cut_off: [f64; 3],
    /// Within 1,200 m: concealed and unproved by body, and concealed by point, at each limit.
    far_bodies: usize,
    far_body: [f64; 3],
    far_point: [f64; 3],
}

fn band_of(top_m: f32) -> usize {
    BANDS.iter().position(|&b| top_m < b).unwrap_or(2)
}

/// Groups of the nodes `on` joined at sides or corners: each node's group, or `usize::MAX`.
fn groups(on: &[bool], fw: usize, fh: usize) -> (Vec<usize>, usize) {
    let mut id = vec![usize::MAX; on.len()];
    let mut n = 0;
    let mut stack = Vec::new();
    for s in 0..on.len() {
        if !on[s] || id[s] != usize::MAX {
            continue;
        }
        id[s] = n;
        stack.push(s);
        while let Some(k) = stack.pop() {
            let (x, y) = ((k % fw) as isize, (k / fw) as isize);
            for dy in -1..=1 {
                for dx in -1..=1 {
                    let (nx, ny) = (x + dx, y + dy);
                    if nx < 0 || ny < 0 || nx >= fw as isize || ny >= fh as isize {
                        continue;
                    }
                    let j = ny as usize * fw + nx as usize;
                    if on[j] && id[j] == usize::MAX {
                        id[j] = n;
                        stack.push(j);
                    }
                }
            }
        }
        n += 1;
    }
    (id, n)
}

fn mean_median(mut v: Vec<f64>) -> (f64, f64) {
    if v.is_empty() {
        return (f64::NAN, f64::NAN);
    }
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    (v.iter().sum::<f64>() / v.len() as f64, v[v.len() / 2])
}

fn read(l: &Land) -> Out {
    let mut o = Out::default();
    let n = l.fw * l.fh;
    let pk = l.node_km2 / l.pts as f64;
    // 1. today's: each point weighs its share of its square's amount
    let mut sq_sum = vec![0.0f64; l.today.len()];
    for k in 0..n {
        if l.dry[k] {
            sq_sum[l.square(k)] += l.node_cols(k).iter().map(|c| c.near as f64).sum::<f64>();
        }
    }
    for k in 0..n {
        let c0 = l.square(k);
        if !l.dry[k] || l.today[c0] <= 0.0 || sq_sum[c0] <= 0.0 {
            continue;
        }
        for c in l.node_cols(k) {
            if c.near == 0 {
                continue;
            }
            let w = l.today[c0] * c.near as f64 / sq_sum[c0];
            o.total += w;
            o.band[band_of(c.top_m)] += w;
            for (i, &lim) in LIMITS.iter().enumerate() {
                if c.shows(lim) {
                    o.shown[i] += w;
                }
            }
        }
    }
    // 2. at 300 to 1,200 m
    for k in 0..n {
        if !l.dry[k] || l.wild[k] {
            continue;
        }
        for c in l.node_cols(k) {
            o.thick_near += c.thick_near as f64;
            o.thick_deep += c.thick_deep as f64;
            if c.near > 0 {
                o.km2_near += pk;
            } else if c.deep > 0 {
                o.km2_deep_only += pk;
            }
        }
    }
    for (c, (&t, &f)) in l.today.iter().zip(&l.today_far).enumerate() {
        let _ = c;
        if t > 0.0 {
            o.squares += 1;
            o.sum += t;
        }
        if f > 0.0 {
            o.squares_far += 1;
            o.sum_far += f;
        }
    }
    // 3. how much of each square's nodes the deposits cover
    let (mut dry_n, mut work_n, mut any_n) = (vec![0usize; l.today.len()], vec![0usize; l.today.len()], vec![0usize; l.today.len()]);
    for k in 0..n {
        if l.dry[k] {
            let c = l.square(k);
            dry_n[c] += 1;
            work_n[c] += l.workable[k] as usize;
            any_n[c] += l.node_cols(k).iter().any(|p| p.near > 0) as usize;
        }
    }
    let on: Vec<usize> = (0..l.today.len()).filter(|&c| l.today[c] > 0.0 && dry_n[c] > 0).collect();
    o.cover_workable = mean_median(on.iter().map(|&c| work_n[c] as f64 / dry_n[c] as f64).collect());
    o.cover_any = mean_median(on.iter().map(|&c| any_n[c] as f64 / dry_n[c] as f64).collect());
    // 4. bodies within 300 m
    let (id, nb) = groups(&l.workable, l.fw, l.fh);
    let mut size = vec![0usize; nb];
    let mut shows = vec![[false; 3]; nb];
    let mut hidden = vec![[0.0f64; 3]; nb];
    for k in 0..n {
        if id[k] == usize::MAX {
            continue;
        }
        let b = id[k];
        size[b] += 1;
        for c in l.node_cols(k) {
            for (i, &lim) in LIMITS.iter().enumerate() {
                if c.shows(lim) {
                    shows[b][i] = true;
                } else {
                    hidden[b][i] += c.near as f64;
                }
            }
        }
    }
    o.bodies = size.iter().map(|&s| s as f64 * l.node_km2).collect();
    o.bodies.sort_by(|a, b| b.partial_cmp(a).unwrap());
    for i in 0..3 {
        let all: f64 = hidden.iter().map(|h| h[i]).sum();
        let cut: f64 = (0..nb).filter(|&b| !shows[b][i]).map(|b| hidden[b][i]).sum();
        o.cut_off[i] = if all > 0.0 { cut / all } else { f64::NAN };
    }
    // 5. within 1,200 m, against Britain in 1905
    let (id, nb) = groups(&l.workable_far, l.fw, l.fh);
    o.far_bodies = nb;
    let mut shows = vec![[false; 3]; nb];
    let mut thick = vec![0.0f64; nb];
    let (mut all_t, mut unshown_t) = (0.0f64, [0.0f64; 3]);
    for k in 0..n {
        if !l.dry[k] || l.wild[k] {
            continue;
        }
        for c in l.node_cols(k) {
            let t = (c.thick_near + c.thick_deep) as f64;
            all_t += t;
            for (i, &lim) in LIMITS.iter().enumerate() {
                if !c.shows(lim) {
                    unshown_t[i] += t;
                }
            }
            if id[k] != usize::MAX {
                thick[id[k]] += t;
                for (i, &lim) in LIMITS.iter().enumerate() {
                    if c.shows(lim) {
                        shows[id[k]][i] = true;
                    }
                }
            }
        }
    }
    let in_bodies: f64 = thick.iter().sum();
    for i in 0..3 {
        let cut: f64 = (0..nb).filter(|&b| !shows[b][i]).map(|b| thick[b]).sum();
        o.far_body[i] = if in_bodies > 0.0 { cut / in_bodies } else { f64::NAN };
        o.far_point[i] = if all_t > 0.0 { unshown_t[i] / all_t } else { f64::NAN };
    }
    o
}

/// A planet's area as the game makes it, its points' columns read for coal and iron.
fn planet(seed: u64, words: &str) -> (Land, Land) {
    let mut P = default_params();
    P.seed = seed;
    Island::parse(words).and_then(|i| i.set(&mut P)).unwrap();
    let g = P.land.globe.clone();
    let s = g.settings().unwrap();
    let t0 = std::time::Instant::now();
    let p = isostate_globe::make(seed, &s);
    let w: Worn = isostate_globe::wear(&p);
    let a = globeland::chosen(&p, &w, g.at()).expect("an area to play");
    let frame = Frame::CORE_GLOBE;
    let f = flat::hand_over(&p, &w, &a, &frame);
    let area = Area::from_flat(&p, &w, &f);
    let world = globeland::build(&area, seed, P.W, P.H, P.n_towns, &P.land);
    eprintln!("planet {seed}{}{words}: made, worn and laid flat in {:.0} s", if words.is_empty() { "" } else { ", " }, t0.elapsed().as_secs_f64());
    // each node's sixteen points and their cells, as the hand-over reads the riches
    const S: usize = 4;
    let (fw, fh) = (frame.nodes_w(), frame.nodes_h());
    let n = fw * fh;
    let dx_km = frame.dx_m() / 1000.0;
    let mut sub = vec![0u32; n * S * S];
    for k in 0..n {
        let (i, j) = ((k % fw) as f64, (k / fw) as f64);
        for s in 0..S * S {
            let (si, sj) = ((s % S) as f64, (s / S) as f64);
            sub[k * S * S + s] = w.grid.cell_of(f.point((i + (si + 0.5) / S as f64) * dx_km, (j + (sj + 0.5) / S as f64) * dx_km)) as u32;
        }
    }
    let mut cells = sub.clone();
    cells.sort_unstable();
    cells.dedup();
    // each cell's column, on all threads
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    let chunk = cells.len().div_ceil(threads);
    let read_cols: Vec<[Col; 2]> = std::thread::scope(|sc| {
        let hands: Vec<_> = cells
            .chunks(chunk)
            .map(|part| {
                let (p, w) = (&p, &w);
                sc.spawn(move || {
                    let strat = isostate_globe::wear::Strat::new(p);
                    part.iter()
                        .map(|&c| {
                            let c = c as usize;
                            if w.sea[c] {
                                return [Col::default(); 2];
                            }
                            let st = strat.stack(w.grid.centre(c));
                            let (d, laid) = (w.worn_m[c], w.laid_m[c].max(0.0));
                            [column(&st, d, laid, Rich::Coal), column(&st, d, laid, Rich::Iron)]
                        })
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        hands.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    let at = |c: u32| cells.binary_search(&c).unwrap();
    // the check: each node's riches within 300 m as the hand-over made them, to the bit
    let mut off = 0usize;
    for k in 0..n {
        for kind in 0..2 {
            let mut sum = 0f32;
            for s in 0..S * S {
                sum += read_cols[at(sub[k * S * S + s])][kind].near as f32;
            }
            if sum / (S * S) as f32 != f.riches[k][kind] {
                off += 1;
            }
        }
    }
    assert_eq!(off, 0, "planet {seed}: {off} nodes read otherwise than the hand-over read them");
    let wild_sq = |c: usize| c % P.W < WILD || c / P.W < WILD || c % P.W >= P.W - WILD || c / P.W >= P.H - WILD;
    let dry: Vec<bool> = (0..n).map(|k| !area.sea[k] && area.lake[k] == NONE).collect();
    let make = |kind: usize, today: &[f64], scale: f64, floor: f64, name: &str| {
        let mut cols = Vec::with_capacity(n * S * S);
        for k in 0..n {
            for s in 0..S * S {
                cols.push(read_cols[at(sub[k * S * S + s])][kind]);
            }
        }
        let mut l = Land {
            name: format!("planet {seed}{}{words}, {name}", if words.is_empty() { "" } else { ", " }),
            fw,
            fh,
            fine: frame.fine,
            W: P.W,
            dry: dry.clone(),
            sea: area.sea.clone(),
            wild: vec![false; n],
            pts: S * S,
            cols,
            workable: vec![false; n],
            workable_far: vec![false; n],
            today: today.to_vec(),
            today_far: vec![0.0; P.W * P.H],
            node_km2: dx_km * dx_km,
            ground: area.ground_m.clone(),
        };
        let mut far_sum = vec![(0.0f64, 0usize); P.W * P.H];
        for k in 0..n {
            let c = l.square(k);
            l.wild[k] = wild_sq(c);
            let pc = l.node_cols(k);
            let near = pc.iter().map(|p| p.near as f64).sum::<f64>() / pc.len() as f64;
            let far = pc.iter().map(|p| p.far as f64).sum::<f64>() / pc.len() as f64;
            let usable = dry[k] && !l.wild[k];
            l.workable[k] = usable && near / 255.0 * scale > floor;
            l.workable_far[k] = usable && far / 255.0 * scale > floor;
            if dry[k] {
                far_sum[c].0 += far;
                far_sum[c].1 += 1;
            }
        }
        for c in 0..P.W * P.H {
            let v = if world.land[c] && !wild_sq(c) && far_sum[c].1 > 0 { far_sum[c].0 / far_sum[c].1 as f64 / 255.0 * scale } else { 0.0 };
            l.today_far[c] = if v > floor { v.min(1.0) } else { 0.0 };
        }
        l
    };
    let rich = P.land.riches;
    let coal = make(0, &world.coal, COAL_SCALE * rich.coal, 0.18, "coal");
    let ore = make(1, &world.ore, IRON_SCALE * rich.ore, 0.15, "ore");
    (coal, ore)
}

/// The tests' frozen island's coal, read from its seam and the wear down to it.
fn island(seed: u64) -> Land {
    let mut P = test_island();
    P.seed = seed;
    let L = P.land.clone();
    let mut rng = isostate_core::rng::land_stream(seed);
    let d = isostate_core::landform::draw_design(&mut rng, P.W, P.H, &L);
    let relief = isostate_core::landform::build_relief(&d, &L);
    let wt = isostate_core::landwater::make_water(&d, &L, &relief, &mut rng);
    let world = isostate_core::landcells::make_world(&d, &L, &relief, &wt, &mut rng, P.n_towns);
    let (fw, fh, k) = (wt.w, wt.h, wt.k);
    let n = fw * fh;
    let mut dry = vec![false; n];
    for &c in &wt.rt.order {
        let c = c as usize;
        dry[c] = wt.lake_id[c] == 0;
    }
    let mut cols = vec![Col::default(); n];
    let mut workable = vec![false; n];
    for c in 0..n {
        if !dry[c] {
            continue;
        }
        let cw = relief.coal[c] as f64;
        if cw > 0.18 {
            // as `make_world_in` lays it: the seam's depth, the gap left above it, and what is won
            let seam = 30.0 + 110.0 * ((cw - 0.18) / 0.6).min(1.0);
            let gap = seam - relief.worn[c];
            let near = smooth(-70.0, -40.0, gap) * (1.0 - smooth(25.0, 45.0, gap));
            let amount = cw * (0.35 + 0.65 * near);
            let laid = relief.sed[c].max(0.0) as f32;
            let top = gap.max(0.0) as f32;
            let a = (amount * 255.0).round().clamp(1.0, 255.0) as u8;
            cols[c] = Col { near: a, top_m: laid + top, surface: gap <= 0.0, laid, deep: 0, far: a, thick_near: a as f32, thick_deep: 0.0 };
            workable[c] = 2.8 * amount * L.riches.coal > 0.18;
        }
    }
    let dxm = 2000.0 / k as f64;
    Land {
        name: format!("test island {seed}, coal"),
        fw,
        fh,
        fine: k,
        W: P.W,
        dry,
        sea: wt.sea.clone(),
        wild: vec![false; n],
        pts: 1,
        cols,
        workable_far: workable.clone(),
        workable,
        today: world.coal.clone(),
        today_far: world.coal.clone(),
        node_km2: dxm * dxm / 1e6,
        ground: wt.z.iter().map(|&z| z as f32).collect(),
    }
}

fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn pc(v: f64) -> String {
    if v.is_nan() { "-".to_string() } else { format!("{:.0}", (100.0 * v).abs()) }
}

/// The table's line for a land and kind, in the design page's columns.
fn row(l: &Land, o: &Out) -> String {
    let t = o.total.max(1e-12);
    let conc = |i: usize| 1.0 - o.shown[i] / t;
    let b0 = o.band[0] / t;
    let bodies = &o.bodies;
    let median = if bodies.is_empty() { 0.0 } else { bodies[bodies.len() / 2] };
    let all_km2: f64 = bodies.iter().sum();
    format!(
        "| {} | {} | {} / {} / {} | {} / {} / {} | {} | {} ({:.1}) | {} -> {} | {:.0} / {:.0} | {} / {} | {} | {} / {:.0} / {:.1} / {} | {} / {} / {} | {} | {} / {} |",
        l.name,
        o.squares,
        pc(conc(0)),
        pc(conc(1)),
        pc(conc(2)),
        pc(b0),
        pc(o.band[1] / t),
        pc(o.band[2] / t),
        pc(o.thick_deep / (o.thick_near + o.thick_deep).max(1e-12)),
        pc(o.km2_deep_only / (o.km2_near + o.km2_deep_only).max(1e-12)),
        o.km2_deep_only,
        o.squares,
        o.squares_far,
        o.sum,
        o.sum_far,
        pc(o.cover_workable.0),
        pc(o.cover_workable.1),
        pc(o.cover_any.0),
        bodies.len(),
        bodies.first().copied().unwrap_or(0.0),
        median,
        pc(bodies.first().copied().unwrap_or(0.0) / all_km2.max(1e-12)),
        pc(o.cut_off[0]),
        pc(o.cut_off[1]),
        pc(o.cut_off[2]),
        o.far_bodies,
        pc(o.far_body[MAIN]),
        pc(o.far_point[MAIN]),
    )
}

const HEAD: &str = "| land, kind | squares | concealed at 2 / 5 / 10 m cover, % | top at 0-50 / 50-150 / 150-300 m, % | amount x m at 300-1,200 m, % | ground only at 300-1,200 m, % (km²) | squares at 300 m -> 1,200 m | sum at 300 m / 1,200 m | square's nodes workable, mean / median % | nodes holding any, mean % | bodies: count / largest km² / median km² / largest's share % | concealed in bodies with no show, 2 / 5 / 10 m, % | bodies within 1,200 m | within 1,200 m unproved by body / by point, % |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|---|";

/// A map of a land's kind: what shows, what is concealed by depth to its top,
/// and what lies only at 300 to 1,200 m; today's squares in full colour, the
/// rest faint. A node shows if any of its points shows at the main limit.
fn picture(l: &Land, scale: usize) -> Image {
    const SEA: [u8; 3] = [168, 196, 216];
    const LAKE: [u8; 3] = [196, 219, 232];
    const PAPER: [u8; 3] = [242, 237, 224];
    const WILDC: [u8; 3] = [222, 218, 205];
    const SHOWN: [u8; 3] = [20, 20, 20];
    const B: [[u8; 3]; 3] = [[150, 60, 20], [222, 130, 50], [240, 200, 120]];
    const DEEPC: [u8; 3] = [170, 150, 210];
    let mix = |a: [u8; 3], b: [u8; 3], t: f64| [0, 1, 2].map(|i| (a[i] as f64 * (1.0 - t) + b[i] as f64 * t).round() as u8);
    let mut img = Image::new(l.fw * scale, l.fh * scale, PAPER);
    let (zmin, zmax) = l.ground.iter().zip(&l.dry).filter(|(_, d)| **d).fold((f32::MAX, f32::MIN), |(a, b), (&z, _)| (a.min(z), b.max(z)));
    for k in 0..l.fw * l.fh {
        let c0 = l.square(k);
        let col = if l.sea[k] {
            SEA
        } else if !l.dry[k] {
            LAKE
        } else {
            let pcs = l.node_cols(k);
            let base = if l.wild[k] { WILDC } else { PAPER };
            // the land shaded faintly by its height
            let t = ((l.ground[k] - zmin) / (zmax - zmin).max(1.0)) as f64;
            let base = mix(base, [190, 180, 160], 0.35 * t);
            let class = if pcs.iter().any(|p| p.shows(LIMITS[MAIN])) {
                Some(SHOWN)
            } else if pcs.iter().any(|p| p.near > 0) {
                let top = pcs.iter().filter(|p| p.near > 0).map(|p| p.top_m).fold(f32::MAX, f32::min);
                Some(B[band_of(top)])
            } else if pcs.iter().any(|p| p.deep > 0) {
                Some(DEEPC)
            } else {
                None
            };
            match class {
                Some(c) if l.today[c0] > 0.0 || c == DEEPC => c,
                Some(c) => mix(c, base, 0.6),
                None => base,
            }
        };
        let (x, y) = (k % l.fw, k / l.fw);
        img.rect((x * scale) as isize, (y * scale) as isize, scale, scale, col);
    }
    img
}

fn sheet(lands: &[(&Land, &Out)], path: &std::path::Path) {
    let scale = if lands[0].0.fw > 400 { 1 } else { 2 };
    let pics: Vec<Image> = lands.iter().map(|(l, _)| picture(l, scale)).collect();
    let pad = 12;
    let head = 40;
    let foot = 150;
    let w: usize = pics.iter().map(|p| p.w + pad).sum::<usize>() + pad;
    let h = pics.iter().map(|p| p.h).max().unwrap() + head + foot;
    let mut img = Image::new(w, h, [250, 248, 240]);
    let mut x = pad;
    for ((l, o), p) in lands.iter().zip(&pics) {
        img.blit(p, x, head);
        img.text(x, 8, &l.name, 2, [30, 30, 30]);
        let t = o.total.max(1e-12);
        img.text(x, 24, &format!("concealed {}% at 5 m cover; {} bodies", pc(1.0 - o.shown[MAIN] / t), o.bodies.len()), 2, [60, 60, 60]);
        x += p.w + pad;
    }
    let ly = head + pics.iter().map(|p| p.h).max().unwrap() + 10;
    let keys: [([u8; 3], &str); 5] = [
        ([20, 20, 20], "shows: first layer at the rock surface, cover 5 m or less"),
        ([150, 60, 20], "concealed, its top 0-50 m down"),
        ([222, 130, 50], "concealed, its top 50-150 m down"),
        ([240, 200, 120], "concealed, its top 150-300 m down"),
        ([170, 150, 210], "only at 300-1,200 m (beyond today's reach)"),
    ];
    for (i, (c, s)) in keys.iter().enumerate() {
        let y = ly + i * 20;
        img.rect(pad as isize, y as isize, 14, 14, *c);
        img.text(pad + 22, y + 1, s, 2, [30, 30, 30]);
    }
    img.text(pad, ly + 104, "full colour: squares with coal or ore today", 2, [30, 30, 30]);
    img.text(pad, ly + 122, "faint: in squares with none today", 2, [30, 30, 30]);
    img.save(path).unwrap();
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let mut planets = "1-8".to_string();
    let mut islands = "1-8".to_string();
    let mut pictures: Option<std::path::PathBuf> = None;
    let mut skip: Vec<u64> = Vec::new();
    let mut i = 0;
    while i < a.len() {
        match a[i].as_str() {
            "--island" => {
                islands = a[i + 1].clone();
                i += 1;
            }
            "--pictures" => {
                pictures = Some(a[i + 1].clone().into());
                i += 1;
            }
            "--skip" => {
                skip = isostate_core::sweep::parse_seeds(&a[i + 1]).unwrap();
                i += 1;
            }
            s => planets = s.to_string(),
        }
        i += 1;
    }
    if let Some(d) = &pictures {
        std::fs::create_dir_all(d).unwrap();
    }
    let (seeds, own) = if planets == "none" { (Vec::new(), Vec::new()) } else { isostate_core::sweep::parse_areas(&planets).unwrap() };
    let mut lines = Vec::new();
    if islands != "none" {
        for seed in isostate_core::sweep::parse_seeds(&islands).unwrap() {
            let l = island(seed);
            let o = read(&l);
            lines.push(row(&l, &o));
            println!("{}", lines.last().unwrap());
            if let Some(d) = &pictures {
                sheet(&[(&l, &o)], &d.join(format!("island-{seed}.png")));
            }
        }
    }
    for seed in seeds {
        let words = own.iter().find(|(s, _)| *s == seed).map(|(_, i)| i.words()).unwrap_or_default();
        if words.is_empty() && skip.contains(&seed) {
            continue;
        }
        let (coal, ore) = planet(seed, &words);
        let (oc, oo) = (read(&coal), read(&ore));
        for (l, o) in [(&coal, &oc), (&ore, &oo)] {
            lines.push(row(l, o));
            println!("{}", lines.last().unwrap());
        }
        if let Some(d) = &pictures {
            sheet(&[(&coal, &oc), (&ore, &oo)], &d.join(format!("planet-{seed}.png")));
        }
    }
    println!("\n{HEAD}");
    for l in &lines {
        println!("{l}");
    }
}
