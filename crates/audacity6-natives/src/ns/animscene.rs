//! GTA VI `ANIMSCENE` native functions (2 natives).

#![allow(unused_imports, clippy::too_many_arguments)]

use audacity6_runtime::{invoke, push_arg};
use audacity6_types::{Any, Entity, Hash, Vector3};

/// `ANIMSCENE::IS_ENTITY_PLAYING_ANIM_SCENE` — Native ID `0x44F20B4EC549384F` (`guide-order-conflict`).
///
/// - FiveM Lua alias: `IsEntityPlayingAnimScene`
/// - C++ signature: `BOOL IS_ENTITY_PLAYING_ANIM_SCENE(Entity p0, int p1, Entity p2)`
#[doc(alias = "IS_ENTITY_PLAYING_ANIM_SCENE")]
#[doc(alias = "IsEntityPlayingAnimScene")]
#[inline]
pub fn is_entity_playing_anim_scene(p0: Entity, p1: i32, p2: Entity) -> bool {
    invoke(0x44F20B4EC549384F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `ANIMSCENE::_SET_BREAKOUT_ARCHETYPE` — Native ID `0x9AA2150E664D5D1C` (`guide`).
///
/// - FiveM Lua alias: `_SetBreakoutArchetype`
/// - C++ signature: `int _SET_BREAKOUT_ARCHETYPE(Entity p0, int p1)`
#[doc(alias = "_SET_BREAKOUT_ARCHETYPE")]
#[doc(alias = "_SetBreakoutArchetype")]
#[inline]
pub fn _set_breakout_archetype(p0: Entity, p1: i32) -> i32 {
    invoke(0x9AA2150E664D5D1C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}
