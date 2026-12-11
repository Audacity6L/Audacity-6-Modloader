//! GTA VI `AITRANSPORT` native functions (12 natives).

#![allow(unused_imports, clippy::too_many_arguments)]

use audacity6_runtime::{invoke, push_arg};
use audacity6_types::{Any, Entity, Hash, Vector3};

/// `AITRANSPORT::GET_TRANSPORT_CONFIG_FLAG` — Native ID `0x33E332430C7D36D3` (`corroborated`).
///
/// - FiveM Lua alias: `GetTransportConfigFlag`
/// - C++ signature: `BOOL GET_TRANSPORT_CONFIG_FLAG(Entity p0, int p1)`
#[doc(alias = "GET_TRANSPORT_CONFIG_FLAG")]
#[doc(alias = "GetTransportConfigFlag")]
#[inline]
pub fn get_transport_config_flag(p0: Entity, p1: i32) -> bool {
    invoke(0x33E332430C7D36D3, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AITRANSPORT::IS_PED_ENTERING_TRANSPORT` — Native ID `0xF403FF699E619C67` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedEnteringTransport`
/// - C++ signature: `BOOL IS_PED_ENTERING_TRANSPORT(Entity p0, Entity p1, BOOL p2)`
#[doc(alias = "IS_PED_ENTERING_TRANSPORT")]
#[doc(alias = "IsPedEnteringTransport")]
#[inline]
pub fn is_ped_entering_transport(p0: Entity, p1: Entity, p2: bool) -> bool {
    invoke(0xF403FF699E619C67, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `AITRANSPORT::IS_PED_EXITING_TRANSPORT` — Native ID `0x9FEA8FB799F9C643` (`corroborated`).
///
/// - FiveM Lua alias: `IsPedExitingTransport`
/// - C++ signature: `BOOL IS_PED_EXITING_TRANSPORT(Entity p0, Entity p1)`
#[doc(alias = "IS_PED_EXITING_TRANSPORT")]
#[doc(alias = "IsPedExitingTransport")]
#[inline]
pub fn is_ped_exiting_transport(p0: Entity, p1: Entity) -> bool {
    invoke(0x9FEA8FB799F9C643, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AITRANSPORT::SET_PED_OFF_TRANSPORT_SEAT` — Native ID `0xBCFAC802777927C5` (`corroborated`).
///
/// - FiveM Lua alias: `SetPedOffTransportSeat`
/// - C++ signature: `void SET_PED_OFF_TRANSPORT_SEAT(Entity p0, int p1)`
#[doc(alias = "SET_PED_OFF_TRANSPORT_SEAT")]
#[doc(alias = "SetPedOffTransportSeat")]
#[inline]
pub fn set_ped_off_transport_seat(p0: Entity, p1: i32) {
    invoke(0xBCFAC802777927C5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AITRANSPORT::SET_TRANSPORT_CONFIG_FLAG` — Native ID `0xD9CCAFF54577E7DE` (`corroborated`).
///
/// - FiveM Lua alias: `SetTransportConfigFlag`
/// - C++ signature: `void SET_TRANSPORT_CONFIG_FLAG(Entity p0, int p1, BOOL p2)`
#[doc(alias = "SET_TRANSPORT_CONFIG_FLAG")]
#[doc(alias = "SetTransportConfigFlag")]
#[inline]
pub fn set_transport_config_flag(p0: Entity, p1: i32, p2: bool) {
    invoke(0xD9CCAFF54577E7DE, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `AITRANSPORT::TASK_ENTER_TRANSPORT` — Native ID `0x77D63490511C522F` (`corroborated`).
///
/// - FiveM Lua alias: `TaskEnterTransport`
/// - C++ signature: `void TASK_ENTER_TRANSPORT(Any p0)`
#[doc(alias = "TASK_ENTER_TRANSPORT")]
#[doc(alias = "TaskEnterTransport")]
#[inline]
pub fn task_enter_transport(p0: Any) {
    invoke(0x77D63490511C522F, |args| {
        push_arg(args, &p0);
    })
}

/// `AITRANSPORT::TASK_EXIT_TRANSPORT` — Native ID `0xB77087C73D8C5A47` (`corroborated`).
///
/// - FiveM Lua alias: `TaskExitTransport`
/// - C++ signature: `void TASK_EXIT_TRANSPORT(Any p0)`
#[doc(alias = "TASK_EXIT_TRANSPORT")]
#[doc(alias = "TaskExitTransport")]
#[inline]
pub fn task_exit_transport(p0: Any) {
    invoke(0xB77087C73D8C5A47, |args| {
        push_arg(args, &p0);
    })
}

/// `AITRANSPORT::_CLEAR_ALL_SEAT_PREFERENCE_SLOTS` — Native ID `0x6DD87725A9C60415` (`guide`).
///
/// - FiveM Lua alias: `_ClearAllSeatPreferenceSlots`
/// - C++ signature: `void _CLEAR_ALL_SEAT_PREFERENCE_SLOTS(Entity p0)`
#[doc(alias = "_CLEAR_ALL_SEAT_PREFERENCE_SLOTS")]
#[doc(alias = "_ClearAllSeatPreferenceSlots")]
#[inline]
pub fn _clear_all_seat_preference_slots(p0: Entity) {
    invoke(0x6DD87725A9C60415, |args| {
        push_arg(args, &p0);
    })
}

/// `AITRANSPORT::_GET_PED_IN_TRANSPORT_SEAT` — Native ID `0xE5C12AEA0013B4F5` (`guide`).
///
/// - FiveM Lua alias: `_GetPedInTransportSeat`
/// - C++ signature: `Entity _GET_PED_IN_TRANSPORT_SEAT(Entity p0, int p1)`
#[doc(alias = "_GET_PED_IN_TRANSPORT_SEAT")]
#[doc(alias = "_GetPedInTransportSeat")]
#[inline]
pub fn _get_ped_in_transport_seat(p0: Entity, p1: i32) -> Entity {
    invoke(0xE5C12AEA0013B4F5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AITRANSPORT::_IS_PED_ON_TRANSPORT_ENTITY` — Native ID `0x1231FF17EA610A49` (`guide`).
///
/// - FiveM Lua alias: `_IsPedOnTransportEntity`
/// - C++ signature: `BOOL _IS_PED_ON_TRANSPORT_ENTITY(Entity p0, Entity p1)`
#[doc(alias = "_IS_PED_ON_TRANSPORT_ENTITY")]
#[doc(alias = "_IsPedOnTransportEntity")]
#[inline]
pub fn _is_ped_on_transport_entity(p0: Entity, p1: Entity) -> bool {
    invoke(0x1231FF17EA610A49, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AITRANSPORT::_IS_TRANSPORT_SEAT_OCCUPIED` — Native ID `0xC2F89CE1D1D1F9FD` (`guide`).
///
/// - FiveM Lua alias: `_IsTransportSeatOccupied`
/// - C++ signature: `BOOL _IS_TRANSPORT_SEAT_OCCUPIED(Entity p0, int p1)`
#[doc(alias = "_IS_TRANSPORT_SEAT_OCCUPIED")]
#[doc(alias = "_IsTransportSeatOccupied")]
#[inline]
pub fn _is_transport_seat_occupied(p0: Entity, p1: i32) -> bool {
    invoke(0xC2F89CE1D1D1F9FD, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `AITRANSPORT::_SET_PED_USE_TRANSPORT_SEAT_PREFERENCE` — Native ID `0x8D7698A948F860B3` (`guide`).
///
/// - FiveM Lua alias: `_SetPedUseTransportSeatPreference`
/// - C++ signature: `void _SET_PED_USE_TRANSPORT_SEAT_PREFERENCE(Entity p0, Entity p1, int p2, int p3, int p4)`
#[doc(alias = "_SET_PED_USE_TRANSPORT_SEAT_PREFERENCE")]
#[doc(alias = "_SetPedUseTransportSeatPreference")]
#[inline]
pub fn _set_ped_use_transport_seat_preference(p0: Entity, p1: Entity, p2: i32, p3: i32, p4: i32) {
    invoke(0x8D7698A948F860B3, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
    })
}
