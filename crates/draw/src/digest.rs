//! A short number that stands for a long list, to tell whether anything has changed.
//! Whatever looks the same as last time need not be sent to the card, or drawn, again.

#[derive(Clone, Copy, Debug)]
pub(crate) struct Digest(u64);

impl Digest {
    pub fn new() -> Digest { Digest(0x9E37_79B9_7F4A_7C15) }
    pub fn add(&mut self, n: u64) {
        self.0 = (self.0 ^ n).wrapping_mul(0xFF51_AFD7_ED55_8CCD);
        self.0 ^= self.0 >> 32;
    }
    pub fn number(&mut self, n: f32) { self.add(n.to_bits() as u64) }
    pub fn long(&mut self, n: f64) { self.add(n.to_bits()) }
    pub fn numbers(&mut self, list: &[f32]) {
        self.add(list.len() as u64);
        let mut pairs = list.chunks_exact(2);
        for p in &mut pairs { self.add((p[0].to_bits() as u64) << 32 | p[1].to_bits() as u64); }
        if let [last] = pairs.remainder() { self.number(*last); }
    }
    pub fn text(&mut self, text: &str) {
        self.add(text.len() as u64);
        for b in text.as_bytes().chunks(8) {
            let mut eight = [0u8; 8];
            eight[..b.len()].copy_from_slice(b);
            self.add(u64::from_le_bytes(eight));
        }
    }
    pub fn done(self) -> u64 { self.0 }
}
