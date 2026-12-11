//! GTA VI `UIAPPS` native functions (1 natives).

#![allow(unused_imports, clippy::too_many_arguments)]

use audacity6_runtime::{invoke, push_arg};
use audacity6_types::{Any, Entity, Hash, Vector3};

/// `UIAPPS::_CLOSE_ALL_UIAPPS` — Native ID `0xDCF3A5ED52848F08` (`guide`).
///
/// - FiveM Lua alias: `_CloseAllUiapps`
/// - C++ signature: `BOOL _CLOSE_ALL_UIAPPS()`
#[doc(alias = "_CLOSE_ALL_UIAPPS")]
#[doc(alias = "_CloseAllUiapps")]
#[inline]
pub fn _close_all_uiapps() -> bool {
    invoke(0xDCF3A5ED52848F08, |_| {})
}
