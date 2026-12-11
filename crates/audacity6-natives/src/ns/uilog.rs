//! GTA VI `UILOG` native functions (2 natives).

#![allow(unused_imports, clippy::too_many_arguments)]

use audacity6_runtime::{invoke, push_arg};
use audacity6_types::{Any, Entity, Hash, Vector3};

/// `UILOG::_UILOG_CLEAR_CACHED_OBJECTIVE` — Native ID `0xD884BE07200F2BE8` (`guide`).
///
/// - FiveM Lua alias: `_UilogClearCachedObjective`
/// - C++ signature: `void _UILOG_CLEAR_CACHED_OBJECTIVE()`
#[doc(alias = "_UILOG_CLEAR_CACHED_OBJECTIVE")]
#[doc(alias = "_UilogClearCachedObjective")]
#[inline]
pub fn _uilog_clear_cached_objective() {
    invoke(0xD884BE07200F2BE8, |_| {})
}

/// `UILOG::_UILOG_PRINT_CACHED_OBJECTIVE` — Native ID `0x2138E9FF1666FAAD` (`guide`).
///
/// - FiveM Lua alias: `_UilogPrintCachedObjective`
/// - C++ signature: `void _UILOG_PRINT_CACHED_OBJECTIVE(int p0)`
#[doc(alias = "_UILOG_PRINT_CACHED_OBJECTIVE")]
#[doc(alias = "_UilogPrintCachedObjective")]
#[inline]
pub fn _uilog_print_cached_objective(p0: i32) {
    invoke(0x2138E9FF1666FAAD, |args| {
        push_arg(args, &p0);
    })
}
