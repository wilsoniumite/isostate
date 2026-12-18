//! Prospecting and charting (docs/designs/prospecting.md): how the island
//! comes to know its ground.
//!
//! Stage 1 only, so far: what the world holds of each ground the game digs
//! (goods.md, piece 4: coal, iron, copper, the salts and the rest that matter's
//! crust lays from the planet), node by node, beside the fields of each 2 km
//! square that the game reads (`World::ore_field`). It is made once with the
//! land and kept in its `Landform` (`Landform::deposits`). Each square's
//! sixteen 500 m nodes (`Landform::fine` to a side) keep, for each ground:
//!
//! - **the grade**, the node's own field on the square's scale: what the
//!   square's would be if the whole square were like this node. The square's
//!   field is the mean of its dry nodes' grades, kept above a floor (0.18 for
//!   coal, 0.15 for every ore). A node whose grade passes the floor **holds**
//!   workable deposit, by the same measure the square uses;
//! - **the depth to its top**, m below the ground: the loose cover and the
//!   rock above the first body of the ground within a working's reach (300 m,
//!   a well's 2,000 m), the least over the places in the node that hold any;
//! - **what shows**: the share of the node's grade lying where its body is the
//!   one at the worn rock surface under a few metres of loose cover at most
//!   (`isostate_globe::flat::SHOW_M`, 5 m), or in the cover itself (a placer,
//!   a laterite). A node with any **shows** the ground at its surface.
//!
//! They come from the planet's columns, laid by matter's crust when the
//! region is handed over (`isostate_matter::crust::region`,
//! `globeland::build`). The frontier's wild ring, the sea and the lakes hold
//! none. A ground's nodes are kept sparse: most grounds lie under few of them.

/// One ground's deposit, node by node over the land's fine grid (row-major,
/// `Landform::fw` across), kept only at the nodes that hold any: the truth,
/// never what the island knows of it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Deposit {
    /// The ground (`isostate_matter::crust::grounds`): "coal", "iron", "copper", ...
    pub ground: String,
    /// The floor a square's field must pass, and a node's grade to hold workable deposit.
    pub floor: f64,
    /// The nodes holding any, in order.
    pub nodes: Vec<u32>,
    /// For each of `nodes`: the grade (not floored, not capped at 1), the depth
    /// below the ground to the deposit's top, m, and the share of its grade
    /// that shows at the surface, 0 to 1.
    pub grade: Vec<f32>,
    pub top_m: Vec<f32>,
    pub shown: Vec<f32>,
}

/// Every ground the world holds, node by node (`Deposit`), one to a ground.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Deposits {
    /// Nodes to a square's side, and nodes across and down.
    pub fine: usize,
    pub fw: usize,
    pub fh: usize,
    pub kinds: Vec<Deposit>,
}

impl Deposit {
    /// None held anywhere.
    pub fn none(ground: &str, floor: f64) -> Deposit {
        Deposit { ground: ground.to_string(), floor, ..Default::default() }
    }

    fn at(&self, k: usize) -> Option<usize> {
        self.nodes.binary_search(&(k as u32)).ok()
    }

    /// Node k's grade, 0 where it holds none.
    pub fn grade(&self, k: usize) -> f32 {
        self.at(k).map_or(0.0, |j| self.grade[j])
    }

    /// Node k's depth to the top, m; infinite where it holds none.
    pub fn top_m(&self, k: usize) -> f32 {
        self.at(k).map_or(f32::INFINITY, |j| self.top_m[j])
    }

    /// The share of node k's grade that shows, 0 to 1.
    pub fn shown(&self, k: usize) -> f32 {
        self.at(k).map_or(0.0, |j| self.shown[j])
    }

    /// Lay node k's grade, depth and show, in place of what it held.
    pub fn set(&mut self, k: usize, grade: f32, top_m: f32, shown: f32) {
        match self.nodes.binary_search(&(k as u32)) {
            Ok(j) => {
                (self.grade[j], self.top_m[j], self.shown[j]) = (grade, top_m, shown);
            }
            Err(j) => {
                self.nodes.insert(j, k as u32);
                self.grade.insert(j, grade);
                self.top_m.insert(j, top_m);
                self.shown.insert(j, shown);
            }
        }
    }

    /// Whether node `k` holds workable deposit: its grade passes the floor.
    pub fn holds(&self, k: usize) -> bool {
        self.grade(k) as f64 > self.floor
    }

    /// Whether node `k` shows any of the ground at its surface.
    pub fn shows(&self, k: usize) -> bool {
        self.shown(k) > 0.0
    }
}

