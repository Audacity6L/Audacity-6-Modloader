//! GTA VI `UIEVENTS` native functions (3 natives).

#![allow(unused_imports, clippy::too_many_arguments)]

use audacity6_runtime::{invoke, push_arg};
use audacity6_types::{Any, Entity, Hash, Vector3};

/// `UIEVENTS::EVENTS_UI_IS_PENDING` — Native ID `0x9C0D08DD9812A586` (`guide-order-conflict`).
///
/// - FiveM Lua alias: `EventsUiIsPending`
/// - C++ signature: `BOOL EVENTS_UI_IS_PENDING(Hash p0)`
#[doc(alias = "EVENTS_UI_IS_PENDING")]
#[doc(alias = "EventsUiIsPending")]
#[inline]
pub fn events_ui_is_pending(p0: Hash) -> bool {
    invoke(0x9C0D08DD9812A586, |args| {
        push_arg(args, &p0);
    })
}

/// `UIEVENTS::EVENTS_UI_PEEK_MESSAGE` — Native ID `0x0D8086C86FDC8EFC` (`guide-order-conflict`).
///
/// - FiveM Lua alias: `EventsUiPeekMessage`
/// - C++ signature: `BOOL EVENTS_UI_PEEK_MESSAGE(Hash p0, Any p1)`
#[doc(alias = "EVENTS_UI_PEEK_MESSAGE")]
#[doc(alias = "EventsUiPeekMessage")]
#[inline]
pub fn events_ui_peek_message(p0: Hash, p1: Any) -> bool {
    invoke(0x0D8086C86FDC8EFC, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `UIEVENTS::EVENTS_UI_POP_MESSAGE` — Native ID `0x0B7137C67175DC96` (`guide-order-conflict`).
///
/// - FiveM Lua alias: `EventsUiPopMessage`
/// - C++ signature: `void EVENTS_UI_POP_MESSAGE(Hash p0)`
#[doc(alias = "EVENTS_UI_POP_MESSAGE")]
#[doc(alias = "EventsUiPopMessage")]
#[inline]
pub fn events_ui_pop_message(p0: Hash) {
    invoke(0x0B7137C67175DC96, |args| {
        push_arg(args, &p0);
    })
}
