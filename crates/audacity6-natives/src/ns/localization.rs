//! GTA VI `LOCALIZATION` native functions (1 natives).

#![allow(unused_imports, clippy::too_many_arguments)]

use audacity6_runtime::{invoke, push_arg};
use audacity6_types::{Any, Entity, Hash, Vector3};

/// `LOCALIZATION::GET_CURRENT_LANGUAGE` — Native ID `0x397CA033246E825A` (`corroborated`).
///
/// - FiveM Lua alias: `GetCurrentLanguage`
/// - C++ signature: `int GET_CURRENT_LANGUAGE()`
#[doc(alias = "GET_CURRENT_LANGUAGE")]
#[doc(alias = "GetCurrentLanguage")]
#[inline]
pub fn get_current_language() -> i32 {
    invoke(0x397CA033246E825A, |_| {})
}
