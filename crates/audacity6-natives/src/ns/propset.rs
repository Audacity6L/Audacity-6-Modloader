//! GTA VI `PROPSET` native functions (6 natives).

#![allow(unused_imports, clippy::too_many_arguments)]

use audacity6_runtime::{invoke, push_arg};
use audacity6_types::{Any, Entity, Hash, Vector3};

/// `PROPSET::_ADD_PROP_SET_FOR_VEHICLE` — Native ID `0x65D1A91527F0506E` (`guide`).
///
/// - FiveM Lua alias: `_AddPropSetForVehicle`
/// - C++ signature: `void _ADD_PROP_SET_FOR_VEHICLE(Entity p0, Hash p1)`
#[doc(alias = "_ADD_PROP_SET_FOR_VEHICLE")]
#[doc(alias = "_AddPropSetForVehicle")]
#[inline]
pub fn _add_prop_set_for_vehicle(p0: Entity, p1: Hash) {
    invoke(0x65D1A91527F0506E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PROPSET::_DELETE_PROP_SET` — Native ID `0xAA26284BA753E8C5` (`guide`).
///
/// - FiveM Lua alias: `_DeletePropSet`
/// - C++ signature: `void _DELETE_PROP_SET(Entity p0, BOOL p1, BOOL p2)`
#[doc(alias = "_DELETE_PROP_SET")]
#[doc(alias = "_DeletePropSet")]
#[inline]
pub fn _delete_prop_set(p0: Entity, p1: bool, p2: bool) {
    invoke(0xAA26284BA753E8C5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `PROPSET::_GET_ENTITIES_FROM_PROP_SET` — Native ID `0x9F01F96A8C7D8E49` (`guide`).
///
/// - FiveM Lua alias: `_GetEntitiesFromPropSet`
/// - C++ signature: `int _GET_ENTITIES_FROM_PROP_SET(Entity p0, int p1, Hash p2, BOOL p3, BOOL p4)`
#[doc(alias = "_GET_ENTITIES_FROM_PROP_SET")]
#[doc(alias = "_GetEntitiesFromPropSet")]
#[inline]
pub fn _get_entities_from_prop_set(p0: Entity, p1: i32, p2: Hash, p3: bool, p4: bool) -> i32 {
    invoke(0x9F01F96A8C7D8E49, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `PROPSET::_GET_VEHICLE_PROP_SET` — Native ID `0x9FD7FC1A31D53290` (`guide`).
///
/// - FiveM Lua alias: `_GetVehiclePropSet`
/// - C++ signature: `Entity _GET_VEHICLE_PROP_SET(Entity p0, int p1)`
#[doc(alias = "_GET_VEHICLE_PROP_SET")]
#[doc(alias = "_GetVehiclePropSet")]
#[inline]
pub fn _get_vehicle_prop_set(p0: Entity, p1: i32) -> Entity {
    invoke(0x9FD7FC1A31D53290, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `PROPSET::_HAS_PROP_SET_LOADED_2` — Native ID `0xB29582692F6F5410` (`guide`).
///
/// - FiveM Lua alias: `_HasPropSetLoaded2`
/// - C++ signature: `BOOL _HAS_PROP_SET_LOADED_2(Hash p0)`
#[doc(alias = "_HAS_PROP_SET_LOADED_2")]
#[doc(alias = "_HasPropSetLoaded2")]
#[inline]
pub fn _has_prop_set_loaded_2(p0: Hash) -> bool {
    invoke(0xB29582692F6F5410, |args| {
        push_arg(args, &p0);
    })
}

/// `PROPSET::_REQUEST_PROP_SET_2` — Native ID `0xA70C535418D0A6E6` (`guide`).
///
/// - FiveM Lua alias: `_RequestPropSet2`
/// - C++ signature: `BOOL _REQUEST_PROP_SET_2(Hash p0)`
#[doc(alias = "_REQUEST_PROP_SET_2")]
#[doc(alias = "_RequestPropSet2")]
#[inline]
pub fn _request_prop_set_2(p0: Hash) -> bool {
    invoke(0xA70C535418D0A6E6, |args| {
        push_arg(args, &p0);
    })
}
