//! GTA VI `VOLUME` native functions (24 natives).

#![allow(unused_imports, clippy::too_many_arguments)]

use audacity6_runtime::{invoke, push_arg};
use audacity6_types::{Any, Entity, Hash, Vector3};

/// `VOLUME::CREATE_VOLUME_AGGREGATE` — Native ID `0x2ED60EF9A6090A3E` (`corroborated`).
///
/// - FiveM Lua alias: `CreateVolumeAggregate`
/// - C++ signature: `int CREATE_VOLUME_AGGREGATE()`
#[doc(alias = "CREATE_VOLUME_AGGREGATE")]
#[doc(alias = "CreateVolumeAggregate")]
#[inline]
pub fn create_volume_aggregate() -> i32 {
    invoke(0x2ED60EF9A6090A3E, |_| {})
}

/// `VOLUME::DELETE_VOLUME` — Native ID `0xA3B9C5ACBC079810` (`corroborated`).
///
/// - FiveM Lua alias: `DeleteVolume`
/// - C++ signature: `void DELETE_VOLUME(int p0)`
#[doc(alias = "DELETE_VOLUME")]
#[doc(alias = "DeleteVolume")]
#[inline]
pub fn delete_volume(p0: i32) {
    invoke(0xA3B9C5ACBC079810, |args| {
        push_arg(args, &p0);
    })
}

/// `VOLUME::DOES_VOLUME_EXIST` — Native ID `0x124CCD5C6D5872F4` (`corroborated`).
///
/// - FiveM Lua alias: `DoesVolumeExist`
/// - C++ signature: `BOOL DOES_VOLUME_EXIST(int p0)`
#[doc(alias = "DOES_VOLUME_EXIST")]
#[doc(alias = "DoesVolumeExist")]
#[inline]
pub fn does_volume_exist(p0: i32) -> bool {
    invoke(0x124CCD5C6D5872F4, |args| {
        push_arg(args, &p0);
    })
}

/// `VOLUME::GET_VOLUME_COORDS` — Native ID `0xC59D079908F0FFFE` (`corroborated`).
///
/// - FiveM Lua alias: `GetVolumeCoords`
/// - C++ signature: `Vector3 GET_VOLUME_COORDS(int p0)`
#[doc(alias = "GET_VOLUME_COORDS")]
#[doc(alias = "GetVolumeCoords")]
#[inline]
pub fn get_volume_coords(p0: i32) -> Vector3 {
    invoke(0xC59D079908F0FFFE, |args| {
        push_arg(args, &p0);
    })
}

/// `VOLUME::GET_VOLUME_LOCK_REQUEST_STATUS` — Native ID `0xBA0A7DFD4CC59FBC` (`corroborated`).
///
/// - FiveM Lua alias: `GetVolumeLockRequestStatus`
/// - C++ signature: `int GET_VOLUME_LOCK_REQUEST_STATUS(int p0)`
#[doc(alias = "GET_VOLUME_LOCK_REQUEST_STATUS")]
#[doc(alias = "GetVolumeLockRequestStatus")]
#[inline]
pub fn get_volume_lock_request_status(p0: i32) -> i32 {
    invoke(0xBA0A7DFD4CC59FBC, |args| {
        push_arg(args, &p0);
    })
}

/// `VOLUME::GET_VOLUME_ROTATION` — Native ID `0xEB76EEDDE798A436` (`corroborated`).
///
/// - FiveM Lua alias: `GetVolumeRotation`
/// - C++ signature: `Vector3 GET_VOLUME_ROTATION(int p0)`
#[doc(alias = "GET_VOLUME_ROTATION")]
#[doc(alias = "GetVolumeRotation")]
#[inline]
pub fn get_volume_rotation(p0: i32) -> Vector3 {
    invoke(0xEB76EEDDE798A436, |args| {
        push_arg(args, &p0);
    })
}

/// `VOLUME::GET_VOLUME_SCALE` — Native ID `0xBE922981C1D5DA4D` (`corroborated`).
///
/// - FiveM Lua alias: `GetVolumeScale`
/// - C++ signature: `Vector3 GET_VOLUME_SCALE(int p0)`
#[doc(alias = "GET_VOLUME_SCALE")]
#[doc(alias = "GetVolumeScale")]
#[inline]
pub fn get_volume_scale(p0: i32) -> Vector3 {
    invoke(0xBE922981C1D5DA4D, |args| {
        push_arg(args, &p0);
    })
}

