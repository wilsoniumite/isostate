//! How one figure is written: as a whole number of one, two or four bytes. 0 always means
//! that nothing is known.
//!
//! What is kept by ratio is cut out of the figure's own bits: where its point stands and
//! the first nine places behind it. That is right to a thousandth part, small whole numbers
//! come out exactly, and no logarithm is needed that two machines could round differently.

use crate::Grain;

/// Bits of a figure that are dropped, and the smallest one that is kept: two to the power
/// of minus 26. The largest is two to the power of 38, some two hundred and seventy
/// thousand million.
const DROPPED: u32 = 14;
const SMALLEST: u32 = (127 - 26) << 9;
/// How many figures there are on either side of nought.
const EACH_SIDE: u32 = 32_767;

/// Bytes for one figure.
pub(crate) fn wide(grain: Grain) -> usize {
    match grain {
        Grain::Fine => 4,
        Grain::Ratio | Grain::Whole => 2,
        Grain::Steps(_) => 1,
    }
}

pub(crate) fn write(grain: Grain, v: f32) -> u32 {
    if !v.is_finite() { return 0; }
    match grain {
        // Nought has no bits set, so everything is moved on by one. Minus nought is nought.
        Grain::Fine => (v + 0.0).to_bits().wrapping_add(1),
        Grain::Ratio => {
            if v == 0.0 { return 1; }
            let bits = (v.abs().to_bits() + (1 << (DROPPED - 1))) >> DROPPED;
            let n = bits.saturating_sub(SMALLEST).min(EACH_SIDE - 1);
            if v > 0.0 { 2 + n } else { 2 + EACH_SIDE + n }
        }
        Grain::Steps(step) => 1 + ((v / step + 0.5).max(0.0) as u32).min(254),
        Grain::Whole => 1 + (v.max(0.0) as u32).min(65_534),
    }
}

/// Not a number where nothing is known.
pub(crate) fn read(grain: Grain, code: u32) -> f32 {
    if code == 0 { return f32::NAN; }
    match grain {
        Grain::Fine => f32::from_bits(code.wrapping_sub(1)),
        Grain::Ratio => match code {
            1 => 0.0,
            n if n < 2 + EACH_SIDE => f32::from_bits((n - 2 + SMALLEST) << DROPPED),
            n => -f32::from_bits((n - 2 - EACH_SIDE + SMALLEST) << DROPPED),
        },
        Grain::Steps(step) => (code - 1) as f32 * step,
        Grain::Whole => (code - 1) as f32,
    }
}

/// What has to be added to one number to come to another, small whenever the two are near
/// each other on either side.
pub(crate) fn apart(code: u32, from: u32, wide: usize) -> u32 {
    match wide {
        1 => {
            let d = (code as u8).wrapping_sub(from as u8) as i8;
            ((d << 1) ^ (d >> 7)) as u8 as u32
        }
        2 => {
            let d = (code as u16).wrapping_sub(from as u16) as i16;
            ((d << 1) ^ (d >> 15)) as u16 as u32
        }
        _ => code ^ from,
    }
}

pub(crate) fn together(apart: u32, from: u32, wide: usize) -> u32 {
    match wide {
        1 => {
            let z = apart as u8;
            (from as u8).wrapping_add((z >> 1) ^ (z & 1).wrapping_neg()) as u32
        }
        2 => {
            let z = apart as u16;
            (from as u16).wrapping_add((z >> 1) ^ (z & 1).wrapping_neg()) as u32
        }
        _ => apart ^ from,
    }
}
