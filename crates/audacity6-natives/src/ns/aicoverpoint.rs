//! GTA VI `AICOVERPOINT` native functions (1 natives).

#![allow(unused_imports, clippy::too_many_arguments)]

use audacity6_runtime::{invoke, push_arg};
use audacity6_types::{Any, Entity, Hash, Vector3};

/// `AICOVERPOINT::TASK_ENTER_COVER` — Native ID `0x5192505EB68D5FDD` (`corroborated`).
///
/// - FiveM Lua alias: `TaskEnterCover`
/// - C++ signature: `void TASK_ENTER_COVER(Any p0, Any p1, Any p2, Any p3, Any p4, Any p5, Any p6, Any p7, Any p8, Any p9, Any p10, Any p11, Any p12, Any p13, Any p14, Any p15)`
#[doc(alias = "TASK_ENTER_COVER")]
#[doc(alias = "TaskEnterCover")]
#[inline]
pub fn task_enter_cover(p0: Any, p1: Any, p2: Any, p3: Any, p4: Any, p5: Any, p6: Any, p7: Any, p8: Any, p9: Any, p10: Any, p11: Any, p12: Any, p13: Any, p14: Any, p15: Any) {
    invoke(0x5192505EB68D5FDD, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
        push_arg(args, &p6);
        push_arg(args, &p7);
        push_arg(args, &p8);
        push_arg(args, &p9);
        push_arg(args, &p10);
        push_arg(args, &p11);
        push_arg(args, &p12);
        push_arg(args, &p13);
        push_arg(args, &p14);
        push_arg(args, &p15);
    })
}
