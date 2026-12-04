//! Canals, for the gauge's test: read as text, never compiled.

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct CanalParams {
    /// Promoters may dig canals.
    pub enabled: bool, // a switch
    /// Cost of carrying a ton a cell by canal.
    pub cost: f64, // a number in settings
    #[serde(skip)]
    pub cache: f64, // not read or written: left out
}

impl Default for CanalParams {
    fn default() -> CanalParams {
        CanalParams { enabled: false, cost: COST, cache: 0.0 }
    }
}

const COST: f64 = 0.3; // the default of a setting

/// How far apart branches are, in cells.
pub const BRANCH_GAP: f64 = 3.0; // one
pub const SHARES: [f64; GROUPS] = [0.1, 0.2, 0.7]; // three
pub const PENSION: (f64, f64) = (70.0, 0.2); // two
pub const TABLE: [(&str, f64); 2] = [("a", 0.5), ("b", 1.5)]; // two: the words are not numbers
pub const RATIO: f64 = 0.015 / 4.49; // one, written as a ratio
pub static mut RUNS: i64 = 4; // one: a static is named too
pub const LANE: u8 = 0; // a code
pub const GROUPS: usize = 3; // a size
pub const NOT: i32 = i32::MAX; // a sentinel
pub const TWICE: f64 = BRANCH_GAP * 2.0; // computed from another
pub const EPS: f64 = 1e-9; // a tolerance
pub const CELL_M: f64 = 2000.0; // a unit
pub const MASK: u32 = 0xff; // a pattern of bits
pub const NAMES: [&str; 2] = ["a", "b"]; // not a number
pub const MARKS: [i64; 2] = [1900, 2000]; // a reading's: used only where a finished run is read
const TEXT: &str = "const FAKE: f64 = 9.0;"; // words, and no constant inside them
// const COMMENTED: f64 = 4.0;
/* const BLOCK: f64 = 5.0; /* nested */ const STILL: f64 = 6.0; */

pub fn facts(r: &RunResult) -> Vec<f64> {
    MARKS.iter().map(|&y| y as f64 * 0.25).collect()
}

pub fn step(x: f64) -> f64 {
    let c = 'x';
    let r = r#"raw "0.9" string"#;
    x * 0.37 + BRANCH_GAP + TWICE + SHARES[0] + 1.0
}

#[cfg(test)]
mod tests {
    const HIDDEN: f64 = 7.0;
    fn f() -> f64 {
        0.123
    }
}
