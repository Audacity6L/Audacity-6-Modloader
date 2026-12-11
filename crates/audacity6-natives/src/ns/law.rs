//! GTA VI `LAW` native functions (16 natives).

#![allow(unused_imports, clippy::too_many_arguments)]

use audacity6_runtime::{invoke, push_arg};
use audacity6_types::{Any, Entity, Hash, Vector3};

/// `LAW::ARE_WITNESSES_ACTIVE` — Native ID `0xD7790B74961E7E88` (`corroborated`).
///
/// - FiveM Lua alias: `AreWitnessesActive`
/// - C++ signature: `BOOL ARE_WITNESSES_ACTIVE(Entity p0)`
#[doc(alias = "ARE_WITNESSES_ACTIVE")]
#[doc(alias = "AreWitnessesActive")]
#[inline]
pub fn are_witnesses_active(p0: Entity) -> bool {
    invoke(0xD7790B74961E7E88, |args| {
        push_arg(args, &p0);
    })
}

/// `LAW::GET_WANTED_SCORE` — Native ID `0xB7E09B7422A029FE` (`corroborated`).
///
/// - FiveM Lua alias: `GetWantedScore`
/// - C++ signature: `int GET_WANTED_SCORE(Entity p0)`
#[doc(alias = "GET_WANTED_SCORE")]
#[doc(alias = "GetWantedScore")]
#[inline]
pub fn get_wanted_score(p0: Entity) -> i32 {
    invoke(0xB7E09B7422A029FE, |args| {
        push_arg(args, &p0);
    })
}

