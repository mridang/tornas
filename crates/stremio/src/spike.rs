//! Spike surface for breaking-change detection. Not a real API.
#![allow(dead_code)]

/// Returns the value one.
#[must_use]
#[deprecated(note = "use the crate root instead")]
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

/// A mode of operation.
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
    n: u8,
}

impl Counter {
    /// Reads the count.
    pub fn value(&self) -> u8 {
        self.n
    }
}

/// Finds a value.
pub fn find(n: u8) -> u8 {
    n
}

/// A pair.
pub struct Pair(pub u8, pub u8);

/// A shared value.
pub struct Shared {
    pub n: u8,
    cell: std::cell::Cell<u8>,
}

/// Returns a shared value.
pub fn shared() -> Shared {
    Shared { n: 1, cell: std::cell::Cell::new(0) }
}

/// A source.
pub trait Source: Send {
    /// Limit.
    const LIMIT: u8 = 3;
    /// Identifier.
    const ID: u8;
    /// Reads a value.
    fn read(&self) -> u8;
    /// Label.
    fn label(&self) -> u8 {
        0
    }
    /// Kind.
    fn kind(&self) -> u8;
}

impl Source for Mode {
    const ID: u8 = 1;

    fn read(&self) -> u8 {
        1
    }

    fn kind(&self) -> u8 {
        2
    }
}

/// A gem.
#[derive(Debug)]
pub struct Gem {
    pub w: u8,
}

/// Returns a gem.
pub fn gem() -> Gem {
    Gem { w: 1 }
}

/// A step.
pub enum Step {
    Up(u8, u8),
}

/// Nested items.
pub mod nested {
    /// Deep value.
    pub fn deep() -> u8 {
        9
    }
}

pub use self::nested::deep as far;

/// A bag.
pub struct Bag<T = u8> {
    pub v: u8,
    _p: std::marker::PhantomData<T>,
}

/// A buffer.
pub struct Buf<const N: usize> {
    pub data: [u8; N],
}

/// A cursor.
pub struct Cursor {
    pub pos: usize,
}

/// Keeps a value.
pub fn keep<T>(t: T) -> T
where
    T: std::fmt::Debug,
{
    t
}

/// Yields bytes.
pub fn bytes() -> std::ops::Range<u16> {
    0..3u16
}

/// Shows a value.
pub fn show(t: impl std::fmt::Display) -> String {
    t.to_string()
}

/// Returns its input.
pub fn first_str<'a>(s: &'a str) -> &'a str {
    s
}

/// Only with the extra feature.
#[cfg(feature = "extra")]
pub fn extra_only() -> u8 {
    3
}

/// Parses a byte.
pub fn parse_u8(s: &str) -> Result<u8, ParseErr> {
    s.parse().map_err(|_| ParseErr)
}

/// A parse failure.
#[derive(Debug)]
pub struct ParseErr;

/// Speaks.
pub trait Speak {
    /// Says a number.
    fn speak(&self) -> u8;
}

impl Speak for Mode {
    fn speak(&self) -> u8 {
        1
    }
}

/// Boxes a speaker.
pub fn boxed() -> Box<dyn Speak + Send> {
    Box::new(Mode::Fast)
}

/// Consumes a speaker.
pub fn consume(b: Box<dyn Speak + Send>) -> u8 {
    b.speak()
}
