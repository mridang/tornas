//! Spike surface for breaking-change detection. Not a real API.
#![allow(dead_code)]

/// Returns the value one.
#[must_use]
pub fn ping() -> u32 {
    inner()
}

fn inner() -> u32 {
    1
}

/// Returns two.
pub(crate) fn pong() -> u32 {
    2
}

/// A mode.
pub enum Mode {
    Fast,
    Slow,
}

/// Returns a mode.
pub fn mode() -> Mode {
    Mode::Fast
}

/// A rank.
#[repr(u8)]
pub enum Rank {
    Low = 1,
    High = 2,
}

/// A cap.
pub fn cap() -> u8 {
    5
}

/// A counter.
pub struct Counter {
    pub n: u8,
}

impl Counter {
    /// Reads the count.
    pub fn value(&self) -> u8 {
        self.n
    }
}

/// Finds a value.
pub fn find(n: u8) -> Option<u8> {
    if n > 0 {
        Some(n)
    } else {
        None
    }
}
