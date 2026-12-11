//! GTA VI `IK` native functions (4 natives).

#![allow(unused_imports, clippy::too_many_arguments)]

use audacity6_runtime::{invoke, push_arg};
use audacity6_types::{Any, Entity, Hash, Vector3};

/// `IK::_INVERSE_KINEMATICS_IS_ACTIVE` — Native ID `0xAF2338BA9F67EC6E` (`guide`).
///
/// - FiveM Lua alias: `_InverseKinematicsIsActive`
/// - C++ signature: `BOOL _INVERSE_KINEMATICS_IS_ACTIVE(Entity p0, int p1)`
#[doc(alias = "_INVERSE_KINEMATICS_IS_ACTIVE")]
#[doc(alias = "_InverseKinematicsIsActive")]
#[inline]
pub fn _inverse_kinematics_is_active(p0: Entity, p1: i32) -> bool {
    invoke(0xAF2338BA9F67EC6E, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `IK::_INVERSE_KINEMATICS_POINT_AT` — Native ID `0x13AFBB72F46085FE` (`guide`).
///
/// - FiveM Lua alias: `_InverseKinematicsPointAt`
/// - C++ signature: `void _INVERSE_KINEMATICS_POINT_AT(Entity p0, Any p1)`
#[doc(alias = "_INVERSE_KINEMATICS_POINT_AT")]
#[doc(alias = "_InverseKinematicsPointAt")]
#[inline]
pub fn _inverse_kinematics_point_at(p0: Entity, p1: Any) {
    invoke(0x13AFBB72F46085FE, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `IK::_INVERSE_KINEMATICS_REQUEST_LOOK_AT` — Native ID `0xCBD44B3A990614BB` (`guide`).
///
/// - FiveM Lua alias: `_InverseKinematicsRequestLookAt`
/// - C++ signature: `void _INVERSE_KINEMATICS_REQUEST_LOOK_AT(Entity p0, Any p1)`
#[doc(alias = "_INVERSE_KINEMATICS_REQUEST_LOOK_AT")]
#[doc(alias = "_InverseKinematicsRequestLookAt")]
#[inline]
pub fn _inverse_kinematics_request_look_at(p0: Entity, p1: Any) {
    invoke(0xCBD44B3A990614BB, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `IK::_INVERSE_KINEMATICS_SET_DISABLED_FOR_PED` — Native ID `0x0449C28DF1540E7D` (`guide`).
///
/// - FiveM Lua alias: `_InverseKinematicsSetDisabledForPed`
/// - C++ signature: `void _INVERSE_KINEMATICS_SET_DISABLED_FOR_PED(Entity p0, int p1, BOOL p2)`
#[doc(alias = "_INVERSE_KINEMATICS_SET_DISABLED_FOR_PED")]
#[doc(alias = "_InverseKinematicsSetDisabledForPed")]
#[inline]
pub fn _inverse_kinematics_set_disabled_for_ped(p0: Entity, p1: i32, p2: bool) {
    invoke(0x0449C28DF1540E7D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}
