//! GTA VI `SYSTEM` native functions (4 natives).

#![allow(unused_imports, clippy::too_many_arguments)]

use audacity6_runtime::{invoke, push_arg};
use audacity6_types::{Any, Entity, Hash, Vector3};

/// `SYSTEM::SET_THIS_THREAD_PRIORITY` — Native ID `0x0D120D5EBD49A211` (`corroborated`).
///
/// - FiveM Lua alias: `SetThisThreadPriority`
/// - C++ signature: `void SET_THIS_THREAD_PRIORITY(int p0)`
#[doc(alias = "SET_THIS_THREAD_PRIORITY")]
#[doc(alias = "SetThisThreadPriority")]
#[inline]
pub fn set_this_thread_priority(p0: i32) {
    invoke(0x0D120D5EBD49A211, |args| {
        push_arg(args, &p0);
    })
}

/// `SYSTEM::START_NEW_SCRIPT_WITH_NAME_HASH` — Native ID `0x5ACCC56D14E3983C` (`corroborated`).
///
/// - FiveM Lua alias: `StartNewScriptWithNameHash`
/// - C++ signature: `Hash START_NEW_SCRIPT_WITH_NAME_HASH(Hash p0, Any p1, int p2, Any p3)`
#[doc(alias = "START_NEW_SCRIPT_WITH_NAME_HASH")]
#[doc(alias = "StartNewScriptWithNameHash")]
#[inline]
pub fn start_new_script_with_name_hash(p0: Hash, p1: Any, p2: i32, p3: Any) -> Hash {
    invoke(0x5ACCC56D14E3983C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `SYSTEM::_0x0DBE8AFEE93E1FA1` — Native ID `0x0DBE8AFEE93E1FA1` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x0DBE8AFEE93E1FA1`
/// - C++ signature: `void _0x0DBE8AFEE93E1FA1(Any p0)`
#[doc(alias = "_0x0DBE8AFEE93E1FA1")]
#[doc(alias = "N_0x0DBE8AFEE93E1FA1")]
#[inline]
pub fn _0x0dbe8afee93e1fa1(p0: Any) {
    invoke(0x0DBE8AFEE93E1FA1, |args| {
        push_arg(args, &p0);
    })
}

/// `SYSTEM::_0x5B66B36A0DF963D0` — Native ID `0x5B66B36A0DF963D0` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x5B66B36A0DF963D0`
/// - C++ signature: `Hash _0x5B66B36A0DF963D0(Any p0, Any p1)`
#[doc(alias = "_0x5B66B36A0DF963D0")]
#[doc(alias = "N_0x5B66B36A0DF963D0")]
#[inline]
pub fn _0x5b66b36a0df963d0(p0: Any, p1: Any) -> Hash {
    invoke(0x5B66B36A0DF963D0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}
