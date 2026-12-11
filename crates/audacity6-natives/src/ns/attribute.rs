//! GTA VI `ATTRIBUTE` native functions (2 natives).

#![allow(unused_imports, clippy::too_many_arguments)]

use audacity6_runtime::{invoke, push_arg};
use audacity6_types::{Any, Entity, Hash, Vector3};

/// `ATTRIBUTE::GET_ATTRIBUTE_RANK` — Native ID `0xD6FBF21F5B371DC1` (`corroborated`).
///
/// - FiveM Lua alias: `GetAttributeRank`
/// - C++ signature: `int GET_ATTRIBUTE_RANK(Entity p0, int p1)`
#[doc(alias = "GET_ATTRIBUTE_RANK")]
#[doc(alias = "GetAttributeRank")]
#[inline]
pub fn get_attribute_rank(p0: Entity, p1: i32) -> i32 {
    invoke(0xD6FBF21F5B371DC1, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `ATTRIBUTE::SET_ATTRIBUTE_BASE_RANK` — Native ID `0xA2B82B1AA25ED1FD` (`corroborated`).
///
/// - FiveM Lua alias: `SetAttributeBaseRank`
/// - C++ signature: `void SET_ATTRIBUTE_BASE_RANK(Entity p0, int p1, int p2)`
#[doc(alias = "SET_ATTRIBUTE_BASE_RANK")]
#[doc(alias = "SetAttributeBaseRank")]
#[inline]
pub fn set_attribute_base_rank(p0: Entity, p1: i32, p2: i32) {
    invoke(0xA2B82B1AA25ED1FD, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}
