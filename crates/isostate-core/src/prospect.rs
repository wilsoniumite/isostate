//! Prospecting and charting (docs/designs/prospecting.md): how the island
//! comes to know its ground.
//!
//! Stage 1 only, so far: what the world holds of its coal and ore, node by
//! node, beside the fields of each 2 km square that the game reads
//! (`World::coal`, `World::ore`). It is made once with the land and kept in
//! its `Landform` (`Landform::deposits`), and no rule reads it yet. Each
//! square's sixteen 500 m nodes (`Landform::fine` to a side) keep:
//!
//! - **the grade**, the node's own field on the square's scale: what the
//!   square's would be if the whole square were like this node. The square's
//!   field is the mean of its dry nodes' grades, kept above a floor (0.18 for
//!   coal, 0.15 for ore). A node whose grade passes the floor **holds**
//!   workable deposit, by the same measure the square uses;
//! - **the depth to its top**, m below the ground: the loose cover and the
//!   rock above the first layer holding the kind within the mines' reach
//!   (300 m), the least over the places in the node that hold any;
//! - **what shows**: the share of the node's grade lying where its first
//!   layer is the one at the worn rock surface under a few metres of loose
//!   cover at most (`isostate_globe::flat::SHOW_M`, 5 m). A node with any
//!   **shows** the kind at its surface.
//!
//! On a piece of a globe these come from the planet's columns
//! (`isostate_globe::flat::hand_over`, `globeland::build`); on the tests'
//! frozen island from its seam and the wear down to it
//! (`landcells::make_world_in`). The frontier's wild ring, the sea and the
//! lakes hold none.

/// One kind's deposit, node by node over the land's fine grid (row-major,
/// `Landform::fw` across): the truth, never what the island knows of it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Deposit {
    /// The floor a square's field must pass, and a node's grade to hold workable deposit.
    pub floor: f64,
    /// Node: the grade, 0 where it holds none (not floored, not capped at 1).
    pub grade: Vec<f32>,
    /// Node: the depth below the ground to the deposit's top, m; infinite where it holds none.
    pub top_m: Vec<f32>,
    /// Node: the share of its grade that shows at the surface, 0 to 1.
    pub shown: Vec<f32>,
}

/// The coal and the ore the world holds, node by node (`Deposit`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Deposits {
    /// Nodes to a square's side, and nodes across and down.
    pub fine: usize,
    pub fw: usize,
    pub fh: usize,
    pub coal: Deposit,
    pub ore: Deposit,
}

impl Deposit {
    /// None held anywhere, over `n` nodes.
    pub fn none(n: usize, floor: f64) -> Deposit {
        Deposit { floor, grade: vec![0.0; n], top_m: vec![f32::INFINITY; n], shown: vec![0.0; n] }
    }

    /// Whether node `k` holds workable deposit: its grade passes the floor.
    pub fn holds(&self, k: usize) -> bool {
        self.grade[k] as f64 > self.floor
    }

    /// Whether node `k` shows any of the kind at its surface.
    pub fn shows(&self, k: usize) -> bool {
        self.shown[k] > 0.0
    }
}

impl Deposits {
    /// None of either kind, over the fine grid `fw` by `fh` with `fine` nodes to a square's side.
    pub fn none(fine: usize, fw: usize, fh: usize) -> Deposits {
        let n = fw * fh;
        Deposits { fine, fw, fh, coal: Deposit::none(n, COAL_FLOOR), ore: Deposit::none(n, ORE_FLOOR) }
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

    /// The nodes of square `c` holding workable coal (`Deposit::holds`), as a mask.
    pub fn coal_held(&self, c: usize, W: usize) -> u32 {
        self.mask(c, W, |k| self.coal.holds(k))
    }

    /// The nodes of square `c` where coal shows, as a mask.
    pub fn coal_shows(&self, c: usize, W: usize) -> u32 {
        self.mask(c, W, |k| self.coal.shows(k))
    }

    /// The nodes of square `c` holding workable ore, as a mask.
    pub fn ore_held(&self, c: usize, W: usize) -> u32 {
        self.mask(c, W, |k| self.ore.holds(k))
    }

    /// The nodes of square `c` where ore shows, as a mask.
    pub fn ore_shows(&self, c: usize, W: usize) -> u32 {
        self.mask(c, W, |k| self.ore.shows(k))
    }
}

/// The floors of a square's coal and ore (`globeland::build`, `landcells::make_world_in`).
pub const COAL_FLOOR: f64 = 0.18;
pub const ORE_FLOOR: f64 = 0.15;

/// How a kind's field (`World::coal` or `World::ore`) lies against its
/// deposit, read from the deposit alone, for the measures of
/// docs/designs/prospecting.md. Each node weighs its share of its square's
/// field, by its grade against the square's other nodes, so the shares are of
/// the game's own coal or ore and add to 1.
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

/// The shares of `field` (a square's coal or ore, W squares across) that
/// show and lie concealed, by `d` and the fine grid of `ds`.
pub fn shares(field: &[f64], W: usize, ds: &Deposits, d: &Deposit) -> Shares {
    let mut s = Shares::default();
    let (mut shown, mut by_top) = (0.0f64, [0.0f64; 3]);
    for (c, &f) in field.iter().enumerate() {
        if f <= 0.0 {
            continue;
        }
        let sum: f64 = ds.nodes(c, W).map(|k| d.grade[k] as f64).sum();
        if sum <= 0.0 {
            continue;
        }
        s.total += f;
        for k in ds.nodes(c, W) {
            let g = d.grade[k] as f64;
            if g <= 0.0 {
                continue;
            }
            let w = f * g / sum;
            shown += w * d.shown[k] as f64;
            by_top[BANDS_M.iter().position(|&b| d.top_m[k] < b).unwrap_or(2)] += w;
        }
    }
    if s.total > 0.0 {
        s.shown = shown / s.total;
        s.hidden = 1.0 - s.shown;
        s.by_top = by_top.map(|v| v / s.total);
    }
    s
}
