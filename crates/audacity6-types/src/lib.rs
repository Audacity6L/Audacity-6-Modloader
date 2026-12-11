//! Core value types and ABI primitives of the GTA VI Script VM.
//!
//! Every native argument and return value is transmitted as one or two 8-byte
//! VM cells (`u64`), matching `mods/SDK/inc/types.h` and `nativecaller.h`:
//! - Scalar types (`i32`, `u32`, `f32`, `bool`, `Hash`, `Any`) occupy 1 cell.
//! - [`Entity`] (`Ped`, `Vehicle`, `Object`) and [`Vector3`] are 16-byte structs
//!   occupying 2 cells.

#![allow(non_camel_case_types)]

use core::fmt;
use core::mem::size_of;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// One raw 64-bit script VM cell.
pub type Cell = u64;

/// Unknown/untyped 64-bit script VM cell (`Any` in `types.h`).
pub type Any = u64;

/// JOAAT-style 32-bit hash (`Hash` in `types.h`, `GetHashKey` in FiveM).
pub type Hash = u32;

/// 64-bit native handler ID used by the GTA VI Script VM.
pub type NativeId = u64;

/// 64-bit model key used by GTA VI entity spawning (`GET_ENTITY_MODEL`).
pub type ModelKey = u64;

/// C-compatible 32-bit boolean (`BOOL` in `types.h`).
pub type Bool32 = i32;

/// 16-byte opaque script entity reference (`Entity` in `types.h`).
///
/// Unlike GTA V's 32-bit integer entity handles, GTA VI uses two 64-bit cells.
/// `Entity::NONE` (all zeros) represents no entity.
#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Entity {
    pub a: u64,
    pub b: u64,
}

impl Entity {
    /// Null / invalid entity reference (`{ a: 0, b: 0 }`).
    pub const NONE: Self = Self { a: 0, b: 0 };

    /// Creates an entity reference from two raw VM cells.
    #[inline]
    pub const fn from_cells(a: u64, b: u64) -> Self {
        Self { a, b }
    }

    /// Returns `true` if this reference is non-zero.
    #[inline]
    pub const fn is_valid(self) -> bool {
        self.a != 0 || self.b != 0
    }

    /// Converts the entity reference into its two raw VM cells.
    #[inline]
    pub const fn to_cells(self) -> [u64; 2] {
        [self.a, self.b]
    }
}

impl fmt::Debug for Entity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let a = self.a;
        let b = self.b;
        write!(f, "Entity(0x{a:016X}, 0x{b:016X})")
    }
}

impl fmt::Display for Entity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let a = self.a;
        let b = self.b;
        write!(f, "{a:#018x}:{b:#018x}")
    }
}

/// Pedestrian entity reference (`typedef Entity Ped;` in `types.h`).
pub type Ped = Entity;
/// Vehicle entity reference (`typedef Entity Vehicle;` in `types.h`).
pub type Vehicle = Entity;
/// World object/prop entity reference (`typedef Entity Object;` in `types.h`).
pub type Object = Entity;

/// 16-byte 3D vector matching the GTA VI Script VM's 2-cell layout (`Vector3` in `types.h`).
///
/// `x` and `y` pack into the first 8-byte cell; `z` and the ignored `_w` lane
/// pack into the second 8-byte cell.
#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Vector3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    /// Fourth lane of the VM's 16-byte vector; ignored by script natives.
    pub _w: f32,
}

impl Vector3 {
    /// Zero vector `(0.0, 0.0, 0.0)`.
    pub const ZERO: Self = Self::new(0.0, 0.0, 0.0);

