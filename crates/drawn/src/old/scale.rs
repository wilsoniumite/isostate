//! The one set of sizes everything answers to: the houses are the reference.

/// The height of one storey, of every building: floor to floor, and from the
/// ground to the eaves of a building of one storey.
/// A hall (a forge, an engine house, a barn, a nave: one tall space) is as
/// high as it needs to be, and its openings are still sized by this.
pub const STOREY: f32 = 0.0205;

/// The module openings repeat at along a wall: the width of one bay. A
/// cottage is two or three bays wide, a mill as many as its length holds.
/// Bays run from one module to one and a half.
pub const BAY: f32 = 0.014;
