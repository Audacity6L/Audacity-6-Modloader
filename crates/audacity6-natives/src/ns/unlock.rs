//! GTA VI `UNLOCK` native functions (5 natives).

#![allow(unused_imports, clippy::too_many_arguments)]

use audacity6_runtime::{invoke, push_arg};
use audacity6_types::{Any, Entity, Hash, Vector3};

/// `UNLOCK::UNLOCK_IS_UNLOCKED` — Native ID `0x49FBF18A3B499F38` (`corroborated`).
///
/// - FiveM Lua alias: `UnlockIsUnlocked`
/// - C++ signature: `BOOL UNLOCK_IS_UNLOCKED(Hash p0, int p1)`
#[doc(alias = "UNLOCK_IS_UNLOCKED")]
#[doc(alias = "UnlockIsUnlocked")]
#[inline]
pub fn unlock_is_unlocked(p0: Hash, p1: i32) -> bool {
    invoke(0x49FBF18A3B499F38, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `UNLOCK::UNLOCK_IS_VISIBLE` — Native ID `0x8A50F6947A775EB4` (`corroborated`).
///
/// - FiveM Lua alias: `UnlockIsVisible`
/// - C++ signature: `BOOL UNLOCK_IS_VISIBLE(Hash p0, int p1)`
#[doc(alias = "UNLOCK_IS_VISIBLE")]
#[doc(alias = "UnlockIsVisible")]
#[inline]
pub fn unlock_is_visible(p0: Hash, p1: i32) -> bool {
    invoke(0x8A50F6947A775EB4, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `UNLOCK::_0xA690DB2A8556E584` — Native ID `0xA690DB2A8556E584` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA690DB2A8556E584`
/// - C++ signature: `BOOL _0xA690DB2A8556E584(Hash p0, int p1)`
#[doc(alias = "_0xA690DB2A8556E584")]
#[doc(alias = "N_0xA690DB2A8556E584")]
#[inline]
pub fn _0xa690db2a8556e584(p0: Hash, p1: i32) -> bool {
    invoke(0xA690DB2A8556E584, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `UNLOCK::_UNLOCK_IS_LOOTABLE` — Native ID `0xF99FAF219940E681` (`guide`).
///
/// - FiveM Lua alias: `_UnlockIsLootable`
/// - C++ signature: `BOOL _UNLOCK_IS_LOOTABLE(int p0, Hash p1)`
#[doc(alias = "_UNLOCK_IS_LOOTABLE")]
#[doc(alias = "_UnlockIsLootable")]
#[inline]
pub fn _unlock_is_lootable(p0: i32, p1: Hash) -> bool {
    invoke(0xF99FAF219940E681, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `UNLOCK::_UNLOCK_IS_NEW` — Native ID `0x855B62159BBE9945` (`guide`).
///
/// - FiveM Lua alias: `_UnlockIsNew`
/// - C++ signature: `BOOL _UNLOCK_IS_NEW(int p0, Hash p1)`
#[doc(alias = "_UNLOCK_IS_NEW")]
#[doc(alias = "_UnlockIsNew")]
#[inline]
pub fn _unlock_is_new(p0: i32, p1: Hash) -> bool {
    invoke(0x855B62159BBE9945, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}