    /// Constructs a new `Vector3` with `_w = 0.0`.
    #[inline]
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z, _w: 0.0 }
    }

    /// Euclidean distance between two coordinates (FiveM `#(a - b)` equivalent).
    #[inline]
    pub fn distance_to(self, other: Self) -> f32 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        let dz = self.z - other.z;
        (dx * dx + dy * dy + dz * dz).sqrt()
    }

    /// Squared Euclidean distance (avoids `sqrt` in hot server loops).
    #[inline]
    pub fn distance_squared(self, other: Self) -> f32 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        let dz = self.z - other.z;
        dx * dx + dy * dy + dz * dz
    }

    /// Packs this vector into two 64-bit VM cells.
    #[inline]
    pub fn to_cells(self) -> [u64; 2] {
        let xy = ((self.y.to_bits() as u64) << 32) | (self.x.to_bits() as u64);
        let zw = ((self._w.to_bits() as u64) << 32) | (self.z.to_bits() as u64);
        [xy, zw]
    }

    /// Unpacks a `Vector3` from two 64-bit VM cells.
    #[inline]
    pub const fn from_cells(c0: u64, c1: u64) -> Self {
        Self {
            x: f32::from_bits(c0 as u32),
            y: f32::from_bits((c0 >> 32) as u32),
            z: f32::from_bits(c1 as u32),
            _w: f32::from_bits((c1 >> 32) as u32),
        }
    }
}

impl fmt::Debug for Vector3 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (x, y, z) = (self.x, self.y, self.z);
        write!(f, "vec3({x:.3}, {y:.3}, {z:.3})")
    }
}

impl fmt::Display for Vector3 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (x, y, z) = (self.x, self.y, self.z);
        write!(f, "({x:.2}, {y:.2}, {z:.2})")
    }
}

impl core::ops::Add for Vector3 {
    type Output = Self;
    #[inline]
    fn add(self, rhs: Self) -> Self {
        Self::new(self.x + rhs.x, self.y + rhs.y, self.z + rhs.z)
    }
}

impl core::ops::Sub for Vector3 {
    type Output = Self;
    #[inline]
    fn sub(self, rhs: Self) -> Self {
        Self::new(self.x - rhs.x, self.y - rhs.y, self.z - rhs.z)
    }
}

impl core::ops::Mul<f32> for Vector3 {
    type Output = Self;
    #[inline]
    fn mul(self, rhs: f32) -> Self {
        Self::new(self.x * rhs, self.y * rhs, self.z * rhs)
    }
}

/// FiveM Lua `vector3(x, y, z)` / `vec3(x, y, z)` ergonomic constructor.
#[inline]
pub const fn vec3(x: f32, y: f32, z: f32) -> Vector3 {
    Vector3::new(x, y, z)
}

/// Confidence level from the GTA VI NativeDB (`natives.h`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum Confidence {
    VerifiedHigh,
    VerifiedMedium,
    VerifiedDescriptive,
    VerifiedDeny,
    Corroborated,
    InferredHigh,
    InferredMedium,
    Guide,
    GuideOrderConflict,
    Unnamed,
}

impl Confidence {
    /// Human-readable NativeDB confidence tag.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::VerifiedHigh => "verified-high",
            Self::VerifiedMedium => "verified-medium",
            Self::VerifiedDescriptive => "verified-descriptive",
            Self::VerifiedDeny => "verified-deny",
            Self::Corroborated => "corroborated",
            Self::InferredHigh => "inferred-high",
            Self::InferredMedium => "inferred-medium",
            Self::Guide => "guide",
            Self::GuideOrderConflict => "guide-order-conflict",
            Self::Unnamed => "unnamed",
        }
    }
}

/// Encodes a Rust value into 1 or 2 GTA VI Script VM cells (`nativecaller.h` `vh::push`).
pub trait IntoVmCells {
    /// Pushes 1 or 2 cells into the provided cell sink.
    fn push_cells<F: FnMut(u64)>(&self, push: F);
}

/// Decodes a Rust value from the 16-cell result buffer returned by `nativeCall`.
pub trait FromVmCells: Sized {
    fn from_cells(ret: &[u64; 16]) -> Self;
}

impl IntoVmCells for bool {
    #[inline]
    fn push_cells<F: FnMut(u64)>(&self, mut push: F) {
        push(u64::from(*self));
    }
}

impl FromVmCells for bool {
    #[inline]
    fn from_cells(ret: &[u64; 16]) -> Self {
        (ret[0] as u32) != 0
    }
}

impl IntoVmCells for i32 {
    #[inline]
    fn push_cells<F: FnMut(u64)>(&self, mut push: F) {
        push((*self as u32) as u64);
    }
}

