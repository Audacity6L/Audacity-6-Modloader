//! GTA VI `FIRE` native functions (17 natives).

#![allow(unused_imports, clippy::too_many_arguments)]

use audacity6_runtime::{invoke, push_arg};
use audacity6_types::{Any, Entity, Hash, Vector3};

/// `FIRE::ADD_EXPLOSION` — Native ID `0x6256DACF8290A709` (`corroborated`).
///
/// - FiveM Lua alias: `AddExplosion`
/// - C++ signature: `void ADD_EXPLOSION(Vector3 p0, int p1, float p2, BOOL p3, BOOL p4, float p5)`
#[doc(alias = "ADD_EXPLOSION")]
#[doc(alias = "AddExplosion")]
#[inline]
pub fn add_explosion(p0: Vector3, p1: i32, p2: f32, p3: bool, p4: bool, p5: f32) {
    invoke(0x6256DACF8290A709, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
    })
}

/// `FIRE::ADD_EXPLOSION_WITH_USER_VFX` — Native ID `0xC5985661AC45DA60` (`corroborated`).
///
/// - FiveM Lua alias: `AddExplosionWithUserVfx`
/// - C++ signature: `void ADD_EXPLOSION_WITH_USER_VFX(Vector3 p0, int p1, Hash p2, float p3, BOOL p4, BOOL p5, float p6)`
#[doc(alias = "ADD_EXPLOSION_WITH_USER_VFX")]
#[doc(alias = "AddExplosionWithUserVfx")]
#[inline]
pub fn add_explosion_with_user_vfx(p0: Vector3, p1: i32, p2: Hash, p3: f32, p4: bool, p5: bool, p6: f32) {
    invoke(0xC5985661AC45DA60, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
        push_arg(args, &p6);
    })
}

/// `FIRE::ADD_OWNED_EXPLOSION` — Native ID `0x9B2B2FE927B56E85` (`guide-order-conflict`).
///
/// - FiveM Lua alias: `AddOwnedExplosion`
/// - C++ signature: `void ADD_OWNED_EXPLOSION(Entity p0, Vector3 p1, int p2, float p3, BOOL p4, BOOL p5, float p6)`
#[doc(alias = "ADD_OWNED_EXPLOSION")]
#[doc(alias = "AddOwnedExplosion")]
#[inline]
pub fn add_owned_explosion(p0: Entity, p1: Vector3, p2: i32, p3: f32, p4: bool, p5: bool, p6: f32) {
    invoke(0x9B2B2FE927B56E85, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
        push_arg(args, &p6);
    })
}