/// `LAW::IS_LAW_INCIDENT_ACTIVE` — Native ID `0xEA75345552BFE39C` (`guide-order-conflict`).
///
/// - FiveM Lua alias: `IsLawIncidentActive`
/// - C++ signature: `BOOL IS_LAW_INCIDENT_ACTIVE(Entity p0, int p1, BOOL p2)`
#[doc(alias = "IS_LAW_INCIDENT_ACTIVE")]
#[doc(alias = "IsLawIncidentActive")]
#[inline]
pub fn is_law_incident_active(p0: Entity, p1: i32, p2: bool) -> bool {
    invoke(0xEA75345552BFE39C, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `LAW::NUM_CRIMES_SUPPRESSED` — Native ID `0x6E0B837F3F717FB3` (`corroborated`).
///
/// - FiveM Lua alias: `NumCrimesSuppressed`
/// - C++ signature: `int NUM_CRIMES_SUPPRESSED(Entity p0, Hash p1)`
#[doc(alias = "NUM_CRIMES_SUPPRESSED")]
#[doc(alias = "NumCrimesSuppressed")]
#[inline]
pub fn num_crimes_suppressed(p0: Entity, p1: Hash) -> i32 {
    invoke(0x6E0B837F3F717FB3, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `LAW::_ARE_ANY_LAW_PEDS_INVESTIGATING` — Native ID `0xD8FBD72A131C3CB4` (`guide`).
///
/// - FiveM Lua alias: `_AreAnyLawPedsInvestigating`
/// - C++ signature: `void _ARE_ANY_LAW_PEDS_INVESTIGATING(Entity p0, BOOL p1)`
#[doc(alias = "_ARE_ANY_LAW_PEDS_INVESTIGATING")]
#[doc(alias = "_AreAnyLawPedsInvestigating")]
#[inline]
pub fn _are_any_law_peds_investigating(p0: Entity, p1: bool) {
    invoke(0xD8FBD72A131C3CB4, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `LAW::_ARE_LAW_PEDS_ENABLED_FOR_TRAIN` — Native ID `0x9CA6B8E35DD3B90E` (`guide`).
///
/// - FiveM Lua alias: `_AreLawPedsEnabledForTrain`
/// - C++ signature: `BOOL _ARE_LAW_PEDS_ENABLED_FOR_TRAIN(Entity p0)`
#[doc(alias = "_ARE_LAW_PEDS_ENABLED_FOR_TRAIN")]
#[doc(alias = "_AreLawPedsEnabledForTrain")]
#[inline]
pub fn _are_law_peds_enabled_for_train(p0: Entity) -> bool {
    invoke(0x9CA6B8E35DD3B90E, |args| {
        push_arg(args, &p0);
    })
}

/// `LAW::_CREATE_GUARD_ZONE_FOR_ENTITY` — Native ID `0x9DB8A12CF2B48817` (`guide`).
///
/// - FiveM Lua alias: `_CreateGuardZoneForEntity`
/// - C++ signature: `BOOL _CREATE_GUARD_ZONE_FOR_ENTITY(int p0, Vector3 p1)`
#[doc(alias = "_CREATE_GUARD_ZONE_FOR_ENTITY")]
#[doc(alias = "_CreateGuardZoneForEntity")]
#[inline]
pub fn _create_guard_zone_for_entity(p0: i32, p1: Vector3) -> bool {
    invoke(0x9DB8A12CF2B48817, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `LAW::_CREATE_LAW_DISPATCH_RESPONSE_FOR_COORDS` — Native ID `0x5B81B0768A340DF4` (`guide`).
///
/// - FiveM Lua alias: `_CreateLawDispatchResponseForCoords`
/// - C++ signature: `int _CREATE_LAW_DISPATCH_RESPONSE_FOR_COORDS(Entity p0, Vector3 p1, int p2, int p3, Hash p4, int p5, BOOL p6)`
#[doc(alias = "_CREATE_LAW_DISPATCH_RESPONSE_FOR_COORDS")]
#[doc(alias = "_CreateLawDispatchResponseForCoords")]
#[inline]
pub fn _create_law_dispatch_response_for_coords(p0: Entity, p1: Vector3, p2: i32, p3: i32, p4: Hash, p5: i32, p6: bool) -> i32 {
    invoke(0x5B81B0768A340DF4, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
        push_arg(args, &p3);
        push_arg(args, &p4);
        push_arg(args, &p5);
        push_arg(args, &p6);
    })
}

/// `LAW::_ENABLE_DISPATCH_LAW_2` — Native ID `0xB59B3DEC8EFBB72B` (`guide`).
///
/// - FiveM Lua alias: `_EnableDispatchLaw2`
/// - C++ signature: `void _ENABLE_DISPATCH_LAW_2(Entity p0, BOOL p1)`
#[doc(alias = "_ENABLE_DISPATCH_LAW_2")]
#[doc(alias = "_EnableDispatchLaw2")]
#[inline]
pub fn _enable_dispatch_law_2(p0: Entity, p1: bool) {
    invoke(0xB59B3DEC8EFBB72B, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `LAW::_FORCE_LAW_ON_LOCAL_PLAYER_IMMEDIATELY` — Native ID `0x3C94A39B6A9AEF07` (`guide`).
///
/// - FiveM Lua alias: `_ForceLawOnLocalPlayerImmediately`
/// - C++ signature: `int _FORCE_LAW_ON_LOCAL_PLAYER_IMMEDIATELY(Entity p0, int p1, Hash p2)`
#[doc(alias = "_FORCE_LAW_ON_LOCAL_PLAYER_IMMEDIATELY")]
#[doc(alias = "_ForceLawOnLocalPlayerImmediately")]
#[inline]
pub fn _force_law_on_local_player_immediately(p0: Entity, p1: i32, p2: Hash) -> i32 {
    invoke(0x3C94A39B6A9AEF07, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `LAW::_GET_CRIME_DISPATCH_TYPE_FOR_PLAYER` — Native ID `0xEBE3619BEB718537` (`guide`).
///
/// - FiveM Lua alias: `_GetCrimeDispatchTypeForPlayer`
/// - C++ signature: `Hash _GET_CRIME_DISPATCH_TYPE_FOR_PLAYER(Entity p0, int p1, BOOL p2)`
#[doc(alias = "_GET_CRIME_DISPATCH_TYPE_FOR_PLAYER")]
#[doc(alias = "_GetCrimeDispatchTypeForPlayer")]
#[inline]
pub fn _get_crime_dispatch_type_for_player(p0: Entity, p1: i32, p2: bool) -> Hash {
    invoke(0xEBE3619BEB718537, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `LAW::_GET_TIME_SINCE_LAST_SEEN_BY_LAW` — Native ID `0xE206F7AA8E825DD7` (`guide`).
///
/// - FiveM Lua alias: `_GetTimeSinceLastSeenByLaw`
/// - C++ signature: `float _GET_TIME_SINCE_LAST_SEEN_BY_LAW(Entity p0, int p1, BOOL p2)`
#[doc(alias = "_GET_TIME_SINCE_LAST_SEEN_BY_LAW")]
#[doc(alias = "_GetTimeSinceLastSeenByLaw")]
#[inline]
pub fn _get_time_since_last_seen_by_law(p0: Entity, p1: i32, p2: bool) -> f32 {
    invoke(0xE206F7AA8E825DD7, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `LAW::_HAS_PLAYER_BEEN_FOUND_BY_LAW_ACTIVE_SEARCH` — Native ID `0xAD75FD1766BA5C1D` (`guide`).
///
/// - FiveM Lua alias: `_HasPlayerBeenFoundByLawActiveSearch`
/// - C++ signature: `BOOL _HAS_PLAYER_BEEN_FOUND_BY_LAW_ACTIVE_SEARCH(Entity p0, int p1, BOOL p2)`
#[doc(alias = "_HAS_PLAYER_BEEN_FOUND_BY_LAW_ACTIVE_SEARCH")]
#[doc(alias = "_HasPlayerBeenFoundByLawActiveSearch")]
#[inline]
pub fn _has_player_been_found_by_law_active_search(p0: Entity, p1: i32, p2: bool) -> bool {
    invoke(0xAD75FD1766BA5C1D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `LAW::_IS_GUARD_PED_INVESTIGATING` — Native ID `0xC0B8505228BC3BD6` (`guide`).
///
/// - FiveM Lua alias: `_IsGuardPedInvestigating`
/// - C++ signature: `BOOL _IS_GUARD_PED_INVESTIGATING(Entity p0, BOOL p1)`
#[doc(alias = "_IS_GUARD_PED_INVESTIGATING")]
#[doc(alias = "_IsGuardPedInvestigating")]
#[inline]
pub fn _is_guard_ped_investigating(p0: Entity, p1: bool) -> bool {
    invoke(0xC0B8505228BC3BD6, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}

/// `LAW::_SET_CUSTOM_LAW_DISPATCH_RESPONSE` — Native ID `0x668D3D67FF63065D` (`guide`).
///
/// - FiveM Lua alias: `_SetCustomLawDispatchResponse`
/// - C++ signature: `void _SET_CUSTOM_LAW_DISPATCH_RESPONSE(Entity p0, Hash p1, int p2)`
#[doc(alias = "_SET_CUSTOM_LAW_DISPATCH_RESPONSE")]
#[doc(alias = "_SetCustomLawDispatchResponse")]
#[inline]
pub fn _set_custom_law_dispatch_response(p0: Entity, p1: Hash, p2: i32) {
    invoke(0x668D3D67FF63065D, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
        push_arg(args, &p2);
    })
}

/// `LAW::_SET_PED_LAW_BEHAVIOUR` — Native ID `0x0E8BD0B87E6522A1` (`guide`).
///
/// - FiveM Lua alias: `_SetPedLawBehaviour`
/// - C++ signature: `void _SET_PED_LAW_BEHAVIOUR(Entity p0, int p1)`
#[doc(alias = "_SET_PED_LAW_BEHAVIOUR")]
#[doc(alias = "_SetPedLawBehaviour")]
#[inline]
pub fn _set_ped_law_behaviour(p0: Entity, p1: i32) {
    invoke(0x0E8BD0B87E6522A1, |args| {
        push_arg(args, &p0);
        push_arg(args, &p1);
    })
}