/// `VOLUME::IS_POINT_IN_VOLUME` — Native ID `0xEF3A3F140DA958AD` (`corroborated`).
///
/// - FiveM Lua alias: `IsPointInVolume`
/// - C++ signature: `BOOL IS_POINT_IN_VOLUME(int p0, Vector3 p1)`
#[doc(alias = "IS_POINT_IN_VOLUME")]
#[doc(alias = "IsPointInVolume")]
#[inline]
pub fn is_point_in_volume(p0: i32, p1: Vector3) -> bool {
    invoke(0xEF3A3F140DA958AD, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VOLUME::SET_VOLUME_COORDS` — Native ID `0x9EA3CC21ABE47A89` (`corroborated`).
///
/// - FiveM Lua alias: `SetVolumeCoords`
/// - C++ signature: `BOOL SET_VOLUME_COORDS(int p0, Vector3 p1)`
#[doc(alias = "SET_VOLUME_COORDS")]
#[doc(alias = "SetVolumeCoords")]
#[inline]
pub fn set_volume_coords(p0: i32, p1: Vector3) -> bool {
    invoke(0x9EA3CC21ABE47A89, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VOLUME::SET_VOLUME_ROTATION` — Native ID `0xE4A90FBE5F830E4D` (`corroborated`).
///
/// - FiveM Lua alias: `SetVolumeRotation`
/// - C++ signature: `BOOL SET_VOLUME_ROTATION(int p0, Vector3 p1)`
#[doc(alias = "SET_VOLUME_ROTATION")]
#[doc(alias = "SetVolumeRotation")]
#[inline]
pub fn set_volume_rotation(p0: i32, p1: Vector3) -> bool {
    invoke(0xE4A90FBE5F830E4D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VOLUME::SET_VOLUME_SCALE` — Native ID `0x3BF81DC25B916742` (`corroborated`).
///
/// - FiveM Lua alias: `SetVolumeScale`
/// - C++ signature: `BOOL SET_VOLUME_SCALE(int p0, Vector3 p1)`
#[doc(alias = "SET_VOLUME_SCALE")]
#[doc(alias = "SetVolumeScale")]
#[inline]
pub fn set_volume_scale(p0: i32, p1: Vector3) -> bool {
    invoke(0x3BF81DC25B916742, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VOLUME::_0x48D47A74CAE28E47` — Native ID `0x48D47A74CAE28E47` (`unnamed`).
///
/// - FiveM Lua alias: `N_0x48D47A74CAE28E47`
/// - C++ signature: `Hash _0x48D47A74CAE28E47(int p0)`
#[doc(alias = "_0x48D47A74CAE28E47")]
#[doc(alias = "N_0x48D47A74CAE28E47")]
#[inline]
pub fn _0x48d47a74cae28e47(p0: i32) -> Hash {
    invoke(0x48D47A74CAE28E47, |args| {
        push_arg(args, &p0);
    })
}

/// `VOLUME::_0xAA1583712AD20CFC` — Native ID `0xAA1583712AD20CFC` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xAA1583712AD20CFC`
/// - C++ signature: `void _0xAA1583712AD20CFC(int p0, Entity p1, BOOL p2)`
#[doc(alias = "_0xAA1583712AD20CFC")]
#[doc(alias = "N_0xAA1583712AD20CFC")]
#[inline]
pub fn _0xaa1583712ad20cfc(p0: i32, p1: Entity, p2: bool) {
    invoke(0xAA1583712AD20CFC, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `VOLUME::_0xBE72557D090ABB82` — Native ID `0xBE72557D090ABB82` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xBE72557D090ABB82`
/// - C++ signature: `Hash _0xBE72557D090ABB82(Entity p0)`
#[doc(alias = "_0xBE72557D090ABB82")]
#[doc(alias = "N_0xBE72557D090ABB82")]
#[inline]
pub fn _0xbe72557d090abb82(p0: Entity) -> Hash {
    invoke(0xBE72557D090ABB82, |args| {
        push_arg(args, &p0);
    })
}

/// `VOLUME::_0xD9EA41BA8BC5573A` — Native ID `0xD9EA41BA8BC5573A` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xD9EA41BA8BC5573A`
/// - C++ signature: `void _0xD9EA41BA8BC5573A(int p0, int p1)`
#[doc(alias = "_0xD9EA41BA8BC5573A")]
#[doc(alias = "N_0xD9EA41BA8BC5573A")]
#[inline]
pub fn _0xd9ea41ba8bc5573a(p0: i32, p1: i32) {
    invoke(0xD9EA41BA8BC5573A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VOLUME::_0xF3A2846480287202` — Native ID `0xF3A2846480287202` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xF3A2846480287202`
/// - C++ signature: `Entity _0xF3A2846480287202(int p0)`
#[doc(alias = "_0xF3A2846480287202")]
#[doc(alias = "N_0xF3A2846480287202")]
#[inline]
pub fn _0xf3a2846480287202(p0: i32) -> Entity {
    invoke(0xF3A2846480287202, |args| {
        push_arg(args, &p0);
    })
}

/// `VOLUME::_ADD_BOUNDS_TO_AGGREGATE_VOLUME` — Native ID `0x7D72588C91F2C3C0` (`guide`).
///
/// - FiveM Lua alias: `_AddBoundsToAggregateVolume`
/// - C++ signature: `void _ADD_BOUNDS_TO_AGGREGATE_VOLUME(int p0, int p1)`
#[doc(alias = "_ADD_BOUNDS_TO_AGGREGATE_VOLUME")]
#[doc(alias = "_AddBoundsToAggregateVolume")]
#[inline]
pub fn _add_bounds_to_aggregate_volume(p0: i32, p1: i32) {
    invoke(0x7D72588C91F2C3C0, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VOLUME::_CREATE_ANTI_GRIEF_VOLUME` — Native ID `0xEA99CA4EF14873D4` (`guide`).
///
/// - FiveM Lua alias: `_CreateAntiGriefVolume`
/// - C++ signature: `int _CREATE_ANTI_GRIEF_VOLUME(Hash p0, Vector3 p1, Vector3 p2, Vector3 p3, BOOL p4)`
#[doc(alias = "_CREATE_ANTI_GRIEF_VOLUME")]
#[doc(alias = "_CreateAntiGriefVolume")]
#[inline]
pub fn _create_anti_grief_volume(p0: Hash, p1: Vector3, p2: Vector3, p3: Vector3, p4: bool) -> i32 {
    invoke(0xEA99CA4EF14873D4, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}

/// `VOLUME::_CREATE_SPEED_VOLUME` — Native ID `0x51891F834418971C` (`guide`).
///
/// - FiveM Lua alias: `_CreateSpeedVolume`
/// - C++ signature: `int _CREATE_SPEED_VOLUME(Any p0, Vector3 p1, Vector3 p2, Vector3 p3, Any p4, Any p5, Any p6, BOOL p7, BOOL p8)`
#[doc(alias = "_CREATE_SPEED_VOLUME")]
#[doc(alias = "_CreateSpeedVolume")]
#[inline]
pub fn _create_speed_volume(p0: Any, p1: Vector3, p2: Vector3, p3: Vector3, p4: Any, p5: Any, p6: Any, p7: bool, p8: bool) -> i32 {
    invoke(0x51891F834418971C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
        push_arg(args, &p6);
        push_arg(args, &p7);
        push_arg(args, &p8);
    })
}

/// `VOLUME::_CREATE_VOLUME_BY_HASH` — Native ID `0xE5062379AFDFDD05` (`guide`).
///
/// - FiveM Lua alias: `_CreateVolumeByHash`
/// - C++ signature: `int _CREATE_VOLUME_BY_HASH(Hash p0, Vector3 p1, Vector3 p2, Vector3 p3)`
#[doc(alias = "_CREATE_VOLUME_BY_HASH")]
#[doc(alias = "_CreateVolumeByHash")]
#[inline]
pub fn _create_volume_by_hash(p0: Hash, p1: Vector3, p2: Vector3, p3: Vector3) -> i32 {
    invoke(0xE5062379AFDFDD05, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
    })
}

/// `VOLUME::_GET_VOLUME_BOUNDS` — Native ID `0x0D239F60A8C8E665` (`guide`).
///
/// - FiveM Lua alias: `_GetVolumeBounds`
/// - C++ signature: `void _GET_VOLUME_BOUNDS(int p0, Any p1, Any p2)`
#[doc(alias = "_GET_VOLUME_BOUNDS")]
#[doc(alias = "_GetVolumeBounds")]
#[inline]
pub fn _get_volume_bounds(p0: i32, p1: Any, p2: Any) {
    invoke(0x0D239F60A8C8E665, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `VOLUME::_IS_VOLUME_LOCK_REQUEST_VALID_2` — Native ID `0x594E7932095759AD` (`guide`).
///
/// - FiveM Lua alias: `_IsVolumeLockRequestValid2`
/// - C++ signature: `BOOL _IS_VOLUME_LOCK_REQUEST_VALID_2(int p0)`
#[doc(alias = "_IS_VOLUME_LOCK_REQUEST_VALID_2")]
#[doc(alias = "_IsVolumeLockRequestValid2")]
#[inline]
pub fn _is_volume_lock_request_valid_2(p0: i32) -> bool {
    invoke(0x594E7932095759AD, |args| {
        push_arg(args, &p0);
    })
}

/// `VOLUME::_MODIFY_VOLUME_LOCK_LOCATION` — Native ID `0x48F1C0CF13BC3D00` (`guide`).
///
/// - FiveM Lua alias: `_ModifyVolumeLockLocation`
/// - C++ signature: `void _MODIFY_VOLUME_LOCK_LOCATION(int p0, Vector3 p1)`
#[doc(alias = "_MODIFY_VOLUME_LOCK_LOCATION")]
#[doc(alias = "_ModifyVolumeLockLocation")]
#[inline]
pub fn _modify_volume_lock_location(p0: i32, p1: Vector3) {
    invoke(0x48F1C0CF13BC3D00, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `VOLUME::_RELEASE_LOCK_VOLUME` — Native ID `0x1BB6E1EE02013391` (`guide`).
///
/// - FiveM Lua alias: `_ReleaseLockVolume`
/// - C++ signature: `void _RELEASE_LOCK_VOLUME(int p0, int p1)`
#[doc(alias = "_RELEASE_LOCK_VOLUME")]
#[doc(alias = "_ReleaseLockVolume")]
#[inline]
pub fn _release_lock_volume(p0: i32, p1: i32) {
    invoke(0x1BB6E1EE02013391, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}