/// `FIRE::GET_CLOSEST_FIRE_POS` — Native ID `0x80BB7D9E49B9049A` (`corroborated`).
///
/// - FiveM Lua alias: `GetClosestFirePos`
/// - C++ signature: `BOOL GET_CLOSEST_FIRE_POS(Any p0, Vector3 p1)`
#[doc(alias = "GET_CLOSEST_FIRE_POS")]
#[doc(alias = "GetClosestFirePos")]
#[inline]
pub fn get_closest_fire_pos(p0: Any, p1: Vector3) -> bool {
    invoke(0x80BB7D9E49B9049A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `FIRE::GET_NUMBER_OF_FIRES_IN_RANGE` — Native ID `0x0519E1F7069E8439` (`corroborated`).
///
/// - FiveM Lua alias: `GetNumberOfFiresInRange`
/// - C++ signature: `int GET_NUMBER_OF_FIRES_IN_RANGE(Vector3 p0, float p1)`
#[doc(alias = "GET_NUMBER_OF_FIRES_IN_RANGE")]
#[doc(alias = "GetNumberOfFiresInRange")]
#[inline]
pub fn get_number_of_fires_in_range(p0: Vector3, p1: f32) -> i32 {
    invoke(0x0519E1F7069E8439, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `FIRE::IS_ENTITY_ON_FIRE` — Native ID `0x31DA83C1E4283C8E` (`corroborated`).
///
/// - FiveM Lua alias: `IsEntityOnFire`
/// - C++ signature: `BOOL IS_ENTITY_ON_FIRE(Entity p0)`
#[doc(alias = "IS_ENTITY_ON_FIRE")]
#[doc(alias = "IsEntityOnFire")]
#[inline]
pub fn is_entity_on_fire(p0: Entity) -> bool {
    invoke(0x31DA83C1E4283C8E, |args| {
        push_arg(args, &p0);
    })
}

/// `FIRE::IS_EXPLOSION_ACTIVE_IN_AREA` — Native ID `0x4005500F26917D51` (`corroborated`).
///
/// - FiveM Lua alias: `IsExplosionActiveInArea`
/// - C++ signature: `BOOL IS_EXPLOSION_ACTIVE_IN_AREA(int p0, Vector3 p1, Vector3 p2)`
#[doc(alias = "IS_EXPLOSION_ACTIVE_IN_AREA")]
#[doc(alias = "IsExplosionActiveInArea")]
#[inline]
pub fn is_explosion_active_in_area(p0: i32, p1: Vector3, p2: Vector3) -> bool {
    invoke(0x4005500F26917D51, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `FIRE::IS_EXPLOSION_IN_AREA` — Native ID `0xEC5DA52C7C6E45BC` (`corroborated`).
///
/// - FiveM Lua alias: `IsExplosionInArea`
/// - C++ signature: `BOOL IS_EXPLOSION_IN_AREA(int p0, Vector3 p1, Vector3 p2)`
#[doc(alias = "IS_EXPLOSION_IN_AREA")]
#[doc(alias = "IsExplosionInArea")]
#[inline]
pub fn is_explosion_in_area(p0: i32, p1: Vector3, p2: Vector3) -> bool {
    invoke(0xEC5DA52C7C6E45BC, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `FIRE::IS_EXPLOSION_IN_SPHERE` — Native ID `0x27D3446F29D227B9` (`corroborated`).
///
/// - FiveM Lua alias: `IsExplosionInSphere`
/// - C++ signature: `BOOL IS_EXPLOSION_IN_SPHERE(int p0, Vector3 p1, float p2)`
#[doc(alias = "IS_EXPLOSION_IN_SPHERE")]
#[doc(alias = "IsExplosionInSphere")]
#[inline]
pub fn is_explosion_in_sphere(p0: i32, p1: Vector3, p2: f32) -> bool {
    invoke(0x27D3446F29D227B9, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `FIRE::START_ENTITY_FIRE` — Native ID `0x5BB297DD3B238BE7` (`corroborated`).
///
/// - FiveM Lua alias: `StartEntityFire`
/// - C++ signature: `void START_ENTITY_FIRE(Entity p0, float p1, int p2, int p3)`
#[doc(alias = "START_ENTITY_FIRE")]
#[doc(alias = "StartEntityFire")]
#[inline]
pub fn start_entity_fire(p0: Entity, p1: f32, p2: i32, p3: i32) {
    invoke(0x5BB297DD3B238BE7, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `FIRE::START_SCRIPT_FIRE` — Native ID `0xFBAFC777947C9E81` (`corroborated`).
///
/// - FiveM Lua alias: `StartScriptFire`
/// - C++ signature: `int START_SCRIPT_FIRE(Vector3 p0, float p1, Any p2, float p3, int p4)`
#[doc(alias = "START_SCRIPT_FIRE")]
#[doc(alias = "StartScriptFire")]
#[inline]
pub fn start_script_fire(p0: Vector3, p1: f32, p2: Any, p3: f32, p4: i32) -> i32 {
    invoke(0xFBAFC777947C9E81, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `FIRE::STOP_ENTITY_FIRE` — Native ID `0x3BF3E1677C6F8AE2` (`corroborated`).
///
/// - FiveM Lua alias: `StopEntityFire`
/// - C++ signature: `void STOP_ENTITY_FIRE(Entity p0, BOOL p1, BOOL p2)`
#[doc(alias = "STOP_ENTITY_FIRE")]
#[doc(alias = "StopEntityFire")]
#[inline]
pub fn stop_entity_fire(p0: Entity, p1: bool, p2: bool) {
    invoke(0x3BF3E1677C6F8AE2, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `FIRE::STOP_FIRE_IN_RANGE` — Native ID `0x42BDE8F724C70DB8` (`corroborated`).
///
/// - FiveM Lua alias: `StopFireInRange`
/// - C++ signature: `void STOP_FIRE_IN_RANGE(Vector3 p0, float p1)`
#[doc(alias = "STOP_FIRE_IN_RANGE")]
#[doc(alias = "StopFireInRange")]
#[inline]
pub fn stop_fire_in_range(p0: Vector3, p1: f32) {
    invoke(0x42BDE8F724C70DB8, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `FIRE::_0x49C2A82A199DB28E` — Native ID `0x49C2A82A199DB28E` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x49C2A82A199DB28E`
/// - C++ signature: `BOOL _0x49C2A82A199DB28E(int p0, int p1)`
#[doc(alias = "_0x49C2A82A199DB28E")]
#[doc(alias = "N_0x49C2A82A199DB28E")]
#[inline]
pub fn _0x49c2a82a199db28e(p0: i32, p1: i32) -> bool {
    invoke(0x49C2A82A199DB28E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `FIRE::_IS_ENTITY_BEING_DAMAGED_BY_FIRE` — Native ID `0x2308366D5BBABA6D` (`guide`).
///
/// - FiveM Lua alias: `_IsEntityBeingDamagedByFire`
/// - C++ signature: `BOOL _IS_ENTITY_BEING_DAMAGED_BY_FIRE(Entity p0)`
#[doc(alias = "_IS_ENTITY_BEING_DAMAGED_BY_FIRE")]
#[doc(alias = "_IsEntityBeingDamagedByFire")]
#[inline]
pub fn _is_entity_being_damaged_by_fire(p0: Entity) -> bool {
    invoke(0x2308366D5BBABA6D, |args| {
        push_arg(args, &p0);
    })
}

/// `FIRE::_IS_ENTITY_CONSUMED_BY_FIRE` — Native ID `0x3F29A69C323DACAA` (`guide`).
///
/// - FiveM Lua alias: `_IsEntityConsumedByFire`
/// - C++ signature: `BOOL _IS_ENTITY_CONSUMED_BY_FIRE(Entity p0)`
#[doc(alias = "_IS_ENTITY_CONSUMED_BY_FIRE")]
#[doc(alias = "_IsEntityConsumedByFire")]
#[inline]
pub fn _is_entity_consumed_by_fire(p0: Entity) -> bool {
    invoke(0x3F29A69C323DACAA, |args| {
        push_arg(args, &p0);
    })
}

/// `FIRE::_IS_EXPLOSION_IN_VOLUME` — Native ID `0x3036EF851DB7DD5B` (`guide`).
///
/// - FiveM Lua alias: `_IsExplosionInVolume`
/// - C++ signature: `BOOL _IS_EXPLOSION_IN_VOLUME(int p0, int p1)`
#[doc(alias = "_IS_EXPLOSION_IN_VOLUME")]
#[doc(alias = "_IsExplosionInVolume")]
#[inline]
pub fn _is_explosion_in_volume(p0: i32, p1: i32) -> bool {
    invoke(0x3036EF851DB7DD5B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}
