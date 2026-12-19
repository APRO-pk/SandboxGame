//! The state hash. FNV-1a over explicit little-endian bytes, so the same
//! state gives the same hash on every platform and build.

/// Builds a 64-bit FNV-1a hash.
#[derive(Clone, Copy, Debug)]
pub struct StateHasher(u64);

impl Default for StateHasher {
    fn default() -> Self {
        StateHasher(0xcbf2_9ce4_8422_2325)
    }
}

impl StateHasher {
    pub fn bytes(&mut self, bytes: &[u8]) {
        for b in bytes {
            self.0 ^= u64::from(*b);
            self.0 = self.0.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }

    pub fn u64(&mut self, v: u64) {
        self.bytes(&v.to_le_bytes());
    }

    /// Hashes the exact bits, so -0.0 and 0.0 differ and nothing is rounded.
    pub fn f64(&mut self, v: f64) {
        self.u64(v.to_bits());
    }

    #[must_use]
    pub fn finish(self) -> u64 {
        self.0
    }
}
