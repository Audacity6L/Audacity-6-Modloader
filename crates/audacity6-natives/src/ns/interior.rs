//! GTA VI `INTERIOR` native functions (26 natives).

#![allow(unused_imports, clippy::too_many_arguments)]

use audacity6_runtime::{invoke, push_arg};
use audacity6_types::{Any, Entity, Hash, Vector3};

/// `INTERIOR::ACTIVATE_INTERIOR_ENTITY_SET` — Native ID `0xEE3128C6E8B2F554` (`corroborated`).
///
/// - FiveM Lua alias: `ActivateInteriorEntitySet`
/// - C++ signature: `void ACTIVATE_INTERIOR_ENTITY_SET(int p0, int p1, int p2, BOOL p3)`
#[doc(alias = "ACTIVATE_INTERIOR_ENTITY_SET")]
#[doc(alias = "ActivateInteriorEntitySet")]
#[inline]
pub fn activate_interior_entity_set(p0: i32, p1: i32, p2: i32, p3: bool) {
    invoke(0xEE3128C6E8B2F554, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `INTERIOR::CLEAR_ROOM_FOR_ENTITY` — Native ID `0x4035EC575E89D2A4` (`corroborated`).
///
/// - FiveM Lua alias: `ClearRoomForEntity`
/// - C++ signature: `void CLEAR_ROOM_FOR_ENTITY(Entity p0)`
#[doc(alias = "CLEAR_ROOM_FOR_ENTITY")]
#[doc(alias = "ClearRoomForEntity")]
#[inline]
pub fn clear_room_for_entity(p0: Entity) {
    invoke(0x4035EC575E89D2A4, |args| {
        push_arg(args, &p0);
    })
}

/// `INTERIOR::DEACTIVATE_INTERIOR_ENTITY_SET` — Native ID `0xF85AE000CC47E5D3` (`corroborated`).
///
/// - FiveM Lua alias: `DeactivateInteriorEntitySet`
/// - C++ signature: `void DEACTIVATE_INTERIOR_ENTITY_SET(int p0, int p1, BOOL p2)`
#[doc(alias = "DEACTIVATE_INTERIOR_ENTITY_SET")]
#[doc(alias = "DeactivateInteriorEntitySet")]
#[inline]
pub fn deactivate_interior_entity_set(p0: i32, p1: i32, p2: bool) {
    invoke(0xF85AE000CC47E5D3, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `INTERIOR::FORCE_ROOM_FOR_ENTITY` — Native ID `0xB36896BA43D65676` (`corroborated`).
///
/// - FiveM Lua alias: `ForceRoomForEntity`
/// - C++ signature: `void FORCE_ROOM_FOR_ENTITY(Entity p0, int p1, Hash p2)`
#[doc(alias = "FORCE_ROOM_FOR_ENTITY")]
#[doc(alias = "ForceRoomForEntity")]
#[inline]
pub fn force_room_for_entity(p0: Entity, p1: i32, p2: Hash) {
    invoke(0xB36896BA43D65676, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `INTERIOR::GET_INTERIOR_AT_COORDS` — Native ID `0xA3B96F8F322C9361` (`corroborated`).
///
/// - FiveM Lua alias: `GetInteriorAtCoords`
/// - C++ signature: `int GET_INTERIOR_AT_COORDS(Vector3 p0)`
#[doc(alias = "GET_INTERIOR_AT_COORDS")]
#[doc(alias = "GetInteriorAtCoords")]
#[inline]
pub fn get_interior_at_coords(p0: Vector3) -> i32 {
    invoke(0xA3B96F8F322C9361, |args| {
        push_arg(args, &p0);
    })
}

/// `INTERIOR::GET_INTERIOR_AT_COORDS_WITH_TYPE` — Native ID `0x5CC4EC3F5529E8F5` (`corroborated`).
///
/// - FiveM Lua alias: `GetInteriorAtCoordsWithType`
/// - C++ signature: `int GET_INTERIOR_AT_COORDS_WITH_TYPE(Vector3 p0, Any p1)`
#[doc(alias = "GET_INTERIOR_AT_COORDS_WITH_TYPE")]
#[doc(alias = "GetInteriorAtCoordsWithType")]
#[inline]
pub fn get_interior_at_coords_with_type(p0: Vector3, p1: Any) -> i32 {
    invoke(0x5CC4EC3F5529E8F5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `INTERIOR::GET_INTERIOR_FROM_COLLISION` — Native ID `0xDE705969AFAB2E5A` (`corroborated`).
///
/// - FiveM Lua alias: `GetInteriorFromCollision`
/// - C++ signature: `int GET_INTERIOR_FROM_COLLISION(Vector3 p0)`
#[doc(alias = "GET_INTERIOR_FROM_COLLISION")]
#[doc(alias = "GetInteriorFromCollision")]
#[inline]
pub fn get_interior_from_collision(p0: Vector3) -> i32 {
    invoke(0xDE705969AFAB2E5A, |args| {
        push_arg(args, &p0);
    })
}

/// `INTERIOR::GET_INTERIOR_FROM_ENTITY` — Native ID `0xA89B909E4BE89767` (`corroborated`).
///
/// - FiveM Lua alias: `GetInteriorFromEntity`
/// - C++ signature: `int GET_INTERIOR_FROM_ENTITY(Entity p0)`
#[doc(alias = "GET_INTERIOR_FROM_ENTITY")]
#[doc(alias = "GetInteriorFromEntity")]
#[inline]
pub fn get_interior_from_entity(p0: Entity) -> i32 {
    invoke(0xA89B909E4BE89767, |args| {
        push_arg(args, &p0);
    })
}

/// `INTERIOR::GET_INTERIOR_FROM_PRIMARY_VIEW` — Native ID `0x0EDA39AA4375D7E0` (`corroborated`).
///
/// - FiveM Lua alias: `GetInteriorFromPrimaryView`
/// - C++ signature: `int GET_INTERIOR_FROM_PRIMARY_VIEW()`
#[doc(alias = "GET_INTERIOR_FROM_PRIMARY_VIEW")]
#[doc(alias = "GetInteriorFromPrimaryView")]
#[inline]
pub fn get_interior_from_primary_view() -> i32 {
    invoke(0x0EDA39AA4375D7E0, |_| {})
}

/// `INTERIOR::GET_INTERIOR_LOCATION_AND_NAMEHASH` — Native ID `0xC3D4FD797BAE1782` (`corroborated`).
///
/// - FiveM Lua alias: `GetInteriorLocationAndNamehash`
/// - C++ signature: `void GET_INTERIOR_LOCATION_AND_NAMEHASH(int p0, Any p1, Any p2)`
#[doc(alias = "GET_INTERIOR_LOCATION_AND_NAMEHASH")]
#[doc(alias = "GetInteriorLocationAndNamehash")]
#[inline]
pub fn get_interior_location_and_namehash(p0: i32, p1: Any, p2: Any) {
    invoke(0xC3D4FD797BAE1782, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `INTERIOR::GET_KEY_FOR_ENTITY_IN_ROOM` — Native ID `0x61E0B9FCD8284908` (`corroborated`).
///
/// - FiveM Lua alias: `GetKeyForEntityInRoom`
/// - C++ signature: `Hash GET_KEY_FOR_ENTITY_IN_ROOM(Entity p0)`
#[doc(alias = "GET_KEY_FOR_ENTITY_IN_ROOM")]
#[doc(alias = "GetKeyForEntityInRoom")]
#[inline]
pub fn get_key_for_entity_in_room(p0: Entity) -> Hash {
    invoke(0x61E0B9FCD8284908, |args| {
        push_arg(args, &p0);
    })
}

/// `INTERIOR::GET_ROOM_KEY_FROM_ENTITY` — Native ID `0x14AD5039F891B91F` (`corroborated`).
///
/// - FiveM Lua alias: `GetRoomKeyFromEntity`
/// - C++ signature: `Hash GET_ROOM_KEY_FROM_ENTITY(Entity p0)`
#[doc(alias = "GET_ROOM_KEY_FROM_ENTITY")]
#[doc(alias = "GetRoomKeyFromEntity")]
#[inline]
pub fn get_room_key_from_entity(p0: Entity) -> Hash {
    invoke(0x14AD5039F891B91F, |args| {
        push_arg(args, &p0);
    })
}

/// `INTERIOR::IS_COLLISION_MARKED_OUTSIDE` — Native ID `0xAE81DA4D0D6EC694` (`corroborated`).
///
/// - FiveM Lua alias: `IsCollisionMarkedOutside`
/// - C++ signature: `BOOL IS_COLLISION_MARKED_OUTSIDE(Vector3 p0)`
#[doc(alias = "IS_COLLISION_MARKED_OUTSIDE")]
#[doc(alias = "IsCollisionMarkedOutside")]
#[inline]
pub fn is_collision_marked_outside(p0: Vector3) -> bool {
    invoke(0xAE81DA4D0D6EC694, |args| {
        push_arg(args, &p0);
    })
}

/// `INTERIOR::IS_INTERIOR_ENTITY_SET_ACTIVE` — Native ID `0xEDA0A7BDCD7EF35D` (`corroborated`).
///
/// - FiveM Lua alias: `IsInteriorEntitySetActive`
/// - C++ signature: `BOOL IS_INTERIOR_ENTITY_SET_ACTIVE(int p0, int p1)`
#[doc(alias = "IS_INTERIOR_ENTITY_SET_ACTIVE")]
#[doc(alias = "IsInteriorEntitySetActive")]
#[inline]
pub fn is_interior_entity_set_active(p0: i32, p1: i32) -> bool {
    invoke(0xEDA0A7BDCD7EF35D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `INTERIOR::IS_INTERIOR_READY` — Native ID `0x2BA240376BEA9F2D` (`corroborated`).
///
/// - FiveM Lua alias: `IsInteriorReady`
/// - C++ signature: `BOOL IS_INTERIOR_READY(int p0)`
#[doc(alias = "IS_INTERIOR_READY")]
#[doc(alias = "IsInteriorReady")]
#[inline]
pub fn is_interior_ready(p0: i32) -> bool {
    invoke(0x2BA240376BEA9F2D, |args| {
        push_arg(args, &p0);
    })
}

/// `INTERIOR::IS_INTERIOR_SCENE` — Native ID `0xAF04EFE13F20E9E6` (`inferred-medium`).
///
/// - FiveM Lua alias: `IsInteriorScene`
/// - C++ signature: `BOOL IS_INTERIOR_SCENE(Entity p0)`
#[doc(alias = "IS_INTERIOR_SCENE")]
#[doc(alias = "IsInteriorScene")]
#[inline]
pub fn is_interior_scene(p0: Entity) -> bool {
    invoke(0xAF04EFE13F20E9E6, |args| {
        push_arg(args, &p0);
    })
}

/// `INTERIOR::IS_VALID_INTERIOR` — Native ID `0xA6086093FE83E4CE` (`corroborated`).
///
/// - FiveM Lua alias: `IsValidInterior`
/// - C++ signature: `BOOL IS_VALID_INTERIOR(int p0)`
#[doc(alias = "IS_VALID_INTERIOR")]
#[doc(alias = "IsValidInterior")]
#[inline]
pub fn is_valid_interior(p0: i32) -> bool {
    invoke(0xA6086093FE83E4CE, |args| {
        push_arg(args, &p0);
    })
}

/// `INTERIOR::PIN_INTERIOR_IN_MEMORY` — Native ID `0x4097FE9742C2CC15` (`corroborated`).
///
/// - FiveM Lua alias: `PinInteriorInMemory`
/// - C++ signature: `void PIN_INTERIOR_IN_MEMORY(int p0)`
#[doc(alias = "PIN_INTERIOR_IN_MEMORY")]
#[doc(alias = "PinInteriorInMemory")]
#[inline]
pub fn pin_interior_in_memory(p0: i32) {
    invoke(0x4097FE9742C2CC15, |args| {
        push_arg(args, &p0);
    })
}

/// `INTERIOR::RETAIN_ENTITY_IN_INTERIOR` — Native ID `0xA0E940A3A429E98C` (`corroborated`).
///
/// - FiveM Lua alias: `RetainEntityInInterior`
/// - C++ signature: `void RETAIN_ENTITY_IN_INTERIOR(Entity p0, int p1)`
#[doc(alias = "RETAIN_ENTITY_IN_INTERIOR")]
#[doc(alias = "RetainEntityInInterior")]
#[inline]
pub fn retain_entity_in_interior(p0: Entity, p1: i32) {
    invoke(0xA0E940A3A429E98C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `INTERIOR::UNPIN_INTERIOR` — Native ID `0x7EB09FAAF802E5F4` (`corroborated`).
///
/// - FiveM Lua alias: `UnpinInterior`
/// - C++ signature: `void UNPIN_INTERIOR(int p0)`
#[doc(alias = "UNPIN_INTERIOR")]
#[doc(alias = "UnpinInterior")]
#[inline]
pub fn unpin_interior(p0: i32) {
    invoke(0x7EB09FAAF802E5F4, |args| {
        push_arg(args, &p0);
    })
}

/// `INTERIOR::_0x6C2584EC05513F56` — Native ID `0x6C2584EC05513F56` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x6C2584EC05513F56`
/// - C++ signature: `Entity _0x6C2584EC05513F56(int p0, Any p1)`
#[doc(alias = "_0x6C2584EC05513F56")]
#[doc(alias = "N_0x6C2584EC05513F56")]
#[inline]
pub fn _0x6c2584ec05513f56(p0: i32, p1: Any) -> Entity {
    invoke(0x6C2584EC05513F56, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `INTERIOR::_0xABBC7BD3B2060572` — Native ID `0xABBC7BD3B2060572` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xABBC7BD3B2060572`
/// - C++ signature: `int _0xABBC7BD3B2060572(Any p0)`
#[doc(alias = "_0xABBC7BD3B2060572")]
#[doc(alias = "N_0xABBC7BD3B2060572")]
#[inline]
pub fn _0xabbc7bd3b2060572(p0: Any) -> i32 {
    invoke(0xABBC7BD3B2060572, |args| {
        push_arg(args, &p0);
    })
}

/// `INTERIOR::_0xB5AD4707FB5E74A2` — Native ID `0xB5AD4707FB5E74A2` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xB5AD4707FB5E74A2`
/// - C++ signature: `Entity _0xB5AD4707FB5E74A2(int p0)`
#[doc(alias = "_0xB5AD4707FB5E74A2")]
#[doc(alias = "N_0xB5AD4707FB5E74A2")]
#[inline]
pub fn _0xb5ad4707fb5e74a2(p0: i32) -> Entity {
    invoke(0xB5AD4707FB5E74A2, |args| {
        push_arg(args, &p0);
    })
}

/// `INTERIOR::_0xE06C2F161AC98A65` — Native ID `0xE06C2F161AC98A65` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xE06C2F161AC98A65`
/// - C++ signature: `BOOL _0xE06C2F161AC98A65(int p0, Any p1)`
#[doc(alias = "_0xE06C2F161AC98A65")]
#[doc(alias = "N_0xE06C2F161AC98A65")]
#[inline]
pub fn _0xe06c2f161ac98a65(p0: i32, p1: Any) -> bool {
    invoke(0xE06C2F161AC98A65, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `INTERIOR::_0xF2EDD71C5A9AE9B1` — Native ID `0xF2EDD71C5A9AE9B1` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF2EDD71C5A9AE9B1`
/// - C++ signature: `int _0xF2EDD71C5A9AE9B1()`
#[doc(alias = "_0xF2EDD71C5A9AE9B1")]
#[doc(alias = "N_0xF2EDD71C5A9AE9B1")]
#[inline]
pub fn _0xf2edd71c5a9ae9b1() -> i32 {
    invoke(0xF2EDD71C5A9AE9B1, |_| {})
}

/// `INTERIOR::_IS_INTERIOR_ENTITY_SET_VALID` — Native ID `0x8EF037D92A900E8F` (`guide`).
///
/// - FiveM Lua alias: `_IsInteriorEntitySetValid`
/// - C++ signature: `BOOL _IS_INTERIOR_ENTITY_SET_VALID(int p0, int p1)`
#[doc(alias = "_IS_INTERIOR_ENTITY_SET_VALID")]
#[doc(alias = "_IsInteriorEntitySetValid")]
#[inline]
pub fn _is_interior_entity_set_valid(p0: i32, p1: i32) -> bool {
    invoke(0x8EF037D92A900E8F, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}