impl Deposits {
    /// None of any ground, over the fine grid `fw` by `fh` with `fine` nodes to a square's side.
    pub fn none(fine: usize, fw: usize, fh: usize) -> Deposits {
        Deposits { fine, fw, fh, kinds: Vec::new() }
    }

    /// The ground's deposit, if the world holds any of it.
    pub fn kind(&self, ground: &str) -> Option<&Deposit> {
        self.kinds.iter().find(|d| d.ground == ground)
    }

    /// The ground's deposit, made empty with its floor if the world held none.
    pub fn kind_mut(&mut self, ground: &str) -> &mut Deposit {
        match self.kinds.iter().position(|d| d.ground == ground) {
            Some(i) => &mut self.kinds[i],
            None => {
                self.kinds.push(Deposit::none(ground, floor_of(ground)));
                self.kinds.last_mut().unwrap()
            }
        }
    }

    /// The nodes of square `c` (of a map `W` squares across), in order: row by row, west to east.
    pub fn nodes(&self, c: usize, W: usize) -> impl Iterator<Item = usize> + '_ {
        let (x, y) = (c % W * self.fine, c / W * self.fine);
        (0..self.fine * self.fine).map(move |s| (y + s / self.fine) * self.fw + x + s % self.fine)
    }

    /// A mask of square `c`'s nodes for which `on` holds: bit `s` for the
    /// node `s` in `nodes`' order (16 nodes to a square fit a u16; a square
    /// of more than 4 by 4 nodes is not masked so).
    pub fn mask(&self, c: usize, W: usize, on: impl Fn(usize) -> bool) -> u32 {
        self.nodes(c, W).enumerate().fold(0u32, |m, (s, k)| if on(k) { m | 1 << s } else { m })
    }

    /// The nodes of square `c` holding workable deposit of `ground`, as a mask.
    pub fn held(&self, ground: &str, c: usize, W: usize) -> u32 {
        self.kind(ground).map_or(0, |d| self.mask(c, W, |k| d.holds(k)))
    }

    /// The nodes of square `c` where `ground` shows, as a mask.
    pub fn showing(&self, ground: &str, c: usize, W: usize) -> u32 {
        self.kind(ground).map_or(0, |d| self.mask(c, W, |k| d.shows(k)))
    }
}

/// The floors of a square's coal and ore (`globeland::build`).
pub const COAL_FLOOR: f64 = 0.18;
pub const ORE_FLOOR: f64 = 0.15;

/// A ground's floor: coal's, or every other ground's (an ore's, the only one
/// the game had measured; a number picked by hand, docs/RULES.md).
pub fn floor_of(ground: &str) -> f64 {
    if ground == "coal" { COAL_FLOOR } else { ORE_FLOOR }
}

/// How a ground's field (`World::ore_field`) lies against its deposit, read
/// from the deposit alone, for the measures of docs/designs/prospecting.md.
/// Each node weighs its share of its square's field, by its grade against
/// the square's other nodes, so the shares are of the game's own field and
/// add to 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Shares {
    /// The field summed over the squares holding any.
    pub total: f64,
    /// The share that shows, and the share concealed (`1 - shown`).
    pub shown: f64,
    pub hidden: f64,
    /// The share by the depth to its node's top: 0-50, 50-150 and 150-300 m.
    pub by_top: [f64; 3],
}

/// The depth bands of `Shares::by_top`, m below the ground.
pub const BANDS_M: [f32; 3] = [50.0, 150.0, 300.0];

/// The shares of `field` (a square's ground, W squares across) that show
/// and lie concealed, by `d` and the fine grid of `ds`.
pub fn shares(field: &[f64], W: usize, ds: &Deposits, d: &Deposit) -> Shares {
    let mut s = Shares::default();
    let (mut shown, mut by_top) = (0.0f64, [0.0f64; 3]);
    for (c, &f) in field.iter().enumerate() {
        if f <= 0.0 {
            continue;
        }
        let sum: f64 = ds.nodes(c, W).map(|k| d.grade(k) as f64).sum();
        if sum <= 0.0 {
            continue;
        }
        s.total += f;
        for k in ds.nodes(c, W) {
            let g = d.grade(k) as f64;
            if g <= 0.0 {
                continue;
            }
            let w = f * g / sum;
            shown += w * d.shown(k) as f64;
            by_top[BANDS_M.iter().position(|&b| d.top_m(k) < b).unwrap_or(2)] += w;
        }
    }
    if s.total > 0.0 {
        s.shown = shown / s.total;
        s.hidden = 1.0 - s.shown;
        s.by_top = by_top.map(|v| v / s.total);
    }
    s
}
