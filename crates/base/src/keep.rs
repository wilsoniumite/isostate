//! Keeping and fetching. What a part has to remember, it says once, by deriving
//! serde's `Serialize` and `Deserialize` on its own state. Nothing else knows.

use serde::{Serialize, de::DeserializeOwned};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unreadable(pub String);

impl std::fmt::Display for Unreadable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "this cannot be read: {}", self.0)
    }
}
impl std::error::Error for Unreadable {}

pub fn to_bytes<T: Serialize>(thing: &T) -> Vec<u8> {
    postcard::to_stdvec(thing).expect("everything kept can be written")
}

pub fn from_bytes<T: DeserializeOwned>(bytes: &[u8]) -> Result<T, Unreadable> {
    postcard::from_bytes(bytes).map_err(|e| Unreadable(e.to_string()))
}

/// One number for a whole state. Two runs that agree on it every month are the same
/// history; the first month in which they do not is where to look.
pub fn fingerprint(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0x9e37_79b9_7f4a_7c15 ^ bytes.len() as u64;
    let mut chunks = bytes.chunks_exact(8);
    for c in &mut chunks {
        let v = u64::from_le_bytes(c.try_into().unwrap());
        h = (h ^ v).wrapping_mul(0xff51_afd7_ed55_8ccd).rotate_left(31);
    }
    for b in chunks.remainder() {
        h = (h ^ *b as u64).wrapping_mul(0x0000_0100_0000_01b3);
    }
    h ^ (h >> 29)
}
