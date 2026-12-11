//! GTA VI `STATS` native functions (15 natives).

#![allow(unused_imports, clippy::too_many_arguments)]

use audacity6_runtime::{invoke, push_arg};
use audacity6_types::{Any, Entity, Hash, Vector3};

/// `STATS::CHAL_IS_GOAL_ACTIVE` — Native ID `0x68691478FB253C6D` (`corroborated`).
///
/// - FiveM Lua alias: `ChalIsGoalActive`
/// - C++ signature: `BOOL CHAL_IS_GOAL_ACTIVE(Hash p0, Hash p1)`
#[doc(alias = "CHAL_IS_GOAL_ACTIVE")]
#[doc(alias = "ChalIsGoalActive")]
#[inline]
pub fn chal_is_goal_active(p0: Hash, p1: Hash) -> bool {
    invoke(0x68691478FB253C6D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `STATS::CHAL_MISSION_IS_GOAL_COMPLETE` — Native ID `0x964F8E147088502A` (`inferred-medium`).
///
/// - FiveM Lua alias: `ChalMissionIsGoalComplete`
/// - C++ signature: `BOOL CHAL_MISSION_IS_GOAL_COMPLETE(Hash p0, Hash p1)`
#[doc(alias = "CHAL_MISSION_IS_GOAL_COMPLETE")]
#[doc(alias = "ChalMissionIsGoalComplete")]
#[inline]
pub fn chal_mission_is_goal_complete(p0: Hash, p1: Hash) -> bool {
    invoke(0x964F8E147088502A, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `STATS::STAT_ID_GET_BOOL` — Native ID `0x518C0B70EE4A192D` (`corroborated`).
///
/// - FiveM Lua alias: `StatIdGetBool`
/// - C++ signature: `BOOL STAT_ID_GET_BOOL(Any p0, Any p1)`
#[doc(alias = "STAT_ID_GET_BOOL")]
#[doc(alias = "StatIdGetBool")]
#[inline]
pub fn stat_id_get_bool(p0: Any, p1: Any) -> bool {
    invoke(0x518C0B70EE4A192D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `STATS::STAT_ID_GET_DATE` — Native ID `0x870F945DF6893C47` (`inferred-medium`).
///
/// - FiveM Lua alias: `StatIdGetDate`
/// - C++ signature: `BOOL STAT_ID_GET_DATE(Any p0, Any p1, int p2)`
#[doc(alias = "STAT_ID_GET_DATE")]
#[doc(alias = "StatIdGetDate")]
#[inline]
pub fn stat_id_get_date(p0: Any, p1: Any, p2: i32) -> bool {
    invoke(0x870F945DF6893C47, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `STATS::STAT_ID_GET_FLOAT` — Native ID `0x63953AB228519363` (`corroborated`).
///
/// - FiveM Lua alias: `StatIdGetFloat`
/// - C++ signature: `BOOL STAT_ID_GET_FLOAT(Any p0, Any p1)`
#[doc(alias = "STAT_ID_GET_FLOAT")]
#[doc(alias = "StatIdGetFloat")]
#[inline]
pub fn stat_id_get_float(p0: Any, p1: Any) -> bool {
    invoke(0x63953AB228519363, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `STATS::STAT_ID_GET_INT` — Native ID `0x37FD10C1898043D5` (`corroborated`).
///
/// - FiveM Lua alias: `StatIdGetInt`
/// - C++ signature: `BOOL STAT_ID_GET_INT(Any p0, Any p1)`
#[doc(alias = "STAT_ID_GET_INT")]
#[doc(alias = "StatIdGetInt")]
#[inline]
pub fn stat_id_get_int(p0: Any, p1: Any) -> bool {
    invoke(0x37FD10C1898043D5, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `STATS::STAT_ID_IS_VALID` — Native ID `0xE368BC003B701E68` (`corroborated`).
///
/// - FiveM Lua alias: `StatIdIsValid`
/// - C++ signature: `BOOL STAT_ID_IS_VALID(Any p0)`
#[doc(alias = "STAT_ID_IS_VALID")]
#[doc(alias = "StatIdIsValid")]
#[inline]
pub fn stat_id_is_valid(p0: Any) -> bool {
    invoke(0xE368BC003B701E68, |args| {
        push_arg(args, &p0);
    })
}

/// `STATS::STAT_ID_SET_BOOL` — Native ID `0xCD98285EC4AEF8CA` (`corroborated`).
///
/// - FiveM Lua alias: `StatIdSetBool`
/// - C++ signature: `BOOL STAT_ID_SET_BOOL(BOOL p0, BOOL p1)`
#[doc(alias = "STAT_ID_SET_BOOL")]
#[doc(alias = "StatIdSetBool")]
#[inline]
pub fn stat_id_set_bool(p0: bool, p1: bool) -> bool {
    invoke(0xCD98285EC4AEF8CA, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `STATS::STAT_ID_SET_FLOAT` — Native ID `0xEF3A1097B7E42095` (`corroborated`).
///
/// - FiveM Lua alias: `StatIdSetFloat`
/// - C++ signature: `BOOL STAT_ID_SET_FLOAT(Any p0, float p1)`
#[doc(alias = "STAT_ID_SET_FLOAT")]
#[doc(alias = "StatIdSetFloat")]
#[inline]
pub fn stat_id_set_float(p0: Any, p1: f32) -> bool {
    invoke(0xEF3A1097B7E42095, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `STATS::STAT_ID_SET_INT` — Native ID `0x6A19A1115B220A20` (`corroborated`).
///
/// - FiveM Lua alias: `StatIdSetInt`
/// - C++ signature: `BOOL STAT_ID_SET_INT(Any p0, int p1)`
#[doc(alias = "STAT_ID_SET_INT")]
#[doc(alias = "StatIdSetInt")]
#[inline]
pub fn stat_id_set_int(p0: Any, p1: i32) -> bool {
    invoke(0x6A19A1115B220A20, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `STATS::STAT_IS_PLAYER_VEHICLE_ABOVE_OCEAN` — Native ID `0xA9D50FC8EDC2D109` (`inferred-medium`).
///
/// - FiveM Lua alias: `StatIsPlayerVehicleAboveOcean`
/// - C++ signature: `BOOL STAT_IS_PLAYER_VEHICLE_ABOVE_OCEAN()`
#[doc(alias = "STAT_IS_PLAYER_VEHICLE_ABOVE_OCEAN")]
#[doc(alias = "StatIsPlayerVehicleAboveOcean")]
#[inline]
pub fn stat_is_player_vehicle_above_ocean() -> bool {
    invoke(0xA9D50FC8EDC2D109, |_| {})
}

/// `STATS::_0xA2198AE3A7ABEE4B` — Native ID `0xA2198AE3A7ABEE4B` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xA2198AE3A7ABEE4B`
/// - C++ signature: `BOOL _0xA2198AE3A7ABEE4B(Any p0, Any p1)`
#[doc(alias = "_0xA2198AE3A7ABEE4B")]
#[doc(alias = "N_0xA2198AE3A7ABEE4B")]
#[inline]
pub fn _0xa2198ae3a7abee4b(p0: Any, p1: Any) -> bool {
    invoke(0xA2198AE3A7ABEE4B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `STATS::_0xFE12A1B36E5B0A71` — Native ID `0xFE12A1B36E5B0A71` (`unnamed`).
///
/// - FiveM Lua alias: `N_0xFE12A1B36E5B0A71`
/// - C++ signature: `void _0xFE12A1B36E5B0A71(Any p0, int p1)`
#[doc(alias = "_0xFE12A1B36E5B0A71")]
#[doc(alias = "N_0xFE12A1B36E5B0A71")]
#[inline]
pub fn _0xfe12a1b36e5b0a71(p0: Any, p1: i32) {
    invoke(0xFE12A1B36E5B0A71, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `STATS::_STAT_ID_INCREMENT_FLOAT` — Native ID `0x5C29F6C6B5B81C71` (`guide`).
///
/// - FiveM Lua alias: `_StatIdIncrementFloat`
/// - C++ signature: `void _STAT_ID_INCREMENT_FLOAT(Any p0, float p1)`
#[doc(alias = "_STAT_ID_INCREMENT_FLOAT")]
#[doc(alias = "_StatIdIncrementFloat")]
#[inline]
pub fn _stat_id_increment_float(p0: Any, p1: f32) {
    invoke(0x5C29F6C6B5B81C71, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `STATS::_STAT_ID_INCREMENT_INT` — Native ID `0xFB320DA195FE7B16` (`guide`).
///
/// - FiveM Lua alias: `_StatIdIncrementInt`
/// - C++ signature: `void _STAT_ID_INCREMENT_INT(Any p0, int p1)`
#[doc(alias = "_STAT_ID_INCREMENT_INT")]
#[doc(alias = "_StatIdIncrementInt")]
#[inline]
pub fn _stat_id_increment_int(p0: Any, p1: i32) {
    invoke(0xFB320DA195FE7B16, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}
