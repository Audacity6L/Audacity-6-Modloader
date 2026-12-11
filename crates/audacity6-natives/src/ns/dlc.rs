//! GTA VI `DLC` native functions (1 natives).

#![allow(unused_imports, clippy::too_many_arguments)]

use audacity6_runtime::{invoke, push_arg};
use audacity6_types::{Any, Entity, Hash, Vector3};

/// `DLC::GET_IS_LOADING_SCREEN_ACTIVE` — Native ID `0x6F9A64F38E2B40A7` (`corroborated`).
///
/// - FiveM Lua alias: `GetIsLoadingScreenActive`
/// - C++ signature: `BOOL GET_IS_LOADING_SCREEN_ACTIVE()`
#[doc(alias = "GET_IS_LOADING_SCREEN_ACTIVE")]
#[doc(alias = "GetIsLoadingScreenActive")]
#[inline]
pub fn get_is_loading_screen_active() -> bool {
    invoke(0x6F9A64F38E2B40A7, |_| {})
}