impl FromVmCells for i32 {
    #[inline]
    fn from_cells(ret: &[u64; 16]) -> Self {
        ret[0] as i32
    }
}

impl IntoVmCells for u32 {
    #[inline]
    fn push_cells<F: FnMut(u64)>(&self, mut push: F) {
        push(u64::from(*self));
    }
}

impl FromVmCells for u32 {
    #[inline]
    fn from_cells(ret: &[u64; 16]) -> Self {
        ret[0] as u32
    }
}

impl IntoVmCells for f32 {
    #[inline]
    fn push_cells<F: FnMut(u64)>(&self, mut push: F) {
        push(u64::from(self.to_bits()));
    }
}

impl FromVmCells for f32 {
    #[inline]
    fn from_cells(ret: &[u64; 16]) -> Self {
        f32::from_bits(ret[0] as u32)
    }
}

impl IntoVmCells for u64 {
    #[inline]
    fn push_cells<F: FnMut(u64)>(&self, mut push: F) {
        push(*self);
    }
}

impl FromVmCells for u64 {
    #[inline]
    fn from_cells(ret: &[u64; 16]) -> Self {
        ret[0]
    }
}

impl IntoVmCells for Entity {
    #[inline]
    fn push_cells<F: FnMut(u64)>(&self, mut push: F) {
        push(self.a);
        push(self.b);
    }
}

impl FromVmCells for Entity {
    #[inline]
    fn from_cells(ret: &[u64; 16]) -> Self {
        Self { a: ret[0], b: ret[1] }
    }
}

impl IntoVmCells for Vector3 {
    #[inline]
    fn push_cells<F: FnMut(u64)>(&self, mut push: F) {
        let [c0, c1] = self.to_cells();
        push(c0);
        push(c1);
    }
}

impl FromVmCells for Vector3 {
    #[inline]
    fn from_cells(ret: &[u64; 16]) -> Self {
        Self::from_cells(ret[0], ret[1])
    }
}

impl FromVmCells for () {
    #[inline]
    fn from_cells(_ret: &[u64; 16]) -> Self {}
}

/// Case-insensitive Jenkins One-At-A-Time (JOAAT) 32-bit hash (`GetHashKey` in FiveM).
///
/// Matches RAGE's standard 32-bit hash for ASCII strings (`joaat("adder")`).
/// Can be evaluated at compile time (`const H: Hash = joaat("player_zero");`).
#[inline]
pub const fn joaat(input: &str) -> Hash {
    let bytes = input.as_bytes();
    let mut hash: u32 = 0;
    let mut i = 0;
    while i < bytes.len() {
        let mut b = bytes[i];
        if b >= b'A' && b <= b'Z' {
            b += 32;
        }
        hash = hash.wrapping_add(b as u32);
        hash = hash.wrapping_add(hash << 10);
        hash ^= hash >> 6;
        i += 1;
    }
    hash = hash.wrapping_add(hash << 3);
    hash ^= hash >> 11;
    hash = hash.wrapping_add(hash << 15);
    hash
}

/// Alias for [`joaat`] matching FiveM Lua's `GetHashKey(str)`.
#[inline]
pub const fn get_hash_key(input: &str) -> Hash {
    joaat(input)
}

const _: () = assert!(size_of::<Entity>() == 16, "Entity must be two 8-byte VM cells");
const _: () = assert!(size_of::<Vector3>() == 16, "Vector3 must be two 8-byte VM cells");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn abi_cell_roundtrips() {
        let v = vec3(123.5, -456.25, 21.75);
        let [c0, c1] = v.to_cells();
        let back = Vector3::from_cells(c0, c1);
        assert_eq!((back.x, back.y, back.z), (123.5, -456.25, 21.75));

        let e = Entity::from_cells(0x1122_3344_5566_7788, 0x99AA_BBCC_DDEE_FF00);
        let [ea, eb] = e.to_cells();
        assert_eq!(Entity::from_cells(ea, eb), e);
        assert!(e.is_valid());
        assert!(!Entity::NONE.is_valid());
    }

    #[test]
    fn joaat_is_case_insensitive() {
        assert_eq!(joaat("adder"), joaat("ADDER"));
        assert_eq!(joaat("adder"), 0xB779A091);
    }
}
