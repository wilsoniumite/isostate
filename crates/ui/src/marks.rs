//! How a thing on the screen is known again in the next picture: by where it stands in its
//! page, and by its own name where it has one.

/// One scramble out of two numbers.
pub(crate) const fn mix(a: u64, b: u64) -> u64 {
    let mut x = a ^ b.wrapping_mul(0x9e37_79b9_7f4a_7c15).rotate_left(23);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

/// A scramble of a text, eight letters at a time.
pub(crate) fn mark(seed: u64, text: &str) -> u64 {
    let mut h = mix(seed, text.len() as u64);
    let mut eights = text.as_bytes().chunks_exact(8);
    for e in &mut eights {
        h = mix(h, u64::from_le_bytes([e[0], e[1], e[2], e[3], e[4], e[5], e[6], e[7]]));
    }
    let mut last = [0u8; 8];
    let rest = eights.remainder();
    last[..rest.len()].copy_from_slice(rest);
    mix(h, u64::from_le_bytes(last))
}

/// A scramble of the letters alone. "Melness 10%" and "Melness 12%" are the same link, and
/// a click on the one is not lost because the number has moved meanwhile; "Hawwick 10%"
/// in the same place is another.
pub(crate) fn gist(seed: u64, text: &str) -> u64 {
    text.chars().filter(|c| c.is_alphabetic()).fold(mix(seed, 0x6715), |h, c| mix(h, c as u64))
}
