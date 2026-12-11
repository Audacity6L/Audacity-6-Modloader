//! GTA VI `PHYSICS` native functions (5 natives).

#![allow(unused_imports, clippy::too_many_arguments)]

use audacity6_runtime::{invoke, push_arg};
use audacity6_types::{Any, Entity, Hash, Vector3};

/// `PHYSICS::ACTIVATE_PHYSICS` — Native ID `0x0F1DF8CF8EFCEE52` (`corroborated`).
///
/// - FiveM Lua alias: `ActivatePhysics`
/// - C++ signature: `void ACTIVATE_PHYSICS(Entity p0)`
#[doc(alias = "ACTIVATE_PHYSICS")]
#[doc(alias = "ActivatePhysics")]
#[inline]
pub fn activate_physics(p0: Entity) {
    invoke(0x0F1DF8CF8EFCEE52, |args| {
        push_arg(args, &p0);
    })
}

/// `PHYSICS::BREAK_ENTITY_GLASS` — Native ID `0x091CF70CD19B72E9` (`corroborated`).
///
/// - FiveM Lua alias: `BreakEntityGlass`
/// - C++ signature: `void BREAK_ENTITY_GLASS(Entity p0, Vector3 p1, float p2, Vector3 p3, float p4, int p5, BOOL p6)`
#[doc(alias = "BREAK_ENTITY_GLASS")]
#[doc(alias = "BreakEntityGlass")]
#[inline]
pub fn break_entity_glass(p0: Entity, p1: Vector3, p2: f32, p3: Vector3, p4: f32, p5: i32, p6: bool) {
    invoke(0x091CF70CD19B72E9, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
        push_arg(args, &p6);
    })
}

/// `PHYSICS::GET_CGOFFSET` — Native ID `0x585CC9ED7DEB5B4A` (`corroborated`).
///
/// - FiveM Lua alias: `GetCgoffset`
/// - C++ signature: `Vector3 GET_CGOFFSET(Entity p0)`
#[doc(alias = "GET_CGOFFSET")]
#[doc(alias = "GetCgoffset")]
#[inline]
pub fn get_cgoffset(p0: Entity) -> Vector3 {
    invoke(0x585CC9ED7DEB5B4A, |args| {
        push_arg(args, &p0);
    })
}

/// `PHYSICS::SET_DISABLE_BREAKING` — Native ID `0x9DF182A4A313E57B` (`corroborated`).
///
/// - FiveM Lua alias: `SetDisableBreaking`
/// - C++ signature: `void SET_DISABLE_BREAKING(Entity p0, BOOL p1)`
#[doc(alias = "SET_DISABLE_BREAKING")]
#[doc(alias = "SetDisableBreaking")]
#[inline]
pub fn set_disable_breaking(p0: Entity, p1: bool) {
    invoke(0x9DF182A4A313E57B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PHYSICS::SET_DISABLE_FRAG_DAMAGE` — Native ID `0xDE3E9304FE45C512` (`corroborated`).
///
/// - FiveM Lua alias: `SetDisableFragDamage`
/// - C++ signature: `void SET_DISABLE_FRAG_DAMAGE(Entity p0, BOOL p1)`
#[doc(alias = "SET_DISABLE_FRAG_DAMAGE")]
#[doc(alias = "SetDisableFragDamage")]
#[inline]
pub fn set_disable_frag_damage(p0: Entity, p1: bool) {
    invoke(0xDE3E9304FE45C512, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}
