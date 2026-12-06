//! Spike surface for breaking-change detection. Not a real API.

/// Returns the value one.
pub fn ping() -> u32 {
    1
}

/// Returns two.
fn pong() -> u32 {
    2
}

/// A closed shape.
pub trait Shape: private::Sealed {
    fn area(&self) -> f64;

    /// Distance around the shape.
    fn perimeter(&self) -> f64 {
        0.0
    }

    /// Display name.
    fn name(&self) -> String;
}

/// A square.
#[derive(Debug)]
pub struct Square {
    pub side: f64,
}

impl private::Sealed for Square {}

impl Shape for Square {
    fn area(&self) -> f64 {
        self.side * self.side
    }

    fn name(&self) -> String {
        String::from("square")
    }
}

/// Sealing module.
pub mod private {
    /// Marker for sealed traits.
    pub trait Sealed {}
}

pub fn secret() -> u32 {
    4
}

impl Square {
    /// Scales the side.
    pub fn scale(k: f64) -> f64 {
        k
    }
}

/// A point.
pub struct Point {
    pub x: f64,
    y: f64,
    pub z: f64,
}

/// A level.
#[non_exhaustive]
pub enum Level {
    Low,
    Mid,
    High,
}

/// A code.
#[repr(u8)]
pub enum Code {
    A = 10,
    B = 2,
}

/// Wraps a value.
pub fn wrap<T: Clone>(value: T) -> Option<T> {
    Some(value)
}

/// Adds.
pub fn add(a: u32, b: u64) -> u32 {
    a + b as u32
}

/// Tag.
pub fn tag() -> u64 {
    7
}

pub use self::Square as Sq;
